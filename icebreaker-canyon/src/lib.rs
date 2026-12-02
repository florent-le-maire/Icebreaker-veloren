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
pub mod maillage;
pub mod presets;
#[cfg(target_arch = "wasm32")] mod wasm;

pub use grille::Grille;
use grille::{AIR, CAMP, GUE, LIT, PLANCHE, RAMBARDE, ROC, ROCHE, SENTIER, VIDE};
pub use icebreaker_caverne::Champ;
use icebreaker_caverne::bruit::{Alea, bruit2, fbm3};
use serde::Deserialize;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap, VecDeque},
    f32::consts::TAU,
};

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
        emprise: 150.0, 80.0, 500.0, 10.0, "Emprise (blocs de chaque côté du centre)";
        profondeur: 100.0, 30.0, 200.0, 5.0, "Profondeur, du plateau au lit de la rivière";
        largeur: 70.0, 30.0, 300.0, 5.0, "Largeur, de la rivière au bord du plateau";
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
        affluents: 3.0, 0.0, 12.0, 1.0, "Canyons latéraux";
        affluent_longueur: 0.6, 0.2, 1.0, 0.01, "Longueur des canyons latéraux";
    }
    "Buttes" {
        buttes: 3.0, 0.0, 20.0, 1.0, "Nombre de buttes dans la gorge";
        butte_rayon: 10.0, 4.0, 30.0, 1.0, "Rayon de leur sommet";
    }
    "Camps" {
        camps: 5.0, 2.0, 20.0, 1.0, "Nombre de camps (avec l'arrivée et le fond)";
        camp_rayon: 8.0, 5.0, 16.0, 1.0, "Rayon";
        camp_ecart: 35.0, 15.0, 100.0, 1.0, "Écart minimal entre deux camps";
    }
    "Sentiers" {
        descentes: 2.0, 0.0, 6.0, 1.0, "Descentes en lacets le long des parois";
        descente_pente: 0.7, 0.4, 1.0, 0.05, "Pente des lacets (1 : une marche par bloc)";
        sentier_largeur: 1.0, 1.0, 3.0, 1.0, "Demi-largeur des sentiers";
        boucles: 1.0, 0.0, 4.0, 1.0, "Boucles (sentiers en plus)";
    }
    "Ponts" {
        ponts: 0.5, 0.0, 1.0, 0.01, "Part de ponts de corde (0 : aucun, 1 : tous les ponts possibles)";
        pont_longueur: 40.0, 10.0, 100.0, 1.0, "Longueur maximale";
    }
    "Arches et tunnels" {
        arches: 0.5, 0.0, 1.0, 0.01, "Part des ponts courts qui sont une arche de roche";
        tunnels: 0.5, 0.0, 1.0, 0.01, "Part de tunnels (0 : aucun, 1 : tous les tunnels possibles)";
        tunnel_longueur: 24.0, 8.0, 40.0, 1.0, "Longueur maximale d'un tunnel";
    }
}

impl Forme {
    /// Every setting within its bounds.
    pub fn bornee(&self) -> Self {
        let valeurs: Vec<f32> = self
            .valeurs()
            .iter()
            .zip(CHAMPS)
            .map(|(v, c)| {
                if v.is_finite() {
                    v.clamp(c.min, c.max)
                } else {
                    c.defaut
                }
            })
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
        let formes: Self =
            ron::from_str(text).map_err(|e| format!("formes.ron illisible : {e}"))?;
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
        let (nom, profil) = self
            .profils
            .iter()
            .rfind(|(_, p)| p.poids > 0.0)
            .expect("checked by lire");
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Genre {
    /// Where one arrives, on the plateau, at the rim.
    Arrivee,
    Camp,
    /// On the bank of the river, the farthest from the arrival: the chief.
    Fond,
}

/// A flat where a group camps.
#[derive(Clone, Debug)]
pub struct Camp {
    /// Its middle, a block one stands in.
    pub centre: [i32; 3],
    pub rayon: i32,
    pub genre: Genre,
}

/// A rope bridge over the void, between two edges at the same height (a
/// block apart at most).
#[derive(Clone, Debug)]
pub struct Pont {
    /// Its ends: blocks of the ground one stands in.
    pub a: [i32; 3],
    pub b: [i32; 3],
    /// The blocks one stands in on its deck, from `a` to `b`.
    pub tablier: Vec<[i32; 3]>,
    /// Icebreaker CY.5: an arch of rock, not planks: no rail, one walks over
    /// it and under it.
    pub arche: bool,
}

/// Icebreaker CY.5: a tunnel through the rock, three blocks high.
#[derive(Clone, Debug)]
pub struct Tunnel {
    /// Its ends: blocks of the ground one stands in, outside.
    pub a: [i32; 3],
    pub b: [i32; 3],
    /// The blocks one stands in inside, from `a` to `b`.
    pub galerie: Vec<[i32; 3]>,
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
    /// The arrival first.
    pub camps: Vec<Camp>,
    /// The trails between camps, block by block (where one stands).
    pub sentiers: Vec<Vec<[i32; 3]>>,
    /// Blocks of rock the trails had to cut or to fill.
    pub taille: u32,
    pub ponts: Vec<Pont>,
    pub tunnels: Vec<Tunnel>,
    /// Where one arrives: the middle of the first camp.
    pub depart: [i32; 3],
    /// Whether every camp is reached on foot from the arrival (and back).
    pub praticable: bool,
    /// Seeds tried for that (1: the first one was right).
    pub essais: u32,
    pub resume: String,
}

impl Canyon {
    /// The camp at the bottom of the canyon.
    pub fn fond(&self) -> usize {
        self.camps
            .iter()
            .position(|c| c.genre == Genre::Fond)
            .unwrap_or(0)
    }

    /// The colour (under `STRATES`) of the rock of a block: layers that
    /// follow the height and roll a little.
    pub fn strate(&self, x: i32, y: i32, z: i32) -> u8 {
        let roulis =
            (2.0 * bruit2(x as f32 / 50.0, y as f32 / 50.0, self.bruit ^ 0x57a7)).round() as i32;
        let i = (z + roulis - self.grille.min[2]).clamp(0, self.strates.len() as i32 - 1);
        self.strates[i as usize]
    }
}

/// Seeds tried for a canyon one walks whole.
const ESSAIS: u64 = 12;

/// Generates the canyon of `graine`.
pub fn generer(forme: &Forme, graine: u64) -> Canyon {
    let forme = forme.bornee();
    let mut dernier = None;
    for essai in 0..ESSAIS {
        let mut canyon = essayer(
            &forme,
            graine.wrapping_add(essai.wrapping_mul(0x9e37_79b9_7f4a_7c15)),
        );
        canyon.essais = essai as u32 + 1;
        if canyon.praticable {
            return canyon;
        }
        dernier = Some(canyon);
    }
    dernier.expect("ESSAIS is at least 1")
}

/// Whether one stands in this block: room for the body, and something under
/// the feet.
pub fn debout(g: &Grille, x: i32, y: i32, z: i32) -> bool {
    g.passable(x, y, z) && g.passable(x, y, z + 1) && !g.passable(x, y, z - 1)
}

/// The blocks one stands in, walking from `depart`: steps of one block up or
/// down. Every move can be walked back.
pub struct Pieds(Vec<u64>);

impl Pieds {
    pub fn contient(&self, g: &Grille, p: [i32; 3]) -> bool {
        g.indice(p[0], p[1], p[2])
            .is_some_and(|i| self.0[i >> 6] >> (i & 63) & 1 == 1)
    }
}

pub fn marcher(g: &Grille, depart: [i32; 3]) -> Pieds {
    let mut vus = vec![0u64; g.nombre().div_ceil(64)];
    let mut file = VecDeque::new();
    let mut voir = |p: [i32; 3], file: &mut VecDeque<[i32; 3]>| {
        if let Some(i) = g.indice(p[0], p[1], p[2])
            && vus[i >> 6] >> (i & 63) & 1 == 0
        {
            vus[i >> 6] |= 1 << (i & 63);
            file.push_back(p);
        }
    };
    if debout(g, depart[0], depart[1], depart[2]) {
        voir(depart, &mut file);
    }
    while let Some([x, y, z]) = file.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            for dz in [0, 1, -1] {
                let (nx, ny, nz) = (x + dx, y + dy, z + dz);
                // Room for the head while stepping up or down.
                let tete = match dz {
                    1 => g.passable(x, y, z + 2),
                    -1 => g.passable(nx, ny, z + 1),
                    _ => true,
                };
                if tete && debout(g, nx, ny, nz) {
                    voir([nx, ny, nz], &mut file);
                }
            }
        }
    }
    Pieds(vus)
}

