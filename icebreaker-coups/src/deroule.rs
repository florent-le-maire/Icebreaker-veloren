//! Le déroulé d'un coup (GU-2, GU-4 à GU-6) : phases, enchaînement, charge, garde. Le jeu fait avancer un `Deroule`
//! à chaque tick avec les entrées tenues ; il rend ce qui se passe (frappe qui commence, endurance à payer…).

use crate::donnees::{Coup, JeuDeCoups};
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Preparation,
    Frappe,
    Recuperation,
    /// Attaque lourde : on tient le clic droit.
    Charge,
    /// Garde levée.
    Garde,
    /// Plus rien : le personnage reprend la main.
    Fini,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    /// Coup `n` de la suite du clic gauche.
    Leger(usize),
    Lourd,
    Garde,
    /// Poussée au bouclier, depuis la garde.
    DepuisGarde,
}

/// Ce que le personnage tient à ce tick, et son endurance.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Entrees {
    pub primaire: bool,
    pub secondaire: bool,
    pub endurance: f32,
}

#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Evenement {
    FrappeCommence,
    FrappeFinie,
    /// Le coup léger `n` suit.
    Enchaine(usize),
    /// L'attaque lourde part, chargée de 0 à 1.
    Relache { charge: f32 },
    /// Endurance à retirer.
    Payer(f32),
    GardeLevee,
    GardeBaissee,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Deroule {
    pub action: Action,
    pub phase: Phase,
    /// Secondes passées dans la phase.
    pub temps: f32,
    /// Charge de l'attaque lourde, 0 à 1.
    pub charge: f32,
    a_payer: bool,
    demande: bool,
}

/// Tolérance sur les fins de phase (les pas de temps flottants s'additionnent mal).
const EPS: f32 = 1e-4;

impl Deroule {
    /// Premier coup : clic gauche → coup léger 0 ; clic droit → lourd ou garde. `None` à sec (EN.2) ou si l'arme n'a
    /// rien pour ce clic.
    pub fn commencer(jeu: &JeuDeCoups, secondaire: bool, endurance: f32) -> Option<Deroule> {
        if endurance <= 0.0 {
            return None;
        }
        let (action, phase) = if !secondaire {
            (Action::Leger(0), Phase::Preparation)
        } else if jeu.lourd.is_some() {
            (Action::Lourd, Phase::Preparation)
        } else if jeu.garde.is_some() {
            (Action::Garde, Phase::Garde)
        } else {
            return None;
        };
        Some(Deroule {
            action,
            phase,
            temps: 0.0,
            charge: 0.0,
            a_payer: true,
            demande: false,
        })
    }

    pub fn avancer(&mut self, jeu: &JeuDeCoups, dt: f32, e: &Entrees) -> Vec<Evenement> {
        let mut ev = Vec::new();
        if self.a_payer {
            self.a_payer = false;
            self.debut(jeu, &mut ev);
        }
        let mut reste = dt;
        loop {
            match self.phase {
                Phase::Fini => break,
                Phase::Garde => {
                    if !e.secondaire {
                        ev.push(Evenement::GardeBaissee);
                        self.phase = Phase::Fini;
                        break;
                    }
                    if e.primaire && e.endurance > 0.0 && jeu.depuis_garde.is_some() {
                        self.passer(Action::DepuisGarde, Phase::Preparation);
                        self.debut(jeu, &mut ev);
                        continue;
                    }
                    self.temps += reste;
                    break;
                },
                Phase::Charge => {
                    let Some(lourd) = &jeu.lourd else {
                        self.phase = Phase::Fini;
                        break;
                    };
                    if !e.secondaire || e.endurance <= 0.0 || self.charge >= 1.0 {
                        ev.push(Evenement::Relache {
                            charge: self.charge,
                        });
                        ev.push(Evenement::FrappeCommence);
                        self.phase = Phase::Frappe;
                        self.temps = 0.0;
                        continue;
                    }
                    let pas = reste.min((1.0 - self.charge) * lourd.charge_max);
                    ev.push(Evenement::Payer(lourd.endurance_par_seconde * pas));
                    self.charge += pas / lourd.charge_max;
                    if self.charge >= 1.0 - EPS {
                        self.charge = 1.0;
                    }
                    self.temps += pas;
                    reste -= pas;
                    if reste <= 0.0 {
                        break;
                    }
                },
                Phase::Preparation | Phase::Frappe | Phase::Recuperation => {
                    let Some(coup) = self.coup(jeu).cloned() else {
                        self.phase = Phase::Fini;
                        break;
                    };
                    if let Action::Leger(n) = self.action {
                        let dans_la_fenetre = match self.phase {
                            Phase::Frappe => true,
                            Phase::Recuperation => self.temps <= coup.enchainer,
                            _ => false,
                        };
                        if e.primaire && dans_la_fenetre {
                            self.demande = true;
                        }
                        if self.phase == Phase::Recuperation && self.demande && e.endurance > 0.0 {
                            let suivant = (n + 1) % jeu.leger.len();
                            ev.push(Evenement::Enchaine(suivant));
                            self.passer(Action::Leger(suivant), Phase::Preparation);
                            self.debut(jeu, &mut ev);
                            continue;
                        }
                    }
                    let duree = match self.phase {
                        Phase::Preparation => coup.preparation,
                        Phase::Frappe => coup.frappe,
                        _ => coup.recuperation,
                    };
                    let restant = duree - self.temps;
                    if reste < restant - EPS {
                        self.temps += reste;
                        break;
                    }
                    reste = (reste - restant).max(0.0);
                    self.temps = 0.0;
                    match self.phase {
                        Phase::Preparation if self.action == Action::Lourd => {
                            self.phase = Phase::Charge;
                        },
                        Phase::Preparation => {
                            ev.push(Evenement::FrappeCommence);
                            self.phase = Phase::Frappe;
                        },
                        Phase::Frappe => {
                            ev.push(Evenement::FrappeFinie);
                            self.phase = Phase::Recuperation;
                        },
                        _ => {
                            if self.action == Action::DepuisGarde && e.secondaire {
                                self.passer(Action::Garde, Phase::Garde);
                                // Revenir en garde après une poussée ne rouvre pas la parade.
                                self.temps = jeu.garde.as_ref().map_or(0.0, |g| g.parade);
                                ev.push(Evenement::GardeLevee);
                            } else {
                                self.phase = Phase::Fini;
                            }
                        },
                    }
                },
            }
        }
        ev
    }

