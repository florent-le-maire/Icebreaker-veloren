//! Icebreaker : l'endurance des joueurs façon FromSoftware (jalon EN,
//! `assets/icebreaker/endurance.ron`, `docs/icebreaker/design/combat.md`).
//! Elle remonte à vitesse fixe après un court délai sans dépense : la barre
//! se remplit toujours dans le même temps, quelle que soit sa taille (EN.1).
//! Les ennemis gardent l'énergie de Veloren.

use crate::{
    assets::{AssetExt, Ron},
    comp::{Alignment, Energy},
    uid::Uid,
};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct IcebreakerEndurance {
    /// Secondes pour remplir une barre vide, une fois le délai passé.
    pub remplissage_s: f32,
    /// Secondes sans dépense avant que l'endurance remonte.
    pub delai_s: f32,
    /// Prix minimal d'un coup de mêlée d'un joueur (EN.2).
    #[serde(default)]
    pub cout_coup: f32,
    /// Part de l'endurance de Veloren rendue à un joueur dont le coup touche
    /// (0 : rien, façon FromSoftware ; 1 : comme Veloren).
    #[serde(default = "un")]
    pub gain_au_coup: f32,
    /// Endurance payée par point de dégât arrêté par la garde (EN.3).
    #[serde(default)]
    pub cout_par_degat_pare: f32,
    /// Équilibre perdu quand la garde est brisée, pour vaciller (EN.3).
    #[serde(default)]
    pub equilibre_garde_brisee: f32,
}

fn un() -> f32 { 1.0 }

/// Ce que devient la garde d'un joueur qui reçoit un coup (EN.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Garde {
    /// Elle tient et coûte `cout` d'endurance.
    Tient { cout: f32 },
    /// L'endurance ne suffit plus : le coup passe.
    Brisee,
}

impl IcebreakerEndurance {
    /// Endurance regagnée pendant `dt` secondes par une barre de `maximum`,
    /// `depuis_depense` secondes après la dernière dépense (avant ce pas).
    pub fn remontee(&self, maximum: f32, depuis_depense: f32, dt: f32) -> f32 {
        // Part du pas qui tombe après le délai.
        let utile = (depuis_depense + dt - self.delai_s).clamp(0.0, dt);
        maximum / self.remplissage_s.max(0.01) * utile
    }

    /// Prix d'un coup de mêlée d'un joueur (EN.2) : celui de Veloren, au
    /// moins `cout_coup` allégé par l'économie d'endurance (`efficacite`).
    pub fn cout_coup_joueur(&self, cout_veloren: f32, efficacite: f32) -> f32 {
        cout_veloren.max(self.cout_coup / efficacite.max(0.01))
    }

    /// Paie un coup de `cout` (EN.2) : il part tant qu'il reste un peu
    /// d'endurance, même s'il coûte plus (la barre tombe à 0) ; à sec, non.
    pub fn payer_coup(&self, energie: &mut Energy, cout: f32) -> bool {
        if cout <= 0.0 {
            true
        } else if energie.current() > 0.0 {
            energie.change_by(-cout);
            true
        } else {
            false
        }
    }

    /// Garde d'un joueur qui a `courant` d'endurance devant un coup dont elle
    /// arrêterait `degats_arretes` (EN.3).
    pub fn garde(&self, courant: f32, degats_arretes: f32) -> Garde {
        let cout = degats_arretes.max(0.0) * self.cout_par_degat_pare;
        if courant > 0.0 && cout <= courant {
            Garde::Tient { cout }
        } else {
            Garde::Brisee
        }
    }

    /// Un joueur se possède lui-même (`Alignment::Owned` de son propre uid) ;
    /// ses familiers, possédés par lui, n'en sont pas. Vrai aussi côté
    /// client, où le composant `Player` des autres n'arrive pas.
    pub fn est_joueur(uid: Option<&Uid>, alignment: Option<&Alignment>) -> bool {
        matches!((uid, alignment), (Some(uid), Some(Alignment::Owned(proprio))) if proprio == uid)
    }

