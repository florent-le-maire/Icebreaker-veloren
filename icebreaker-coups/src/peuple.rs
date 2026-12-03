//! Les chiffres d'un peuple appliqués à un coup (GU-1). La taille du corps n'est pas comptée ici : Veloren l'applique
//! déjà à la portée (`scale` dans `common/systems/src/melee.rs`).

use crate::donnees::{Coup, Facteurs, Forme, JeuDeCoups};

/// Le coup après les facteurs du peuple : temps ÷ vitesse, dégâts × dégâts, portée × portée.
pub fn effectif(coup: &Coup, f: &Facteurs) -> Coup {
    let mut c = coup.clone();
    c.preparation /= f.vitesse;
    c.frappe /= f.vitesse;
    c.recuperation /= f.vitesse;
    c.enchainer /= f.vitesse;
    c.degats *= f.degats;
    match &mut c.zone {
        Forme::Arc { portee, .. } | Forme::Bande { portee, .. } | Forme::Estoc { portee, .. } => {
            *portee *= f.portee
        },
    }
    c
}

impl JeuDeCoups {
    /// Le même jeu joué par un peuple : chaque coup (légers, lourd, poussée) passe par `effectif`.
    pub fn pour_peuple(&self, f: &Facteurs) -> JeuDeCoups {
        let mut jeu = self.clone();
        for coup in &mut jeu.leger {
            *coup = effectif(coup, f);
        }
        if let Some(lourd) = &mut jeu.lourd {
            lourd.coup = effectif(&lourd.coup, f);
        }
        if let Some(coup) = &mut jeu.depuis_garde {
            *coup = effectif(coup, f);
        }
        jeu
    }
}
