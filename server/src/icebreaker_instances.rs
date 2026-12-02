//! Icebreaker IN.3 : les instances d'expédition (`docs/icebreaker/decisions/0025`, `PLAN-INSTANCES.md`). Les règles
//! (quel port, quand une instance est prête, quand l'arrêter) sont dans le crate `icebreaker-orchestrateur` ; ici,
//! le branchement : le serveur village lance un `veloren-server-cli` par contrat, sans console, le surveille et
//! l'oublie quand il est fini ; un serveur lancé avec un contrat s'arrête de lui-même quand son groupe est reparti.

use crate::{Server, client::Client};
use common::{
    assets::{AssetExt, Ron},
    comp::{Content, Player},
    uid::Uid,
    icebreaker_contrat::{self, Contrat},
};
use common_ecs::{Job, Origin, Phase, System};
use icebreaker_orchestrateur::{Action, Etat, Instance, Observation, Orchestrateur, Presence, Reglages};
use specs::{Join, ReadStorage, WorldExt, Write};
use std::{
    collections::HashMap,
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use tracing::{info, warn};

/// Les lieux qu'une instance sait tirer (`-Site` du lanceur).
pub const LIEUX: [&str; 4] = ["Genere", "Grotte", "Foret", "Canyon"];

/// Tous les combien de secondes le village regarde ses instances.
const REGARD: f64 = 1.0;
/// Le temps (en secondes) après le lancement d'une instance pendant lequel ses membres encore au village sont en
/// train d'y partir, pas à prévenir qu'ils peuvent la reprendre (IN.10).
const DEPART_EN_COURS: f64 = 20.0;

fn reglages() -> Reglages { Ron::<Reglages>::load_expect("icebreaker.instances").read().0.clone() }

/// Les instances lancées par ce serveur (village), et, pour un serveur d'instance, ce qu'il sait de ses joueurs.
pub struct IcebreakerInstances {
    orchestrateur: Option<Orchestrateur>,
    processus: HashMap<u64, Child>,
    debut: Instant,
    dernier_regard: f64,
    /// Celles qui viennent de répondre sur leur port, à prendre par qui les attend (`prendre_pretes`).
    pretes: Vec<Instance>,
    /// Icebreaker IN.4 : la longueur du jour et le port de jeu de ce serveur (le village), donnés aux instances.
    day_length: f64,
    port_village: u16,
    /// Les groupes partis qui attendent que leur instance soit prête, et ceux dont l'instance n'a pas démarré.
    departs: HashMap<u64, Vec<Uid>>,
    departs_rates: Vec<Vec<Uid>>,
    /// Serveur d'instance : un joueur au moins est venu ; le groupe est reparti, le serveur doit s'arrêter.
    a_eu_des_joueurs: bool,
    finie: bool,
    /// Serveur d'instance (IN.5) : un membre au moins est rentré vivant au village.
    survivant: bool,
    /// Serveur d'instance (IN.10) : les comptes venus, combien étaient là au dernier regard, et quand le dernier
    /// est parti.
    venus: std::collections::HashSet<String>,
    presents: usize,
    dernier_depart: f64,
    /// Village (IN.10) : le lieu et les membres (pseudos) du groupe de chaque instance, tant qu'elle tourne ; ceux
    /// à qui on a déjà dit qu'ils peuvent la reprendre ; ce qu'il faut annoncer à tout le monde.
    groupes: HashMap<u64, (String, Vec<String>)>,
    prevenus: std::collections::HashSet<(u64, String)>,
    annonces: Vec<String>,
}

/// Serveur d'instance (IN.10) : les comptes rentrés au village pour de bon (`/rentrer`, portail, expédition qui
/// périt, personnage mort) ; les autres absents ont été coupés par accident et peuvent revenir.
static RENTRES: std::sync::Mutex<Option<std::collections::HashSet<String>>> = std::sync::Mutex::new(None);

/// Le joueur `compte` quitte l'instance pour de bon : elle ne l'attendra pas.
pub fn noter_retour(compte: &str) {
    RENTRES.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(compte.to_string());
}

impl Default for IcebreakerInstances {
    fn default() -> Self {
        Self {
            orchestrateur: None,
            processus: HashMap::new(),
            debut: Instant::now(),
            dernier_regard: 0.0,
            pretes: Vec::new(),
            day_length: 30.0,
            port_village: 14100,
            departs: HashMap::new(),
            departs_rates: Vec::new(),
            a_eu_des_joueurs: false,
            finie: false,
            survivant: false,
            venus: Default::default(),
            presents: 0,
            dernier_depart: 0.0,
            groupes: HashMap::new(),
            prevenus: Default::default(),
            annonces: Vec::new(),
        }
    }
}

impl IcebreakerInstances {
    /// Pour un serveur dont les jours durent `day_length` minutes et qui écoute sur `port_village`.
    pub fn new(day_length: f64, port_village: u16) -> Self { Self { day_length, port_village, ..Self::default() } }

    /// Serveur d'instance (IN.5) : un membre de l'expédition rentre vivant au village.
    pub fn un_survivant(&mut self) { self.survivant = true; }

    /// Des instances de ce serveur tournent : des joueurs de la partie sont en expédition.
    pub fn en_cours(&self) -> bool { !self.instances().is_empty() }

    /// Le port de jeu de ce serveur, où reviennent les groupes de ses instances.
    pub fn port_village(&self) -> u16 { self.port_village }

    /// Icebreaker IN.4 : lance l'instance de `contrat` pour le groupe `membres`, qui partira quand elle sera prête
    /// (`departs_prets`).
    pub fn partir(&mut self, contrat: &Contrat, membres: Vec<Uid>) -> Result<Instance, String> {
        let instance = self.lancer(contrat)?;
        self.departs.insert(instance.id, membres);
        self.groupes.insert(instance.id, (contrat.lieu.clone(), contrat.groupe.clone()));
        Ok(instance)
    }

    /// Icebreaker IN.10 : l'instance prête dont le groupe compte le joueur `pseudo`, et son lieu : il peut la
    /// reprendre (`/expedition reprendre`).
    pub fn instance_du_joueur(&self, pseudo: &str) -> Option<(Instance, String)> {
        self.instances().iter().filter(|instance| instance.etat == Etat::Prete).find_map(|instance| {
            let (lieu, groupe) = self.groupes.get(&instance.id)?;
            groupe.iter().any(|membre| membre == pseudo).then(|| (instance.clone(), lieu.clone()))
        })
    }

    /// Ce qu'il faut dire à tout le monde (une instance arrêtée sans prévenir), vidé.
    pub fn annonces(&mut self) -> Vec<String> { std::mem::take(&mut self.annonces) }

    /// Un joueur du village dont le groupe est en expédition, à prévenir une fois qu'il peut la reprendre.
    pub fn a_prevenir(&mut self, pseudo: &str) -> Option<String> {
        let (instance, lieu) = self.instance_du_joueur(pseudo)?;
        // Not the members still leaving for it: they are here for a moment after it answers.
        if self.maintenant() - instance.lancee_a < DEPART_EN_COURS {
            return None;
        }
        self.prevenus.insert((instance.id, pseudo.to_string())).then_some(lieu)
    }

    /// Un joueur qui a quitté le village sera prévenu de nouveau s'il y revient pendant l'expédition de son groupe.
    pub fn oublier_les_absents(&mut self, presents: &[String]) {
        self.prevenus.retain(|(_, pseudo)| presents.contains(pseudo));
    }

    /// Les groupes dont l'instance vient de répondre : ils peuvent voyager vers son port.
    pub fn departs_prets(&mut self) -> Vec<(Instance, Vec<Uid>)> {
        let pretes = std::mem::take(&mut self.pretes);
        pretes.into_iter().filter_map(|instance| self.departs.remove(&instance.id).map(|membres| (instance, membres))).collect()
    }

    /// Les groupes dont l'instance n'a pas démarré : ils restent au village.
    pub fn departs_rates(&mut self) -> Vec<Vec<Uid>> { std::mem::take(&mut self.departs_rates) }

    fn maintenant(&self) -> f64 { self.debut.elapsed().as_secs_f64() }

    /// Les instances en cours.
    pub fn instances(&self) -> &[Instance] { self.orchestrateur.as_ref().map_or(&[], |o| o.instances()) }

    /// Les instances devenues prêtes depuis le dernier appel.
    pub fn prendre_pretes(&mut self) -> Vec<Instance> { std::mem::take(&mut self.pretes) }

    /// Un serveur d'instance dont le groupe est reparti (ou n'est jamais venu) : il doit s'arrêter.
    pub fn finie(&self) -> bool { self.finie }

    /// Lance le serveur d'instance de `contrat` sur un port libre. Il sera prêt quand son port répondra
    /// (`prendre_pretes`).
    pub fn lancer(&mut self, contrat: &Contrat) -> Result<Instance, String> {
        let day_length = self.day_length;
        let maintenant = self.maintenant();
        let orchestrateur = self.orchestrateur.get_or_insert_with(|| Orchestrateur::new(reglages()));
        let instance = orchestrateur
            .lancer(maintenant, &|port| TcpListener::bind(("0.0.0.0", port)).is_ok())
            .map_err(|e| format!("Icebreaker : {e}"))?;
        match demarrer(&instance, contrat, orchestrateur.reglages(), day_length) {
            Ok(processus) => {
                info!(id = instance.id, port = instance.port, lieu = %contrat.lieu, graine = contrat.graine, "Icebreaker: instance started");
                self.processus.insert(instance.id, processus);
                Ok(instance)
            },
            Err(e) => {
                // Never started: its port is free again.
                orchestrateur.observer(instance.id, Observation { port_repond: false, processus_fini: true }, maintenant);
                Err(format!("Icebreaker : impossible de lancer l'instance : {e}"))
            },
        }
    }

    /// Regarde chaque instance (son processus vit-il, son port répond-il) et fait ce que l'orchestrateur en dit.
    fn regarder(&mut self) {
        let maintenant = self.maintenant();
        let Some(orchestrateur) = self.orchestrateur.as_mut() else {
            return;
        };
        for instance in orchestrateur.instances().to_vec() {
            let sortie = self.processus.get_mut(&instance.id).map(|processus| processus.try_wait());
            let processus_fini = !matches!(sortie, Some(Ok(None)));
            // Icebreaker IN.10: an instance that ends by itself ends well; any other end is a breakdown.
            let panne = matches!(&sortie, Some(Ok(Some(status))) if !status.success());
            let port_repond = !processus_fini
                && instance.etat == Etat::Lancee
                && TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], instance.port)), Duration::from_millis(50)).is_ok();
            match orchestrateur.observer(instance.id, Observation { port_repond, processus_fini }, maintenant) {
                Action::Attendre => {},
                Action::Prevenir => {
                    info!(id = instance.id, port = instance.port, apres = maintenant - instance.lancee_a, "Icebreaker: instance ready");
                    self.pretes.push(instance);
                },
                Action::Arreter => {
                    warn!(id = instance.id, port = instance.port, "Icebreaker: instance not ready in time, stopped");
                    if let Some(processus) = self.processus.get_mut(&instance.id) {
                        let _ = processus.kill();
                    }
                    self.departs_rates.extend(self.departs.remove(&instance.id));
                },
                Action::Oublier => {
                    // Over before it was ready: its party stays in the village.
                    self.departs_rates.extend(self.departs.remove(&instance.id));
                    self.processus.remove(&instance.id);
                    self.prevenus.retain(|(id, _)| *id != instance.id);
                    let groupe = self.groupes.remove(&instance.id);
                    if let (true, Etat::Prete, Some((lieu, _))) = (panne, instance.etat, groupe) {
                        warn!(id = instance.id, port = instance.port, "Icebreaker: instance broke down");
                        self.annonces.push(format!(
                            "Le serveur de l'expédition ({lieu}) s'est arrêté sans prévenir : l'expédition est perdue. \
                             Ses membres retrouvent leur personnage au village, tel qu'il était à sa dernière sauvegarde."
                        ));
                    }
                    info!(id = instance.id, port = instance.port, panne, "Icebreaker: instance over, its port is free");
                },
            }
        }
    }
}