/// Blocks of plateau kept between the canyon and the edge of the grid.
const BORD: f32 = 3.0;
/// How much steeper than the walls of the canyon the sides of a butte are.
const RAIDEUR: f32 = 3.0;
/// How wide the ramp of a descent is, along the top of its cliff.
const RAMPE: f32 = 3.0;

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
    let ecart = |t: f32, s: u32, ampleur: f32| {
        ampleur * (bruit2(t / 60.0, 3.1, s) + 0.4 * bruit2(t / 23.0, 9.7, s ^ 0x51)) / 1.4
    };
    let ligne = |de: [f32; 2], cap: f32, t: f32, ecart: f32| {
        [
            de[0] + t * cap.cos() - ecart * cap.sin(),
            de[1] + t * cap.sin() + ecart * cap.cos(),
        ]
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
                ligne(
                    de,
                    vers,
                    t,
                    ecart(
                        t,
                        s ^ (n + 1).wrapping_mul(0x9e37),
                        f.meandres * 0.25 * long,
                    ) * (t / 20.0).min(1.0),
                )
            })
            .take_while(|q| q[0].hypot(q[1]) < 0.75 * e)
            .collect();
        cours.extend(
            points
                .iter()
                .enumerate()
                .map(|(k, q)| (*q, 2.0 * k as f32 / long * 0.7 * w)),
        );
        affluents.push(points);
    }

    // How high a column is between the river (0) and the plateau (1 and
    // more), how far it is from the river itself, and the point of the river
    // its wall follows (none along a side canyon, on a butte, where the
    // canyon closes). `buttes`: the middle of each, the radius of its top and
    // how high it is.
    let niveau = |x: f32, y: f32, buttes: &[([f32; 2], f32, f32)]| {
        let (mut d, mut riv, mut pres) = (f32::MAX, f32::MAX, 0);
        for (i, (q, plus)) in cours.iter().enumerate() {
            let l = (q[0] - x).hypot(q[1] - y);
            if *plus == 0.0 {
                riv = riv.min(l);
            }
            if l + plus < d {
                (d, pres) = (l + plus, i);
            }
        }
        // The walls are ragged.
        let d = d * (1.0 + 0.5 * f.decoupe * fbm3([x / 45.0, y / 45.0, 0.5], s ^ 0xdec0, 0.5))
            + f.decoupe * 5.0 * bruit2(x / 13.0, y / 13.0, s ^ 0xd1);
        // (From the edge of the bed: the bank keeps its flat.)
        let paroi = ((d - f.lit) / w).max(0.0);
        let mut u = paroi;
        for (c, rayon, haut) in buttes {
            let l = (c[0] - x).hypot(c[1] - y)
                * (1.0 + 0.5 * f.decoupe * bruit2(x / 14.0, y / 14.0, s ^ 0xb0));
            u = u.max(haut - RAIDEUR * (l - rayon).max(0.0) / w);
        }
        // The canyon closes before the edge, sooner here and there.
        let loin =
            x.hypot(y) * (1.0 + 0.06 * f.decoupe * (1.0 + bruit2(x / 40.0, y / 40.0, s ^ 0xc105)));
        let u = u.max(1.0 - (e - BORD - loin) / (0.2 * e));
        (u, riv, (u == paroi && pres < riviere.len()).then_some(pres))
    };

    // The buttes: in the gorge, away from the river and from each other.
    let mut rng = Alea::new(graine ^ 0xb077);
    let mut hautes: Vec<([f32; 2], f32, f32)> = Vec::new();
    for _ in 0..200 {
        if hautes.len() >= f.buttes.round() as usize {
            break;
        }
        let (angle, loin) = (rng.entre(0.0, TAU), rng.entre(0.0, 0.65 * e));
        let (c, rayon) = (
            [loin * angle.cos(), loin * angle.sin()],
            f.butte_rayon * rng.entre(0.7, 1.3),
        );
        let haut = rng.entre(0.3, 0.7);
        let (u, riv, _) = niveau(c[0], c[1], &[]);
        if (0.2..0.85).contains(&u)
            && riv > f.lit + rayon + 6.0
            && hautes
                .iter()
                .all(|(o, r, _)| (o[0] - c[0]).hypot(o[1] - c[1]) > 2.0 * (r + rayon))
        {
            hautes.push((c, rayon, (u + haut).min(1.0)));
        }
    }

    // The terraces: from the bank, a flat, a slope, then a cliff up to the next
    // one.
    let berge = eau - p;
    let marche = (p - eau) as f32 / terrasses as f32;
    let hauteur = |u: f32| {
        if u >= 1.0 {
            return 0;
        }
        let v = u * terrasses as f32;
        let (palier, dans) = (v.floor(), v.fract());
        let talus = if dans < f.replat {
            0.0
        } else {
            f.talus * (dans - f.replat) / (1.0 - f.replat)
        };
        berge + ((palier + talus) * marche).round() as i32
    };
    let paliers: Vec<i32> = (0..terrasses)
        .map(|i| berge + (i as f32 * marche).round() as i32)
        .collect();

    // The descents: where, along the river, a ramp climbs each cliff of one
    // side, one way then the other: the top of one faces the foot of the next.
    let mut rng = Alea::new(graine ^ 0xde5c);
    let nombre = f.descentes.round() as usize;
    let descentes: Vec<(f32, bool)> = (0..nombre)
        .map(|j| {
            (
                2.0 * riviere.len() as f32 * (0.2 + 0.6 * (j as f32 + rng.unite()) / nombre as f32),
                j % 2 == 0,
            )
        })
        .collect();
    // The ramp of a descent in a column over the cliff `falaise` (1: the
    // lowest), `pos` blocks along the river, on its left or not: how high.
    let rampe = |falaise: i32, pos: f32, gauche: bool| {
        let bas = berge + (((falaise - 1) as f32 + f.talus) * marche).round() as i32;
        let haut = if falaise == terrasses {
            0
        } else {
            paliers[falaise as usize]
        };
        let long = (haut - bas) as f32 / f.descente_pente;
        descentes
            .iter()
            .filter(|(_, cote)| *cote == gauche)
            .find_map(|(milieu, _)| {
                let q = (pos - (milieu - long / 2.0)) / long.max(1.0);
                let q = if falaise % 2 == 0 { 1.0 - q } else { q };
                (0.0..=1.0)
                    .contains(&q)
                    .then(|| bas + (q * (haut - bas) as f32).round() as i32)
            })
    };

    let mut sol = vec![0; (cote * cote) as usize];
    let mut nature = vec![ROC; sol.len()];
    // How far each column is from the river.
    let mut rive = vec![f32::MAX; sol.len()];
    for iy in 0..cote {
        for ix in 0..cote {
            let (x, y) = ((ix - bord) as f32, (iy - bord) as f32);
            if x.hypot(y) >= e - BORD {
                continue;
            }
            let i = (iy * cote + ix) as usize;
            let (u, riv, pres) = niveau(x, y, &hautes);
            rive[i] = riv;
            if riv < f.lit {
                (sol[i], nature[i]) = (-p, LIT);
                continue;
            }
            sol[i] = hauteur(u);
            // A strip along the top of each cliff can be a ramp.
            let v = u * terrasses as f32;
            let falaise = v.floor() as i32;
            if let Some(k) = pres
                && (1..=terrasses).contains(&falaise)
                && (v - falaise as f32) * w / terrasses as f32 <= RAMPE
            {
                let (q, a, b) = (
                    riviere[k],
                    riviere[k.saturating_sub(1)],
                    riviere[(k + 1).min(riviere.len() - 1)],
                );
                let (tx, ty) = (b[0] - a[0], b[1] - a[1]);
                let le_long = ((x - q[0]) * tx + (y - q[1]) * ty) / tx.hypot(ty).max(1e-3);
                let gauche = tx * (y - q[1]) - ty * (x - q[0]) > 0.0;
                if let Some(z) = rampe(falaise, 2.0 * k as f32 + le_long.clamp(-1.0, 1.0), gauche) {
                    sol[i] = z;
                }
            }
        }
    }
    let mut grille = Grille::new(bord, -p - 2, 8, berge, sol, nature);
    let buttes: Vec<Butte> = hautes
        .iter()
        .map(|(c, rayon, _)| {
            let (x, y) = (c[0].round() as i32, c[1].round() as i32);
            Butte {
                centre: [x, y, grille.sol(x, y)],
                rayon: *rayon as i32,
            }
        })
        .collect();

    // The camps. The arrival: on the plateau, at the rim.
    let mut rng = Alea::new(graine ^ 0xca35);
    let rayon = f.camp_rayon.round() as i32;
    let ecart = f.camp_ecart.max(2.0 * rayon as f32 + 4.0);
    let rive = |x: i32, y: i32| rive[((y + bord) * cote + x + bord) as usize];
    let places: Vec<(i32, i32)> = (-bord..=bord)
        .flat_map(|y| (-bord..=bord).map(move |x| (x, y)))
        .filter(|(x, y)| ((x * x + y * y) as f32).sqrt() < e - BORD - rayon as f32 - 2.0)
        .collect();
    let autour = |x: i32, y: i32, r: i32| {
        let k = (r as f32 * 0.7).round() as i32;
        [
            (r, 0),
            (-r, 0),
            (0, r),
            (0, -r),
            (k, k),
            (-k, k),
            (k, -k),
            (-k, -k),
        ]
        .map(|(dx, dy)| (x + dx, y + dy))
    };
    let mut camps: Vec<Camp> = Vec::new();
    let loin_des_camps = |camps: &[Camp], x: i32, y: i32| {
        camps
            .iter()
            .all(|k| ((k.centre[0] - x) as f32).hypot((k.centre[1] - y) as f32) >= ecart)
    };
    let au_bord: Vec<(i32, i32)> = places
        .iter()
        .copied()
        .filter(|(x, y)| {
            grille.sol(*x, *y) == 0
                && autour(*x, *y, rayon)
                    .iter()
                    .chain(&autour(*x, *y, rayon / 2))
                    .all(|(a, b)| grille.sol(*a, *b) == 0)
                && autour(*x, *y, rayon + 6)
                    .iter()
                    .any(|(a, b)| grille.sol(*a, *b) < -3)
        })
        .collect();
    let (x, y) = if au_bord.is_empty() {
        (0, bord - rayon - 2)
    } else {
        au_bord[rng.indice(au_bord.len())]
    };
    camps.push(Camp {
        centre: [x, y, 0],
        rayon,
        genre: Genre::Arrivee,
    });
    // The end: on the bank, the farthest from the arrival.
    let pres_de_l_eau = |marge: f32| {
        let (de, bas) = (f.lit + rayon as f32 + 1.0, berge + (1.2 * marche) as i32);
        places
            .iter()
            .copied()
            .filter(|(x, y)| (de..de + marge).contains(&rive(*x, *y)) && grille.sol(*x, *y) <= bas)
            .max_by_key(|(x, y)| (x - camps[0].centre[0]).pow(2) + (y - camps[0].centre[1]).pow(2))
    };
    if let Some((x, y)) = pres_de_l_eau(4.0).or_else(|| pres_de_l_eau(20.0)) {
        camps.push(Camp {
            centre: [x, y, berge],
            rayon,
            genre: Genre::Fond,
        });
    }
    // The others: on the flat of a terrace, each terrace in turn.
    for n in 0..(f.camps.round() as usize).saturating_sub(2) {
        let palier = paliers[if terrasses > 1 {
            1 + n % (terrasses as usize - 1)
        } else {
            0
        }];
        let libres = |sur_le_palier: bool| -> Vec<(i32, i32)> {
            places
                .iter()
                .copied()
                .filter(|(x, y)| {
                    let z = grille.sol(*x, *y);
                    (if sur_le_palier { z == palier } else { z < 0 })
                        && autour(*x, *y, 4)
                            .iter()
                            .all(|(a, b)| grille.sol(*a, *b) >= z - 6)
                        && rive(*x, *y) > f.lit + rayon as f32 + 1.0
                        && loin_des_camps(&camps, *x, *y)
                })
                .collect()
        };
        let mut ou = libres(true);
        if ou.is_empty() {
            ou = libres(false);
        }
        if !ou.is_empty() {
            let (x, y) = ou[rng.indice(ou.len())];
            camps.push(Camp {
                centre: [x, y, grille.sol(x, y)],
                rayon,
                genre: Genre::Camp,
            });
        }
    }
    // Their flat: cut in what is higher, filled over what is a little lower.
    for camp in &camps {
        let [cx, cy, z] = camp.centre;
        disque([cx as f32, cy as f32], rayon as f32, |x, y| {
            if grille.nature(x, y) != LIT && grille.sol(x, y) >= z - 6 {
                grille.fixer_sol(x, y, z);
                grille.marquer(x, y, CAMP);
            }
        });
    }

    // The trails: the shortest tree between the camps (a step down counts
    // thrice), then some loops, the shortest first.
    let entre = |a: &Camp, b: &Camp| {
        let d = [0, 1, 2].map(|i| (a.centre[i] - b.centre[i]).abs() as f32);
        d[0].hypot(d[1]) + 3.0 * d[2]
    };
    let mut liens: Vec<(usize, usize)> = Vec::new();
    let mut relies = vec![0];
    while relies.len() < camps.len() {
        let (a, b) = relies
            .iter()
            .flat_map(|a| {
                (0..camps.len())
                    .filter(|b| !relies.contains(b))
                    .map(|b| (*a, b))
            })
            .min_by(|l, m| {
                entre(&camps[l.0], &camps[l.1]).total_cmp(&entre(&camps[m.0], &camps[m.1]))
            })
            .expect("a camp is left");
        liens.push((a, b));
        relies.push(b);
    }
    let mut autres: Vec<(usize, usize)> = (0..camps.len())
        .flat_map(|a| (a + 1..camps.len()).map(move |b| (a, b)))
        .filter(|(a, b)| !liens.contains(&(*a, *b)) && !liens.contains(&(*b, *a)))
        .collect();
    autres.sort_by(|l, m| {
        entre(&camps[l.0], &camps[l.1]).total_cmp(&entre(&camps[m.0], &camps[m.1]))
    });
    liens.extend(autres.into_iter().take(f.boucles.round() as usize));
    let (mut sentiers, mut taille) = (Vec::new(), 0);
    for (a, b) in liens {
        let (de, vers) = (camps[a].centre, camps[b].centre);
        let route = chemin(&grille, [de[0], de[1]], [vers[0], vers[1]]);
        let (sentier, coupe) = tracer(&mut grille, &route, f.sentier_largeur);
        sentiers.push(sentier);
        taille += coupe;
    }
    let depart = camps[0].centre;
    let ponts = jeter_les_ponts(&mut grille, f, graine, depart);
    let tunnels = percer_les_tunnels(&mut grille, f, graine, depart);
    let pieds = marcher(&grille, depart);
    let atteints = camps
        .iter()
        .filter(|k| pieds.contient(&grille, k.centre))
        .count();
    let praticable = atteints == camps.len() && camps.len() >= 2;

    // The strata: layers of 2 to 7 blocks, never twice the same colour in a row.
    let mut rng = Alea::new(graine ^ 0x57a7);
    let mut strates = Vec::new();
    let mut couleur = rng.indice(STRATES as usize) as u8;
    while strates.len() < grille.taille[2] as usize {
        couleur = (couleur + 1 + rng.indice(STRATES as usize - 1) as u8) % STRATES;
        strates.extend(std::iter::repeat_n(couleur, 2 + rng.indice(6)));
    }

    let resume = format!(
        "profondeur {p}, {terrasses} terrasse(s), {} butte(s), {} canyon(s) latéral(aux), {} \
         descente(s), {atteints} camp(s) atteint(s) sur {}, {} blocs de sentier, {taille} blocs \
         taillés, {} pont(s) dont {} arche(s), {} tunnel(s)",
        buttes.len(),
        affluents.len(),
        descentes.len(),
        camps.len(),
        sentiers.iter().map(Vec::len).sum::<usize>(),
        ponts.len(),
        ponts.iter().filter(|p| p.arche).count(),
        tunnels.len()
    );
    Canyon {
        grille,
        riviere,
        affluents,
        buttes,
        paliers,
        strates,
        bruit: s,
        camps,
        sentiers,
        taille,
        ponts,
        tunnels,
        depart,
        praticable,
        essais: 1,
        resume,
    }
}

