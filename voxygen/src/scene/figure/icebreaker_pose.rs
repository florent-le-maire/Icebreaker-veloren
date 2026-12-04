//! Icebreaker : la pose d'un humanoïde, image par image (jalon AN,
//! docs/icebreaker/PLAN-ANIMATIONS.md).
//!
//! Ce bloc vivait dans `FigureMgr::maintain_entity` (bras `Body::Humanoid`). Il
//! en a été déplacé tel quel pour que l'atelier des animations (crate
//! `icebreaker-animations`) joue exactement ce que le jeu joue : même choix
//! d'animation selon le `CharacterState`, mêmes paramètres, même lissage d'une
//! image à l'autre. Le jeu remplit `ContextePose` depuis l'ECS ; l'atelier
//! depuis son banc d'essai. Ne rien recopier ailleurs.

use super::FigureState;
use anim::{
    Animation,
    character::{CharacterSkeleton, SkeletonAttr},
};
use common::{
    comp::{
        self, Body, CharacterActivity, CharacterState, Inventory, Last, LightEmitter, PhysicsState,
        PoiseState,
        inventory::slot::EquipSlot,
        item::{Hands, ItemKind, ToolKind, armor::ArmorKind, tool::AbilitySpec},
        slot::ArmorSlot,
    },
    interaction::InteractionKind,
    link::Is,
    mounting::{Rider, VolumeRider},
    states::{equipping, idle, interact, utils::StageSection, wielding},
    terrain::SpriteKind,
    uid::Uid,
    util::{Dir, div::checked_div},
};
use std::borrow::Cow;
use vek::*;

/// Ce que le choix de la pose lit du monde, pour une image.
pub struct ContextePose<'a> {
    pub character: &'a CharacterState,
    pub character_activity: Option<&'a CharacterActivity>,
    pub last_character: &'a Last<CharacterState>,
    pub inventory: Option<&'a Inventory>,
    pub physics: &'a PhysicsState,
    pub is_rider: Option<&'a Is<Rider>>,
    pub is_volume_rider: Option<&'a Is<VolumeRider>>,
    /// Échelle du corps (`Scale`, 1 par défaut).
    pub scale: f32,
    /// Vitesse par rapport au sol, divisée par l'échelle.
    pub rel_vel: Vec3<f32>,
    pub ori: Quaternion<f32>,
    pub look_dir: Dir,
    pub move_dir: Vec2<f32>,
    pub wall_dir: Option<Vec3<f32>>,
    pub pos: (Vec3<f32>,),
    /// Temps du monde, en secondes.
    pub time: f32,
    /// Part du chemin vers la pose cible faite à cette image : `(15 *
    /// dt).min(1)`.
    pub dt_lerp: f32,
    pub outils: &'a OutilsEnMain<'a>,
    pub ability_id: Option<&'a str>,
    pub holding_lantern: bool,
    pub back_carry_offset: f32,
    /// Position d'une autre entité (cible d'une interaction).
    pub position_entite: &'a dyn Fn(Uid) -> Option<Vec3<f32>>,
}

/// Ce que la pose garde d'une image à la suivante (dans le jeu : le
/// `FigureState` de l'entité).
#[derive(Clone)]
pub struct EtatPose {
    pub skeleton: CharacterSkeleton,
    pub state_time: f32,
    pub last_ori: Quaternion<f32>,
    pub avg_vel: Vec3<f32>,
    pub acc_vel: f32,
    pub squash: f32,
}

impl EtatPose {
    /// La pose de repos d'un personnage qui vient d'apparaître (comme
    /// `FigureState::new`).
    pub fn repos(holding_lantern: bool, back_carry_offset: f32) -> Self {
        Self {
            skeleton: CharacterSkeleton::new(holding_lantern, back_carry_offset, 1.0),
            state_time: 0.0,
            last_ori: Quaternion::identity(),
            avg_vel: Vec3::zero(),
            acc_vel: 0.0,
            squash: 1.0,
        }
    }

    pub(super) fn lire(state: &FigureState<CharacterSkeleton>) -> Self {
        Self {
            skeleton: state.skeleton.clone(),
            state_time: state.state_time,
            last_ori: state.last_ori,
            avg_vel: state.avg_vel,
            acc_vel: state.acc_vel,
            squash: state.squash,
        }
    }

    /// Ce que le pas d'image change : le squelette et le temps d'état.
    pub(super) fn ecrire(self, state: &mut FigureState<CharacterSkeleton>) {
        state.skeleton = self.skeleton;
        state.state_time = self.state_time;
    }

