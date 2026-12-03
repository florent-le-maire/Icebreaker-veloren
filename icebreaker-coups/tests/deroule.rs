//! GU.3 : le déroulé d'un coup (règles GU-2, GU-4, GU-5, GU-6 et EN.2 de `design/combat.md`).

use icebreaker_coups::{Action, Deroule, Entrees, Evenement, JeuDeCoups, Phase};

fn lire(nom: &str) -> JeuDeCoups {
    let chemin = format!("{}/../assets/icebreaker/coups/{nom}.ron", env!("CARGO_MANIFEST_DIR"));
    ron::from_str(&std::fs::read_to_string(&chemin).unwrap()).unwrap()
}

const DT: f32 = 1.0 / 60.0;

fn entrees(primaire: bool, secondaire: bool) -> Entrees {
    Entrees {
        primaire,
        secondaire,
        endurance: 100.0,
    }
}

/// Avance de `secondes` par pas de DT ; rend tous les événements.
fn pendant(d: &mut Deroule, jeu: &JeuDeCoups, secondes: f32, e: Entrees) -> Vec<Evenement> {
    let mut tout = Vec::new();
    let mut t = 0.0;
    while t < secondes - 1e-6 {
        tout.extend(d.avancer(jeu, DT, &e));
        t += DT;
    }
    tout
}

fn payes(ev: &[Evenement]) -> f32 {
    ev.iter()
        .map(|e| match e {
            Evenement::Payer(x) => *x,
            _ => 0.0,
        })
        .sum()
}

// GU-2 : préparation, frappe (seul moment où ça touche), récupération, puis fin.
#[test]
fn phases_dans_l_ordre() {
    let jeu = lire("grande_epee");
    let c = jeu.leger[0].clone();
    let mut d = Deroule::commencer(&jeu, false, 100.0).unwrap();
    assert_eq!((d.action, d.phase), (Action::Leger(0), Phase::Preparation));
    let ev = d.avancer(&jeu, DT, &entrees(false, false));
    assert!(ev.contains(&Evenement::Payer(c.endurance)), "le coup se paie au début (EN.2)");
    let ev = pendant(&mut d, &jeu, c.preparation, entrees(false, false));
    assert!(ev.contains(&Evenement::FrappeCommence));
    assert_eq!(d.phase, Phase::Frappe);
    let ev = pendant(&mut d, &jeu, c.frappe, entrees(false, false));
    assert!(ev.contains(&Evenement::FrappeFinie));
    assert_eq!(d.phase, Phase::Recuperation);
    pendant(&mut d, &jeu, c.recuperation, entrees(false, false));
    assert_eq!(d.phase, Phase::Fini);
}

// Un pas de temps énorme traverse toutes les phases et rend quand même la frappe.
#[test]
fn grand_pas_ne_saute_pas_la_frappe() {
    let jeu = lire("grande_epee");
    let mut d = Deroule::commencer(&jeu, false, 100.0).unwrap();
    let ev = d.avancer(&jeu, 10.0, &entrees(false, false));
    assert!(ev.contains(&Evenement::FrappeCommence));
    assert!(ev.contains(&Evenement::FrappeFinie));
    assert_eq!(d.phase, Phase::Fini);
}

// GU-4 : un clic pendant la frappe lance le coup suivant.
#[test]
fn clic_pendant_la_frappe_enchaine() {
    let jeu = lire("grande_epee");
    let c = jeu.leger[0].clone();
    let mut d = Deroule::commencer(&jeu, false, 100.0).unwrap();
    pendant(&mut d, &jeu, c.preparation + DT, entrees(false, false));
    assert_eq!(d.phase, Phase::Frappe);
    d.avancer(&jeu, DT, &entrees(true, false));
    let ev = pendant(&mut d, &jeu, c.frappe, entrees(false, false));
    assert!(ev.contains(&Evenement::Enchaine(1)));
    assert!(ev.contains(&Evenement::Payer(jeu.leger[1].endurance)));
    assert_eq!((d.action, d.phase), (Action::Leger(1), Phase::Preparation));
}

// GU-4 : un clic dans la fenêtre après la frappe enchaîne aussi.
#[test]
fn clic_dans_la_fenetre_enchaine() {
    let jeu = lire("grande_epee");
    let c = jeu.leger[0].clone();
    let mut d = Deroule::commencer(&jeu, false, 100.0).unwrap();
    pendant(&mut d, &jeu, c.preparation + c.frappe + c.enchainer / 2.0, entrees(false, false));
    assert_eq!(d.phase, Phase::Recuperation);
    let ev = d.avancer(&jeu, DT, &entrees(true, false));
    assert!(ev.contains(&Evenement::Enchaine(1)));
}

