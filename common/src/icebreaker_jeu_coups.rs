//! Icebreaker : le jeu de coups branché dans Veloren (jalon GU, `docs/icebreaker/PLAN-GUERRIER.md`,
//! décision 0027). La logique (phases, zone, peuples) est dans le crate pur `icebreaker-coups` ; ici :
//! charger `assets/icebreaker/coups/`, trouver le jeu des mains tenues, construire le `Melee` d'un coup.

use crate::{
    assets::{AssetExt, Ron},
    combat,
    comp::{
        Melee, MeleeConstructor, MeleeConstructorKind,
        ability::Dodgeable,
        inventory::{Inventory, slot::EquipSlot},
        item::{ItemKind, tool::Stats},
        melee::{IcebreakerZone, MultiTarget},
    },
    states::utils::AbilityInfo,
};
pub use ::icebreaker_coups as coups;
use ::icebreaker_coups::{Action, Armes, Coup, Forme, JeuDeCoups, Peuples};
use std::{collections::HashMap, sync::Arc, sync::OnceLock};

/// Les jeux de coups lus au lancement.
pub struct Registre {
    armes: Armes,
    jeux: HashMap<String, Arc<JeuDeCoups>>,
    /// GU.8 : chaque jeu joué par chaque peuple de `peuples.ron` (clé : jeu, peuple).
    par_peuple: HashMap<(String, String), Arc<JeuDeCoups>>,
}

/// Le registre, lu une fois (vide si les fichiers manquent : tout le monde garde le combat de Veloren).
pub fn registre() -> &'static Registre {
    static REGISTRE: OnceLock<Registre> = OnceLock::new();
    REGISTRE.get_or_init(|| {
        let armes = Ron::<Armes>::load("icebreaker.coups.armes")
            .map(|a| a.read().0.clone())
            .unwrap_or(Armes { jeux: Vec::new() });
        let mut jeux = HashMap::new();
        for entree in &armes.jeux {
            match Ron::<JeuDeCoups>::load(&format!("icebreaker.coups.{}", entree.jeu)) {
                Ok(jeu) => {
                    let jeu = jeu.read().0.clone();
                    if let Err(e) = jeu.valider() {
                        tracing::warn!("Icebreaker : jeu de coups {} refusé : {e}", entree.jeu);
                        continue;
                    }
                    jeux.insert(entree.jeu.clone(), Arc::new(jeu));
                },
                Err(e) => tracing::warn!("Icebreaker : jeu de coups {} illisible : {e}", entree.jeu),
            }
        }
        let peuples = Ron::<Peuples>::load("icebreaker.coups.peuples")
            .map(|p| p.read().0.clone())
            .unwrap_or_else(|e| {
                tracing::warn!("Icebreaker : peuples.ron illisible : {e}");
                Peuples { races: HashMap::new() }
            });
        let par_peuple = jeux
            .iter()
            .flat_map(|(nom, jeu)| {
                peuples.races.iter().map(move |(race, facteurs)| {
                    ((nom.clone(), race.clone()), Arc::new(jeu.pour_peuple(facteurs)))
                })
            })
            .collect();
        Registre {
            armes,
            jeux,
            par_peuple,
        }
    })
}

impl Registre {
    pub fn jeu(&self, nom: &str) -> Option<Arc<JeuDeCoups>> { self.jeux.get(nom).cloned() }

    /// Tous les jeux lus, rangés par nom (GU.10 : le classeur d'équilibrage).
    pub fn jeux(&self) -> Vec<(&str, &JeuDeCoups)> {
        let mut jeux: Vec<_> = self.jeux.iter().map(|(nom, jeu)| (nom.as_str(), &**jeu)).collect();
        jeux.sort_by_key(|(nom, _)| *nom);
        jeux
    }

    /// Le jeu joué par un peuple (clé de `peuples.ron`, comme `ennemis/races.ron`) ; un peuple absent : le jeu tel
    /// quel (GU-1).
    pub fn jeu_peuple(&self, nom: &str, peuple: Option<&str>) -> Option<Arc<JeuDeCoups>> {
        peuple
            .and_then(|p| self.par_peuple.get(&(nom.to_owned(), p.to_owned())).cloned())
            .or_else(|| self.jeu(nom))
    }

    /// Le nom du jeu de coups des mains tenues (GU-1), ou `None` : combat de Veloren.
    pub fn nom_en_main(&self, inventaire: Option<&Inventory>) -> Option<&str> {
        let inventaire = inventaire?;
        let outil = |slot| {
            inventaire
                .equipped(slot)
                .and_then(|objet| match &*objet.kind() {
                    ItemKind::Tool(outil) => Some((outil.kind, outil.hands)),
                    _ => None,
                })
        };
        let (droite, mains) = outil(EquipSlot::ActiveMainhand)?;
        let gauche = outil(EquipSlot::ActiveOffhand).map(|(kind, _)| format!("{kind:?}"));
        let nom = self.armes.jeu_pour(
            (&format!("{droite:?}"), &format!("{mains:?}")),
            gauche.as_deref(),
        )?;
        self.jeux.contains_key(nom).then_some(nom)
    }
}