    /// La tenue de fin d'image de `FigureState::update` hors rendu :
    /// orientation lissée et temps d'état avancé (le jeu le fait dans
    /// `update`, l'atelier l'appelle après `pas_humanoide`).
    pub fn finir_image(
        &mut self,
        ori: Quaternion<f32>,
        dt: f32,
        state_animation_rate: f32,
        scale: f32,
    ) {
        self.last_ori = Lerp::lerp(self.last_ori, ori, 15.0 * dt).normalized();
        self.state_time += avance_temps(dt, state_animation_rate, scale);
    }
}

/// Icebreaker : la vitesse moyenne lissée (`avg_vel`) et la phase de pas
/// (`acc_vel`), déplacées telles quelles de la fin de `FigureState::update`
/// (tous les corps, pas seulement l'humanoïde) pour que le jeu et l'atelier
/// des animations les calculent par le même code. `derniere_pos` est la
/// position de l'image d'avant.
#[allow(clippy::too_many_arguments)]
pub fn suivre_vitesse(
    avg_vel: &mut Vec3<f32>,
    acc_vel: &mut f32,
    pos: Vec3<f32>,
    derniere_pos: Option<Vec3<f32>>,
    dt: f32,
    ground_vel: Vec3<f32>,
    scale: f32,
    body: Option<&Body>,
    ori: Quaternion<f32>,
) {
    let smoothing = 0.1f32.powf(dt);
    if let Some(last_pos) = derniere_pos {
        *avg_vel = smoothing * *avg_vel + (1.0 - smoothing) * (pos - last_pos) / dt;
    }

    // Can potentially overflow
    if avg_vel.magnitude_squared() != 0.0 {
        let rate = match body {
            // Vehicle wheels can turn backwards, and don't turn if movement is lateral to the
            // orientation
            Some(Body::Ship(ship)) if ship.has_wheels() => {
                (*avg_vel - ground_vel).dot(ori * Vec3::unit_y())
            },
            // Humanoid foot cycles are non-linear with velocity and act more like a pendulum:
            // they tend to reduce stride amplitude instead of frequency
            Some(Body::Humanoid(_)) => (*avg_vel - ground_vel).magnitude().powf(0.65) * 2.95,
            _ => (*avg_vel - ground_vel).magnitude(),
        };
        *acc_vel += rate * dt / scale;
    } else {
        *acc_vel = 0.0;
    }
}

/// Icebreaker : le carré de la vitesse (relative au sol) au-dessus duquel le
/// choix de pose considère le personnage en mouvement (course au lieu
/// d'arrêt), nommé pour que l'atelier des animations le lise au lieu de le
/// recopier.
pub const SEUIL_MOUVEMENT_CARRE: f32 = 0.1;

/// De combien le temps d'état avance à une image (`FigureState::update`).
pub fn avance_temps(dt: f32, state_animation_rate: f32, scale: f32) -> f32 {
    dt * state_animation_rate / scale
}

/// Les armes tenues, comme les lit le choix de la pose.
#[derive(Clone, Default)]
pub struct OutilsEnMain<'a> {
    pub active_tool_kind: Option<ToolKind>,
    pub active_tool_hand: Option<Hands>,
    pub active_tool_spec: Option<Cow<'a, AbilitySpec>>,
    pub second_tool_kind: Option<ToolKind>,
    pub second_tool_hand: Option<Hands>,
    pub second_tool_spec: Option<Cow<'a, AbilitySpec>>,
}

impl OutilsEnMain<'_> {
    pub fn hands(&self) -> (Option<Hands>, Option<Hands>) {
        (self.active_tool_hand, self.second_tool_hand)
    }
}

/// Les armes tenues en main droite et gauche.
pub fn outils_en_main(inventory: Option<&Inventory>) -> OutilsEnMain<'_> {
    let tool_info = |equip_slot| {
        inventory
            .and_then(|i| i.equipped(equip_slot))
            .map(|i| {
                if let ItemKind::Tool(tool) = &*i.kind() {
                    (Some(tool.kind), Some(tool.hands), i.ability_spec())
                } else {
                    (None, None, None)
                }
            })
            .unwrap_or((None, None, None))
    };

    let (active_tool_kind, active_tool_hand, active_tool_spec) =
        tool_info(EquipSlot::ActiveMainhand);
    let (second_tool_kind, second_tool_hand, second_tool_spec) =
        tool_info(EquipSlot::ActiveOffhand);
    OutilsEnMain {
        active_tool_kind,
        active_tool_hand,
        active_tool_spec,
        second_tool_kind,
        second_tool_hand,
        second_tool_spec,
    }
}

/// L'id de la capacité en cours (celui dont les animations tirent leur
/// variante).
pub fn ability_id<'a>(c: &CharacterState, inventory: Option<&'a Inventory>) -> Option<&'a str> {
    c.ability_info()
        .and_then(|a| a.ability)
        .and_then(|a| a.ability_id(Some(c), inventory))
}

