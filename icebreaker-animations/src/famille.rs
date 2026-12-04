//! Les familles de corps : ce qu'il faut pour ajouter des créatures ou un boss
//! à l'atelier. Une famille dit ce qu'elle peut jouer (catalogue), comment la
//! dessiner (modèle) et comment la jouer (clip). Les humanoïdes sont la
//! première ; une créature, ou un boss, écrira la sienne.

use crate::{
    catalogue::{Catalogue, catalogue},
    modele::{Modele, modele},
    simulation::{Clip, Requete, simuler_clip},
};

/// Une famille de corps de l'atelier.
pub trait FamilleDeCorps {
    /// Ce que la famille peut jouer.
    fn catalogue(&self) -> Catalogue;
    /// Le modèle voxel du corps de la requête (peuple, sexe, jeu d'armes).
    fn modele(&self, requete: &Requete) -> Modele;
    /// Le geste de la requête, joué.
    fn clip(&self, requete: &Requete) -> Clip;
}

/// Les humanoïdes : six peuples, deux sexes, les jeux d'armes des classes.
pub struct Humanoides;

impl FamilleDeCorps for Humanoides {
    fn catalogue(&self) -> Catalogue { catalogue() }

    fn modele(&self, requete: &Requete) -> Modele {
        modele(requete.peuple, requete.sexe, &requete.jeu)
    }

    fn clip(&self, requete: &Requete) -> Clip { simuler_clip(requete) }
}
