+++
ordre = 14
titre = "Les zones et le départ"
icone = "voxygen/element/ui/map/buttons/castle.png"
resume = "Chaque lieu d'expédition est une zone avec son peuple, son niveau et son XP ; le Départ propose un lot d'expéditions sur une carte."
reglages = ["zones.ron"]
taches = ["ZO"]
design = ["zones.md", "difficulte.md"]
systemes = [
  "common/src/icebreaker_zones.rs",
  "server/src/icebreaker_zones.rs",
  "server/src/icebreaker_expedition.rs",
  "voxygen/src/hud/icebreaker_depart.rs",
]

[[chiffre]]
cle = "expeditions_par_zone"
nom = "Expéditions proposées par zone ouverte"
+++

## Six zones, six peuples

Une **zone** est un lieu d'expédition avec ses ennemis. Pour le moment, chaque zone a un seul peuple :

| Zone | Peuple | |
|---|---|---|
| Donjon | morts-vivants | ouverte |
| Grotte | nains | ouverte |
| Forêt | danari | ouverte |
| Ville | humains | bientôt |
| Cieux | elfes | bientôt |
| Canyon | orcs | bientôt |

Plus tard, on pourra croiser plusieurs peuples dans une zone (des nains en ville).

![La carte du départ : Grotte au niveau 2, Forêt au niveau 3, l'expédition Forêt difficulté 3 choisie](images/zones-carte.png)

## Le niveau et l'XP de zone

Chaque zone a un **niveau de 1 à 6**, gardé dans la partie. Il plafonne la difficulté des expéditions qu'elle propose.

Une expédition rapporte de l'**XP de zone** :

- si au moins un membre **sort vivant**, l'XP de survie ;
- si le **chef** est tué, un bonus en plus ;
- si tout le groupe y reste, rien.

Plus la difficulté est haute, plus l'XP est grosse : environ **trois expéditions réussies** à la difficulté du niveau
font monter la zone. Toutes les difficultés comptent, mais il faut 24 réussites en difficulté 1 pour passer une zone
du niveau 4 au niveau 5. Le tableau « XP de zone » de l'équilibrage (`equilibrage/difficulte.md`) donne les chiffres.

L'XP est comptée quand le dernier joueur quitte le lieu ; le chat annonce ce que la zone a gagné et si elle monte.

## Le lot d'expéditions

Le Départ ne laisse plus choisir la difficulté : il propose un **lot**, quatre expéditions par zone ouverte, chacune
avec sa difficulté. Trois règles :

1. une expédition ne dépasse pas le niveau de sa zone ;
2. chaque zone a au moins une expédition à son niveau ;
3. toutes zones confondues, chaque difficulté de 1 jusqu'au plus haut niveau de zone est là.

Le lot est tiré au lancement du serveur et à chaque fin d'expédition. Une seule mission pour le moment : **tuer le chef**.

## La carte

Le bâtiment **Départ** ouvre une carte : chaque zone a son ruban, l'écu de son niveau, sa barre d'XP, son peuple et
les pastilles de son lot, à la couleur de leur difficulté. On clique une pastille, la fiche en bas à droite la décrit,
« Partir » prépare l'expédition ; le reste (inscrits, prêts, forme du lieu) se passe ensuite dans le panneau Départ
comme avant.

## Pour essayer

- En campagne : `/expedition zone 2 1` (la première expédition du lot de la Grotte, deuxième zone de `zones.ron`).
- Sans les mains : `ICEBREAKER_AUTO_PLAN=depart,zone 3 4` choisit la quatrième pastille de la Forêt.
- Une partie avec des zones avancées : écrire `zones.ron` dans son dossier (`{"Grotte": (niveau: 2, xp: 50)}`).

## Pas encore

Les boss de zone aux niveaux 2, 4 et 6, les autres missions (explorer, nettoyer, collecter), les lieux Ville, Cieux et
Canyon.