/// Whether the segments `a`-`b` and `c`-`d` cross away from their ends.
fn croisent(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]) -> bool {
    let cote = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    cote(a, b, c) * cote(a, b, d) < 0.0 && cote(c, d, a) * cote(c, d, b) < 0.0
}

/// Throws rope bridges over the void: from an edge to another one at the
/// same height (a block apart at most), the shortest first, never across each
/// other nor close to each other; `ponts` keeps a part of them. One end at
/// least is reached on foot from `depart`.
fn jeter_les_ponts(g: &mut Grille, f: &Forme, graine: u64, depart: [i32; 3]) -> Vec<Pont> {
    let mut rng = Alea::new(graine ^ 0x9047);
    let mut pierre = Alea::new(graine ^ 0xa4c5);
    let (min, max) = (g.min, g.max());
    let sec = |g: &Grille, x: i32, y: i32| !matches!(g.nature(x, y), LIT | GUE);
    // Every bridge that could be: from a column at the top of a drop, straight
    // over it (or a little askew) to the first ground at its height.
    let mut possibles: Vec<(i32, [i32; 3], [i32; 3])> = Vec::new();
    for y in (min[1] + 2..max[1] - 2).step_by(2) {
        for x in (min[0] + 2..max[0] - 2).step_by(2) {
            let z = g.sol(x, y);
            if !sec(g, x, y) {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if g.sol(x + dx, y + dy) > z - 6 {
                    continue;
                }
                for biais in [-0.5, 0.0, 0.5] {
                    let cap = (dy as f32).atan2(dx as f32) + biais;
                    let mut creux = z;
                    for t in 1..=f.pont_longueur as i32 {
                        let (qx, qy) = (
                            (x as f32 + t as f32 * cap.cos()).round() as i32,
                            (y as f32 + t as f32 * cap.sin()).round() as i32,
                        );
                        let h = g.sol(qx, qy);
                        if h >= z - 1 {
                            if h <= z + 1 && t >= 8 && creux <= z - 10 && sec(g, qx, qy) {
                                possibles.push((t, [x, y, z], [qx, qy, h]));
                            }
                            break;
                        }
                        creux = creux.min(h);
                    }
                }
            }
        }
    }
    possibles.sort();
    let plat = |q: [i32; 3]| [q[0] as f32, q[1] as f32];
    let pres = |p: [i32; 3], q: [i32; 3]| (p[0] - q[0]).pow(2) + (p[1] - q[1]).pow(2) < 30 * 30;
    let mut ponts: Vec<Pont> = Vec::new();
    // The ends of the bridges already looked at, thrown or not.
    let mut vus: Vec<[i32; 3]> = Vec::new();
    // (Three rounds: a bridge can start from where another one leads.)
    for _ in 0..3 {
        let pieds = marcher(g, depart);
        let (avant, mut attente) = (ponts.len(), Vec::new());
        for (t, a, b) in std::mem::take(&mut possibles) {
            if vus.iter().any(|o| pres(a, *o) || pres(b, *o))
                || ponts
                    .iter()
                    .any(|o| croisent(plat(a), plat(b), plat(o.a), plat(o.b)))
            {
                continue;
            }
            // Its columns, from a to b, each next to the last one.
            let n = (b[0] - a[0]).abs().max((b[1] - a[1]).abs());
            let mut ligne = vec![[a[0], a[1]]];
            for i in 1..=n {
                let vers =
                    |k: usize| a[k] + ((b[k] - a[k]) as f32 * i as f32 / n as f32).round() as i32;
                let (q, d) = ([vers(0), vers(1)], ligne[ligne.len() - 1]);
                if q[0] != d[0] && q[1] != d[1] {
                    ligne.push([q[0], d[1]]);
                }
                ligne.push(q);
            }
            let fin = ligne.len() - 1;
            let hauteur = |i: usize| if 2 * i < fin { a[2] } else { b[2] };
            // (Over nothing one walks, unless far under it; nor over the river.)
            let long = ((b[0] - a[0]) as f32).hypot((b[1] - a[1]) as f32);
            let cote = [-(b[1] - a[1]) as f32 / long, (b[0] - a[0]) as f32 / long];
            let gene = |i: usize| {
                (-1..=1).any(|sens| {
                    let (x, y) = (
                        ligne[i][0] + (sens as f32 * cote[0]).round() as i32,
                        ligne[i][1] + (sens as f32 * cote[1]).round() as i32,
                    );
                    let sol = g.sol(x, y);
                    (sens == 0 && sol > hauteur(i))
                        || !sec(g, x, y)
                        || (matches!(g.nature(x, y), SENTIER | CAMP) && sol > hauteur(i) - 6)
                })
            };
            if (1..fin).any(gene) {
                continue;
            }
            if !(pieds.contient(g, a) || pieds.contient(g, b)) {
                attente.push((t, a, b));
                continue;
            }
            vus.extend([a, b]);
            // (A draw for each bridge that could be thrown: a slider does not reshuffle the
            // others.)
            if !rng.chance(f.ponts) {
                continue;
            }
            // Icebreaker CY.5: a short one can be an arch of rock, thicker at its ends.
            let arche = pierre.chance(f.arches) && fin <= 18;
            let mut tablier = Vec::new();
            for i in 1..fin {
                let ([x, y], z) = (ligne[i], hauteur(i));
                tablier.push([x, y, z]);
                if arche {
                    let epais =
                        2 + (2.0 * (2.0 * i as f32 / fin as f32 - 1.0).powi(2)).round() as i32;
                    for sens in [0.0, 1.0, -1.0] {
                        let (cx, cy) = (
                            x + (sens * cote[0]).round() as i32,
                            y + (sens * cote[1]).round() as i32,
                        );
                        for zz in (z - epais).max(g.sol(cx, cy))..z {
                            if g.bloc(cx, cy, zz) == AIR {
                                g.poser(cx, cy, zz, ROCHE);
                            }
                        }
                    }
                    continue;
                }
                if g.sol(x, y) < z {
                    g.poser(x, y, z - 1, PLANCHE);
                }
                // A plank and a rail on each side, over the void.
                for sens in [1.0, -1.0] {
                    let r = [
                        x + (sens * cote[0]).round() as i32,
                        y + (sens * cote[1]).round() as i32,
                    ];
                    if !ligne.contains(&r)
                        && g.sol(r[0], r[1]) < z - 1
                        && g.bloc(r[0], r[1], z - 1) == AIR
                    {
                        g.poser(r[0], r[1], z - 1, PLANCHE);
                        g.poser(r[0], r[1], z, RAMBARDE);
                    }
                }
            }
            ponts.push(Pont {
                a,
                b,
                tablier,
                arche,
            });
        }
        possibles = attente;
        if ponts.len() == avant {
            break;
        }
    }
    ponts
}