/// La direction de marche, dans le repère du personnage.
pub fn move_dir(ori: Quaternion<f32>, vel: Vec3<f32>) -> Vec2<f32> {
    let ori = ori * *Dir::default();
    let theta = vel.y.atan2(vel.x) - ori.y.atan2(ori.x);
    Vec2::unit_y().rotated_z(theta)
}

/// La lanterne est-elle tenue à la main (elle change la pose du bras gauche).
pub fn tient_lanterne(
    inventory: Option<&Inventory>,
    light_emitter: Option<&LightEmitter>,
    outils: &OutilsEnMain,
    character: Option<&CharacterState>,
    physics: &PhysicsState,
    is_volume_rider: Option<&Is<VolumeRider>>,
) -> bool {
    let (active_tool_hand, second_tool_hand) = outils.hands();
    inventory.is_some_and(|i| i.equipped(EquipSlot::Lantern).is_some())
        && light_emitter.is_some()
        && ((second_tool_hand.is_none() && matches!(active_tool_hand, Some(Hands::One)))
            || !character.is_some_and(|c| c.is_wield()))
        && !character.is_some_and(|c| c.is_using_hands())
        && physics.in_liquid().is_none()
        && is_volume_rider.is_none_or(|volume_rider| {
            !matches!(volume_rider.block.get_sprite(), Some(SpriteKind::Helm))
        })
}

/// Le décalage du dos dû au sac ou à la cape.
pub fn back_carry_offset(inventory: Option<&Inventory>) -> f32 {
    inventory
        .and_then(|i| i.equipped(EquipSlot::Armor(ArmorSlot::Back)))
        .and_then(|i| {
            if let ItemKind::Armor(armor) = i.kind().as_ref() {
                match &armor.kind {
                    ArmorKind::Backpack => Some(4.0),
                    ArmorKind::Back => Some(1.5),
                    _ => None,
                }
            } else {
                None
            }
        })
        .unwrap_or(0.0)
}

