#![deny(unsafe_code)]
#![type_length_limit = "1664759"]
#![expect(clippy::option_map_unit_fn)]
#![deny(clippy::clone_on_ref_ptr)]
#![feature(
    fundamental,
    trait_alias,
    type_changing_struct_update,
    macro_metavar_expr
)]

pub use common_assets as assets;
pub use uuid;

// Modules

pub mod combat;
// Icebreaker : combat létal (multiplicateurs de dégâts).
pub mod icebreaker_combat;
pub mod icebreaker_mort;
// Icebreaker : pluie de projectiles sur une zone visée (A.23).
pub mod icebreaker_pluie;
pub mod icebreaker_portail;
// Icebreaker : balise lumineuse (jalon J).
pub mod icebreaker_balise;
// Icebreaker : panneau typé de l'interface (jalon N).
pub mod icebreaker_panneau;
// Icebreaker : jeux d'armes, compétences, ultimes et passifs (jalon A).
pub mod icebreaker_competences;
// Icebreaker : comportement de chaque race ennemie (jalon Y).
pub mod icebreaker_races;
// Icebreaker : la décision de nos ennemis (jalon IA, crate icebreaker-ia).
pub mod icebreaker_ia;
// Icebreaker : la difficulté 1 à 6 d'une expédition (jalon DF).
pub mod icebreaker_difficulte;
// Icebreaker : la roue des objets, Tab tenu (jalon RO).
pub mod icebreaker_roue;
// Icebreaker : la carte 3D de l'expédition, un objet du sac (jalon CA).
pub mod icebreaker_carte;
// Icebreaker : le lieu d'entraînement (jalon O).
pub mod icebreaker_arene;
// Icebreaker : le fantôme du village (jalon FT).
pub mod icebreaker_fantome;
// Icebreaker : tout se casse à la pioche (U.16).
pub mod icebreaker_destruction;
// Icebreaker : les minerais des filons de la grotte (U.18).
pub mod icebreaker_minerais;
// Icebreaker : l'endurance des joueurs façon FromSoftware (jalon EN).
pub mod icebreaker_endurance;
// Icebreaker : le jeu de coups de mêlée, crate icebreaker-coups (jalon GU).
pub mod icebreaker_jeu_coups;
// Icebreaker : les zones d'expédition, leur niveau, leur XP et le lot (jalon ZO).
pub mod icebreaker_zones;
// Icebreaker IN.2 : le contrat d'une expédition, lu par son serveur d'instance.
pub mod icebreaker_contrat;
// Icebreaker IN.5 : ce qu'une instance rend au village (retours des joueurs, résultat de l'expédition).
pub mod icebreaker_resultat;
pub mod comp;
pub mod consts;
pub mod resources;
pub mod shared_server_config;
pub mod uid;

pub mod astar;
pub mod calendar;
pub mod character;
pub mod clock;
pub mod cmd;
pub mod depot;
pub mod effect;
pub mod event;
pub mod explosion;
pub mod figure;
pub mod generation;
pub mod grid;
pub mod interaction;
pub mod link;
pub mod lod;
pub mod lottery;
pub mod map;
pub mod mounting;
pub mod npc;
pub mod outcome;
pub mod path;
pub mod ray;
pub mod recipe;
pub mod region;
pub mod rtsim;
pub mod skillset_builder;
pub mod slowjob;
pub mod spiral;
pub mod spot;
pub mod states;
pub mod store;
pub mod terrain;
pub mod tether;
pub mod time;
pub mod trade;
pub mod util;
pub mod vol;
pub mod volumes;
pub mod weather;

mod cached_spatial_grid;
mod view_distances;

// We declare a macro in this module so there are issues referring to it by path
// within this crate if typed module is declared in macro expansion.
pub mod typed;

pub use combat::{DamageKind, DamageSource};

pub use cached_spatial_grid::CachedSpatialGrid;
pub use combat::{Damage, GroupTarget, Knockback, KnockbackDir};
pub use comp::inventory::loadout_builder::LoadoutBuilder;
pub use explosion::{Explosion, RadiusEffect};
pub use skillset_builder::SkillSetBuilder;
pub use view_distances::ViewDistances;
