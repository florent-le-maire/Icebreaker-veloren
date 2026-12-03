# Jalon GU — Le guerrier « à la FromSoftware »

*Plan validé par Flo le 2026-12-03.* Worktree `Veloren-guerrier`, branche `icebreaker-guerrier`. Décision `0027`.

> Pour un agent : exécuter tâche par tâche (skill `superpowers:executing-plans` ou `subagent-driven-development`),
> en TDD là où c'est indiqué ; cases `- [ ]` à cocher avec le hash.

## Pourquoi

Les coups du guerrier sont aujourd'hui les capacités de Veloren : même cône de touche pour tous les coups (un slash
horizontal, un vertical et un estoc ne diffèrent que par l'animation), temps éparpillés entre `ComboMelee2`,
`ChargedMelee` et `BasicBlock`, coups des ennemis choisis par Veloren, rien pour voir la zone ni les phases d'un coup.
Flo veut un combat lisible façon FromSoftware : préparation, frappe, récupération nettes, zone qui suit la lame,
animations calées sur ces temps.

Décidé avec Flo (2026-12-03) :

- **Même jeu de coups partout** : un fichier par arme, joué par tout humanoïde (joueur ou ennemi de n'importe quel
  peuple), mis à l'échelle de sa taille ; un peuple peut changer quelques chiffres (vitesse, dégâts, portée).
- **Notre crate, les assets de Veloren** : modèles, sons, traînées, squelette, animations existantes comme base, calcul
  des dégâts, de la garde, de la parade et de la poussée.
