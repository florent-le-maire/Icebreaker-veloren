//! Le modèle voxel d'un humanoïde, os par os, tel que le client le charge
//! (`BodySpec::bone_meshes`, comme `voxygen/src/bin/img_export.rs`), avec le
//! même inventaire que la simulation : un seul endroit construit l'entité du
//! banc.

use crate::banc::{corps, inventaire};
use common::{
    comp::{
        CharacterState,
        humanoid::{BodyType, Species},
    },
    vol::{ReadVol, SizedVol},
};
use serde::Serialize;
use std::sync::Arc;
use voxygen::scene::{
    CameraMode,
    figure::{
        cache::{CharacterCacheKey, FigureKey},
        load::BodySpec,
    },
};

/// Un voxel plein : sa place dans l'os (entière) et sa couleur.
#[derive(Clone, Debug, Serialize)]
pub struct Voxel {
    pub pos: [i32; 3],
    pub couleur: [u8; 3],
}

/// Un os : le décalage de son modèle par rapport à l'os, et ses voxels
/// (aucun si l'os n'a pas de modèle).
#[derive(Clone, Debug, Serialize)]
pub struct Os {
    pub decalage: [f32; 3],
    pub voxels: Vec<Voxel>,
}

/// Les 16 os, dans l'ordre des matrices d'un clip.
#[derive(Clone, Debug, Serialize)]
pub struct Modele {
    pub os: Vec<Os>,
}

/// Le modèle d'un humanoïde de `peuple` et `sexe` tenant les armes de `jeu`.
pub fn modele(peuple: Species, sexe: BodyType, jeu: &str) -> Modele {
    let manifestes =
        <common::comp::humanoid::Body as BodySpec>::load_spec().expect("manifestes des humanoïdes");
    let inventaire = inventaire(jeu);
    let etat = CharacterState::Idle(Default::default());
    let extra = Some(Arc::new(CharacterCacheKey::from(
        Some(&etat),
        CameraMode::ThirdPerson,
        &inventaire,
    )));
    let meshes = <common::comp::humanoid::Body as BodySpec>::bone_meshes(
        &FigureKey {
            body: corps(peuple, sexe),
            item_key: None,
            extra,
        },
        &manifestes,
        (),
    );
    Modele {
        os: meshes
            .iter()
            .map(|mesh| match mesh {
                None => Os {
                    decalage: [0.0; 3],
                    voxels: Vec::new(),
                },
                Some((segment, decalage)) => {
                    let (bas, haut) = (segment.lower_bound(), segment.upper_bound());
                    let mut voxels = Vec::new();
                    for x in bas.x..haut.x {
                        for y in bas.y..haut.y {
                            for z in bas.z..haut.z {
                                let pos = vek::Vec3::new(x, y, z);
                                if let Some(c) = segment.get(pos).ok().and_then(|v| v.get_color()) {
                                    voxels.push(Voxel {
                                        pos: [x, y, z],
                                        couleur: [c.r, c.g, c.b],
                                    });
                                }
                            }
                        }
                    }
                    Os {
                        decalage: decalage.into_array(),
                        voxels,
                    }
                },
            })
            .collect(),
    }
}
