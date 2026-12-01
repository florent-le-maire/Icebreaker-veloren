//! Icebreaker: the shape of the canyons (jalon CY,
//! `docs/icebreaker/PLAN-CANYON.md`). From a seed and the settings of a profile
//! (`Forme`), `generer` cuts a canyon in a plateau, in a grid of blocks around
//! its middle: a river that winds at the bottom, and from it to the plateau
//! terraces (a flat, a slope, then a cliff), with buttes left standing in the
//! gorge.
//!
//! No dependency on Veloren, as `icebreaker-foret` (the noise and the preset
//! writing are those of `icebreaker-caverne`): the game and the workshop page
//! (`web/index.html`, through WebAssembly) run the same code.

pub mod grille;

pub use grille::Grille;
use grille::{LIT, ROC};
pub use icebreaker_caverne::Champ;
use icebreaker_caverne::bruit::{Alea, bruit2, fbm3};
use serde::Deserialize;
use std::{collections::BTreeMap, f32::consts::TAU};

/// Declares `Forme` (every setting is a number), its defaults and the table
/// the workshop builds its sliders from: key: default, min, max, step, label.
/// (The same as `forme!` of `icebreaker-caverne`.)
macro_rules! forme {
    ($( $groupe:literal { $( $cle:ident : $def:expr, $min:expr, $max:expr, $pas:expr, $lib:literal; )* } )*) => {
        /// The settings of a canyon shape (a profile of
        /// `assets/icebreaker/canyons/formes.ron`).
        #[derive(Clone, Debug, PartialEq, Deserialize)]
        #[serde(default, deny_unknown_fields)]
        pub struct Forme { $($( pub $cle: f32, )*)* }

        impl Default for Forme {
            fn default() -> Self { Self { $($( $cle: $def, )*)* } }
        }

        pub const CHAMPS: &[Champ] = &[ $($( Champ {
            cle: stringify!($cle), groupe: $groupe, libelle: $lib, min: $min, max: $max, pas: $pas, defaut: $def,
        }, )*)* ];

        impl Forme {
            /// The settings in the order of `CHAMPS`.
            pub fn valeurs(&self) -> Vec<f32> { vec![ $($( self.$cle, )*)* ] }

            /// From values in the order of `CHAMPS` (the missing ones keep their default).
            pub fn depuis_valeurs(valeurs: &[f32]) -> Self {
                let mut forme = Self::default();
                let mut valeurs = valeurs.iter();
                $($( if let Some(v) = valeurs.next() { forme.$cle = *v; } )*)*
                forme
            }
        }
    };
}

forme! {
    "Canyon" {
        emprise: 150.0, 80.0, 250.0, 10.0, "Emprise (blocs de chaque côté du centre)";
        profondeur: 100.0, 30.0, 200.0, 5.0, "Profondeur, du plateau au lit de la rivière";
        largeur: 70.0, 30.0, 150.0, 5.0, "Largeur, de la rivière au bord du plateau";
        decoupe: 0.4, 0.0, 1.0, 0.01, "Découpe des parois (0 : lisses)";
    }
    "Terrasses" {
        terrasses: 4.0, 1.0, 8.0, 1.0, "Nombre de terrasses";
        replat: 0.45, 0.1, 0.8, 0.01, "Part de replat dans une terrasse";
        talus: 0.35, 0.0, 0.8, 0.01, "Part de talus dans la hauteur d'une terrasse (le reste : falaise)";
    }
    "Rivière" {
        meandres: 0.5, 0.0, 1.0, 0.01, "Méandres";
        lit: 5.0, 2.0, 12.0, 1.0, "Demi-largeur du lit";
        riviere: 1.0, 0.0, 3.0, 1.0, "Hauteur d'eau (0 : à sec)";
        affluents: 3.0, 0.0, 6.0, 1.0, "Canyons latéraux";
        affluent_longueur: 0.6, 0.2, 1.0, 0.01, "Longueur des canyons latéraux";
    }
    "Buttes" {
        buttes: 3.0, 0.0, 10.0, 1.0, "Nombre de buttes dans la gorge";
        butte_rayon: 10.0, 4.0, 30.0, 1.0, "Rayon de leur sommet";
    }
}

impl Forme {
    /// Every setting within its bounds.
    pub fn bornee(&self) -> Self {
        let valeurs: Vec<f32> = self
            .valeurs()
            .iter()
            .zip(CHAMPS)
            .map(|(v, c)| if v.is_finite() { v.clamp(c.min, c.max) } else { c.defaut })
            .collect();
        Self::depuis_valeurs(&valeurs)
    }

