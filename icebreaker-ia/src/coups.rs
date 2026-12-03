//! Icebreaker GU.9 : le coup que choisit un ennemi qui a un jeu de coups (crate `icebreaker-coups`,
//! `docs/icebreaker/PLAN-GUERRIER.md`). Le serveur garde le déplacement de Veloren et remplace ses clics par
//! l'entrée rendue ici ; la défense (esquive, parade) reste celle de `reactions::defense`.

/// Ce que son jeu de coups lui permet (portées en blocs, déjà à l'échelle de son corps et de son peuple).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moyens {
    /// Portée du premier coup léger.
    pub portee_leger: f32,
    /// Portée de l'attaque lourde, s'il en a une.
    pub portee_lourd: Option<f32>,
    /// Portée de la poussée depuis la garde, s'il en a une.
    pub portee_poussee: Option<f32>,
    /// Il a une garde.
    pub garde: bool,
}

/// Où en est le duel avec sa cible.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Duel {
    pub distance: f32,
    pub endurance: f32,
    pub cible_en_garde: bool,
    /// Il est lui-même en garde.
    pub en_garde: bool,
}

/// L'entrée à tenir : clic gauche (`Leger`, `Pousser` depuis la garde), clic droit (`Lourd`, `Garde`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entree {
    Leger,
    Lourd,
    Garde,
    Pousser,
}

/// Son coup (règles du joueur, GU-7) : rien sans endurance ni hors de portée ; une cible en garde appelle le lourd,
/// ou la garde puis la poussée ; sinon un léger, ou le lourd juste au-delà des légers.
pub fn choisir_coup(moyens: &Moyens, duel: &Duel) -> Option<Entree> {
    if duel.endurance <= 0.0 {
        return None;
    }
    let porte = |portee: Option<f32>| portee.is_some_and(|p| duel.distance <= p);
    if duel.en_garde && porte(moyens.portee_poussee) {
        return Some(Entree::Pousser);
    }
    let a_portee = duel.distance <= moyens.portee_leger || porte(moyens.portee_lourd);
    if duel.cible_en_garde && a_portee {
        if porte(moyens.portee_lourd) {
            return Some(Entree::Lourd);
        }
        if moyens.garde && moyens.portee_poussee.is_some() {
            return Some(Entree::Garde);
        }
    }
    if duel.distance <= moyens.portee_leger {
        Some(Entree::Leger)
    } else if porte(moyens.portee_lourd) {
        Some(Entree::Lourd)
    } else {
        None
    }
}
