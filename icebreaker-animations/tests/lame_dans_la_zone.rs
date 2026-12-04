//! Icebreaker : les coups verticaux de la grande épée passent dans leur zone.
//!
//! Règle (design/combat.md, zone `Bande` de `coups/grande_epee.ron`) : un coup
//! vertical touche dans une bande droit devant, centrée sur le personnage
//! (`|x| < largeur / 2`). L'animation doit abattre la lame dans cette bande, pas
//! à côté (Flo, 2026-12-04 : le slash vertical et l'attaque lourde tombaient à
//! gauche du personnage, hors de la zone rouge).

use common::{
    comp::{
        InputKind,
        humanoid::{BodyType, Species},
    },
    states::utils::StageSection,
};
use icebreaker_animations::{Clip, Geste, Image, Requete, modele, simuler_clip};
use vek::{Mat4, Vec3, Vec4};

/// L'indice de l'arme principale parmi les os (PLAN-ANIMATIONS.md, AN.0).
const ARME: usize = 12;

fn clip(peuple: Species, geste: Geste) -> Clip {
    simuler_clip(&Requete {
        peuple,
        sexe: BodyType::Male,
        jeu: "grande_epee".to_owned(),
        geste,
        niveau: 1,
    })
}

/// Les voxels de l'arme à cette image, dans le repère du personnage (le banc
/// regarde +y, comme les zones), comme la page les pose.
fn voxels_arme(image: &Image, voxels: &[Vec3<f32>]) -> Vec<Vec3<f32>> {
    let m = Mat4::from_col_array(image.os[ARME]);
    voxels.iter().map(|v| (m * Vec4::from_point(*v)).xyz()).collect()
}

/// L'étendue en x de la zone de l'image (bande : constante).
fn bande_x(image: &Image) -> (f32, f32) {
    let zone = image.zones.first().expect("une zone pendant le coup");
    let xs = zone.segments.iter().flat_map(|(a, b)| [a[0], b[0]]);
    xs.fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)))
}

/// Vérifie qu'aux images de frappe du dernier coup du clip, la lame est dans
/// la bande : le milieu de l'arme près de l'axe, et toute l'arme dans la bande.
fn verifier(nom: &str, clip: &Clip, peuple: Species) {
    let m = modele(peuple, BodyType::Male, "grande_epee");
    let os = &m.os[ARME];
    assert!(!os.voxels.is_empty(), "l'arme a un modèle");
    let voxels: Vec<Vec3<f32>> = os
        .voxels
        .iter()
        .map(|v| Vec3::from(v.pos).map(|c: i32| c as f32 + 0.5) + Vec3::from(os.decalage))
        .collect();
    // Les images de frappe du dernier coup (le troisième pour l'enchaînement).
    let mut frappes: Vec<Vec<&Image>> = Vec::new();
    let mut precedent = None;
    for image in &clip.images {
        if image.phase == Some(StageSection::Action) {
            if precedent != Some(StageSection::Action) {
                frappes.push(Vec::new());
            }
            frappes.last_mut().unwrap().push(image);
        }
        precedent = image.phase;
    }
    let frappe = frappes.last().expect("au moins une frappe");
    assert!(!frappe.is_empty());
    // Pour régler l'animation : ICEBREAKER_DIAG=1 et --nocapture écrivent la
    // place de l'arme à chaque image du clip.
    if std::env::var("ICEBREAKER_DIAG").is_ok() {
        for (n, image) in clip.images.iter().enumerate() {
            let pts = voxels_arme(image, &voxels);
            let milieu = pts.iter().copied().sum::<Vec3<f32>>() / pts.len() as f32;
            let (min, max) = pts
                .iter()
                .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.x), b.max(p.x)));
            eprintln!(
                "{nom} {n:3} {:?} {:?} milieu ({:.2} {:.2} {:.2}) x {min:.2}..{max:.2}",
                image.etat, image.phase, milieu.x, milieu.y, milieu.z
            );
        }
    }
    for (n, image) in frappe.iter().enumerate() {
        let (lo, hi) = bande_x(image);
        let pts = voxels_arme(image, &voxels);
        let milieu = pts.iter().map(|p| p.x).sum::<f32>() / pts.len() as f32;
        let (min, max) = pts
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.x), b.max(p.x)));
        assert!(
            milieu.abs() < 0.2,
            "{nom} {peuple:?}, image {n} de la frappe : milieu de l'arme en x = {milieu:.2} \
             (bande {lo:.2}..{hi:.2}, arme {min:.2}..{max:.2})"
        );
        assert!(
            min > lo && max < hi,
            "{nom} {peuple:?}, image {n} de la frappe : arme en x {min:.2}..{max:.2} hors de \
             la bande {lo:.2}..{hi:.2}"
        );
    }
}

