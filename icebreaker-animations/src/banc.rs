//! Le banc d'essai : un humanoïde seul dans un monde minimal, joué par le vrai
//! système de combat (`character_behavior`), comme
//! `common/systems/tests/character_state.rs`. On appuie ses touches, on avance
//! d'une image, et on passe l'image dans le choix de pose du client
//! (`icebreaker_pose`).

use anim::{FigureBoneData, MAX_BONE_COUNT, character::SkeletonAttr};
use common::{
    SkillSetBuilder,
    comp::{
        self, ActiveAbilities, CharacterActivity, CharacterState, Combo, ControlAction, Controller,
        Energy, InputKind, Inventory, Item, Last, Ori, PhysicsState, Poise, Pos, Stats, Vel,
        inventory::loadout_builder::LoadoutBuilder, item::MaterialStatManifest, tool::AbilityMap,
    },
    consts::GRAVITY,
    event::{ChangeStanceEvent, EventBus, ShootEvent},
    icebreaker_combat::IcebreakerCombat,
    icebreaker_competences::{Acquis, IcebreakerCompetences, registre},
    icebreaker_fantome,
    resources::{DeltaTime, GameMode, Time},
    shared_server_config::ServerConstants,
    terrain::{
        Block, BlockKind, MapSizeLg, SpriteKind, TerrainChunk, TerrainChunkMeta, TerrainGrid,
    },
    uid::Uid,
};
use common_ecs::{System, dispatch};
use common_state::State;
use common_systems::{
    character_behavior, melee,
    phys::{self, integrate_forces},
};
use rand::SeedableRng;
use specs::{Builder, Entity, WorldExt};
use std::{num::NonZeroU64, sync::Arc, time::Duration};
use vek::{Mat4, Quaternion, Vec2, Vec3};
use voxygen::scene::figure::icebreaker_pose::{self, ContextePose, EtatPose};

/// Images par seconde du banc (celles du client à 60 Hz).
pub const IMAGES_PAR_SECONDE: u32 = 60;

/// Points de combo du personnage : certaines capacités de Veloren (l'aura de
/// soin du sceptre) ne partent qu'avec du combo, qu'on gagne en frappant ; sans
/// lui le geste ne se jouerait jamais sur le banc. Aucune capacité à nous n'en
/// dépend.
const COMBO_DU_BANC: i32 = 1;

/// Le combo d'un personnage qui vient de toucher.
fn combo_du_banc() -> Combo {
    let mut combo = Combo::default();
    combo.change_by(COMBO_DU_BANC, 0.0);
    combo
}

/// Ce qu'on met sur une touche avant de jouer (l'id de la compétence ou de
/// l'ultime dans le registre).
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// Compétence d'arme du jeu, mise sur la touche 1.
    Competence(String),
    /// Ultime de la classe, mis sur la touche d'ultime.
    Ultime(String),
}

/// Le corps humanoïde du banc : toujours le même tirage (graine 0), seuls
/// le peuple et le sexe changent. La simulation et le modèle s'en servent
/// tous deux, pour que le modèle soit celui qu'on anime.
pub fn corps(
    peuple: comp::humanoid::Species,
    sexe: comp::humanoid::BodyType,
) -> comp::humanoid::Body {
    let mut corps =
        comp::humanoid::Body::random_with(&mut rand::rngs::StdRng::seed_from_u64(0), &peuple);
    corps.body_type = sexe;
    corps
}

/// L'inventaire du banc : les armes du jeu d'armes `jeu`, rien d'autre.
pub fn inventaire(jeu: &str) -> Inventory {
    let armes = &registre()
        .jeu(jeu)
        .unwrap_or_else(|| panic!("jeu d'armes inconnu : {jeu}"))
        .armes;
    let loadout = LoadoutBuilder::empty()
        .active_mainhand(Some(Item::new_from_asset_expect(&armes.0)))
        .active_offhand(armes.1.as_deref().map(Item::new_from_asset_expect))
        .build();
    Inventory::with_loadout_humanoid(loadout)
}

/// Images non enregistrées jouées avant un geste pour que le personnage ait
/// pris sa pose arme sortie (la pose se lisse vers sa cible à chaque image).
pub const IMAGES_DE_MISE_EN_PLACE: u32 = 40;

