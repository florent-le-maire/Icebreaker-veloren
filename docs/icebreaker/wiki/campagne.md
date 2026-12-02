+++
ordre = 1
titre = "La campagne et ses lieux"
icone = "voxygen/element/ui/generic/buttons/map.png"
schema = "carte-campagne"
resume = "Un village qui dure, et un monde à part pour chaque expédition, lancé au départ et refermé au retour."
reglages = ["instances.ron", "voile.ron", "lieux.ron"]
taches = ["I", "S", "IN"]
systemes = [
  "icebreaker-orchestrateur/src/lib.rs",
  "common/src/icebreaker_contrat.rs",
  "common/src/icebreaker_resultat.rs",
  "server/src/icebreaker_instances.rs",
  "server/src/icebreaker_resultats.rs",
  "server/src/icebreaker_slots.rs",
  "server/src/icebreaker_expedition.rs",
  "server/src/icebreaker_return.rs",
  "server/src/sys/icebreaker_zone.rs",
  "server/src/sys/icebreaker_clock.rs",
]
+++

## La règle

Une **partie** (dossier `userdata-icebreaker/parties/<nom>`) garde tout ce qui dure : les personnages, la caisse,
l'entrepôt, les maisons bâties, l'horloge. Au menu, le bloc « Icebreaker » a deux boutons, chacun avec sa ligne
d'explication : « Campagne » (le serveur tourne sur cet ordinateur) et « En ligne » (le serveur de l'équipe).
« Campagne » ouvre la liste des parties : la dernière jouée en tête avec « Continuer », les autres dessous, et un
champ pour en créer une. Pendant le lancement, l'écran montre les étapes : serveur lancé, préparation du monde,
connexion, arrivée au village.

Le **village** est un serveur qui tourne tout le temps. Chaque **expédition** part dans un monde à elle
(décision 0025) : quand le compte à rebours du départ finit, le village écrit le **contrat** du groupe (le lieu, sa
forme, sa difficulté, sa graine, qui part) et lance un petit serveur, l'**instance**, qui tire ce lieu. Elle est
prête en une à trois secondes ; chaque membre y est alors envoyé, avec son personnage. Il n'y a plus de place à
trouver sur une carte : autant d'expéditions à la fois que la machine en porte (cinquante au réglage d'origine), et
des lieux jusqu'à deux fois plus larges qu'avant (presets « immense » et « vaste » au panneau Départ).

À l'**arrivée**, un écran de chargement (une image de Veloren et une astuce) reste tant que le terrain autour de
vous n'est pas reçu et dessiné, puis le lieu apparaît en fondu, déjà construit : on ne voit plus le monde se monter
bloc par bloc. Pareil au retour au village.

`/rentrer` ou le portail renvoient au village. L'instance y dépose ce que chacun **rapporte** : le bilan (la
fenêtre « Retour d'expédition » : la mission, les créatures tuées et les coffres ouverts sur le total, l'or et les
objets), ce que le personnage a appris, s'il est mort. L'or et le butin sont dans le sac du personnage, sauvé avant
le voyage. Quand le dernier membre est parti, l'instance s'arrête et rend le **résultat** de l'expédition : sa zone
gagne son XP.

Si un joueur est **coupé** par accident, l'instance l'attend trois minutes : il relance le jeu, arrive au village,
reprend son personnage à la charrette et tape `/expedition reprendre`. Si c'est l'instance qui tombe, le village
l'annonce : l'expédition est perdue, les personnages gardent leur dernière sauvegarde.

Chaque lieu est une **zone fermée** : un cercle autour du site, au-delà duquel le serveur vous ramène au bord avec
un message. Pas de faune sauvage ni de monstres errants dans une instance : seuls les habitants du lieu. Le **temps
de carte** avance : une minute réelle fait trente minutes de carte, et un nouveau jour renouvelle la charrette ;
c'est le village qui tient l'horloge, même quand tout le monde est en expédition.

En LAN ou en ligne, c'est le même montage : les instances tournent sur la machine du village, sur les ports 14200 à
14299, à laisser passer dans le pare-feu. Les lieux restent lançables seuls (`icebreaker.ps1 village`,
`donjon -Site Grotte -Profil immense`…) pour tester.

## Pour la démo

Le serveur tourne sur le VPS (S.2) ; il reste le client pour les potes (S.3) et le pillage sur la route (jalon P),
puis la soirée de démo (D.1).

## En images

![Le menu principal : le bloc « Icebreaker », à part des boutons de Veloren](images/campagne-menu.png)

![Le choix de la partie : la dernière jouée en tête, la liste qui défile, le champ d'une nouvelle partie](images/interface-parties.png)

![Les étapes du lancement (ici vers un serveur d'essai, d'où l'adresse en titre)](images/interface-lancement.png)

![Le voyage entre le village et le lieu : l'écran des étapes, une à trois secondes (le titre est le nom de la partie ; ici l'adresse d'un serveur d'essai)](images/instance-voyage.png)

![L'arrivée dans une forêt : l'écran de chargement, puis le lieu déjà construit](images/instance-voile.png)

![Un canyon « immense », deux fois plus large qu'avant, vu du plateau en fantôme](images/instance-canyon-immense.png)

![Le bilan au retour : la mission, les chiffres, ce qu'on rapporte](images/interface-bilan.png)

![Le message de bord de zone quand on s’éloigne trop d’un lieu](images/campagne-zone.png)
