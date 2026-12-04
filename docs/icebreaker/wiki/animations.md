+++
ordre = 15
titre = "L'atelier des animations"
icone = "voxygen/element/weapons/swords_crossed.png"
resume = "Une page qui joue les gestes de combat de n'importe quel peuple avec n'importe quelle arme, exactement comme le jeu les joue, avec les zones de coup."
design = ["combat.md"]
taches = ["AN"]
systemes = [
  "icebreaker-animations/src/simulation.rs",
  "icebreaker-animations/src/banc.rs",
  "voxygen/src/scene/figure/icebreaker_pose.rs",
]
+++

## À quoi ça sert

Regarder une animation de combat sans lancer le jeu, sans ennemi et sans y jouer : choisir un peuple, un sexe, une
arme et un geste, puis voir le personnage le faire, au ralenti ou image par image. C'est fait pour vérifier qu'un coup
a la bonne allure (la préparation, la frappe, la récupération) et que la zone touchée est la bonne.

On ne règle rien dans la page : elle sert à **regarder**.

## Ce qu'on voit est ce que le jeu joue

Le serveur de l'atelier fait jouer le geste au vrai système de combat du jeu, avec les vrais réglages, puis envoie le
résultat à la page, qui n'a plus qu'à le lire. Les poses viennent du même code que le client (`icebreaker_pose.rs`) :
aucune durée, aucun mouvement n'est recopié dans la page. Si une animation change dans le jeu, l'atelier la montre
changée.

## Lancer l'atelier

`.\icebreaker.ps1 animations`, puis ouvrir http://localhost:8101.

## Lire la page

![L'orc et l'elfe côte à côte, grande épée, au moment de la frappe](images/animations-cote-a-cote.png)

- À gauche : les listes (peuple, sexe, armes, geste). En bas : lecture et pause, vitesse (de 0,1 à 1 fois), curseur
  image par image (les flèches gauche et droite avancent d'une image).
- La barre colorée sous le curseur montre les phases du geste : jaune pour la préparation, rouge pour la frappe, bleu
  pour la récupération, vert pour la garde.
- Les zones de coup sont dessinées en lignes de couleur. Pour nos coups (grande épée, épée et bouclier) elles ont la
  couleur de la phase. Pour les compétences de Veloren : orange pour la mêlée, violet pour un rayon, bleu clair pour la
  trajectoire d'un projectile.
- La case « Hitboxes » les montre ou les cache.
- Une zone de mêlée de Veloren est vive à l'image où le jeu la teste, pâle aux images où elle n'est que dessinée.
- Souris : tourner autour du personnage, molette pour zoomer, clic droit pour déplacer.

![Le coup brutal de la hache, avec sa zone de mêlée](images/animations-hache.png)

![Le rayon du sceptre](images/animations-sceptre.png)

## Comparer deux vues

La case « Comparer » ouvre une seconde vue à droite, avec ses propres listes. Elle commence avec les mêmes choix que la
première : on change une seule chose (le peuple, ou le coup) pour voir la différence. Les deux vues ont la même
lecture, le même temps et la même caméra. Le temps se compte en secondes : si un geste est plus court, il reste sur sa
dernière image en attendant l'autre. L'adresse de la page garde les deux choix, on peut la partager.

## Comparaison avec le jeu

Pour vérifier que l'atelier dit vrai, le coup brutal de la hache a été joué dans le vrai client (lieu d'entraînement) et pris en photo en plein élan, puis comparé à l'image de l'atelier du même geste.

![Le jeu et l'atelier, coup brutal de la hache, au début de l'élan](images/animations-comparaison.png)

Le jeu est vu de profil, l'atelier de dos : les deux images ne sont donc pas à comparer au pixel. Le personnage du jeu porte une armure, celui de l'atelier la tenue par défaut, et l'instant n'est pas exactement le même. Ce qui se compare, c'est le geste : la hache levée haut à deux mains dans les deux cas. On ne dit pas que la pose est identique.

Le banc n'a pas d'ennemi. Les compétences qui dépendent d'un ennemi au contact montrent donc leur branche « sans ennemi » (par exemple le bond arrière au niveau 1).

## Corriger une animation

L'animation vit dans `voxygen/anim` (les poses) et dans les réglages de coups. On la modifie, puis on relance l'atelier
(`.\icebreaker.ps1 animations`) : il n'y a pas de rechargement à chaud.

## Ce que l'atelier ne montre pas encore

- L'arc de mêlée ne tient pas compte de la taille de la cible. Il est dessiné pendant toute la vie du coup, mais le jeu ne le teste qu'une fois par coup (sauf coup soutenu), à l'image qui suit son apparition : cette image est en couleur vive, les autres en pâle. Dans un enchaînement, chaque coup a son image vive.
- Le cône d'un rayon est dessiné en lignes droites ; le jeu, lui, teste une courbe.
- Une seule tenue par défaut.
- Pas d'effets : ni particules, ni son.
- Les humanoïdes seulement pour l'instant ; les créatures et les boss viendront plus tard.
