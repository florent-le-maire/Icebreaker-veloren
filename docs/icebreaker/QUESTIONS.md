# Questions ouvertes et petites décisions

Source unique des questions pour l'équipe (Flo, Sayanel) et des petites décisions prises en route. Règle : une
question nouvelle s'écrit ici (pas dans un plan, qui se contente d'y renvoyer) ; une fois tranchée, elle passe dans
« Tranché » avec la date et l'endroit où la règle est écrite. Une décision importante (choix technique, changement de
cap) mérite une note dans `decisions/` (prochain numéro : 0021). Les numéros Qn ne changent pas, pour pouvoir les citer.

Chaque question : d'où elle vient, qui tranche, ce qui est proposé en attendant.

## 1. Stratégie et démo

- **Q1 Contenu et date de la démo D.1.** Le scénario (village → donjon → village → route → village) suppose le
  pillage sur la route (P.1 à P.4, pas commencé) ; S.2 et S.3 (VPS, client pour les potes) ne sont pas faits non plus.
  *Origine* : `PLAN.md`, jalon 4. *Qui* : Flo et Sayanel. *Proposé* : une démo sans route (village, donjon Gnarling,
  donjon généré, grotte), après une session de test dans le vrai client ; la route après, si Veloren est gardé.
  *2026-11-16* : la liste de Flo (`PLAN-PLAYTEST.md`) dit ce que le jeu doit avoir avant le playtest ; la route n'y est
  pas.
- **Q2 Le moteur après la démo** : Veloren ou Godot (`decisions/0015`). *Qui* : Flo et Sayanel, après D.1.
- **Q3 Quand passer en mod** (`PLAN-MOD.md`, M.2 et suivantes). *Qui* : équipe. *Proposé* : après D.1, si Veloren
  est gardé ; sinon au moins faire les nouvelles fonctions directement dans le plugin pour ne pas grossir l'écart.
- **Q4 Proposer l'interface de plugin élargie à Veloren ?** Rien ne part vers `veloren` aujourd'hui ; une proposition
  passerait par une demande de fusion sur leur GitLab. *Origine* : `PLAN-MOD.md`. *Qui* : équipe.
- **Q5 Licence du plugin** : GPL comme le reste, ou autre si la double licence de `plugin/wit/` le permet.
  *Origine* : `PLAN-MOD.md`. *Qui* : équipe.
- **Q6 Garder la vue de dessus (V.6)** malgré le code client qu'elle impose au mod ? *Origine* : `PLAN-MOD.md`.
  *Proposé* : oui, elle est au cœur du village (`0018`).
- **Q7** *(numéro réservé : « le prochain jalon » est tranchée, voir plus bas, 2026-11-16).*

## 2. Boucle de jeu (`PLAN-BOUCLES.md`)

- **Q8 Valider le plan des boucles** (règles chiffrées, bâtiments à niveaux, contrats, 13 tâches). *Qui* : équipe.
  Il remplace les maisons de C.3 par des bâtiments nommés (B.8) : à trancher avant C.5 et C.6.
- **Q9** *(numéro réservé : « la mort en expédition » est tranchée, voir plus bas, 2026-11-04 et 2026-11-05).*
- **Q10 L'or des contrats** : à la caisse (proposé, pour pousser à bâtir ensemble) ou partagé entre les membres.
- **Q11 Entretien du village** : coûte-t-il de l'or chaque jour de carte (pression permanente, façon Darkest
  Dungeon) ? *Proposé* : non pour la démo, à essayer après. Variante « tribut du seigneur » : `IDEES.md`, idée 8.
- **Q12 Patrouilles toutes les 12 min** : trop punitif pour une première soirée ? *Proposé* : commencer à 20 min.
  *2026-11-16* : le sablier de 20 minutes (B.16) finit en échec sec ; les patrouilles restent-elles en plus ?
