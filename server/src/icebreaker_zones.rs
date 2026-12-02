//! Icebreaker ZO.4 : où en sont les zones dans la partie (`docs/icebreaker/design/zones.md`). Le niveau et l'XP de
//! chaque zone sont gardés dans le dossier de la partie (`zones.ron`) ; le lot d'expéditions est tiré au lancement
//! et après chaque expédition. Une expédition se joue dans une instance (décision 0025) ; à sa fin, l'instance en
//! rend le résultat au village (zone, difficulté, un survivant ou non, mission réussie ou non,
//! `icebreaker_resultats`) et la zone gagne son XP (règles pures : `common::icebreaker_zones`).

use common::icebreaker_zones::{EtatZone, IcebreakerZones, VueZone, tirer_lot};
use hashbrown::HashMap;
use std::{
    path::PathBuf,
    sync::{Mutex, MutexGuard},
};
use tracing::{info, warn};

/// Fichier du dossier de la partie qui garde les zones.
const FICHIER: &str = "zones.ron";

/// Les zones de la partie.
#[derive(Default)]
pub struct EtatZones {
    chemin: Option<PathBuf>,
    /// Par nom de zone ; une zone absente est neuve (niveau 1).
    etats: HashMap<String, EtatZone>,
    /// Le lot d'expéditions, une liste de difficultés par zone de `zones.ron`.
    lot: Vec<Vec<u8>>,
    /// Ce qu'il faut dire à tout le monde (vidé par `sys::icebreaker_expedition`).
    annonces: Vec<String>,
}

static ZONES: Mutex<Option<EtatZones>> = Mutex::new(None);

/// Les zones de la partie (vides tant que `charger` n'a pas été appelé).
pub fn zones() -> MutexGuard<'static, Option<EtatZones>> { ZONES.lock().unwrap_or_else(|e| e.into_inner()) }

/// Lit les zones gardées dans `dossier` (la partie ; rien : rien n'est gardé) et tire un premier lot.
pub fn charger(dossier: Option<PathBuf>) {
    let reglages = IcebreakerZones::actuel();
    let mut etat = EtatZones::lire(dossier.map(|d| d.join(FICHIER)));
    etat.tirer(&reglages, rand::random());
    info!(etats = ?etat.etats, lot = ?etat.lot, "Icebreaker: zones de la partie");
    *zones() = Some(etat);
}

impl EtatZones {
    fn lire(chemin: Option<PathBuf>) -> Self {
        let etats = chemin
            .as_ref()
            .and_then(|chemin| std::fs::read_to_string(chemin).ok())
            .map(|texte| {
                ron::from_str::<HashMap<String, EtatZone>>(&texte).unwrap_or_else(|err| {
                    warn!(?err, "Icebreaker: zones illisibles, toutes repartent du niveau 1");
                    HashMap::new()
                })
            })
            .unwrap_or_default();
        Self { chemin, etats, ..Self::default() }
    }

    fn sauver(&self) {
        let Some(chemin) = &self.chemin else {
            return;
        };
        let texte = ron::ser::to_string_pretty(&self.etats, ron::ser::PrettyConfig::default()).unwrap_or_default();
        if let Err(err) = std::fs::write(chemin, texte) {
            warn!(?err, ?chemin, "Icebreaker: zones non sauvées");
        }
    }

    /// Où en est la zone `nom`.
    pub fn etat(&self, nom: &str) -> EtatZone { self.etats.get(nom).copied().unwrap_or_default() }

    /// Le niveau de chaque zone de `reglages`, rien pour une zone « Bientôt ».
    pub fn niveaux(&self, reglages: &IcebreakerZones) -> Vec<Option<u8>> {
        reglages.zones.iter().map(|z| z.ouverte().then(|| self.etat(&z.nom).niveau)).collect()
    }

    /// Le lot d'expéditions : les difficultés proposées dans chaque zone de `zones.ron`.
    pub fn lot(&self) -> &[Vec<u8>] { &self.lot }

    /// Les zones telles que le départ les montre, dans l'ordre de `zones.ron`.
    pub fn vue(&self, reglages: &IcebreakerZones) -> Vec<VueZone> {
        reglages
            .zones
            .iter()
            .enumerate()
            .map(|(i, zone)| {
                let etat = self.etat(&zone.nom);
                VueZone {
                    nom: zone.nom.clone(),
                    peuple: zone.peuple.clone(),
                    lieu: zone.lieu.clone(),
                    niveau: etat.niveau,
                    xp: etat.xp,
                    seuil: reglages.seuil(etat.niveau),
                    lot: self.lot.get(i).cloned().unwrap_or_default(),
                    carte: zone.carte,
                }
            })
            .collect()
    }

    /// Tire un nouveau lot.
    fn tirer(&mut self, reglages: &IcebreakerZones, graine: u64) {
        self.lot = tirer_lot(&self.niveaux(reglages), reglages.expeditions_par_zone, graine);
    }

