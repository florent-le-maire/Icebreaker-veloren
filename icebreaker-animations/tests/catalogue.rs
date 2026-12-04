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
        verifier_capacite(&c, geste, &clip);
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

/// Pour une compétence ou un ultime : l'id de capacité de l'état joué est celui
/// de la compétence demandée, à ce niveau (l'animation que le jeu choisira).
fn verifier_capacite(
    c: &icebreaker_animations::Catalogue,
    geste: &icebreaker_animations::GesteCat,
    clip: &icebreaker_animations::Clip,
) {
    let registre = common::icebreaker_competences::registre();
    let attendue = match &geste.geste {
        Geste::Competence { id } => registre
            .jeu(&geste.jeu)
            .and_then(|j| j.competences.iter().find(|(i, _)| i == id))
            .map(|(_, comp)| comp.effectif(geste.niveau).animation.to_owned()),
        Geste::Ultime { id } => c
            .classes
            .iter()
            .flat_map(|k| registre.ultimes_de(&k.id))
            .find(|(i, _)| i == id)
            .map(|(_, comp)| comp.effectif(geste.niveau).animation.to_owned()),
        _ => return,
    }
    .unwrap_or_else(|| panic!("{} : compétence introuvable dans le registre", geste.id));
    let jouees: std::collections::BTreeSet<&str> = clip
        .images
        .iter()
        .filter(|i| i.etat != "Wielding")
        .filter_map(|i| i.capacite.as_deref())
        .collect();
    // Exactement la capacité demandée, et elle seule : un geste qui jouerait une
    // autre compétence (ou en plus d'elle) échoue.
    assert_eq!(
        jouees,
        std::collections::BTreeSet::from([attendue.as_str()]),
        "{} ({}, niveau {}) : capacités jouées différentes de {attendue}",
        geste.id,
        geste.jeu,
        geste.niveau
    );
}

#[test]
fn jeu_introuvable_erreur_claire() {
    // Un jeu d'armes d'une compétence absent du registre ne disparaît pas en
    // silence : l'erreur le nomme.
    let e =
        icebreaker_animations::catalogue::jeu_du_registre("jeu_fantome").expect_err("jeu inconnu");
    assert!(e.contains("jeu_fantome"), "{e}");
}

#[test]
fn niveaux_a_animations_differentes_jouent_des_capacites_differentes() {
    // Pour toute compétence dont l'animation change entre deux niveaux listés,
    // les capacités jouées aux deux niveaux sont différentes (et chacune est
    // la bonne, voir `verifier_capacite`) : on ne se contente pas de la durée.
    let registre = common::icebreaker_competences::registre();
    let c = catalogue();
    let jouees = |g: &icebreaker_animations::GesteCat| {
        simuler_clip(&g.requete(Species::Human, BodyType::Male))
            .images
            .iter()
            .filter(|i| i.etat != "Wielding")
            .filter_map(|i| i.capacite.clone())
            .collect::<std::collections::BTreeSet<String>>()
    };
    let mut verifies = 0;
    for jeu in &c.jeux {
        let competences: Vec<_> = jeu
            .gestes
            .iter()
            .filter(|g| matches!(g.geste, Geste::Competence { .. }))
            .collect();
        for a in &competences {
            for b in &competences {
                let (Geste::Competence { id: ia }, Geste::Competence { id: ib }) =
                    (&a.geste, &b.geste)
                else {
                    continue;
                };
                if ia != ib || a.niveau >= b.niveau {
                    continue;
                }
                let comp = &registre
                    .jeu(&jeu.id)
                    .unwrap()
                    .competences
                    .iter()
                    .find(|(i, _)| i == ia)
                    .unwrap()
                    .1;
                if comp.effectif(a.niveau).animation == comp.effectif(b.niveau).animation {
                    continue;
                }
                let (ja, jb) = (jouees(a), jouees(b));
                assert!(!ja.is_empty() && !jb.is_empty(), "{ia} : rien de joué");
                assert_ne!(ja, jb, "{ia} niveaux {} et {}", a.niveau, b.niveau);
                verifies += 1;
            }
        }
    }
    // Aujourd'hui aucune compétence ne change d'id d'animation entre deux niveaux
    // (le coup brutal change de capacité, pas d'animation :
    // `niveau_5_change_la_competence` dans `clip.rs` le couvre) ; le test garde
    // sa force pour le jour où une le fera.
    let _ = verifies;
}
