# Jalon AN — L'atelier des animations

*Design validé par Flo le 2026-12-04.* Worktree `Veloren-animations`, branche `icebreaker-animations`.

> Pour un agent : exécuter tâche par tâche (skill `superpowers:executing-plans` ou `subagent-driven-development`),
> en TDD là où c'est indiqué ; cases `- [ ]` à cocher avec le hash.

## Pourquoi

Le combat du guerrier vient d'être refait (jalon GU) et l'équipe va faire de même pour les autres classes. Pour
vérifier une animation aujourd'hui, il faut lancer le jeu, s'équiper, frapper et regarder en vitesse réelle. L'équipe
veut une **page web** où l'on voit **toutes les animations de combat, sur toutes les espèces**, et où ce qu'on voit
est **exactement** ce que le jeu jouera.

Usage (Flo) : **regarder et vérifier** — choisir peuple, sexe, arme, coup ; lire au ralenti, image par image, sous
tous les angles, avec les hitboxes. On corrige ensuite dans le code Rust (`voxygen/anim`), on recompile, la page
montre la nouvelle version. Pas de réglage dans la page.

## Buts, non-buts, anti-but

- **But** : les six peuples humanoïdes (humain, orc, nain, elfe, draugr, danari — clés de `coups/peuples.ron`),
  homme et femme ; toutes les armes des classes (`assets/icebreaker/jeux_armes/*.ron` : grande_epee, epee_bouclier,
  hache, marteau, baton, sceptre, arc), leurs compétences avec les variantes de niveau 3 et 5, et les ultimes des
  classes ; nos coups GU avec leurs phases et zones de touche.
- **But** : ajouter facilement une autre famille de corps (créatures de Veloren, autres modèles), puis les **boss** :
  une famille = un module, sans toucher au reste de l'atelier.