- **Q13** *(numéro réservé : « salle d'armes et arbre de compétences » est tranchée, voir plus bas, 2026-11-11).*
- **Q14** *(numéro réservé : la question « PV entre deux lieux » est tranchée, voir plus bas, 2026-10-29).*

## 3. Donjon généré et grotte (`PLAN-DONJON.md`, `PLAN-GROTTE.md`, jalon G)

- **Q15 Le gouffre** (donjons avancés) : que coûte la remontée, et est-ce une seule mission très profonde ou une
  suite de descentes qu'on reprend où on s'était arrêté ? *Origine* : `PLAN.md`. *Qui* : Flo.
- **Q16 Ressources du donjon à la sortie** (éclat, huile, corde, champignons, planches) : perdues (proposé : on les
  trouve sur place), ou gardées à l'entrepôt ? *Origine* : `PLAN-DONJON.md`.
- **Q17 Escalade de Veloren** : la couper en donjon (proposé, sinon les trous ne comptent pas) ? Et au village ?
- **Q18 Inventaire** : commencer par la capacité simple (E.3) et ne faire la grille à formes (E.16) que si la
  contrainte plaît ? *Proposé* : oui.
- **Q19 Foreuse** : outil pour tous, ou réservé à une classe (ingénieur, `decisions/0010`) ?
- **Q20 Monstres à coop pour la démo** : lesquels ? *Proposé* : porte-bouclier, ombre, chaman (les moins chers).
- **Q21 Ambiances de la grotte** : les trois (faites en K.3, en données) ou une seule pour la démo ? *Origine* :
  `PLAN-GROTTE.md`. *Proposé* : garder les trois, elles ne coûtent rien de plus.
- **Q22 Lumière de la grotte** : sombre où la lanterne compte (`design/donjon.md`, torche), ou assez de roche
  luisante pour jouer sans ? *Proposé* : lisible sans lanterne pour la première version ; le premier retour dans le
  vrai client (K.3 à K.5 pas encore vus) dira si les ambiances se reconnaissent.
- **Q23 Message de victoire** : G.7 dit « le chef du donjon est tombé » aussi dans la grotte (texte commun de
  `server/src/icebreaker_mission.rs`). Garder, ou un texte par lieu ?
- **Q24 Bêtes paisibles** (truffler, fungome, chauve-souris) comptées dans le bilan des créatures tuées : les garder
  comme habitants, ou ne compter que les agressives ?
- **Q25 La pioche** en mains secondaires de chaque classe (on change d'arme pour miner) : préférable à une pioche
  dans le sac ? La foreuse (E.6) la remplacera-t-elle ?
- **Q54 Remonter d'une grotte** (jalon U, `PLAN-CAVERNE.md`) : le générateur pose un sentier qu'on peut toujours
  suivre à pied, à l'aller comme au retour (lacets le long des puits) ; falaises et trous sont à côté. Garder ce
  sentier garanti, ou vouloir de vraies chutes sans retour à pied quand les cordes (E.7) existeront ? Lié à Q15.
  *Proposé* : garder le sentier tant qu'il n'y a pas de cordes. *Qui* : Flo, Sayanel. *2026-11-16* : Flo veut des
  murs à casser entre les zones (U.13) : le sentier reste, mais il passe par des murs.
- **Q64 Tomber dans le vide d'une tour** (F.56, preset `tour`) : une tour au milieu vide fait jusqu'à 4 étages de
  7 blocs, et Veloren blesse au-delà de 4,5 m (`design/donjon.md`). Garder ces dégâts (le vide est un danger et un
  raccourci risqué), les couper en donjon, ou ne garder que des tours à pilier ? Lié à Q17. *Proposé* : les garder,
  le réglage `tour_vide` du preset permet de revenir aux piliers. *Qui* : Flo, Sayanel.
- **Q65 Taille du labyrinthe** (F.52, preset `labyrinthe`) : rempli à 100 %, un donjon moyen a 4 500 cases de couloir
  pour 19 salles, sur 1 à 2 étages, et une centaine de créatures. Est-ce le dédale voulu, ou faut-il moins (curseur
  `remplissage`, labyrinthe seulement autour des salles) et y mettre de quoi récompenser l'exploration (butin au
  bout des impasses, `IDEES.md` 6 bis) ? *Qui* : Flo, Sayanel.

## 4. Village et personnages (jalon R, `design/village.md`)

- **Q26 Engager à la charrette** : gratuit (un fantôme n'a pas d'or ; proposé pour la démo) ou payé par la caisse ?
  *Origine* : `PLAN.md`. *Qui* : Flo.
- **Q27 Places au registre** (proposé : 10) et peut-on renvoyer un personnage ?
- **Q28** *(numéro réservé : « un personnage du registre qui meurt » est tranchée, voir plus bas, 2026-11-05).*
- **Q29 Enseignes** (X.4) : le sprite `Sign` de Veloren n'a pas de texte ; une enseigne nommée demanderait un asset à
  nous. On s'en tient aux caisses, tonneaux et lanternes, ou on dessine un panneau par bâtiment ?
- **Q30 Recrues devant la charrette** (X.8) : sur le village d'essai, leurs postes tombaient 8 blocs au-dessus de la
  maison (pente, toit voisin ?). À voir en jeu d'abord ; si elles sont mal placées, les mettre sur le rebord des
  fondations comme les enseignes.
- **Q31 Changer de classe** à la salle d'armes : possible (cher) ou jamais (la classe fait l'identité de la recrue) ?
  *Origine* : `design/village.md`.