/// Le dossier du monde d'une instance : à côté de celui de ce serveur, un par port (`…/instances/<port>`).
fn dossier(port: u16) -> PathBuf {
    let racine = PathBuf::from(std::env::var_os("VELOREN_USERDATA").unwrap_or_else(|| "userdata".into()));
    racine.parent().unwrap_or(Path::new(".")).join("instances").join(port.to_string())
}

/// Le programme du serveur : à côté de celui qui tourne.
fn serveur_cli() -> std::io::Result<PathBuf> {
    let nom = if cfg!(windows) { "veloren-server-cli.exe" } else { "veloren-server-cli" };
    let exe = std::env::current_exe()?.with_file_name(nom);
    if exe.is_file() {
        Ok(exe)
    } else {
        Err(std::io::Error::new(std::io::ErrorKind::NotFound, format!("{} introuvable", exe.display())))
    }
}

/// Écrit le contrat et les réglages de l'instance dans son dossier (remis à neuf), puis lance son serveur, sans
/// console, son journal dans `journal.txt`. La carte est commune à toutes les instances : relue de `./maps`, elle
/// n'est générée qu'une fois (IN.1).
fn demarrer(instance: &Instance, contrat: &Contrat, reglages: &Reglages, day_length: f64) -> std::io::Result<Child> {
    let dossier = dossier(instance.port);
    let _ = std::fs::remove_dir_all(&dossier);
    std::fs::create_dir_all(dossier.join("server").join("server_config"))?;
    std::fs::create_dir_all(dossier.join("server-cli"))?;
    let fichier_contrat = dossier.join("contrat.ron");
    std::fs::write(&fichier_contrat, contrat.ecrire())?;
    let (port, lg, graine) = (instance.port, reglages.lg, reglages.graine_carte);
    std::fs::write(
        dossier.join("server").join("server_config").join("settings.ron"),
        format!(
            "(\n    gameserver_protocols: [Tcp(address: \"0.0.0.0:{port}\")],\n    auth_server_address: None,\n    \
             query_address: None,\n    world_seed: {graine},\n    server_name: \"Icebreaker - instance {port}\",\n    \
             day_length: {day_length:?},\n    map_file: Some(LoadOrGenerate(name: \"instance-lg{lg}\", opts: (x_lg: {lg}, \
             y_lg: {lg}))),\n)\n"
        ),
    )?;
    std::fs::write(
        dossier.join("server-cli").join("settings.ron"),
        format!("(\n    web_address: \"127.0.0.1:{}\",\n)\n", port + 1),
    )?;
    // Who is admin, banned or allowed in the village is so in its instances.
    let config_village = PathBuf::from(std::env::var_os("VELOREN_USERDATA").unwrap_or_else(|| "userdata".into()))
        .join("server")
        .join("server_config");
    for fichier in ["admins.ron", "banlist.ron", "whitelist.ron"] {
        let _ = std::fs::copy(config_village.join(fichier), dossier.join("server").join("server_config").join(fichier));
    }
    let journal = std::fs::File::create(dossier.join("journal.txt"))?;
    let mut commande = Command::new(serveur_cli()?);
    commande
        .args(["--no-auth", "--non-interactive"])
        .env("VELOREN_USERDATA", &dossier)
        .env(icebreaker_contrat::VARIABLE, &fichier_contrat)
        // What makes this server the village is not for its instances. The common registry of characters
        // (`ICEBREAKER_REGISTRE`) is: the party plays its characters there (IN.4).
        .env_remove("ICEBREAKER_CAMPAGNE")
        .env_remove("ICEBREAKER_INSTANCE_SITE")
        .stdin(Stdio::null())
        .stdout(journal.try_clone()?)
        .stderr(journal);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        commande.creation_flags(CREATE_NO_WINDOW);
    }
    commande.spawn()
}

