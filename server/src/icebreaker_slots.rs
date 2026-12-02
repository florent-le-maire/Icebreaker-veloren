//! Icebreaker: the place of an instance of expedition (decision 0025). An expedition plays in a server of its
//! own, started by the village from its contract (`icebreaker_instances`); this server holds one « slot »: the
//! site of its place, with its closed zone and where the party arrives. What depends on being in the place of an
//! expedition (death for good, the party that perished, the mission, the summary) asks `IcebreakerSlots::at`.
//! (Until the jalon IN, the campaign was one world with several such slots, decision 0016.)

use common::{store::Id, terrain::TerrainChunkSize};
use tracing::info;
use vek::*;
use world::{IndexRef, World, site::Site};

/// A dungeon slot.
#[derive(Clone, Debug)]
pub struct Slot {
    /// Its site name (`icebreaker.ps1 -Site`), e.g. `Gnarling`.
    pub name: String,
    pub site: Id<Site>,
    /// Center and radius of the site (world coordinates).
    pub center: Vec2<f32>,
    pub radius: f32,
    /// Radius of its closed zone: an expedition is there while one of its
    /// players is within it.
    pub zone_radius: f32,
    /// Where the expedition arrives.
    pub arrival: Vec3<f32>,
}

/// The place of this instance of expedition (none in a village or a place run alone).
#[derive(Default)]
pub struct IcebreakerSlots(pub Vec<Slot>);

impl Slot {
    /// Whether `pos` is within its zone.
    pub fn holds(&self, pos: Vec2<f32>) -> bool {
        pos.distance_squared(self.center) <= self.zone_radius.powi(2)
    }
}

/// Where players arrive at a dungeon site: out of the entrance tunnel of a
/// dungeon of our generator, or just outside the site, on the side facing the
/// map center.
pub fn arrival(site: &Site, map_center: Vec2<i32>) -> Vec2<i32> {
    world::icebreaker::dungeon_entrance(site).unwrap_or_else(|| {
        const MARGIN: f32 = 24.0;
        let toward_center = (map_center - site.origin)
            .as_::<f32>()
            .try_normalized()
            .unwrap_or(Vec2::unit_y());
        site.origin + (toward_center * (site.radius() + MARGIN)).as_::<i32>()
    })
}

/// Where players stand when they arrive at a dungeon site. Icebreaker U.8:
/// the cave has no mouth, one arrives in its safe room, under the ground.
pub fn arrival_pos(world: &World, index: IndexRef, site: &Site, map_center: Vec2<i32>) -> Vec3<f32> {
    match world::icebreaker::dungeon_arrival_under(site) {
        Some(pos) => world.find_accessible_pos_above(index, pos.xy(), pos.z - 1),
        None => world.find_accessible_pos(index, arrival(site, map_center), false),
    }
}

impl IcebreakerSlots {
    /// The slot of this server: the site of the place of its contract, if it is an instance of expedition.
    pub fn new(world: &World, index: IndexRef, zone_margin: f32) -> Self {
        let center_chunk = world.sim().map_size_lg().chunks().map(i32::from) / 2;
        let map_center = TerrainChunkSize::center_wpos(center_chunk);
        let names = common::icebreaker_contrat::d_expedition().map(|contrat| contrat.lieu.clone());
        let slots = names
            .into_iter()
            .filter_map(|name| Some((world::icebreaker::site_kind(&name)?, name)))
            .flat_map(|(kind, name)| {
                world
                    .civs()
                    .sites()
                    .filter(move |site| site.kind == kind)
                    .filter_map(|site| site.site_tmp)
                    .map(move |site| (name.clone(), site))
            })
            .map(|(name, id)| {
                let site = &index.sites[id];
                let arrival = arrival_pos(world, index, site, map_center);
                let slot = Slot {
                    name,
                    site: id,
                    center: site.origin.as_(),
                    radius: site.radius(),
                    zone_radius: site.radius() + zone_margin,
                    arrival,
                };
                info!(?slot.name, ?slot.center, ?slot.arrival, "Icebreaker dungeon slot");
                slot
            })
            .collect();
        Self(slots)
    }
}

impl IcebreakerSlots {
    /// The slot holding `pos`, if any.
    pub fn at(&self, pos: Vec2<f32>) -> Option<&Slot> { self.0.iter().find(|slot| slot.holds(pos)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_is_in_the_slot_whose_zone_holds_it() {
        let slot = |name: &str, x: f32| Slot {
            name: name.to_string(),
            site: Id::new(0),
            center: Vec2::new(x, 0.0),
            radius: 50.0,
            zone_radius: 100.0,
            arrival: Vec3::new(x, 60.0, 0.0),
        };
        let slots = IcebreakerSlots(vec![
            slot("Gnarling", 0.0),
            slot("Gnarling", 1000.0),
            slot("Genere", 2000.0),
        ]);
        assert_eq!(slots.at(Vec2::new(2050.0, 0.0)).map(|s| s.name.as_str()), Some("Genere"));
        assert!(slots.at(Vec2::new(500.0, 0.0)).is_none());
    }
}