/// Un humanoïde, arme sortie, et sa pose image après image.
pub struct Banc {
    state: State,
    entite: Entity,
    /// L'état de l'image précédente (dans le jeu : `Last<CharacterState>`).
    dernier: Last<CharacterState>,
    /// La pose, telle que le client la garde d'une image à la suivante.
    pub pose: EtatPose,
    /// Part du chemin vers la pose cible faite à chaque image ; `None` : celle
    /// du client, `(15 * dt).min(1)`.
    pub dt_lerp: Option<f32>,
    /// Les tirs émis par la dernière image.
    tirs: Vec<Tir>,
    /// La position de l'image précédente, pour la vitesse moyenne lissée.
    derniere_pos: Option<Vec3<f32>>,
}

/// Ce que le jeu a posé sur l'entité pour une attaque de mêlée de Veloren.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InfoMelee {
    pub range: f32,
    /// Demi-angle du cône, en radians (le jeu compare l'angle au regard).
    pub max_angle: f32,
    /// Le coup porte une zone de notre jeu de coups (déjà montrée par AN.4).
    pub zone_gu: bool,
    /// Le coup est soutenu : le jeu le teste à chaque image de sa vie
    /// (`Melee::sustained`).
    pub soutenu: bool,
    /// `melee::Sys` a testé la zone (`Melee::applied`) : un `Melee` neuf naît
    /// à faux et passe à vrai à l'image suivante.
    pub appliquee: bool,
}

/// Ce que le jeu a posé sur l'entité pour un rayon, dans le repère du
/// personnage (origine aux pieds, regard = +y).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InfoRayon {
    pub depart: Vec3<f32>,
    pub direction: Vec3<f32>,
    pub portee: f32,
    pub rayon_depart: f32,
    pub rayon_fin: f32,
}

/// Un projectile tiré (le `ShootEvent` du jeu), sa trajectoire déjà tracée par
/// le calcul de physique du jeu.
#[derive(Clone, Debug, PartialEq)]
pub struct Tir {
    /// Durée de vie du projectile, en secondes (plafonnée comme la
    /// trajectoire).
    pub duree: f32,
    /// Les points de la trajectoire, du départ vers la chute ou la fin de vie.
    pub points: Vec<Vec3<f32>>,
}

/// Durée maximale d'une trajectoire tracée, en secondes.
const DUREE_MAX_TRAJECTOIRE: f32 = 3.0;
/// Un point de la trajectoire toutes les `PAS_ECHANTILLON` images de physique.
const PAS_ECHANTILLON: u32 = 6;

impl Banc {
    /// Un personnage de `peuple` et `sexe`, tenant les armes du jeu d'armes
    /// `jeu`, avec tout ce que `classe` peut apprendre au niveau `niveau`
    /// (la fiche du lieu d'entraînement).
    pub fn nouveau(
        peuple: comp::humanoid::Species,
        sexe: comp::humanoid::BodyType,
        classe: &str,
        jeu: &str,
        niveau: u8,
    ) -> Self {
        Self::nouveau_place(peuple, sexe, classe, jeu, niveau, None)
    }

    /// Comme `nouveau`, avec en plus la compétence ou l'ultime `place` mis sur
    /// sa touche (compétence : touche 1 ; ultime : touche d'ultime), avant
    /// de créer l'entité.
    pub fn nouveau_place(
        peuple: comp::humanoid::Species,
        sexe: comp::humanoid::BodyType,
        classe: &str,
        jeu: &str,
        niveau: u8,
        place: Option<&Place>,
    ) -> Self {
        let mut state = monde();
        let body = comp::Body::Humanoid(corps(peuple, sexe));
        let inventaire = inventaire(jeu);
        let mut acquis = Acquis::complet(classe, niveau);
        match place {
            Some(Place::Competence(id)) => {
                acquis
                    .jeux
                    .get_mut(jeu)
                    .unwrap_or_else(|| panic!("jeu non appris : {jeu}"))
                    .placees[0] = Some(id.clone());
            },
            Some(Place::Ultime(id)) => acquis.ultime = Some(id.clone()),
            None => {},
        }
        let competences = IcebreakerCompetences::nouveau(classe, acquis)
            .unwrap_or_else(|| panic!("classe inconnue : {classe}"));
        let attente =
            CharacterState::Wielding(common::states::wielding::Data { is_sneaking: false });
        let entite = state
            .ecs_mut()
            .create_entity()
            .with(attente.clone())
            .with(CharacterActivity::default())
            .with(Pos(Vec3::new(
                CENTRE_DU_MONDE,
                CENTRE_DU_MONDE,
                HAUTEUR_DU_SOL as f32,
            )))
            .with(Vel::default())
            .with(Ori::default())
            .with(body.mass())
            .with(body.density())
            .with(body)
            .with(Energy::new(body))
            .with(Controller::default())
            .with(Poise::new(body))
            .with(SkillSetBuilder::default().build())
            .with(body.collider())
            .with(PhysicsState::default())
            .with(Stats::empty(body))
            .with(Uid(NonZeroU64::new(1).unwrap()))
            .with(inventaire)
            .with(combo_du_banc())
            .with(ActiveAbilities::default())
            .with(competences)
            .build();
        let mut banc = Self {
            state,
            entite,
            dernier: Last(attente),
            pose: EtatPose::repos(false, 0.0),
            dt_lerp: None,
            tirs: Vec::new(),
            derniere_pos: None,
        };
        let inventaire = banc.composant::<Inventory>();
        banc.pose = EtatPose::repos(false, icebreaker_pose::back_carry_offset(Some(&inventaire)));
        banc
    }

