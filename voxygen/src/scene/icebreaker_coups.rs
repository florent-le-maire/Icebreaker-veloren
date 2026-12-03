//! Icebreaker : voir les coups (jalon GU, GU.5, `docs/icebreaker/PLAN-GUERRIER.md`). Quand « Afficher les
//! hitboxes » est coché, la zone de chaque coup de notre jeu de coups est dessinée autour de celui qui frappe :
//! jaune en préparation (la zone entière), rouge pendant la frappe (la part déjà balayée, qui suit la lame),
//! bleue en récupération, verte pour la garde (l'angle couvert). Le texte (coup, phase, temps) est au-dessus de la
//! tête (`hud/overhead.rs`). Pour décortiquer un coup : `/time_scale 0.2`.

use super::debug::{Debug, DebugShape, DebugShapeId};
use client::Client;
use common::{
    comp::{self, CharacterState},
    icebreaker_jeu_coups::coups::{Forme, Phase, Sens, zone_en_segments},
};
use specs::{Join, LendJoin, WorldExt};

const JAUNE: [f32; 4] = [1.0, 0.85, 0.1, 0.9];
const ROUGE: [f32; 4] = [1.0, 0.1, 0.1, 1.0];
const BLEU: [f32; 4] = [0.2, 0.5, 1.0, 0.6];
const VERT: [f32; 4] = [0.1, 1.0, 0.3, 0.8];

/// Redessine les zones des coups en cours ; `traits` garde les formes du tick précédent pour les retirer.
pub fn maintenir_zones(debug: &mut Debug, client: &Client, actif: bool, traits: &mut Vec<DebugShapeId>) {
    for id in traits.drain(..) {
        debug.remove_shape(id);
    }
    if !actif {
        return;
    }
    let ecs = client.state().ecs();
    let positions = ecs.read_component::<comp::Pos>();
    let orientations = ecs.read_component::<comp::Ori>();
    let etats = ecs.read_component::<CharacterState>();
    let corps = ecs.read_component::<comp::Body>();
    let tailles = ecs.read_component::<comp::Scale>();
    for (pos, ori, etat, corps, taille) in (
        &positions,
        &orientations,
        &etats,
        &corps,
        tailles.maybe(),
    )
        .join()
    {
        let CharacterState::IcebreakerCoups(s) = etat else {
            continue;
        };
        let Some(jeu) = s.jeu_de_coups() else {
            continue;
        };
        let echelle = taille.map_or(1.0, |t| t.0);
        let (segments, couleur) = match (s.deroule.phase, s.deroule.coup(&jeu)) {
            (Phase::Garde, _) => {
                let Some(garde) = &jeu.garde else { continue };
                let forme = Forme::Arc {
                    portee: 1.5,
                    angle: garde.angle,
                    hauteur: corps.height(),
                    sens: Sens::GaucheDroite,
                };
                (zone_en_segments(&forme, 1.0), VERT)
            },
            (Phase::Frappe, Some(coup)) => {
                (zone_en_segments(&coup.zone, s.deroule.avancement(&jeu)), ROUGE)
            },
            (Phase::Recuperation, Some(coup)) => (zone_en_segments(&coup.zone, 1.0), BLEU),
            (Phase::Preparation | Phase::Charge, Some(coup)) => {
                (zone_en_segments(&coup.zone, 1.0), JAUNE)
            },
            _ => continue,
        };
        // Même repère que `melee.rs` : milieu de la hauteur, regard = +y, à l'échelle du corps.
        let centre = pos.0 + vek::Vec3::unit_z() * 0.5 * corps.height() * echelle;
        let q = ori.to_quat();
        for (a, b) in segments {
            let id = debug.add_shape(DebugShape::Line([a * echelle, b * echelle], 0.04));
            debug.set_context(id, centre.with_w(0.0).into_array(), couleur, [q.x, q.y, q.z, q.w]);
            traits.push(id);
        }
    }
}
