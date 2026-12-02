//! Icebreaker IN.3 : les instances d'expédition (`docs/icebreaker/decisions/0025`, `PLAN-INSTANCES.md`). Les règles
//! (quel port, quand une instance est prête, quand l'arrêter) sont dans le crate `icebreaker-orchestrateur` ; ici,
//! le branchement : le serveur village lance un `veloren-server-cli` par contrat, sans console, le surveille et
//! l'oublie quand il est fini ; un serveur lancé avec un contrat s'arrête de lui-même quand son groupe est reparti.

use crate::{Server, client::Client};
use common::{
    assets::{AssetExt, Ron},
    comp::{Content, Player},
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

fn reglages() -> Reglages { Ron::<Reglages>::load_expect("icebreaker.instances").read().0.clone() }

/// Les instances lancées par ce serveur (village), et, pour un serveur d'instance, ce qu'il sait de ses joueurs.
pub struct IcebreakerInstances {
    orchestrateur: Option<Orchestrateur>,
    processus: HashMap<u64, Child>,
    debut: Instant,
    dernier_regard: f64,
    /// Celles qui viennent de répondre sur leur port, à prendre par qui les attend (`prendre_pretes`).
    pretes: Vec<Instance>,
    /// Serveur d'instance : un joueur au moins est venu ; le groupe est reparti, le serveur doit s'arrêter.
    a_eu_des_joueurs: bool,
    finie: bool,
}

impl Default for IcebreakerInstances {
    fn default() -> Self {
        Self {
            orchestrateur: None,
            processus: HashMap::new(),
            debut: Instant::now(),
            dernier_regard: 0.0,
            pretes: Vec::new(),
            a_eu_des_joueurs: false,
            finie: false,
        }
    }
}

impl IcebreakerInstances {
    fn maintenant(&self) -> f64 { self.debut.elapsed().as_secs_f64() }

    /// Les instances en cours.
    pub fn instances(&self) -> &[Instance] { self.orchestrateur.as_ref().map_or(&[], |o| o.instances()) }

    /// Les instances devenues prêtes depuis le dernier appel.
    pub fn prendre_pretes(&mut self) -> Vec<Instance> { std::mem::take(&mut self.pretes) }

    /// Un serveur d'instance dont le groupe est reparti (ou n'est jamais venu) : il doit s'arrêter.
    pub fn finie(&self) -> bool { self.finie }

    /// Lance le serveur d'instance de `contrat` sur un port libre. Il sera prêt quand son port répondra
    /// (`prendre_pretes`).
    pub fn lancer(&mut self, contrat: &Contrat, day_length: f64) -> Result<Instance, String> {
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
            let processus_fini = self
                .processus
                .get_mut(&instance.id)
                .is_none_or(|processus| !matches!(processus.try_wait(), Ok(None)));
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
                },
                Action::Oublier => {
                    self.processus.remove(&instance.id);
                    info!(id = instance.id, port = instance.port, "Icebreaker: instance over, its port is free");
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
    let journal = std::fs::File::create(dossier.join("journal.txt"))?;
    let mut commande = Command::new(serveur_cli()?);
    commande
        .args(["--no-auth", "--non-interactive"])
        .env("VELOREN_USERDATA", &dossier)
        .env(icebreaker_contrat::VARIABLE, &fichier_contrat)
        // What makes this server the village is not for its instances.
        .env_remove("ICEBREAKER_CAMPAGNE")
        .env_remove("ICEBREAKER_REGISTRE")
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

/// Icebreaker IN.3 : le village regarde ses instances ; un serveur d'instance compte ses joueurs et dit quand il
/// doit s'arrêter.
#[derive(Default)]
pub struct Sys;
impl<'a> System<'a> for Sys {
    type SystemData = (Write<'a, IcebreakerInstances>, ReadStorage<'a, Player>, ReadStorage<'a, Client>);

    const NAME: &'static str = "icebreaker_instances";
    const ORIGIN: Origin = Origin::Server;
    const PHASE: Phase = Phase::Create;

    fn run(_job: &mut Job<Self>, (mut instances, players, clients): Self::SystemData) {
        let maintenant = instances.maintenant();
        if maintenant - instances.dernier_regard < REGARD {
            return;
        }
        instances.dernier_regard = maintenant;
        instances.regarder();
        if icebreaker_contrat::du_lancement().is_some() && !instances.finie {
            let joueurs = (&players, &clients).join().count();
            instances.a_eu_des_joueurs |= joueurs > 0;
            let presence = Presence {
                joueurs,
                a_eu_des_joueurs: instances.a_eu_des_joueurs,
                depuis_le_lancement: maintenant,
            };
            if icebreaker_orchestrateur::doit_s_arreter(presence, reglages().delai_arrivee) {
                info!(a_eu_des_joueurs = instances.a_eu_des_joueurs, "Icebreaker: the instance is empty, it stops");
                instances.finie = true;
            }
        }
    }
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
    let day_length = server.settings().day_length;
    let instance = server
        .state
        .ecs()
        .write_resource::<IcebreakerInstances>()
        .lancer(&contrat, day_length)
        .map_err(Content::Plain)?;
    dire(server, format!("Instance {} lancée sur le port {} ({}, graine {}).", instance.id, instance.port, contrat.lieu, contrat.graine));
    Ok(())
}