- **Non-buts (pour l'instant)** : créatures et boss (seulement préparés), édition d'animation, son, particules,
  armures variées (une tenue par défaut).
- **Anti-but** : une page qui « ressemble » au jeu mais rejoue les animations à sa façon (réécrites en JS, ou un choix
  d'animation recopié à côté de celui du jeu). Dès que les deux divergent, l'outil ment.

## Approches considérées

- **A. Serveur Rust local qui calcule, page three.js qui dessine** — *choisie par Flo.* Même principe que l'atelier
  du donjon (`icebreaker-salles/src/bin/atelier-donjon.rs`, port 8098). Le serveur exécute le vrai code d'animation
  et les vrais modèles ; il faut le recompiler quand une animation change.
- B. Tout en WebAssembly (comme grottes et forêts) : `voxygen/anim` dépend de tout `common` (tokio, rayon, specs),
  compilation pour le navigateur incertaine et coûteuse. Écartée.
- C. Filmer le vrai client sans les mains : rendu au pixel, mais ni ralenti ni angle libres, lent. Écartée comme
  outil ; reste une idée de vérification finale (`IDEES.md`).

## Comment c'est construit

*Points 2, 3 et 4 précisés le 2026-12-04 en préparant le plan : le dépôt a déjà les deux briques difficiles (le banc
d'essai des états dans `common/systems/tests/character_state.rs`, le chargement des modèles hors rendu dans
`voxygen/src/bin/img_export.rs`), on les réutilise au lieu d'extraire du code.*

1. **Une seule source pour « quelle animation, avec quels paramètres »**. Le bloc `Body::Humanoid` de
   `voxygen/src/scene/figure/mod.rs` (l. 1443 à ~2345 : choix de l'animation selon le `CharacterState`, calcul de
   `progress`, `stage_section`, `ability_info`, main du bouclier GU.7…) est **déplacé tel quel** dans un module public
   `voxygen/src/scene/figure/icebreaker_pose.rs`. Le jeu l'appelle (le branchement dans `figure/mod.rs` devient
   mince), l'atelier aussi. Un `ContextePose` regroupe ce que le jeu tire de l'ECS.
   « Exactement pareil » = la pose **vue par le joueur** : le jeu lisse chaque image vers la pose cible
   (`figure/mod.rs:2335`, `Lerp::lerp(&state.skeleton, &target_bones, dt_lerp)`), avance `state_time` selon
   `state_animation_rate` (que les animations modifient) et le remet à zéro au changement d'état. Ce pas d'image est
   donc lui aussi dans le module partagé, et l'atelier simule le clip image par image depuis la pose de repos.
   *(appel de Claude)*
2. **Le déroulé dans le temps vient du vrai jeu**. L'atelier monte un `common_state::State` avec le système
   `character_behavior::Sys`, comme `common/systems/tests/character_state.rs` (fonctions `setup`, `create_entity`,
   `guerrier`, `appuyer`), équipe l'arme du jeu d'armes (`registre().jeu(id).armes`), pose les compétences
   (`IcebreakerCompetences::nouveau(classe, acquis)`), puis **appuie les vraies touches** (clic, clic maintenu,
   relâché, touches 1 à 3, ultime) et fait tourner le système à 60 images/s. Les états, durées, enchaînements et la
   vitesse du peuple sont donc ceux du jeu, sans rien recopier. *(appel de Claude)*
   Les ultimes sont définis par classe (`classes.ron`) : le catalogue les range sous la classe, tenus avec la première
   arme de la classe. *(appel de Claude)*
3. **Les modèles viennent du code du jeu** : `BodySpec::bone_meshes(&FigureKey, &manifests, ())` de
   `voxygen/src/scene/figure/load.rs`, appelé comme le fait `img_export.rs` (l. 222-370, `CharacterCacheKey::from`
   avec l'inventaire). Toutes les familles de corps y sont déjà : créatures et boss viendront sans toucher au
   chargement.
4. **Serveur `atelier-animations`** : crate `icebreaker-animations` à la racine (bibliothèque + bin), qui dépend de
   la bibliothèque `veloren-voxygen` (comme `img_export`), de `veloren-common`, `veloren-common-state`,
   `veloren-common-systems`, `veloren-common-ecs`, `icebreaker-coups`. Serveur HTTP à la main sur `TcpListener`,
   comme `icebreaker-salles/src/bin/atelier-donjon.rs`. Lancé par `.\icebreaker.ps1 animations`, port **8101**.
   Points JSON : `/catalogue`, `/modele`, `/clip`. Tout est calculé d'avance : la page lit sans aller-retour.
5. **Page three.js** (même import que `icebreaker-salles/web/donjon.html`) : listes peuple / sexe / arme / geste /
   niveau, lecture, pause, vitesse (0,1× à 1×), curseur image par image, caméra orbitale, deux vues côte à côte,
   hitboxes aux couleurs du jeu (jaune préparation, rouge frappe, bleu récupération, vert garde).
6. **Extensible** : un trait `FamilleDeCorps` (catalogue, modèle, clip) ; les humanoïdes en sont la première
   implémentation. Ajouter des créatures ou un boss = déplacer leur bloc de `figure/mod.rs` de la même façon et écrire
   une implémentation.
7. **Hitboxes de toutes les armes** (Flo) : nos coups GU par `icebreaker-coups/src/forme.rs` (comme
   `voxygen/src/scene/icebreaker_coups.rs`) ; les compétences de Veloren par leur `MeleeConstructor` (portée, angle)
   converti en zone, et la trajectoire des projectiles et des rayons.
8. **Toutes les variantes de niveau** (Flo) : niveau 1, 3 et 5 (`capacite: …_3/_5` de `jeux_armes`) quand la
   compétence change.

Laissé au constructeur : format exact du JSON, maillage des voxels côté page, tenue par défaut, disposition de la page.

## Tâches

Chaque tâche : commit en français sur `icebreaker-animations`, `git rebase master`, fusion en avance rapide depuis
`Veloren-test`, case cochée avec le hash et ce qui n'est pas vérifié en jeu. Premier build du worktree long (voxygen
demande cmake, ninja, python dans le PATH : mémoire `cmake-path`).

### Interfaces (partagées entre tâches)

```rust
// voxygen/src/scene/figure/icebreaker_pose.rs (AN.1, fait) : le bloc humanoïde du client, partagé.
pub struct ContextePose<'a> { character, character_activity, last_character: &Last<CharacterState>, inventory,
    physics, is_rider, is_volume_rider, scale: f32, rel_vel, ori: Quaternion<f32>, look_dir: Dir, move_dir, wall_dir,
    pos: (Vec3<f32>,), time: f32, dt_lerp: f32, outils: &OutilsEnMain, ability_id: Option<&str>, holding_lantern,
    back_carry_offset, position_entite: &dyn Fn(Uid) -> Option<Vec3<f32>> }
pub struct EtatPose { pub skeleton: CharacterSkeleton, pub state_time, pub last_ori, pub avg_vel, pub acc_vel, pub squash }
impl EtatPose { pub fn repos(holding_lantern: bool, back_carry_offset: f32) -> Self;
                pub fn finir_image(&mut self, ori, dt: f32, state_animation_rate: f32, scale: f32); }
pub fn pas_humanoide(state: &mut EtatPose, ctx: &ContextePose, skeleton_attr: &SkeletonAttr) -> f32; // rend le rate
pub fn outils_en_main(inv) -> OutilsEnMain; pub fn ability_id(cs, inv); pub fn move_dir(ori, vel);
pub fn tient_lanterne(…) -> bool; pub fn back_carry_offset(inv) -> f32;

// icebreaker-animations/src/banc.rs (AN.1, fait) : un humanoïde joué par le vrai système de combat.
impl Banc { pub fn nouveau(peuple: Species, sexe: BodyType, classe: &str, jeu: &str, niveau: u8) -> Self;
            pub fn appuyer(&mut self, InputKind); pub fn relacher(&mut self, InputKind);
            pub fn image(&mut self);          // 1/60 s de combat puis la pose du client (`banc.pose`)
            pub fn etat(&self) -> CharacterState; pub pose: EtatPose; pub dt_lerp: Option<f32> }

// icebreaker-animations/src/lib.rs (AN.2 à AN.4)
pub enum Geste { Enchainement { touche: InputKind, coups: u8 }, Maintenu { touche: InputKind, secondes: f32 },
                 GardePuis { touche: InputKind }, Competence { touche: usize }, Ultime }
pub struct Requete { pub peuple: Species, pub sexe: BodyType, pub jeu: String, pub geste: Geste, pub niveau: u8 }
pub struct Image { pub os: [[f32; 16]; MAX_BONE_COUNT], pub phase: Option<StageSection>, pub etat: String, pub zone: Option<Zone> }
pub struct Clip { pub images_par_seconde: u32, pub images: Vec<Image> }
pub fn simuler_clip(requete: &Requete) -> Clip;                 // AN.2
pub fn catalogue() -> Catalogue;                               // AN.3
pub fn modele(peuple: Species, sexe: BodyType, jeu: &str) -> Modele; // AN.3 : voxels colorés et décalage par os
pub trait FamilleDeCorps { fn catalogue(&self) -> Catalogue; fn modele(&self, …) -> Modele; fn clip(&self, …) -> Clip; }
```

- [x] **AN.0 — essai (jetable)** : réussi (2026-12-04). Le crate dépend de la bibliothèque `veloren-voxygen` et
  charge les os d'un orc grande épée en main hors du rendu (`bone_meshes`, comme `img_export`) ; le banc
  `State` + `character_behavior` joue les vrais gestes : grande épée clic gauche (`IcebreakerCoups` préparation
  32 images, frappe 14, récupération 39), hache touche 1 (`ComboMelee2`, plus court au niveau 5), garde tenue,
  arc tenu (tirs répétés comme en jeu). Pour AN.2 : l'entité doit avoir `ActiveAbilities` (sinon l'arc ne tire
  pas), `Combo`, `IcebreakerCompetences::nouveau(classe, Acquis::complet(classe, niveau))` (la fiche du lieu
  d'entraînement : tous les jeux, niveau voulu), la classe du jeu d'armes (archer pour l'arc), `PhysicsState` au
  sol, l'état `Wielding`, la ressource `EventBus<ChangeStanceEvent>`. Os des humanoïdes : 16, vides sans armure
  (épaules) ; arme principale à l'indice 12.
  Le squelette du crate est committé : 9fe7057f34.
- [x] **AN.1 — le bloc humanoïde dans `icebreaker_pose.rs`** (2026-12-04) : déplacé tel quel (comparé au caractère
  près, espaces ignorés) dans `pas_humanoide`, avec les armes tenues, la lanterne, le dos et l'avance du temps
  d'état ; banc d'essai `icebreaker-animations/src/banc.rs` et 4 tests (`tests/pose.rs`). Client et lieu
  d'entraînement lancés sans les mains : personnage affiché, grande épée et épée-bouclier en main, au repos ; les
  coups ne sont pas vus en jeu (« À vérifier en jeu »). 948f6bcce1.
- [x] **AN.2 — `simuler_clip`** (2026-12-04, agent) : `src/simulation.rs` (`Geste`, `Requete`, `Image`, `Clip`), les
  gestes joués en vraies touches sur le banc, 16 matrices d'os par image (`Banc::os`, même base que
  `FigureState::update`) ; vitesse du peuple appliquée par le jeu lui-même. 5 tests (`tests/clip.rs`). Le jeu
  enchaîne depuis la frappe : pas de récupération entre deux coups enchaînés. 72f5222635.
- [x] **AN.3 — catalogue et modèle** (2026-12-04, agent) : `src/catalogue.rs` (7 jeux, gestes de base tirés du jeu de
  coups, 4 compétences par jeu avec les niveaux où la capacité change, ultimes sous la classe, 6 peuples, 2 sexes),
  `src/modele.rs` (voxels colorés par os, `bone_meshes`), trait `FamilleDeCorps` (`src/famille.rs`) ; une compétence
  ou un ultime est placé sur sa touche avant de jouer. Le banc donne un combo de 1 (l'aura du sceptre en demande).
  5 tests (`tests/catalogue.rs`), toute la liste jouée en 0,6 s. d547fdad18.
- [x] **AN.4 — serveur et hitboxes GU**. `src/bin/atelier-animations.rs` (port 8101, réglage en tête comme
  l'atelier du donjon), `/catalogue`, `/modele?…`, `/clip?…` en JSON, `/` sert `web/animations.html`. Zone GU de
  chaque image depuis `icebreaker-coups` (même calcul que `voxygen/src/scene/icebreaker_coups.rs`, en sortir la
  fonction si elle n'y est pas déjà pure). Commande `animations` dans `icebreaker.ps1` (ValidateSet + bloc comme
  `donjon-atelier`). Tests : `zone_presente_pendant_la_frappe_gu` ; requête HTTP mal formée → 400, pas de panique
  (`requete_inconnue_400`). Fait : `/catalogue`, `/modele`, `/clip` (zone GU, capacité jouée), niveau borné ;
  la feature `plugins` est toujours active (State::new). Page minimale ; vraie page en AN.6. 0da8dd17e9, e2bd7c8f5b.
- [x] **AN.5 — hitboxes des compétences de Veloren**. Mêlée : portée et angle du `MeleeConstructor` de l'état
  courant, posés comme le fait le système de mêlée ; projectiles : trajectoire au lancement ; rayons : longueur et
  angle. Tests : `zone_hache_pendant_la_frappe` ; `arc_donne_une_trajectoire`. Fait : zones lues sur l'entité
  (`Melee`, `Beam`, `ShootEvent`), trajectoire par `integrate_forces` du jeu (rendue publique). Arc sans le rayon de
  la cible ; cône du rayon en lignes droites (le jeu teste une courbe). 2ded5c6b4a, d570086c5c.
- [x] **AN.6 — la page**. `icebreaker-animations/web/animations.html` + `.js` : listes, lecture, pause, vitesse
  0,1× à 1×, image par image (flèches), caméra orbitale, os en cubes de voxels (un `InstancedMesh` par os), phase et
  état écrits, hitboxes aux couleurs du jeu. Pas de TDD ; vérifier par captures Edge headless (mémoire `page-web-cdp`)
  sur 3 armes × 2 peuples. Lignes dans `CLAUDE.md` (Commandes) et `docs/icebreaker/README.md`. Fait : captures
  orc/elfe × grande épée, épée-bouclier, arc en frappe, sans erreur de console ; le niveau est dans la liste des
  gestes. Non vu : lecture en temps réel, zones de mêlée et de rayon à l'écran, raccourcis clavier. 9ef65df7f7.
- [x] **AN.7 — côte à côte et wiki**. Deux vues synchronisées (même temps), page `docs/icebreaker/wiki/animations.md`
  avec captures. Comparaison finale avec le vrai client (voir Vérification). Fait : case « Comparer » (même temps,
  même caméra), page wiki et 4 captures. Vrai client (hache, touche 1) : pose voisine, mais angles et tenues
  différents, comparaison faible ; lecture en temps réel de la seconde vue non regardée. 59a66d4f4d.
  Revue finale : physique du jeu sur le banc, clip qui part arme sortie, seule l'image testée d'une mêlée en vif,
  trajectoire gardée, retour en garde montré (66d50f54c9, 7191f254ed).
- [x] **AN.8 — restes de la revue finale** (accord de Flo, 2026-12-04). Fait : `suivre_vitesse` partagée (le jeu
  l'appelle, comportement identique), `melee::Sys` tourne sur le banc (une image vive par coup, à l'image qui suit
  l'apparition du `Melee`, comme le jeu), capsule de `body.collider()`. 1eff747826, 3a6462d24a. (1) `EtatPose::suivre_vitesse` recopie la
  formule `avg_vel`/`acc_vel` de `FigureState::update` : en faire une fonction pure de `icebreaker_pose.rs` que le jeu
  appelle aussi. (2) Coups enchaînés de Veloren (`ComboMelee2`) : le 2e coup remplace le `Melee` sans le retirer, la
  zone n'y est jamais « testée » ; prendre le signal du jeu (faire tourner `melee::Sys` sur le banc) ; test : une
  image testée par coup. (3) Capsule du banc : `body.collider()` au lieu d'une copie. Mineurs : `tests/physique.rs`
  sans `mettre_en_place()`, tests `jouer`/rayon qui partent en l'air.
- Plus tard (idée, `IDEES.md`) : créatures par famille de corps, boss.

## Points à surveiller en revue

- Un geste qui ne part pas (pas d'endurance, arme pas sortie, recharge) donnerait un clip vide ou de repos : le banc
  donne l'endurance pleine et sort l'arme avant ; `chaque_geste_du_catalogue_donne_un_clip` le couvre.
- Garde tenue sans fin : le geste `Maintenu` relâche après `secondes` ; sans ça le plafond de 10 s coupe.
- Changement d'état au milieu d'un enchaînement (remise à zéro de `state_time`) : c'est ce qui fait la fidélité ;
  couvert par `phases_dans_l_ordre`.
- Proportions des peuples : la base de `compute_matrices` doit prendre l'échelle du corps comme
  `FigureState::update`, sinon nain et orc ont la même taille ; vérifier à l'œil en AN.6.
- Tenue : sans armure, certains os sont vides (épaules) ; la page ne doit pas planter sur un os vide.

## Vérification

- `cargo test -p icebreaker-animations` (les tests `icebreaker_pose_*` sont dans `icebreaker-animations/tests/pose.rs`, pas dans voxygen) et `cargo check -p veloren-voxygen`.
- `.\icebreaker.ps1 animations`, http://localhost:8101 : chaque arme sur deux peuples ; captures Edge headless.
- Comparaison avec le jeu : `.\icebreaker.ps1 entrainement`, même arme et même geste, captures du vrai client sans les
  mains (`ICEBREAKER_AUTO_*`, `touche 1`) à côté de l'image de l'atelier au même instant.
