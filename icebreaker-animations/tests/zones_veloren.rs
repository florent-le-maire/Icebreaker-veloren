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

/// Les images du clip qui portent une zone de mêlée de Veloren.
fn images_de_melee(clip: &Clip) -> Vec<(usize, &icebreaker_animations::Zone)> {
    clip.images
        .iter()
        .enumerate()
        .filter_map(|(n, i)| {
            i.zones
                .iter()
                .find(|z| z.genre == GenreAtelier::Melee)
                .map(|z| (n, z))
        })
        .collect()
}

#[test]
fn zone_hache_pendant_la_frappe() {
    // Ce que `simuler_clip` a joué, pas un geste rejoué à la main : le coup
    // brutal (non soutenu) pose un `Melee` ; la zone est dessinée tant qu'il
    // vit, mais `melee.rs` ne la teste qu'une fois, à l'image suivant son
    // apparition (`applied && !sustained` la saute ensuite).
    let clip = clip("hache", Geste::Competence {
        id: "coup_brutal".to_owned(),
    });
    let melee = images_de_melee(&clip);
    assert!(!melee.is_empty(), "le jeu a posé un Melee");
    let testees: Vec<usize> = melee
        .iter()
        .filter(|(_, z)| z.testee)
        .map(|(n, _)| *n)
        .collect();
    assert_eq!(
        testees,
        vec![melee[1].0],
        "une seule image testée : celle où `melee::Sys` passe `applied` à vrai (la suivante du \
         Melee)"
    );
    // La portée dessinée est celle du Melee du jeu : rayon du corps + portée,
    // la même à chaque image du coup.
    let rayon_corps = common::comp::Body::Humanoid(icebreaker_animations::banc::corps(
        Species::Human,
        BodyType::Male,
    ))
    .max_radius();
    let portees: Vec<f32> = melee.iter().map(|(_, z)| portee_xy(&z.segments)).collect();
    assert!(portees.iter().all(|p| *p > rayon_corps));
    assert!(portees.windows(2).all(|w| (w[0] - w[1]).abs() < 1e-3));
}

#[test]
fn une_image_testee_par_coup_enchaine() {
    // `ComboMelee2` pose un `Melee` neuf par coup, par-dessus le précédent : le
    // jeu (`melee.rs`) teste chacun une fois. Les coups sont comptés sur l'état
    // du jeu (`completed_strikes`), sur un banc qui rejoue les mêmes entrées.
    const SECONDES: f32 = 2.0;
    let classe = registre().jeu("hache").expect("jeu hache").classe.clone();
    let mut banc = Banc::nouveau(Species::Human, BodyType::Male, &classe, "hache", 1);
    banc.mettre_en_place();
    banc.appuyer(InputKind::Primary);
    let mut coups = 0;
    // Le coup en cours : numéro dans l'enchaînement (None hors `ComboMelee2`).
    let mut avant: Option<usize> = None;
    for i in 0..(SECONDES * 60.0) as usize + 200 {
        if i == (SECONDES * 60.0) as usize {
            banc.relacher(InputKind::Primary);
        }
        banc.image();
        let courant = match banc.etat() {
            CharacterState::ComboMelee2(c) => Some(c.completed_strikes),
            _ => None,
        };
        if courant.is_some() && courant != avant {
            coups += 1;
        }
        avant = courant;
    }
    assert!(
        coups >= 2,
        "le geste enchaîne au moins deux coups ({coups})"
    );
    let clip = clip("hache", Geste::Maintenu {
        touche: InputKind::Primary,
        secondes: SECONDES,
    });
    let testees: Vec<usize> = images_de_melee(&clip)
        .iter()
        .filter(|(_, z)| z.testee)
        .map(|(n, _)| *n)
        .collect();
    assert_eq!(
        testees.len(),
        coups,
        "une image testée par coup : {testees:?}"
    );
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
    banc.mettre_en_place();
    banc.tourner(vek::Vec2::unit_x());
    let mut vus = 0;
    for i in 0..clip.images.len() {
        banc.appuyer(InputKind::Ability(0));
        if i > 0 {
            banc.relacher(InputKind::Ability(0));
        }
        banc.image();
        let zones = zones(&banc, &banc.etat(), false);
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

#[test]
fn la_trajectoire_reste_apres_le_tir() {
    // Revue finale AN, point 4 : la trajectoire n'est pas visible à la seule
    // image du tir (1/60 s) ; elle reste, la même, jusqu'à la fin de sa vie.
    let clip = clip("arc", Geste::Maintenu {
        touche: InputKind::Primary,
        secondes: 1.0,
    });
    let avec_tir: Vec<usize> = clip
        .images
        .iter()
        .enumerate()
        .filter(|(_, i)| i.zones.iter().any(|z| z.genre == GenreAtelier::Projectile))
        .map(|(n, _)| n)
        .collect();
    assert!(avec_tir.len() > 1, "la trajectoire dure plus d'une image");
    assert!(
        avec_tir.windows(2).all(|w| w[1] == w[0] + 1),
        "sans trou : {avec_tir:?}"
    );
}
