//! AN.3 : le catalogue des gestes (lu dans le registre du jeu) et le modèle
//! voxel d'un humanoïde.

use common::comp::{
    InputKind,
    humanoid::{BodyType, Species},
};
use icebreaker_animations::{Geste, catalogue, modele, simuler_clip};

#[test]
fn catalogue_a_les_sept_jeux_et_six_peuples() {
    let c = catalogue();
    assert_eq!(c.jeux.len(), 7);
    assert_eq!(c.peuples.len(), 6);
    assert_eq!(c.sexes.len(), 2);
    for jeu in &c.jeux {
        assert!(
            common::icebreaker_competences::registre()
                .jeu(&jeu.id)
                .is_some(),
            "jeu inconnu du registre : {}",
            jeu.id
        );
        // Un clic gauche et un clic droit au moins, et chaque compétence du jeu.
        assert!(jeu.gestes.len() >= 2, "{} : trop peu de gestes", jeu.id);
    }
    // Les ultimes sont sous la classe, tous (pas seulement celui qui est placé).
    let guerrier = c.classes.iter().find(|k| k.id == "guerrier").unwrap();
    assert_eq!(
        guerrier.ultimes.len(),
        common::icebreaker_competences::registre()
            .ultimes_de("guerrier")
            .len()
    );
    assert!(guerrier.ultimes.len() > 1);
    // Les 4 compétences d'arme sont toutes là, pas seulement les deux placées.
    let hache = c.jeux.iter().find(|j| j.id == "hache").unwrap();
    let ids: std::collections::BTreeSet<_> = hache
        .gestes
        .iter()
        .filter_map(|g| match &g.geste {
            Geste::Competence { id } => Some(id.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(ids.len(), 4);
    // Épée-bouclier : garde puis poussée ; grande épée : attaque lourde, pas de
    // poussée.
    let a_poussee = |jeu: &str| {
        c.jeux
            .iter()
            .find(|j| j.id == jeu)
            .unwrap()
            .gestes
            .iter()
            .any(|g| matches!(g.geste, Geste::GardePuis { .. }))
    };
    assert!(a_poussee("epee_bouclier"));
    assert!(!a_poussee("grande_epee"));
    // Le clic gauche enchaîné de la grande épée a les coups du jeu de coups.
    let grande = c.jeux.iter().find(|j| j.id == "grande_epee").unwrap();
    let coups = grande.gestes.iter().find_map(|g| match g.geste {
        Geste::Enchainement { coups, .. } => Some(coups),
        _ => None,
    });
    assert_eq!(
        coups.map(usize::from),
        common::icebreaker_jeu_coups::registre()
            .jeu("grande_epee")
            .map(|j| j.leger.len())
    );
    // Une arme de Veloren : clic gauche et clic droit maintenus.
    assert!(
        hache
            .gestes
            .iter()
            .any(|g| matches!(g.geste, Geste::Maintenu {
                touche: InputKind::Primary,
                ..
            }))
    );
    assert!(
        hache
            .gestes
            .iter()
            .any(|g| matches!(g.geste, Geste::Maintenu {
                touche: InputKind::Secondary,
                ..
            }))
    );
}

#[test]
fn chaque_geste_du_catalogue_donne_un_clip() {
    // Le filet contre un geste mal décrit : tout geste du catalogue, joué par
    // un humain, sort de l'attente et rend des images.
    let c = catalogue();
    let tous = c
        .jeux
        .iter()
        .flat_map(|j| &j.gestes)
        .chain(c.classes.iter().flat_map(|k| &k.ultimes));
    let mut joues = 0;
    for geste in tous {
        let clip = simuler_clip(&geste.requete(Species::Human, BodyType::Male));
        assert!(
            !clip.images.is_empty(),
            "{} ({}) : clip vide",
            geste.id,
            geste.jeu
        );
        assert!(
            clip.images.iter().any(|i| i.etat != "Wielding"),
            "{} ({}) : le geste ne démarre pas",
            geste.id,
            geste.jeu
        );
        joues += 1;
    }
    assert!(joues > 30, "catalogue trop court : {joues} gestes");
}

#[test]
fn variantes_3_et_5_listees() {
    // Le coup brutal de la hache change de capacité aux niveaux 3 et 5 : il
    // est listé aux niveaux 1, 3 et 5.
    let c = catalogue();
    let hache = c.jeux.iter().find(|j| j.id == "hache").unwrap();
    let niveaux: Vec<u8> = hache
        .gestes
        .iter()
        .filter(|g| matches!(&g.geste, Geste::Competence { id } if id == "coup_brutal"))
        .map(|g| g.niveau)
        .collect();
    assert_eq!(niveaux, vec![1, 3, 5]);
    // Un ultime n'a pas de niveaux : une seule entrée.
    let guerrier = c.classes.iter().find(|k| k.id == "guerrier").unwrap();
    let premier = match &guerrier.ultimes[0].geste {
        Geste::Ultime { id } => id.clone(),
        autre => panic!("pas un ultime : {autre:?}"),
    };
    let n = guerrier
        .ultimes
        .iter()
        .filter(|g| matches!(&g.geste, Geste::Ultime { id } if *id == premier))
        .count();
    assert_eq!(n, 1);
}

#[test]
fn modele_a_tete_torse_et_arme() {
    // Ordre des os : celui des matrices du clip (tête 0, torse 1, arme 12).
    let m = modele(Species::Human, BodyType::Male, "grande_epee");
    assert_eq!(m.os.len(), 16);
    for (nom, i) in [("tête", 0), ("torse", 1), ("arme", 12)] {
        assert!(!m.os[i].voxels.is_empty(), "os {nom} vide");
    }
    // Sans arme (jeu à deux armes ou non), les voxels ont une vraie couleur.
    assert!(m.os[0].voxels.iter().any(|v| v.couleur != [0, 0, 0]));
}

#[test]
fn catalogue_et_modele_se_servent_en_json() {
    // AN.4 les sert tels quels à la page.
    let json = serde_json::to_string(&catalogue()).unwrap();
    assert!(json.contains("coup_brutal"));
    let m = modele(Species::Orc, BodyType::Female, "epee_bouclier");
    assert!(serde_json::to_string(&m).unwrap().contains("voxels"));
}