- **Grande épée** : clic gauche = slash horizontal, slash horizontal retour, slash vertical ; clic droit maintenu =
  attaque lourde (l'endurance coule pendant le maintien, le coup part au relâchement, plus fort selon la charge).
- **Épée-bouclier** : clic gauche = slash gauche→droite, droite→gauche, estoc ; clic droit maintenu = garde (bouclier
  devant, coups de face pris sur l'endurance, déplacement ralenti) ; clic gauche en garde = poussée au bouclier.
- **La zone suit la lame** : pendant la frappe, l'arc se remplit du côté de départ vers l'autre ; un ennemi n'est
  touché qu'une fois par coup.
- **Mêmes règles d'endurance pour les PNJ** qui ont un jeu de coups (coups et garde, garde brisée quand elle est vide).
- **Debug** : la zone d'un coup, sa phase et ses temps, visibles en jeu.

Choix de l'agent (à corriger) : crate `icebreaker-coups` et données `assets/icebreaker/coups/` (`icebreaker_combat` et
`combat.ron` sont pris) ; le jeu de coups vient des mains tenues, pas de la classe ; les touches 1-2 et l'ultime du jalon A
ne changent pas ; coût de la garde = `cout_par_degat_pare` de `endurance.ron` ; la taille du corps est déjà appliquée
par Veloren (`scale`, `common/systems/src/melee.rs`), le peuple seul passe par nos chiffres ; Veloren garde le
déplacement des ennemis, nous choisissons le coup.

## Comment c'est fait

```
assets/icebreaker/coups/*.ron ──► icebreaker-coups (pur, testé) ◄── icebreaker-ia (choisir_coup)
                                       │
          common : CharacterAbility::IcebreakerCoups ─► CharacterState::IcebreakerCoups (fait tourner Deroule)
                                       │                       │ insère Melee { forme } ─► melee.rs : touche()
                                       │                       └ is_block / is_parry ─► combat.rs (EN.3)
          voxygen : animation du coup (progress = avancement de la phase) ; debug : zone_en_segments()
```

### Fichiers

- Créer `icebreaker-coups/` (crate pur, `serde` + `vek`, comme `icebreaker-ia`) :
  - `src/lib.rs` — réexports ; `src/donnees.rs` — format des fichiers et validation ; `src/forme.rs` — `touche`,
    `zone_en_segments` ; `src/deroule.rs` — machine à phases ; `src/peuple.rs` — `effectif`.
- Créer `assets/icebreaker/coups/{armes,peuples,grande_epee,epee_bouclier}.ron`.
- Créer `common/src/icebreaker_coups.rs` (chargement par `assets`, recherche du jeu selon les mains, construction du
  `Melee`) et `common/src/states/icebreaker_coups.rs` (l'état).
- Modifier (minces, « Icebreaker : … ») : `Cargo.toml` (membre), `common/Cargo.toml`, `common/src/comp/ability.rs`
  (variante, conversion en état, capacités), `common/src/comp/character_state.rs` (variante et ses `match`),
  `common/src/states/utils.rs` (`handle_ability`), `common/src/comp/melee.rs` (`forme`),
  `common/systems/src/melee.rs`, `common/src/combat.rs` (`block_strength`, filtre joueur EN.3),
  `common/src/icebreaker_endurance.rs`, `voxygen/src/scene/figure/mod.rs`, `voxygen/anim/src/character/`,
  `voxygen/src/scene/mod.rs`, `voxygen/src/hud/settings_window/interface.rs`, `voxygen/src/settings/interface.rs`,
  `icebreaker-ia/src/`, `server/src/sys/agent/icebreaker_ia.rs`, `server/src/icebreaker_arene.rs`,
  `assets/icebreaker/ennemis/`, `assets/icebreaker/jeux_armes/{grande_epee,epee_bouclier}.ron` (commentaire).

### Interfaces du crate (référence pour toutes les tâches)

```rust
// donnees.rs
pub struct JeuDeCoups { pub nom: String, pub leger: Vec<Coup>, pub lourd: Option<Charge>,
                        pub garde: Option<Garde>, pub depuis_garde: Option<Coup> }
pub struct Coup { pub nom: String, pub preparation: f32, pub frappe: f32, pub recuperation: f32,
                  pub enchainer: f32,            // fin de la fenêtre d'enchaînement, en s après la frappe
                  pub zone: Forme, pub degats: f32, pub equilibre: f32, pub poussee: f32,
                  pub endurance: f32, pub avance: f32, pub vitesse_deplacement: f32,
                  pub animation: Animation }
pub struct Animation { pub id: String, pub etape: u32 }   // id complet, ex. "common.abilities.sword.offensive_combo"
pub enum Sens { GaucheDroite, DroiteGauche }
pub enum Forme { Arc { portee: f32, angle: f32, hauteur: f32, sens: Sens },  // angle total en degrés
                 Bande { portee: f32, largeur: f32, hauteur: f32 },          // de haut en bas
                 Estoc { portee: f32, largeur: f32 } }                        // s'allonge vers l'avant
pub struct Charge { pub coup: Coup, pub charge_max: f32, pub endurance_par_seconde: f32, pub bonus_max: f32 }
pub struct Garde { pub angle: f32, pub vitesse_deplacement: f32, pub parade: f32 } // parade = fenêtre au lever (s)
pub struct Armes { pub jeux: Vec<(Mains, String)> }      // mains tenues → nom du jeu
pub struct Mains { pub droite: (String, String), pub gauche: Option<String> } // (outil, "One"/"Two"), outil gauche
pub struct Peuples { pub races: HashMap<String, Facteurs> }
pub struct Facteurs { pub vitesse: f32, pub degats: f32, pub portee: f32 }   // 1.0 par défaut
impl JeuDeCoups { pub fn valider(&self) -> Result<(), String>; }
impl Armes { pub fn jeu_pour(&self, droite: (&str, &str), gauche: Option<&str>) -> Option<&str>; }

// forme.rs — repère de l'attaquant : origine à ses pieds, regard = +y, haut = +z
pub struct Cible { pub pos: Vec3<f32>, pub rayon: f32, pub hauteur: f32 }  // relatif à l'attaquant
pub fn touche(forme: &Forme, avancement: f32, cible: &Cible) -> bool;     // part balayée de 0 à avancement (0..=1)
pub fn zone_en_segments(forme: &Forme, avancement: f32) -> Vec<(Vec3<f32>, Vec3<f32>)>;

// peuple.rs
pub fn effectif(coup: &Coup, f: &Facteurs) -> Coup;   // temps ÷ vitesse, dégâts × degats, portées × portee

// deroule.rs
pub enum Phase { Preparation, Frappe, Recuperation, Charge, Garde, Fini }
pub enum Action { Leger(usize), Lourd, Garde, DepuisGarde }
pub struct Entrees { pub primaire: bool, pub secondaire: bool, pub endurance: f32 }
pub enum Evenement { FrappeCommence, FrappeFinie, Enchaine(usize), Relache { charge: f32 },
                     Payer(f32), GardeLevee, GardeBaissee }
pub struct Deroule { pub action: Action, pub phase: Phase, pub temps: f32, pub charge: f32, /* … */ }
impl Deroule {
    pub fn commencer(jeu: &JeuDeCoups, secondaire: bool, endurance: f32) -> Option<Deroule>; // false → Leger(0), true → Lourd ou Garde ; None si endurance <= 0
    pub fn avancer(&mut self, jeu: &JeuDeCoups, dt: f32, e: &Entrees) -> Vec<Evenement>;
    pub fn coup<'a>(&self, jeu: &'a JeuDeCoups) -> Option<&'a Coup>;
    pub fn avancement(&self, jeu: &JeuDeCoups) -> f32;   // 0..=1 dans la phase courante
}
```

## Réglages de départ (à jouer, pas à tester)

Grande épée : slashes 0,45 / 0,20 / 0,55 s (vertical 0,60 / 0,15 / 0,70), arc 160° portée 3,2 ; lourd charge 1,2 s,
25 endurance/s, bonus 1,0. Épée-bouclier : slashes 0,30 / 0,15 / 0,40 s, arc 120° portée 2,4, estoc 4,0 × 0,6 ;
garde 120°, vitesse 0,5, parade 0,2 s ; poussée 0,25 / 0,15 / 0,45, arc 90° portée 1,8, poussée forte. Endurance par
coup 15 à 30. Les animations de base : `common.abilities.sword.offensive_combo` (étapes) pour les slashes,
`sword.basic_skewer` pour l'estoc, `hammer.basic_guard`/`shield.basic_guard` pour la garde ; slash vertical et
poussée : animations à nous (GU.6, GU.7).

## Tâches

- [x] **GU.0 Ouvrir la piste** — ce plan, la ligne du jalon dans `README.md`, la décision `0027`, les règles dans
  `design/combat.md` (§ « Sur Veloren » : coups, garde, poussée, zone qui suit la lame, PNJ et endurance).
  Fait : plan, décision 0027, règles GU-1 à GU-7 dans `design/combat.md`. (`f86ff09f`)

- [x] **GU.1 Le format des jeux de coups** (TDD) — crate `icebreaker-coups` (membre du workspace, dépendance de
  `common`), `donnees.rs`, `peuple.rs`, les quatre fichiers RON avec les réglages de départ.
  Tests : `grande_epee_et_epee_bouclier_se_chargent` (lit les vrais fichiers, `valider` OK, 3 coups légers chacun,
  lourd pour la grande épée, garde et `depuis_garde` pour l'épée-bouclier) ; `valider_refuse_un_temps_nul` ;
  `valider_refuse_un_enchainement_vide` ; `armes_trouve_le_jeu_selon_les_mains` (`("Sword","Two")`, aucune →
  `grande_epee` ; `("Sword","One")`, `Shield` → `epee_bouclier` ; `("Axe","Two")` → `None`) ;
  `un_peuple_plus_lent_allonge_les_temps` (vitesse 0,8 → préparation ÷ 0,8) ; `race_absente_vaut_un`.
  Fait : 9 tests verts. (`c7245cff`)

- [x] **GU.2 La zone qui suit la lame** (TDD, `forme.rs`).
  Tests (règle citée : « la zone suit la lame, un slash gauche→droite atteint d'abord l'ennemi à gauche ») :
  `slash_gauche_droite_touche_la_gauche_avant_la_droite` (cible à −60° touchée à 0,25, cible à +60° pas encore,
  toutes deux à 1,0) ; `slash_droite_gauche_inverse` ; `arc_ne_touche_pas_au_dessus` (cible 3 blocs plus haut) ;
  `arc_ne_touche_pas_derriere` ; `bande_est_etroite_et_haute` (cible à 1,5 sur le côté pas touchée, cible haute
  touchée) ; `estoc_touche_loin_et_etroit` (portée 4 touchée à 1,0, pas à 0,3 ; décalée de 1 sur le côté jamais) ;
  `gros_corps_touche_plus_tot` (rayon de la cible compté) ; `segments_suivent_l_avancement` (à 0,5 l'arc dessiné
  couvre la moitié de l'angle).
  Fait : 10 tests verts. (`23789a38`)

- [x] **GU.3 Le déroulé d'un coup** (TDD, `deroule.rs`). Règles : phases dans l'ordre ; un clic pendant la frappe ou
  la fenêtre `enchainer` lance le coup suivant après la frappe ; après le dernier coup on repart du premier ; lourd :
  l'endurance coule de `endurance_par_seconde` tant que le clic droit est tenu, le coup part au relâchement, quand la
  charge atteint `charge_max` ou quand l'endurance est vide ; garde : tenue tant que le clic droit l'est ; clic gauche
  en garde → `DepuisGarde`.
  Tests : `phases_dans_l_ordre` ; `clic_pendant_la_frappe_enchaine` ; `clic_trop_tard_n_enchaine_pas` ;
  `troisieme_coup_revient_au_premier` ; `relacher_le_clic_droit_fait_partir_le_coup` (charge = temps tenu /
  `charge_max`) ; `l_endurance_coule_pendant_le_maintien` (événements `Payer` dont la somme vaut
  `endurance_par_seconde × temps`) ; `endurance_vide_fait_partir_le_coup` ; `charge_plafonnee` ;
  `garde_tenue_tant_que_clic_droit` ; `clic_gauche_en_garde_pousse` ; `endurance_vide_pas_de_coup` (règle EN : un coup part
  tant qu'il reste de l'endurance ; `commencer` avec 0 → `None`, avec 1 → un coup).
  Fait : 15 tests verts. (`97a282f0`)

- [x] **GU.4 Le jeu de coups en jeu** — `common/src/icebreaker_coups.rs` (charge `coups/*` par `assets`,
  `jeu_en_main(inventory) -> Option<Arc<JeuDeCoups>>`), `CharacterAbility::IcebreakerCoups { jeu: String }` rendu par
  `handle_ability` pour Primary/Secondary quand les mains ont un jeu (avant `activate_ability`, comme
  `icebreaker_competences::resoudre`), `CharacterState::IcebreakerCoups(states::icebreaker_coups::Data)` dans tous les
  `match` de `character_state.rs` (et les 7 autres fichiers qui nomment `RiposteMelee` : `stats.rs`, `attack.rs`,
  `entity_manipulation.rs`, `figure/mod.rs`, `combat.rs`, `ability.rs`). L'état : fait tourner `Deroule` ; au
  `FrappeCommence` insère `Melee { sustained: true, forme: Some((forme, avancement)), .. }` (dégâts `Slash`/`Stab`
  selon la forme, poise, knockback `Away` de `poussee`) et le met à jour chaque tick ; le retire à `FrappeFinie` ;
  `Payer` passe par `IcebreakerEndurance::payer_coup`. `stage_section`/`durations`/`timer` rendus pour que `coup_arme()`
  de l'IA marche. Garde : `is_block`/`is_parry` (parade pendant `parade` s au lever), `block_angle`, `AbilityMeta` avec
  `BLOCKS | PARRIES` ; `block_strength` (`combat.rs`) reçoit un bras pour l'état. Déplacement : `vitesse_deplacement`
  du coup ou de la garde, `avance` en élan au début de la frappe. `melee.rs` : si `forme` est présente, la ligne « hit »
  utilise `icebreaker_coups::touche` (cible mise dans le repère de l'attaquant) à la place du cône.
  Test (pas de TDD dans Veloren, logique déjà testée) : `cargo test -p veloren-common icebreaker_coups`
  (`jeu_en_main` trouve la grande épée pour `common.items.weapons.sword.starter` à deux mains). Vérifier : serveur
  `entrainement` lancé, client texte `/entrainement arme grande_epee`, `!frapper`, `!etat` (état `IcebreakerCoups`,
  endurance qui baisse) ; mannequin touché.
  Fait : vérifié au client texte (coups, endurance, mannequins touchés une fois par coup, garde) ; `avance` divisée par 4. Non vu en jeu : élan, ralentissement et garde contre un vrai coup, poussée. (`8426cabc`)

- [x] **GU.5 Voir les coups** — réglage client `icebreaker_zones_coups` (case « Zones des coups » sous « hitboxes »,
  onglet Interface) ; commande `/entrainement coups` qui la bascule (côté client si possible, sinon message
  serveur). `voxygen/src/scene/mod.rs`, à côté de `maintain_debug_hitboxes` : pour chaque entité en `IcebreakerCoups`,
  `zone_en_segments` → `DebugShape::Line` ; jaune préparation (zone entière), rouge frappe (part balayée), bleu
  récupération, vert garde (angle couvert) ; cible touchée en blanc 0,2 s. Au-dessus de la tête (`hud/overhead.rs`) :
  « nom — phase — 120/450 ms — enchaîner ». Pas de TDD (rendu). Vérifier : client lancé (avec l'accord de Flo),
  `/time_scale 0.2`, capture de chaque coup des deux armes.
  Fait : zones et texte au-dessus de la tête avec la case « Afficher les hitboxes » existante (pas de case ni de commande à part, pas de flash blanc) ; `texte_debug` testé. Non vu en jeu : tout le rendu (client non ouvert). (`7715a2d3`)

- [x] **GU.6 Animations de la grande épée** — `figure/mod.rs` : `CharacterState::IcebreakerCoups` → `MultiAction`
  (léger, `current_action = etape`) ou `BasicAction` (lourd), `ability_id = animation.id`, `stage_section` et
  `progress = avancement` lus dans `Deroule`. Le slash retour reprend l'étape miroir ; slash vertical : nouvelle
  branche dans `multi.rs` (`"icebreaker.coups.grande_epee.vertical"`), lame levée en préparation, abattue pendant la
  frappe. Vérifier en jeu avec les zones de GU.5 : la lame passe dans la zone rouge au moment où elle s'allume.
  Fait : slash vertical à nous (`multi.rs`) ; sens des deux slashes alignés sur `basic_double_slash` (gauche→droite puis retour) ; lourde = tournoiement (`cleaving_spiral_slash`, zone 360°). Non vu en jeu : tout le rendu. (`342f21f9`)

- [x] **GU.7 Animations de l'épée-bouclier** — slashes et estoc sur les animations Veloren, garde
  (`shield.basic_guard`, tenue), poussée (nouvelle branche `"icebreaker.coups.epee_bouclier.poussee"` : bouclier
  projeté vers l'avant). Même vérification.
  Fait : slashes `basic_cross_cut`, estoc `basic_skewer`, garde `shield.basic_guard` côté bouclier (main forcée à `OffHand`), poussée à nous (`multi.rs`). Non vu en jeu : tout le rendu. (`66dfde6d`)

- [x] **GU.8 Les peuples** — `effectif` appliqué au coup selon `humanoid::Species` (clé `"orc"`, `"nain"`… comme
  `races.ron`) ; `peuples.ron` de départ (orc plus lent et plus fort, elfe plus rapide). Test :
  `cargo test -p veloren-common icebreaker_coups_peuple` (un orc a un coup plus long qu'un humain). Vérifier : deux
  ennemis côte à côte en `/entrainement`, zones visibles.
  Fait : `JeuDeCoups::pour_peuple` (TDD), registre par (jeu, peuple), l'état garde le peuple du porteur. Non vu en jeu : deux peuples côte à côte (à voir avec les ennemis de GU.9). (`d30a3b5a`)

- [x] **GU.9 L'IA joue les mêmes coups** (TDD dans `icebreaker-ia`) — `combat::choisir_coup(obs, jeu) ->
  Option<Entree>` (`Entree::{Leger, Lourd, Garde, Pousser}`) : rien hors de portée du premier coup ; léger à portée ;
  lourd si la cible est loin dans la portée du lourd ou en garde ; poussée si on est en garde et la cible à portée ;
  garde si un coup arrive et que le profil `pare` ; rien si l'endurance est sous le coût. `Observation` gagne
  `endurance` et `cible_en_garde`. Tests : `hors_de_portee_pas_de_coup`, `a_portee_coup_leger`,
  `cible_en_garde_lourd_ou_poussee`, `sans_endurance_rien`. Branchement : `icebreaker_ia.rs` garde `attack()` pour le
  déplacement, retire Primary/Secondary des agents à jeu de coups, pousse l'entrée choisie (secondaire tenue pour le
  lourd et la garde) ; `coup_arme()` lit `IcebreakerCoups`. Endurance des PNJ : `IcebreakerEndurance` s'applique aux
  porteurs d'un jeu de coups (`est_joueur || jeu_en_main`), y compris la garde de `combat.rs` (test
  `pnj_en_garde_sans_endurance_garde_brisee` dans `icebreaker_endurance`). Ennemis : les guerriers des 6 races
  reçoivent grande épée ou épée-bouclier (`assets/icebreaker/ennemis/`). Vérifier : `/entrainement scene duel`,
  `/entrainement ia`, client texte.
  Fait : `choisir_coup` (4 tests), branchement serveur, endurance des PNJ, guerriers à grande épée ou épée-bouclier ;
  vu au client texte (scène `duel` : l'orc joue `IcebreakerCoups` et touche). Non vu : un ennemi à bouclier qui garde
  et pousse, deux peuples côte à côte. (`05b05593`)

- [x] **GU.10 Équilibrage et wiki** — le classeur lit les jeux de coups (onglet Combat : dégâts, temps total, coups
  par seconde, endurance par coup) ; `docs/icebreaker/wiki/combat.md` et `classes.md` ; commentaires des
  `jeux_armes` mis à jour ; `/entrainement arme` affiche le jeu de coups ; ligne CLAUDE.md « Commandes ».
  Fait : tableau « Jeux de coups » sous les compétences de l'onglet Combat (temps seul et en enchaînement, dégâts,
  endurance, DPS) ; `/entrainement arme` dit les clics (vu au client texte). Reste : l'onglet Ennemis compte encore le
  guerrier ennemi avec les capacités de Veloren. (`4e579986`)

Retours de Flo après essai (2026-12-03) : grande épée validée ; deux retouches.

- [x] **GU.11 Attaque lourde verticale** — le coup chargé de la grande
  épée part du haut, derrière la tête, et s'abat verticalement : zone `Bande` (au lieu de l'arc à 360°), animation à
  nous `icebreaker.coups.grande_epee.lourd` dans `basic.rs` (préparation : la lame monte derrière la tête ; charge :
  elle y reste, le corps se tend ; frappe : abattue droit devant). Chiffres (dégâts, charge, endurance) inchangés.
  Pas de TDD (rendu, valeurs). Vérifier : compiler, lieu d'entraînement qui démarre ; rendu à voir par Flo.
  Fait : zone Bande 3,8 × 1,3, animation à nous ; client compilé, fichier chargé au lieu d'entraînement (client
  texte). Non vu en jeu : tout le rendu. (`4d7b8586`)

- [x] **GU.12 Slashes de l'épée-bouclier plus horizontaux** — les deux premiers coups (aujourd'hui
  `sword.basic_cross_cut`, en diagonale) passent à plat : d'abord `sword.basic_double_slash` en main droite (RON
  seul), sinon une animation à nous. L'estoc ne change pas, les zones non plus.
  Fait : `basic_double_slash` en main droite (RON seul) ; lieu d'entraînement relancé, fichier chargé. Non vu en jeu :
  le rendu (à plat assez ? sinon animation à nous). (hash dans le commit suivant)

## Points à surveiller (non couverts par un test)

1. **Coup interrompu** (roulade, étourdissement, mort pendant la frappe) : le `Melee` doit disparaître, aucune touche
   après — GU.4 : Veloren le retire déjà quand l'état n'est plus une attaque (`character_behavior.rs:168`) ; l'état
   le retire lui-même en récupération. Vérifier au client texte (`!frapper` puis roulade).
2. **Changer d'arme pendant un coup** : le coup en cours finit avec l'ancien jeu (le jeu est gardé dans l'état) — GU.4.
3. **Temps ralenti / tick long** (`/time_scale`, serveur en retard) : un `dt` qui saute toute la frappe touche quand
   même (le balayage teste la zone de l'avancement précédent à l'actuel) — GU.2, test `grand_pas_touche_quand_meme`.
4. **Garde contre un coup de dos** : pas protégé, l'endurance ne bouge pas — GU.4 (repris de `block_angle`).
5. **Arme sans jeu de coups** (hache, marteau, arc, bâton) : combat Veloren inchangé — GU.4, test
   `jeu_en_main` → `None` pour la hache.

## Vérification

`cargo test -p icebreaker-coups -p icebreaker-ia`, `cargo test -p veloren-common icebreaker`, serveur
`--features plugins` et client compilés, `icebreaker.ps1 entrainement` démarre sans erreur. Ce qui n'est pas vu dans le
vrai client va dans « À vérifier en jeu » de `PLAN.md`.
