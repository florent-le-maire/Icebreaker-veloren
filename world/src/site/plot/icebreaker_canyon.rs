//! Icebreaker CY.6: the canyon (« Canyon », jalon CY), placed in the ground by
//! `crate::icebreaker::canyon`. Its middle is at the site's origin; the ground
//! of the site is levelled at the height of the plateau, and the canyon is cut
//! under it: every block of its columns is the one `icebreaker-canyon` gives
//! (what the workshop page shows).

use super::*;
use crate::{
    Land,
    icebreaker::{
        canyon::{self, Lieu, Matiere},
        dungeon::settings::{SleepSettings, sprite_kind},
    },
    site::namegen::NameGen,
};
use common::terrain::{Block, BlockKind, SpriteCfg};
use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use std::sync::Arc;
use tracing::{error, info};
use vek::*;

pub struct IcebreakerCanyon {
    lieu: Arc<Lieu>,
    couleurs: canyon::Couleurs,
}

impl IcebreakerCanyon {
    pub fn lieu(&self) -> &Lieu { &self.lieu }

    /// Where players arrive: the camp on the plateau, at the rim.
    pub fn entrance(&self) -> Vec2<i32> { self.lieu.arrival().xy() }

    /// Icebreaker CY.7: what the mission counts, as in the forest: every
    /// inhabitant, the chief as leader, the chests. No one sleeps, no rounds.
    pub fn mission_targets(&self) -> MissionTargets {
        let lieu = &self.lieu;
        MissionTargets {
            leader: lieu.inhabitants.iter().find(|i| i.chief).map(|i| (i.pos, "chief".to_string())),
            creatures: lieu.inhabitants.iter().map(|i| i.pos).collect(),
            chests: lieu.chests.clone(),
            sleepers: Vec::new(),
            sleep: SleepSettings {
                wake_radius: 0.0,
                wake_radius_sneaking: 0.0,
                alert_radius: 0.0,
                zzz_interval: 1.0e9,
            },
            rondes: Vec::new(),
            ronde: None,
        }
    }

    /// The canyon of `seed` around `origin`. `voulu`: the shape asked for (a
    /// preset of `formes.ron`), `-Profil` of the launcher otherwise.
    fn generate(
        settings: &canyon::Settings,
        land: &Land,
        origin: Vec2<i32>,
        seed: u64,
        voulu: Option<&str>,
    ) -> Result<Self, String> {
        let profil = voulu
            .map(str::to_string)
            .or_else(|| common::icebreaker_contrat::du_lancement().and_then(|contrat| contrat.profil.clone()));
        let base = origin.with_z(land.get_alt_approx(origin) as i32);
        let lieu = canyon::generate(settings, seed, base, profil.as_deref())?;
        // Where to go and look, for who tests it (`/goto`).
        let ici = |p: [i32; 3]| lieu.origine + Vec3::from(p);
        let pont = lieu.canyon.ponts.iter().find(|p| !p.arche).map(|p| ici(p.a));
        let arche = lieu.canyon.ponts.iter().find(|p| p.arche).map(|p| ici(p.a));
        let tunnel = lieu.canyon.tunnels.first().map(|t| ici(t.a));
        let chef = lieu.inhabitants.iter().find(|i| i.chief).map(|i| i.pos);
        let coffre = lieu.chests.first();
        info!(centre = ?lieu.origine, releve = lieu.origine.z - base.z, arrivee = ?lieu.arrival(), ?pont, ?arche, ?tunnel, ?chef, ?coffre, "Icebreaker canyon: {}", lieu.summary);
        Ok(Self {
            lieu: Arc::new(lieu),
            couleurs: settings.couleurs.clone(),
        })
    }
}

impl Structure for IcebreakerCanyon {
    #[cfg(feature = "dyn-lib")]
    #[unsafe(export_name = "as_dyn_structure_icebreaker_canyon")]
    fn as_dyn_outer(&self) -> Option<(&dyn Structure, &'static str)> {
        Some((Self::as_dyn_impl(self), "as_dyn_structure_icebreaker_canyon"))
    }

    fn spawn_rules_inner(&self, spawn_rules: &mut SpawnRules, _land: &Land, _wpos: Vec2<i32>, weight: f32) {
        // A bare plateau, levelled at the height of the grid.
        spawn_rules.trees = false;
        spawn_rules.waypoints = false;
        spawn_rules.prefer_alt(self.lieu.origine.z as f32, weight);
    }

