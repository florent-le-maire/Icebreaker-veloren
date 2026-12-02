# Jalon IN — Une instance par expédition

*Plan validé par Flo le 2026-12-02.* Worktree `Veloren-instances`, branche `icebreaker-instances`. Décision :
`decisions/0025-une-instance-par-expedition.md`.

## Pourquoi

La campagne pose 7 emplacements sur une carte de 4 km (`0016`) : nombre de lieux et de groupes borné, lieux
plafonnés (donjon ~900 blocs, grotte 560), et à l'arrivée on voit le monde se construire. Flo veut un système qui
passe à l'échelle, sans chercher à économiser l'effort.

## Comment c'est fait

**Un serveur village permanent et un serveur d'instance par expédition.** Le village écrit un **contrat** ; un
**orchestrateur** lance une instance sur un port libre ; le client change de serveur derrière un écran de
chargement ; l'instance rend un **résultat** que le village applique, puis elle est détruite. Même code en solo, en
LAN et en ligne.

| Étape | Ce que le joueur voit | Village | Orchestrateur | Instance |
|---|---|---|---|---|
| Choix | La carte du départ, « Partir » | Écrit le contrat | — | — |
| Compte à rebours | Le village, le décompte | Prévient le groupe | Lance l'instance avec le contrat | Tire le lieu, génère les tronçons de l'arrivée |
| Départ | Fondu, écran de chargement | Sauve les personnages, envoie le voyage | Répond « prête », donne l'adresse | Charge les personnages |
| Arrivée | Le voile se lève sur un lieu construit | Fait vivre le village | Surveille | Fait tourner l'expédition |
| Retour | Fondu, écran de chargement | Recharge les personnages, applique le résultat | Détruit l'instance vide | Écrit le résultat |

Dans l'instance : d'abord un monde générique relu d'un fichier avec un seul emplacement (le code du lieu seul et de
la remise à neuf), à terme un monde qui n'est que le lieu (IN.9).

Ce qu'on réutilise :

- **Voyage entre serveurs** (V.8) : `ServerGeneral::IcebreakerTravel`, reconnexion avec le même personnage
  (`voxygen/src/session/mod.rs`, `voxygen/src/icebreaker.rs`), écrans d'étape. Jamais vu de bout en bout en jeu.
- **Lieu seul** : `icebreaker.ps1 donjon -Site …`, `ensure_running` (`server/src/icebreaker_expedition.rs`).
- **Dossier de partie commun** (`ICEBREAKER_CAMPAIGN_DIR`) : aucun verrou aujourd'hui, le dernier qui écrit gagne.
- **Tirage d'un plan** : `world::icebreaker::regenerate_slot` ; la sorte, la place et l'emprise du site sont figées
  à la création du monde, la graine est tirée au hasard.
- **Pré-génération** : `create_persister` (`server/src/state_ext.rs`), aujourd'hui au centre de la carte seulement.

## Tâches

- [x] **IN.0 Décision et plan** — décision `0025`, ce plan, ligne du README, architecture de `PLAN.md`. Docs
  seulement. — aa9efcc4f1
- [x] **IN.1 Mesures** — une instance démarre en 0,5 à 1,6 s avec une carte relue (build de développement), pèse 56
  à 190 Mo à vide ; les générateurs tiennent jusqu'à deux fois la taille d'aujourd'hui tels quels. Tableau plus bas.
  Pas mesuré : build release, mémoire avec des joueurs, délai des tronçons à l'arrivée (reporté à IN.6).
  — c6584251c6
- [x] **IN.2 Contrat d'expédition** — `common/src/icebreaker_contrat.rs` (lieu, graine, difficulté, profil, espèce,
  mission du donjon, ambiance, groupe), en RON ; une instance lancée avec `ICEBREAKER_CONTRAT=<fichier>` tire le lieu
  de son contrat, et s'arrête si le contrat est illisible. Testé (6 tests ; les quatre lieux lancés depuis un
  contrat : même contrat, même lieu). Les variables du lanceur marchent encore sans contrat (retirées en IN.11) ; le
  lieu est tiré deux fois au lancement (celui de la carte, puis celui du contrat). Rien à voir en jeu. — c74cad196b