/// Icebreaker IN.4 : le contrat d'un groupe qui part du panneau Départ : le lieu (`-Site`) et ce qu'il y a choisi,
/// l'espèce de sa zone, ses membres, et le port du village où revenir.
pub fn contrat_du_depart(
    site: &str,
    graine: u64,
    profil: Option<String>,
    difficulte: u8,
    zone: Option<&common::icebreaker_zones::Zone>,
    groupe: Vec<String>,
    port_village: u16,
) -> Contrat {
    Contrat {
        lieu: site.to_string(),
        graine,
        profil,
        difficulte: Some(difficulte),
        // Icebreaker ZO.3, IN.5: peopled by the species of its zone, which gains the XP of the expedition.
        espece: zone.map(|zone| zone.espece.clone()),
        zone: zone.map(|zone| zone.nom.clone()),
        groupe,
        retour: Some(port_village),
        ..Contrat::default()
    }
}

/// Des instances de ce serveur tournent (mis à jour chaque seconde par `Sys`).
static EN_COURS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Icebreaker IN.5 : des joueurs de la partie sont en expédition dans une instance de ce serveur.
pub fn expeditions_en_cours() -> bool { EN_COURS.load(std::sync::atomic::Ordering::Relaxed) }

/// Le temps laissé à la sauvegarde d'un personnage en transit (`instances.ron`).
pub fn attente_sauvegarde() -> f64 { reglages().attente_sauvegarde }