    /// Joue `IMAGES_DE_MISE_EN_PLACE` images sans toucher à rien : le
    /// personnage prend sa pose arme sortie et la physique le pose au sol.
    pub fn mettre_en_place(&mut self) {
        for _ in 0..IMAGES_DE_MISE_EN_PLACE {
            self.image();
        }
    }

    /// Appuie `touche` (elle reste enfoncée jusqu'à `relacher`).
    pub fn appuyer(&mut self, touche: InputKind) {
        self.action(ControlAction::basic_input(touche));
    }

    pub fn relacher(&mut self, touche: InputKind) {
        self.action(ControlAction::CancelInput { input: touche });
    }

    fn action(&mut self, action: ControlAction) {
        self.state
            .ecs()
            .write_storage::<Controller>()
            .get_mut(self.entite)
            .expect("Controller")
            .push_action(action);
    }

    /// Tourne le personnage vers `dir` (plan horizontal), pour vérifier que les
    /// zones restent dans son repère.
    pub fn tourner(&mut self, dir: Vec2<f32>) {
        let ori = Ori::from(common::util::Dir::new(
            Vec3::new(dir.x, dir.y, 0.0).normalized(),
        ));
        *self
            .state
            .ecs()
            .write_storage::<Ori>()
            .get_mut(self.entite)
            .expect("Ori") = ori;
    }

    /// L'orientation du personnage.
    pub fn orientation(&self) -> Quaternion<f32> { self.composant::<Ori>().into() }

    /// La vitesse du personnage (relative au sol : le sol du banc est fixe).
    pub fn vitesse(&self) -> Vec3<f32> { self.composant::<Vel>().0 }

    /// Le personnage touche le sol, selon la physique du jeu.
    pub fn au_sol(&self) -> bool { self.composant::<PhysicsState>().on_ground.is_some() }

    /// L'état du personnage.
    pub fn etat(&self) -> CharacterState { self.composant::<CharacterState>() }

    /// Les 16 matrices d'os de l'image, colonne par colonne : la base du client
    /// (`FigureState::update` : orientation * échelle), puis
    /// `compute_matrices`; ce sont celles du tampon que le client envoie à
    /// la carte graphique.
    pub fn os(&self) -> [[f32; 16]; MAX_BONE_COUNT] {
        let ori: Quaternion<f32> = self.composant::<Ori>().into();
        let base = Mat4::from(ori) * Mat4::scaling_3d(Vec3::broadcast(1.0));
        let body = match self.composant::<comp::Body>() {
            comp::Body::Humanoid(body) => body,
            autre => panic!("le banc ne joue que des humanoïdes : {autre:?}"),
        };
        let mut tampon = [FigureBoneData::default(); MAX_BONE_COUNT];
        anim::compute_matrices(&self.pose.skeleton, base, &mut tampon, body);
        tampon.map(|os| {
            let mut plat = [0.0; 16];
            for (i, v) in os.0.iter().flatten().enumerate() {
                plat[i] = *v;
            }
            plat
        })
    }

    /// Le corps du personnage (humanoïde, toujours).
    pub fn corps_complet(&self) -> comp::Body { self.composant::<comp::Body>() }

    /// L'id de capacité de l'état en cours, celui dont les animations tirent
    /// leur variante (le même calcul que le client).
    pub fn capacite(&self) -> Option<String> {
        let inventaire = self.composant::<Inventory>();
        icebreaker_pose::ability_id(&self.etat(), Some(&inventaire)).map(str::to_owned)
    }

