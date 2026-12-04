# Docs Icebreaker sur Veloren — point d'entrée

Prototype du jeu **Icebreaker** (Flo, Sayanel) sur une copie modifiée de Veloren. Le projet d'origine (Godot) et sa
vision sont dans `../Icebreaker` ; ce dossier contient ce qu'il faut pour travailler ici.

## Ordre de lecture pour un agent

1. `README.md` (ce fichier) : fichiers, jalons, conventions.
2. `PLAN.md` : état du projet, tâches restantes, ce qui est à vérifier en jeu.
3. `QUESTIONS.md` : questions ouvertes (avec la proposition en cours) et petites décisions tranchées. Avec
   `A-FAIRE.md`, c'est la boîte de l'équipe : réponses et todos saisis sur le wiki local, à traiter en premier.
4. Le `PLAN-*.md` de la piste sur laquelle on travaille. Ce qui reste avant le playtest avec les potes, tous
   jalons confondus : `PLAN-PLAYTEST.md`.
5. Le fichier de `design/` du domaine utile seulement (voir la colonne « Pour Veloren » de `GAME_DESIGN.md`).

## Les fichiers

| Fichier | Rôle |
|---|---|
| `PLAN.md` | Plan principal : état, architecture, tâches restantes des jalons C, P, G, F, S, D, liste « à vérifier en jeu » |
| `HISTORIQUE.md` | Tâches faites de `PLAN.md`, avec hash et ce qui n'a pas été vérifié en jeu |
| `QUESTIONS.md` | Source unique des questions pour l'équipe et des petites décisions |
| `PLAN-BOUCLES.md` | Proposition : ce qui rend village → donjon → village intéressant (jalon B) |
| `PLAN-DONJON.md` | Proposition : ce qu'on fait en bas, ressources, foreuse, trous, combat, monstres à coop (jalon E) |
| `PLAN-GROTTE.md` | La grotte façon Deep Rock Galactic (jalon K, fait en première version) |
| `PLAN-CAVERNE.md` | Grottes organiques : le générateur qui donne sa forme à la grotte, et son atelier web de réglage (jalon U) |
| `PLAN-MOD.md` | Proposition : passer d'une copie modifiée à un mod (jalon M) |
| `PLAN-WIKI.md` | Le wiki de l'équipe : site généré depuis ces docs et `assets/icebreaker/` (jalon W) |
| `PLAN-INTERFACE.md` | Refonte de l'interface ajoutée par Icebreaker : maquettes, charte, règles (jalon N) |
| `PLAN-CLASSES.md` | Armes, classes et compétences : jeux d'armes, ultime, passif, maîtrise, salle d'armes (jalon A) |
| `PLAN-PLAYTEST.md` | Feuille de route d'avant playtest (liste de Flo, 2026-11-16) : neuf chantiers, leurs tâches (F.10+, U.13+, B.16+, AM, L.6, X.18, E.17+) |
| `PLAN-FORET.md` | La région Forêt : générateur à deux étages (sentiers, plateformes, ponts) et atelier de réglage (jalon FO) |
| `PLAN-ZONES.md` | Jalon ZO : zones d'expédition, niveau et XP de zone, lot d'expéditions, carte du départ |
| `PLAN-CANYON.md` | Le canyon : générateur en terrasses (falaises, lacets, ponts, arches, rivière) et atelier de réglage (jalon CY) |
| `PLAN-INSTANCES.md` | Une instance par expédition : serveur village, orchestrateur, contrat, écran de chargement (jalon IN, décision `0025`) |
| `PLAN-FANTOME.md` | Le fantôme du village : un corps bleu translucide qui plane, à la place du spectateur (jalon FT) |
| `PLAN-IA.md` | L'IA de nos six espèces : un cerveau à nous branché en un point de Veloren (jalon IA, décision `0024`) |
| `PLAN-GUERRIER.md` | Le guerrier à la FromSoftware : un jeu de coups par arme, joué par tout humanoïde, zones de coups visibles (jalon GU, décision `0027`) |
| `PLAN-ANIMATIONS.md` | L'atelier des animations : page web qui joue les animations du jeu sur chaque peuple (jalon AN) |
| `A-FAIRE.md` | Todos de l'équipe (wiki local) : « Ouvert » à traiter en début de session, puis « Pris en compte » |
| `MAINTENANCE.md` | Lancer le jeu et le serveur, faire le zip du client, déployer sur le VPS |
| `IDEES.md` | Boîte à idées non décidées, avec leur effort |
| `VISION.md` | Vision du jeu (copie du dépôt Godot ; ses « grandes phases » sont celles du projet Godot) |
| `GAME_DESIGN.md` | Index des règles de `design/`, avec ce qui vaut pour Veloren |
| `design/` | Règles par domaine, copiées du dépôt Godot le 2026-10-28 ; `ames.md` et `village.md` sont les plus vivants |
| `wiki/` | Fiches mécaniques du wiki (jalon W) : vulgarisation + en-tête qui relie design, réglages, tâches et code |
| `decisions/` | Notes de décision (problème, options, recommandation) ; `0001` à `0014` restent dans `../Icebreaker` |

