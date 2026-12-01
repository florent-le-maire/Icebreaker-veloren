# Jalon CY — Le canyon et son atelier de réglage

*Plan validé par Flo le 2026-12-01.* Worktree `Veloren-canyon`, branche `icebreaker-canyon`.

## Pourquoi

Flo veut un générateur de canyon, comme ceux des grottes, de la forêt et du donjon, pour un terrain façon Grand
Canyon : plateaux, falaises en strates rouges, terrasses, buttes, gorge au fond. La zone existe déjà sur la carte du
départ, grisée (`zones.ron` : Canyon, orcs, sans lieu ; `design/zones.md`). Ce jalon lui donne son lieu.

Décidé avec Flo (2026-12-01) :

- **Du plateau vers le fond** : on arrive au bord du plateau, on descend de terrasse en terrasse ; camps d'orcs sur
  les terrasses, chef au fond de la gorge.
- **Profondeur réglable**, jusqu'à 200 blocs (presets du petit canyon au grand).
- **Passages** : sentiers en lacets (toujours praticables à pied), ponts de corde, arches et tunnels de roche.
- **Rivière réglable** au fond, de l'oued à sec à la rivière qu'on passe à gué.

## Comment c'est fait

Même montage que la forêt (`PLAN-FORET.md`) : un crate `icebreaker-canyon/`, sans dépendance à Veloren, compilé en
WebAssembly pour une page à curseurs, et un adaptateur mince dans `world/`. Ce qu'on voit dans l'atelier est le
canyon que le jeu pose pour la même graine et les mêmes réglages.

1. **Rivière** : une ligne qui serpente d'un bout à l'autre, plus des affluents (canyons latéraux, qui remontent).
2. **Relief** : la hauteur d'une colonne dépend de sa distance à la rivière, déformée par du bruit, en **escalier** :
   chaque terrasse est un replat, un talus en pente, puis une falaise à pic. Des **buttes** restent debout dans la
   gorge. Le plateau entoure tout : le canyon se referme avant le bord de l'emprise.
3. **Strates** : une couleur par tranche d'altitude, un peu ondulée.
4. **Camps** : des replats aplanis : l'arrivée sur le plateau, au bord ; des camps sur les terrasses ; le **fond** (le
   chef) sur la berge, le plus loin de l'arrivée.
5. **Sentiers** : l'arbre le plus court entre les camps, plus quelques boucles. Chaque sentier cherche le chemin le
   moins coûteux à tailler : il monte une falaise en lacets (marches d'un bloc) ou la contourne. Un **gué** là où il
   coupe la rivière.
6. **Ponts de corde** entre deux bords de même hauteur ; **arches** et **tunnels** dans les parois (CY.4, CY.5).
7. **Contrôle à pied** : depuis l'arrivée, on atteint chaque camp ; sinon graine dérivée suivante (12 au plus).

Représentation : la hauteur et la nature du sol par colonne (roche, sentier, camp, lit, gué), le niveau de l'eau, et
une grille d'octets pour ce qui dépasse ou creuse (arche, tunnel, planche, garde-corps).

Les réglages d'un profil sont des nombres bornés, déclarés une fois (`forme!` dans `icebreaker-canyon/src/lib.rs`) :
l'atelier en tire ses curseurs, le jeu son fichier (`assets/icebreaker/canyons/formes.ron`).

## Tâches

- [x] **CY.0 Ouvrir la piste** — ce plan, la ligne du jalon dans `README.md`, la règle dans `design/generation.md`.
- [x] **CY.1 Le relief** — crate `icebreaker-canyon` : réglages, rivière, canyons latéraux, terrasses, buttes,
  strates, exemple `coupes`. Testé : 8 tests (même graine, profondeur, terrasses, rivière, buttes, strates, plateau
  au bord, réglages aller-retour). — 0905815b
- [x] **CY.2 Camps, sentiers, lacets** — arrivée au bord du plateau, fond sur la berge, camps aplanis sur les
  replats ; descentes (une rampe par falaise, un sens puis l'autre) ; sentiers au moindre coût, taillés pour ne
  jamais faire plus d'une marche ; gués ; contrôle à pied. Presets `ravin`, `gorge`, `grand`. Testé : 14 tests ;
  `coupes -- stats` : ravin et gorge 40 sur 40 au premier essai, grand 31 sur 40 (690 ms), aucun coupé. — 4e7af7eb
- [x] **CY.3 L'atelier** — page 3D à curseurs, serveur `atelier-canyon` (port 8100), `.\icebreaker.ps1 canyon`.
  Essayé : page servie et capturée (Edge sans fenêtre), un preset enregistré puis supprimé par le serveur (commits
  faits puis retirés). Pas essayé : la commande `canyon` elle-même (compilation et serveur lancés à la main), les
  curseurs à la souris. — c8a871e9
- [x] **CY.4 Ponts de corde** — d'un bord à un autre de même hauteur, au-dessus d'au moins 10 blocs de vide, le plus
  court d'abord, à 30 blocs les uns des autres, jamais au ras d'un sentier. Testé : on traverse chaque pont, aucun
  ne se croise. Gorge : 5 à 9 ponts, grand : une vingtaine. — eaa6738b
- [x] **CY.5 Arches et tunnels** — une part des ponts courts est une arche de roche (on passe dessus et dessous) ;
  des tunnels de 3 blocs de haut traversent une paroi ou une butte d'un pied de falaise à l'autre. Testé : 19 tests ;
  vu dans l'atelier (preset `grand`). Les tunnels sont noirs dans la page (pas de lumière).
- [ ] **CY.6 Le lieu jouable** — `donjon -Site Canyon -Profil <preset>` : site `IcebreakerCanyon`, gorge creusée sous
  le sol nivelé, strates colorées, eau ; couleurs et emprise dans `canyons/canyon.ron`.
- [ ] **CY.7 Orcs, coffres, mission** — un groupe par camp, des tireurs au-dessus des lacets, le chef et ses gardes
  au fond ; coffres ; tuer le chef accomplit la mission.
- [ ] **CY.8 En campagne, zone ouverte** — `lieux.ron` (`/expedition 7 <preset>`), `campagne.ron`, `zones.ron`,
  `FormeLieu::Canyon`.
- [ ] **CY.9 Classeur, wiki, commandes** — colonne du classeur, fiche du wiki, `CLAUDE.md`.

## À surveiller

- **Creuser 200 blocs sous le sol** : cavernes de Veloren et niveau de la mer, à regarder en CY.6 (repli : canyon
  moins profond, ou plateau surélevé).
- **Carte de l'expédition** : elle ne découvre que 10 blocs au-dessus et au-dessous de soi (`carte.ron`).
- **Retour** : par « Rentrer », comme dans la forêt (pas de portail hors du donjon généré).
- **Sablier de 20 minutes** : la descente du preset `grand` est à chronométrer en jeu.
- Une campagne déjà créée doit refaire son monde pour avoir l'emplacement du canyon.
- Le serveur de l'atelier est la quatrième copie du petit serveur HTTP des ateliers (`IDEES.md`).