/// Un pas d'image : la pose cible choisie selon l'état, puis le lissage vers
/// elle. Rend le `state_animation_rate` (vitesse d'avance du temps d'état, que
/// certaines animations changent) ; le temps d'état, lui, avance après
/// (`EtatPose::finir_image`, `FigureState::update` dans le jeu).
pub fn pas_humanoide(
    state: &mut EtatPose,
    ctx: &ContextePose,
    skeleton_attr: &SkeletonAttr,
) -> f32 {
    let ContextePose {
        character,
        character_activity,
        last_character,
        inventory: _,
        physics,
        is_rider,
        is_volume_rider,
        scale,
        rel_vel,
        ori,
        look_dir,
        move_dir,
        wall_dir,
        pos,
        time,
        dt_lerp,
        outils,
        ability_id,
        holding_lantern,
        back_carry_offset,
        position_entite,
    } = *ctx;
    let active_tool_kind = outils.active_tool_kind;
    let active_tool_spec = outils.active_tool_spec.as_deref();
    let second_tool_kind = outils.second_tool_kind;
    let hands = outils.hands();
    let mut state_animation_rate = 1.0;
    // Average velocity relative to the current ground
    let rel_avg_vel = (state.avg_vel - physics.ground_vel) / scale;

    let orientation = ori * anim::vek::Vec3::<f32>::unit_y();
    let last_ori = state.last_ori * anim::vek::Vec3::<f32>::unit_y();

    if !character.same_variant(&last_character.0) {
        state.state_time = 0.0;
    }

    let is_riding = is_rider.is_some() || is_volume_rider.is_some();

    let target_base = match (
        physics.on_ground.is_some(),
        rel_vel.magnitude_squared() > SEUIL_MOUVEMENT_CARRE, // Moving
        physics.in_liquid().is_some(),                       // In water
        is_riding,
        physics.skating_active,
    ) {
        // Standing or Skating
        (true, false, false, false, _) | (_, _, false, false, true) => {
            anim::character::StandAnimation::update_skeleton(
                &CharacterSkeleton::new(holding_lantern, back_carry_offset, state.squash),
                (
                    active_tool_kind,
                    second_tool_kind,
                    hands,
                    // TODO: Update to use the quaternion.
                    ori * anim::vek::Vec3::<f32>::unit_y(),
                    state.last_ori * anim::vek::Vec3::<f32>::unit_y(),
                    look_dir,
                    time,
                    rel_avg_vel,
                ),
                state.state_time,
                &mut state_animation_rate,
                skeleton_attr,
            )
        },
        // Running
        (true, true, false, false, _) => {
            anim::character::RunAnimation::update_skeleton(
                &CharacterSkeleton::new(holding_lantern, back_carry_offset, state.squash),
                (
                    active_tool_kind,
                    second_tool_kind,
                    hands,
                    rel_vel,
                    // TODO: Update to use the quaternion.
                    ori * anim::vek::Vec3::<f32>::unit_y(),
                    state.last_ori * anim::vek::Vec3::<f32>::unit_y(),
                    *look_dir,
                    time,
                    rel_avg_vel,
                    state.acc_vel,
                    wall_dir,
                ),
                state.state_time,
                &mut state_animation_rate,
                skeleton_attr,
            )
        },
        // In air
        (false, _, false, false, _) => {
            anim::character::JumpAnimation::update_skeleton(
                &CharacterSkeleton::new(holding_lantern, back_carry_offset, state.squash),
                (
                    active_tool_kind,
                    second_tool_kind,
                    hands,
                    rel_vel,
                    // TODO: Update to use the quaternion.
                    ori * anim::vek::Vec3::<f32>::unit_y(),
                    state.last_ori * anim::vek::Vec3::<f32>::unit_y(),
                    look_dir,
                    time,
                ),
                state.state_time,
                &mut state_animation_rate,
                skeleton_attr,
            )
        },
        // Swim
        (_, _, true, false, _) => anim::character::SwimAnimation::update_skeleton(
            &CharacterSkeleton::new(holding_lantern, back_carry_offset, state.squash),
            (
                active_tool_kind,
                second_tool_kind,
                hands,
                rel_vel,
                // TODO: Update to use the quaternion.
                ori * anim::vek::Vec3::<f32>::unit_y(),
                state.last_ori * anim::vek::Vec3::<f32>::unit_y(),
                time,
                rel_avg_vel,
            ),
            state.state_time,
            &mut state_animation_rate,
            skeleton_attr,
        ),
        // Mount
        (_, _, _, true, _) => {
            let base = anim::character::MountAnimation::update_skeleton(
                &CharacterSkeleton::new(holding_lantern, back_carry_offset, state.squash),
                (
                    active_tool_kind,
                    second_tool_kind,
                    hands,
                    time,
                    rel_vel,
                    rel_avg_vel,
                    // TODO: Update to use the quaternion.
                    ori * anim::vek::Vec3::<f32>::unit_y(),
                    state.last_ori * anim::vek::Vec3::<f32>::unit_y(),
                    *look_dir,
                ),
                state.state_time,
                &mut state_animation_rate,
                skeleton_attr,
            );
            if let Some(is_volume_rider) = is_volume_rider
                && let Some(sprite) = is_volume_rider.block.get_sprite()
            {
                match sprite {
                    _ if sprite.is_controller() => {
                        anim::character::SteerAnimation::update_skeleton(
                            &base,
                            (
                                active_tool_kind,
                                second_tool_kind,
                                character_activity.map(|a| a.steer_dir).unwrap_or(0.0),
                                time,
                            ),
                            state.state_time,
                            &mut state_animation_rate,
                            skeleton_attr,
                        )
                    },
                    _ if sprite.is_bed() => anim::character::SleepAnimation::update_skeleton(
                        &base,
                        (active_tool_kind, second_tool_kind, time),
                        state.state_time,
                        &mut state_animation_rate,
                        skeleton_attr,
                    ),
                    _ => anim::character::SitAnimation::update_skeleton(
                        &base,
                        (
                            active_tool_kind,
                            second_tool_kind,
                            state.last_ori * anim::vek::Vec3::<f32>::unit_y(),
                            look_dir,
                            time,
                        ),
                        state.state_time,
                        &mut state_animation_rate,
                        skeleton_attr,
                    ),
                }
            } else {
                base
            }
        },
    };
    let target_bones = match &character {
        CharacterState::Roll(s) => {
            let stage_time = s.timer.as_secs_f32();
            let wield_status = s.was_wielded;
            let stage_progress = match s.stage_section {
                StageSection::Buildup => {
                    stage_time / s.static_data.buildup_duration.as_secs_f32()
                },
                StageSection::Movement => {
                    stage_time / s.static_data.movement_duration.as_secs_f32()
                },
                StageSection::Recover => {
                    stage_time / s.static_data.recover_duration.as_secs_f32()
                },
                _ => 0.0,
            };
            anim::character::RollAnimation::update_skeleton(
                &target_base,
                (
                    active_tool_kind,
                    second_tool_kind,
                    hands,
                    wield_status,
                    // TODO: Update to use the quaternion.
                    ori * anim::vek::Vec3::<f32>::unit_y(),
                    state.last_ori * anim::vek::Vec3::<f32>::unit_y(),
                    time,
                    Some(s.stage_section),
                    s.prev_aimed_dir,
                ),
                stage_progress,
                &mut state_animation_rate,
                skeleton_attr,
            )
        },
        CharacterState::Throw(s) => {
            let timer = character.timer();
            let stage_section = character.stage_section();
            let durations = character.durations();
            let progress = if let Some(((timer, stage_section), durations)) =
                timer.zip(stage_section).zip(durations)
            {
                let base_dur = match stage_section {
                    StageSection::Buildup => durations.buildup,
                    StageSection::Charge => durations.charge,
                    StageSection::Movement => None,
                    StageSection::Action => durations.action,
                    StageSection::Recover => durations.recover,
                };
                if let Some(base_dur) = base_dur {
                    timer.as_secs_f32() / base_dur.as_secs_f32()
                } else {
                    timer.as_secs_f32()
                }
            } else {
                0.0
            };

            anim::character::ThrowAnimation::update_skeleton(
                &target_base,
                (
                    stage_section,
                    s.static_data.tool_kind,
                    s.static_data.hand_info,
                ),
                progress,
                &mut state_animation_rate,
                skeleton_attr,
            )
        },
        CharacterState::BasicMelee(_)
        | CharacterState::FinisherMelee(_)
        | CharacterState::DiveMelee(_)
        | CharacterState::SelfBuff(_)
        | CharacterState::ChargedRanged(_)
        | CharacterState::BasicRanged(_)
        | CharacterState::ChargedMelee(_)
        | CharacterState::DashMelee(_)
        | CharacterState::Shockwave(_)
        | CharacterState::BasicAura(_)
        | CharacterState::StaticAura(_)
        | CharacterState::BasicBeam(_)
        | CharacterState::BasicBlock(_)
        | CharacterState::RiposteMelee(_)
        | CharacterState::LeapRanged(_)
        // Icebreaker : le bond de l'ultime « Envol » (A.22).
        | CharacterState::LeapExplosionShockwave(_)
        | CharacterState::Simple(_) => {
            let timer = character.timer();
            let stage_section = character.stage_section();
            let durations = character.durations();
            let progress = if let Some(((timer, stage_section), durations)) =
                timer.zip(stage_section).zip(durations)
            {
                let base_dur = match stage_section {
                    StageSection::Buildup => durations.buildup,
                    StageSection::Charge => {
                        if matches!(character, CharacterState::DashMelee(_)) {
                            None
                        } else {
                            durations.charge
                        }
                    },
                    StageSection::Movement => {
                        if matches!(character, CharacterState::DiveMelee(_)) {
                            None
                        } else {
                            durations.movement
                        }
                    },
                    StageSection::Action => {
                        if matches!(
                            character,
                            CharacterState::BasicBeam(_)
                                | CharacterState::BasicBlock(_)
                        ) {
                            None
                        } else {
                            durations.action
                        }
                    },
                    StageSection::Recover => durations.recover,
                };
                if let Some(base_dur) = base_dur {
                    checked_div(timer.as_secs_f32(), base_dur.as_secs_f32())
                        .unwrap_or(0.0)
                } else {
                    timer.as_secs_f32()
                }
            } else {
                0.0
            };

            let look_dir_override = if let CharacterState::BasicRanged(c) = &character {
                if c.static_data.auto_aim
                    && let Some(sel_pos) = c
                        .static_data
                        .ability_info
                        .input_attr
                        .and_then(|ia| ia.select_pos)
                {
                    comp::projectile::aim_projectile(
                        c.static_data.projectile_speed,
                        pos.0,
                        sel_pos,
                        true,
                    )
                } else {
                    None
                }
            } else {
                None
            };

            anim::character::BasicAction::update_skeleton(
                &target_base,
                anim::character::BasicActionDependency {
                    ability_id,
                    hands,
                    stage_section,
                    ability_info: character.ability_info(),
                    velocity: rel_vel,
                    last_ori,
                    orientation,
                    look_dir,
                    look_dir_override,
                    is_riding,
                },
                progress,
                &mut state_animation_rate,
                skeleton_attr,
            )
        },
        // Icebreaker : notre jeu de coups (jalon GU) : l'animation du coup courant, calée sur
        // nos phases (l'avancement de la frappe est celui de la zone qui touche).
        CharacterState::IcebreakerCoups(s) => {
            let jeu = s.jeu_de_coups();
            let coup = jeu.as_ref().and_then(|j| s.deroule.coup(j));
            let stage_section = Some(s.stage_section());
            let progress = jeu.as_ref().map_or(0.0, |j| {
                if s.deroule.phase == common::icebreaker_jeu_coups::coups::Phase::Garde {
                    s.deroule.temps
                } else {
                    s.deroule.avancement(j)
                }
            });
            // GU.7 : la garde et la poussée sont celles du bouclier, dans l'autre main que
            // l'épée (les animations de Veloren le lisent dans `hand`).
            let mut ability_info = character.ability_info();
            if (s.deroule.phase == common::icebreaker_jeu_coups::coups::Phase::Garde
                || s.deroule.action
                    == common::icebreaker_jeu_coups::coups::Action::DepuisGarde)
                && let Some(info) = ability_info.as_mut()
                && info.hand == Some(common::states::utils::HandInfo::MainHand)
            {
                info.hand = Some(common::states::utils::HandInfo::OffHand);
            }
            match coup {
                Some(coup)
                    if s.deroule.action
                        != common::icebreaker_jeu_coups::coups::Action::Lourd =>
                {
                    anim::character::MultiAction::update_skeleton(
                        &target_base,
                        anim::character::MultiActionDependency {
                            ability_id: Some(coup.animation.id.as_str()),
                            stage_section,
                            ability_info,
                            current_action: coup.animation.etape,
                            max_actions: None,
                            move_dir,
                            orientation,
                            look_dir,
                            velocity: rel_vel,
                            is_riding,
                            last_ori,
                        },
                        progress,
                        &mut state_animation_rate,
                        skeleton_attr,
                    )
                },
                _ => {
                    let ability_id = match coup {
                        Some(coup) => coup.animation.id.as_str(),
                        None => "common.abilities.shield.basic_guard",
                    };
                    anim::character::BasicAction::update_skeleton(
                        &target_base,
                        anim::character::BasicActionDependency {
                            ability_id: Some(ability_id),
                            hands,
                            stage_section,
                            ability_info,
                            velocity: rel_vel,
                            last_ori,
                            orientation,
                            look_dir,
                            look_dir_override: None,
                            is_riding,
                        },
                        progress,
                        &mut state_animation_rate,
                        skeleton_attr,
                    )
                },
            }
        },
        CharacterState::ComboMelee2(_)
        | CharacterState::RapidRanged(_)
        | CharacterState::RapidMelee(_) => {
            let timer = character.timer();
            let stage_section = character.stage_section();
            let durations = character.durations();
            let progress = if let Some(((timer, stage_section), durations)) =
                timer.zip(stage_section).zip(durations)
            {
                let base_dur = match stage_section {
                    StageSection::Buildup => durations.buildup,
                    StageSection::Charge => durations.charge,
                    StageSection::Movement => durations.movement,
                    StageSection::Action => durations.action,
                    StageSection::Recover => durations.recover,
                };
                if let Some(base_dur) = base_dur {
                    timer.as_secs_f32() / base_dur.as_secs_f32()
                } else {
                    timer.as_secs_f32()
                }
            } else {
                0.0
            };

            let (current_action, max_actions) = match character {
                CharacterState::ComboMelee2(s) => (
                    (s.completed_strikes % s.static_data.strikes.len()) as u32,
                    Some(s.static_data.strikes.len() as u32),
                ),
                CharacterState::RapidRanged(s) => (s.projectiles_fired, None),
                CharacterState::RapidMelee(s) => {
                    (s.current_strike, s.static_data.max_strikes)
                },
                _ => (0, None),
            };

            anim::character::MultiAction::update_skeleton(
                &target_base,
                anim::character::MultiActionDependency {
                    ability_id,
                    stage_section,
                    ability_info: character.ability_info(),
                    current_action,
                    max_actions,
                    move_dir,
                    orientation,
                    look_dir,
                    velocity: rel_vel,
                    is_riding,
                    last_ori,
                },
                progress,
                &mut state_animation_rate,
                skeleton_attr,
            )
        },
        CharacterState::Idle(idle::Data {
            is_sneaking: true, ..
        }) => {
            anim::character::SneakAnimation::update_skeleton(
                &target_base,
                (
                    active_tool_kind,
                    rel_vel,
                    // TODO: Update to use the quaternion.
                    ori * anim::vek::Vec3::<f32>::unit_y(),
                    state.last_ori * anim::vek::Vec3::<f32>::unit_y(),
                    *look_dir,
                    time,
                ),
                state.state_time,
                &mut state_animation_rate,
                skeleton_attr,
            )
        },
        CharacterState::Interact(s) => {
            // Icebreaker : une étape de durée nulle (fouille du sac, portail, autel) donnait
            // 0 / 0 : squelette en NaN, donc la lumière de la lanterne aussi : écran noir, puis plantage des ombres.
            let part = |duree: std::time::Duration| {
                crate::hud::icebreaker::part_fouille(s.timer, duree)
            };
            let interact_pos = match s.static_data.interact {
                interact::InteractKind::Invalid => pos.0,
                interact::InteractKind::Entity { target, .. } => {
                    position_entite(target).unwrap_or(pos.0)
                },
                interact::InteractKind::Sprite { pos, .. } => pos.as_() + 0.5,
            };
            let stage_progress = match s.stage_section {
                StageSection::Buildup => {
                    part(s.static_data.buildup_duration)
                },
                StageSection::Action => s.timer.as_secs_f32(),
                StageSection::Recover => {
                    part(s.static_data.recover_duration)
                },
                _ => 0.0,
            };
            match s.static_data.interact {
                interact::InteractKind::Entity {
                    kind: InteractionKind::Pet,
                    ..
                } => anim::character::PetAnimation::update_skeleton(
                    &target_base,
                    (pos.0, interact_pos, time),
                    state.state_time,
                    &mut state_animation_rate,
                    skeleton_attr,
                ),
                _ => anim::character::CollectAnimation::update_skeleton(
                    &target_base,
                    (pos.0, time, Some(s.stage_section), interact_pos, is_riding),
                    stage_progress,
                    &mut state_animation_rate,
                    skeleton_attr,
                ),
            }
        },
        CharacterState::Boost(_) => anim::character::BoostAnimation::update_skeleton(
            &target_base,
            (),
            0.5,
            &mut state_animation_rate,
            skeleton_attr,
        ),
        CharacterState::Stunned(s) => {
            let stage_time = s.timer.as_secs_f32();
            let wield_status = s.was_wielded;
            let stage_progress = match s.stage_section {
                StageSection::Buildup => {
                    stage_time / s.static_data.buildup_duration.as_secs_f32()
                },
                StageSection::Recover => {
                    stage_time / s.static_data.recover_duration.as_secs_f32()
                },
                _ => 0.0,
            };
            match s.static_data.poise_state {
                PoiseState::Normal | PoiseState::Stunned | PoiseState::Interrupted => {
                    anim::character::StunnedAnimation::update_skeleton(
                        &target_base,
                        (
                            active_tool_kind,
                            second_tool_kind,
                            hands,
                            rel_vel.magnitude(),
                            time,
                            Some(s.stage_section),
                            state.state_time,
                            wield_status,
                        ),
                        stage_progress,
                        &mut state_animation_rate,
                        skeleton_attr,
                    )
                },
                PoiseState::Dazed | PoiseState::KnockedDown => {
                    anim::character::StaggeredAnimation::update_skeleton(
                        &target_base,
                        (
                            active_tool_kind,
                            second_tool_kind,
                            hands,
                            rel_vel.magnitude(),
                            time,
                            Some(s.stage_section),
                            state.state_time,
                            wield_status,
                        ),
                        stage_progress,
                        &mut state_animation_rate,
                        skeleton_attr,
                    )
                },
            }
        },
        CharacterState::UseItem(s) => {
            let stage_time = s.timer.as_secs_f32();
            let item_kind = s.static_data.item_kind;
            let stage_progress = match s.stage_section {
                StageSection::Buildup => {
                    stage_time / s.static_data.buildup_duration.as_secs_f32()
                },
                StageSection::Action => stage_time,
                StageSection::Recover => {
                    stage_time / s.static_data.recover_duration.as_secs_f32()
                },
                _ => 0.0,
            };
            anim::character::ConsumeAnimation::update_skeleton(
                &target_base,
                (time, Some(s.stage_section), Some(item_kind)),
                stage_progress,
                &mut state_animation_rate,
                skeleton_attr,
            )
        },
        CharacterState::Equipping(equipping::Data { is_sneaking, .. }) => {
            if *is_sneaking {
                anim::character::SneakEquipAnimation::update_skeleton(
                    &target_base,
                    (
                        active_tool_kind,
                        rel_vel,
                        // TODO: Update to use the quaternion.
                        ori * anim::vek::Vec3::<f32>::unit_y(),
                        state.last_ori * anim::vek::Vec3::<f32>::unit_y(),
                        time,
                    ),
                    state.state_time,
                    &mut state_animation_rate,
                    skeleton_attr,
                )
            } else {
                anim::character::EquipAnimation::update_skeleton(
                    &target_base,
                    (
                        active_tool_kind,
                        second_tool_kind,
                        rel_vel.magnitude(),
                        time,
                    ),
                    state.state_time,
                    &mut state_animation_rate,
                    skeleton_attr,
                )
            }
        },
        CharacterState::Talk(_) => anim::character::TalkAnimation::update_skeleton(
            &target_base,
            (
                active_tool_kind,
                second_tool_kind,
                rel_vel.magnitude(),
                time,
                look_dir,
            ),
            state.state_time,
            &mut state_animation_rate,
            skeleton_attr,
        ),
        CharacterState::Wielding(wielding::Data { is_sneaking, .. }) => {
            if physics.in_liquid().is_some() {
                anim::character::SwimWieldAnimation::update_skeleton(
                    &target_base,
                    (
                        active_tool_kind,
                        second_tool_kind,
                        hands,
                        rel_vel.magnitude(),
                        time,
                    ),
                    state.state_time,
                    &mut state_animation_rate,
                    skeleton_attr,
                )
            } else if *is_sneaking {
                anim::character::SneakWieldAnimation::update_skeleton(
                    &target_base,
                    (
                        (active_tool_kind, active_tool_spec),
                        second_tool_kind,
                        hands,
                        rel_vel,
                        // TODO: Update to use the quaternion.
                        ori * anim::vek::Vec3::<f32>::unit_y(),
                        state.last_ori * anim::vek::Vec3::<f32>::unit_y(),
                        *look_dir,
                        time,
                    ),
                    state.state_time,
                    &mut state_animation_rate,
                    skeleton_attr,
                )
            } else {
                anim::character::WieldAnimation::update_skeleton(
                    &target_base,
                    (
                        (active_tool_kind, active_tool_spec),
                        second_tool_kind,
                        hands,
                        // TODO: Update to use the quaternion.
                        ori * anim::vek::Vec3::<f32>::unit_y(),
                        state.last_ori * anim::vek::Vec3::<f32>::unit_y(),
                        look_dir,
                        rel_vel,
                        is_riding,
                        time,
                    ),
                    state.state_time,
                    &mut state_animation_rate,
                    skeleton_attr,
                )
            }
        },
        CharacterState::Glide(data) => {
            anim::character::GlidingAnimation::update_skeleton(
                &target_base,
                (rel_vel, ori, data.ori.into(), time, state.acc_vel),
                state.state_time,
                &mut state_animation_rate,
                skeleton_attr,
            )
        },
        CharacterState::Climb { .. } => {
            anim::character::ClimbAnimation::update_skeleton(
                &target_base,
                (
                    active_tool_kind,
                    second_tool_kind,
                    rel_vel,
                    // TODO: Update to use the quaternion.
                    ori * anim::vek::Vec3::<f32>::unit_y(),
                    time,
                ),
                state.state_time,
                &mut state_animation_rate,
                skeleton_attr,
            )
        },
        CharacterState::Sit => anim::character::SitAnimation::update_skeleton(
            &target_base,
            (
                active_tool_kind,
                second_tool_kind,
                state.last_ori * anim::vek::Vec3::<f32>::unit_y(),
                look_dir,
                time,
            ),
            state.state_time,
            &mut state_animation_rate,
            skeleton_attr,
        ),
        CharacterState::Crawl => {
            anim::character::CrawlAnimation::update_skeleton(
                &target_base,
                (
                    rel_vel,
                    // TODO: Update to use the quaternion.
                    ori * anim::vek::Vec3::<f32>::unit_y(),
                    state.last_ori * anim::vek::Vec3::<f32>::unit_y(),
                    time,
                ),
                state.state_time,
                &mut state_animation_rate,
                skeleton_attr,
            )
        },
        CharacterState::GlideWield(data) => {
            anim::character::GlideWieldAnimation::update_skeleton(
                &target_base,
                (ori, data.ori.into()),
                state.state_time,
                &mut state_animation_rate,
                skeleton_attr,
            )
        },
        CharacterState::Wallrun(data) => {
            anim::character::WallrunAnimation::update_skeleton(
                &target_base,
                (
                    (active_tool_kind, active_tool_spec),
                    second_tool_kind,
                    hands,
                    ori * anim::vek::Vec3::<f32>::unit_y(),
                    state.acc_vel,
                    wall_dir,
                    data.was_wielded,
                ),
                state.state_time,
                &mut state_animation_rate,
                skeleton_attr,
            )
        },
        CharacterState::Dance => anim::character::DanceAnimation::update_skeleton(
            &target_base,
            (active_tool_kind, second_tool_kind, time),
            state.state_time,
            &mut state_animation_rate,
            skeleton_attr,
        ),
        CharacterState::Music(s) => anim::character::MusicAnimation::update_skeleton(
            &target_base,
            (
                hands,
                (Some(s.static_data.ability_info), time),
                rel_vel,
                ability_id,
            ),
            state.state_time,
            &mut state_animation_rate,
            skeleton_attr,
        ),
        _ => target_base,
    };

    state.skeleton = Lerp::lerp(&state.skeleton, &target_bones, dt_lerp);
    state_animation_rate
}