    fn render_inner(&self, _site: &Site, _land: &Land, painter: &Painter) {
        let c = &self.couleurs;
        let bloc = |kind, (r, g, b): (u8, u8, u8)| Block::new(kind, Rgb::new(r, g, b));
        let bounds = self.lieu.bounds();
        // Three blocks of rock under the grid: nothing of Veloren shows under the river.
        const SOUS_SOL: i32 = 3;
        let frame = painter.aabb(Aabb {
            min: bounds.min - Vec3::unit_z() * SOUS_SOL,
            max: bounds.max,
        });

        // The air of the canyon, and of the plateau up to the top of the grid.
        let lieu = Arc::clone(&self.lieu);
        frame.sample(move |pos| lieu.matiere(pos) == Some(Matiere::Air)).clear();

        // Everything else: the rock in its strata, the tops, the water, the bridges.
        let lieu = Arc::clone(&self.lieu);
        let blocs = Arc::clone(&self.lieu);
        let strates: Vec<Block> = c.strates.iter().map(|k| bloc(BlockKind::Rock, *k)).collect();
        let (plateau, sentier, camp, lit, planche, rambarde, eau) = (
            bloc(BlockKind::Earth, c.plateau),
            bloc(BlockKind::Earth, c.sentier),
            bloc(BlockKind::Earth, c.camp),
            bloc(BlockKind::Sand, c.lit),
            bloc(BlockKind::Wood, c.planche),
            bloc(BlockKind::Wood, c.rambarde),
            Block::new(BlockKind::Water, Rgb::zero()),
        );
        frame
            .sample(move |pos| !matches!(lieu.matiere(pos), None | Some(Matiere::Air)))
            .fill(Fill::Sampling(Arc::new(move |pos| {
                Some(match blocs.matiere(pos)? {
                    Matiere::Roche(strate) => *strates.get(usize::from(strate))?,
                    Matiere::Plateau => plateau,
                    Matiere::Sentier => sentier,
                    Matiere::Camp => camp,
                    Matiere::Lit => lit,
                    Matiere::Planche => planche,
                    Matiere::Rambarde => rambarde,
                    Matiere::Eau => eau,
                    Matiere::Air => return None,
                })
            })));

        // Icebreaker CY.7: the inhabitants and the chests, as in the forest.
        // The painter's area includes its far edge, shared with the next
        // chunk: spawn there only once.
        let area = painter.render_aabr();
        let lieu = &self.lieu;
        for (i, inhabitant) in lieu.inhabitants.iter().enumerate() {
            let pos = inhabitant.pos;
            if !area.contains_point(pos.xy()) || pos.x == area.max.x || pos.y == area.max.y {
                continue;
            }
            let mut rng = ChaCha8Rng::seed_from_u64(i as u64);
            let at = pos.as_::<f32>() + Vec3::new(0.5, 0.5, 0.0);
            let mut info = crate::icebreaker::races::entity(&inhabitant.asset, lieu.species.as_deref(), at, &mut rng, &lieu.difficulte);
            if let Some(loot) = &inhabitant.loot {
                info = info.with_loot_drop(common::lottery::LootSpec::LootTable(loot.clone()));
            }
            painter.spawn(info);
        }
        if let Some(chest) = sprite_kind(&lieu.chest) {
            for (i, pos) in lieu.chests.iter().enumerate() {
                if !area.contains_point(pos.xy()) {
                    continue;
                }
                let loot_table = lieu.butin.as_ref().map(|b| b.coffre(lieu.chest_tiers.get(i).copied().unwrap_or(1)).to_string());
                painter.rotated_sprite_with_cfg(*pos, chest, (i % 4) as u8 * 2, SpriteCfg {
                    loot_table,
                    ..SpriteCfg::default()
                });
            }
        }
    }
}

