//! A canyon as triangles, for the workshop page: the top of each column, its
//! sides where it steps down (in the colours of the strata), the water, and
//! one square per face between a block put there and the air.

use crate::{
    Canyon, TEINTES,
    grille::{CAMP, GUE, LIT, PLANCHE, RAMBARDE, ROCHE, SENTIER, VIDE},
};

pub struct Maillage {
    /// Three coordinates per vertex, in blocks.
    pub sommets: Vec<i16>,
    /// Red, green, blue per vertex.
    pub couleurs: Vec<u8>,
    /// Three vertices per triangle.
    pub indices: Vec<u32>,
}

impl Maillage {
    /// The face of the block `p` on the side `cote` of `axe`, seen from there.
    fn face(&mut self, p: [i32; 3], axe: usize, cote: i32, base: [f32; 3]) {
        let ombre = match (axe, cote) {
            (2, 1) => 1.12,
            (2, _) => 0.5,
            (0, _) => 0.9,
            _ => 0.72,
        };
        let grain = 0.94 + 0.12 * ((p[0] * 7 + p[1] * 13 + p[2] * 29).rem_euclid(17) as f32 / 16.0);
        let (u, v) = ((axe + 1) % 3, (axe + 2) % 3);
        let mut o = p;
        if cote == 1 {
            o[axe] += 1;
        }
        let coins = if cote == 1 {
            [(0, 0), (1, 0), (1, 1), (0, 1)]
        } else {
            [(0, 0), (0, 1), (1, 1), (1, 0)]
        };
        let premier = (self.sommets.len() / 3) as u32;
        for (du, dv) in coins {
            let mut q = o;
            q[u] += du;
            q[v] += dv;
            self.sommets.extend(q.map(|e| e as i16));
            self.couleurs
                .extend(base.map(|e| (e * ombre * grain).clamp(0.0, 255.0) as u8));
        }
        self.indices.extend([
            premier,
            premier + 1,
            premier + 2,
            premier,
            premier + 2,
            premier + 3,
        ]);
    }
}

const EAU: [f32; 3] = [70.0, 130.0, 190.0];

pub fn mailler(c: &Canyon) -> Maillage {
    let g = &c.grille;
    let mut m = Maillage {
        sommets: Vec::new(),
        couleurs: Vec::new(),
        indices: Vec::new(),
    };
    let (min, max) = (g.min, g.max());
    let roche = |x: i32, y: i32, z: i32| TEINTES[c.strate(x, y, z) as usize].map(|e| e as f32);
    for y in min[1]..max[1] {
        for x in min[0]..max[0] {
            let z = g.sol(x, y);
            let dessus = match g.nature(x, y) {
                SENTIER | GUE => [240.0, 225.0, 170.0],
                CAMP => [205.0, 175.0, 115.0],
                LIT => [150.0, 130.0, 100.0],
                // The plateau: one colour.
                _ if z == 0 => [205.0, 125.0, 75.0],
                _ => roche(x, y, z - 1),
            };
            if g.mouille(x, y, z) {
                m.face([x, y, g.eau - 1], 2, 1, EAU);
            } else if g.passable(x, y, z) {
                m.face([x, y, z - 1], 2, 1, dessus);
            }
            for (axe, cote) in [(0, 1), (0, -1), (1, 1), (1, -1)] {
                let mut n = [x, y];
                n[axe] += cote;
                // (Down to the water of the neighbour, not to its bed.)
                let voisin = if g.mouille(n[0], n[1], g.sol(n[0], n[1])) {
                    g.eau
                } else {
                    g.sol(n[0], n[1])
                };
                for zz in voisin..z {
                    if g.passable(n[0], n[1], zz) && g.bloc(x, y, zz) != VIDE {
                        m.face([x, y, zz], axe, cote, roche(x, y, zz));
                    }
                }
            }
        }
    }
    // What was put over the rock, and the walls of what was dug in it.
    for (p, bloc) in g.poses() {
        // The walls of a tunnel: the rock around it, seen from inside.
        if bloc == VIDE {
            for axe in 0..3 {
                for cote in [1, -1] {
                    let mut n = p;
                    n[axe] += cote;
                    if !g.passable(n[0], n[1], n[2]) {
                        m.face(n, axe, -cote, roche(n[0], n[1], n[2]).map(|e| e * 0.6));
                    }
                }
            }
            continue;
        }
        let base = match bloc {
            ROCHE => roche(p[0], p[1], p[2]),
            PLANCHE => [200.0, 158.0, 98.0],
            RAMBARDE => [150.0, 112.0, 70.0],
            _ => continue,
        };
        for axe in 0..3 {
            for cote in [1, -1] {
                let mut n = p;
                n[axe] += cote;
                if g.passable(n[0], n[1], n[2]) && g.bloc(n[0], n[1], n[2]) != VIDE {
                    m.face(p, axe, cote, base);
                }
            }
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Forme, generer};

    /// Every face is turned toward the air (or the water) it bounds.
    #[test]
    fn faces_look_into_the_air() {
        let forme = Forme {
            emprise: 80.0,
            profondeur: 40.0,
            largeur: 30.0,
            ..Forme::default()
        };
        let c = generer(&forme, 1);
        let m = mailler(&c);
        assert!(m.indices.len() > 6 * 161 * 161);
        let sommet = |i: u32| [0, 1, 2].map(|k| m.sommets[i as usize * 3 + k] as f32);
        for t in m.indices.chunks(6) {
            let (a, b, d) = (sommet(t[0]), sommet(t[1]), sommet(t[2]));
            let (e1, e2) = (
                [0, 1, 2].map(|k| b[k] - a[k]),
                [0, 1, 2].map(|k| d[k] - a[k]),
            );
            let normale = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            let vers = [0, 1, 2].map(|k| ((a[k] + d[k]) / 2.0 + normale[k] * 0.5).floor() as i32);
            assert!(
                c.grille.passable(vers[0], vers[1], vers[2]),
                "face vers {vers:?}"
            );
        }
    }
}