- **Q32 Paquetage** : combien de places, et les potions se partagent-elles entre joueurs en donjon ? Dans le prototype,
  c'est l'inventaire de Veloren qui joue ce rôle (voir Q18). *Origine* : `design/village.md`.
- **Q33 Le village peut-il être attaqué** quand le monde vit (phase 5) ? Si oui, l'entrepôt et la palissade deviennent
  importants. *Origine* : `design/village.md`.

## 5. Design à valider

- **Q34 Les piliers** (`design/piliers.md`) : à valider par l'équipe, puis à citer dans `CLAUDE.md` pour que chaque
  agent les applique.
- **Q35 La menace** (`design/menace.md`) : proposition ; son palier 1 est G.15 et G.16.
- **Q36 Neuf classes et combos** (`decisions/0010`, `design/classes.md`) : garder ce cap sur Veloren ? Le prototype a
  trois classes, refaites par le jalon A (`decisions/0020` : jeux d'armes, ultime, passif, maîtrise). Restent ouverts :
  les six autres classes et les combos de zones. *Qui* : Flo.
- **Q37 Les âmes** (`design/ames.md`) : Sayanel conçoit ; restent à définir le niveau d'âme (comment il monte) et les
  couleurs redistribuées à chaque partie. *2026-11-16* : règles précisées par Flo (`design/ames.md`) ; le niveau
  devient Q57, le contenu des âmes Q58.
- **Q38 Les idées** (`IDEES.md`) : lesquelles passent en tâches ? *Proposé* : curiosités (3) (relever un allié, 1, est fait : jalon T),
  dépouilles de chef (4) avec bâtiments débloqués (7), puis tribut (8) et mémorial (10).
- **Q40** *(numéro réservé : « l'interface Icebreaker » est tranchée, voir plus bas, 2026-11-11 ; Q39 était déjà
  pris par les worktrees, 2026-11-07).*
- **Q41 Le bilan de retour : chacun le sien, ou toute l'expédition ?** (`PLAN-INTERFACE.md`, N.8) La maquette montre
  « ce que chacun rapporte » ; en jeu chacun rentre seul par `/rentrer` et ne voit que ce qu'il rapporte lui-même,
  les autres n'en ont qu'une ligne dans le chat. *Proposé* : garder ainsi tant que le retour est individuel ; un
  bilan commun demande un retour groupé (toute l'expédition rentre ensemble). *Qui* : Flo et Sayanel.
- **Q42 Mourir au village** (`PLAN-INTERFACE.md`, N.7) : l'écran de mort dit « Mort en expédition » et « perdu pour
  de bon » même au village, où le personnage reste pourtant au registre (vu à l'essai avec `/kill`). Peut-on mourir
  au village en vrai jeu ? Si oui, que dit l'écran, et le personnage est-il perdu ? *Proposé* : non perdu, un texte
  à part. *Qui* : Flo. *2026-11-16* : avec L.6 (plus de dégâts au village), on n'y meurt plus au combat.

## 6. Armes, classes et compétences (`PLAN-CLASSES.md`, jalon A)

- **Q43 Chiffres de départ** : points d'arme par expédition (proposé : 1 à 2), prix d'un jeu d'armes, d'un ultime,
  d'un passif, recharges (compétence 6 à 15 s, ultime 60 à 120 s). Tout est en données (`salle_armes.ron`,
  `jeux_armes/`) ; à régler après les premières parties. Repère (essai du 2026-11-11) : un gnarling tué seul donne 17
  de maîtrise ; le premier point d'arme en demande 100, le suivant 150. Le mage et l'archer n'ont pas été essayés
  contre de vraies cibles : leurs chiffres (dont l'inné du mage, −10 % de PV) sont un premier jet. *Qui* : Flo.
- **Q44 Choix de l'agent à confirmer** : (1) un jeu d'armes non appris ne donne que les attaques de base, sans
  blocage à l'équipement ; (2) la maîtrise se compte par jeu d'armes (grande épée et épée + bouclier séparées) et vient
  de l'expérience des ennemis tués ; (3) chaque classe a un inné non choisi (guerrier : PV et tenue ; mage : énergie ;
  archer : vitesse). *Qui* : Flo.
- **Q45 Ultimes et arme tenue** : un ultime de classe reprend le geste d'une arme de Veloren (la fureur vient de la
  hache, le séisme du marteau). Rendu avec une autre arme en mains à voir en jeu (A.14) ; s'il choque, un geste neutre
  par ultime. *Qui* : Flo, après A.14.
- **Q46 La suite des armes** : bascule entre deux jeux d'armes en combat (façon Guild Wars 2 ; la pioche irait dans le
  sac, voir Q25), et les jeux « deux épées » et « hache + épée » du guerrier (en données ; la hache à une main
  n'existe qu'en arme forgée). *Proposé* : après le jalon A. *Qui* : Flo.