// GU-4 : trop tard, pas d'enchaînement ; la suite recommence au premier coup.
#[test]
fn clic_trop_tard_n_enchaine_pas() {
    let jeu = lire("grande_epee");
    let c = jeu.leger[0].clone();
    let mut d = Deroule::commencer(&jeu, false, 100.0).unwrap();
    pendant(&mut d, &jeu, c.preparation + c.frappe + c.enchainer + 0.05, entrees(false, false));
    assert_eq!(d.phase, Phase::Recuperation);
    let ev = pendant(&mut d, &jeu, c.recuperation, entrees(true, false));
    assert!(!ev.iter().any(|e| matches!(e, Evenement::Enchaine(_))));
    assert_eq!(d.phase, Phase::Fini);
}

// GU-4 : après le dernier coup, on repart du premier.
#[test]
fn troisieme_coup_revient_au_premier() {
    let jeu = lire("epee_bouclier");
    let mut d = Deroule::commencer(&jeu, false, 100.0).unwrap();
    let ev = pendant(&mut d, &jeu, 3.0, entrees(true, false));
    let suites: Vec<usize> = ev
        .iter()
        .filter_map(|e| match e {
            Evenement::Enchaine(n) => Some(*n),
            _ => None,
        })
        .collect();
    assert!(suites.starts_with(&[1, 2, 0]), "{suites:?}");
}

// GU-5 : le coup lourd part au relâchement, chargé du temps tenu.
#[test]
fn relacher_le_clic_droit_fait_partir_le_coup() {
    let jeu = lire("grande_epee");
    let charge = jeu.lourd.clone().unwrap();
    let mut d = Deroule::commencer(&jeu, true, 100.0).unwrap();
    assert_eq!(d.action, Action::Lourd);
    pendant(&mut d, &jeu, charge.coup.preparation, entrees(false, true));
    assert_eq!(d.phase, Phase::Charge);
    let tenu = charge.charge_max / 2.0;
    pendant(&mut d, &jeu, tenu, entrees(false, true));
    assert_eq!(d.phase, Phase::Charge);
    let ev = d.avancer(&jeu, DT, &entrees(false, false));
    let partie = ev.iter().find_map(|e| match e {
        Evenement::Relache { charge } => Some(*charge),
        _ => None,
    });
    let partie = partie.expect("le coup part au relâchement");
    assert!((partie - 0.5).abs() < 0.05, "charge {partie}");
    assert!(ev.contains(&Evenement::FrappeCommence));
}

// GU-5 : l'endurance coule tant qu'on tient.
#[test]
fn l_endurance_coule_pendant_le_maintien() {
    let jeu = lire("grande_epee");
    let charge = jeu.lourd.clone().unwrap();
    let mut d = Deroule::commencer(&jeu, true, 100.0).unwrap();
    pendant(&mut d, &jeu, charge.coup.preparation, entrees(false, true));
    let tenu = 0.6;
    let ev = pendant(&mut d, &jeu, tenu, entrees(false, true));
    let attendu = charge.endurance_par_seconde * tenu;
    assert!((payes(&ev) - attendu).abs() < 0.6, "payé {} au lieu de {attendu}", payes(&ev));
}

// GU-5 : à sec, le coup part.
#[test]
fn endurance_vide_fait_partir_le_coup() {
    let jeu = lire("grande_epee");
    let charge = jeu.lourd.clone().unwrap();
    let mut d = Deroule::commencer(&jeu, true, 100.0).unwrap();
    pendant(&mut d, &jeu, charge.coup.preparation, entrees(false, true));
    let a_sec = Entrees {
        primaire: false,
        secondaire: true,
        endurance: 0.0,
    };
    let ev = d.avancer(&jeu, DT, &a_sec);
    assert!(ev.iter().any(|e| matches!(e, Evenement::Relache { .. })));
}

// GU-5 : à charge pleine, le coup part tout seul, chargé à 1.
#[test]
fn charge_plafonnee() {
    let jeu = lire("grande_epee");
    let charge = jeu.lourd.clone().unwrap();
    let mut d = Deroule::commencer(&jeu, true, 100.0).unwrap();
    let ev = pendant(&mut d, &jeu, charge.coup.preparation + charge.charge_max + 0.1, entrees(false, true));
    assert!(ev.contains(&Evenement::Relache { charge: 1.0 }));
}

