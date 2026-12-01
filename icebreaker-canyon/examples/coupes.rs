//! Icebreaker: draws a canyon without the workshop page, to check its shape:
//! `cargo run --release -p icebreaker-canyon --example coupes -- [profil]
//! [graine] [dossier]` writes `<profil>-<graine>-dessus.png` (seen from above:
//! the strata, darker when lower, the water, the trails and the camps),
//! `-coupe.png` (cut through the middle, west to east) and `-vue.png` (seen
//! from the south, from above). `-- stats` counts, for each profile, the
//! canyons walked whole over 40 seeds.

use icebreaker_canyon::{
    Canyon, Formes, TEINTES, generer,
    grille::{CAMP, GUE, PLANCHE, RAMBARDE, ROCHE, SENTIER, VIDE},
};
use image::{Rgb, RgbImage};

/// The colour of the top of a column, or of the rock of a block.
fn couleur(c: &Canyon, x: i32, y: i32, z: i32, dessus: bool) -> [u8; 3] {
    let g = &c.grille;
    if dessus {
        if g.mouille(x, y, z + 1) {
            return [70, 130, 190];
        }
        match g.nature(x, y) {
            SENTIER | GUE => return [235, 215, 160],
            CAMP => return [200, 170, 110],
            // The plateau: one colour.
            _ if z == -1 => return [205, 125, 75],
            _ => {},
        }
    }
    TEINTES[c.strate(x, y, z) as usize]
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string("assets/icebreaker/canyons/formes.ron")
        .expect("lancer depuis la racine du dépôt");
    let formes = Formes::lire(&text).unwrap();
    if args.get(1).is_some_and(|a| a == "stats") {
        for (nom, profil) in &formes.profils {
            let debut = std::time::Instant::now();
            let canyons: Vec<_> = (0..40).map(|g| generer(&profil.forme, g)).collect();
            let moyenne = |f: &dyn Fn(&Canyon) -> usize| canyons.iter().map(f).sum::<usize>() / 40;
            println!(
                "{nom} : {} sur 40 au premier essai, {} coupé(s) ; en moyenne {} camps, {} blocs \
                 de sentier, {} blocs taillés ; {:?} par canyon",
                canyons.iter().filter(|c| c.essais == 1).count(),
                canyons.iter().filter(|c| !c.praticable).count(),
                moyenne(&|c| c.camps.len()),
                moyenne(&|c| c.sentiers.iter().map(Vec::len).sum()),
                moyenne(&|c| c.taille as usize),
                debut.elapsed() / 40
            );
        }
        return;
    }
    let graine: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let (nom, forme) = formes.tirer(graine, args.get(1).map(String::as_str));
    let dossier = args.get(3).cloned().unwrap_or_else(|| ".".into());
    let debut = std::time::Instant::now();
    let c = generer(forme, graine);
    println!(
        "{nom}, graine {graine} ({:?}) : {}",
        debut.elapsed(),
        c.resume
    );
    let g = &c.grille;
    let (min, max) = (g.min, g.max());
    let (large, long, haut) = (g.taille[0] as u32, g.taille[1] as u32, g.taille[2] as u32);
    let ciel = Rgb([150, 185, 220]);
    let ombre = |c: [u8; 3], k: f32| Rgb(c.map(|e| (e as f32 * k).clamp(0.0, 255.0) as u8));
    let pose = |bloc: u8| match bloc {
        ROCHE => Some([170, 95, 60]),
        PLANCHE => Some([235, 190, 120]),
        RAMBARDE => Some([150, 110, 70]),
        _ => None,
    };

    let mut dessus = RgbImage::new(large, long);
    let mut coupe = RgbImage::from_pixel(large, haut, ciel);
    // Seen from the south, 45° down: a block at (y, z) lands on the row y + z.
    let mut vue = RgbImage::from_pixel(large, long + haut, ciel);
    for y in (min[1]..max[1]).rev() {
        for x in min[0]..max[0] {
            let sol = g.sol(x, y);
            let px = (x - min[0]) as u32;
            // Lit from the north-west: a column lower than the one there is in its shade.
            let pente = (sol - g.sol(x - 1, y + 1).min(max[2])) as f32;
            let k = (0.45 + 0.55 * (sol - min[2]) as f32 / haut as f32)
                * (1.0 + (pente * 0.08).clamp(-0.35, 0.25));
            dessus.put_pixel(
                px,
                (max[1] - 1 - y) as u32,
                ombre(couleur(&c, x, y, sol - 1, true), k),
            );
            let ligne = |z: i32| ((max[1] - 1 - y) + (max[2] - 1 - z)) as u32;
            // Its south face (the columns in front are drawn over it), then its top.
            for z in min[2]..sol {
                vue.put_pixel(px, ligne(z) + 1, ombre(couleur(&c, x, y, z, false), 0.8));
            }
            vue.put_pixel(
                px,
                ligne(sol),
                ombre(
                    couleur(&c, x, y, sol - 1, true),
                    1.05 + (pente * 0.05).clamp(-0.3, 0.1),
                ),
            );
            for z in min[2]..max[2] {
                if let Some(teinte) = pose(g.bloc(x, y, z)) {
                    dessus.put_pixel(px, (max[1] - 1 - y) as u32, Rgb(teinte));
                    vue.put_pixel(px, ligne(z), Rgb(teinte));
                }
            }
        }
    }
    for x in min[0]..max[0] {
        for z in min[2]..max[2] {
            let (px, py) = ((x - min[0]) as u32, (max[2] - 1 - z) as u32);
            match g.bloc(x, 0, z) {
                VIDE => coupe.put_pixel(px, py, Rgb([40, 30, 30])),
                bloc if pose(bloc).is_some() => coupe.put_pixel(px, py, Rgb(pose(bloc).unwrap())),
                _ if z < g.sol(x, 0) => coupe.put_pixel(px, py, Rgb(couleur(&c, x, 0, z, false))),
                _ if g.mouille(x, 0, z) => coupe.put_pixel(px, py, Rgb([70, 130, 190])),
                _ => {},
            }
        }
    }
    let dessus = image::imageops::resize(
        &dessus,
        large * 3,
        long * 3,
        image::imageops::FilterType::Nearest,
    );
    dessus
        .save(format!("{dossier}/{nom}-{graine}-dessus.png"))
        .unwrap();
    coupe
        .save(format!("{dossier}/{nom}-{graine}-coupe.png"))
        .unwrap();
    vue.save(format!("{dossier}/{nom}-{graine}-vue.png"))
        .unwrap();
}
