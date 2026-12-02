//! Icebreaker IN.3 : l'orchestrateur des instances d'expédition (`docs/icebreaker/decisions/0025`,
//! `docs/icebreaker/PLAN-INSTANCES.md`). Une expédition = un serveur d'instance, lancé à la demande sur un port
//! libre, arrêté quand il est vide. Ici, les règles pures : quel port, quand une instance est prête, quand
//! l'arrêter. Lancer et arrêter les processus est le travail du serveur village.

use serde::Deserialize;

/// Les réglages de `assets/icebreaker/instances.ron`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Reglages {
    /// Le premier et le dernier port de jeu d'une instance. Le port suivant de chaque instance (port + 1) est pris
    /// par l'interface web de son serveur : les instances sont donc lancées de deux en deux ports.
    pub ports: (u16, u16),
    /// Le temps (en secondes) laissé à une instance pour répondre sur son port ; au-delà, elle est arrêtée.
    pub delai_pret: f64,
    /// Le temps (en secondes) qu'une instance attend son premier joueur ; au-delà, elle s'arrête.
    pub delai_arrivee: f64,
    /// La taille de la carte commune des instances : 2^lg tronçons de côté.
    pub lg: u32,
    /// La graine de cette carte (le lieu, lui, vient du contrat).
    pub graine_carte: u32,
    /// Le temps (en secondes) qu'un serveur attend, au plus, la sauvegarde d'un personnage qui arrive d'un autre
    /// serveur de la partie avant de le charger (IN.5).
    pub attente_sauvegarde: f64,
    /// Le rayon (en tronçons) du terrain qu'une instance génère autour de l'arrivée avant que son groupe n'arrive
    /// (IN.6) ; 0 : rien d'avance.
    pub prechargement: u32,
    /// Le temps (en secondes) qu'une instance vide attend un joueur coupé par accident avant de s'arrêter (IN.10).
    pub delai_reprise: f64,
}

/// Où en est une instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Etat {
    /// Son processus est lancé, son port ne répond pas encore.
    Lancee,
    /// Son port répond : on peut y envoyer le groupe.
    Prete,
    /// Elle n'a pas répondu à temps : son processus est à arrêter.
    Abandonnee,
}

/// Une instance connue de l'orchestrateur.
#[derive(Clone, Debug, PartialEq)]
pub struct Instance {
    pub id: u64,
    /// Son port de jeu (son interface web prend le suivant).
    pub port: u16,
    pub etat: Etat,
    /// Quand elle a été lancée (secondes).
    pub lancee_a: f64,
}

/// Ce que le serveur village voit d'une instance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Observation {
    /// Son port de jeu accepte une connexion.
    pub port_repond: bool,
    /// Son processus est fini.
    pub processus_fini: bool,
}

/// Ce que le serveur village doit faire d'une instance après l'avoir observée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Rien.
    Attendre,
    /// Elle vient de répondre : le groupe peut partir.
    Prevenir,
    /// Arrêter son processus.
    Arreter,
    /// Elle est finie et oubliée : son port est libre.
    Oublier,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Erreur {
    /// Tous les ports de la plage sont pris.
    PlusDePort,
}

impl std::fmt::Display for Erreur {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::PlusDePort => write!(f, "plus de port libre pour une instance"),
        }
    }
}

/// Les instances en cours.
#[derive(Clone, Debug)]
pub struct Orchestrateur {
    reglages: Reglages,
    instances: Vec<Instance>,
    prochain: u64,
}

impl Orchestrateur {
    pub fn new(reglages: Reglages) -> Self { Self { reglages, instances: Vec::new(), prochain: 1 } }

    pub fn reglages(&self) -> &Reglages { &self.reglages }

    pub fn instances(&self) -> &[Instance] { &self.instances }

    pub fn instance(&self, id: u64) -> Option<&Instance> { self.instances.iter().find(|i| i.id == id) }

    /// Réserve un port pour une nouvelle instance, à lancer par l'appelant. `libre(port)` dit si rien d'autre
    /// n'écoute sur un port (un autre programme de la machine).
    pub fn lancer(&mut self, maintenant: f64, libre: &dyn Fn(u16) -> bool) -> Result<Instance, Erreur> {
        let (premier, dernier) = self.reglages.ports;
        let port = (premier..dernier)
            .step_by(2)
            .find(|port| self.instances.iter().all(|i| i.port != *port) && libre(*port) && libre(*port + 1))
            .ok_or(Erreur::PlusDePort)?;
        let instance = Instance { id: self.prochain, port, etat: Etat::Lancee, lancee_a: maintenant };
        self.prochain += 1;
        self.instances.push(instance.clone());
        Ok(instance)
    }