    /// Qui suit ces règles (EN, GU-7) : les joueurs, et les PNJ qui ont un jeu de coups en mains
    /// (`icebreaker_jeu_coups`) ; les autres gardent l'énergie de Veloren.
    pub fn suit_ses_regles(est_joueur: bool, jeu_de_coups: bool) -> bool { est_joueur || jeu_de_coups }

    /// Réglages si l'entité est un joueur et que le fichier existe.
    pub fn pour_joueur(uid: Option<&Uid>, alignment: Option<&Alignment>) -> Option<Self> {
        Self::est_joueur(uid, alignment)
            .then(Self::actuelle)
            .flatten()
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
            cout_coup: 15.0,
            gain_au_coup: 0.0,
            cout_par_degat_pare: 1.0,
            equilibre_garde_brisee: 30.0,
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
    fn pnj_en_garde_sans_endurance_garde_brisee() {
        // GU-7 : « un PNJ qui a un jeu de coups suit les mêmes règles d'endurance : coups et garde payés,
        // garde brisée à sec ». Un ennemi sans jeu de coups garde l'énergie de Veloren.
        assert!(IcebreakerEndurance::suit_ses_regles(false, true));
        assert!(IcebreakerEndurance::suit_ses_regles(true, false));
        assert!(!IcebreakerEndurance::suit_ses_regles(false, false));
        assert_eq!(reglages().garde(0.0, 10.0), Garde::Brisee);
    }

    #[test]
    fn un_coup_de_melee_coute_au_moins_cout_coup() {
        // EN.2 : « un joueur paie au moins `cout_coup` » par coup de mêlée ; un
        // coup déjà plus cher garde son prix ; l'économie d'endurance (passif)
        // allège aussi le prix minimal.
        let r = reglages();
        assert_eq!(r.cout_coup_joueur(0.0, 1.0), r.cout_coup);
        assert_eq!(r.cout_coup_joueur(r.cout_coup + 10.0, 1.0), r.cout_coup + 10.0);
        assert!(r.cout_coup_joueur(0.0, 1.25) < r.cout_coup);
    }

    #[test]
    fn le_coup_part_tant_qu_il_reste_un_peu_d_endurance() {
        // EN.2 : « le coup part tant qu'il reste un peu d'endurance ; à 0, pas
        // de coup payant ».
        let r = reglages();
        let mut energie = Energy::new(Body::Humanoid(humanoid::Body::random()));
        energie.change_by(-energie.maximum() + 5.0);
        assert!(r.payer_coup(&mut energie, 20.0));
        assert_eq!(energie.current(), 0.0);
        assert!(!r.payer_coup(&mut energie, 20.0));
        // Un coup gratuit part même à sec.
        assert!(r.payer_coup(&mut energie, 0.0));
    }

    #[test]
    fn un_coup_qui_touche_ne_rend_rien_au_joueur() {
        // EN.2 : pas de gain d'endurance quand un coup touche (décidé par Flo
        // le 2026-11-27 ; réglable dans le fichier).
        let r = IcebreakerEndurance::actuelle().expect("endurance.ron");
        assert_eq!(r.gain_au_coup, 0.0);
    }

    #[test]
    fn la_garde_tient_tant_que_l_endurance_paie_les_degats_arretes() {
        // EN.3 : « l'endurance paie les dégâts arrêtés (`cout_par_degat_pare`
        // par point) ; si elle ne suffit plus, la garde est brisée ».
        let r = reglages();
        assert_eq!(r.garde(100.0, 20.0), Garde::Tient { cout: 20.0 });
        assert_eq!(r.garde(20.0, 20.0), Garde::Tient { cout: 20.0 });
        assert_eq!(r.garde(19.0, 20.0), Garde::Brisee);
        assert_eq!(r.garde(0.0, 1.0), Garde::Brisee);
        // Un coup plus fort coûte plus cher.
        let (Garde::Tient { cout: faible }, Garde::Tient { cout: fort }) =
            (r.garde(100.0, 10.0), r.garde(100.0, 30.0))
        else {
            panic!("la garde devait tenir");
        };
        assert!(fort > faible);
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
