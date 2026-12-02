//! Icebreaker IN.5 : ce qu'une instance d'expédition rend au village (`docs/icebreaker/decisions/0025`,
//! `PLAN-INSTANCES.md`). Seul le village écrit le registre, les zones, la caisse et l'horloge de la partie ; une
//! instance dépose dans le dossier de la partie ce que chaque joueur rapporte (`retours/<compte>.ron`) et, à sa
//! fin, le résultat de l'expédition (`resultats/<nom>.ron`). Le village les prend (lus puis effacés) et les
//! applique. Un personnage qui change de serveur est « en transit » tant que sa sauvegarde n'est pas écrite.

use crate::{icebreaker_competences::Acquis, icebreaker_panneau::Panneau};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::path::{Path, PathBuf};

const RETOURS: &str = "retours";
const RESULTATS: &str = "resultats";
const TRANSIT: &str = "transit";

/// Ce qu'un joueur rapporte d'une instance. Écrit en plusieurs fois (le bilan quand il rentre, les acquis quand
/// son personnage est sauvé) : chaque écriture complète la précédente tant que le village ne l'a pas prise.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RetourJoueur {
    /// Le personnage qu'il jouait (son numéro dans la base).
    pub personnage: Option<i64>,
    /// Ce personnage est mort en expédition : il quitte le registre.
    pub mort: bool,
    /// Ce que le personnage a acquis (maîtrise, compétences), pour sa fiche du registre.
    pub acquis: Option<Acquis>,
    /// Le bilan de retour à lui montrer au village.
    pub bilan: Option<Panneau>,
}

impl RetourJoueur {
    /// Complète ce retour par un plus récent : ce que `suite` dit remplace, ce qu'il tait reste.
    pub fn completer(&mut self, suite: RetourJoueur) {
        self.personnage = suite.personnage.or(self.personnage);
        self.mort |= suite.mort;
        self.acquis = suite.acquis.or(self.acquis.take());
        self.bilan = suite.bilan.or(self.bilan.take());
    }
}

/// Comment une expédition a fini, pour l'XP de sa zone (`design/zones.md`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Resultat {
    /// Le nom de la zone de l'expédition (`zones.ron`) ; rien : le lieu n'est d'aucune zone.
    pub zone: Option<String>,
    pub difficulte: u8,
    /// Au moins un membre est rentré vivant.
    pub survivant: bool,
    /// La mission est réussie.
    pub reussie: bool,
}

fn ecrire<T: Serialize>(chemin: &Path, valeur: &T) -> std::io::Result<()> {
    if let Some(dossier) = chemin.parent() {
        std::fs::create_dir_all(dossier)?;
    }
    let texte = ron::ser::to_string_pretty(valeur, ron::ser::PrettyConfig::default()).map_err(std::io::Error::other)?;
    // Written aside then renamed: the village never reads half a file.
    let tmp = chemin.with_extension("tmp");
    std::fs::write(&tmp, texte)?;
    std::fs::rename(&tmp, chemin)
}

/// Ce qui est déposé dans `dossier` : le nom de chaque fichier (sans `.ron`) et son contenu ; les fichiers sont
/// effacés. Un fichier illisible est effacé aussi, pour ne pas être relu sans fin.
fn prendre<T: DeserializeOwned>(dossier: &Path) -> Vec<(String, T)> {
    let Ok(fichiers) = std::fs::read_dir(dossier) else {
        return Vec::new();
    };
    fichiers
        .filter_map(Result::ok)
        .map(|fichier| fichier.path())
        .filter(|chemin| chemin.extension().is_some_and(|e| e == "ron"))
        .filter_map(|chemin| {
            let texte = std::fs::read_to_string(&chemin).ok()?;
            let _ = std::fs::remove_file(&chemin);
            let nom = chemin.file_stem()?.to_string_lossy().into_owned();
            Some((nom, ron::from_str(&texte).ok()?))
        })
        .collect()
}

/// L'instance dépose ce que le joueur `compte` rapporte, en complétant ce qui attend déjà.
pub fn deposer_retour(partie: &Path, compte: &str, retour: RetourJoueur) -> std::io::Result<()> {
    let chemin = partie.join(RETOURS).join(format!("{compte}.ron"));
    let mut depose = std::fs::read_to_string(&chemin)
        .ok()
        .and_then(|texte| ron::from_str::<RetourJoueur>(&texte).ok())
        .unwrap_or_default();
    depose.completer(retour);
    ecrire(&chemin, &depose)
}

/// Le village prend les retours déposés : le compte de chaque joueur et ce qu'il rapporte.
pub fn prendre_retours(partie: &Path) -> Vec<(String, RetourJoueur)> { prendre(&partie.join(RETOURS)) }