- **Q48** *(numéro réservé : « les compétences blessent les habitants du village » est tranchée, voir plus bas,
  2026-11-16).*
- **Q47 Maquettes du jalon A** (A.2) : la barre de compétences et les panneaux de la charrette et de la salle d'armes
  (rangée 4 du canvas) conviennent-ils ? L'interface a été codée d'après elles sans attendre (A.6, A.8, A.11,
  A.12) : un avis contraire se corrige dans le code. Points à regarder : le passif en case ronde, posé à gauche de la
  barre (les cases 4 et 5 restent à Veloren), avec la même icône pour tous les passifs ;
  la salle d'armes en quatre onglets (Compétences, Armes, Ultimes, Passifs), un bouton d'un mot par ligne, le
  prix et la description dans un sous-titre sur plusieurs rangs (la liste défile dès trois compétences), deux
  boutons « Touche 1 : changer » et « Touche 2 : changer » en bas (maquette redessinée d'après le vrai client) ;
  le lot d'une recrue sur une seconde ligne. *Qui* : Flo.
- **Q49** *(numéro réservé : « un village sans maison » est tranchée, voir plus bas, 2026-11-21).*
- **Q50 Une identité par race ennemie (jalon Y).** Proposé (Flo, 2026-11-14, `PLAN.md`, jalon Y) : danari fourbes
  (achèvent les joueurs à terre, fuient blessés ; contre : les frapper ou les repousser), humains organisés (rondes
  entre les salles), orcs brutaux (rage sous la moitié des PV), nains tenaces (tiennent leur salle, plus d'armure),
  elfes tireurs (plus d'archers, voient de loin), draugr qui dorment (réveil au bruit, lents). Ces identités
  conviennent-elles à Sayanel (âmes, `design/ames.md`) ? Les danari tiennent le rôle des gobelins, alors que les
  gnarlings le tenaient jusqu'ici : à confirmer. Pas de vraie provocation en Veloren (le « revers méprisant » du
  marteau protège le guerrier, il n'attire pas) : en faut-il une ? Choix de cible (Y.9) : un danari seul
  n'achève pas (il vise d'abord un joueur debout), seuls des danari à plusieurs achèvent : est-ce bien l'idée ? *Qui* : Flo, Sayanel.

## 7. Lieu d'entraînement (`PLAN-ENTRAINEMENT.md`, jalon O)

- **Q51 Une menace par ennemi ?** Au lieu d'entraînement, un ennemi se choisit par race, rôle et nombre. La
  « menace » d'un donjon ne change aujourd'hui que le nombre de créatures, jamais leurs PV ni leurs dégâts.
  Faut-il une vraie menace par ennemi (PV, dégâts), ici et dans les donjons ? *Proposé* : non pour l'instant.
  *Qui* : Flo, Sayanel.
- **Q52 Garder ses réglages d'entraînement ?** Niveaux et touches repartent des défauts à chaque connexion (la
  classe et l'arme reviennent par l'inventaire). *Proposé* : ne rien garder. *Qui* : Flo.
- **Q53 Quels alliés à l'entraînement ?** Des créatures de Veloren dans le camp du joueur (garde de village,
  loup… liste dans `assets/icebreaker/arene.ron`), qui le suivent. Quelles créatures proposer, et faut-il un jour des
  alliés qui jouent nos classes (une IA pour nos compétences, un jalon à lui seul) ? *Qui* : Flo.

## 8. Avant le playtest (`PLAN-PLAYTEST.md`, liste de Flo du 2026-11-16)