    /// Le coup joué (rien pendant la garde).
    pub fn coup<'a>(&self, jeu: &'a JeuDeCoups) -> Option<&'a Coup> {
        match self.action {
            Action::Leger(n) => jeu.leger.get(n),
            Action::Lourd => jeu.lourd.as_ref().map(|c| &c.coup),
            Action::DepuisGarde => jeu.depuis_garde.as_ref(),
            Action::Garde => None,
        }
    }

    /// Avancement 0..=1 dans la phase (la charge pendant la charge, 0 en garde).
    pub fn avancement(&self, jeu: &JeuDeCoups) -> f32 {
        let duree = match (self.phase, self.coup(jeu)) {
            (Phase::Charge, _) => return self.charge,
            (Phase::Preparation, Some(c)) => c.preparation,
            (Phase::Frappe, Some(c)) => c.frappe,
            (Phase::Recuperation, Some(c)) => c.recuperation,
            (Phase::Fini, _) => return 1.0,
            _ => return 0.0,
        };
        (self.temps / duree).clamp(0.0, 1.0)
    }

    /// Une ligne pour le debug (GU.5) : coup, phase, temps écoulé / durée en ms, fenêtre d'enchaînement.
    pub fn texte_debug(&self, jeu: &JeuDeCoups) -> String {
        let ms = |s: f32| (s * 1000.0).round();
        let Some(coup) = self.coup(jeu) else {
            let parade = jeu.garde.as_ref().is_some_and(|g| self.temps < g.parade);
            return format!(
                "Garde — {} ms{}",
                ms(self.temps),
                if parade { " — parade" } else { "" }
            );
        };
        let (phase, duree) = match self.phase {
            Phase::Preparation => ("préparation", coup.preparation),
            Phase::Frappe => ("frappe", coup.frappe),
            Phase::Recuperation => ("récupération", coup.recuperation),
            Phase::Charge => ("charge", jeu.lourd.as_ref().map_or(0.0, |l| l.charge_max)),
            Phase::Garde | Phase::Fini => ("fin", 0.0),
        };
        let enchainer = matches!(self.action, Action::Leger(_))
            && match self.phase {
                Phase::Frappe => true,
                Phase::Recuperation => self.temps <= coup.enchainer,
                _ => false,
            };
        format!(
            "{} — {phase} — {}/{} ms{}",
            coup.nom,
            ms(self.temps),
            ms(duree),
            if enchainer { " — enchaîner" } else { "" }
        )
    }

    fn passer(&mut self, action: Action, phase: Phase) {
        self.action = action;
        self.phase = phase;
        self.temps = 0.0;
        self.charge = 0.0;
        self.demande = false;
    }

    /// Ce qui arrive au début d'une action : le coup se paie, la garde se lève.
    fn debut(&self, jeu: &JeuDeCoups, ev: &mut Vec<Evenement>) {
        match self.coup(jeu) {
            Some(c) => ev.push(Evenement::Payer(c.endurance)),
            None => ev.push(Evenement::GardeLevee),
        }
    }
}