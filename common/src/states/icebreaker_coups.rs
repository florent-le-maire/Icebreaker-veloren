//! Icebreaker : l'état d'un personnage qui joue son jeu de coups (jalon GU, `docs/icebreaker/PLAN-GUERRIER.md`).
//! Il fait avancer le `Deroule` du crate `icebreaker-coups` et traduit ses événements : endurance payée (EN.2),
//! `Melee` inséré au début de la frappe et retiré à la fin, déplacement ralenti, garde (EN.3 dans `combat.rs`).

use super::utils::*;
use crate::{
    combat::AttackSource,
    comp::{
        CharacterState, InputKind, Melee, StateUpdate,
        ability::{AbilityMeta, Capability},
        character_state::OutputEvents,
    },
    icebreaker_endurance::IcebreakerEndurance,
    icebreaker_jeu_coups::{self as jeu_coups, registre},
    states::behavior::{CharacterBehavior, JoinData},
};
use ::icebreaker_coups::{Action, Deroule, Entrees, Evenement, JeuDeCoups, Phase};
use serde::{Deserialize, Serialize};
use std::{sync::Arc, time::Duration};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Data {
    /// Nom du jeu de coups (`assets/icebreaker/coups/<jeu>.ron`).
    pub jeu: String,
    /// GU.8 : le peuple du porteur (clé de `peuples.ron`), dont les chiffres s'appliquent aux coups.
    #[serde(default)]
    pub peuple: Option<String>,
    pub deroule: Deroule,
    pub ability_info: AbilityInfo,
}

impl Data {
    /// Entre dans le jeu de coups des mains tenues, si l'entrée en commence un : clic gauche, ou clic droit (et
    /// la touche de garde de Veloren pour une arme qui a une garde). `None` : Veloren s'en charge.
    pub fn commencer(data: &JoinData<'_>, input: InputKind) -> Option<CharacterState> {
        let nom = registre().nom_en_main(data.inventory)?;
        let peuple = match data.body {
            crate::comp::Body::Humanoid(corps) => Some(format!("{:?}", corps.species).to_lowercase()),
            _ => None,
        };
        let jeu = registre().jeu_peuple(nom, peuple.as_deref())?;
        let secondaire = match input {
            InputKind::Primary => false,
            InputKind::Secondary => true,
            InputKind::Block if jeu.garde.is_some() => true,
            _ => return None,
        };
        let deroule = Deroule::commencer(&jeu, secondaire, data.energy.current())?;
        let ability_info = AbilityInfo::new(data, false, input, None, AbilityMeta {
            capabilities: Capability::empty(),
            ..AbilityMeta::default()
        });
        Some(CharacterState::IcebreakerCoups(Data {
            jeu: nom.to_owned(),
            peuple,
            deroule,
            ability_info,
        }))
    }

    fn jeu(&self) -> Option<Arc<JeuDeCoups>> { registre().jeu_peuple(&self.jeu, self.peuple.as_deref()) }

    /// Le jeu de coups joué (pour l'animation et le debug).
    pub fn jeu_de_coups(&self) -> Option<Arc<JeuDeCoups>> { self.jeu() }

    /// La garde levée, si c'en est une.
    fn garde(&self) -> Option<::icebreaker_coups::Garde> {
        (self.deroule.phase == Phase::Garde)
            .then(|| self.jeu().and_then(|j| j.garde.clone()))
            .flatten()
    }

    pub fn is_block(&self, attack: AttackSource) -> bool {
        self.garde().is_some() && matches!(attack, AttackSource::Melee | AttackSource::Projectile)
    }

    /// Parade parfaite : les premiers instants de la garde (GU-6).
    pub fn is_parry(&self, attack: AttackSource) -> bool {
        self.is_block(attack) && self.garde().is_some_and(|g| self.deroule.temps < g.parade)
    }

    /// Demi-angle couvert par la garde, en radians.
    pub fn block_angle(&self) -> f32 { self.garde().map_or(0.0, |g| (g.angle / 2.0).to_radians()) }

    /// Dégâts arrêtés par coup avant la puissance du bouclier.
    pub fn block_strength(&self) -> f32 { self.garde().map_or(0.0, |g| g.force) }

    pub fn stage_section(&self) -> StageSection {
        match self.deroule.phase {
            Phase::Preparation => StageSection::Buildup,
            Phase::Frappe | Phase::Garde => StageSection::Action,
            Phase::Charge => StageSection::Charge,
            Phase::Recuperation | Phase::Fini => StageSection::Recover,
        }
    }

