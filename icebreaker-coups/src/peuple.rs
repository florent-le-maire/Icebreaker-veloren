//! Les chiffres d'un peuple appliqués à un coup (GU-1). La taille du corps n'est pas comptée ici : Veloren l'applique
//! déjà à la portée (`scale` dans `common/systems/src/melee.rs`).

use crate::donnees::{Coup, Facteurs, Forme};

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
