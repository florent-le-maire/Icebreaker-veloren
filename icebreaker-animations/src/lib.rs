//! Icebreaker : l'atelier des animations (docs/icebreaker/PLAN-ANIMATIONS.md,
//! jalon AN).
//!
//! Joue un geste (clic, clic maintenu, compétence, ultime) sur un humanoïde
//! avec le vrai système de combat (`character_behavior`), passe chaque image
//! dans le choix de pose du client et sert le résultat à une page
//! three.js. Rien n'y est recopié du jeu : c'est ce qui garantit que la page
//! montre ce que le jeu jouera.

pub mod banc;
pub mod simulation;

pub use simulation::{Clip, Geste, Image, Requete, simuler_clip};