impl Site {
    /// Icebreaker CY.6: the site of a canyon, its middle at `origin`.
    pub fn generate_icebreaker_canyon(land: &Land, rng: &mut impl Rng, origin: Vec2<i32>) -> Self {
        let mut rng = reseed(rng);
        let mut site = Site {
            origin,
            name: Some(format!("{} (canyon Icebreaker)", NameGen::location(&mut rng).generate())),
            kind: Some(SiteKind::IcebreakerCanyon),
            ..Site::default()
        };
        let plot = canyon::Settings::load()
            .and_then(|settings| Ok((IcebreakerCanyon::generate(&settings, land, origin, u64::from(rng.random::<u32>()), None)?, settings)));
        let (plot, settings) = match plot {
            Ok(plot) => plot,
            Err(e) => {
                error!(?e, "Icebreaker canyon not generated");
                return site;
            },
        };
        // The site covers the area kept for the canyon, so that one drawn
        // again in its place is drawn whole.
        let half = TerrainChunkSize::RECT_SIZE.map(|e| e as i32) * settings.emprise;
        let tile_size = TILE_SIZE as i32;
        let aabr = Aabr {
            min: (-half).map(|e| e.div_euclid(tile_size)) - 1,
            max: half.map(|e| e.div_euclid(tile_size)) + 2,
        };
        let plot = site.create_plot(Plot {
            kind: PlotKind::IcebreakerCanyon(Remplacable::new(plot)),
            root_tile: aabr.center(),
            tiles: aabr_tiles(aabr).collect(),
        });
        site.blit_aabr(aabr, Tile {
            kind: TileKind::Building,
            plot: Some(plot),
            hard_alt: None,
        });
        site
    }
}

impl Remplacable<IcebreakerCanyon> {
    /// Draws in its place a new canyon of `seed`, around the same `origin`.
    /// `profil`: the shape asked for.
    /// Icebreaker DF: `difficulte`, the one of the expedition (none: as the launcher says, or the default one).
    pub fn regenerate(
        &self,
        land: &Land,
        origin: Vec2<i32>,
        seed: u64,
        profil: Option<&str>,
        difficulte: Option<u8>,
        espece: Option<&str>,
    ) -> Result<bool, String> {
        let mut settings = canyon::Settings::load()?;
        if difficulte.is_some() {
            settings.difficulte = common::icebreaker_difficulte::niveau(difficulte);
        }
        // Icebreaker ZO.3 : l'espèce de la zone, à la place du tirage parmi les six.
        if let Some(espece) = espece {
            settings.especes = vec![espece.to_string()];
        }
        self.replace(IcebreakerCanyon::generate(&settings, land, origin, seed, profil)?);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Icebreaker ZO.3 (design/zones.md, « Les zones ») : le canyon de la zone est peuplé de l'espèce de la zone
    /// (les orcs) ; sans zone, l'espèce reste tirée par la graine.
    #[test]
    fn the_canyon_of_a_zone_has_its_species() {
        let settings = canyon::Settings::load().unwrap();
        let land = Land::empty();
        let origin = Vec2::broadcast(64 * 32);
        let slot = Remplacable::new(IcebreakerCanyon::generate(&settings, &land, origin, 0, Some("ravin")).unwrap());
        for seed in 0..4 {
            assert!(slot.regenerate(&land, origin, seed, Some("ravin"), None, Some("orc")).unwrap());
            assert_eq!(slot.get().lieu().species.as_deref(), Some("orc"));
        }
        let tirees: std::collections::HashSet<_> = (0..12)
            .map(|seed| {
                slot.regenerate(&land, origin, seed, Some("ravin"), None, None).unwrap();
                slot.get().lieu().species.clone()
            })
            .collect();
        assert!(tirees.len() > 1, "sans zone, la graine tire l'espèce");
    }

    /// A canyon drawn again in its place is another one, of the shape asked
    /// for, and the mission is the chief of the new one.
    #[test]
    fn a_canyon_drawn_again_is_new() {
        let settings = canyon::Settings::load().unwrap();
        let land = Land::empty();
        let origin = Vec2::broadcast(64 * 32);
        let slot = Remplacable::new(IcebreakerCanyon::generate(&settings, &land, origin, 0, Some("ravin")).unwrap());
        let first = slot.get().lieu().summary.clone();
        for preset in settings.formes.as_ref().unwrap().profils.keys() {
            assert!(slot.regenerate(&land, origin, 400, Some(preset), Some(5), None).unwrap());
            let now = slot.get();
            assert_eq!(&now.lieu().profil, preset);
            assert_eq!(now.lieu().difficulte.numero, 5);
            assert_eq!(now.lieu().origine.xy(), origin);
            assert_ne!(now.lieu().summary, first);
            assert_eq!(now.entrance(), now.lieu().arrival().xy());
            let targets = now.mission_targets();
            let chef = now.lieu().inhabitants.iter().find(|i| i.chief).unwrap();
            assert_eq!(targets.leader, Some((chef.pos, "chief".to_string())));
            assert_eq!(targets.creatures.len(), now.lieu().inhabitants.len());
            assert_eq!(targets.chests, now.lieu().chests);
        }
    }
}