/// Le rayon (en tronçons) du terrain généré d'avance autour de l'arrivée d'une instance (`instances.ron`).
pub fn prechargement() -> u32 { reglages().prechargement }

/// Icebreaker IN.5 (décision 0025) : un personnage n'appartient qu'à un serveur à la fois. Envoyé ici par un autre
/// serveur de la partie, il est « en transit » tant que sa sauvegarde là-bas n'est pas écrite : on l'attend, pas
/// plus que `attente_sauvegarde` (`instances.ron`), avant de le charger.
pub fn attendre_sauvegarde(personnage: common::character::CharacterId) {
    let Some(partie) = crate::icebreaker_resultats::partie() else {
        return;
    };
    let attente = attente_sauvegarde();
    let debut = Instant::now();
    while common::icebreaker_resultat::en_transit(&partie, personnage.0, attente) && debut.elapsed().as_secs_f64() < attente {
        std::thread::sleep(Duration::from_millis(10));
    }
    if debut.elapsed() > Duration::from_millis(10) {
        info!(?personnage, attendu = ?debut.elapsed(), "Icebreaker: waited for the save of a character in transit");
    }
}

/// Icebreaker IN.3 : le village regarde ses instances ; un serveur d'instance compte ses joueurs et dit quand il
/// doit s'arrêter.
#[derive(Default)]
pub struct Sys;
impl<'a> System<'a> for Sys {
    type SystemData = (
        Write<'a, IcebreakerInstances>,
        ReadStorage<'a, Player>,
        ReadStorage<'a, Client>,
        // Icebreaker IN.5: whether the mission of the instance is done, for the result of its expedition.
        specs::Read<'a, crate::icebreaker_slots::IcebreakerSlots>,
        specs::Read<'a, crate::icebreaker_mission::IcebreakerMission>,
        specs::ReadExpect<'a, crate::rtsim::RtSim>,
    );

