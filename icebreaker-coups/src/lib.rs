//! Icebreaker : le jeu de coups de mêlée (jalon GU, `docs/icebreaker/PLAN-GUERRIER.md`, décision 0025).
//!
//! Un fichier par arme (`assets/icebreaker/coups/<arme>.ron`) décrit ses coups : trois temps (préparation, frappe,
//! récupération), la forme de la zone qui suit la lame, dégâts, équilibre, poussée, endurance, animation. Le jeu
//! (`common`), l'IA (`icebreaker-ia`) et le debug (`voxygen`) lisent tous ces mêmes données. Règles : GU-1 à GU-7 de
//! `docs/icebreaker/design/combat.md`.

pub mod deroule;
pub mod donnees;
pub mod forme;
pub mod peuple;

pub use deroule::{Action, Deroule, Entrees, Evenement, Phase};
pub use donnees::*;
pub use forme::{Cible, touche, zone_en_segments};
pub use peuple::effectif;
