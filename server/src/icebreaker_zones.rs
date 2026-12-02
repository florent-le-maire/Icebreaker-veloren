//! Icebreaker ZO.4 : où en sont les zones dans la partie (`docs/icebreaker/design/zones.md`). Le niveau et l'XP de
//! chaque zone sont gardés dans le dossier de la partie (`zones.ron`) ; le lot d'expéditions est tiré au lancement
//! et après chaque expédition. Une expédition commence quand le groupe arrive dans son emplacement, compte un
//! survivant quand l'un d'eux rentre vivant, et finit quand le dernier joueur quitte l'emplacement : la zone gagne
//! alors son XP (règles pures : `common::icebreaker_zones`).

use common::{
    icebreaker_zones::{EtatZone, IcebreakerZones, VueZone, tirer_lot},
    store::Id,
};
use hashbrown::HashMap;
use std::{
    path::PathBuf,
    sync::{Mutex, MutexGuard},
};
use tracing::{info, warn};
use world::site::Site;

/// Fichier du dossier de la partie qui garde les zones.
const FICHIER: &str = "zones.ron";

/// Une expédition en cours dans un emplacement.
#[derive(Clone, Debug, PartialEq)]
struct EnCours {
    /// Le nom de sa zone.
    zone: String,
    difficulte: u8,
    /// Au moins un membre est rentré vivant.
    survivant: bool,
}

/// Les zones de la partie.
#[derive(Default)]
pub struct EtatZones {
    chemin: Option<PathBuf>,
    /// Par nom de zone ; une zone absente est neuve (niveau 1).
    etats: HashMap<String, EtatZone>,
    /// Le lot d'expéditions, une liste de difficultés par zone de `zones.ron`.
    lot: Vec<Vec<u8>>,
    en_cours: HashMap<Id<Site>, EnCours>,
    /// Ce qu'il faut dire à tout le monde (vidé par `sys::icebreaker_expedition`).
    annonces: Vec<String>,
}

static ZONES: Mutex<Option<EtatZones>> = Mutex::new(None);

/// Les zones de la partie (vides tant que `charger` n'a pas été appelé).
pub fn zones() -> MutexGuard<'static, Option<EtatZones>> { ZONES.lock().unwrap_or_else(|e| e.into_inner()) }

/// Lit les zones gardées dans `dossier` (la partie ; rien : rien n'est gardé) et tire un premier lot.
pub fn charger(dossier: Option<PathBuf>) {
    let reglages = IcebreakerZones::actuel();
    let mut etat = EtatZones::lire(dossier.map(|d| d.join(FICHIER)));
    etat.tirer(&reglages, rand::random());
    info!(etats = ?etat.etats, lot = ?etat.lot, "Icebreaker: zones de la partie");
    *zones() = Some(etat);
}

impl EtatZones {
    fn lire(chemin: Option<PathBuf>) -> Self {
        let etats = chemin
            .as_ref()
            .and_then(|chemin| std::fs::read_to_string(chemin).ok())
            .map(|texte| {
                ron::from_str::<HashMap<String, EtatZone>>(&texte).unwrap_or_else(|err| {
                    warn!(?err, "Icebreaker: zones illisibles, toutes repartent du niveau 1");
                    HashMap::new()
                })
            })
            .unwrap_or_default();
        Self { chemin, etats, ..Self::default() }
    }

    fn sauver(&self) {
        let Some(chemin) = &self.chemin else {
            return;
        };
        let texte = ron::ser::to_string_pretty(&self.etats, ron::ser::PrettyConfig::default()).unwrap_or_default();
        if let Err(err) = std::fs::write(chemin, texte) {
            warn!(?err, ?chemin, "Icebreaker: zones non sauvées");
        }
    }

    /// Où en est la zone `nom`.
    pub fn etat(&self, nom: &str) -> EtatZone { self.etats.get(nom).copied().unwrap_or_default() }

    /// Le niveau de chaque zone de `reglages`, rien pour une zone « Bientôt ».
    pub fn niveaux(&self, reglages: &IcebreakerZones) -> Vec<Option<u8>> {
        reglages.zones.iter().map(|z| z.ouverte().then(|| self.etat(&z.nom).niveau)).collect()
    }

    /// Le lot d'expéditions : les difficultés proposées dans chaque zone de `zones.ron`.
    pub fn lot(&self) -> &[Vec<u8>] { &self.lot }

