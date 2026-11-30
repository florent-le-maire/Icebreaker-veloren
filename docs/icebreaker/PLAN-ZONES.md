# Jalon ZO — Partir en expédition par zones

Demandé par Flo le 2026-11-30 : le départ de la maquette (planche « Expedition » du canvas de l'interface, 1280×840),
une carte avec une zone par lieu, son espèce, son niveau, son XP de zone et un lot d'expéditions. Règles :
`design/zones.md`. Remplace B.19 de `PLAN-PLAYTEST.md` ; le boss de zone (B.20) vient après.

Fait et vu en jeu (Flo, 2026-11-30) ; worktree supprimé. Résumé : `HISTORIQUE.md`.

- [x] **ZO.1 Design, données, plan** — `design/zones.md`, `assets/icebreaker/zones.ron` (zones, espèces, places sur
  la carte, expéditions par zone, XP), ce plan, le jalon dans `README.md`, B.19 renvoyé ici, Tranché dans
  `QUESTIONS.md` ; la planche du canvas suit les règles (pastilles du lot avec le chef, espèce, barre d'XP).
  *Fait* (`2a54075436`) : chiffres d'XP proposés (survie = bonus = 10·2^(d−1), seuils 60 à 960), à essayer en jeu.
- [x] **ZO.2 Règles pures** — `common/src/icebreaker_zones.rs` : tirage du lot (plafond, niveau de la zone, toutes
  les difficultés, places en plus si besoin, même graine même lot), gain d'XP (survie, bonus, selon la difficulté),
  montée de niveau (plafond 6). TDD, chaque test cite sa règle.
  *Fin* : `cargo test -p veloren-common icebreaker_zones` vert.
  *Fait* (`bf68e156b8`) : 12 tests verts (lot, validateur, XP, niveau).
- [x] **ZO.3 L'espèce de la zone** — l'emplacement d'une zone est peuplé de l'espèce de la zone (draugr au donjon,
  nains à la grotte, danari à la forêt) au lieu d'un tirage parmi les six ; un lieu lancé seul garde le tirage.
  *Fin* : un test de génération par lieu, tous les ennemis de l'espèce imposée.
  *Fait* (`0b70bee2de`) : tests verts ; en campagne, la grotte partie de la zone a la race dwarf (journal, ZO.4).
- [x] **ZO.4 Serveur : niveau, XP et lot** — état des zones dans la partie ; lot tiré au lancement et après chaque
  retour ; choisir une expédition du lot fixe le lieu et la difficulté ; `/expedition zone <zone> <n>` ; au retour,
  XP gagnée et niveau monté annoncés dans le chat quand le dernier joueur quitte le lieu.
  *Fin* : au client texte, une expédition réussie monte l'XP de sa zone, toujours là après une relance du serveur.
  *Fait* (`8b3a89d86f`) : vu au client texte (+10 XP, relu après relance) ; montée de niveau et chef tué testés en unitaire seulement.
- [x] **ZO.5 La carte du départ** — le bâtiment Départ ouvre la carte de la maquette : décor en image, rubans,
  écu de niveau, barre d'XP, espèce, pastilles du lot, zones « Bientôt », fiche de la mission et bouton « Partir » ;
  positions dans `zones.ron`.
  *Fin* : captures du vrai client sans les mains : la carte, une pastille choisie, le départ.
  *Fait* (`400c29ef38`) : vu en captures (carte, pastille Forêt 3, panneau « Forêt, difficulté 3 ») ; clic souris pas essayé.
- [x] **ZO.6 Wiki et classeur** — fiche `wiki/zones.md` avec capture ; XP de zone dans le classeur d'équilibrage.
  *Fait* : fiche « Les zones et le départ », tableau « XP de zone » de l'onglet Difficulté ; fiche et design de la
  difficulté mis à jour.
