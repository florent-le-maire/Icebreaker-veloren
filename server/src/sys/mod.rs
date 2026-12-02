pub mod agent;
pub mod chunk_send;
pub mod chunk_serialize;
pub mod entity_sync;
pub mod icebreaker_armes;
pub mod icebreaker_balise;
pub mod icebreaker_carte;
pub mod icebreaker_charrette;
pub mod icebreaker_clock;
pub mod icebreaker_entrainement;
pub mod icebreaker_expedition;
pub mod icebreaker_focus;
pub mod icebreaker_ia_monde;
// Icebreaker O : réapparition au lieu d'entraînement.
pub mod icebreaker_arene;
pub mod icebreaker_mort;
pub mod icebreaker_pluie;
pub mod icebreaker_portail;
pub mod icebreaker_panneaux;
pub mod icebreaker_rondes;
pub mod icebreaker_sleep;
pub mod icebreaker_slots;
pub mod icebreaker_village;
pub mod icebreaker_zone;
pub mod invite_timeout;
pub mod item;
pub mod loot;
pub mod metrics;
pub mod msg;
pub mod object;
pub mod persistence;
pub mod pets;
pub mod sentinel;
pub mod server_info;
pub mod subscription;
pub mod teleporter;
pub mod terrain;
pub mod terrain_sync;
pub mod waypoint;
pub mod wiring;

use common_ecs::{System, dispatch, run_now};
use common_systems::{character_behavior, melee, phys, projectile};
use specs::DispatcherBuilder;
use std::{
    marker::PhantomData,
    time::{Duration, Instant},
};

pub type PersistenceScheduler = SysScheduler<persistence::Sys>;

pub fn add_server_systems(dispatch_builder: &mut DispatcherBuilder) {
    dispatch::<melee::Sys>(dispatch_builder, &[&projectile::Sys::sys_name()]);
    //Note: server should not depend on interpolation system
    dispatch::<agent::Sys>(dispatch_builder, &[]);
    dispatch::<terrain::Sys>(dispatch_builder, &[&msg::terrain::Sys::sys_name()]);
    dispatch::<waypoint::Sys>(dispatch_builder, &[]);
    dispatch::<icebreaker_zone::Sys>(dispatch_builder, &[]);
    dispatch::<icebreaker_clock::Sys>(dispatch_builder, &[]);
    // Icebreaker IN.3: the instances of expedition.
    dispatch::<crate::icebreaker_instances::Sys>(dispatch_builder, &[]);
    // Icebreaker IN.5: what the instances give back to the village.
    dispatch::<crate::icebreaker_resultats::Sys>(dispatch_builder, &[]);
    dispatch::<icebreaker_charrette::Sys>(dispatch_builder, &[]);
    dispatch::<icebreaker_armes::Sys>(dispatch_builder, &[]);
    dispatch::<icebreaker_expedition::Sys>(dispatch_builder, &[]);
    dispatch::<icebreaker_slots::Sys>(dispatch_builder, &[]);
    dispatch::<icebreaker_village::Sys>(dispatch_builder, &[]);
    dispatch::<icebreaker_entrainement::Sys>(dispatch_builder, &[]);
    dispatch::<icebreaker_mort::Sys>(dispatch_builder, &[]);
    // Icebreaker : pluies de projectiles sur une zone (A.23).
    dispatch::<icebreaker_pluie::Sys>(dispatch_builder, &[]);
    // Icebreaker : traverser le portail allumé (T.10).
    dispatch::<icebreaker_portail::Sys>(dispatch_builder, &[]);
    dispatch::<icebreaker_arene::Sys>(dispatch_builder, &[]);
    dispatch::<icebreaker_balise::Sys>(dispatch_builder, &[]);
    dispatch::<icebreaker_panneaux::Sys>(dispatch_builder, &[]);
    // Icebreaker CA : les objectifs du lieu, pour la carte de l'expédition.
    dispatch::<icebreaker_carte::Sys>(dispatch_builder, &[]);
    // Icebreaker Y.3: the rounds of a race.
    dispatch::<icebreaker_rondes::Sys>(dispatch_builder, &[]);
    // Icebreaker Y.9: who aims at whom, for the enemies to spread.
    dispatch::<icebreaker_focus::Sys>(dispatch_builder, &[]);
    // Icebreaker IA: the noises our enemies hear.
    dispatch::<icebreaker_ia_monde::Sys>(dispatch_builder, &[]);
    // Icebreaker: after the movements, so that sleepers keep lying.
    dispatch::<icebreaker_sleep::Sys>(dispatch_builder, &[
        &phys::Sys::sys_name(),
        &character_behavior::Sys::sys_name(),
    ]);
    dispatch::<teleporter::Sys>(dispatch_builder, &[]);
    dispatch::<invite_timeout::Sys>(dispatch_builder, &[]);
    dispatch::<persistence::Sys>(dispatch_builder, &[]);
    dispatch::<object::Sys>(dispatch_builder, &[]);
    dispatch::<wiring::Sys>(dispatch_builder, &[]);
    // no dependency, as we only work once per sec anyway.
    dispatch::<chunk_serialize::Sys>(dispatch_builder, &[]);
    // don't depend on chunk_serialize, as we assume everything is done in a SlowJow
    dispatch::<chunk_send::Sys>(dispatch_builder, &[]);
    dispatch::<item::Sys>(dispatch_builder, &[]);
    dispatch::<server_info::Sys>(dispatch_builder, &[]);
}

pub fn run_sync_systems(ecs: &mut specs::World) {
    // Setup for entity sync
    // If I'm not mistaken, these two could be ran in parallel
    run_now::<sentinel::Sys>(ecs);
    run_now::<subscription::Sys>(ecs);

    // Sync
    run_now::<terrain_sync::Sys>(ecs);
    run_now::<entity_sync::Sys>(ecs);
}

/// Used to schedule systems to run at an interval
pub struct SysScheduler<S> {
    interval: Duration,
    last_run: Instant,
    _phantom: PhantomData<S>,
}

impl<S> SysScheduler<S> {
    pub fn every(interval: Duration) -> Self {
        Self {
            interval,
            last_run: Instant::now(),
            _phantom: PhantomData,
        }
    }

    pub fn should_run(&mut self) -> bool {
        if self.last_run.elapsed() > self.interval {
            self.last_run = Instant::now();

            true
        } else {
            false
        }
    }
}

impl<S> Default for SysScheduler<S> {
    fn default() -> Self {
        Self {
            interval: Duration::from_secs(30),
            last_run: Instant::now(),
            _phantom: PhantomData,
        }
    }
}
