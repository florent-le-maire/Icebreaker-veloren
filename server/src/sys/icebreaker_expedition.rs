use crate::{
    client::Client,
    icebreaker_expedition::{self, IcebreakerExpedition},
};
use common::{
    comp::{ChatType, Content, Player, Pos},
    resources::Time,
    uid::IdMaps,
};
use common_ecs::{Job, Origin, Phase, System};
use common_net::msg::ServerGeneral;
use specs::{Join, Read, ReadStorage, Write};

/// Icebreaker: the expedition being prepared at the « Départ » house (V.9).
/// Its members who disconnect leave it; every second, it is shown to the
/// players of the village (V.11); once everyone was ready for
/// `DEPARTURE_DELAY`, the village starts an instance of expedition from the
/// contract of the party (decision 0025, `icebreaker_instances`), and each
/// member travels to it once it answers (V.8).
#[derive(Default)]
pub struct Sys;
impl<'a> System<'a> for Sys {
    type SystemData = (
        Read<'a, Time>,
        Read<'a, IdMaps>,
        Write<'a, IcebreakerExpedition>,
        ReadStorage<'a, Pos>,
        ReadStorage<'a, Player>,
        ReadStorage<'a, Client>,
        // Icebreaker IN.4: the instances of expedition, and who is who for their contracts.
        Write<'a, crate::icebreaker_instances::IcebreakerInstances>,
        ReadStorage<'a, common::uid::Uid>,
        ReadStorage<'a, common::comp::Presence>,
    );

    const NAME: &'static str = "icebreaker_expedition";
    const ORIGIN: Origin = Origin::Server;
    const PHASE: Phase = Phase::Create;

    fn run(
        _job: &mut Job<Self>,
        (time, id_maps, mut expedition, positions, players, clients, mut instances, uids, presences): Self::SystemData,
    ) {
        if expedition.leader_pos().is_none() {
            return;
        }
        let (departure, announce) = icebreaker_expedition::tick(
            time.0,
            |uid| id_maps.uid_entity(uid).is_some_and(|entity| positions.contains(entity)),
            // Each expedition has an instance of its own: there is always room.
            |_| true,
        );
        let tell = |client: &Client, line: String| {
            client.send_fallible(ServerGeneral::server_msg(ChatType::Meta, Content::Plain(line)));
        };
        let tell_all = |line: String| (&clients).join().for_each(|client| tell(client, line.clone()));
        announce.into_iter().for_each(tell_all);

        // Icebreaker : l'expédition, montrée aux joueurs du village (jalon N). Elle part quand
        // elle change (inscrits, prêts, destination, décompte lancé ou arrêté), et chaque seconde
        // tant qu'elle existe, pour ceux qui arrivent ; le client fait le décompte.
        let resume = icebreaker_expedition::resume(time.0);
        let sans_decompte = |expedition: &Option<common::icebreaker_panneau::Expedition>| {
            expedition.as_ref().map(|expedition| {
                (
                    expedition.destination.clone(),
                    expedition.membres.clone(),
                    expedition.depart_dans.is_some(),
                )
            })
        };
        let change = sans_decompte(&expedition.montree) != sans_decompte(&resume);
        if change || (resume.is_some() && time.0 - expedition.last_shown >= 1.0) {
            expedition.last_shown = time.0;
            expedition.montree = resume.clone();
            for client in (&clients).join() {
                client.send_fallible(ServerGeneral::IcebreakerExpedition(resume.clone()));
            }
        }

        // Icebreaker ZO.4: what the end of an expedition brought its zone.
        let annonces = crate::icebreaker_zones::zones().as_mut().map(|etat| etat.annonces()).unwrap_or_default();
        annonces.into_iter().for_each(tell_all);

        // Icebreaker IN.4 (decision 0025): the instance of a party answers: each of its members still here
        // travels to its port (V.8). The client leaves by itself on this message, which saves its character;
        // disconnecting it here would close its connection before the message is sent.
        for (instance, membres) in instances.departs_prets() {
            for entity in membres.into_iter().filter_map(|uid| id_maps.uid_entity(uid)) {
                if let Some(client) = clients.get(entity) {
                    // Icebreaker IN.5: its character is in transit until its save is written here.
                    crate::icebreaker_resultats::partir(presences.get(entity).and_then(|presence| match presence.kind {
                        common::comp::PresenceKind::Character(id) => Some(id),
                        _ => None,
                    }));
                    client.send_fallible(ServerGeneral::IcebreakerTravel(instance.port));
                }
            }
        }
        for membres in instances.departs_rates() {
            for client in membres.into_iter().filter_map(|uid| id_maps.uid_entity(uid)).filter_map(|e| clients.get(e)) {
                tell(client, "L'expédition n'a pas pu partir : son lieu n'a pas démarré. Réessayez.".to_string());
            }
        }

        let Some((lieu, members, profil, difficulte)) = departure else {
            return;
        };
        let members = members
            .into_iter()
            .filter_map(|uid| id_maps.uid_entity(uid))
            .collect::<Vec<_>>();

        // An instance of expedition is started for the party, from its contract; the party travels there once
        // it answers (see above).
        let Some((site, forme)) = lieu
            .site()
            .and_then(|site| Some((site, icebreaker_expedition::FormeLieu::of_site(site)?)))
        else {
            tell_all(format!("{} ne se joue pas encore en expédition.", lieu.nom));
            return;
        };
        let groupe = members
            .iter()
            .filter_map(|entity| players.get(*entity).map(|player| player.alias.clone()))
            .collect();
        let contrat = crate::icebreaker_instances::contrat_du_depart(
            site,
            // A seed short enough to be read and typed in the workshop (U.11).
            u64::from(rand::random::<u32>()),
            profil,
            difficulte,
            common::icebreaker_zones::IcebreakerZones::actuel()
                .zones
                .iter()
                .find(|zone| zone.lieu.as_deref() == Some(lieu.nom.as_str())),
            groupe,
            instances.port_village(),
        );
        let membres = members.iter().filter_map(|entity| uids.get(*entity).copied()).collect();
        match instances.partir(&contrat, membres) {
            Ok(instance) => {
                tracing::info!(
                    id = instance.id,
                    port = instance.port,
                    lieu = %lieu.nom,
                    graine = contrat.graine,
                    "Icebreaker: the party waits for its instance"
                );
                // Icebreaker U.11: the same preset and seed in the workshop show the shape of their place.
                let annonce = icebreaker_expedition::annonce_forme(
                    forme.nom(),
                    contrat.profil.as_deref().unwrap_or(icebreaker_expedition::HASARD),
                    contrat.graine,
                    difficulte,
                );
                for client in members.iter().filter_map(|entity| clients.get(*entity)) {
                    tell(client, annonce.clone());
                }
            },
            Err(err) => tell_all(err),
        }
    }
}