    /// The settings as a block of `formes.ron`.
    pub fn vers_ron(&self) -> String {
        let mut text = String::from("(\n");
        let mut groupe = "";
        for (champ, valeur) in CHAMPS.iter().zip(self.valeurs()) {
            if champ.groupe != groupe {
                groupe = champ.groupe;
                text += &format!("    // {groupe}\n");
            }
            text += &format!("    {}: {:?},\n", champ.cle, valeur);
        }
        text + ")"
    }
}

/// A profile: a shape and its weight in the draw.
#[derive(Clone, Debug, Deserialize)]
pub struct Profil {
    pub poids: f32,
    pub forme: Forme,
}

/// `assets/icebreaker/canyons/formes.ron`: the profiles, by name.
#[derive(Clone, Debug, Deserialize)]
pub struct Formes {
    pub profils: BTreeMap<String, Profil>,
}

impl Formes {
    pub fn lire(text: &str) -> Result<Self, String> {
        let formes: Self = ron::from_str(text).map_err(|e| format!("formes.ron illisible : {e}"))?;
        if formes.profils.is_empty() || formes.profils.values().all(|p| p.poids <= 0.0) {
            return Err("formes.ron : au moins un profil de poids > 0".into());
        }
        Ok(formes)
    }

    /// The profile of a canyon: the one asked for, or one drawn by the seed.
    pub fn tirer(&self, graine: u64, voulu: Option<&str>) -> (&str, &Forme) {
        if let Some((nom, profil)) = voulu.and_then(|v| self.profils.get_key_value(v)) {
            return (nom, &profil.forme);
        }
        let total: f32 = self.profils.values().map(|p| p.poids.max(0.0)).sum();
        let mut tirage = Alea::new(graine ^ 0xca27).unite() * total;
        for (nom, profil) in &self.profils {
            tirage -= profil.poids.max(0.0);
            if tirage < 0.0 && profil.poids > 0.0 {
                return (nom, &profil.forme);
            }
        }
        let (nom, profil) = self.profils.iter().rfind(|(_, p)| p.poids > 0.0).expect("checked by lire");
        (nom, &profil.forme)
    }
}

/// A butte left standing in the gorge.
#[derive(Clone, Debug)]
pub struct Butte {
    /// The middle of its top, a block one stands in.
    pub centre: [i32; 3],
    /// How far its flat top goes.
    pub rayon: i32,
}

/// How many colours the strata of the rock have.
pub const STRATES: u8 = 8;
/// Their colours in the workshop and the drawings (the game has its own, in
/// `assets/icebreaker/canyons/canyon.ron`).
pub const TEINTES: [[u8; 3]; STRATES as usize] = [
    [178, 84, 52],
    [201, 112, 66],
    [224, 152, 96],
    [156, 70, 50],
    [214, 176, 128],
    [190, 96, 70],
    [232, 196, 150],
    [140, 82, 68],
];

/// A generated canyon, in blocks around its middle (0, 0), z up; the plateau
/// is at 0.
#[derive(Clone)]
pub struct Canyon {
    pub grille: Grille,
    /// The river, a point every other block, from its spring to its end.
    pub riviere: Vec<[f32; 2]>,
    /// The side canyons, from the river to their head.
    pub affluents: Vec<Vec<[f32; 2]>>,
    pub buttes: Vec<Butte>,
    /// The height of the flat of each terrace, the bank of the river first.
    pub paliers: Vec<i32>,
    /// The colour of the rock at each height, from the bottom of the grid.
    strates: Vec<u8>,
    bruit: u32,
    pub resume: String,
}

impl Canyon {
    /// The colour (under `STRATES`) of the rock of a block: layers that
    /// follow the height and roll a little.
    pub fn strate(&self, x: i32, y: i32, z: i32) -> u8 {
        let roulis = (2.0 * bruit2(x as f32 / 50.0, y as f32 / 50.0, self.bruit ^ 0x57a7)).round() as i32;
        let i = (z + roulis - self.grille.min[2]).clamp(0, self.strates.len() as i32 - 1);
        self.strates[i as usize]
    }
}

/// Generates the canyon of `graine`.
pub fn generer(forme: &Forme, graine: u64) -> Canyon { essayer(&forme.bornee(), graine) }

/// Blocks of plateau kept between the canyon and the edge of the grid.
const BORD: f32 = 3.0;
/// How much steeper than the walls of the canyon the sides of a butte are.
const RAIDEUR: f32 = 3.0;

