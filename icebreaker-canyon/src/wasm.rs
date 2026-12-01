//! What the workshop page (`web/index.html`) calls: raw exports, no binding
//! generator. The page writes the settings in `canyon_entree`, calls
//! `canyon_generer`, and reads the outputs as bytes. (The names start with
//! `canyon_`: `icebreaker-caverne`, which this crate uses, exports its own.)

use crate::{CHAMPS, Forme, Formes, Genre, generer, maillage::mailler};
use std::sync::Mutex;

static FORMES: &str = include_str!("../../assets/icebreaker/canyons/formes.ron");

struct Etat {
    entree: Vec<f32>,
    /// The text of `formes.ron` the page got from the server of the workshop
    /// (empty: the one built in, when the page is a file).
    formes: Vec<u8>,
    /// 0: vertices (i16), 1: colours (u8), 2: triangles (u32), 3: marks (i16:
    /// x, y, z, kind), 4: summary, 5: the text asked by `canyon_texte`.
    sorties: [Vec<u8>; 6],
}

static ETAT: Mutex<Etat> = Mutex::new(Etat {
    entree: Vec::new(),
    formes: Vec::new(),
    sorties: [const { Vec::new() }; 6],
});

/// Room for `n` settings (in the order of `CHAMPS`): where to write them.
#[unsafe(no_mangle)]
pub extern "C" fn canyon_entree(n: usize) -> *mut f32 {
    let mut etat = ETAT.lock().unwrap();
    etat.entree = vec![0.0; n];
    etat.entree.as_mut_ptr()
}

/// Room for the `n` bytes of `formes.ron`, as the server of the workshop gives
/// it.
#[unsafe(no_mangle)]
pub extern "C" fn canyon_formes(n: usize) -> *mut u8 {
    let mut etat = ETAT.lock().unwrap();
    etat.formes = vec![0; n];
    etat.formes.as_mut_ptr()
}

/// Generates the canyon of the settings written in `canyon_entree`; 1 if one
/// walks it whole.
#[unsafe(no_mangle)]
pub extern "C" fn canyon_generer(graine: f64) -> u32 {
    let mut etat = ETAT.lock().unwrap();
    let canyon = generer(&Forme::depuis_valeurs(&etat.entree), graine as u64);
    let m = mailler(&canyon);
    etat.sorties[0] = m.sommets.iter().flat_map(|v| v.to_le_bytes()).collect();
    etat.sorties[1] = m.couleurs;
    etat.sorties[2] = m.indices.iter().flat_map(|v| v.to_le_bytes()).collect();
    // The marks: 0 arrival, 1 camp, 2 end, 3 butte.
    let mut marques: Vec<[i32; 4]> = canyon
        .camps
        .iter()
        .map(|c| {
            let genre = match c.genre {
                Genre::Arrivee => 0,
                Genre::Camp => 1,
                Genre::Fond => 2,
            };
            [c.centre[0], c.centre[1], c.centre[2], genre]
        })
        .collect();
    marques.extend(
        canyon
            .buttes
            .iter()
            .map(|b| [b.centre[0], b.centre[1], b.centre[2], 3]),
    );
    etat.sorties[3] = marques
        .iter()
        .flatten()
        .flat_map(|v| (*v as i16).to_le_bytes())
        .collect();
    etat.sorties[4] = canyon.resume.into_bytes();
    canyon.praticable as u32
}

/// Writes a text in output 5. 0: the settings (one per line: key, group,
/// label, min, max, step, default); 1: the profiles (name, weight, values);
/// 2: the settings of `canyon_entree` as a block of `formes.ron`; 3: the name
/// of the profile the seed draws.
#[unsafe(no_mangle)]
pub extern "C" fn canyon_texte(quoi: u32, graine: f64) {
    let mut etat = ETAT.lock().unwrap();
    let formes = Formes::lire(if etat.formes.is_empty() {
        FORMES
    } else {
        std::str::from_utf8(&etat.formes).unwrap_or("")
    });
    let text = match (quoi, formes) {
        (0, _) => CHAMPS
            .iter()
            .map(|c| {
                format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    c.cle, c.groupe, c.libelle, c.min, c.max, c.pas, c.defaut
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
        (1, Ok(formes)) => formes
            .profils
            .iter()
            .map(|(nom, p)| {
                let valeurs: Vec<String> =
                    p.forme.valeurs().iter().map(|v| v.to_string()).collect();
                format!("{nom}\t{}\t{}", p.poids, valeurs.join("\t"))
            })
            .collect::<Vec<_>>()
            .join("\n"),
        (2, _) => Forme::depuis_valeurs(&etat.entree).bornee().vers_ron(),
        (3, Ok(formes)) => formes.tirer(graine as u64, None).0.to_string(),
        (_, Err(e)) => e,
        _ => String::new(),
    };
    etat.sorties[5] = text.into_bytes();
}

#[unsafe(no_mangle)]
pub extern "C" fn canyon_sortie_ptr(i: usize) -> *const u8 {
    ETAT.lock().unwrap().sorties[i.min(5)].as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn canyon_sortie_len(i: usize) -> usize {
    ETAT.lock().unwrap().sorties[i.min(5)].len()
}
