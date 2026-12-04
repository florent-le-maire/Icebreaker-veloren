//! AN.2 : `simuler_clip`, un geste joué en vraies entrées et rendu image par
//! image.

use common::{
    comp::{
        InputKind,
        humanoid::{BodyType, Species},
    },
    states::utils::StageSection,
};
use icebreaker_animations::{Clip, Geste, Requete, simuler_clip};

fn requete(peuple: Species, jeu: &str, geste: Geste, niveau: u8) -> Requete {
    Requete {
        peuple,
        sexe: BodyType::Male,
        jeu: jeu.to_owned(),
        geste,
        niveau,
    }
}

fn trois_coups(peuple: Species) -> Clip {
    simuler_clip(&requete(
        peuple,
        "grande_epee",
        Geste::Enchainement {
            touche: InputKind::Primary,
            coups: 3,
        },
        1,
    ))
}

#[test]
fn meme_requete_meme_clip() {
    let a = trois_coups(Species::Orc);
    let b = trois_coups(Species::Orc);
    assert_eq!(a.images.len(), b.images.len());
    for (x, y) in a.images.iter().zip(&b.images) {
        assert_eq!(x.os, y.os);
        assert_eq!(x.phase, y.phase);
        assert_eq!(x.etat, y.etat);
    }
}

#[test]
fn phases_dans_l_ordre() {
    // Chaque coup passe préparation, frappe, récupération, jamais en arrière
    // dans un même coup ; trois coups se suivent.
    let clip = trois_coups(Species::Human);
    let rang = |p: StageSection| match p {
        StageSection::Buildup => 0,
        StageSection::Action => 1,
        StageSection::Recover => 2,
        autre => panic!("phase inattendue : {autre:?}"),
    };
    let mut coups = 0;
    let mut dernier: Option<i32> = None;
    for image in clip.images.iter().filter(|i| i.etat == "IcebreakerCoups") {
        let Some(phase) = image.phase else { continue };
        let r = rang(phase);
        match dernier {
            Some(d) if r < d => {
                // Retour en arrière : seulement un nouveau coup (préparation).
                assert_eq!(r, 0, "phase en arrière dans un même coup");
                coups += 1;
            },
            None => coups += 1,
            _ => {},
        }
        dernier = Some(r);
    }
    assert_eq!(coups, 3, "trois coups attendus");
}

#[test]
fn orc_plus_lent_qu_elfe() {
    // peuples.ron : l'orc joue le même coup plus lentement.
    let orc = trois_coups(Species::Orc);
    let elfe = trois_coups(Species::Elf);
    assert!(
        orc.images.len() > elfe.images.len(),
        "orc {} images, elfe {}",
        orc.images.len(),
        elfe.images.len()
    );
}

#[test]
fn clip_non_vide_et_fini() {
    let clip = trois_coups(Species::Human);
    assert!(!clip.images.is_empty());
    assert!(clip.images.len() < 10 * clip.images_par_seconde as usize);
    assert_eq!(clip.images.last().unwrap().etat, "Wielding");
}

#[test]
fn niveau_5_change_la_competence() {
    // Le coup brutal de la hache (touche 1) change entre niveau 1 et niveau 5.
    let jouer = |niveau| {
        simuler_clip(&requete(
            Species::Human,
            "hache",
            Geste::Competence {
                id: "coup_brutal".to_owned(),
            },
            niveau,
        ))
    };
    let (n1, n5) = (jouer(1), jouer(5));
    let signature = |c: &Clip| {
        (
            c.images.len(),
            c.images.iter().map(|i| i.etat.clone()).collect::<Vec<_>>(),
        )
    };
    assert_ne!(signature(&n1), signature(&n5));
}

