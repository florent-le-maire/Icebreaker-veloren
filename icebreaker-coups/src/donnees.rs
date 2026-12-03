//! Format des fichiers `assets/icebreaker/coups/` (règles GU-1 à GU-6 de `design/combat.md`).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Le jeu de coups d'une arme (`coups/<arme>.ron`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JeuDeCoups {
    pub nom: String,
    /// La suite du clic gauche (GU-4) : après le dernier, on repart du premier.
    pub leger: Vec<Coup>,
    /// Clic droit maintenu : attaque lourde chargée (GU-5).
    #[serde(default)]
    pub lourd: Option<Charge>,
    /// Clic droit maintenu : garde (GU-6). Une arme a `lourd` ou `garde`, pas les deux.
    #[serde(default)]
    pub garde: Option<Garde>,
    /// Clic gauche pendant la garde : poussée au bouclier (GU-6).
    #[serde(default)]
    pub depuis_garde: Option<Coup>,
}

/// Un coup : trois temps (GU-2), sa zone (GU-3), ce qu'il fait.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Coup {
    pub nom: String,
    /// Secondes avant la frappe.
    pub preparation: f32,
    /// Secondes pendant lesquelles la zone balaie et touche.
    pub frappe: f32,
    /// Secondes après la frappe, sans défense.
    pub recuperation: f32,
    /// Fenêtre d'enchaînement : jusqu'à tant de secondes après la fin de la frappe (GU-4).
    pub enchainer: f32,
    pub zone: Forme,
    /// Dégâts de base, multipliés par la puissance de l'arme (comme une capacité Veloren).
    pub degats: f32,
    /// Perte d'équilibre (poise) infligée.
    pub equilibre: f32,
    /// Force de la poussée (knockback).
    pub poussee: f32,
    /// Endurance payée au début du coup (EN.2).
    pub endurance: f32,
    /// Élan vers l'avant au début de la frappe.
    #[serde(default)]
    pub avance: f32,
    /// Vitesse de déplacement pendant le coup (1 = normale).
    pub vitesse_deplacement: f32,
    pub animation: Animation,
}

/// L'animation jouée : id complet d'une animation Veloren (ou des nôtres) et numéro d'étape dans une suite.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Animation {
    pub id: String,
    #[serde(default)]
    pub etape: u32,
}

/// Sens d'un slash horizontal, vu par celui qui frappe.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sens {
    GaucheDroite,
    DroiteGauche,
}

/// La forme de la zone (GU-3). Longueurs en blocs, angle total en degrés.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Forme {
    /// Slash horizontal : large et plat, se remplit dans le sens du slash.
    Arc {
        portee: f32,
        angle: f32,
        hauteur: f32,
        sens: Sens,
    },
    /// Slash vertical : étroit et haut, balaie de haut en bas.
    Bande {
        portee: f32,
        largeur: f32,
        hauteur: f32,
    },
    /// Estoc : long et fin, s'allonge vers l'avant.
    Estoc { portee: f32, largeur: f32 },
}

impl Forme {
    pub fn portee(&self) -> f32 {
        match self {
            Forme::Arc { portee, .. } | Forme::Bande { portee, .. } | Forme::Estoc { portee, .. } => {
                *portee
            },
        }
    }
}

/// Attaque lourde (GU-5) : le coup part au relâchement, plus fort selon la charge.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Charge {
    pub coup: Coup,
    /// Secondes pour une charge pleine.
    pub charge_max: f32,
    /// Endurance qui coule tant qu'on tient.
    pub endurance_par_seconde: f32,
    /// Dégâts en plus à charge pleine (1 = le double).
    pub bonus_max: f32,
}

/// Garde (GU-6).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Garde {
    /// Angle total couvert devant soi, en degrés.
    pub angle: f32,
    pub vitesse_deplacement: f32,
    /// Fenêtre de parade au lever de la garde, en secondes.
    pub parade: f32,
    /// Dégâts arrêtés par coup, multipliés par la puissance du bouclier (comme `block_strength` de Veloren).
    pub force: f32,
}

/// `coups/armes.ron` : quelles mains donnent quel jeu (GU-1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Armes {
    pub jeux: Vec<EntreeArme>,
}

/// Une ligne de `armes.ron` : main droite (outil, « One »/« Two »), main gauche (outil ou rien), jeu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EntreeArme {
    pub droite: (String, String),
    #[serde(default)]
    pub gauche: Option<String>,
    pub jeu: String,
}

impl Armes {
    /// Le jeu de coups des mains tenues, ou `None` (combat de Veloren).
    pub fn jeu_pour(&self, droite: (&str, &str), gauche: Option<&str>) -> Option<&str> {
        self.jeux
            .iter()
            .find(|e| {
                e.droite.0 == droite.0 && e.droite.1 == droite.1 && e.gauche.as_deref() == gauche
            })
            .map(|e| e.jeu.as_str())
    }
}

/// `coups/peuples.ron` : les chiffres d'un peuple (GU-1).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Peuples {
    pub races: HashMap<String, Facteurs>,
}

#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Facteurs {
    #[serde(default = "un")]
    pub vitesse: f32,
    #[serde(default = "un")]
    pub degats: f32,
    #[serde(default = "un")]
    pub portee: f32,
}

fn un() -> f32 { 1.0 }

impl Default for Facteurs {
    fn default() -> Self {
        Facteurs {
            vitesse: 1.0,
            degats: 1.0,
            portee: 1.0,
        }
    }
}

impl Peuples {
    /// Les facteurs d'une race ; 1 partout pour une race absente.
    pub fn facteurs(&self, race: &str) -> Facteurs {
        self.races.get(race).copied().unwrap_or_default()
    }
}

impl JeuDeCoups {
    /// Ce que font les clics, en une ligne (GU.10, `/entrainement arme`).
    pub fn touches(&self) -> String {
        let suite: Vec<&str> = self.leger.iter().map(|c| c.nom.as_str()).collect();
        let mut texte = format!("clic gauche : {}", suite.join(" → "));
        if let Some(lourd) = &self.lourd {
            texte += &format!(" ; clic droit tenu : {}", lourd.coup.nom);
        }
        if self.garde.is_some() {
            texte += " ; clic droit tenu : garde";
        }
        if let Some(coup) = &self.depuis_garde {
            texte += &format!(" ; clic gauche en garde : {}", coup.nom);
        }
        texte
    }

    /// Refuse un fichier incohérent : suite vide, temps nul ou négatif, charge nulle.
    pub fn valider(&self) -> Result<(), String> {
        if self.leger.is_empty() {
            return Err(format!("{} : suite de coups légers vide", self.nom));
        }
        let lourd = self.lourd.as_ref().map(|c| &c.coup);
        for coup in self.leger.iter().chain(lourd).chain(self.depuis_garde.as_ref()) {
            coup.valider()?;
        }
        if let Some(charge) = &self.lourd
            && charge.charge_max <= 0.0
        {
            return Err(format!("{} : charge_max doit être positive", self.nom));
        }
        Ok(())
    }
}

impl Coup {
    fn valider(&self) -> Result<(), String> {
        let temps = [
            ("preparation", self.preparation),
            ("frappe", self.frappe),
            ("recuperation", self.recuperation),
        ];
        match temps.iter().find(|(_, t)| *t <= 0.0) {
            Some((nom, t)) => Err(format!("{} : {nom} = {t}, doit être positif", self.nom)),
            None => Ok(()),
        }
    }
}