#[test]
fn slash_vertical_dans_la_bande() {
    for peuple in [Species::Human, Species::Orc, Species::Dwarf] {
        let c = clip(peuple, Geste::Enchainement {
            touche: InputKind::Primary,
            coups: 3,
        });
        verifier("slash vertical", &c, peuple);
    }
}

#[test]
fn attaque_lourde_dans_la_bande() {
    for peuple in [Species::Human, Species::Orc, Species::Dwarf] {
        let c = clip(peuple, Geste::Maintenu {
            touche: InputKind::Secondary,
            secondes: 1.2,
        });
        verifier("attaque lourde", &c, peuple);
    }
}

/// L'indice de la tête parmi les os (ordre de `CharacterSkeleton`).
const TETE: usize = 0;

/// Règle (Flo, 2026-12-04) : en levant la lame au-dessus de la tête puis en
/// l'abattant, l'épée ne traverse pas la tête du personnage. Compte, du début
/// de la préparation du dernier coup à la fin de sa frappe, les voxels de
/// l'arme qui tombent dans un voxel de la tête.
fn verifier_tete(nom: &str, clip: &Clip, peuple: Species) {
    let m = modele(peuple, BodyType::Male, "grande_epee");
    let (arme, tete) = (&m.os[ARME], &m.os[TETE]);
    assert!(!tete.voxels.is_empty(), "la tête a un modèle");
    let voxels: Vec<Vec3<f32>> = arme
        .voxels
        .iter()
        .map(|v| Vec3::from(v.pos).map(|c: i32| c as f32 + 0.5) + Vec3::from(arme.decalage))
        .collect();
    let pleins: std::collections::HashSet<[i32; 3]> = tete.voxels.iter().map(|v| v.pos).collect();
    let dec = Vec3::from(tete.decalage);
    // Le dernier coup : de sa dernière préparation à la fin de sa frappe.
    let fin = clip
        .images
        .iter()
        .rposition(|i| i.phase == Some(StageSection::Action))
        .expect("une frappe");
    let mut debut = fin;
    // (un coup enchaîné part de la frappe du précédent, sans récupération)
    let precedent_fini = |i: usize| {
        let (avant, ici) = (&clip.images[i - 1], &clip.images[i]);
        avant.phase == Some(StageSection::Recover)
            || avant.etat != "IcebreakerCoups"
            || (avant.phase == Some(StageSection::Action) && ici.phase == Some(StageSection::Buildup))
    };
    while debut > 0 && !precedent_fini(debut) {
        debut -= 1;
    }
    // Les deux premières images du coup sont encore lissées depuis la fin du coup précédent (slash
    // horizontal, qui n'est pas l'objet de ce test) : on part de la troisième.
    let debut = debut + 2;
    let mut pire = (0, 0);
    for (n, image) in clip.images[debut..=fin].iter().enumerate() {
        let vers_tete = Mat4::from_col_array(image.os[TETE]).inverted();
        let dedans = voxels_arme(image, &voxels)
            .iter()
            .filter(|p| {
                let q = (vers_tete * Vec4::from_point(**p)).xyz() - dec;
                pleins.contains(&[q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32])
            })
            .count();
        if std::env::var("ICEBREAKER_DIAG").is_ok() {
            eprintln!("{nom} tête {n:3} {:?} : {dedans} voxels dans la tête", image.phase);
            for (v, p) in voxels.iter().zip(voxels_arme(image, &voxels)) {
                let q = (vers_tete * Vec4::from_point(p)).xyz() - dec;
                if pleins.contains(&[q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32]) {
                    eprintln!("    arme {v:?} -> tête {q:?}");
                }
            }
        }
        if dedans > pire.1 {
            pire = (n, dedans);
        }
    }
    assert_eq!(
        pire.1, 0,
        "{nom} {peuple:?} : l'épée traverse la tête ({} voxels à l'image {} du coup)",
        pire.1, pire.0
    );
}

#[test]
fn slash_vertical_au_dessus_de_la_tete() {
    for peuple in [Species::Human, Species::Orc, Species::Dwarf, Species::Elf] {
        let c = clip(peuple, Geste::Enchainement {
            touche: InputKind::Primary,
            coups: 3,
        });
        verifier_tete("slash vertical", &c, peuple);
    }
}

#[test]
fn attaque_lourde_au_dessus_de_la_tete() {
    for peuple in [Species::Human, Species::Orc, Species::Dwarf, Species::Elf] {
        let c = clip(peuple, Geste::Maintenu {
            touche: InputKind::Secondary,
            secondes: 1.2,
        });
        verifier_tete("attaque lourde", &c, peuple);
    }
}
