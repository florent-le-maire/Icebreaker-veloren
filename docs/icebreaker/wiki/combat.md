+++
ordre = 4
titre = "Combat létal et verrouillage"
icone = "voxygen/element/weapons/swords_crossed.png"
schema = "portee-verrouillage"
resume = "Quelques coups suffisent, dans un sens comme dans l'autre. On verrouille sa cible façon Dark Souls."
design = ["combat.md"]
reglages = ["combat.ron", "verrouillage.ron", "endurance.ron", "coups/grande_epee.ron", "coups/epee_bouclier.ron", "coups/peuples.ron"]
taches = ["L", "R.6", "R.7", "R.8", "EN", "GU"]
systemes = [
  "common/src/icebreaker_combat.rs",
  "common/src/icebreaker_endurance.rs",
  "common/src/icebreaker_jeu_coups.rs",
  "icebreaker-coups/src/deroule.rs",
  "voxygen/src/session/icebreaker_lock.rs",
]

[[chiffre]]
cle = "degats_contre_creatures"
nom = "Dégâts contre les créatures"
unite = "×"

[[chiffre]]
cle = "degats_contre_joueurs"
nom = "Dégâts contre les joueurs"
unite = "×"

[[chiffre]]
cle = "creatures_projectile"
nom = "Tirs contre les créatures"
unite = "×"

[[chiffre]]
cle = "creatures_rayon"
nom = "Rayons contre les créatures, par touche"
unite = "×"

[[chiffre]]
cle = "rayon"
fichier = "verrouillage.ron"
nom = "Portée du verrouillage"
unite = "blocs"

[[chiffre]]
cle = "rayon_perte"
fichier = "verrouillage.ron"
nom = "Le verrouillage saute à"
unite = "blocs"

[[chiffre]]
cle = "remplissage_s"
fichier = "endurance.ron"
nom = "L'endurance se remplit en"
unite = "s"

[[chiffre]]
cle = "delai_s"
fichier = "endurance.ron"
nom = "Elle attend avant de remonter"
unite = "s"

[[chiffre]]
cle = "cout_coup"
fichier = "endurance.ron"
nom = "Prix minimal d'un coup de mêlée"
unite = "endurance"

[[chiffre]]
cle = "cout_par_degat_pare"
fichier = "endurance.ron"
nom = "Endurance par dégât arrêté par la garde"
unite = "par point"
+++

## La règle

Dans Veloren, un combat dure longtemps : on tape, on boit des potions, on retape. Chez nous, les dégâts de toutes
les attaques sont **multipliés** : une épée de départ tue un gnarling en trois coups environ, et un gnarling tue un
joueur de 100 PV en trois ou quatre coups. Seules les attaques comptent : les pièges et l'environnement font les
dégâts de Veloren. Une créature plus forte encaisse plus, comme avant.

Contre les créatures, le multiplicateur dépend de l'attaque : on reste plus faible de loin. Il faut cinq à six
flèches ou boules de feu pour un gnarling, et le lance-flammes, qui touche trois fois par seconde, fait à chaque
touche la moitié d'une flèche. Il n'y a pas de plafond par coup (retiré le 2026-11-15) : une grosse attaque ou un
ultime peut abattre un petit ennemi d'un seul coup.

La conséquence, c'est qu'on ne fonce plus. On **verrouille** l'ennemi le plus proche du centre de l'écran (touche W
par défaut) : la caméra le suit, la molette passe à l'ennemi voisin, et un anneau doré respire sur lui. Trop loin,
le verrouillage saute.

L'**endurance** (la barre sous les PV) se gère comme chez FromSoftware. Chaque coup d'épée, de hache ou de marteau
en coûte (15 au moins), et un coup qui touche n'en rend pas. Le coup part tant qu'il en reste un peu ; à sec, plus
rien. La garde aussi en coûte : chaque point de dégât arrêté par le bouclier se paie en endurance. Quand elle ne
suffit plus, la garde est **brisée** : le coup passe en entier et l'on vacille. La parade parfaite reste gratuite.
Après une dépense, l'endurance attend 0,8 s, puis la barre se remplit en 2,8 s, qu'elle fasse 100 ou 150. Les
joueurs ont cette endurance, et aussi les ennemis qui manient la grande épée ou l'épée et bouclier : eux aussi
s'essoufflent et voient leur garde brisée. Les autres ennemis gardent celle de Veloren.

**Les coups de mêlée** de la grande épée et de l'épée et bouclier sont les nôtres (jalon GU, en cours). Chaque coup a
trois temps nets, comme chez FromSoftware : une **préparation** (on voit venir le coup), une **frappe** (le seul moment
où il touche) et une **récupération** (on est vulnérable). Pendant la frappe, la zone **suit la lame** : un slash de
gauche à droite atteint d'abord l'ennemi de gauche, un slash vertical est étroit et haut, un estoc long et fin, et
chaque ennemi n'est touché qu'une fois par coup. Un clic pendant la frappe ou juste après enchaîne le coup suivant.

- **Grande épée** : clic gauche = slash horizontal, slash retour, slash vertical. Clic droit maintenu = attaque
  lourde : la lame monte derrière la tête et s'abat droit devant ; l'endurance coule tant qu'on tient, le coup part
  au relâchement, plus fort s'il a été chargé longtemps.
- **Épée et bouclier** : clic gauche = deux slashes à plat (de gauche à droite, puis retour) et un estoc. Clic droit
  maintenu = **garde** : bouclier devant, les coups de face se paient en endurance, on avance au ralenti ; juste au
  lever de la garde, une courte **parade**. Clic gauche en garde = **poussée** au bouclier, qui repousse ce qui est devant.

Tous les humanoïdes jouent ce même jeu, joueurs comme ennemis. Un peuple n'en change que quelques chiffres : l'orc
frappe plus lentement et plus fort, l'elfe plus vite et moins fort. Avec « Afficher les hitboxes » (onglet
Interface des réglages), chaque coup montre sa zone (jaune en préparation, rouge pendant la frappe, bleu en
récupération, vert pour la garde) et, au-dessus de la tête, son nom, sa phase et ses temps. Les autres armes (hache,
marteau, arc, bâtons) gardent pour l'instant les coups de Veloren.

Le jeu d'armes qu'on tient donne les attaques de base et **deux compétences** sur les touches 1 et 2 ; la classe
donne l'**ultime** de la touche 3. Toutes ont une recharge. Les règles sont dans la fiche
[Classes, armes et compétences](classes.html) ; chaque classe, ses jeux d'armes et leurs compétences sont dans la
page [Classes et jeux d'armes](../competences/classes.html), et toutes les capacités de Veloren dans la rubrique
[Compétences](../competences/index.html).

## Pourquoi

Le pilier, c'est que la victoire vient de la coordination, pas du matériel : un combat court où chaque coup compte
oblige à se couvrir, à relever (voir la fiche À terre et mort) et à choisir ses affrontements. Le verrouillage
rend ces combats courts lisibles à la troisième personne.

## En images

![L’anneau de verrouillage sur un gnarling, la caméra tournée vers lui](images/combat-verrouillage.png)

![Un gnarling tué en trois coups d’épée de départ](images/combat-trois-coups.png)