    /// L'attaque de mêlée de Veloren que l'état a posée (composant `Melee`).
    pub fn melee(&self) -> Option<InfoMelee> {
        let melees = self.state.ecs().read_storage::<comp::Melee>();
        melees.get(self.entite).map(|m| InfoMelee {
            range: m.range,
            max_angle: m.max_angle,
            zone_gu: m.icebreaker_zone.is_some(),
            soutenu: m.sustained,
            appliquee: m.applied,
        })
    }

    /// Le rayon que l'état a posé (composant `Beam`), avec le départ et la
    /// direction que le système des rayons lui donne (`beam_offset`,
    /// `aim_dir`).
    pub fn rayon(&self) -> Option<InfoRayon> {
        let rayons = self.state.ecs().read_storage::<comp::Beam>();
        let rayon = rayons.get(self.entite)?;
        let CharacterState::BasicBeam(etat) = self.etat() else {
            return None;
        };
        let ori: Quaternion<f32> = self.composant::<Ori>().into();
        Some(InfoRayon {
            // `beam_offsets` le calcule dans le repère du monde (ori.x, ori.y).
            depart: ori.inverse() * etat.beam_offset,
            direction: ori.inverse() * *etat.aim_dir,
            portee: rayon.range,
            rayon_depart: rayon.start_radius,
            rayon_fin: rayon.end_radius,
        })
    }

    /// Les tirs émis par la dernière image, trajectoire comprise.
    pub fn tirs(&self) -> &[Tir] { &self.tirs }

    fn composant<C: specs::Component + Clone>(&self) -> C {
        self.state
            .ecs()
            .read_storage::<C>()
            .get(self.entite)
            .cloned()
            .expect("composant du banc")
    }

    /// Une image : le système de combat avance de 1/60 s, puis la pose comme
    /// dans le client.
    pub fn image(&mut self) {
        self.dernier = Last(self.etat());
        let dt = 1.0 / IMAGES_PAR_SECONDE as f32;
        self.state.tick(
            Duration::from_secs_f32(dt),
            false,
            None,
            &ServerConstants {
                day_cycle_coefficient: 24.0,
            },
            |_, _| {},
        );
        self.ramasser_tirs();
        self.poser(dt);
    }

    /// Prend les `ShootEvent` émis par l'image et trace leur trajectoire : la
    /// vitesse de départ du serveur (`handle_shoot`), puis la gravité et la
    /// traînée du jeu (`integrate_forces`) tant que le projectile vit.
    fn ramasser_tirs(&mut self) {
        let evenements: Vec<ShootEvent> = self
            .state
            .ecs()
            .read_resource::<EventBus<ShootEvent>>()
            .recv_all()
            .collect();
        let ori: Quaternion<f32> = self.composant::<Ori>().into();
        let origine = self.composant::<Pos>().0;
        self.tirs = evenements
            .into_iter()
            .map(|e| {
                let vitesse = IcebreakerCombat::vitesse_projectile_actuelle(
                    *e.dir * e.speed,
                    e.source_vel.map_or(Vec3::zero(), |v| v.0),
                );
                let duree = e
                    .projectile
                    .time_left
                    .as_secs_f32()
                    .min(DUREE_MAX_TRAJECTOIRE);
                let dt = DeltaTime(1.0 / IMAGES_PAR_SECONDE as f32);
                let (masse, densite) = (e.body.mass(), e.body.density());
                let air = comp::Fluid::Air {
                    vel: Vel::zero(),
                    elevation: 0.0,
                };
                let gravite = icebreaker_fantome::gravite(&e.body, GRAVITY);
                let (mut pos, mut vel) = (e.pos.0, Vel(vitesse));
                let relatif = |p: Vec3<f32>| ori.inverse() * (p - origine);
                let mut points = vec![relatif(pos)];
                for pas in 1..=((duree * IMAGES_PAR_SECONDE as f32) as u32) {
                    vel = integrate_forces(
                        &dt,
                        vel,
                        (&e.body, None),
                        &densite,
                        &masse,
                        &air,
                        gravite,
                        None,
                    );
                    pos += vel.0 * dt.0;
                    if pas % PAS_ECHANTILLON == 0 {
                        points.push(relatif(pos));
                    }
                }
                Tir { duree, points }
            })
            .collect();
    }

