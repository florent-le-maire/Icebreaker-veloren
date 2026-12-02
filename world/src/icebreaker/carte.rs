//! Icebreaker CY.10 : la carte des hauteurs que le client reçoit, juste sur
//! nos lieux. Le client s'en sert pour le terrain lointain (LOD), la lumière
//! du ciel (« sous terre » : plus bas que la carte, le ciel n'éclaire plus) et
//! la brume. Nos lieux (canyon, forêt) refont leurs blocs sans toucher à la
//! hauteur du monde : sans ceci, le fond du canyon est « sous terre » (noir) et
//! l'ancien relief sort du sol en gros blocs bleus.

use common::{terrain::TerrainChunkSize, vol::RectVolSize};
use vek::*;

/// Côté d'un point de la carte, en blocs (un chunk).
const PAS: i32 = TerrainChunkSize::RECT_SIZE.x as i32;

/// La hauteur à donner à chaque point de la carte touché par un lieu dont
/// `sol` est le sol (le plus bas bloc libre d'une colonne, `None` hors du
/// lieu) dans `zone`. Le point `p` est au bloc `p * PAS` ; le client
/// interpole entre quatre points voisins : chaque point prend le plus bas sol
/// des colonnes du lieu à moins d'un pas de lui, pour qu'aucune colonne du
/// lieu ne soit sous la carte.
pub fn sol_des_points(zone: Aabr<i32>, sol: impl Fn(Vec2<i32>) -> Option<i32>) -> Vec<(Vec2<i32>, i32)> {
    let premier = zone.min.map(|e| e.div_euclid(PAS));
    let dernier = zone.max.map(|e| e.div_euclid(PAS) + 1);
    let mut points = Vec::new();
    for py in premier.y..=dernier.y {
        for px in premier.x..=dernier.x {
            let centre = Vec2::new(px, py) * PAS;
            let mut bas = None::<i32>;
            for y in (centre.y - PAS + 1).max(zone.min.y)..(centre.y + PAS).min(zone.max.y + 1) {
                for x in (centre.x - PAS + 1).max(zone.min.x)..(centre.x + PAS).min(zone.max.x + 1) {
                    if let Some(z) = sol(Vec2::new(x, y)) {
                        bas = Some(bas.map_or(z, |b| b.min(z)));
                    }
                }
            }
            if let Some(z) = bas {
                points.push((Vec2::new(px, py), z));
            }
        }
    }
    points
}

/// Une hauteur `z` (en blocs) dans le codage de `WorldMapMsg::alt`, jamais
/// au-dessus de `z` une fois relue par le client.
pub fn code_hauteur(z: i32, niveau_mer: f32, hauteur_max: f32) -> u32 {
    let part = ((z as f32 - niveau_mer) / hauteur_max).clamp(0.0, 1.0);
    (((part * 8191.0).floor() as u32) & 0x1FFF) << 3
}

/// Ce que le client relit d'une hauteur codée (`client/src/lib.rs`).
pub fn relue(code: u32, niveau_mer: f32, hauteur_max: f32) -> f32 {
    niveau_mer + (code >> 3) as f32 / 8191.0 * hauteur_max
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ce que le client lit en `p` : l'interpolation des quatre points voisins.
    fn hauteur_lue(points: &[(Vec2<i32>, i32)], p: Vec2<i32>) -> f32 {
        let point = |q: Vec2<i32>| points.iter().find(|(r, _)| *r == q).map(|(_, z)| *z as f32).expect("point manquant");
        let base = p.map(|e| e.div_euclid(PAS));
        let f = p.map(|e| e.rem_euclid(PAS) as f32 / PAS as f32);
        let bas = point(base) * (1.0 - f.x) + point(base + Vec2::unit_x()) * f.x;
        let haut = point(base + Vec2::unit_y()) * (1.0 - f.x) + point(base + Vec2::one()) * f.x;
        bas * (1.0 - f.y) + haut * f.y
    }

    /// Un canyon d'essai : un plateau à 300, une gorge à 200 de x = 50 à 69,
    /// un pilier à 330 au milieu, sur la zone (10, 20) à (140, 110).
    fn zone() -> Aabr<i32> { Aabr { min: Vec2::new(10, 20), max: Vec2::new(140, 110) } }

    fn sol(p: Vec2<i32>) -> Option<i32> {
        let z = zone();
        if p.x < z.min.x || p.y < z.min.y || p.x > z.max.x || p.y > z.max.y {
            return None;
        }
        Some(match p.x {
            50..=69 if (60..=63).contains(&p.y) => 330,
            50..=69 => 200,
            _ => 300,
        })
    }

    #[test]
    fn aucune_colonne_du_lieu_n_est_sous_la_carte() {
        // Règle (CY.10) : le fond du canyon et le sol de la forêt ne sont pas « sous terre ».
        let points = sol_des_points(zone(), sol);
        let z = zone();
        for y in z.min.y..=z.max.y {
            for x in z.min.x..=z.max.x {
                let p = Vec2::new(x, y);
                let lue = hauteur_lue(&points, p);
                assert!(lue <= sol(p).unwrap() as f32 + 1e-3, "colonne {p:?} : carte {lue} au-dessus du sol {:?}", sol(p));
            }
        }
    }

    #[test]
    fn le_plateau_loin_de_la_gorge_garde_sa_hauteur() {
        // Le terrain lointain reste au niveau du plateau là où il n'y a que le plateau.
        let points = sol_des_points(zone(), sol);
        assert_eq!(points.iter().find(|(p, _)| *p == Vec2::new(4, 2)).map(|(_, z)| *z), Some(300));
    }

    #[test]
    fn les_points_loin_du_lieu_ne_changent_pas() {
        let points = sol_des_points(zone(), sol);
        for (p, _) in &points {
            let bloc = *p * PAS;
            let z = zone();
            assert!(bloc.x > z.min.x - PAS && bloc.y > z.min.y - PAS && bloc.x < z.max.x + PAS && bloc.y < z.max.y + PAS, "point {p:?} trop loin du lieu");
        }
        // Et un point qui touche le lieu est bien là (le coin de la zone).
        assert!(points.iter().any(|(p, _)| *p == Vec2::new(0, 0)));
    }

    #[test]
    fn la_hauteur_codee_n_est_jamais_au_dessus() {
        for z in [140, 141, 200, 333, 1000, 2047] {
            let lue = relue(code_hauteur(z, 140.0, 2000.0), 140.0, 2000.0);
            assert!(lue <= z as f32 && lue > z as f32 - 1.0, "{z} relu {lue}");
        }
    }
}
