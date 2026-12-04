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

1. **Une seule source pour « quelle animation, avec quels paramètres »**. Le bloc `Body::Humanoid` de
   `voxygen/src/scene/figure/mod.rs` (l. 1443 à ~2345 : choix de l'animation selon le `CharacterState`, calcul de
   `progress`, `stage_section`, `ability_info`, main du bouclier GU.7…) est sorti dans un module
   `voxygen/anim/src/icebreaker_pose.rs`. Le jeu l'appelle (le branchement dans `figure/mod.rs` devient mince),
   l'atelier aussi. Un `ContextePose` regroupe ce que le jeu tire de l'ECS : vitesse, orientation, regard, au sol /
   dans l'eau / monté, mains, lanterne.
   « Exactement pareil » = la pose **vue par le joueur** : le jeu lisse chaque image vers la pose cible
   (`figure/mod.rs:2335`, `lerp` avec `15*dt`), avance `state_time` selon `state_animation_rate` (que les animations
   modifient) et le remet à zéro au changement d'état. Ce pas d'image (cible, lissage, temps) est donc lui aussi dans
   le module partagé, et l'atelier simule le clip image par image depuis la pose de repos. *(appel de Claude)*
2. **Le déroulé dans le temps vient du vrai état**. L'atelier fabrique le `CharacterState` du coup comme le jeu
   (`TryFrom<(&CharacterAbility, AbilityInfo, &JoinData)>`, `common/src/comp/ability.rs:2566` ; pour nos coups,
   `CharacterState::IcebreakerCoups` piloté par `icebreaker-coups`) et le fait avancer par son propre `behavior()`.
   Le `JoinData` (`common/src/states/behavior.rs:136`) demande un petit `World` specs : l'atelier en monte un minimal.
   La vitesse du peuple (`coups/peuples.ron`) s'applique comme en jeu. *(appel de Claude)*
   Les ultimes sont définis par classe (`abilities/<classe>/ultimes/`, `classes.ron`) : le catalogue les range sous
   la classe, tenus avec la première arme de la classe. *(appel de Claude)*
3. **Les modèles viennent des vrais manifestes** (`assets/voxygen/voxel/humanoid_*_manifest.ron`, armes comprises)
   par la même logique que `voxygen/src/scene/figure/load.rs` (`HumSpec`, `common::figure`). La partie qui produit
   les `Segment` par os est rendue appelable hors du rendu ; le maillage GPU reste dans voxygen.
4. **Serveur `atelier-animations`** (crate `icebreaker-animations` ; dépend de `veloren-voxygen-anim`,
   `veloren-common`, `icebreaker-coups`), lancé par `.\icebreaker.ps1 animations`, port **8101**. Points JSON :
   `/catalogue` (familles, peuples, sexes, armes, coups et phases), `/modele` (voxels colorés de chaque os, décalage
   d'os), `/clip` (suite des matrices d'os échantillonnée sur tout le coup, avec la phase et la zone de touche de
   chaque image). Tout est calculé d'avance : la page lit sans aller-retour.
5. **Page three.js** (même import que les autres ateliers) : listes peuple / sexe / arme / coup / niveau, lecture,
   pause, vitesse (0,1× à 1×), curseur image par image, caméra orbitale, deux vues côte à côte (deux peuples ou deux
   coups), hitboxes aux couleurs du jeu (jaune préparation, rouge frappe, bleu récupération, vert garde).
6. **Extensible** : côté serveur, un trait `FamilleDeCorps` (catalogue, modèle, clip) ; les humanoïdes en sont la
   première implémentation. Ajouter des créatures ou un boss = sortir leur bloc de `figure/mod.rs` de la même façon et
   écrire une implémentation.
7. **Hitboxes de toutes les armes** (Flo) : nos coups GU par `icebreaker-coups/src/forme.rs` ; les compétences de
   Veloren par leur `MeleeConstructor` (portée, angle) converti en zone, et la trajectoire des projectiles et des
   rayons. Calculées côté serveur, envoyées avec chaque image.
8. **Toutes les variantes de niveau** (Flo) : niveau 1, 3 et 5 (`capacite: …_3/_5` de `jeux_armes`) quand la
   compétence change.

Laissé au constructeur : format exact du JSON, pas d'échantillonnage, maillage des voxels côté page, tenue par
défaut, disposition de la page.

## Tests (décision 0023)

- Module partagé : pour un état donné, il choisit la même animation que l'ancien code (coup GU vertical, lourd, garde
  au bouclier en main gauche, une compétence de hache de Veloren).
- Serveur : même requête → même clip ; chaque coup du catalogue donne un clip non vide dont les phases suivent l'ordre
  préparation → frappe → récupération ; la durée du clip est celle des données (vitesse du peuple comprise).
- Pas de TDD pour le rendu de la page.

## Tâches

- [ ] **AN.0 — essai (jetable)** : construire hors ECS le `CharacterState` d'une compétence de hache et d'un coup GU
  (un `JoinData` minimal est-il fabricable ?) et charger les `Segment` d'un humanoïde sans renderer. Si l'un bloque,
  revenir à l'équipe avant la suite.
- [ ] **AN.1** : sortir le choix de la pose humanoïde (et le pas d'image) dans `voxygen/anim/src/icebreaker_pose.rs`,
  le jeu l'utilise ; tests d'équivalence ; vérifier en jeu que rien n'a bougé (lieu d'entraînement, chaque arme).
- [ ] **AN.2** : chargement des modèles humanoïdes (peuple, sexe, arme) hors du rendu, réutilisé par voxygen.
- [ ] **AN.3** : serveur `atelier-animations` (catalogue, modèle, clip) ; tests du clip.
- [ ] **AN.4** : hitboxes des compétences de Veloren (mêlée convertie, projectiles, rayons).
- [ ] **AN.5** : page three.js (lecture, ralenti, image par image, caméra, hitboxes), commande
  `icebreaker.ps1 animations`, ligne dans `CLAUDE.md` et `README.md`.
- [ ] **AN.6** : deux vues côte à côte ; page wiki courte avec captures.
- Plus tard (idée) : créatures par famille de corps, boss.

## Vérification

- `cargo test -p icebreaker-animations` et les tests du module partagé.
- `.\icebreaker.ps1 animations`, http://localhost:8101 : chaque arme sur deux peuples ; captures Edge headless.
- Comparaison avec le jeu : `.\icebreaker.ps1 entrainement`, même arme et même coup, captures du vrai client sans les
  mains (`ICEBREAKER_AUTO_*`, `touche 1`) à côté de l'image de l'atelier au même instant.