    /// Une expédition est finie, voici le résultat que son instance a rendu (IN.5) : rien si son lieu n'est
    /// d'aucune zone ; sinon sa zone gagne son XP (gardée), un nouveau lot est tiré (`graine`) ; ce qu'il faut
    /// annoncer.
    pub fn appliquer(
        &mut self,
        reglages: &IcebreakerZones,
        resultat: &common::icebreaker_resultat::Resultat,
        graine: u64,
    ) -> Vec<String> {
        let Some(zone) = &resultat.zone else {
            return Vec::new();
        };
        let (difficulte, survivant, reussie) = (resultat.difficulte, resultat.survivant, resultat.reussie);
        let gain = reglages.gain(difficulte, survivant, reussie);
        let avant = self.etat(zone);
        let apres = reglages.ajouter(avant, gain);
        self.etats.insert(zone.clone(), apres);
        self.sauver();
        self.tirer(reglages, graine);
        let mut annonces = vec![if gain == 0 {
            format!("{zone} : personne n'est revenu, pas d'XP de zone.")
        } else {
            let progres = match reglages.seuil(apres.niveau) {
                Some(seuil) => format!("niveau {}, {} / {seuil} XP", apres.niveau, apres.xp),
                None => format!("niveau {}, le plus haut", apres.niveau),
            };
            format!("{zone} : +{gain} XP de zone ({progres}).")
        }];
        if apres.niveau > avant.niveau {
            annonces.push(format!(
                "{zone} passe au niveau {} : ses expéditions iront jusqu'à la difficulté {}.",
                apres.niveau, apres.niveau
            ));
        }
        info!(zone, difficulte, survivant, reussie, gain, ?avant, ?apres, "Icebreaker: fin d'expédition");
        annonces
    }

    /// Garde des annonces pour tout le monde.
    pub fn annoncer(&mut self, annonces: Vec<String>) { self.annonces.extend(annonces); }

    /// Les annonces en attente, vidées.
    pub fn annonces(&mut self) -> Vec<String> { std::mem::take(&mut self.annonces) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::icebreaker_resultat::Resultat;

    fn reglages() -> IcebreakerZones { IcebreakerZones::actuel() }

    /// Le résultat qu'une instance rend pour une expédition dans `zone`.
    fn resultat(zone: &str, difficulte: u8, survivant: bool, reussie: bool) -> Resultat {
        Resultat { zone: Some(zone.into()), difficulte, survivant, reussie }
    }

    // design/zones.md : « l'XP de survie si au moins un membre sort vivant ; un bonus si la mission est réussie ».
    #[test]
    fn une_expedition_reussie_rapporte_survie_et_bonus() {
        let z = reglages();
        let mut etat = EtatZones::default();
        let annonces = etat.appliquer(&z, &resultat("Grotte", 1, true, true), 0);
        assert_eq!(etat.etat("Grotte").xp, z.gain(1, true, true));
        assert!(annonces[0].starts_with("Grotte : +"), "{annonces:?}");
    }

    // Icebreaker IN.5 (décision 0025) : l'expédition s'est jouée dans une instance, qui en rend le résultat ; le
    // village donne à la zone son XP et tire un nouveau lot.
    #[test]
    fn le_resultat_d_une_instance_donne_l_xp_de_sa_zone() {
        let z = reglages();
        let mut etat = EtatZones::default();
        let annonces = etat.appliquer(&z, &resultat("Grotte", 2, true, true), 0);
        assert_eq!(etat.etat("Grotte").xp, z.gain(2, true, true));
        assert!(annonces[0].starts_with("Grotte : +"), "{annonces:?}");
        assert!(!etat.lot().is_empty());
    }

    // « rien si tout le groupe y reste ».
    #[test]
    fn personne_ne_revient_pas_d_xp() {
        let z = reglages();
        let mut etat = EtatZones::default();
        let annonces = etat.appliquer(&z, &resultat("Forêt", 1, false, true), 0);
        assert_eq!(etat.etat("Forêt"), EtatZone::default());
        assert!(annonces[0].contains("pas d'XP"));
    }

    #[test]
    fn la_zone_monte_et_le_lot_suit_son_niveau() {
        let z = reglages();
        let mut etat = EtatZones::default();
        etat.tirer(&z, 0);
        let donjon = z.zones.iter().position(|zone| zone.nom == "Donjon").unwrap();
        assert!(etat.lot()[donjon].iter().all(|&d| d == 1));
        let mut annonces = Vec::new();
        for _ in 0..3 {
            annonces = etat.appliquer(&z, &resultat("Donjon", 1, true, true), 0);
        }
        assert_eq!(etat.etat("Donjon").niveau, 2);
        assert!(annonces.iter().any(|a| a.contains("passe au niveau 2")), "{annonces:?}");
        assert!(etat.lot()[donjon].contains(&2), "{:?}", etat.lot());
        assert!(common::icebreaker_zones::lot_valide(&etat.niveaux(&z), etat.lot()));
    }

    #[test]
    fn une_expedition_sans_zone_ne_compte_pas() {
        let z = reglages();
        let mut etat = EtatZones::default();
        let sans_zone = Resultat { zone: None, difficulte: 6, survivant: true, reussie: true };
        assert!(etat.appliquer(&z, &sans_zone, 0).is_empty());
        assert!(etat.etats.is_empty());
    }

    // « Il est gardé dans la partie (survit à une relance du serveur). »
    #[test]
    fn les_zones_sont_gardees_dans_la_partie() {
        let z = reglages();
        let dossier = std::env::temp_dir().join(format!("icebreaker-zones-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let chemin = dossier.join(FICHIER);
        let mut etat = EtatZones::lire(Some(chemin.clone()));
        etat.appliquer(&z, &resultat("Grotte", 2, true, false), 0);
        let relu = EtatZones::lire(Some(chemin));
        assert_eq!(relu.etat("Grotte"), etat.etat("Grotte"));
        assert!(relu.etat("Grotte").xp > 0);
        let _ = std::fs::remove_dir_all(dossier);
    }
}