/// Icebreaker CY.5: digs tunnels through the rock: from the foot of a wall,
/// straight in (or a little askew), out on the other side at the same height
/// (a block apart at most), the shortest first, never across each other nor
/// close to each other; `tunnels` keeps a part of them. One end at least is
/// reached on foot from `depart`.
fn percer_les_tunnels(g: &mut Grille, f: &Forme, graine: u64, depart: [i32; 3]) -> Vec<Tunnel> {
    let mut rng = Alea::new(graine ^ 0x7e11);
    let (min, max) = (g.min, g.max());
    let sec = |g: &Grille, x: i32, y: i32| !matches!(g.nature(x, y), LIT | GUE);
    let mut possibles: Vec<(i32, [i32; 3], [i32; 3])> = Vec::new();
    for y in (min[1] + 2..max[1] - 2).step_by(2) {
        for x in (min[0] + 2..max[0] - 2).step_by(2) {
            let z = g.sol(x, y);
            if !sec(g, x, y) {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if g.sol(x + dx, y + dy) < z + 6 || g.sol(x + dx, y + dy) == i32::MAX {
                    continue;
                }
                for biais in [-0.4, 0.0, 0.4] {
                    let cap = (dy as f32).atan2(dx as f32) + biais;
                    for t in 1..=f.tunnel_longueur as i32 {
                        let (qx, qy) = (
                            (x as f32 + t as f32 * cap.cos()).round() as i32,
                            (y as f32 + t as f32 * cap.sin()).round() as i32,
                        );
                        let h = g.sol(qx, qy);
                        if h <= z + 1 {
                            if h >= z - 1 && t >= 6 && sec(g, qx, qy) {
                                possibles.push((t, [x, y, z], [qx, qy, h]));
                            }
                            break;
                        }
                        // (Rock enough over the heads.)
                        if h < z + 6 || h == i32::MAX {
                            break;
                        }
                    }
                }
            }
        }
    }
    possibles.sort();
    let plat = |q: [i32; 3]| [q[0] as f32, q[1] as f32];
    let pres = |p: [i32; 3], q: [i32; 3]| (p[0] - q[0]).pow(2) + (p[1] - q[1]).pow(2) < 30 * 30;
    let pieds = marcher(g, depart);
    let mut tunnels: Vec<Tunnel> = Vec::new();
    let mut vus: Vec<[i32; 3]> = Vec::new();
    for (_, a, b) in possibles {
        if vus.iter().any(|o| pres(a, *o) || pres(b, *o))
            || tunnels
                .iter()
                .any(|o| croisent(plat(a), plat(b), plat(o.a), plat(o.b)))
            || !(pieds.contient(g, a) || pieds.contient(g, b))
        {
            continue;
        }
        let ligne = ligne(a, b);
        let fin = ligne.len() - 1;
        let hauteur = |i: usize| if 2 * i < fin { a[2] } else { b[2] };
        // Through full rock, three blocks of it over the floor and one more for the
        // roof.
        if fin as f32 > f.tunnel_longueur + 1.0
            || (1..fin).any(|i| {
                let [x, y] = ligne[i];
                g.sol(x, y) < hauteur(i) + 5
                    || (hauteur(i)..hauteur(i) + 4).any(|z| g.bloc(x, y, z) != AIR)
            })
        {
            continue;
        }
        vus.extend([a, b]);
        if !rng.chance(f.tunnels) {
            continue;
        }
        let galerie: Vec<[i32; 3]> = (1..fin)
            .map(|i| [ligne[i][0], ligne[i][1], hauteur(i)])
            .collect();
        for [x, y, z] in &galerie {
            for zz in *z..*z + 3 {
                g.poser(*x, *y, zz, VIDE);
            }
        }
        tunnels.push(Tunnel { a, b, galerie });
    }
    tunnels
}