- **Q55** *(numéro réservé : « le sablier de 20 minutes » est tranchée, voir plus bas, 2026-11-16).*
- **Q56** *(numéro réservé : « zones, niveaux d'exploration et boss » est tranchée, voir plus bas, 2026-11-16).*
- **Q57** *(numéro réservé : « emplacements d'âme : quel niveau » est tranchée, voir plus bas, 2026-11-16).*
- **Q58 Quelles âmes pour le playtest, et qui les écrit ?** Le cap est de 54 âmes (3 par rôle et par race) ; aucune
  n'est écrite (Q37). Les ennemis tirent leur pouvoir de ces mêmes âmes (AM.6) : il faut donc des effets qui
  marchent aussi sur un ennemi. *Proposé* : un premier lot de 9 âmes (les trois rôles d'une seule race, ou une âme
  par rôle pour trois races), en bonus de stats de Veloren d'abord ; Sayanel écrit, l'agent met en données. *Qui* :
  Sayanel, Flo. *2026-11-16 (Flo)* : le tableau de Sayanel sera donné au moment de coder les âmes.
- **Q59** *(numéro réservé : « casser les murs de la grotte » est tranchée, voir plus bas, 2026-11-16).*
- **Q60** *(numéro réservé : « modèles voxel du donjon » est tranchée, voir plus bas, 2026-11-16).*
- **Q61 Le craft : quoi, et où ?** La liste dit « un système de craft et des objets à trouver ». Seulement des
  potions avec des ingrédients cueillis en bas (todo du 2026-11-11), ou aussi armes et armures (forge du village,
  B.11) ? On fabrique partout, à un chaudron trouvé dans une cuisine du donjon, ou au village seulement ?
  *Origine* : E.17, E.18. *Proposé* : potions seulement pour le playtest, avec les recettes de Veloren, à un
  chaudron (cuisine du donjon, intendance du village). *Qui* : Flo. *2026-11-16 (Flo)* : « on verra au moment » ;
  E.17 et E.18 attendent.
- **Q62** *(numéro réservé : « tout avant le playtest » est tranchée, voir plus bas, 2026-11-16).*

## 9. Le village fixe (`decisions/0022`, jalon VF)

- **Q63 Où est la caisse ?** Le croquis du village (2026-11-21) n'a pas de caisse : en attendant, son PNJ est dans
  la Guilde, à côté de celui de la charrette. Faut-il un bâtiment à elle (banque, mairie), et où ? *Qui* : Flo.

## 10. Difficulté des expéditions (`design/difficulte.md`, jalon DF)

- **Q67** *(numéro réservé : « que rapporte une expédition plus difficile » est tranchée, voir plus bas, 2026-11-25).*
- **Q68** *(numéro réservé : « la difficulté et le niveau de zone » est tranchée, voir plus bas, 2026-11-25).*

## 11. L'IA des ennemis (`PLAN-IA.md`, `decisions/0024`, jalon IA)

- **Q69** *(numéro réservé : « jusqu'où avant le playtest » est tranchée, voir plus bas, 2026-11-26).*
- **Q70 Sans rôle fixe, qui prévient et qui fuit ?** Le guetteur disparaît : tout ennemi peut tirer « aller prévenir »
  ou « fuir ». Le chef tire-t-il aussi ? *Proposé* : le chef ne fuit jamais et ne quitte pas sa salle. *Qui* : Flo,
  Sayanel.
- **Q71 Le maître du jeu et la position des joueurs.** Il connaîtra la position des joueurs et donnera des ordres
  (renforcer la garde du chef, faire sortir une patrouille). S'il choisit la destination d'une patrouille d'après
  cette position, il la transmet quand même. *Proposé* : la vraie position ne sert qu'à décider quand et combien ;
  les destinations viennent des intrus signalés par un habitant ou de lieux fixes (antre du chef, portes). *Qui* :
  Flo, Sayanel.
- **Q72 Les crans d'habileté et la difficulté.** Aujourd'hui : difficultés 1 à 3 au cran de base, 4 et 5 aguerri, 6
  vétéran. Avec une vraie habileté (réaction, roulade, parade), la marche entre 3 et 4 devient haute. Garder ce
  découpage, ou un cran par paire (1-2, 3-4, 5-6) ? *Proposé* : garder, et régler après l'essai de IA.5. *Qui* : Flo.
- **Q73 Les signes au-dessus des ennemis.** « ? » quand il cherche, « ! » quand il repère, un cri quand il part
  prévenir : des bulles de texte suffisent-elles pour le playtest, ou faut-il de vraies icônes (travail côté
  client) ? *Proposé* : des bulles. *Qui* : Flo.
- **Q74 Le découpage de IA.12 (mémoire du lieu, niveau d'alerte).** Proposé dans `PLAN-IA.md` : IA.12a la mémoire
  du lieu (intrus signalés, événements, qui vieillissent), IA.12b le niveau d'alerte en points (calme, inquiet, en
  alerte, mobilisé), IA.12c ses effets un par un (dormeurs, rondes, groupes envoyés), IA.12d les signes (texte,
  torches). `design/menace.md` est encore une proposition : faut-il la valider d'abord ? Un niveau par lieu, ou par
  étage ? *Proposé* : valider menace.md, palier 1, puis IA.12a et IA.12b ; un niveau par lieu. *Qui* : Flo, Sayanel.
- **Q75 IA.13 : trois tâches en une.** Les salles connues du serveur (et le bruit arrêté par les murs) ne valent que
  pour le donjon généré et touchent son générateur (piste `Veloren-donjon`) ; les nains qui tiennent leur salle
  attendent Q50 ; l'embuscade attend `design/menace.md` (idée 2, « à définir : dégâts, étourdissement bref, ou juste
  le nombre »). *Proposé* : faire d'abord les salles et le son (IA.13a), décider le reste après Q50. Et dans la grotte
  et la forêt, où il n'y a pas de salle : garder des portées courtes ? *Qui* : Flo, Sayanel.
- **Q76 Coincé : se tapir suffit-il ?** `design/creatures.md` prévoit quatre réactions (se cacher derrière un angle
  mort, forcer le passage, faire le mort, se fondre dans l'ombre) et l'embuscade depuis la cachette. IA.8 en code
  deux : se tapir sur place (frappé, il détale à travers nous) et forcer le passage. *Proposé* : s'en tenir là
  jusqu'au playtest ; la cachette et l'embuscade demandent de connaître les salles (IA.13). *Qui* : Flo, Sayanel.
- **Q77 Les paroles des ennemis.** IA.4 à IA.11 leur font dire : « Je vais chercher les autres ! », « Des
  intrus ! », « À l'aide ! », « Fuite ! », « Pitié ! », « Poussez-vous ! », « RAAAH ! ». Le ton convient-il à
  l'univers (`design/ames.md`) ? Faut-il des paroles par race ? *Proposé* : garder ces bulles pour le playtest.
  *Qui* : Sayanel.

## 12. Une instance par expédition (`PLAN-INSTANCES.md`, `decisions/0025`, `0026`, jalon IN)

- **Q78 Garder le terrain de Veloren dans une instance ?** `decisions/0026` : mesuré, une instance démarre en 0,5 à
  1,6 s et génère 530 tronçons en 1,1 à 1,4 s ; « le monde est le lieu » (IN.9) et les instances préchauffées (IN.8)
  ne feraient rien gagner. *Proposé* : on en reste là. *Qui* : Flo, Sayanel.
- **Q79 Des lieux encore plus grands ?** Les lieux peuvent être deux fois plus larges qu'avant (presets « immense »
  et « vaste »). Au-delà, la grille des générateurs coûte 350 à 620 Mo et jusqu'à 10 s : il faut la garder par
  morceaux, dans les trois générateurs (IN.12). *Proposé* : jouer d'abord les presets actuels, décider après. *Qui* :
  Flo.
- **Q80 Le départ.** L'instance est lancée à la fin du compte à rebours (1 à 3 s d'attente ensuite) et le client passe
  sec du village à l'écran des étapes, sans fondu. *Proposé* : lancer l'instance au début du compte à rebours
  (abandonnée si le départ est annulé) et ajouter un fondu ; deux petites tâches. *Qui* : Flo.
- **Q81 Reprise après une coupure.** Un joueur coupé revient au village par le menu, reprend son personnage à la
  charrette et tape `/expedition reprendre` (l'instance l'attend 3 min). *Proposé* : un bouton au panneau Départ à
  la place de la commande, et le retour direct dans l'instance sans repasser par la charrette. *Qui* : Flo.
- **Q82 Une seule expédition en préparation.** Plusieurs expéditions peuvent être en cours, mais le panneau Départ
  n'en prépare qu'une à la fois (le second groupe attend que le premier soit parti). Faut-il plusieurs préparations
  en même temps ? *Proposé* : non pour le playtest (un seul groupe). *Qui* : Flo, Sayanel.

## Tranché

Petites décisions, par date ; les règles qui en sortent sont dans le fichier indiqué.

- **2026-10-19 (donjon, `design/donjon.md`)** : mort = cadavre qu'un allié peut relever ; déconnexion = cadavre ;
  chacun garde son butin ; tir allié activé ; verticalité (étages, fosses, saut).
- **2026-10-22 (village, Flo, `design/village.md`)** : (1) un seul village, commun à tout le serveur (or personnel +
  caisse commune) ; (2) pas de stress façon Darkest Dungeon, les blessures et les traits portent la tension ;
  (3) registre commun, tout le monde peut jouer tous les personnages ; (4) une scène 2D avec des menus pour
  commencer, les personnages qui bougent plus tard.
- **2026-10-28 (Flo, prototype Veloren)** : (1) chaque compte garde ses personnages — *remplacé le 2026-11-03 par
  `decisions/0017` (charrette et registre commun)* ; (2) village = une vraie ville Veloren où l'on marche, plus une
  vue de dessus façon 2D où l'on clique sur les bâtiments (V.6) ; (3) butin du convoi : chacun garde ce qu'il
  ramène ; (4) clés du donjon généré : une clé différente par porte (G.8) ; (5) sommeil : les endormis sont couchés,
  avec des « Zzz » (G.9).
- **2026-10-29 (`decisions/0016`)** : un seul serveur pour la campagne, emplacements de donjon dans le même monde.
  Règle au passage la question « PV entre deux lieux » (ex-question 1 du plan) : plus de reconnexion, les PV suivent
  le personnage ; reste à couper la régénération hors village (B.1, dans Q8).
- **2026-11-03 (Flo et Sayanel, `design/ames.md`)** : les gnarlings tiennent le rôle des gobelins ; le halfelin
  n'existe pas dans Veloren.
- **2026-11-03 (Flo, `PLAN-GROTTE.md`)** : la grotte se gagne comme le donjon, en tuant le chef au fond ; chaque
  classe part avec une pioche de Veloren (K.4).
- **2026-11-03 (`decisions/0017`, `0018`)** : charrette et registre commun ; interface du village robuste d'abord,
  visuel de Veloren.
- **2026-11-04 (Flo, `PLAN.md`, jalon T)** : à terre 30 s au plus (compte à rebours visible), relève à 25 % des PV ;
  mort en expédition : sac au sol avec l'inventaire hors équipement porté, fouillé en 3 s par un allié qui en garde
  le contenu ; le mort rentre au village en fantôme ou regarde un allié sur place (pas de caméra libre) ; quand le
  dernier vivant tombe, tous rentrent (ex-Q9, en partie).
- **2026-11-05 (Flo, `PLAN.md`, T.6)** : un personnage mort en expédition est perdu pour de bon : il quitte le
  registre et il est supprimé (ex-Q9 et Q28 ; pas de blessure ni de corps à rapporter pour l'instant).
- **2026-11-07 (Flo, Q39)** : tous les worktrees fusionnés sont supprimés avec leur branche (donjon, grotte, menu,
  mod, mort, serveur, wiki) ; une piste reprise se recrée depuis `master`.
- **2026-11-11 (Flo, Q40, `decisions/0019`, `PLAN-INTERFACE.md`)** : les maquettes de l'interface conviennent ;
  style proche de Veloren, panneau typé piloté par le serveur et envoyé au changement ; réalisation N.3 à N.9.
- **2026-11-11 (Flo, `decisions/0020`, `design/classes.md`, `PLAN-CLASSES.md`)** : le jeu d'armes en mains donne 2
  compétences d'arme, la classe un ultime (longue recharge) et un passif, sans niveau ; jouer une arme en expédition
  rapporte des points d'arme, dépensés à la salle d'armes pour débloquer ou monter (niveaux 1 à 5, les 3 et 5
  transforment) ; recrues tirées avec un lot au hasard, puis tout s'apprend ; changement d'arme libre en bas ;
  guerrier d'abord, puis mage et archer ; maquettes avant l'interface. Ex-Q13 : l'arbre de compétences de Veloren est
  coupé pour les personnages du registre, on ne dépense qu'à la salle d'armes.
- **2026-11-16 (Flo, `PLAN-PLAYTEST.md`)** : (1) le prochain jalon est la feuille de route d'avant playtest : donjon
  à pièces travaillées, grotte à murs et filons, missions, âmes, améliorations, craft, équilibrage (ex-Q7) ; (2) plus
  de dégâts au village, sauf à l'aire d'entraînement (ex-Q48, tâche L.6) ; (3) règles des âmes précisées
  (`design/ames.md`) : âme au sol une minute, liée après confirmation, jamais portée, forme et couleur uniques fixées
  au premier retour vivant, ennemis qui ont un pouvoir de leurs âmes.
- **2026-11-16 (Flo, réponses à Q55 à Q62, `PLAN-PLAYTEST.md`)** : (1) sablier (ex-Q55) : au bout des 20 minutes,
  échec sec : la mission s'arrête, et tous ceux qui ne sont pas rentrés perdent leur personnage ; (2) zones
  (ex-Q56) : une zone est un lieu avec un thème (donjon humain, donjon elfe, grotte au réglage 1 avec des gobelins,
  grotte au réglage 2 avec des nains…) ; son niveau monte avec les expéditions qu'on y fait ; au niveau 2 on
  rencontre un boss et on reste bloqué à ce niveau tant qu'il n'est pas battu, un autre au niveau 4, le dernier de la
  zone au niveau 6 ; collecter : des champignons violets, à rapporter en nombre dans une caisse posée à l'arrivée ;
  (3) niveau du personnage (ex-Q57, `design/ames.md`) : de 1 à 6, figé à 6 ; l'expérience vient des monstres battus
  et des missions finies ; autant d'emplacements d'âme que de niveaux ; (4) pioche (ex-Q59) : elle casse aussi la
  roche dure, contre de l'énergie ; (5) modèles voxel du donjon (ex-Q60) : dessinés par l'agent ; (6) ordre
  (ex-Q62) : le développement démarre quand on veut ; zones et boss, pouvoirs des ennemis et refonte des classes ne
  sont pas obligatoires avant le premier playtest.
- **2026-11-20 (Flo, `design/donjon.md`, `PLAN-PLAYTEST.md` F.19 à F.22, `PLAN.md` T.10 à T.12)** : (1) la mort
  n'est définitive (T.6) que si le mort quitte le donjon (touche R, déconnexion) ou si plus aucun vivant n'y reste ;
  tant qu'il reste en bas, un allié peut le ressusciter à l'**autel** ; (2) chaque mort laisse dans son sac un
  **cristal à son nom** ; à l'autel, un vivant consomme tous les cristaux qu'il porte, leurs morts reviennent près de
  l'autel (25 % des PV), et il perd la moitié de sa vie du moment, une seule fois (refusé à 1 PV) ; (3) un
  **portail** éteint s'allume en 5 s d'interaction ; allumé, qui le traverse rentre au village, chacun pour soi ;
  (4) chaque donjon généré a au moins une salle de chaque, les salles en plus sont très rares et dépendent de sa
  taille. Remplace la résurrection au cimetière du village (`design/village.md`), qui garde le mémorial.
- **2026-11-21 (Flo, `decisions/0022`, `design/village.md`)** : le village est fixe et presque plat, disposé comme
  le croquis de Flo (`assets/icebreaker/village_plan.ron`) ; l'infirmerie est supprimée. Règle Q49 (village sans
  maison) : la graine ne change plus la disposition.
- **2026-11-25 (Flo, `design/difficulte.md`, `PLAN-PLAYTEST.md` B.19 et DF.8)** : (1) récompense (ex-Q67) : même
  butin à toutes les difficultés pour le moment, « on verra quand on y sera » ; (2) difficulté et zones (ex-Q68) :
  la difficulté d'une zone est plafonnée par son niveau, et le lot d'expéditions proposé, toutes zones confondues,
  contient toujours au moins une expédition de difficulté 1 (exemple : grotte 5, 4, 5, 3 ; forêt 3, 2, 3 ; donjon
  6, 6, 1), pour qu'un groupe de nouveaux aventuriers puisse monter de niveau ; (3) ennemis : seulement nos six
  espèces, les monstres solitaires de la grotte et des nids du donjon sont retirés (un troll des cavernes de
  300 PV tuait en un coup).
- **2026-11-25 (Flo, `design/generation.md`, `PLAN-FORET.md` FO.5)** : Q66, dans la forêt ne vivent que nos six
  espèces (humain, orc, nain, elfe, draugr, danari), une par forêt ; pas de bêtes dans les « nids ». Le reste de la
  proposition est gardé tel quel, faute d'avis contraire : tireurs sur les plateformes, un groupe par clairière, le
  chef dans celle du fond (le tuer accomplit la mission, comme dans la grotte), un coffre par clairière et
  quelques-uns en hauteur, rien à moins de 30 blocs de l'arrivée.
- **2026-11-26 (Flo, `PLAN-IA.md`)** : Q69, tout le jalon IA d'affilée, sans attendre le playtest (« finir le plan IA,
  je testerai à la fin »). IA.3 à IA.11 sont codés ; IA.12 à IA.15 attendent une réponse (Q50, Q74, Q75) ou l'essai.
- **2026-11-30 (Flo, `design/zones.md`, `PLAN-ZONES.md`)** : départ par zones. (1) une zone = une espèce : donjon
  morts-vivants, grotte nains, forêt danari, ville humains, cieux elfes, canyon orcs (les trois derniers « bientôt ») ;
  (2) une seule mission, tuer le chef ; (3) XP de zone : de l'XP en sortant vivant, un bonus si la mission est
  réussie, plus à haute difficulté ; environ 3 réussites à la difficulté N pour passer la zone au niveau N+1 ;
  (4) le lot : plafond par le niveau de la zone, au moins une expédition au niveau de chaque zone, et toutes les
  difficultés de 1 au plus haut niveau présentes ; (5) la carte de la maquette directement en jeu.