fn essayer(f: &Forme, graine: u64) -> Canyon {
    let s = (graine as u32) ^ ((graine >> 32) as u32);
    let (e, w) = (f.emprise, f.largeur);
    let bord = e as i32;
    let cote = 2 * bord + 1;
    let p = f.profondeur.round() as i32;
    let eau = f.riviere.round() as i32;
    let terrasses = f.terrasses.round() as i32;

    // The river: across the canyon, winding around a straight line. (A draw
    // of its own for each part, so that a slider does not reshuffle the rest.)
    let mut rng = Alea::new(graine ^ 0x71f1);
    let cap = rng.entre(0.0, TAU);
    let ecart = |t: f32, s: u32, ampleur: f32| ampleur * (bruit2(t / 60.0, 3.1, s) + 0.4 * bruit2(t / 23.0, 9.7, s ^ 0x51)) / 1.4;
    let ligne = |de: [f32; 2], cap: f32, t: f32, ecart: f32| {
        [de[0] + t * cap.cos() - ecart * cap.sin(), de[1] + t * cap.sin() + ecart * cap.cos()]
    };
    let riviere: Vec<[f32; 2]> = (0..=(0.7 * e) as i32)
        .map(|i| {
            let t = -0.7 * e + 2.0 * i as f32;
            ligne([0.0, 0.0], cap, t, ecart(t, s, f.meandres * 0.3 * e))
        })
        .collect();
    // The side canyons: from a point of the river, away from it; their floor
    // rises toward their head.
    let mut rng = Alea::new(graine ^ 0xaff1);
    let mut affluents: Vec<Vec<[f32; 2]>> = Vec::new();
    // Every point water runs along, and how much farther from the river it counts.
    let mut cours: Vec<([f32; 2], f32)> = riviere.iter().map(|q| (*q, 0.0)).collect();
    for n in 0..f.affluents.round() as u32 {
        let de = riviere[(riviere.len() as f32 * rng.entre(0.15, 0.85)) as usize];
        let vers = cap + if n % 2 == 0 { 1.0 } else { -1.0 } * (TAU / 4.0 + rng.entre(-0.5, 0.5));
        // (Longer than the canyon is wide: it cuts into the plateau.)
        let long = w * (0.8 + 1.5 * f.affluent_longueur) * rng.entre(0.7, 1.0);
        let points: Vec<[f32; 2]> = (0..=(long / 2.0) as i32)
            .map(|k| {
                let t = 2.0 * k as f32;
                ligne(de, vers, t, ecart(t, s ^ (n + 1).wrapping_mul(0x9e37), f.meandres * 0.25 * long) * (t / 20.0).min(1.0))
            })
            .take_while(|q| q[0].hypot(q[1]) < 0.75 * e)
            .collect();
        cours.extend(points.iter().enumerate().map(|(k, q)| (*q, 2.0 * k as f32 / long * 0.7 * w)));
        affluents.push(points);
    }

    // How high a column is between the river (0) and the plateau (1 and
    // more), and how far it is from the river itself. `buttes`: the middle of
    // each, the radius of its top and how high it is.
    let niveau = |x: f32, y: f32, buttes: &[([f32; 2], f32, f32)]| {
        let (mut d, mut riv) = (f32::MAX, f32::MAX);
        for (q, plus) in &cours {
            let l = (q[0] - x).hypot(q[1] - y);
            if *plus == 0.0 {
                riv = riv.min(l);
            }
            d = d.min(l + plus);
        }
        // The walls are ragged.
        let d = d * (1.0 + 0.5 * f.decoupe * fbm3([x / 45.0, y / 45.0, 0.5], s ^ 0xdec0, 0.5))
            + f.decoupe * 5.0 * bruit2(x / 13.0, y / 13.0, s ^ 0xd1);
        // (From the edge of the bed: the bank keeps its flat.)
        let mut u = ((d - f.lit) / w).max(0.0);
        for (c, rayon, haut) in buttes {
            let l = (c[0] - x).hypot(c[1] - y) * (1.0 + 0.5 * f.decoupe * bruit2(x / 14.0, y / 14.0, s ^ 0xb0));
            u = u.max(haut - RAIDEUR * (l - rayon).max(0.0) / w);
        }
        // The canyon closes before the edge, sooner here and there.
        let loin = x.hypot(y) * (1.0 + 0.06 * f.decoupe * (1.0 + bruit2(x / 40.0, y / 40.0, s ^ 0xc105)));
        (u.max(1.0 - (e - BORD - loin) / (0.2 * e)), riv)
    };

    // The buttes: in the gorge, away from the river and from each other.
    let mut rng = Alea::new(graine ^ 0xb077);
    let mut hautes: Vec<([f32; 2], f32, f32)> = Vec::new();
    for _ in 0..200 {
        if hautes.len() >= f.buttes.round() as usize {
            break;
        }
        let (angle, loin) = (rng.entre(0.0, TAU), rng.entre(0.0, 0.65 * e));
        let (c, rayon) = ([loin * angle.cos(), loin * angle.sin()], f.butte_rayon * rng.entre(0.7, 1.3));
        let haut = rng.entre(0.3, 0.7);
        let (u, riv) = niveau(c[0], c[1], &[]);
        if (0.2..0.85).contains(&u)
            && riv > f.lit + rayon + 6.0
            && hautes.iter().all(|(o, r, _)| (o[0] - c[0]).hypot(o[1] - c[1]) > 2.0 * (r + rayon))
        {
            hautes.push((c, rayon, (u + haut).min(1.0)));
        }
    }

    // The terraces: from the bank, a flat, a slope, then a cliff up to the next one.
    let berge = eau - p;
    let marche = (p - eau) as f32 / terrasses as f32;
    let hauteur = |u: f32| {
        if u >= 1.0 {
            return 0;
        }
        let v = u * terrasses as f32;
        let (palier, dans) = (v.floor(), v.fract());
        let talus = if dans < f.replat { 0.0 } else { f.talus * (dans - f.replat) / (1.0 - f.replat) };
        berge + ((palier + talus) * marche).round() as i32
    };
    let paliers: Vec<i32> = (0..terrasses).map(|i| berge + (i as f32 * marche).round() as i32).collect();

    let mut sol = vec![0; (cote * cote) as usize];
    let mut nature = vec![ROC; sol.len()];
    for iy in 0..cote {
        for ix in 0..cote {
            let (x, y) = ((ix - bord) as f32, (iy - bord) as f32);
            if x.hypot(y) >= e - BORD {
                continue;
            }
            let i = (iy * cote + ix) as usize;
            let (u, riv) = niveau(x, y, &hautes);
            if riv < f.lit {
                (sol[i], nature[i]) = (-p, LIT);
            } else {
                sol[i] = hauteur(u);
            }
        }
    }
    let grille = Grille::new(bord, -p - 2, 8, berge, sol, nature);
    let buttes: Vec<Butte> = hautes
        .iter()
        .map(|(c, rayon, _)| {
            let (x, y) = (c[0].round() as i32, c[1].round() as i32);
            Butte { centre: [x, y, grille.sol(x, y)], rayon: *rayon as i32 }
        })
        .collect();

    // The strata: layers of 2 to 7 blocks, never twice the same colour in a row.
    let mut rng = Alea::new(graine ^ 0x57a7);
    let mut strates = Vec::new();
    let mut couleur = rng.indice(STRATES as usize) as u8;
    while strates.len() < grille.taille[2] as usize {
        couleur = (couleur + 1 + rng.indice(STRATES as usize - 1) as u8) % STRATES;
        strates.extend(std::iter::repeat_n(couleur, 2 + rng.indice(6)));
    }

    let resume = format!(
        "profondeur {p}, {terrasses} terrasse(s), {} butte(s), {} canyon(s) latéral(aux)",
        buttes.len(),
        affluents.len()
    );
    Canyon { grille, riviere, affluents, buttes, paliers, strates, bruit: s, resume }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn petit() -> Forme { Forme { emprise: 90.0, profondeur: 60.0, largeur: 40.0, terrasses: 3.0, ..Forme::default() } }

    /// Every column of the grid.
    fn colonnes(g: &Grille) -> impl Iterator<Item = (i32, i32)> + '_ {
        let (min, max) = (g.min, g.max());
        (min[1]..max[1]).flat_map(move |y| (min[0]..max[0]).map(move |x| (x, y)))
    }

    #[test]
    fn same_seed_same_canyon() {
        let (a, b) = (generer(&petit(), 7), generer(&petit(), 7));
        assert!(a.grille == b.grille && a.resume == b.resume);
        assert!(generer(&petit(), 8).grille != a.grille);
    }

    /// From the plateau (0) to the bed of the river: the depth asked for.
    #[test]
    fn the_depth_follows_its_setting() {
        for profondeur in [40.0, 120.0, 200.0] {
            let c = generer(&Forme { profondeur, ..petit() }, 3);
            let sols: Vec<i32> = colonnes(&c.grille).map(|(x, y)| c.grille.sol(x, y)).collect();
            assert_eq!(*sols.iter().min().unwrap(), -(profondeur as i32));
            assert_eq!(*sols.iter().max().unwrap(), 0);
        }
    }

    /// The canyon closes before the edge: the plateau is all around.
    #[test]
    fn the_plateau_surrounds_the_canyon() {
        for graine in 0..4 {
            let c = generer(&petit(), graine);
            let g = &c.grille;
            let (min, max) = (g.min, g.max());
            let au_bord = |x: i32, y: i32| x == min[0] || y == min[1] || x == max[0] - 1 || y == max[1] - 1;
            assert!(colonnes(g).filter(|(x, y)| au_bord(*x, *y)).all(|(x, y)| g.sol(x, y) == 0), "graine {graine}");
            assert!(colonnes(g).any(|(x, y)| g.sol(x, y) < -30), "graine {graine}");
        }
    }

    /// As many terraces as asked, each with a flat one can camp on.
    #[test]
    fn the_terraces_follow_their_setting() {
        for terrasses in [2.0, 5.0] {
            let c = generer(&Forme { terrasses, buttes: 0.0, ..petit() }, 5);
            assert_eq!(c.paliers.len(), terrasses as usize);
            assert!(c.paliers.windows(2).all(|p| p[0] < p[1]) && *c.paliers.last().unwrap() < 0);
            for palier in &c.paliers {
                let plat = colonnes(&c.grille).filter(|(x, y)| c.grille.sol(*x, *y) == *palier).count();
                assert!(plat >= 60, "{terrasses} terrasses, palier {palier} : {plat} colonnes");
            }
        }
    }

    /// The river runs at the bottom, through the canyon, under its water.
    #[test]
    fn the_river_runs_at_the_bottom() {
        let c = generer(&Forme { riviere: 2.0, ..petit() }, 2);
        let g = &c.grille;
        let longueur: f32 = c.riviere.windows(2).map(|p| (p[0][0] - p[1][0]).hypot(p[0][1] - p[1][1])).sum();
        assert!(longueur >= 90.0, "{longueur}");
        for p in &c.riviere {
            let (x, y) = (p[0].round() as i32, p[1].round() as i32);
            assert_eq!((g.sol(x, y), g.nature(x, y)), (-60, LIT));
            assert!(g.mouille(x, y, -60) && g.mouille(x, y, -59) && !g.mouille(x, y, -58));
        }
        // The bank is over the water.
        assert_eq!((g.eau, c.paliers[0]), (-58, -58));
        let sec = generer(&Forme { riviere: 0.0, ..petit() }, 2);
        assert!(colonnes(&sec.grille).all(|(x, y)| !sec.grille.mouille(x, y, sec.grille.sol(x, y))));
    }

    /// A butte stands over the gorge around it.
    #[test]
    fn buttes_stand_in_the_gorge() {
        let c = generer(&Forme { buttes: 5.0, butte_rayon: 6.0, ..petit() }, 4);
        assert!(!c.buttes.is_empty());
        for b in &c.buttes {
            let [x, y, z] = b.centre;
            assert_eq!(c.grille.sol(x, y), z);
            let r = 4 * b.rayon;
            let bas = (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (dx, dy))).map(|(dx, dy)| c.grille.sol(x + dx, y + dy));
            assert!(bas.min().unwrap() <= z - 5, "butte {b:?}");
        }
        assert!(generer(&Forme { buttes: 0.0, ..petit() }, 4).buttes.is_empty());
    }

    /// The rock is layered: several colours from the bottom to the plateau.
    #[test]
    fn the_rock_is_layered() {
        let c = generer(&petit(), 1);
        let couleurs: Vec<u8> = (-60..0).map(|z| c.strate(0, 0, z)).collect();
        assert!(couleurs.iter().all(|s| *s < STRATES));
        let mut vues = couleurs.clone();
        vues.sort();
        vues.dedup();
        assert!(vues.len() >= 3, "{couleurs:?}");
        // A layer is more than one block thick.
        assert!(couleurs.windows(2).filter(|w| w[0] != w[1]).count() <= 30);
    }

    #[test]
    fn settings_round_trip() {
        let forme = Forme { talus: 0.6, terrasses: 3.0, ..Forme::default() };
        let relue: Forme = ron::from_str(&forme.vers_ron()).unwrap();
        assert_eq!(relue, forme);
        assert_eq!(Forme::depuis_valeurs(&forme.valeurs()), forme);
        assert_eq!(Forme { emprise: 9000.0, decoupe: f32::NAN, ..Forme::default() }.bornee(), Forme {
            emprise: 250.0,
            ..Forme::default()
        });
    }
}