/// The columns from `a` to `b`, each next to the last one.
fn ligne(a: [i32; 3], b: [i32; 3]) -> Vec<[i32; 2]> {
    let n = (b[0] - a[0]).abs().max((b[1] - a[1]).abs());
    let mut ligne = vec![[a[0], a[1]]];
    for i in 1..=n {
        let vers = |k: usize| a[k] + ((b[k] - a[k]) as f32 * i as f32 / n as f32).round() as i32;
        let (q, d) = ([vers(0), vers(1)], ligne[ligne.len() - 1]);
        if q[0] != d[0] && q[1] != d[1] {
            ligne.push([q[0], d[1]]);
        }
        ligne.push(q);
    }
    ligne
}

/// Every column within `r` of `c`.
fn disque(c: [f32; 2], r: f32, mut f: impl FnMut(i32, i32)) {
    let lim = (r + 0.5) * (r + 0.5);
    for y in (c[1] - r - 1.0).floor() as i32..=(c[1] + r + 1.0).ceil() as i32 {
        for x in (c[0] - r - 1.0).floor() as i32..=(c[0] + r + 1.0).ceil() as i32 {
            if (x as f32 - c[0]).powi(2) + (y as f32 - c[1]).powi(2) <= lim {
                f(x, y);
            }
        }
    }
}