    fn poser(&mut self, dt: f32) {
        let character = self.etat();
        let inventaire = self.composant::<Inventory>();
        let physics = self.composant::<PhysicsState>();
        let activite = self.composant::<CharacterActivity>();
        let controleur = self.composant::<Controller>();
        let ori: Quaternion<f32> = self.composant::<Ori>().into();
        let vel = self.composant::<Vel>().0;
        let pos = self.composant::<Pos>().0;
        let body = match self.composant::<comp::Body>() {
            comp::Body::Humanoid(body) => body,
            autre => panic!("le banc ne joue que des humanoïdes : {autre:?}"),
        };
        let time = self.state.ecs().read_resource::<Time>().0 as f32;
        let outils = icebreaker_pose::outils_en_main(Some(&inventaire));
        // Comme le client : le regard de l'activité, sinon celui des commandes.
        let look_dir = activite.look_dir.unwrap_or(controleur.inputs.look_dir);
        let ctx = ContextePose {
            character: &character,
            character_activity: Some(&activite),
            last_character: &self.dernier,
            inventory: Some(&inventaire),
            physics: &physics,
            is_rider: None,
            is_volume_rider: None,
            scale: 1.0,
            rel_vel: vel - physics.ground_vel,
            ori,
            look_dir,
            move_dir: icebreaker_pose::move_dir(ori, vel),
            wall_dir: physics.on_wall,
            pos: (pos,),
            time,
            dt_lerp: self.dt_lerp.unwrap_or((15.0 * dt).min(1.0)),
            outils: &outils,
            ability_id: icebreaker_pose::ability_id(&character, Some(&inventaire)),
            holding_lantern: icebreaker_pose::tient_lanterne(
                Some(&inventaire),
                None,
                &outils,
                Some(&character),
                &physics,
                None,
            ),
            back_carry_offset: icebreaker_pose::back_carry_offset(Some(&inventaire)),
            position_entite: &|_| None,
        };
        let rate = icebreaker_pose::pas_humanoide(&mut self.pose, &ctx, &SkeletonAttr::from(&body));
        self.pose.finir_image(ori, dt, rate, 1.0);
        icebreaker_pose::suivre_vitesse(
            &mut self.pose.avg_vel,
            &mut self.pose.acc_vel,
            pos,
            self.derniere_pos,
            dt,
            physics.ground_vel,
            1.0,
            Some(&comp::Body::Humanoid(body)),
            ori,
        );
        self.derniere_pos = Some(pos);
    }
}

/// Hauteur du sol plein du banc : tout ce qui est sous cette cote est de la
/// roche.
const HAUTEUR_DU_SOL: i32 = 64;
/// Le personnage se tient au milieu du monde de 2 x 2 tronçons (32 blocs de
/// côté).
const CENTRE_DU_MONDE: f32 = 32.0;

/// Un monde de 2 x 2 tronçons au sol plein, avec les systèmes du jeu qui
/// font vivre un personnage : le combat (`character_behavior`) puis la
/// physique (`phys`), qui donne le sol, le frottement et la gravité, puis la
/// mêlée (`melee`), qui teste la zone d'un coup.
fn monde() -> State {
    let pools = State::pools(GameMode::Server);
    let sol = Arc::new(TerrainChunk::new(
        HAUTEUR_DU_SOL,
        Block::new(BlockKind::Rock, vek::Rgb::zero()),
        Block::air(SpriteKind::Empty),
        TerrainChunkMeta::void(),
    ));
    let mut state = State::new(
        GameMode::Server,
        pools,
        MapSizeLg::new(Vec2 { x: 1, y: 1 }).expect("taille de carte"),
        sol.clone(),
        |b| {
            dispatch::<character_behavior::Sys>(b, &[]);
            dispatch::<phys::Sys>(b, &[&character_behavior::Sys::sys_name()]);
            // Le serveur lance `melee` après la physique : c'est lui qui teste la
            // zone d'un `Melee` (`applied`).
            dispatch::<melee::Sys>(b, &[&phys::Sys::sys_name()]);
        },
        common_state::plugin::PluginMgr::default(),
    );
    for x in 0..2 {
        for y in 0..2 {
            state
                .ecs()
                .write_resource::<TerrainGrid>()
                .insert(Vec2::new(x, y), sol.clone());
        }
    }
    state
        .ecs_mut()
        .insert(MaterialStatManifest::load().cloned());
    state.ecs_mut().insert(AbilityMap::load().cloned());
    // Sans ce bus, l'entrée en posture de certaines compétences se perdrait sans
    // bruit.
    state
        .ecs_mut()
        .insert(EventBus::<ChangeStanceEvent>::default());
    // Les tirs émis par les états : on les relit après chaque image.
    state.ecs_mut().insert(EventBus::<ShootEvent>::default());
    state
}
