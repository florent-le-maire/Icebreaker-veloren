//! La zone qui suit la lame (GU-3). Repère de l'attaquant : origine au milieu de sa hauteur (là où Veloren place un
//! coup de mêlée), regard = +y, droite = +x, haut = +z. Un angle se compte depuis +y, positif vers la droite.

use crate::donnees::{Forme, Sens};
use vek::Vec3;

/// Une cible vue depuis l'attaquant : ses pieds (`pos`, dans le repère ci-dessus), son rayon et sa hauteur.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Cible {
    pub pos: Vec3<f32>,
    pub rayon: f32,
    pub hauteur: f32,
}

/// Vrai si la cible est dans la part de zone balayée de 0 à `avancement` (0..=1 de la frappe). La part est cumulée :
/// un grand pas de temps qui saute toute la frappe touche quand même.
pub fn touche(forme: &Forme, avancement: f32, cible: &Cible) -> bool {
    if avancement <= 0.0 {
        return false;
    }
    let a = avancement.min(1.0);
    let p = cible.pos;
    let r = cible.rayon;
    let chevauche = |bas: f32, haut: f32| p.z < haut && p.z + cible.hauteur > bas;
    match *forme {
        Forme::Arc {
            portee,
            angle,
            hauteur,
            sens,
        } => {
            let distance = p.x.hypot(p.y);
            if distance - r >= portee || !chevauche(-hauteur / 2.0, hauteur / 2.0) {
                return false;
            }
            if distance <= r {
                return true;
            }
            let (debut, fin) = balaye(angle, sens, a);
            let theta = p.x.atan2(p.y).to_degrees();
            let marge = (r / distance).atan().to_degrees();
            theta + marge >= debut && theta - marge <= fin
        },
        Forme::Bande {
            portee,
            largeur,
            hauteur,
        } => {
            let haut = hauteur / 2.0;
            p.x.abs() - r < largeur / 2.0
                && p.y + r > 0.0
                && p.y - r < portee
                && chevauche(haut - a * hauteur, haut)
        },
        Forme::Estoc { portee, largeur } => {
            p.x.abs() - r < largeur / 2.0
                && p.y + r > 0.0
                && p.y - r < a * portee
                && chevauche(-largeur / 2.0, largeur / 2.0)
        },
    }
}

/// Angles (degrés) couverts par un arc à `avancement` : du côté de départ vers l'autre.
fn balaye(angle: f32, sens: Sens, avancement: f32) -> (f32, f32) {
    let demi = angle / 2.0;
    match sens {
        Sens::GaucheDroite => (-demi, -demi + avancement * angle),
        Sens::DroiteGauche => (demi - avancement * angle, demi),
    }
}

/// Les segments qui dessinent la part balayée à `avancement` (debug, GU.5).
pub fn zone_en_segments(forme: &Forme, avancement: f32) -> Vec<(Vec3<f32>, Vec3<f32>)> {
    let a = avancement.clamp(0.0, 1.0);
    match *forme {
        Forme::Arc {
            portee,
            angle,
            hauteur,
            sens,
        } => {
            let (debut, fin) = balaye(angle, sens, a);
            let pas = ((fin - debut) / 10.0).ceil().max(1.0) as usize;
            let point = |deg: f32, z: f32| {
                let r = deg.to_radians();
                Vec3::new(portee * r.sin(), portee * r.cos(), z)
            };
            let mut segments = Vec::new();
            for z in [-hauteur / 2.0, hauteur / 2.0] {
                let centre = Vec3::new(0.0, 0.0, z);
                segments.push((centre, point(debut, z)));
                segments.push((centre, point(fin, z)));
                for i in 0..pas {
                    let d0 = debut + (fin - debut) * i as f32 / pas as f32;
                    let d1 = debut + (fin - debut) * (i + 1) as f32 / pas as f32;
                    segments.push((point(d0, z), point(d1, z)));
                }
            }
            for deg in [debut, fin] {
                segments.push((point(deg, -hauteur / 2.0), point(deg, hauteur / 2.0)));
            }
            segments
        },
        Forme::Bande {
            portee,
            largeur,
            hauteur,
        } => boite(
            Vec3::new(-largeur / 2.0, 0.0, hauteur / 2.0 - a * hauteur),
            Vec3::new(largeur / 2.0, portee, hauteur / 2.0),
        ),
        Forme::Estoc { portee, largeur } => boite(
            Vec3::new(-largeur / 2.0, 0.0, -largeur / 2.0),
            Vec3::new(largeur / 2.0, a * portee, largeur / 2.0),
        ),
    }
}

/// Les 12 arêtes d'une boîte alignée sur les axes.
fn boite(min: Vec3<f32>, max: Vec3<f32>) -> Vec<(Vec3<f32>, Vec3<f32>)> {
    let coin = |i: usize| {
        Vec3::new(
            if i & 1 == 0 { min.x } else { max.x },
            if i & 2 == 0 { min.y } else { max.y },
            if i & 4 == 0 { min.z } else { max.z },
        )
    };
    let mut aretes = Vec::new();
    for i in 0..8 {
        for bit in [1, 2, 4] {
            if i & bit == 0 {
                aretes.push((coin(i), coin(i | bit)));
            }
        }
    }
    aretes
}