/// Where a trail would stand in a column: in the bed of the river, on a ford
/// under one block of water.
fn appui(g: &Grille, x: i32, y: i32) -> i32 {
    if g.nature(x, y) == LIT {
        (g.eau - 1).max(g.sol(x, y))
    } else {
        g.sol(x, y)
    }
}

/// The columns of the cheapest trail from `de` to `vers`: a block walked
/// costs 10 (6 on a trail or in a camp, 50 in the river), and a step of more
/// than one block what it takes to cut a ramp through it.
fn chemin(g: &Grille, de: [i32; 2], vers: [i32; 2]) -> Vec<[i32; 2]> {
    let (nx, ny) = (g.taille[0], g.taille[1]);
    let rang = |p: [i32; 2]| ((p[1] - g.min[1]) * nx + p[0] - g.min[0]) as usize;
    let reste = |p: [i32; 2]| 6 * ((p[0] - vers[0]).abs() + (p[1] - vers[1]).abs()) as u32;
    let mut cout = vec![u32::MAX; (nx * ny) as usize];
    let mut dou = vec![u32::MAX; cout.len()];
    let mut tas = BinaryHeap::new();
    cout[rang(de)] = 0;
    tas.push(Reverse((reste(de), 0u32, de)));
    while let Some(Reverse((_, c, p))) = tas.pop() {
        if p == vers {
            break;
        }
        if c > cout[rang(p)] {
            continue;
        }
        let ici = appui(g, p[0], p[1]);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let q = [p[0] + dx, p[1] + dy];
            if q[0] <= g.min[0]
                || q[1] <= g.min[1]
                || q[0] >= g.min[0] + nx - 1
                || q[1] >= g.min[1] + ny - 1
            {
                continue;
            }
            let saut = (appui(g, q[0], q[1]) - ici).unsigned_abs();
            let fixe = |p: [i32; 2]| matches!(g.nature(p[0], p[1]), SENTIER | GUE | CAMP);
            // (A ramp is cut or filled around a step: not where something stays as it is.)
            let r = saut.min(12) as i32;
            if saut > 1 && (-r..=r).any(|dy| (-r..=r).any(|dx| fixe([p[0] + dx, p[1] + dy]))) {
                continue;
            }
            let pas = match g.nature(q[0], q[1]) {
                SENTIER | GUE | CAMP => 6,
                LIT => 50,
                // (Uneven, for the trail to wander.)
                _ => {
                    10 + (4.0 * (1.0 + bruit2(q[0] as f32 / 9.0, q[1] as f32 / 9.0, 0x5e47))) as u32
                },
            } + if saut > 1 { 5 * (saut - 1).pow(2) } else { 0 };
            if c + pas < cout[rang(q)] {
                cout[rang(q)] = c + pas;
                dou[rang(q)] = rang(p) as u32;
                tas.push(Reverse((c + pas + reste(q), c + pas, q)));
            }
        }
    }
    let mut route = vec![vers];
    let mut i = rang(vers);
    while dou[i] != u32::MAX {
        i = dou[i] as usize;
        route.push([i as i32 % nx + g.min[0], i as i32 / nx + g.min[1]]);
    }
    route.reverse();
    route
}