/// GU.8 : la clé de `peuples.ron` d'un corps (l'espèce humanoïde en minuscules, comme `ennemis/races.ron`).
pub fn peuple_de(corps: &crate::comp::Body) -> Option<String> {
    match corps {
        crate::comp::Body::Humanoid(corps) => Some(format!("{:?}", corps.species).to_lowercase()),
        _ => None,
    }
}

/// Les stats de l'arme de main droite (comme pour une capacité de Veloren).
pub fn stats_arme(inventaire: Option<&Inventory>) -> Stats {
    inventaire
        .and_then(|i| i.equipped(EquipSlot::ActiveMainhand))
        .and_then(|objet| match &*objet.kind() {
            ItemKind::Tool(outil) => Some(outil.stats(objet.stats_durability_multiplier())),
            _ => None,
        })
        .unwrap_or_else(Stats::one)
}

/// Le `Melee` d'un coup qui frappe : dégâts, équilibre et poussée de Veloren (garde, parade, poise), zone à
/// nous (`zone`, que `melee.rs` balaie de `debut` à `debut + duree`). `charge` : 0 à 1 pour l'attaque lourde.
#[expect(clippy::too_many_arguments)]
pub fn melee(
    coup: &Coup,
    action: Action,
    bonus_charge: f32,
    stats: Stats,
    precision: f32,
    ability_info: AbilityInfo,
    debut: f64,
    duree: f32,
) -> Melee {
    let degats = coup.degats * (1.0 + bonus_charge);
    let (damage, poise, knockback, energy_regen) = (degats, coup.equilibre, coup.poussee, 0.0);
    let kind = match (&coup.zone, action) {
        (_, Action::DepuisGarde) => MeleeConstructorKind::Bash {
            damage,
            poise,
            knockback,
            energy_regen,
        },
        (Forme::Estoc { .. }, _) => MeleeConstructorKind::Stab {
            damage,
            poise,
            knockback,
            energy_regen,
        },
        _ => MeleeConstructorKind::Slash {
            damage,
            poise,
            knockback,
            energy_regen,
        },
    };
    let constructeur = MeleeConstructor {
        kind,
        scaled: None,
        range: coup.zone.portee(),
        angle: 180.0,
        multi_target: Some(MultiTarget::Normal),
        damage_effect: None,
        attack_effect: None,
        dodgeable: Dodgeable::Roll,
        blockable: true,
        simultaneous_hits: 1,
        custom_combo: Default::default(),
        precision_flank_multipliers: Default::default(),
        precision_flank_invert: false,
    };
    let mut melee = constructeur
        .adjusted_by_stats(stats)
        .create_melee(precision, ability_info);
    melee.sustained = true;
    melee.icebreaker_zone = Some(IcebreakerZone {
        forme: coup.zone.clone(),
        debut,
        duree: duree.max(0.001),
    });
    melee
}

/// Précision du porteur (comme les capacités de Veloren).
pub fn precision(inventaire: Option<&Inventory>, msm: &crate::comp::item::MaterialStatManifest) -> f32 {
    combat::compute_precision_mult(inventaire, msm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icebreaker_jeu_coups_les_deux_armes_sont_chargees() {
        // GU-1 : chaque jeu nommé dans armes.ron est lu et valide.
        let r = registre();
        assert!(r.jeu("grande_epee").is_some());
        assert!(r.jeu("epee_bouclier").is_some());
    }

    #[test]
    fn icebreaker_coups_peuple_un_orc_frappe_plus_lentement() {
        // GU-1 (GU.8) : même jeu de coups, chiffres du peuple (peuples.ron : orc plus lent et plus fort).
        let r = registre();
        let humain = r.jeu_peuple("grande_epee", Some("human")).unwrap();
        let orc = r.jeu_peuple("grande_epee", Some("orc")).unwrap();
        assert!(orc.leger[0].preparation > humain.leger[0].preparation);
        assert!(orc.leger[0].degats > humain.leger[0].degats);
        // Un peuple absent de peuples.ron, ou pas de peuple : le jeu tel quel.
        let sans = r.jeu_peuple("grande_epee", None).unwrap();
        assert_eq!(sans.leger[0].preparation, r.jeu("grande_epee").unwrap().leger[0].preparation);
    }
}