    /// Met à jour l'instance `id` d'après ce qu'on en voit, et dit quoi en faire.
    pub fn observer(&mut self, id: u64, vu: Observation, maintenant: f64) -> Action {
        let Some(place) = self.instances.iter().position(|i| i.id == id) else {
            return Action::Attendre;
        };
        if vu.processus_fini {
            self.instances.remove(place);
            return Action::Oublier;
        }
        let delai = self.reglages.delai_pret;
        let instance = &mut self.instances[place];
        match instance.etat {
            Etat::Lancee if vu.port_repond => {
                instance.etat = Etat::Prete;
                Action::Prevenir
            },
            Etat::Lancee if maintenant - instance.lancee_a > delai => {
                instance.etat = Etat::Abandonnee;
                Action::Arreter
            },
            Etat::Abandonnee => Action::Arreter,
            Etat::Lancee | Etat::Prete => Action::Attendre,
        }
    }
}

/// Ce qu'une instance sait de ses joueurs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Presence {
    /// Le nombre de joueurs connectés.
    pub joueurs: usize,
    /// Un joueur au moins est déjà venu.
    pub a_eu_des_joueurs: bool,
    /// Le temps écoulé depuis le lancement (secondes).
    pub depuis_le_lancement: f64,
    /// Un joueur au moins est parti sans rentrer au village (coupé par accident) et n'est pas revenu.
    pub partis_sans_rentrer: bool,
    /// Le temps écoulé depuis que le dernier joueur est parti (secondes).
    pub depuis_le_dernier_depart: f64,
}