    /// Les zones telles que le départ les montre, dans l'ordre de `zones.ron`.
    pub fn vue(&self, reglages: &IcebreakerZones) -> Vec<VueZone> {
        reglages
            .zones
            .iter()
            .enumerate()
            .map(|(i, zone)| {
                let etat = self.etat(&zone.nom);
                VueZone {
                    nom: zone.nom.clone(),
                    peuple: zone.peuple.clone(),
                    lieu: zone.lieu.clone(),
                    niveau: etat.niveau,
                    xp: etat.xp,
                    seuil: reglages.seuil(etat.niveau),
                    lot: self.lot.get(i).cloned().unwrap_or_default(),
                    carte: zone.carte,
                }
            })
            .collect()
    }

    /// Tire un nouveau lot.
    fn tirer(&mut self, reglages: &IcebreakerZones, graine: u64) {
        self.lot = tirer_lot(&self.niveaux(reglages), reglages.expeditions_par_zone, graine);
    }

    /// Un groupe arrive dans l'emplacement `site`, parti vers le lieu `lieu` (un `nom` de `lieux.ron`) à la
    /// difficulté `difficulte` ; rien si ce lieu n'est d'aucune zone.
    pub fn commencer(&mut self, reglages: &IcebreakerZones, site: Id<Site>, lieu: &str, difficulte: u8) {
        if let Some(zone) = reglages.zones.iter().find(|z| z.lieu.as_deref() == Some(lieu)) {
            self.en_cours.insert(site, EnCours { zone: zone.nom.clone(), difficulte, survivant: false });
        }
    }

    /// Un membre de l'expédition de `site` rentre vivant au village.
    pub fn survivant(&mut self, site: Id<Site>) {
        if let Some(en_cours) = self.en_cours.get_mut(&site) {
            en_cours.survivant = true;
        }
    }

    /// Le dernier joueur a quitté l'emplacement `site` : l'expédition est finie, sa mission `reussie` ou non. La
    /// zone gagne son XP (gardée), un nouveau lot est tiré (`graine`) ; ce qu'il faut annoncer.
    pub fn finir(&mut self, reglages: &IcebreakerZones, site: Id<Site>, reussie: bool, graine: u64) -> Vec<String> {
        let Some(en_cours) = self.en_cours.remove(&site) else {
            return Vec::new();
        };
        self.gagner(reglages, &en_cours, reussie, graine)
    }

    /// La zone de l'expédition `en_cours` gagne son XP (gardée), un nouveau lot est tiré ; ce qu'il faut annoncer.
    fn gagner(&mut self, reglages: &IcebreakerZones, en_cours: &EnCours, reussie: bool, graine: u64) -> Vec<String> {
        let gain = reglages.gain(en_cours.difficulte, en_cours.survivant, reussie);
        let avant = self.etat(&en_cours.zone);
        let apres = reglages.ajouter(avant, gain);
        self.etats.insert(en_cours.zone.clone(), apres);
        self.sauver();
        self.tirer(reglages, graine);
        let zone = &en_cours.zone;
        let mut annonces = vec![if gain == 0 {
            format!("{zone} : personne n'est revenu, pas d'XP de zone.")
        } else {
            let progres = match reglages.seuil(apres.niveau) {
                Some(seuil) => format!("niveau {}, {} / {seuil} XP", apres.niveau, apres.xp),
                None => format!("niveau {}, le plus haut", apres.niveau),
            };
            format!("{zone} : +{gain} XP de zone ({progres}).")
        }];
        if apres.niveau > avant.niveau {
            annonces.push(format!(
                "{zone} passe au niveau {} : ses expéditions iront jusqu'à la difficulté {}.",
                apres.niveau, apres.niveau
            ));
        }
        info!(zone, difficulte = en_cours.difficulte, survivant = en_cours.survivant, reussie, gain, ?avant, ?apres, "Icebreaker: fin d'expédition");
        annonces
    }

    /// Icebreaker IN.5 : une expédition jouée dans une instance est finie, voici son résultat : sa zone gagne son
    /// XP comme dans `finir`.
    pub fn appliquer(
        &mut self,
        reglages: &IcebreakerZones,
        resultat: &common::icebreaker_resultat::Resultat,
        graine: u64,
    ) -> Vec<String> {
        let Some(zone) = resultat.zone.clone() else {
            return Vec::new();
        };
        let en_cours = EnCours { zone, difficulte: resultat.difficulte, survivant: resultat.survivant };
        self.gagner(reglages, &en_cours, resultat.reussie, graine)
    }

    /// Garde des annonces pour tout le monde.
    pub fn annoncer(&mut self, annonces: Vec<String>) { self.annonces.extend(annonces); }

