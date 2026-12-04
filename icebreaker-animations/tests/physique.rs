//! Revue finale AN, point 1 : le banc fait tourner la physique du jeu (sol
//! plein, frottement, gravité), sinon la vitesse des avances de coup
//! s'empile et la pose choisit la course.

use common::comp::{
    InputKind,
    humanoid::{BodyType, Species},
};
use icebreaker_animations::banc::Banc;
use voxygen::scene::figure::icebreaker_pose::SEUIL_MOUVEMENT_CARRE;

#[test]
fn apres_un_coup_le_personnage_s_arrete() {
    let mut banc = Banc::nouveau(Species::Orc, BodyType::Male, "guerrier", "grande_epee", 1);
    for _ in 0..40 {
        banc.image();
    }
    banc.appuyer(InputKind::Primary);
    banc.image();
    banc.relacher(InputKind::Primary);
    let mut vitesse_max = 0.0f32;
    // Le coup, sa récupération, puis une seconde de calme.
    for _ in 0..(4 * 60) {
        banc.image();
        vitesse_max = vitesse_max.max(banc.vitesse().magnitude_squared());
    }
    assert!(
        vitesse_max > 0.0,
        "le coup avance le personnage (sinon le test ne prouve rien)"
    );
    assert!(
        banc.vitesse().magnitude_squared() <= SEUIL_MOUVEMENT_CARRE,
        "à la fin, vitesse {:?} sous le seuil de la course du choix de pose",
        banc.vitesse()
    );
    assert!(banc.au_sol(), "le personnage est au sol");
}
