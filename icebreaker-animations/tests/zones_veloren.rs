//! AN.5 : les zones des compétences de Veloren (mêlée, rayon, projectile), lues
//! sur ce que le jeu pose, pas recalculées.

use common::{
    comp::{
        CharacterState, InputKind,
        humanoid::{BodyType, Species},
    },
    icebreaker_competences::registre,
};
use icebreaker_animations::{
    Clip, Geste, Requete,
    banc::{Banc, Place},
    simulation::{GenreAtelier, zones},
    simuler_clip,
};

fn clip(jeu: &str, geste: Geste) -> Clip {
    simuler_clip(&Requete {
        peuple: Species::Human,
        sexe: BodyType::Male,
        jeu: jeu.to_owned(),
        geste,
        niveau: 1,
    })
}

/// Distance horizontale maximale d'un point de la zone au centre.
fn portee_xy(segments: &[([f32; 3], [f32; 3])]) -> f32 {
    segments
        .iter()
        .flat_map(|(a, b)| [a, b])
        .map(|p| p[0].hypot(p[1]))
        .fold(0.0, f32::max)
}

#[test]
fn zone_hache_pendant_la_frappe() {
    let id = "coup_brutal";
    let geste = Geste::Competence { id: id.to_owned() };
    let clip = clip("hache", geste);
    // Le `Melee` que le jeu pose sur l'entité, image par image, avec le même
    // geste joué à la main sur un banc.
    let classe = registre().jeu("hache").unwrap().classe.clone();
    let mut banc = Banc::nouveau_place(
        Species::Human,
        BodyType::Male,
        &classe,
        "hache",
        1,
        Some(&Place::Competence(id.to_owned())),
    );
    let mut portees = Vec::new();
    for i in 0..clip.images.len() {
        banc.appuyer(InputKind::Ability(0));
        if i > 0 {
            banc.relacher(InputKind::Ability(0));
        }
        banc.image();
        portees.push(banc.melee().map(|m| m.range));
    }
    assert!(
        portees.iter().any(Option::is_some),
        "le jeu a posé un Melee"
    );
    for (image, range) in clip.images.iter().zip(&portees) {
        let melee: Vec<_> = image
            .zones
            .iter()
            .filter(|z| z.genre == GenreAtelier::Melee)
            .collect();
        match range {
            Some(range) => {
                assert_eq!(melee.len(), 1, "une zone de mêlée pendant la frappe");
                // La règle du jeu (`melee.rs`) : rayon de l'attaquant + échelle * portée
                // (sans le rayon de la cible, qu'on n'a pas).
                let portee = banc.corps_complet().max_radius() + range;
                assert!((portee_xy(&melee[0].segments) - portee).abs() < 1e-3);
            },
            None => assert!(melee.is_empty(), "pas de zone hors frappe"),
        }
    }
}

#[test]
fn arc_donne_une_trajectoire() {
    let clip = clip("arc", Geste::Maintenu {
        touche: InputKind::Primary,
        secondes: 1.0,
    });
    let tirs: Vec<_> = clip
        .images
        .iter()
        .flat_map(|i| &i.zones)
        .filter(|z| z.genre == GenreAtelier::Projectile)
        .collect();
    assert!(!tirs.is_empty(), "au moins un tir");
    for tir in tirs {
        assert!(!tir.segments.is_empty());
        let debut = tir.segments.first().unwrap().0;
        let fin = tir.segments.last().unwrap().1;
        assert!(fin[1] > debut[1], "la trajectoire part vers l'avant (+y)");
        // Après le sommet, les points ne remontent plus.
        let hauteurs: Vec<f32> = std::iter::once(debut[2])
            .chain(tir.segments.iter().map(|s| s.1[2]))
            .collect();
        let sommet = hauteurs
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap()
            .0;
        assert!(hauteurs[sommet..].windows(2).all(|w| w[1] <= w[0] + 1e-4));
    }
}

#[test]
fn rayon_part_de_l_offset_du_jeu() {
    // Le rayon de vie du sceptre : le jeu pose un `Beam` ; la zone part du
    // `beam_offset` de l'état (dans le repère du personnage) et mesure sa portée.
    let id = "rayon_de_vie";
    let clip = clip("sceptre", Geste::Competence { id: id.to_owned() });
    let mut banc = Banc::nouveau_place(
        Species::Human,
        BodyType::Male,
        &registre().jeu("sceptre").unwrap().classe.clone(),
        "sceptre",
        1,
        Some(&Place::Competence(id.to_owned())),
    );
    banc.tourner(vek::Vec2::unit_x());
    let mut vus = 0;
    for i in 0..clip.images.len() {
        banc.appuyer(InputKind::Ability(0));
        if i > 0 {
            banc.relacher(InputKind::Ability(0));
        }
        banc.image();
        let zones = zones(&banc, &banc.etat());
        let rayons: Vec<_> = zones
            .iter()
            .filter(|z| z.genre == GenreAtelier::Rayon)
            .collect();
        let Some(info) = banc.rayon() else {
            assert!(rayons.is_empty(), "pas de zone hors rayon");
            continue;
        };
        let CharacterState::BasicBeam(etat) = banc.etat() else {
            panic!("un rayon sans état BasicBeam");
        };
        assert_eq!(rayons.len(), 1);
        let axe = &rayons[0].segments[0];
        // `beam_offset` est en repère du monde (jeu : rayon * ori.xy, ajouté à
        // `pos`) ; la zone le veut dans le repère du personnage. Le personnage est
        // tourné vers +x puis le jeu le ramène vers son regard : l'orientation
        // n'est pas l'identité, un départ non tourné serait faux.
        let monde = etat.beam_offset;
        let attendu = (banc.orientation().inverse() * monde).into_array();
        for k in 0..3 {
            assert!(
                (axe.0[k] - attendu[k]).abs() < 1e-4,
                "départ = beam_offset dans le repère du personnage : {:?} / {attendu:?}",
                axe.0
            );
        }
        let longueur = (0..3)
            .map(|k| (axe.1[k] - axe.0[k]).powi(2))
            .sum::<f32>()
            .sqrt();
        assert!(
            (longueur - info.portee).abs() < 1e-3,
            "longueur = portée du Beam"
        );
        vus += 1;
    }
    assert!(vus > 0, "le jeu a posé un Beam");
}
