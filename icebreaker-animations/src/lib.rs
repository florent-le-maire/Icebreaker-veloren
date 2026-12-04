//! Icebreaker : l'atelier des animations (docs/icebreaker/PLAN-ANIMATIONS.md,
//! jalon AN).
//!
//! Joue un geste (clic, clic maintenu, compétence, ultime) sur un humanoïde
//! avec le vrai système de combat (`character_behavior`), passe chaque image
//! dans le choix de pose du client et sert le résultat à une page
//! three.js. Rien n'y est recopié du jeu : c'est ce qui garantit que la page
//! montre ce que le jeu jouera.

pub mod banc;
pub mod catalogue;
pub mod famille;
pub mod modele;
pub mod serveur;
pub mod simulation;

pub use catalogue::{Catalogue, ClasseCat, GesteCat, JeuCat, Peuple, Sexe, catalogue};
pub use famille::{FamilleDeCorps, Humanoides};
pub use modele::{Modele, Os, Voxel, modele};
pub use simulation::{Clip, GenreAtelier, Geste, Image, Requete, Zone, simuler_clip};
