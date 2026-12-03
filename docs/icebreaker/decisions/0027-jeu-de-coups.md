# 0027 — Un jeu de coups à nous pour le combat de mêlée

- **Date** : 2026-12-03
- **Statut** : plan validé par Flo le 2026-12-03.
- **Tâches** : jalon GU, `PLAN-GUERRIER.md`. Règles : `design/combat.md` (§ « Sur Veloren : le jeu de coups »).

## Problème

Flo veut un guerrier « à la FromSoftware » : chaque coup a une préparation, une frappe et une récupération nettes,
une zone qui suit la lame, des animations calées sur ces temps ; le même modèle pour tous les peuples, joueur ou
ennemi ; et un outil pour voir les zones et les phases.

Dans Veloren, un coup de mêlée est réparti entre une capacité (`ComboMelee2`, `ChargedMelee`, `BasicBlock`…), son
animation (choisie par le nom de la capacité) et nos règles d'endurance (EN). La zone touchée est le même cône pour
tous les coups, testée en une fois. Les coups des ennemis sont choisis par l'IA de Veloren.

## Options

- **A. Rester sur les états de Veloren** et leur ajouter une forme de zone : peu de code, mais un coup reste éparpillé ;
  l'IA et le debug devraient lire quatre états différents.
- **B. Notre jeu de coups** : un fichier par arme (`assets/icebreaker/coups/`), un crate pur `icebreaker-coups`
  (phases, zones, peuples), un seul nouvel état de personnage qui le joue. Les assets de Veloren (modèles, sons,
  animations de base, dégâts, garde, parade, poussée) sont repris.
- **C. Traduire nos fichiers en capacités Veloren** : cumule les défauts des deux.

## Décision

**B** (Flo, 2026-12-03), avec : même jeu de coups pour tout humanoïde (un peuple change vitesse, dégâts, portée) ;
la zone suit la lame (un ennemi touché une fois par coup) ; les PNJ qui ont un jeu de coups paient coups et garde en
endurance comme les joueurs. Le jeu de coups vient des armes en main ; les autres armes gardent le combat de Veloren.

## Conséquences

- Nouvelle variante `CharacterState::IcebreakerCoups` : à suivre dans les `match` de Veloren lors des mises à jour.
- Le cône de `melee.rs` est remplacé par notre test de zone seulement quand le `Melee` porte une forme.
- L'IA (`icebreaker-ia`) choisit enfin les coups de mêlée des porteurs d'un jeu de coups ; Veloren garde leur
  déplacement.