/// L'instance `nom` dépose le résultat de son expédition.
pub fn deposer_resultat(partie: &Path, nom: &str, resultat: &Resultat) -> std::io::Result<()> {
    ecrire(&partie.join(RESULTATS).join(format!("{nom}.ron")), resultat)
}

/// Le village prend les résultats déposés.
pub fn prendre_resultats(partie: &Path) -> Vec<Resultat> {
    prendre(&partie.join(RESULTATS)).into_iter().map(|(_, resultat)| resultat).collect()
}

fn marque(partie: &Path, personnage: i64) -> PathBuf { partie.join(TRANSIT).join(personnage.to_string()) }

/// Le personnage part vers un autre serveur : il est en transit jusqu'à `arriver`.
pub fn partir(partie: &Path, personnage: i64) -> std::io::Result<()> {
    let marque = marque(partie, personnage);
    if let Some(dossier) = marque.parent() {
        std::fs::create_dir_all(dossier)?;
    }
    std::fs::write(marque, "")
}

/// La sauvegarde du personnage est écrite : un autre serveur peut le charger.
pub fn arriver(partie: &Path, personnage: i64) { let _ = std::fs::remove_file(marque(partie, personnage)); }

/// Le personnage est en transit depuis moins de `delai` secondes : sa sauvegarde n'est peut-être pas écrite. Une
/// marque plus vieille est oubliée (le serveur qu'il a quitté s'est arrêté sans la lever).
pub fn en_transit(partie: &Path, personnage: i64, delai: f64) -> bool {
    std::fs::metadata(marque(partie, personnage))
        .and_then(|marque| marque.modified())
        .is_ok_and(|depuis| depuis.elapsed().is_ok_and(|age| age.as_secs_f64() < delai))
}
/// Le village efface les marques de transit plus vieilles que `delai` secondes (voir `en_transit`).
pub fn nettoyer_transit(partie: &Path, delai: f64) {
    let Ok(marques) = std::fs::read_dir(partie.join(TRANSIT)) else {
        return;
    };
    for marque in marques.filter_map(Result::ok) {
        let vieille = marque
            .metadata()
            .and_then(|marque| marque.modified())
            .is_ok_and(|depuis| depuis.elapsed().is_ok_and(|age| age.as_secs_f64() >= delai));
        if vieille {
            let _ = std::fs::remove_file(marque.path());
        }
    }
}
/// Ce que le serveur quitté fait d'un personnage en transit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transit {
    /// Rien encore.
    Attendre,
    /// Écrire sa sauvegarde maintenant, sans attendre la sauvegarde périodique.
    Ecrire,
    /// Sa sauvegarde est écrite : lever la marque.
    Arrive,
}

