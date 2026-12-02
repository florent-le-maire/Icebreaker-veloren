//! Icebreaker IN.2 : le contrat d'une expédition (`docs/icebreaker/decisions/0025`, `PLAN-INSTANCES.md`). Le
//! village l'écrit, le serveur d'instance le lit à son lancement (`ICEBREAKER_CONTRAT` = chemin du fichier) : il dit
//! quel lieu tirer et avec quelle graine. Le même contrat donne toujours le même lieu.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// La variable d'environnement qui donne le chemin du contrat à un serveur d'instance.
pub const VARIABLE: &str = "ICEBREAKER_CONTRAT";

/// Ce qu'une expédition demande à son instance. Un champ absent prend la valeur par défaut du lieu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Contrat {
    /// La sorte de lieu, comme `-Site` du lanceur : `Genere`, `Grotte`, `Foret`, `Canyon`.
    pub lieu: String,
    /// La graine du lieu.
    pub graine: u64,
    /// La difficulté de l'expédition, 1 à 6 (`difficulte.ron`).
    pub difficulte: Option<u8>,
    /// Le preset de forme (`formes.ron` du lieu) ; rien : tiré par la graine.
    pub profil: Option<String>,
    /// L'espèce qui peuple le lieu (celle de la zone) ; rien : tirée par la graine.
    pub espece: Option<String>,
    /// Donjon généré : `small`, `medium`, `large`.
    pub taille: Option<String>,
    /// Donjon généré : `killChief`, `rescue`, `loot`, `clear`, `explore`, `bossLair`.
    pub objectif: Option<String>,
    /// Donjon généré : qui l'habite (`factions` de `generation.ron`).
    pub faction: Option<String>,
    /// Donjon généré : `forest`, `mountain`, `swamp`.
    pub region: Option<String>,
    /// Donjon généré : `spring`, `summer`, `autumn`, `winter`.
    pub saison: Option<String>,
    /// Donjon généré : le nombre d'ennemis, `low`, `medium`, `high`.
    pub ennemis: Option<String>,
    /// Grotte : son ambiance.
    pub ambiance: Option<String>,
    /// Les pseudos des membres du groupe.
    pub groupe: Vec<String>,
    /// Le port de jeu du serveur village, où le groupe revient (`/rentrer`, portail).
    pub retour: Option<u16>,
    /// Le nom de la zone de l'expédition (`zones.ron`), qui gagnera son XP ; rien : le lieu n'est d'aucune zone.
    pub zone: Option<String>,
}

impl Contrat {
    /// Le contrat écrit dans `texte` (RON).
    pub fn lire(texte: &str) -> Result<Self, String> {
        let contrat: Self = ron::from_str(texte).map_err(|e| e.to_string())?;
        if contrat.lieu.is_empty() {
            return Err("le contrat ne dit pas quel lieu tirer (`lieu`)".into());
        }
        Ok(contrat)
    }

    /// Le texte (RON) de ce contrat, que `lire` relit tel quel.
    pub fn ecrire(&self) -> String {
        ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default()).expect("un contrat s'écrit toujours en RON")
    }
}

/// Le contrat de ce serveur, s'il a été lancé avec un (`ICEBREAKER_CONTRAT`). Un contrat illisible arrête le
/// serveur : une instance ne doit pas tourner avec un autre lieu que celui demandé.
pub fn du_lancement() -> Option<&'static Contrat> {
    static CONTRAT: OnceLock<Option<Contrat>> = OnceLock::new();
    CONTRAT
        .get_or_init(|| {
            let chemin = std::env::var_os(VARIABLE).filter(|c| !c.is_empty())?;
            let texte = std::fs::read_to_string(&chemin)
                .unwrap_or_else(|e| panic!("Icebreaker : contrat {chemin:?} illisible : {e}"));
            Some(Contrat::lire(&texte).unwrap_or_else(|e| panic!("Icebreaker : contrat {chemin:?} invalide : {e}")))
        })
        .as_ref()
}
/// Le contrat de ce serveur s'il est l'instance d'une expédition lancée par un village (son contrat dit où
/// revenir). Un lieu lancé seul pour un essai (`icebreaker.ps1 donjon`) a un contrat sans retour : il tire son
/// lieu de la même façon, mais ne s'arrête pas de lui-même et ne rend rien à un village.
pub fn d_expedition() -> Option<&'static Contrat> { du_lancement().filter(|contrat| contrat.retour.is_some()) }


#[cfg(test)]
mod tests {
    use super::*;

    fn complet() -> Contrat {
        Contrat {
            lieu: "Grotte".into(),
            graine: 4_000_000_123,
            difficulte: Some(4),
            profil: Some("gouffre".into()),
            espece: Some("dwarf".into()),
            taille: Some("large".into()),
            objectif: Some("rescue".into()),
            faction: Some("bandits".into()),
            region: Some("swamp".into()),
            saison: Some("winter".into()),
            ennemis: Some("high".into()),
            ambiance: Some("glace".into()),
            groupe: vec!["Flo".into(), "Sayanel".into()],
            retour: Some(14100),
            zone: Some("Grotte".into()),
        }
    }

    /// Décision 0025 : le village écrit le contrat, l'instance le relit ; rien ne se perd en route.
    #[test]
    fn un_contrat_ecrit_se_relit_tel_quel() {
        let contrat = complet();
        assert_eq!(Contrat::lire(&contrat.ecrire()), Ok(contrat));
    }

    /// Un champ absent prend la valeur par défaut du lieu : le lieu et la graine suffisent.
    #[test]
    fn le_lieu_et_la_graine_suffisent() {
        let contrat = Contrat::lire("(lieu: \"Foret\", graine: 7)").unwrap();
        assert_eq!(contrat, Contrat { lieu: "Foret".into(), graine: 7, ..Contrat::default() });
    }

    /// Une faute de frappe dans un champ ne doit pas donner un autre lieu que celui demandé.
    #[test]
    fn un_champ_inconnu_est_refuse() {
        assert!(Contrat::lire("(lieu: \"Foret\", graine: 7, profile: Some(\"immense\"))").is_err());
    }

    /// Un contrat sans lieu ne dit pas quoi tirer.
    #[test]
    fn un_contrat_sans_lieu_est_refuse() {
        assert!(Contrat::lire("(graine: 7)").is_err());
    }
}