    const NAME: &'static str = "icebreaker_instances";
    const ORIGIN: Origin = Origin::Server;
    const PHASE: Phase = Phase::Create;

    fn run(_job: &mut Job<Self>, (mut instances, players, clients, slots, missions, rtsim): Self::SystemData) {
        let maintenant = instances.maintenant();
        if maintenant - instances.dernier_regard < REGARD {
            return;
        }
        instances.dernier_regard = maintenant;
        instances.regarder();
        EN_COURS.store(instances.en_cours(), std::sync::atomic::Ordering::Relaxed);
        let dire = |client: &Client, texte: String| {
            client.send_fallible(common_net::msg::ServerGeneral::server_msg(
                common::comp::ChatType::Meta,
                Content::Plain(texte),
            ));
        };
        // Icebreaker IN.10 (village): an instance broke down, everyone is told; a player whose party is away in an
        // instance (cut off by accident, back through the menu) is told once that it can go back there.
        for annonce in instances.annonces() {
            (&clients).join().for_each(|client| dire(client, annonce.clone()));
        }
        if instances.en_cours() {
            let presents = (&players, &clients).join().map(|(player, _)| player.alias.clone()).collect::<Vec<_>>();
            instances.oublier_les_absents(&presents);
            for (player, client) in (&players, &clients).join() {
                if let Some(lieu) = instances.a_prevenir(&player.alias) {
                    dire(client, format!(
                        "Ton groupe est en expédition ({lieu}). Pour le rejoindre : prends ton personnage à la \
                         charrette, puis /expedition reprendre."
                    ));
                }
            }
        }
        if icebreaker_contrat::d_expedition().is_some() && !instances.finie {
            let comptes = (&players, &clients).join().map(|(player, _)| player.uuid().to_string()).collect::<Vec<_>>();
            let joueurs = comptes.len();
            instances.a_eu_des_joueurs |= joueurs > 0;
            if joueurs == 0 && instances.presents > 0 {
                instances.dernier_depart = maintenant;
            }
            instances.presents = joueurs;
            instances.venus.extend(comptes.iter().cloned());
            // Icebreaker IN.10: who came, is not here and did not go back to the village for good was cut off.
            let rentres = RENTRES.lock().unwrap_or_else(|e| e.into_inner());
            let partis_sans_rentrer = instances
                .venus
                .iter()
                .any(|compte| !comptes.contains(compte) && !rentres.as_ref().is_some_and(|rentres| rentres.contains(compte)));
            drop(rentres);
            let presence = Presence {
                joueurs,
                a_eu_des_joueurs: instances.a_eu_des_joueurs,
                depuis_le_lancement: maintenant,
                partis_sans_rentrer,
                depuis_le_dernier_depart: maintenant - instances.dernier_depart,
            };
            let reglages = reglages();
            if icebreaker_orchestrateur::doit_s_arreter(presence, reglages.delai_arrivee, reglages.delai_reprise) {
                info!(a_eu_des_joueurs = instances.a_eu_des_joueurs, "Icebreaker: the instance is empty, it stops");
                instances.finie = true;
                // Icebreaker IN.5: the expedition is over, the village gives its zone its XP (decision 0025).
                if let (true, Some(contrat)) = (instances.a_eu_des_joueurs, icebreaker_contrat::d_expedition()) {
                    let reussie = slots
                        .0
                        .first()
                        .and_then(|slot| crate::icebreaker_bilan::decompte_de(&missions, &rtsim, slot))
                        .is_some_and(|decompte| decompte.accomplie);
                    crate::icebreaker_resultats::deposer_resultat(
                        &format!("{}-{}", instances.port_village, contrat.graine),
                        &common::icebreaker_resultat::Resultat {
                            zone: contrat.zone.clone(),
                            difficulte: contrat.difficulte.unwrap_or(1),
                            survivant: instances.survivant,
                            reussie,
                        },
                    );
                }
            }
        }
    }
}