/// Où en est un personnage en transit : est-il encore `en_jeu` sur le serveur qu'il quitte, son écriture
/// a-t-elle été demandée, sa sauvegarde est-elle encore en attente d'écriture.
pub fn etape_transit(en_jeu: bool, ecriture_demandee: bool, sauvegarde_en_attente: bool) -> Transit {
    match (en_jeu, ecriture_demandee, sauvegarde_en_attente) {
        (true, ..) | (false, true, true) => Transit::Attendre,
        (false, false, true) => Transit::Ecrire,
        (false, _, false) => Transit::Arrive,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un dossier de partie vide, à lui.
    fn partie(nom: &str) -> PathBuf {
        let dossier = std::env::temp_dir().join(format!("icebreaker-resultat-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dossier);
        std::fs::create_dir_all(&dossier).unwrap();
        dossier
    }

    fn acquis(ultime: &str) -> Acquis { Acquis { ultimes: vec![ultime.to_string()], ..Acquis::default() } }

    /// Décision 0025 : ce qu'un joueur rapporte de l'instance arrive au village, une fois.
    #[test]
    fn le_village_prend_une_fois_ce_que_l_instance_depose() {
        let partie = partie("retour");
        let retour = RetourJoueur { personnage: Some(7), acquis: Some(acquis("envol")), ..RetourJoueur::default() };
        deposer_retour(&partie, "compte-flo", retour.clone()).unwrap();
        assert_eq!(prendre_retours(&partie), vec![("compte-flo".to_string(), retour)]);
        assert_eq!(prendre_retours(&partie), vec![]);
    }

    /// Le bilan est déposé quand le joueur rentre, ses acquis quand son personnage est sauvé : le second dépôt
    /// complète le premier, il ne l'efface pas.
    #[test]
    fn un_second_depot_complete_le_premier() {
        let partie = partie("complete");
        let bilan = Panneau::nouveau("bilan", "Retour de la grotte", "Ce que tu rapportes");
        deposer_retour(&partie, "flo", RetourJoueur { personnage: Some(7), bilan: Some(bilan.clone()), ..Default::default() })
            .unwrap();
        deposer_retour(&partie, "flo", RetourJoueur {
            personnage: Some(7),
            mort: true,
            acquis: Some(acquis("seisme")),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(prendre_retours(&partie), vec![("flo".to_string(), RetourJoueur {
            personnage: Some(7),
            mort: true,
            acquis: Some(acquis("seisme")),
            bilan: Some(bilan),
        })]);
    }

    /// Deux joueurs, deux retours ; deux expéditions, deux résultats.
    #[test]
    fn chaque_joueur_et_chaque_expedition_a_son_depot() {
        let partie = partie("plusieurs");
        deposer_retour(&partie, "flo", RetourJoueur { personnage: Some(1), ..Default::default() }).unwrap();
        deposer_retour(&partie, "sayanel", RetourJoueur { personnage: Some(2), ..Default::default() }).unwrap();
        let mut comptes = prendre_retours(&partie).into_iter().map(|(compte, _)| compte).collect::<Vec<_>>();
        comptes.sort();
        assert_eq!(comptes, ["flo", "sayanel"]);

        let grotte = Resultat { zone: Some("Grotte".into()), difficulte: 3, survivant: true, reussie: true };
        let foret = Resultat { zone: Some("Forêt".into()), difficulte: 1, survivant: false, reussie: false };
        deposer_resultat(&partie, "14200-7", &grotte).unwrap();
        deposer_resultat(&partie, "14202-9", &foret).unwrap();
        let mut resultats = prendre_resultats(&partie);
        resultats.sort_by_key(|r| r.difficulte);
        assert_eq!(resultats, [foret, grotte]);
        assert_eq!(prendre_resultats(&partie), []);
    }

    /// Une partie où rien n'a été déposé ne rend rien (et le dossier n'a pas à exister).
    #[test]
    fn rien_de_depose_rien_a_prendre() {
        let partie = partie("vide");
        assert_eq!(prendre_retours(&partie), vec![]);
        assert_eq!(prendre_resultats(&partie), []);
    }

    /// Décision 0025 : un personnage n'appartient qu'à un serveur à la fois : parti d'un serveur, il n'est
    /// chargé par un autre qu'une fois sa sauvegarde écrite.
    #[test]
    fn un_personnage_parti_est_en_transit_jusqu_a_sa_sauvegarde() {
        let partie = partie("transit");
        assert!(!en_transit(&partie, 7, 5.0));
        partir(&partie, 7).unwrap();
        assert!(en_transit(&partie, 7, 5.0));
        assert!(!en_transit(&partie, 8, 5.0));
        arriver(&partie, 7);
        assert!(!en_transit(&partie, 7, 5.0));
    }

    /// Un serveur arrêté sans lever sa marque ne bloque pas le personnage pour toujours.
    #[test]
    fn une_vieille_marque_de_transit_est_oubliee() {
        let partie = partie("vieille");
        partir(&partie, 7).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(60));
        assert!(!en_transit(&partie, 7, 0.05));
        assert!(en_transit(&partie, 7, 5.0));
    }
    /// Un serveur arrêté sans lever ses marques ne les laisse pas pour toujours dans la partie : le village
    /// efface celles qui ont passé le délai, pas les autres.
    #[test]
    fn le_village_efface_les_vieilles_marques_de_transit() {
        let partie = partie("nettoyer");
        partir(&partie, 7).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(80));
        partir(&partie, 8).unwrap();
        nettoyer_transit(&partie, 0.06);
        assert!(!marque(&partie, 7).exists());
        assert!(marque(&partie, 8).exists());
    }
    /// Décision 0025, bug du 2026-12-02 : l'or gagné dans une instance était perdu au retour. Le serveur quitté
    /// n'écrivait la sauvegarde du personnage qu'à sa prochaine sauvegarde périodique, après que l'autre serveur
    /// avait chargé puis sauvé le personnage : il écrasait le plus récent. La sauvegarde d'un personnage parti
    /// est donc écrite tout de suite, et la marque de transit n'est levée qu'une fois qu'elle l'est.
    #[test]
    fn la_sauvegarde_d_un_personnage_parti_est_ecrite_tout_de_suite() {
        // Still in the world of the server it leaves: nothing yet.
        assert_eq!(etape_transit(true, false, false), Transit::Attendre);
        // Gone, its save waits for the next periodic save: write it now.
        assert_eq!(etape_transit(false, false, true), Transit::Ecrire);
        // Asked, not written yet: the other server keeps waiting.
        assert_eq!(etape_transit(false, true, true), Transit::Attendre);
        // Written: the other server may load it.
        assert_eq!(etape_transit(false, true, false), Transit::Arrive);
        // Gone with nothing to save (a ghost).
        assert_eq!(etape_transit(false, false, false), Transit::Arrive);
    }
}