/// Une instance s'arrête d'elle-même quand son groupe est reparti, ou si personne n'est venu à temps
/// (`delai_arrivee`). Elle ne s'arrête jamais tant qu'un joueur y est. Un joueur coupé par accident peut revenir :
/// elle l'attend `delai_reprise` (IN.10).
pub fn doit_s_arreter(presence: Presence, delai_arrivee: f64, delai_reprise: f64) -> bool {
    if presence.joueurs > 0 {
        false
    } else if !presence.a_eu_des_joueurs {
        presence.depuis_le_lancement > delai_arrivee
    } else {
        !presence.partis_sans_rentrer || presence.depuis_le_dernier_depart > delai_reprise
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reglages(ports: (u16, u16)) -> Reglages {
        Reglages { ports, delai_pret: 60.0, delai_arrivee: 120.0, lg: 7, graine_carte: 1, attente_sauvegarde: 2.0, prechargement: 5, delai_reprise: 180.0 }
    }

    const TOUT_LIBRE: &dyn Fn(u16) -> bool = &|_| true;
    const REPOND: Observation = Observation { port_repond: true, processus_fini: false };
    const MUETTE: Observation = Observation { port_repond: false, processus_fini: false };
    const FINIE: Observation = Observation { port_repond: false, processus_fini: true };

    /// Décision 0025 : chaque expédition a son instance, sur son port ; le port suivant est laissé à l'interface
    /// web de son serveur.
    #[test]
    fn deux_instances_ont_deux_ports_et_laissent_le_suivant() {
        let mut o = Orchestrateur::new(reglages((14200, 14210)));
        let a = o.lancer(0.0, TOUT_LIBRE).unwrap();
        let b = o.lancer(0.0, TOUT_LIBRE).unwrap();
        assert_eq!((a.port, b.port), (14200, 14202));
        assert_ne!(a.id, b.id);
        assert_eq!((a.etat, b.etat), (Etat::Lancee, Etat::Lancee));
    }

    /// Un port où un autre programme écoute déjà (ou dont le suivant est pris) n'est pas donné.
    #[test]
    fn un_port_pris_par_un_autre_programme_est_saute() {
        let mut o = Orchestrateur::new(reglages((14200, 14210)));
        assert_eq!(o.lancer(0.0, &|port| port != 14200).unwrap().port, 14202);
        assert_eq!(o.lancer(0.0, &|port| port != 14200 && port != 14205).unwrap().port, 14206);
    }

    /// La plage de ports borne le nombre d'instances : au-delà, on le dit au lieu de lancer.
    #[test]
    fn plus_de_port_est_dit() {
        let mut o = Orchestrateur::new(reglages((14200, 14203)));
        o.lancer(0.0, TOUT_LIBRE).unwrap();
        o.lancer(0.0, TOUT_LIBRE).unwrap();
        assert_eq!(o.lancer(0.0, TOUT_LIBRE), Err(Erreur::PlusDePort));
    }

    /// Une instance est prête quand son port répond : on prévient le groupe une fois, pas à chaque regard.
    #[test]
    fn une_instance_qui_repond_est_prete() {
        let mut o = Orchestrateur::new(reglages((14200, 14210)));
        let id = o.lancer(0.0, TOUT_LIBRE).unwrap().id;
        assert_eq!(o.observer(id, MUETTE, 1.0), Action::Attendre);
        assert_eq!(o.instance(id).unwrap().etat, Etat::Lancee);
        assert_eq!(o.observer(id, REPOND, 2.0), Action::Prevenir);
        assert_eq!(o.instance(id).unwrap().etat, Etat::Prete);
        assert_eq!(o.observer(id, REPOND, 3.0), Action::Attendre);
    }

    /// Une instance qui ne répond pas à temps est arrêtée, puis oubliée une fois son processus fini.
    #[test]
    fn une_instance_qui_ne_repond_pas_a_temps_est_arretee() {
        let mut o = Orchestrateur::new(reglages((14200, 14210)));
        let id = o.lancer(10.0, TOUT_LIBRE).unwrap().id;
        assert_eq!(o.observer(id, MUETTE, 69.0), Action::Attendre);
        assert_eq!(o.observer(id, MUETTE, 71.0), Action::Arreter);
        assert_eq!(o.instance(id).unwrap().etat, Etat::Abandonnee);
        assert_eq!(o.observer(id, FINIE, 72.0), Action::Oublier);
        assert_eq!(o.instance(id), None);
    }

    /// Une instance prête n'a pas de délai : elle tourne tant que son processus vit.
    #[test]
    fn une_instance_prete_n_est_pas_arretee() {
        let mut o = Orchestrateur::new(reglages((14200, 14210)));
        let id = o.lancer(0.0, TOUT_LIBRE).unwrap().id;
        o.observer(id, REPOND, 2.0);
        assert_eq!(o.observer(id, REPOND, 10_000.0), Action::Attendre);
    }

    /// Décision 0025 : l'instance est détruite après l'expédition ; son port sert à la suivante.
    #[test]
    fn le_port_d_une_instance_finie_ressert() {
        let mut o = Orchestrateur::new(reglages((14200, 14203)));
        let a = o.lancer(0.0, TOUT_LIBRE).unwrap();
        let b = o.lancer(0.0, TOUT_LIBRE).unwrap();
        o.observer(a.id, REPOND, 1.0);
        assert_eq!(o.observer(a.id, FINIE, 50.0), Action::Oublier);
        let c = o.lancer(51.0, TOUT_LIBRE).unwrap();
        assert_eq!(c.port, a.port);
        assert!(c.id != a.id && c.id != b.id);
        assert_eq!(o.instances().len(), 2);
    }

    /// Une instance inconnue (déjà oubliée) ne demande rien.
    #[test]
    fn une_instance_inconnue_ne_demande_rien() {
        let mut o = Orchestrateur::new(reglages((14200, 14210)));
        assert_eq!(o.observer(99, FINIE, 1.0), Action::Attendre);
    }

    /// Décision 0025 : l'instance s'arrête quand son groupe est reparti, jamais tant qu'un joueur y est.
    #[test]
    fn une_instance_s_arrete_quand_son_groupe_est_reparti() {
        let presence =
            |joueurs, a_eu_des_joueurs| Presence { joueurs, a_eu_des_joueurs, depuis_le_lancement: 5000.0, ..Presence::default() };
        assert!(!doit_s_arreter(presence(2, true), 120.0, 180.0));
        assert!(!doit_s_arreter(presence(1, true), 120.0, 180.0));
        assert!(doit_s_arreter(presence(0, true), 120.0, 180.0));
    }

    /// Une instance où personne n'est venu ne reste pas ouverte : elle attend `delai_arrivee`, pas plus.
    #[test]
    fn une_instance_ou_personne_ne_vient_s_arrete_apres_le_delai() {
        let attente = |depuis_le_lancement| Presence { depuis_le_lancement, ..Presence::default() };
        assert!(!doit_s_arreter(attente(119.0), 120.0, 180.0));
        assert!(doit_s_arreter(attente(121.0), 120.0, 180.0));
    }
    /// Icebreaker IN.10 (décision 0025, pannes et reprise) : un joueur coupé par accident (sans `/rentrer`, sans
    /// portail, sans y être mort) peut revenir : l'instance l'attend `delai_reprise` après le départ du dernier
    /// joueur, pas plus.
    #[test]
    fn une_instance_attend_le_joueur_coupe_par_accident() {
        let coupe = |depuis_le_dernier_depart| Presence {
            joueurs: 0,
            a_eu_des_joueurs: true,
            depuis_le_lancement: 5000.0,
            partis_sans_rentrer: true,
            depuis_le_dernier_depart,
        };
        assert!(!doit_s_arreter(coupe(1.0), 120.0, 180.0));
        assert!(!doit_s_arreter(coupe(179.0), 120.0, 180.0));
        assert!(doit_s_arreter(coupe(181.0), 120.0, 180.0));
        // Tout le monde est rentré pour de bon : elle s'arrête sans attendre.
        assert!(doit_s_arreter(Presence { partis_sans_rentrer: false, ..coupe(1.0) }, 120.0, 180.0));
        // Il est revenu : elle ne s'arrête pas.
        assert!(!doit_s_arreter(Presence { joueurs: 1, ..coupe(500.0) }, 120.0, 180.0));
    }
}
