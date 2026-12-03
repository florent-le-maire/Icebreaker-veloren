//! GU.9 : l'ennemi qui a un jeu de coups (crate icebreaker-coups) choisit lui-même son coup, avec les règles du
//! joueur (design/combat.md, GU-7) : rien hors de portée, rien sans endurance.

use icebreaker_ia::coups::{Duel, Entree, Moyens, choisir_coup};

/// Une grande épée : coups légers à 3,2, lourd à 3,5, pas de garde.
fn grande_epee() -> Moyens {
    Moyens { portee_leger: 3.2, portee_lourd: Some(3.5), portee_poussee: None, garde: false }
}

/// Une épée-bouclier : coups légers à 2,4, garde, poussée à 1,8.
fn epee_bouclier() -> Moyens {
    Moyens { portee_leger: 2.4, portee_lourd: None, portee_poussee: Some(1.8), garde: true }
}

fn duel(distance: f32) -> Duel {
    Duel { distance, endurance: 100.0, cible_en_garde: false, en_garde: false }
}

#[test]
fn hors_de_portee_pas_de_coup() {
    assert_eq!(choisir_coup(&grande_epee(), &duel(6.0)), None);
    assert_eq!(choisir_coup(&epee_bouclier(), &duel(3.0)), None);
}

#[test]
fn a_portee_coup_leger() {
    assert_eq!(choisir_coup(&grande_epee(), &duel(2.0)), Some(Entree::Leger));
    assert_eq!(choisir_coup(&epee_bouclier(), &duel(2.0)), Some(Entree::Leger));
    // Juste au-delà des légers mais dans la portée du lourd : le lourd.
    assert_eq!(choisir_coup(&grande_epee(), &duel(3.4)), Some(Entree::Lourd));
}

#[test]
fn cible_en_garde_lourd_ou_poussee() {
    let en_garde = |d| Duel { cible_en_garde: true, ..duel(d) };
    // La grande épée la brise d'un coup lourd.
    assert_eq!(choisir_coup(&grande_epee(), &en_garde(2.0)), Some(Entree::Lourd));
    // L'épée-bouclier lève sa garde, puis pousse quand la cible est à portée de bouclier.
    assert_eq!(choisir_coup(&epee_bouclier(), &en_garde(2.2)), Some(Entree::Garde));
    let moi_en_garde = |d| Duel { en_garde: true, ..en_garde(d) };
    assert_eq!(choisir_coup(&epee_bouclier(), &moi_en_garde(1.5)), Some(Entree::Pousser));
    // En garde, cible trop loin pour la poussée : il garde.
    assert_eq!(choisir_coup(&epee_bouclier(), &moi_en_garde(2.2)), Some(Entree::Garde));
}

#[test]
fn sans_endurance_rien() {
    let a_sec = Duel { endurance: 0.0, ..duel(2.0) };
    assert_eq!(choisir_coup(&grande_epee(), &a_sec), None);
    assert_eq!(choisir_coup(&epee_bouclier(), &Duel { en_garde: true, cible_en_garde: true, ..a_sec }), None);
}