#[test]
fn zone_presente_pendant_la_frappe_gu() {
    // Un slash de grande épée (notre jeu de coups) : les images en frappe ont
    // la zone du jeu (genre Frappe, des segments), celles hors coup n'en ont
    // pas, et la zone suit la phase (préparation avant, récupération après).
    use icebreaker_animations::simulation::GenreAtelier;
    use voxygen::scene::icebreaker_coups::GenreZone;
    let clip = trois_coups(Species::Human);
    let genre = |i: &icebreaker_animations::Image| i.zones.first().map(|z| z.genre);
    let frappes: Vec<_> = clip
        .images
        .iter()
        .filter(|i| i.phase == Some(StageSection::Action))
        .collect();
    assert!(!frappes.is_empty());
    for image in &frappes {
        assert_eq!(image.zones.len(), 1);
        let zone = &image.zones[0];
        assert_eq!(zone.genre, GenreAtelier::Gu(GenreZone::Frappe));
        assert!(!zone.segments.is_empty());
        assert!(zone.centre[2] > 0.0, "le centre est à mi-corps");
    }
    assert!(
        clip.images
            .iter()
            .filter(|i| i.phase == Some(StageSection::Buildup))
            .all(|i| genre(i) == Some(GenreAtelier::Gu(GenreZone::Preparation)))
    );
    assert!(
        clip.images
            .iter()
            .filter(|i| i.phase == Some(StageSection::Recover))
            .all(|i| genre(i) == Some(GenreAtelier::Gu(GenreZone::Recuperation)))
    );
    // Hors d'un coup (l'arme au repos), aucune zone.
    assert!(
        clip.images
            .iter()
            .filter(|i| i.etat == "Wielding")
            .all(|i| i.zones.is_empty())
    );
    // Une arme de Veloren n'a pas de zone GU (sa mêlée : `zones_veloren.rs`).
    let hache = simuler_clip(&requete(
        Species::Human,
        "hache",
        Geste::Maintenu {
            touche: InputKind::Primary,
            secondes: 1.0,
        },
        1,
    ));
    assert!(
        hache
            .images
            .iter()
            .flat_map(|i| &i.zones)
            .all(|z| !matches!(z.genre, GenreAtelier::Gu(_)))
    );
}

/// Distance entre deux jeux de matrices d'os (somme des écarts).
fn distance(a: &[[f32; 16]], b: &[[f32; 16]]) -> f32 {
    a.iter()
        .zip(b)
        .flat_map(|(x, y)| x.iter().zip(y).map(|(p, q)| (p - q).abs()))
        .sum()
}

#[test]
fn le_clip_part_de_la_pose_arme_sortie() {
    // Revue finale AN, point 2 : avant le premier appui le personnage a pris sa
    // pose arme sortie ; l'image 0 n'est pas celle d'un squelette à l'origine.
    use icebreaker_animations::banc::Banc;
    let clip = trois_coups(Species::Orc);
    let mut sortie = Banc::nouveau(Species::Orc, BodyType::Male, "guerrier", "grande_epee", 1);
    let repos = sortie.os();
    sortie.mettre_en_place();
    let depart = &clip.images[0].os;
    let ecart_sortie = distance(depart, &sortie.os());
    let ecart_repos = distance(depart, &repos);
    println!("sortie {ecart_sortie}, repos {ecart_repos}");
    assert!(
        ecart_sortie * 3.0 < ecart_repos,
        "image 0 plus près de la pose arme sortie ({ecart_sortie}) que du squelette par défaut \
         ({ecart_repos})"
    );
}

#[test]
fn le_clip_garde_le_retour_en_garde() {
    // Revue finale AN, point 5 : le clip ne s'arrête pas à la première image
    // `Wielding`, il montre aussi le lissage qui ramène la pose en garde.
    use icebreaker_animations::simulation::IMAGES_APRES_RETOUR;
    let clip = trois_coups(Species::Human);
    let finales = clip
        .images
        .iter()
        .rev()
        .take_while(|i| i.etat == "Wielding")
        .count();
    assert!(
        finales > IMAGES_APRES_RETOUR as usize,
        "{finales} images de retour en garde"
    );
}
