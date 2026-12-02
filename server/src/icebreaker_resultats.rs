//! Icebreaker IN.5 : ce qu'une instance d'expédition rend au village (`docs/icebreaker/decisions/0025`,
//! `PLAN-INSTANCES.md`). Les règles et les fichiers sont dans `common::icebreaker_resultat` ; ici, le branchement :
//! une instance dépose ce que chaque joueur rapporte et le résultat de son expédition, le village les prend et les
//! applique (registre, zones, bilan montré au joueur) ; un personnage envoyé vers un autre serveur est en transit
//! tant que sa sauvegarde n'est pas écrite.

use crate::{
    client::Client, icebreaker_registre::IcebreakerRegistre, persistence::character_updater::CharacterUpdater,
};
use common::{
    character::CharacterId,
    comp::{Player, Presence, PresenceKind},
    icebreaker_panneau::Panneau,
    icebreaker_resultat::{self as resultat, Resultat, RetourJoueur},
    icebreaker_zones::IcebreakerZones,
};
use common_ecs::{Job, Origin, Phase, System};
use common_net::msg::ServerGeneral;
use specs::{Join, ReadStorage, Write};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};
use tracing::{info, warn};

/// Tous les combien le village regarde ce que ses instances ont déposé.
const REGARD: Duration = Duration::from_millis(200);

/// Les personnages envoyés par ce serveur vers un autre, tant que leur sauvegarde n'est pas écrite ; et si son
/// écriture a été demandée.
static TRANSIT: Mutex<Vec<(i64, bool)>> = Mutex::new(Vec::new());
/// Les bilans pris par le village, à montrer à leur joueur (par compte) dès qu'il est en jeu.
static BILANS: Mutex<Option<HashMap<String, Panneau>>> = Mutex::new(None);
static DERNIER_REGARD: Mutex<Option<Instant>> = Mutex::new(None);

/// Le dossier de la partie, commun au village et à ses instances.
pub fn partie() -> Option<PathBuf> { std::env::var_os("ICEBREAKER_CAMPAIGN_DIR").map(PathBuf::from) }

/// Ce serveur est une instance d'expédition (lancé avec un contrat).
pub fn en_instance() -> bool { common::icebreaker_contrat::d_expedition().is_some() }

/// Le personnage est envoyé vers un autre serveur (message de voyage) : il est en transit jusqu'à ce que sa
/// sauvegarde soit écrite ici.
pub fn partir(personnage: Option<CharacterId>) {
    let (Some(partie), Some(personnage)) = (partie(), personnage) else {
        return;
    };
    match resultat::partir(&partie, personnage.0) {
        Ok(()) => TRANSIT.lock().unwrap_or_else(|e| e.into_inner()).push((personnage.0, false)),
        Err(err) => warn!(?err, ?personnage, "Icebreaker: could not mark the character in transit"),
    }
}

/// Une instance dépose ce que le joueur `compte` rapporte ; le village ne dépose rien (il écrit lui-même).
pub fn deposer(compte: &str, retour: RetourJoueur) {
    if !en_instance() {
        return;
    }
    if let Some(partie) = partie()
        && let Err(err) = resultat::deposer_retour(&partie, compte, retour)
    {
        warn!(?err, compte, "Icebreaker: could not leave what the player brings back");
    }
}

/// Une instance dépose le résultat de son expédition (une fois, à sa fin).
pub fn deposer_resultat(nom: &str, resultat: &Resultat) {
    if let Some(partie) = partie()
        && let Err(err) = resultat::deposer_resultat(&partie, nom, resultat)
    {
        warn!(?err, "Icebreaker: could not leave the result of the expedition");
    }
}

/// Icebreaker IN.5 : lève les marques de transit des personnages sauvés ; au village, prend et applique ce que les
/// instances ont déposé.
#[derive(Default)]
pub struct Sys;
impl<'a> System<'a> for Sys {
    type SystemData = (
        ReadStorage<'a, Presence>,
        ReadStorage<'a, Player>,
        ReadStorage<'a, Client>,
        specs::WriteExpect<'a, CharacterUpdater>,
        Write<'a, IcebreakerRegistre>,
    );

    const NAME: &'static str = "icebreaker_resultats";
    const ORIGIN: Origin = Origin::Server;
    const PHASE: Phase = Phase::Create;

    fn run(_job: &mut Job<Self>, (presences, players, clients, mut updater, mut registre): Self::SystemData) {
        let Some(partie) = partie() else {
            return;
        };
        // A character sent elsewhere is no longer in transit once it left this world and its save is written.
        // Its save is written at once, not at the next periodic save: the other server, which waits for the mark
        // to be lifted, must never save it before this one does (the older save would win).
        TRANSIT.lock().unwrap_or_else(|e| e.into_inner()).retain_mut(|(id, ecriture_demandee)| {
            let en_jeu = (&presences).join().any(|presence| {
                matches!(presence.kind, PresenceKind::Character(c) | PresenceKind::LoadingCharacter(c) if c.0 == *id)
            });
            let en_attente = updater.has_pending_database_action(CharacterId(*id));
            match resultat::etape_transit(en_jeu, *ecriture_demandee, en_attente) {
                resultat::Transit::Attendre => true,
                resultat::Transit::Ecrire => {
                    updater.batch_update(std::iter::empty());
                    *ecriture_demandee = true;
                    true
                },
                resultat::Transit::Arrive => {
                    resultat::arriver(&partie, *id);
                    false
                },
            }
        });
        if en_instance() {
            return;
        }
        let mut bilans = BILANS.lock().unwrap_or_else(|e| e.into_inner());
        let bilans = bilans.get_or_insert_with(HashMap::new);
        let mut dernier = DERNIER_REGARD.lock().unwrap_or_else(|e| e.into_inner());
        if dernier.is_none_or(|dernier| dernier.elapsed() >= REGARD) {
            *dernier = Some(Instant::now());
            // The marks left by a server that stopped before lifting them.
            resultat::nettoyer_transit(&partie, crate::icebreaker_instances::attente_sauvegarde());
            for (compte, retour) in resultat::prendre_retours(&partie) {
                info!(compte, personnage = ?retour.personnage, mort = retour.mort, bilan = retour.bilan.is_some(), "Icebreaker: a player is back from an instance");
                if let Some(id) = retour.personnage.map(CharacterId) {
                    // Dead in expedition: out of the registry for good (T.6); else what it learnt goes to its card.
                    if retour.mort {
                        registre.retirer(id);
                    } else if let Some(acquis) = &retour.acquis {
                        registre.ecrire_acquis(id, acquis);
                    }
                }
                // New recruits at the cart for whoever has no one left (jalon R).
                if crate::icebreaker_registre::active() {
                    registre.completer(&crate::icebreaker_registre::config(), &mut rand::rng());
                }
                if let Some(bilan) = retour.bilan {
                    bilans.insert(compte, bilan);
                }
            }
            for resultat in resultat::prendre_resultats(&partie) {
                info!(?resultat, "Icebreaker: an expedition is over");
                if let Some(etat) = crate::icebreaker_zones::zones().as_mut() {
                    let annonces = etat.appliquer(&IcebreakerZones::actuel(), &resultat, rand::random());
                    etat.annoncer(annonces);
                }
            }
        }
        // The summary of its expedition, once the player is in the world again (its HUD is there to show it).
        if !bilans.is_empty() {
            for (player, client, _) in (&players, &clients, &presences).join() {
                if let Some(bilan) = bilans.remove(&player.uuid().to_string()) {
                    client.send_fallible(ServerGeneral::IcebreakerBilan(bilan));
                }
            }
        }
    }
}