/// Icebreaker IN.10 : `/expedition reprendre`, au village : le joueur retourne dans l'instance de son groupe, avec
/// le personnage qu'il joue (coupé par accident, il est revenu par le menu).
pub(crate) fn reprendre(server: &mut Server, client: specs::Entity) -> Result<(), Content> {
    let ecs = server.state.ecs();
    let pseudo = ecs
        .read_storage::<Player>()
        .get(client)
        .map(|player| player.alias.clone())
        .ok_or_else(|| Content::Plain("Il faut être en jeu.".to_string()))?;
    let (instance, _) = ecs
        .read_resource::<IcebreakerInstances>()
        .instance_du_joueur(&pseudo)
        .ok_or_else(|| Content::Plain("Ton groupe n'est pas en expédition.".to_string()))?;
    // Its character is in transit until its save is written here.
    crate::icebreaker_resultats::partir(match ecs.read_storage::<common::comp::Presence>().get(client).map(|p| p.kind) {
        Some(common::comp::PresenceKind::Character(id)) => Some(id),
        _ => None,
    });
    if let Some(client) = ecs.read_storage::<Client>().get(client) {
        client.send_fallible(common_net::msg::ServerGeneral::IcebreakerTravel(instance.port));
    }
    Ok(())
}

/// `/instance` : la liste des instances ; `/instance <lieu> [graine] [profil]` : en lance une (essais, admin).
pub(crate) fn handle_instance(
    server: &mut Server,
    client: specs::Entity,
    _target: specs::Entity,
    args: Vec<String>,
    _action: &common::cmd::ServerChatCommand,
) -> Result<(), Content> {
    let dire = |server: &mut Server, texte: String| {
        server.notify_client(
            client,
            common_net::msg::ServerGeneral::server_msg(common::comp::ChatType::CommandInfo, Content::Plain(texte)),
        );
    };
    let Some(lieu) = args.first() else {
        let instances = server.state.ecs().read_resource::<IcebreakerInstances>().instances().to_vec();
        let texte = if instances.is_empty() {
            "Aucune instance.".to_string()
        } else {
            instances
                .iter()
                .map(|i| format!("Instance {} : port {}, {:?}", i.id, i.port, i.etat))
                .collect::<Vec<_>>()
                .join("\n")
        };
        dire(server, texte);
        return Ok(());
    };
    if !LIEUX.contains(&lieu.as_str()) {
        return Err(Content::Plain(format!("/instance <{}> [graine] [profil]", LIEUX.join("|"))));
    }
    let contrat = Contrat {
        lieu: lieu.clone(),
        graine: match args.get(1) {
            Some(graine) => graine.parse().map_err(|_| Content::Plain(format!("Graine illisible : {graine}")))?,
            None => u64::from(rand::random::<u32>()),
        },
        profil: args.get(2).cloned(),
        ..Contrat::default()
    };
    let instance = server
        .state
        .ecs()
        .write_resource::<IcebreakerInstances>()
        .lancer(&contrat)
        .map_err(Content::Plain)?;
    dire(server, format!("Instance {} lancée sur le port {} ({}, graine {}).", instance.id, instance.port, contrat.lieu, contrat.graine));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Décision 0025 : le contrat d'un départ porte ce que le groupe a choisi au panneau Départ (lieu, forme,
    /// difficulté), l'espèce de sa zone, ses membres, et le port du village où revenir.
    #[test]
    fn le_contrat_d_un_depart_porte_ce_que_le_groupe_a_choisi() {
        let zone = common::icebreaker_zones::Zone {
            nom: "Monts nains".into(),
            lieu: Some("Grotte".into()),
            espece: "dwarf".into(),
            peuple: "Nains".into(),
            carte: (0, 0),
        };
        let contrat = contrat_du_depart(
            "Grotte",
            77,
            Some("gouffre".to_string()),
            4,
            Some(&zone),
            vec!["Flo".to_string(), "Sayanel".to_string()],
            14100,
        );
        assert_eq!(contrat, Contrat {
            lieu: "Grotte".into(),
            graine: 77,
            profil: Some("gouffre".into()),
            difficulte: Some(4),
            espece: Some("dwarf".into()),
            // IN.5: the zone that gains the XP of the expedition.
            zone: Some("Monts nains".into()),
            groupe: vec!["Flo".into(), "Sayanel".into()],
            retour: Some(14100),
            ..Contrat::default()
        });
        // Written then read by the instance, nothing is lost.
        assert_eq!(Contrat::lire(&contrat.ecrire()), Ok(contrat));
    }
}