    pub fn durations(&self) -> Option<crate::comp::character_state::DurationsInfo> {
        let jeu = self.jeu()?;
        let coup = self.deroule.coup(&jeu)?;
        let s = Duration::from_secs_f32;
        Some(crate::comp::character_state::DurationsInfo {
            buildup: Some(s(coup.preparation)),
            action: Some(s(coup.frappe)),
            recover: Some(s(coup.recuperation)),
            charge: jeu.lourd.as_ref().map(|l| s(l.charge_max)),
            ..Default::default()
        })
    }

    pub fn timer(&self) -> Duration { Duration::from_secs_f32(self.deroule.temps.max(0.0)) }

    /// Un coup en cours (pas la garde).
    pub fn frappe(&self) -> bool { self.deroule.action != Action::Garde }
}

impl CharacterBehavior for Data {
    fn behavior(&self, data: &JoinData, output_events: &mut OutputEvents) -> StateUpdate {
        let mut update = StateUpdate::from(data);
        let Some(jeu) = self.jeu() else {
            end_melee_ability(data, &mut update);
            return update;
        };

        let entrees = Entrees {
            primaire: input_is_pressed(data, InputKind::Primary),
            secondaire: input_is_pressed(data, InputKind::Secondary)
                || (jeu.garde.is_some() && input_is_pressed(data, InputKind::Block)),
            endurance: update.energy.current(),
        };
        let vitesse = data.stats.attack_speed_modifier.max(0.01);
        let mut deroule = self.deroule.clone();
        let evenements = deroule.avancer(&jeu, data.dt.0 * vitesse, &entrees);

        let endurance = IcebreakerEndurance::actuelle();
        for evenement in evenements {
            match evenement {
                Evenement::Payer(cout) => {
                    let cout = cout / data.stats.energy_efficiency_modifier.max(0.01);
                    match &endurance {
                        Some(e) => {
                            e.payer_coup(&mut update.energy, cout);
                        },
                        None => update.energy.change_by(-cout),
                    }
                },
                Evenement::FrappeCommence => {
                    if let Some(coup) = deroule.coup(&jeu) {
                        let bonus = match (deroule.action, &jeu.lourd) {
                            (Action::Lourd, Some(l)) => l.bonus_max * deroule.charge,
                            _ => 0.0,
                        };
                        let melee = jeu_coups::melee(
                            coup,
                            deroule.action,
                            bonus,
                            jeu_coups::stats_arme(data.inventory),
                            jeu_coups::precision(data.inventory, data.msm),
                            self.ability_info,
                            data.time.0,
                            coup.frappe / vitesse,
                        );
                        data.updater.insert(data.entity, melee);
                    }
                },
                Evenement::FrappeFinie => data.updater.remove::<Melee>(data.entity),
                Evenement::Enchaine(_)
                | Evenement::Relache { .. }
                | Evenement::GardeLevee
                | Evenement::GardeBaissee => {},
            }
        }

        // Déplacement : ralenti pendant le coup ou la garde, élan vers l'avant pendant la frappe.
        let deplacement = match deroule.coup(&jeu) {
            Some(coup) => coup.vitesse_deplacement,
            None => jeu.garde.as_ref().map_or(1.0, |g| g.vitesse_deplacement),
        };
        handle_orientation(data, &mut update, if deroule.phase == Phase::Frappe { 0.3 } else { 1.0 }, None);
        handle_move(data, &mut update, deplacement);
        if deroule.phase == Phase::Frappe
            && let Some(coup) = deroule.coup(&jeu)
            && coup.avance > 0.0
        {
            handle_forced_movement(data, &mut update, ForcedMovement::Forward(coup.avance));
        }

        if deroule.phase == Phase::Fini {
            end_melee_ability(data, &mut update);
        } else {
            let garde = deroule.phase == Phase::Garde;
            update.character = CharacterState::IcebreakerCoups(Data {
                deroule,
                ..self.clone()
            });
            // On roule hors de la garde comme hors d'une préparation ou d'une récupération.
            if garde && input_is_pressed(data, InputKind::Roll) {
                handle_input(data, output_events, &mut update, InputKind::Roll);
            }
        }

        handle_interrupts(data, &mut update, output_events);
        update
    }
}
