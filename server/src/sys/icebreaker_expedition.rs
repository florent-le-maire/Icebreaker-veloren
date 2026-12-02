use crate::{
    client::Client,
    icebreaker_expedition::{self, IcebreakerExpedition},
    icebreaker_return::Arrival,
    icebreaker_slots::IcebreakerSlots,
};
use common::{
    comp::{ChatType, Content, DisconnectReason, Inventory, Player, Pos},
    event::{ClientDisconnectEvent, EventBus, TeleportToPositionEvent},
    resources::Time,
    uid::IdMaps,
};
use common_ecs::{Job, Origin, Phase, System};
use common_net::msg::ServerGeneral;
use specs::{Join, Read, ReadExpect, ReadStorage, Write, WriteStorage};
use vek::*;

/// Icebreaker: the expedition being prepared at the « Départ » house (V.9).
/// Its members who disconnect or leave the village (into a dungeon slot) leave
/// it; every second, it is shown to the players of the village (V.11); once
/// everyone was ready for `DEPARTURE_DELAY`, they all go to its destination:
/// in the campaign (decision 0016), teleported to a free dungeon slot of this
/// server; otherwise, to the server of the place (V.8).
#[derive(Default)]
pub struct Sys;
impl<'a> System<'a> for Sys {
    type SystemData = (
        Read<'a, Time>,
        Read<'a, IdMaps>,
        Write<'a, IcebreakerExpedition>,
        Read<'a, IcebreakerSlots>,
        ReadExpect<'a, EventBus<ClientDisconnectEvent>>,
        ReadExpect<'a, EventBus<TeleportToPositionEvent>>,
        ReadStorage<'a, Pos>,
        ReadStorage<'a, Player>,
        ReadStorage<'a, Client>,
        WriteStorage<'a, Inventory>,
        WriteStorage<'a, Arrival>,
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
        (
            time,
            id_maps,
            mut expedition,
            slots,
            disconnects,
            teleports,
            positions,
            players,
            clients,
            mut inventories,
            mut arrivals,
            mut instances,
            uids,
            presences,
        ): Self::SystemData,
    ) {
        if expedition.leader_pos().is_none() {
            return;
        }
        let campaign = !slots.0.is_empty();
        let player_positions = (&players, &positions)
            .join()
            .map(|(_, pos)| pos.0.xy())
            .collect::<Vec<_>>();
        let free_slot = |lieu: &icebreaker_expedition::Lieu| {
            lieu.site()
                .and_then(|site| slots.free(site, &player_positions))
                .cloned()
        };
        let (departure, announce) = icebreaker_expedition::tick(
            time.0,
            |uid| {
                id_maps
                    .uid_entity(uid)
                    .and_then(|entity| positions.get(entity))
                    .is_some_and(|pos| slots.at(pos.0.xy()).is_none())
            },
            |lieu| !campaign || free_slot(lieu).is_some(),
        );
        let tell_all = |line: String| {
            for client in (&clients).join() {
                client.send_fallible(ServerGeneral::server_msg(
                    ChatType::Meta,
                    Content::Plain(line.clone()),
                ));
            }
        };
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
            for (client, pos) in (&clients, &positions).join() {
                // Nothing for those away in a dungeon slot.
                let shown = resume.clone().filter(|_| slots.at(pos.0.xy()).is_none());
                client.send_fallible(ServerGeneral::IcebreakerExpedition(shown));
            }
        }

