+++
ordre = 10
titre = "Le canyon"
icone = "voxygen/element/ui/map/buttons/bridge.png"
resume = "Un canyon taillé dans un plateau : on arrive en haut, on descend de terrasse en terrasse jusqu'à la rivière. Les orcs y campent, leur chef attend au fond."
reglages = ["canyons/canyon.ron", "canyons/formes.ron", "butin.ron"]
taches = ["CY"]
systemes = [
  "icebreaker-canyon/src/lib.rs",
  "icebreaker-canyon/src/grille.rs",
  "world/src/icebreaker/canyon.rs",
  "world/src/site/plot/icebreaker_canyon.rs",
  "world/src/icebreaker/butin.rs",
]

[[chiffre]]
cle = "camp"
nom = "Ennemis d'un camp (de, à)"

[[chiffre]]
cle = "garde"
nom = "Gardes autour du chef (de, à)"

[[chiffre]]
cle = "guetteurs"
nom = "Part des buttes atteintes qui portent un tireur"

[[chiffre]]
cle = "coffres_hauts"
nom = "Part des buttes et des fonds de canyon latéral qui portent un coffre"

[[chiffre]]
cle = "calme"
nom = "Blocs sans ennemi ni coffre autour de l'arrivée"

[[chiffre]]
cle = "plancher"
nom = "Blocs gardés sous le lit de la rivière"
+++

## La règle

Le canyon est le quatrième lieu de notre fabrication, après le donjon, la grotte et la forêt. C'est le lieu de la
zone **Canyon**, celle des orcs.

L'équipe arrive **en haut**, sur le plateau, au bord du vide. Le chef est **tout en bas**, sur la berge de la
rivière. Entre les deux, des **terrasses** : chacune est un replat, puis un talus en pente, puis une falaise à pic
jusqu'à la terrasse du dessus. La roche est en **strates** de couleur, comme un mille-feuille.

- Des **camps** sont posés sur les replats, reliés par des **sentiers**.
- Le long des parois, des **descentes en lacets** : une rampe par falaise, dans un sens puis dans l'autre.
- Là où il n'y a pas de rampe, le sentier est **taillé dans la roche**, une marche d'un bloc à la fois.
- Des **buttes** restent debout au milieu de la gorge. On y va par un **pont de corde** ou une **arche** de roche.
- Des **tunnels** courts traversent une paroi ou le pied d'une butte.
- Des **canyons latéraux** entaillent le plateau et remontent en cul-de-sac.
- La **rivière** coule au fond. Un sentier la passe à **gué** : un bloc d'eau au plus.

Depuis l'arrivée, on atteint chaque camp à pied, à l'aller comme au retour : le générateur le vérifie, et refait le
canyon sinon. Tomber fait les dégâts de chute habituels, et une falaise de vingt blocs tue.

Le plateau entoure tout le canyon : la gorge se referme avant le bord, on n'en sort pas par la rivière.

## Qui y vit

Un canyon est habité par **une seule espèce**. En campagne, la zone Canyon impose les **orcs**.

- Chaque camp a son groupe : guerriers, archers et mages mêlés.
- Sur les **buttes** qu'on peut atteindre, des **tireurs** : ils voient la gorge de haut.
- Dans le camp **du fond**, sur la berge, le **chef** et ses gardes.

**Tuer le chef accomplit la mission.** On rentre ensuite par « Rentrer » : pas besoin de remonter.

Chaque camp a un **coffre**. D'autres attendent sur les buttes et au fond des canyons latéraux. Le butin vient de
`butin.ron`, plus riche loin de l'arrivée.

## Régler la forme

`.\icebreaker.ps1 canyon` ouvre l'**atelier** (http://localhost:8100) : un curseur par réglage, le canyon en 3D qui
se refait à chaque changement. C'est le même générateur que le jeu. On y règle la profondeur (jusqu'à 200 blocs), la
largeur, le nombre de terrasses, la part de talus et de falaise, les méandres et la hauteur d'eau de la rivière, les
canyons latéraux, les buttes, les camps, les descentes, les ponts, les arches et les tunnels.

Des réglages qui plaisent s'enregistrent en **preset** : « Enregistrer le preset » l'écrit dans `formes.ron`, avec
un commit. Trois presets au départ :

- **ravin** : étroit et court, trois terrasses, 60 blocs de profondeur ;
- **gorge** : quatre terrasses, 120 blocs, quelques buttes ;
- **grand** : 200 blocs de dénivelé, six terrasses, de hautes buttes reliées par des ponts.

Au village, une expédition vers le Canyon choisit sa forme au panneau Départ : « au hasard » ou l'un des presets
(`/expedition 7 <preset>`). Pour essayer le canyon seul : `.\icebreaker.ps1 donjon -Site Canyon -Profil gorge`.

L'atelier ne montre pas les habitants : leur nombre se règle dans `canyon.ron`.

## Pourquoi

Un lieu à ciel ouvert où l'on voit sa destination dès l'arrivée : le fond est sous les yeux, il reste à trouver par
où descendre. Les buttes et les ponts donnent des postes de tir et des raccourcis risqués ; les lacets, des passages
obligés que les orcs peuvent tenir.

## En images

![Le preset « grand » dans l'atelier : terrasses, buttes, rivière au fond](images/canyon-atelier.png)

![Une gorge vue de dessus : la rivière, les camps, les sentiers](images/canyon-dessus.png)