// GU-6 : la garde tient tant qu'on tient le clic droit.
#[test]
fn garde_tenue_tant_que_clic_droit() {
    let jeu = lire("epee_bouclier");
    let mut d = Deroule::commencer(&jeu, true, 100.0).unwrap();
    assert_eq!(d.action, Action::Garde);
    let ev = pendant(&mut d, &jeu, 2.0, entrees(false, true));
    assert!(ev.contains(&Evenement::GardeLevee));
    assert_eq!(d.phase, Phase::Garde);
    assert!(d.coup(&jeu).is_none());
    let ev = d.avancer(&jeu, DT, &entrees(false, false));
    assert!(ev.contains(&Evenement::GardeBaissee));
    assert_eq!(d.phase, Phase::Fini);
}

// GU-6 : clic gauche en garde = poussée au bouclier, puis on revient en garde si on tient encore.
#[test]
fn clic_gauche_en_garde_pousse() {
    let jeu = lire("epee_bouclier");
    let p = jeu.depuis_garde.clone().unwrap();
    let mut d = Deroule::commencer(&jeu, true, 100.0).unwrap();
    pendant(&mut d, &jeu, 0.5, entrees(false, true));
    let ev = d.avancer(&jeu, DT, &entrees(true, true));
    assert_eq!((d.action, d.phase), (Action::DepuisGarde, Phase::Preparation));
    assert!(ev.contains(&Evenement::Payer(p.endurance)));
    let ev = pendant(&mut d, &jeu, p.preparation + p.frappe + p.recuperation + 0.05, entrees(false, true));
    assert!(ev.contains(&Evenement::FrappeCommence));
    assert_eq!((d.action, d.phase), (Action::Garde, Phase::Garde));
}

// EN.2 : un coup part tant qu'il reste de l'endurance ; à sec, pas de coup.
#[test]
fn endurance_vide_pas_de_coup() {
    let jeu = lire("grande_epee");
    assert!(Deroule::commencer(&jeu, false, 0.0).is_none());
    assert!(Deroule::commencer(&jeu, false, 1.0).is_some());
}

// Une arme sans lourd ni garde ne fait rien au clic droit.
#[test]
fn clic_droit_sans_rien_ne_commence_pas() {
    let mut jeu = lire("grande_epee");
    jeu.lourd = None;
    assert!(Deroule::commencer(&jeu, true, 100.0).is_none());
}

// L'avancement va de 0 à 1 dans chaque phase.
#[test]
fn avancement_dans_la_phase() {
    let jeu = lire("grande_epee");
    let c = jeu.leger[0].clone();
    let mut d = Deroule::commencer(&jeu, false, 100.0).unwrap();
    pendant(&mut d, &jeu, c.preparation / 2.0, entrees(false, false));
    assert!((d.avancement(&jeu) - 0.5).abs() < 0.05);
}

// GU.5 : le texte du debug dit le coup, la phase, le temps écoulé sur la durée (ms) et si l'enchaînement est ouvert.
#[test]
fn texte_debug_dit_coup_phase_et_temps() {
    let jeu = lire("grande_epee");
    let c = jeu.leger[0].clone();
    let mut d = Deroule::commencer(&jeu, false, 100.0).unwrap();
    pendant(&mut d, &jeu, c.preparation + c.frappe + 0.1, entrees(false, false));
    let t = d.texte_debug(&jeu);
    assert!(t.starts_with(&c.nom), "{t}");
    assert!(t.contains("récupération"), "{t}");
    assert!(t.contains(&format!("/{} ms", (c.recuperation * 1000.0).round())), "{t}");
    assert!(t.contains("enchaîner"), "fenêtre ouverte : {t}");
    pendant(&mut d, &jeu, c.enchainer, entrees(false, false));
    assert!(!d.texte_debug(&jeu).contains("enchaîner"));
}

#[test]
fn texte_debug_de_la_garde() {
    let jeu = lire("epee_bouclier");
    let mut d = Deroule::commencer(&jeu, true, 100.0).unwrap();
    d.avancer(&jeu, DT, &entrees(false, true));
    assert!(d.texte_debug(&jeu).contains("parade"));
    pendant(&mut d, &jeu, 1.0, entrees(false, true));
    let t = d.texte_debug(&jeu);
    assert!(t.starts_with("Garde") && !t.contains("parade"), "{t}");
}