        // Where a party arrives, side by side; what they carry now is what
        // `/rentrer` will count from. Icebreaker U.11: told the shape and
        // the seed of their cave.
        let mut arriver = |arrival: Vec3<f32>, members: Vec<specs::Entity>, grotte: Option<(&'static str, String, u64, u8)>| {
            for (i, entity) in members.into_iter().enumerate() {
                let offset = Vec3::new((i % 4) as f32 * 2.0, (i / 4) as f32 * 2.0, 0.0);
                teleports.emit_now(TeleportToPositionEvent {
                    entity,
                    position: arrival + offset,
                });
                if let Some(mut inventory) = inventories.get_mut(entity) {
                    // Icebreaker : une balise lumineuse pour le donjon (jalon J).
                    crate::icebreaker_balise::donner_si_absente(&mut inventory);
                    // Icebreaker CA : et la carte de l'expédition.
                    crate::icebreaker_carte::donner_si_absente(&mut inventory);
                    let _ = arrivals.insert(entity, Arrival::of(&inventory));
                }
                if let (Some((lieu, profil, seed, difficulte)), Some(client)) = (&grotte, clients.get(entity)) {
                    client.send_fallible(ServerGeneral::server_msg(
                        ChatType::Meta,
                        Content::Plain(icebreaker_expedition::annonce_forme(lieu, profil, *seed, *difficulte)),
                    ));
                }
            }
        };
        // Icebreaker U.11: the cave of the party that left was dug again
        // (`sys::icebreaker_slots`): it arrives there.
        if expedition.partance.as_ref().is_some_and(|partance| partance.refait)
            && let Some(partance) = expedition.partance.take()
            && let Some(slot) = slots.0.iter().find(|slot| slot.site == partance.site)
        {
            if let Some((lieu, profil, seed, difficulte)) = &partance.grotte {
                tracing::info!(lieu, profil, seed, difficulte, "Icebreaker: the party arrives in its cave or dungeon");
            }
            // Icebreaker ZO.4: the expedition of its zone begins.
            if let Some(etat) = crate::icebreaker_zones::zones().as_mut() {
                let difficulte = partance.difficulte.unwrap_or(1);
                etat.commencer(&common::icebreaker_zones::IcebreakerZones::actuel(), slot.site, &partance.lieu, difficulte);
            }
            let members = partance.members.into_iter().filter(|entity| positions.contains(*entity)).collect();
            arriver(slot.arrival, members, partance.grotte);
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
                client.send_fallible(ServerGeneral::server_msg(
                    ChatType::Meta,
                    Content::Plain("L'expédition n'a pas pu partir : son lieu n'a pas démarré. Réessayez.".to_string()),
                ));
            }
        }

        let Some((lieu, members, profil, difficulte)) = departure else {
            return;
        };
        let members = members
            .into_iter()
            .filter_map(|uid| id_maps.uid_entity(uid))
            .collect::<Vec<_>>();

        // The campaign: teleported to the slot.
        if campaign {
            let Some(slot) = free_slot(&lieu) else {
                return;
            };
            // Icebreaker U.11: a cave is first dug again, of the shape the
            // party chose; it arrives once this is done (next tick).
            // Icebreaker F.33: a generated dungeon too.
            if lieu.site().and_then(icebreaker_expedition::FormeLieu::of_site).is_some() {
                expedition.partance = Some(icebreaker_expedition::Partance {
                    site: slot.site,
                    members,
                    profil,
                    difficulte: Some(difficulte),
                    // Icebreaker ZO.3: the species of the zone of this place.
                    espece: common::icebreaker_zones::IcebreakerZones::actuel().espece_du_lieu(&lieu.nom).map(String::from),
                    lieu: lieu.nom.clone(),
                    refait: false,
                    grotte: None,
                });
            } else {
                arriver(slot.arrival, members, None);
            }
            return;
        }

        // Icebreaker IN.4 (decision 0025): an instance of expedition is started for the party, from its
        // contract; the party travels there once it answers (see above).
        if let Some(site) = lieu.site().filter(|site| icebreaker_expedition::FormeLieu::of_site(site).is_some()) {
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
            let uids = members.iter().filter_map(|entity| uids.get(*entity).copied()).collect();
            match instances.partir(&contrat, uids) {
                Ok(instance) => tracing::info!(
                    id = instance.id,
                    port = instance.port,
                    lieu = %lieu.nom,
                    graine = contrat.graine,
                    "Icebreaker: the party waits for its instance"
                ),
                Err(err) => tell_all(err),
            }
            return;
        }

        // A village run alone, to a place without a contract: to the server of the place.
        if let Err(err) = icebreaker_expedition::ensure_running(&lieu) {
            tell_all(err);
            return;
        }
        for entity in members {
            if let Some(client) = clients.get(entity) {
                client.send_fallible(ServerGeneral::IcebreakerTravel(lieu.port));
            }
            // Saves the character before it arrives there.
            disconnects.emit_now(ClientDisconnectEvent(entity, DisconnectReason::Kicked));
        }
    }
}
