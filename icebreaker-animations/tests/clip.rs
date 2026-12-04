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
