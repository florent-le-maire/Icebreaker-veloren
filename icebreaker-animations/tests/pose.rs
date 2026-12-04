//! AN.1 : le choix de pose déplacé de `figure/mod.rs` dans `icebreaker_pose`,
//! vu par le banc d'essai.

use common::comp::{
    CharacterState, InputKind,
    humanoid::{BodyType, Species},
};
use icebreaker_animations::banc::Banc;
use vek::Vec3;

fn positions(banc: &Banc) -> Vec<Vec3<f32>> {
    let s = &banc.pose.skeleton;
    [
        s.head,
        s.chest,
        s.hand_l,
        s.hand_r,
        s.main,
        s.second,
        s.control,
        s.control_l,
        s.control_r,
    ]
    .iter()
    .map(|os| os.position)
    .collect()
}

/// Arme sortie, sans rien toucher, le temps que la pose se pose.
fn arme_sortie(jeu: &str) -> Banc {
    let mut banc = Banc::nouveau(Species::Orc, BodyType::Male, "guerrier", jeu, 1);
    banc.mettre_en_place();
    banc
}

fn jouer(jeu: &str, touche: InputKind, tenue: usize, images: usize) -> Banc {
    let mut banc = Banc::nouveau(Species::Orc, BodyType::Male, "guerrier", jeu, 1);
    banc.mettre_en_place();
    banc.appuyer(touche);
    for i in 0..images {
        banc.image();
        if i + 1 == tenue {
            banc.relacher(touche);
        }
    }
    banc
}

#[test]
fn icebreaker_pose_meme_entree_meme_pose() {
    let a = jouer("grande_epee", InputKind::Primary, 1, 40);
    let b = jouer("grande_epee", InputKind::Primary, 1, 40);
    assert_eq!(positions(&a), positions(&b));
}

#[test]
fn icebreaker_pose_un_coup_bouge_la_lame() {
    // Au milieu de la frappe du premier slash, l'épée n'est plus où elle est arme
    // sortie.
    let repos = arme_sortie("grande_epee");
    let mut banc = Banc::nouveau(Species::Orc, BodyType::Male, "guerrier", "grande_epee", 1);
    banc.appuyer(InputKind::Primary);
    let mut vu_frappe = false;
    for i in 0..60 {
        banc.image();
        if i == 0 {
            banc.relacher(InputKind::Primary);
        }
        if matches!(banc.etat(), CharacterState::IcebreakerCoups(_))
            && banc.etat().stage_section() == Some(common::states::utils::StageSection::Action)
        {
            vu_frappe = true;
            break;
        }
    }
    assert!(vu_frappe, "la frappe n'est pas venue");
    let d = banc
        .pose
        .skeleton
        .control
        .position
        .distance(repos.pose.skeleton.control.position)
        + banc
            .pose
            .skeleton
            .control
            .orientation
            .dot(repos.pose.skeleton.control.orientation)
            .abs()
            .acos();
    assert!(d > 0.1, "la lame n'a pas bougé : {d}");
}

#[test]
fn icebreaker_pose_lissage() {
    // Le client ne saute pas à la pose cible : il en fait 15 * dt du chemin à
    // chaque image.
    let mut lisse = Banc::nouveau(Species::Orc, BodyType::Male, "guerrier", "grande_epee", 1);
    let mut direct = Banc::nouveau(Species::Orc, BodyType::Male, "guerrier", "grande_epee", 1);
    direct.dt_lerp = Some(1.0);
    for banc in [&mut lisse, &mut direct] {
        banc.appuyer(InputKind::Primary);
        banc.image();
    }
    assert_ne!(positions(&lisse), positions(&direct));
}

#[test]
fn icebreaker_pose_garde_au_bouclier() {
    // GU.7 : en garde, l'animation de garde au bouclier (main gauche) se joue : le
    // bouclier quitte sa place d'arme sortie.
    let repos = arme_sortie("epee_bouclier");
    let garde = jouer("epee_bouclier", InputKind::Secondary, 60, 40);
    assert!(
        matches!(garde.etat(), CharacterState::IcebreakerCoups(_)),
        "{:?}",
        garde.etat()
    );
    let bouge = |a: Vec3<f32>, b: Vec3<f32>| a.distance(b);
    let gauche = bouge(
        garde.pose.skeleton.second.position,
        repos.pose.skeleton.second.position,
    ) + bouge(
        garde.pose.skeleton.hand_l.position,
        repos.pose.skeleton.hand_l.position,
    );
    assert!(gauche > 0.1, "le bouclier n'a pas bougé : {gauche}");
}

/// AN.8 : la vitesse moyenne et la phase de pas sont celles de
/// `FigureState::update` (fonction partagée) : la cadence d'un humanoïde n'est
/// pas celle des autres corps, et l'arrêt remet la phase à zéro.
#[test]
fn la_phase_de_pas_suit_la_cadence_du_corps() {
    use common::comp::{Body, humanoid, quadruped_small};
    use vek::Quaternion;
    use voxygen::scene::figure::icebreaker_pose::suivre_vitesse;

    let ori = Quaternion::identity();
    let (humanoide, autre) = (
        Body::Humanoid(humanoid::Body::random()),
        Body::QuadrupedSmall(quadruped_small::Body::random()),
    );
    let pas = |body: &Body, pos: Vec3<f32>| {
        let (mut avg, mut acc) = (Vec3::zero(), 0.0f32);
        suivre_vitesse(
            &mut avg,
            &mut acc,
            pos,
            Some(Vec3::zero()),
            0.1,
            Vec3::zero(),
            1.0,
            Some(body),
            ori,
        );
        (avg, acc)
    };
    let (_, acc_h) = pas(&humanoide, Vec3::new(5.0, 0.0, 0.0));
    let (_, acc_a) = pas(&autre, Vec3::new(5.0, 0.0, 0.0));
    assert!(acc_h > 0.0 && acc_a > 0.0);
    assert_ne!(acc_h, acc_a, "la cadence dépend du corps");
    let (avg, acc) = pas(&humanoide, Vec3::zero());
    assert_eq!(
        (avg, acc),
        (Vec3::zero(), 0.0),
        "à l'arrêt la phase retombe"
    );
}