/// Cuts the trail of `route` in the rock: each block a step of one block at
/// most from the last one. What is already a trail or a camp stays as it is
/// (the trail is filled up to it rather than cutting it). The blocks one
/// stands in, and how much rock was cut or filled.
fn tracer(g: &mut Grille, route: &[[i32; 2]], large: f32) -> (Vec<[i32; 3]>, u32) {
    let n = route.len();
    let fixe: Vec<bool> = route
        .iter()
        .map(|p| matches!(g.nature(p[0], p[1]), SENTIER | GUE | CAMP))
        .collect();
    let sols: Vec<i32> = route.iter().map(|p| appui(g, p[0], p[1])).collect();
    // Cut: never more than a block over the neighbours.
    let mut z = sols.clone();
    for i in 1..n {
        z[i] = z[i].min(z[i - 1] + 1);
    }
    for i in (0..n.saturating_sub(1)).rev() {
        z[i] = z[i].min(z[i + 1] + 1);
    }
    // Filled: never more than a block under what stays as it is.
    let mut plancher: Vec<i32> = (0..n)
        .map(|i| if fixe[i] { sols[i] } else { -100_000 })
        .collect();
    for i in 1..n {
        plancher[i] = plancher[i].max(plancher[i - 1] - 1);
    }
    for i in (0..n.saturating_sub(1)).rev() {
        plancher[i] = plancher[i].max(plancher[i + 1] - 1);
    }
    for i in 0..n {
        z[i] = if fixe[i] {
            sols[i]
        } else {
            z[i].max(plancher[i])
        };
    }
    let mut taille = 0;
    // Its width: the rock beside it, cut down to it, or filled if a little lower.
    for (p, z) in route.iter().zip(&z) {
        disque([p[0] as f32, p[1] as f32], large, |x, y| {
            let sol = g.sol(x, y);
            if g.nature(x, y) == ROC && sol != i32::MAX && sol >= *z - 2 {
                g.fixer_sol(x, y, *z);
            }
        });
    }
    for i in 0..n {
        let [x, y] = route[i];
        if !fixe[i] {
            taille += (sols[i] - z[i]).unsigned_abs();
            g.fixer_sol(x, y, z[i]);
            g.marquer(x, y, if g.nature(x, y) == LIT { GUE } else { SENTIER });
        }
    }
    (
        route
            .iter()
            .zip(&z)
            .map(|(p, z)| [p[0], p[1], *z])
            .collect(),
        taille,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn petit() -> Forme {
        Forme {
            emprise: 90.0,
            profondeur: 60.0,
            largeur: 40.0,
            terrasses: 3.0,
            ..Forme::default()
        }
    }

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
            let c = generer(
                &Forme {
                    profondeur,
                    ..petit()
                },
                3,
            );
            let sols: Vec<i32> = colonnes(&c.grille)
                .map(|(x, y)| c.grille.sol(x, y))
                .collect();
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
            let au_bord =
                |x: i32, y: i32| x == min[0] || y == min[1] || x == max[0] - 1 || y == max[1] - 1;
            assert!(
                colonnes(g)
                    .filter(|(x, y)| au_bord(*x, *y))
                    .all(|(x, y)| g.sol(x, y) == 0),
                "graine {graine}"
            );
            assert!(
                colonnes(g).any(|(x, y)| g.sol(x, y) < -30),
                "graine {graine}"
            );
        }
    }

    /// As many terraces as asked, each with a flat one can camp on.
    #[test]
    fn the_terraces_follow_their_setting() {
        for terrasses in [2.0, 5.0] {
            let c = generer(
                &Forme {
                    terrasses,
                    buttes: 0.0,
                    ..petit()
                },
                5,
            );
            assert_eq!(c.paliers.len(), terrasses as usize);
            assert!(c.paliers.windows(2).all(|p| p[0] < p[1]) && *c.paliers.last().unwrap() < 0);
            for palier in &c.paliers {
                let plat = colonnes(&c.grille)
                    .filter(|(x, y)| c.grille.sol(*x, *y) == *palier)
                    .count();
                assert!(
                    plat >= 60,
                    "{terrasses} terrasses, palier {palier} : {plat} colonnes"
                );
            }
        }
    }

    /// The river runs at the bottom, through the canyon, under its water.
    #[test]
    fn the_river_runs_at_the_bottom() {
        let c = generer(
            &Forme {
                riviere: 2.0,
                ..petit()
            },
            2,
        );
        let g = &c.grille;
        let longueur: f32 = c
            .riviere
            .windows(2)
            .map(|p| (p[0][0] - p[1][0]).hypot(p[0][1] - p[1][1]))
            .sum();
        assert!(longueur >= 90.0, "{longueur}");
        for p in &c.riviere {
            let (x, y) = (p[0].round() as i32, p[1].round() as i32);
            // (Or a ford, where a trail crosses.)
            if g.nature(x, y) == grille::GUE {
                assert_eq!(g.sol(x, y), -59);
                continue;
            }
            assert_eq!((g.sol(x, y), g.nature(x, y)), (-60, LIT));
            assert!(g.mouille(x, y, -60) && g.mouille(x, y, -59) && !g.mouille(x, y, -58));
        }
        // The bank is over the water.
        assert_eq!((g.eau, c.paliers[0]), (-58, -58));
        let sec = generer(
            &Forme {
                riviere: 0.0,
                ..petit()
            },
            2,
        );
        assert!(colonnes(&sec.grille).all(|(x, y)| !sec.grille.mouille(
            x,
            y,
            sec.grille.sol(x, y)
        )));
    }

    /// A butte stands over the gorge around it.
    #[test]
    fn buttes_stand_in_the_gorge() {
        let c = generer(
            &Forme {
                buttes: 5.0,
                butte_rayon: 6.0,
                ..petit()
            },
            4,
        );
        assert!(!c.buttes.is_empty());
        for b in &c.buttes {
            let [x, y, z] = b.centre;
            assert_eq!(c.grille.sol(x, y), z);
            let r = 4 * b.rayon;
            let bas = (-r..=r)
                .flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)))
                .map(|(dx, dy)| c.grille.sol(x + dx, y + dy));
            assert!(bas.min().unwrap() <= z - 5, "butte {b:?}");
        }
        assert!(
            generer(
                &Forme {
                    buttes: 0.0,
                    ..petit()
                },
                4
            )
            .buttes
            .is_empty()
        );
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

    fn formes() -> Formes {
        Formes::lire(include_str!("../../assets/icebreaker/canyons/formes.ron")).unwrap()
    }

    /// Every camp of every profile is reached on foot from the arrival.
    #[test]
    fn every_profile_is_walked() {
        for (nom, profil) in &formes().profils {
            for graine in 0..4 {
                let c = generer(&profil.forme, graine);
                assert!(c.praticable, "{nom}, graine {graine} : {}", c.resume);
                assert!(c.camps.len() >= 3, "{nom}, graine {graine} : {}", c.resume);
            }
        }
    }

    /// One arrives on the plateau, and the chief camps on the bank of the
    /// river, lower than everyone.
    #[test]
    fn from_the_plateau_down_to_the_bank() {
        for graine in 0..4 {
            let c = generer(&petit(), graine);
            let (arrivee, fond) = (&c.camps[0], &c.camps[c.fond()]);
            assert_eq!(
                (arrivee.genre, arrivee.centre[2], c.depart),
                (Genre::Arrivee, 0, arrivee.centre)
            );
            assert_eq!(
                (fond.genre, fond.centre[2]),
                (Genre::Fond, c.paliers[0]),
                "graine {graine}"
            );
            assert!(c.camps.iter().all(|k| k.centre[2] >= fond.centre[2]));
            assert_eq!(c.camps.iter().filter(|k| k.genre != Genre::Camp).count(), 2);
        }
    }

    /// As many camps as asked (where there is room), flat around their
    /// middle, away from each other.
    #[test]
    fn camps_are_flat_and_apart() {
        let c = generer(
            &Forme {
                camps: 6.0,
                camp_rayon: 6.0,
                camp_ecart: 20.0,
                ..petit()
            },
            1,
        );
        assert_eq!(c.camps.len(), 6, "{}", c.resume);
        assert_eq!(
            generer(
                &Forme {
                    camps: 2.0,
                    ..petit()
                },
                1
            )
            .camps
            .len(),
            2
        );
        for (i, k) in c.camps.iter().enumerate() {
            let [x, y, z] = k.centre;
            for (dx, dy) in (-3..=3).flat_map(|dy| (-3..=3).map(move |dx| (dx, dy))) {
                assert_eq!(
                    (
                        c.grille.sol(x + dx, y + dy),
                        c.grille.nature(x + dx, y + dy)
                    ),
                    (z, grille::CAMP),
                    "camp {i}"
                );
            }
            for o in &c.camps[..i] {
                assert!(
                    ((o.centre[0] - x) as f32).hypot((o.centre[1] - y) as f32) >= 20.0,
                    "camps {i} et {o:?}"
                );
            }
        }
    }

    /// A trail is walked block by block, a step of one block at most.
    #[test]
    fn trails_are_walked_step_by_step() {
        for graine in 0..4 {
            let c = generer(&petit(), graine);
            assert!(c.sentiers.len() >= c.camps.len() - 1);
            for sentier in &c.sentiers {
                for pas in sentier.windows(2) {
                    let ecart = [0, 1, 2].map(|i| (pas[0][i] - pas[1][i]).abs());
                    assert!(
                        ecart[0] + ecart[1] == 1 && ecart[2] <= 1,
                        "graine {graine} : {pas:?}"
                    );
                }
                assert!(
                    sentier.iter().all(|p| debout(&c.grille, p[0], p[1], p[2])),
                    "graine {graine}"
                );
            }
        }
    }

    /// Where a trail crosses the river, one block of water at most.
    #[test]
    fn a_ford_is_shallow() {
        let mut gues = 0;
        for graine in 0..6 {
            let c = generer(
                &Forme {
                    riviere: 3.0,
                    camps: 7.0,
                    camp_ecart: 20.0,
                    ..petit()
                },
                graine,
            );
            assert!(c.praticable, "graine {graine} : {}", c.resume);
            for (x, y) in
                colonnes(&c.grille).filter(|(x, y)| c.grille.nature(*x, *y) == grille::GUE)
            {
                gues += 1;
                assert!(c.grille.sol(x, y) >= c.grille.eau - 1, "graine {graine}");
            }
        }
        assert!(gues > 0);
    }

    /// The descents along the walls spare the trails most of their cutting.
    #[test]
    fn descents_spare_the_cutting() {
        let taille = |descentes: f32| -> u32 {
            (0..4)
                .map(|graine| {
                    generer(
                        &Forme {
                            descentes,
                            buttes: 0.0,
                            ..petit()
                        },
                        graine,
                    )
                    .taille
                })
                .sum()
        };
        let (sans, avec) = (taille(0.0), taille(4.0));
        assert!(avec < sans, "{avec} avec, {sans} sans");
    }

    /// Rope bridges: over the void, walked from one end to the other, never
    /// across each other; none when the setting says so.
    #[test]
    fn bridges_are_walked_over_the_void() {
        let forme = Forme {
            arches: 0.0,
            ponts: 1.0,
            buttes: 6.0,
            butte_rayon: 7.0,
            affluents: 5.0,
            ..petit()
        };
        let mut nombre = 0;
        for graine in 0..6 {
            let c = generer(&forme, graine);
            assert!(c.praticable, "graine {graine} : {}", c.resume);
            let (g, pieds) = (&c.grille, marcher(&c.grille, c.depart));
            nombre += c.ponts.len();
            for (i, p) in c.ponts.iter().enumerate() {
                assert!(
                    pieds.contient(g, p.a) && pieds.contient(g, p.b),
                    "graine {graine}, pont {p:?}"
                );
                assert!(
                    p.tablier.len() >= 5 && p.tablier.iter().all(|q| pieds.contient(g, *q)),
                    "graine {graine}"
                );
                // Planks under the feet, and far under them the ground.
                let vide = |q: &&[i32; 3]| {
                    g.bloc(q[0], q[1], q[2] - 1) == grille::PLANCHE && g.sol(q[0], q[1]) <= q[2] - 6
                };
                assert!(
                    p.tablier.iter().filter(vide).count() >= 3,
                    "graine {graine}, pont {p:?}"
                );
                let plat = |q: [i32; 3]| [q[0] as f32, q[1] as f32];
                for o in &c.ponts[..i] {
                    assert!(
                        !croisent(plat(p.a), plat(p.b), plat(o.a), plat(o.b)),
                        "graine {graine}"
                    );
                }
            }
            let peu = generer(
                &Forme {
                    ponts: 0.4,
                    ..forme.clone()
                },
                graine,
            );
            assert!(
                peu.ponts.len() <= c.ponts.len()
                    && generer(
                        &Forme {
                            ponts: 0.0,
                            ..forme.clone()
                        },
                        graine
                    )
                    .ponts
                    .is_empty()
            );
        }
        assert!(nombre >= 6, "{nombre} ponts");
    }

    /// Icebreaker CY.5: an arch is rock one walks over, and under.
    #[test]
    fn arches_are_walked_over_and_under() {
        let forme = Forme {
            ponts: 1.0,
            arches: 1.0,
            buttes: 6.0,
            butte_rayon: 7.0,
            affluents: 5.0,
            ..petit()
        };
        let mut nombre = 0;
        for graine in 0..6 {
            let c = generer(&forme, graine);
            assert!(c.praticable, "graine {graine} : {}", c.resume);
            let (g, pieds) = (&c.grille, marcher(&c.grille, c.depart));
            for p in c.ponts.iter().filter(|p| p.arche) {
                nombre += 1;
                assert!(
                    p.tablier.len() <= 18 && p.tablier.iter().all(|q| pieds.contient(g, *q)),
                    "graine {graine}"
                );
                // Rock under the feet, no plank; under it, room to stand.
                let sur = |q: &&[i32; 3]| g.sol(q[0], q[1]) < q[2];
                assert!(
                    p.tablier
                        .iter()
                        .filter(sur)
                        .all(|q| g.bloc(q[0], q[1], q[2] - 1) == grille::ROCHE)
                );
                assert!(
                    p.tablier
                        .iter()
                        .any(|q| debout(g, q[0], q[1], g.sol(q[0], q[1]))),
                    "graine {graine}, {p:?}"
                );
            }
            let sans = generer(
                &Forme {
                    arches: 0.0,
                    ..forme.clone()
                },
                graine,
            );
            assert!(sans.ponts.iter().all(|p| !p.arche) && sans.ponts.len() == c.ponts.len());
        }
        assert!(nombre >= 3, "{nombre} arches");
    }

    /// Icebreaker CY.5: a tunnel is walked from one side of the rock to the
    /// other, under a roof.
    #[test]
    fn tunnels_go_through_the_rock() {
        let forme = Forme {
            tunnels: 1.0,
            buttes: 6.0,
            butte_rayon: 7.0,
            affluents: 5.0,
            ..petit()
        };
        let mut nombre = 0;
        for graine in 0..6 {
            let c = generer(&forme, graine);
            assert!(c.praticable, "graine {graine} : {}", c.resume);
            let (g, pieds) = (&c.grille, marcher(&c.grille, c.depart));
            nombre += c.tunnels.len();
            for t in &c.tunnels {
                assert!(
                    pieds.contient(g, t.a) && pieds.contient(g, t.b),
                    "graine {graine}, {t:?}"
                );
                assert!(t.galerie.len() >= 4 && t.galerie.len() <= 24);
                for q in &t.galerie {
                    assert!(pieds.contient(g, *q), "graine {graine}, {t:?}");
                    assert!(
                        g.sol(q[0], q[1]) > q[2] + 3 && !g.passable(q[0], q[1], q[2] + 3),
                        "graine {graine}, {t:?}"
                    );
                }
            }
            assert!(
                generer(
                    &Forme {
                        tunnels: 0.0,
                        ..forme.clone()
                    },
                    graine
                )
                .tunnels
                .is_empty()
            );
        }
        assert!(nombre >= 3, "{nombre} tunnels");
    }

    #[test]
    fn settings_round_trip() {
        let forme = Forme {
            talus: 0.6,
            terrasses: 3.0,
            ..Forme::default()
        };
        let relue: Forme = ron::from_str(&forme.vers_ron()).unwrap();
        assert_eq!(relue, forme);
        assert_eq!(Forme::depuis_valeurs(&forme.valeurs()), forme);
        assert_eq!(
            Forme {
                emprise: 9000.0,
                decoupe: f32::NAN,
                ..Forme::default()
            }
            .bornee(),
            Forme {
                emprise: 500.0,
                ..Forme::default()
            }
        );
    }
}