    /// Les annonces en attente, vidées.
    pub fn annonces(&mut self) -> Vec<String> { std::mem::take(&mut self.annonces) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reglages() -> IcebreakerZones { IcebreakerZones::actuel() }

    fn site(n: u64) -> Id<Site> { Id::new(n) }

    // design/zones.md : « l'XP de survie si au moins un membre sort vivant ; un bonus si la mission est réussie ».
    #[test]
    fn une_expedition_reussie_rapporte_survie_et_bonus() {
        let z = reglages();
        let mut etat = EtatZones::default();
        etat.commencer(&z, site(1), "Grotte", 1);
        etat.survivant(site(1));
        let annonces = etat.finir(&z, site(1), true, 0);
        assert_eq!(etat.etat("Grotte").xp, z.gain(1, true, true));
        assert!(annonces[0].starts_with("Grotte : +"), "{annonces:?}");
    }

    // Icebreaker IN.5 (décision 0025) : l'expédition s'est jouée dans une instance, qui en rend le résultat ; le
    // village donne à la zone la même XP que si elle s'était jouée chez lui, et tire un nouveau lot.
    #[test]
    fn le_resultat_d_une_instance_donne_l_xp_de_sa_zone() {
        use common::icebreaker_resultat::Resultat;
        let z = reglages();
        let mut etat = EtatZones::default();
        let annonces =
            etat.appliquer(&z, &Resultat { zone: Some("Grotte".into()), difficulte: 2, survivant: true, reussie: true }, 0);
        assert_eq!(etat.etat("Grotte").xp, z.gain(2, true, true));
        assert!(annonces[0].starts_with("Grotte : +"), "{annonces:?}");
        assert!(!etat.lot().is_empty());
        // An expedition that is of no zone changes nothing.
        let avant = etat.etat("Grotte");
        assert!(etat.appliquer(&z, &Resultat { zone: None, difficulte: 6, survivant: true, reussie: true }, 0).is_empty());
        assert_eq!(etat.etat("Grotte"), avant);
    }

    // « rien si tout le groupe y reste ».
    #[test]
    fn personne_ne_revient_pas_d_xp() {
        let z = reglages();
        let mut etat = EtatZones::default();
        etat.commencer(&z, site(1), "Forêt", 1);
        let annonces = etat.finir(&z, site(1), true, 0);
        assert_eq!(etat.etat("Forêt"), EtatZone::default());
        assert!(annonces[0].contains("pas d'XP"));
    }

    #[test]
    fn la_zone_monte_et_le_lot_suit_son_niveau() {
        let z = reglages();
        let mut etat = EtatZones::default();
        etat.tirer(&z, 0);
        let donjon = z.zones.iter().position(|zone| zone.nom == "Donjon").unwrap();
        assert!(etat.lot()[donjon].iter().all(|&d| d == 1));
        let mut annonces = Vec::new();
        for _ in 0..3 {
            etat.commencer(&z, site(2), "Donjon généré", 1);
            etat.survivant(site(2));
            annonces = etat.finir(&z, site(2), true, 0);
        }
        assert_eq!(etat.etat("Donjon").niveau, 2);
        assert!(annonces.iter().any(|a| a.contains("passe au niveau 2")), "{annonces:?}");
        assert!(etat.lot()[donjon].contains(&2), "{:?}", etat.lot());
        assert!(common::icebreaker_zones::lot_valide(&etat.niveaux(&z), etat.lot()));
    }

    #[test]
    fn un_lieu_sans_zone_ou_un_emplacement_inconnu_ne_comptent_pas() {
        let z = reglages();
        let mut etat = EtatZones::default();
        etat.commencer(&z, site(3), "Entraînement", 2);
        assert!(etat.finir(&z, site(3), true, 0).is_empty());
        assert!(etat.finir(&z, site(4), true, 0).is_empty());
    }

    // « Il est gardé dans la partie (survit à une relance du serveur). »
    #[test]
    fn les_zones_sont_gardees_dans_la_partie() {
        let z = reglages();
        let dossier = std::env::temp_dir().join(format!("icebreaker-zones-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let chemin = dossier.join(FICHIER);
        let mut etat = EtatZones::lire(Some(chemin.clone()));
        etat.commencer(&z, site(5), "Grotte", 2);
        etat.survivant(site(5));
        etat.finir(&z, site(5), false, 0);
        let relu = EtatZones::lire(Some(chemin));
        assert_eq!(relu.etat("Grotte"), etat.etat("Grotte"));
        assert!(relu.etat("Grotte").xp > 0);
        let _ = std::fs::remove_dir_all(dossier);
    }
}
