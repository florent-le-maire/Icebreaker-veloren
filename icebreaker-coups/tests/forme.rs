//! GU.2 : la zone qui suit la lame (règle GU-3 : « pendant la frappe, la zone se remplit du côté de départ vers
//! l'autre ; un slash gauche→droite atteint d'abord l'ennemi à gauche ; un slash vertical est étroit et haut, un
//! estoc long et fin »).

use icebreaker_coups::{Cible, Forme, Sens, touche, zone_en_segments};
use vek::Vec3;

const ARC_GD: Forme = Forme::Arc {
    portee: 3.0,
    angle: 160.0,
    hauteur: 1.2,
    sens: Sens::GaucheDroite,
};
const ARC_DG: Forme = Forme::Arc {
    portee: 3.0,
    angle: 160.0,
    hauteur: 1.2,
    sens: Sens::DroiteGauche,
};
const BANDE: Forme = Forme::Bande {
    portee: 3.5,
    largeur: 1.0,
    hauteur: 3.0,
};
const ESTOC: Forme = Forme::Estoc {
    portee: 4.0,
    largeur: 0.6,
};

/// Une cible humaine (rayon 0,4, hauteur 1,8) à `distance` blocs, à `degres` de l'axe du regard (positif à droite),
/// les pieds au sol de l'attaquant (son milieu est à 0,9 au-dessus).
fn cible(distance: f32, degres: f32) -> Cible {
    let a = degres.to_radians();
    Cible {
        pos: Vec3::new(distance * a.sin(), distance * a.cos(), -0.9),
        rayon: 0.4,
        hauteur: 1.8,
    }
}

#[test]
fn slash_gauche_droite_touche_la_gauche_avant_la_droite() {
    let gauche = cible(2.0, -60.0);
    let droite = cible(2.0, 60.0);
    assert!(touche(&ARC_GD, 0.25, &gauche));
    assert!(!touche(&ARC_GD, 0.25, &droite));
    assert!(touche(&ARC_GD, 1.0, &gauche));
    assert!(touche(&ARC_GD, 1.0, &droite));
}

#[test]
fn slash_droite_gauche_inverse() {
    let gauche = cible(2.0, -60.0);
    let droite = cible(2.0, 60.0);
    assert!(touche(&ARC_DG, 0.25, &droite));
    assert!(!touche(&ARC_DG, 0.25, &gauche));
    assert!(touche(&ARC_DG, 1.0, &gauche));
}

#[test]
fn rien_ne_touche_avant_la_frappe() {
    assert!(!touche(&ARC_GD, 0.0, &cible(2.0, 0.0)));
    assert!(!touche(&ESTOC, 0.0, &cible(2.0, 0.0)));
}

#[test]
fn arc_ne_touche_pas_au_dessus() {
    let mut haut = cible(2.0, 0.0);
    haut.pos.z += 3.0;
    assert!(!touche(&ARC_GD, 1.0, &haut));
}

#[test]
fn arc_ne_touche_pas_derriere_ni_trop_loin() {
    assert!(!touche(&ARC_GD, 1.0, &cible(2.0, 180.0)));
    assert!(!touche(&ARC_GD, 1.0, &cible(5.0, 0.0)));
}

#[test]
fn bande_est_etroite_et_haute() {
    assert!(!touche(&BANDE, 1.0, &cible(2.0, 45.0)));
    let mut haute = cible(2.0, 0.0);
    haute.pos.z += 1.5;
    assert!(touche(&BANDE, 1.0, &haute));
    assert!(!touche(&ARC_GD, 1.0, &haute));
}

#[test]
fn bande_descend_de_haut_en_bas() {
    // Une cible couchée au sol (hauteur 0,4) n'est atteinte qu'en fin de frappe.
    let basse = Cible {
        pos: Vec3::new(0.0, 2.0, -0.9),
        rayon: 0.4,
        hauteur: 0.4,
    };
    assert!(!touche(&BANDE, 0.3, &basse));
    assert!(touche(&BANDE, 1.0, &basse));
}

#[test]
fn estoc_touche_loin_et_etroit() {
    let loin = cible(3.8, 0.0);
    assert!(touche(&ESTOC, 1.0, &loin));
    assert!(!touche(&ESTOC, 0.3, &loin));
    let decale = Cible {
        pos: Vec3::new(1.5, 2.0, -0.9),
        rayon: 0.4,
        hauteur: 1.8,
    };
    assert!(!touche(&ESTOC, 1.0, &decale));
}

#[test]
fn gros_corps_touche_plus_tot() {
    let petit = cible(3.0, 75.0);
    let mut gros = petit;
    gros.rayon = 1.5;
    // L'arc gauche→droite arrive par la gauche : à mi-course il n'a pas atteint 75° à droite, sauf pour un gros corps
    // dont le bord dépasse vers le milieu.
    assert!(!touche(&ARC_GD, 0.9, &petit));
    assert!(touche(&ARC_GD, 0.9, &gros));
    // Un gros corps juste hors de portée est touché par son bord.
    let mut loin = cible(4.0, 0.0);
    assert!(!touche(&ARC_GD, 1.0, &loin));
    loin.rayon = 1.5;
    assert!(touche(&ARC_GD, 1.0, &loin));
}

/// Angle (degrés, depuis +y, positif à droite) d'un point dans le plan horizontal.
fn angle(p: Vec3<f32>) -> f32 { p.x.atan2(p.y).to_degrees() }

#[test]
fn segments_suivent_l_avancement() {
    let points = |a: f32| -> Vec<Vec3<f32>> {
        zone_en_segments(&ARC_GD, a)
            .into_iter()
            .flat_map(|(p, q)| [p, q])
            .filter(|p| p.x.hypot(p.y) > 0.1)
            .collect()
    };
    let moitie = points(0.5);
    assert!(!moitie.is_empty());
    let min = moitie.iter().map(|p| angle(*p)).fold(f32::MAX, f32::min);
    let max = moitie.iter().map(|p| angle(*p)).fold(f32::MIN, f32::max);
    assert!((min + 80.0).abs() < 1.0, "début à gauche : {min}");
    assert!(max.abs() < 1.0, "à mi-course, jusqu'au milieu : {max}");
    let tout = points(1.0);
    let max = tout.iter().map(|p| angle(*p)).fold(f32::MIN, f32::max);
    assert!((max - 80.0).abs() < 1.0, "à la fin, jusqu'à droite : {max}");
    for forme in [&BANDE, &ESTOC] {
        assert!(!zone_en_segments(forme, 0.5).is_empty());
    }
}