- [x] **IN.3 Orchestrateur** — crate `icebreaker-orchestrateur` (ports, instance lancée, prête, abandonnée, quand
  s'arrêter) et `server/src/icebreaker_instances.rs` : le village lance un serveur par contrat, sans console, sur
  une carte commune (`./maps/instance-lg7.bin`), et l'oublie quand il est fini ; l'instance s'arrête seule quand son
  groupe est reparti ou si personne ne vient en 120 s. Réglages : `assets/icebreaker/instances.ron` ; essais :
  `/instance <lieu> [graine] [profil]` (admin). Testé (10 tests ; au client texte : deux instances sur 14200 et
  14202, prêtes en 1 s carte relue, 8 s carte à générer ; un joueur entre puis sort, l'instance s'arrête en 1 s).
  Reste : une instance s'arrête dès que son dernier joueur se déconnecte, même par accident (IN.10) ; rien à voir
  dans le vrai client avant IN.4. — b09f3eefe4
- [x] **IN.4 Départ et retour par voyage, en campagne** — au départ, le village écrit le contrat du groupe (lieu,
  forme, difficulté, espèce de la zone, port du retour), lance son instance et y envoie chacun quand elle répond ;
  `/rentrer` et le portail renvoient au village. Un personnage du registre suit son joueur d'un serveur à l'autre.
  L'instance tient un emplacement (son lieu) : ce que la campagne faisait dans un emplacement s'y fait. La campagne
  n'a plus d'emplacements (`campagne.ron` vide). Testé (1 test ; au client texte : départ, arrivée dans l'instance
  avec le même personnage, retour au village, instance arrêtée). Le voyage de V.8 ne marchait pas : le serveur
  coupait la connexion avant l'envoi du message ; c'est le client qui part. Le message garde le port seul (instances
  sur la machine du village). Reste : bilan, XP de zone, morts et acquis du registre (IN.5) ; une seule expédition
  en préparation à la fois, plusieurs en cours ; pas vu dans le vrai client (après IN.6). — 567c517d33
- [x] **IN.5 Sauvegarde partagée sûre** — seul le village écrit le registre, les zones et l'horloge ; l'instance
  dépose dans la partie ce que chaque joueur rapporte (`retours/`) et le résultat de l'expédition (`resultats/`),
  le village les prend : bilan montré au joueur, acquis et morts du registre, XP de zone. Un personnage envoyé
  ailleurs est « en transit » : sa sauvegarde est écrite tout de suite, l'autre serveur l'attend (2 s au plus,
  `instances.ron`). Les admins du village le sont dans ses instances. Testé (9 tests ; au client texte : retour
  vivant avec bilan et XP de zone, expédition qui périt, deux joueurs partis ensemble). Bug trouvé et corrigé :
  l'or gagné dans l'instance était perdu (sauvegarde jamais écrite quand l'instance s'arrête, ou écrite 10 s
  trop tard par le serveur quitté). Reste : le serveur d'arrivée attend en bloquant sa boucle ; pas vu dans le
  vrai client. — b84a034fe7
- [x] **IN.6 Écran de chargement** — le voile de l'arrivée : en entrant dans un monde, l'écran reste noir tant
  que le terrain n'est pas reçu autour du joueur (`voile.ron` : 96 blocs, 12 s au plus), puis le monde apparaît en
  fondu ; l'instance génère d'avance le terrain autour de l'arrivée (`instances.ron`, `prechargement`). Pendant le
  voyage, l'écran des étapes dit « Arrivée ». Testé (2 tests) ; vu dans le vrai client sans les mains : départ pour
  la grotte, arrivée avec son personnage, `/rentrer`, retour au village avec l'XP de zone ; voile noir environ
  1,5 s puis forêt déjà construite (`wiki/images/instance-voile.png`). Pas fait : le fondu au départ (le client
  passe sec à l'écran des étapes) ; l'instance est lancée à la fin du compte à rebours, pas pendant. Vu en
  IN.11 : l'écran des étapes pendant le voyage (`wiki/images/instance-voyage.png`). Pas vu : le bilan dans le vrai
  client. — d8d111b122
- [x] **IN.7 Lieux plus grands** — les lieux peuvent être deux fois plus larges : bornes des profils (grotte 800
  blocs de chaque côté et 32 zones, forêt 400 et 24 clairières, canyon 500, 300 de large, 20 camps) et place
  réservée (`grotte.ron` 26 tronçons, `foret.ron` 13, `canyon.ron` 16, `generation.ron` 28). Presets à choisir au
  départ : grotte et canyon « immense », forêt « vaste ». Une instance n'a plus de civilisation, ni de décor de
  Veloren au-dessus d'un donjon ou d'une grotte. Testé (bornes des trois générateurs ; les quatre lieux lancés
  depuis un contrat en 0,6 à 6,4 s ; grotte de 534 blocs d'étendue contre 232, sentier entier) ; canyon immense vu
  dans le vrai client (`wiki/images/instance-canyon-immense.png`), 508 Mo avec un joueur. Pas fait : la grille
  par morceaux pour aller au-delà (IN.12) ; la carte reste de 4 km pour toutes les instances. Pas joué à pied. — 5283931229
- [x] **IN.8 Instances préchauffées** — *écartée* (IN.1, confirmé en IN.4 : une instance est prête 1 à 3 s après son
  lancement). Le même gain s'obtient en la lançant au début du compte à rebours : noté dans `decisions/0026`, pas
  fait.
- [x] **IN.9 Le monde est le lieu** — note `decisions/0026-le-monde-de-l-instance.md` : mesuré (carte relue en
  moins de 0,1 s, 530 tronçons autour du centre en 1,1 à 1,4 s pour les quatre lieux), le gain serait à peu près
  nul pour une branche lourde à entretenir ; recommandation : garder le terrain de Veloren. À valider par
  l'équipe ; rien n'a été codé.
- [x] **IN.10 Pannes et reprise** — une instance n'attend plus rien si tout son groupe est rentré (`/rentrer`,
  portail, mort), mais attend 180 s (`instances.ron`, `delai_reprise`) un joueur coupé par accident ; revenu au
  village par le menu, il est prévenu et y retourne par `/expedition reprendre`. Une instance qui s'arrête sans
  prévenir est annoncée à tout le village ; ses membres retrouvent leur personnage à sa dernière sauvegarde.
  Testé (1 test de règle ; au client texte : coupure, reprise, retour ; instance tuée, annonce au village). Pas
  fait : le contrat d'une instance en panne n'est pas rejoué (l'expédition est perdue) ; le client coupé ne
  revient pas seul au village ; pas de bouton, la reprise est une commande. Pas vu dans le vrai client. — 50b575c509
- [x] **IN.11 Nettoyage** — retirés : le placement des emplacements dans le monde, `campagne.ron`, leur remise à
  neuf, le départ par téléportation, l'XP de zone par emplacement, l'ancien lanceur de lieux (console PowerShell),
  les variables `ICEBREAKER_DONJON_*`, `_GROTTE_*`, `_FORET_PROFIL`, `_CANYON_PROFIL`, `_DIFFICULTE` (un lieu lancé
  seul écrit un contrat et prend la carte des instances). `icebreaker_slots` reste : c'est le lieu de l'instance.
  Mis à jour : `icebreaker.ps1`, `icebreaker.sh`, `deployer.sh` (ports 14200 à 14299), le service, `CLAUDE.md`,
  `MAINTENANCE.md`, la fiche et le schéma du wiki, le classeur d'équilibrage. Testé (suites ; aller et retour au
  client texte après le nettoyage ; lieu seul lancé par `icebreaker.ps1`). Pas essayé : `icebreaker.sh` et le VPS. — 969737fbce
- [x] **IN.13 Écran de chargement de Veloren, jusqu'au terrain dessiné** (Flo, 2026-12-02, après son essai : écran
  noir, puis un monde qui « s'effondre » pour laisser voir le vrai) — le voile attend que le terrain soit reçu *et
  dessiné* jusqu'à 320 blocs ou 80 % de la distance de vue (`voile.ron`, 25 s au plus), et le HUD le couvre d'une
  image de chargement de Veloren avec « Arrivée… » et une astuce (`voxygen/src/hud/icebreaker_chargement.rs`) ;
  l'instance génère d'avance 10 tronçons autour de l'arrivée. Testé (4 tests de règle) ; vu dans le vrai client :
  écran de chargement, puis forêt « vaste » construite. Attente de 12 s dans ce cas en build de développement
  (forêt de 800 blocs, distance de vue 10) ; pas mesuré en release ; pas rejoué à la main. — 0e0367e214
- [x] **IN.14 Arriver plus vite, surtout au changement de personnage** (Flo, 2026-12-02) — mesuré d'abord (journal du
  client : quand le terrain est reçu, quand le voile se lève) : presque tout le temps partait à *recevoir* le
  terrain, que le client demandait 12 tronçons à la fois et vidait à chaque entrée dans le monde. Le client garde
  maintenant le terrain du serveur où il est déjà (changer de personnage ne redemande rien) et demande 64 tronçons à
  la fois (`voile.ron`). Build de développement, distance de vue 10 : première arrivée au village 12,5 s → 2,9 s ;
  changement de personnage 13,1 s → 1,9 s (le temps de redessiner). Testé (1 test de règle ajouté : rien à dessiner
  n'est pas tout dessiné) ; vu dans le vrai client après un changement. Limite : un bloc changé au village pendant
  qu'on est à l'écran des personnages n'est pas rattrapé avant de s'éloigner et revenir. Pas mesuré en release. — c1781db353
- [x] **IN.15 Changer de personnage sans écran de chargement** (Flo, 2026-12-02) — la scène (le terrain déjà dessiné)
  passe d'une session à la suivante par l'écran des personnages, et le fondu dure 0,4 s (`voile.ron` : `garder_scene`,
  `fondu`). Changement au village, mesuré 4 fois : ~4 s → 0,15 à 0,2 s. Testé (1 test) ; vu dans le vrai client sans
  les mains. Pas fait à la main, ni avec un personnage loin du premier, ni en release. — 8a31a21de8
- [ ] **IN.12 Grille par morceaux** — au-delà de deux fois la taille d'aujourd'hui, la grille dense des générateurs
  coûte 350 à 620 Mo et jusqu'à 10 s (IN.1) : la garder par morceaux, générés à la demande. À décider avec l'équipe
  (trois générateurs à reprendre), si des lieux encore plus grands sont voulus.

Ordre : IN.0 → IN.1 → IN.2 → IN.3 → IN.4 (premier résultat jouable) → IN.5 → IN.6 → IN.7, puis IN.8 à IN.11 selon
les mesures.

## Mesures (IN.1)

Poste de Flo, 2026-12-02. Serveur : `veloren-server-cli` en build de développement, du lancement au port ouvert,
sans joueur. Générateurs : build release, réglages par défaut, borne de l'emprise levée le temps de la mesure.

| Démarrage d'une instance | Carte générée | Carte relue |
|---|---|---|
| Donjon généré, 2 km (Lg 6) | 2,1 s | 0,6 s |
| Donjon généré, 4 km (Lg 7) | 7,1 s | — |
| Donjon généré, 8 km (Lg 8) | 17,2 s | 0,5 s |
| Grotte, 2 km | — | 1,6 s |
| Forêt, 2 km | — | 1,1 s |
| Canyon, 2 km | — | 1,1 à 1,6 s |

| Mémoire à vide | Mo (pic) |
|---|---|
| Donjon généré, 2 km | 56 |
| Donjon généré, 8 km | 95 (109) |
| Grotte | 148 à 166 (192) |
| Forêt | 89 |
| Canyon | 85 |

| Générateur | Emprise (blocs de chaque côté) | Temps | Grille en mémoire |
|---|---|---|---|
| Grotte | 250 (aujourd'hui) | 0,37 s | 22 Mo |
| Grotte | 500 | 0,43 s | 89 Mo |
| Grotte | 1000 | 0,77 s | 356 Mo |
| Forêt | 200 (aujourd'hui) | 0,19 s | 26 Mo |
| Forêt | 400 | 0,86 s | 103 Mo |
| Forêt | 800 | 2,6 s | 401 Mo |
| Canyon | 250 (aujourd'hui) | 0,61 s | 27 Mo |
| Canyon | 500 | 1,7 s | 110 Mo |
| Canyon | 1000 | 10,3 s | 440 Mo |

Le plan d'un donjon généré moyen est tiré en moins de 0,1 s (journal du serveur).

Ce que ça change :

- **Pas besoin d'instances préchauffées** (IN.8) : lancer l'instance à la demande tient sous le compte à rebours de
  5 s, même en build de développement.
- **La carte doit être relue, jamais générée** : 17 s contre 0,5 s à 8 km. Le fichier de carte commun vient donc dès
  IN.3 (le lieu seul `donjon` la génère encore à chaque lancement).
- **« Le monde est le lieu » (IN.9) ne fait rien gagner au démarrage** ; son seul intérêt serait la vitesse de
  génération des tronçons, à juger avec IN.6.
- **Des dizaines d'instances vides tiennent sur une machine** ; ce que pèse un groupe en jeu reste à mesurer.
- **Deux bornes de taille existent dans le code** : l'emprise maximale du profil (grotte 400, forêt 200, canyon 250,
  `forme!`) et l'emprise réservée du lieu (`grotte.ron` 9 tronçons, `foret.ron` 7, `canyon.ron` 8,
  `generation.ron` 14). IN.7 les lève.
- **Au-delà de deux fois la taille d'aujourd'hui**, la grille dense coûte cher (350 à 620 Mo à quatre fois, 10 s
  pour le canyon) : il faudra une grille par morceaux. Ajouté à IN.7.
