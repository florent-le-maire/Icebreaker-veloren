//! Icebreaker : l'endurance des joueurs façon FromSoftware (jalon EN,
//! `assets/icebreaker/endurance.ron`, `docs/icebreaker/design/combat.md`).
//! Elle remonte à vitesse fixe après un court délai sans dépense : la barre
//! se remplit toujours dans le même temps, quelle que soit sa taille (EN.1).
//! Les ennemis gardent l'énergie de Veloren.

use crate::{
    assets::{AssetExt, Ron},
    comp::Alignment,
    uid::Uid,
};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct IcebreakerEndurance {
    /// Secondes pour remplir une barre vide, une fois le délai passé.
    pub remplissage_s: f32,
    /// Secondes sans dépense avant que l'endurance remonte.
    pub delai_s: f32,
}

impl IcebreakerEndurance {
    /// Endurance regagnée pendant `dt` secondes par une barre de `maximum`,
    /// `depuis_depense` secondes après la dernière dépense (avant ce pas).
    pub fn remontee(&self, maximum: f32, depuis_depense: f32, dt: f32) -> f32 {
        // Part du pas qui tombe après le délai.
        let utile = (depuis_depense + dt - self.delai_s).clamp(0.0, dt);
        maximum / self.remplissage_s.max(0.01) * utile
    }

    /// Un joueur se possède lui-même (`Alignment::Owned` de son propre uid) ;
    /// ses familiers, possédés par lui, n'en sont pas. Vrai aussi côté
    /// client, où le composant `Player` des autres n'arrive pas.
    pub fn est_joueur(uid: Option<&Uid>, alignment: Option<&Alignment>) -> bool {
        matches!((uid, alignment), (Some(uid), Some(Alignment::Owned(proprio))) if proprio == uid)
    }

    /// Réglages lus dans `assets/icebreaker/endurance.ron` (aucun si le
    /// fichier manque : l'énergie de Veloren reste).
    pub fn actuelle() -> Option<Self> {
        Ron::<Self>::load("icebreaker.endurance")
            .ok()
            .map(|r| r.read().0.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::comp::{Body, Energy, humanoid};

    const PAS: f32 = 1.0 / 30.0;

    fn reglages() -> IcebreakerEndurance {
        IcebreakerEndurance {
            remplissage_s: 2.8,
            delai_s: 0.8,
        }
    }

    /// Secondes pour remplir une barre vide de `maximum`, pas à pas.
    fn temps_de_remplissage(r: &IcebreakerEndurance, maximum: f32) -> f32 {
        let (mut courant, mut depuis, mut t) = (0.0, 0.0, 0.0);
        while courant < maximum && t < 60.0 {
            courant += r.remontee(maximum, depuis, PAS);
            depuis += PAS;
            t += PAS;
        }
        t
    }

    #[test]
    fn rien_avant_le_delai() {
        // EN.1 : « rien avant `delai_s` » sans dépense.
        let r = reglages();
        assert_eq!(r.remontee(100.0, 0.0, PAS), 0.0);
        assert_eq!(r.remontee(100.0, r.delai_s - PAS, PAS), 0.0);
        assert!(r.remontee(100.0, r.delai_s, PAS) > 0.0);
    }

    #[test]
    fn meme_temps_quelle_que_soit_la_barre() {
        // EN.1 : « la barre se remplit en `remplissage_s`, quelle que soit sa
        // taille », après le délai.
        let r = reglages();
        let attendu = r.delai_s + r.remplissage_s;
        for maximum in [80.0, 100.0, 150.0, 300.0] {
            let t = temps_de_remplissage(&r, maximum);
            assert!((t - attendu).abs() < 0.1, "barre de {maximum} : {t} s");
        }
    }

    #[test]
    fn vitesse_fixe_une_fois_le_delai_passe() {
        // EN.1 : à vitesse fixe, sans accélération.
        let r = reglages();
        let un = r.remontee(100.0, 1.0, PAS);
        let deux = r.remontee(100.0, 2.5, PAS);
        assert!((un - deux).abs() < 1e-6);
    }

    #[test]
    fn la_barre_d_un_joueur_remonte_apres_une_depense() {
        // EN.1 sur le composant : une dépense remet l'attente à zéro.
        let r = reglages();
        let mut energie = Energy::new(Body::Humanoid(humanoid::Body::random()));
        let maximum = energie.maximum();
        energie.change_by(-maximum);
        energie.reset_regen_rate();
        let mut t = 0.0;
        while energie.current() < maximum && t < 60.0 {
            energie.icebreaker_remonter(&r, PAS);
            t += PAS;
            if (t - 0.5f32).abs() < PAS / 2.0 {
                // À mi-délai, une nouvelle dépense : on attend de nouveau.
                energie.reset_regen_rate();
                assert_eq!(energie.current(), 0.0);
            }
        }
        let attendu = 0.5 + r.delai_s + r.remplissage_s;
        assert!((t - attendu).abs() < 0.15, "{t} s au lieu de {attendu}");
    }

    #[test]
    fn seuls_les_joueurs_ont_l_endurance_icebreaker() {
        // Joueurs seulement : les ennemis et les familiers gardent l'énergie de Veloren.
        let uid = |n| Uid(std::num::NonZeroU64::new(n).unwrap());
        let (joueur, autre) = (uid(7), uid(8));
        let est = IcebreakerEndurance::est_joueur;
        assert!(est(Some(&joueur), Some(&Alignment::Owned(joueur))));
        assert!(!est(Some(&autre), Some(&Alignment::Owned(joueur))));
        assert!(!est(Some(&joueur), Some(&Alignment::Enemy)));
        assert!(!est(Some(&joueur), None));
    }

    #[test]
    fn fichier_de_donnees_lisible() {
        let r = Ron::<IcebreakerEndurance>::load_expect("icebreaker.endurance")
            .read()
            .0
            .clone();
        assert!(r.remplissage_s > 0.0 && r.delai_s >= 0.0);
    }
}