## Les jalons et leurs lettres

| Lettre | Jalon | Plan | État (2026-11-04) | Worktree |
|---|---|---|---|---|
| I | Instances propres | `HISTORIQUE.md` | fait | — |
| V | Village, première version | `HISTORIQUE.md` | fait | — (supprimé) |
| C | Le village qui grandit | `PLAN.md` | C.1 à C.3 faits ; C.4 à C.6 restent | — (supprimé) |
| P | Pillage sur la route | `PLAN.md` | pas commencé | à créer |
| G | Donjon généré | `PLAN.md` | G.1 à G.10 faits ; G.11 reste, G.12 à G.16 repris par le jalon IA | `Veloren-donjon` |
| F | Forme et vie du donjon généré | `PLAN.md`, suite dans `PLAN-PLAYTEST.md` | F.1 à F.10 faits ; atelier des salles fait (F.14 à F.17, 2026-11-16) ; salles à meubler (F.18), puis F.11 à F.13 ; formes du plan, labyrinthe de remplissage et relief (tours, escaliers en Z) faits (F.45 à F.57, 2026-11-23) | `Veloren-donjon` |
| L | Combat létal | `HISTORIQUE.md` | fait | — (supprimé) |
| R | Charrette et registre commun | `HISTORIQUE.md` | fait | — (supprimé) |
| X | Interface du village | `HISTORIQUE.md` | fait, vu en jeu | — (supprimé) |
| S, D | Démo à l'équipe (serveur, soirée) | `PLAN.md` | S.1 fait ; S.2, S.3, D.1 restent | `Veloren-serveur` |
| B | Boucles de jeu | `PLAN-BOUCLES.md` | proposition à valider ; B.5 et B.14 (butin) pris par Flo | `Veloren-butin` (butin), `Veloren-boucles` (à créer) |
| E | Le donjon à jouer | `PLAN-DONJON.md` | proposition à valider | `Veloren-donjon` |
| K | La grotte | `PLAN-GROTTE.md` | K.1 à K.5 faits, à voir en jeu | `Veloren-grotte` |
| M | Mod Veloren | `PLAN-MOD.md` | M.1 fait ; la suite après la démo | `Veloren-mod` |
| T | À terre, mort et sac du mort | `PLAN.md` | T.1 à T.6 faits, à voir en jeu | `Veloren-mort` |
| J | Balise lumineuse | `HISTORIQUE.md` | fait, vu en jeu | — (supprimé) |
| W | Wiki de l'équipe | `PLAN-WIKI.md` | W.1 à W.6 et W.8 à W.18 faits ; W.7 (VPS) à lancer | `Veloren-wiki` |
| N | Interface Icebreaker | `HISTORIQUE.md` (charte et règles : `PLAN-INTERFACE.md`) | fait, vu en jeu | — (supprimé) |
| Y | Une identité par race ennemie | `PLAN.md` | Y.1 à Y.3 et Y.9 codés (2026-11-14) ; Y.4 à Y.8 repris par le jalon IA | — (supprimé) |
| A | Armes, classes et compétences | `PLAN-CLASSES.md` | codé le 2026-11-11 pour les trois classes, ultimes refaits le 2026-11-15 (A.19 à A.23) ; reste l'avis sur les maquettes (A.2) et l'essai dans le vrai client | `Veloren-classes` |
| O | Lieu d'entraînement et de playtest | `PLAN-ENTRAINEMENT.md` | O.1 à O.8 codés le 2026-11-14 ; reste l'essai à la main dans le vrai client | `Veloren-entrainement` |
| U | Grottes organiques et atelier de réglage | `PLAN-CAVERNE.md` | U.1 à U.5 codés le 2026-11-15 ; profils à régler dans l'atelier, pas vu en jeu | `Veloren-caverne` |
| AM | Âmes | `PLAN-PLAYTEST.md` (règles : `design/ames.md`) | règles tranchées le 2026-11-16 ; attend le tableau de Sayanel (Q58) | `Veloren-ames` (à créer) |
| FT | Le fantôme du village a un corps | `PLAN-FANTOME.md` | FT.1 à FT.5 codés le 2026-11-16 ; FT.6 et l'essai à la main restent | `Veloren-fantome` |
| FO | La région Forêt et son atelier | `PLAN-FORET.md` | FO.0 à FO.4, FO.6 et FO.8 à FO.10 codés le 2026-11-24 (générateur, atelier, lieu seul et destination de campagne vus dans le client) ; habitants, coffres, mission (FO.5) et fiche du wiki (FO.7) le 2026-11-25 : jalon fini, vu en jeu par Flo le 2026-11-25 | `Veloren-foret` |
| VF | Village fixe d'après le croquis | `PLAN.md` (décision `0022`) | VF.0 à VF.2 faits (2026-11-21) ; VF.3 à VF.5 restent | — (supprimé) |
| EQ | Classeur d'équilibrage | `PLAN-PLAYTEST.md` (§ 8) | EQ.1 à EQ.5 faits (2026-11-25) : `equilibrage.xlsx`, pas ouvert dans Excel | `Veloren-equilibrage` |
| DF | Difficulté 1 à 6 des expéditions | `PLAN-PLAYTEST.md` (§ 8, règles : `design/difficulte.md`) | DF.1 à DF.7 codés le 2026-11-25 ; pas joué en campagne ni au lieu d'entraînement | `Veloren-difficulte` |
| IA | L'IA de nos six espèces | `PLAN-IA.md` (décision `0024`, règles : `design/creatures.md`) | plan validé le 2026-11-26 ; IA.1 à IA.11 codés (2026-11-27 : voir, chercher, entendre, prévenir, habileté, mage, défense, fuite, appel à l'aide, déroute, ordres, rage des orcs), essayés au client texte, pas vus dans le vrai client ; IA.12 et IA.13 à redécouper (Q74, Q75), IA.14 selon l'essai, IA.15 après Q50 | `Veloren-ia` |
| RO | La roue des objets (Tab tenu) | `HISTORIQUE.md` | fait, vu en jeu (Flo, 2026-11-27) | — (supprimé) |
| CA | La carte 3D de l'expédition (objet du sac) | `HISTORIQUE.md` | fait, vu en jeu (Flo, 2026-11-27) ; CA.7 (lisible dans les grottes) vu en jeu (Flo, 2026-11-30) | — (supprimé) |
| EN | Endurance façon FromSoftware (joueurs) | `PLAN.md` (règles : `design/combat.md`) | EN.1 à EN.4 codés le 2026-11-27 ; pas vu en jeu | `Veloren-endurance` |
| ZO | Partir en expédition par zones (niveau et XP de zone, lot) | `PLAN-ZONES.md` (règles : `design/zones.md`) | fait, vu en jeu (Flo, 2026-11-30) | — (supprimé) |
| CY | Le canyon (zone des orcs) et son atelier | `PLAN-CANYON.md` | CY.0 à CY.9 codés le 2026-12-01 (générateur, atelier, lieu seul, zone ouverte) ; lieu lancé sans fenêtre et essayé au client texte, pas vu dans le vrai client | `Veloren-canyon` |
| IN | Une instance par expédition | `PLAN-INSTANCES.md` (décisions `0025`, `0026`) | IN.0 à IN.11 faits le 2026-12-02 (IN.8 écartée, IN.9 : note de décision) ; vu dans le vrai client sans les mains, pas joué à la main ; IN.12 (grille par morceaux) et Q78 à Q82 à décider | `Veloren-instances` |
| GU | Le guerrier à la FromSoftware : jeu de coups (grande épée, épée-bouclier), zones visibles, IA | `PLAN-GUERRIER.md` (décision `0027`, règles : `design/combat.md`) | GU.0 à GU.12 faits le 2026-12-03 ; vu en jeu (Flo, 2026-12-03) | — (supprimé) |
| AN | L'atelier des animations : toutes les animations de combat, sur tous les peuples, comme en jeu | `PLAN-ANIMATIONS.md` | design validé le 2026-12-04 ; AN.0 (essai) d'abord | `Veloren-animations` |

Les « tâches H », « piste Z », « 2D.x » qu'on croise dans `design/` sont celles du projet Godot, pas des nôtres.

## Conventions

- Une tâche = quelques heures, un critère de fin, un commit en français, cochée avec son hash dans son plan ; les
  tâches cochées de `PLAN.md` partent dans `HISTORIQUE.md` quand le jalon est fini (ou en fin de session).
- Ce qui n'a pas été vérifié dans le vrai client se dit dans la tâche cochée **et** dans « À vérifier en jeu » de
  `PLAN.md` ; quand c'est vu, on le barre là.
- Une question nouvelle va dans `QUESTIONS.md` (numéro Qn suivant, jamais réattribué) ; le plan concerné y renvoie.
  Une fois tranchée, elle passe dans « Tranché » avec la date et le fichier où la règle est écrite.
- Une décision importante (choix technique, changement de cap) = une note `decisions/00NN-<sujet>.md` (prochain
  numéro : 0027), au format des existantes (date, statut, problème, options, décision, conséquences).
- Une idée pas encore décidée va dans `IDEES.md` ; retenue, elle devient une tâche et sort de là.
- Un worktree par piste (`CLAUDE.md`) ; la colonne ci-dessus dit lequel.
