# 0025 — Une instance par expédition

- **Date** : 2026-12-02
- **Statut** : décidé par Flo (« on veut un système qui passe à l'échelle ; s'il faut tout recoder, on le fera ») ;
  découpage validé le 2026-12-02 (`PLAN-INSTANCES.md`, jalon IN). Remplace l'option 1 de `0016` pour la campagne.

## Problème

Depuis `0016`, la campagne est un seul serveur : une carte de 4 km (`icebreaker.ps1`, `-Lg 7`), le village au centre
et 7 emplacements à sorte fixe (`campagne.ron` : 4 donjons générés, 1 grotte, 1 forêt, 1 canyon), à 1024 blocs au
moins les uns des autres (`SLOT_DISTANCE`, en dur). Ce que ça coûte :

- **Le nombre de lieux est borné** par la place sur la carte : un groupe à la fois dans la grotte, la forêt ou le
  canyon, une seule expédition en préparation, un seul départ en attente.
- **La taille d'un lieu est plafonnée** par l'espacement : donjon ~900 blocs de large, grotte 560, canyon 500,
  forêt 420. Pas de lieu immense.
- **Le placement a ses pièges** : ni trop près du village, ni du bord (seul le donjon a une marge) ; un emplacement
  qui ne trouve pas de place ne laisse qu'un avertissement dans le journal.
- **À l'arrivée, on voit le monde se construire** : téléportation sèche, aucun écran, aucun tronçon généré d'avance.
- **Le terrain de Veloren est généré en entier** (arbres, roches, cavernes) au-dessus d'un donjon souterrain.

Agrandir la carte ou réduire le nombre d'emplacements repousse ces plafonds sans les enlever.

## Options

1. **Garder un monde, moins d'emplacements, plus grands, sans sorte fixe**, et une carte plus grande au besoin.
   - Pour : peu de code, pas de reconnexion.
   - Contre : toujours un plafond (nombre et taille) ; la sorte d'un site est figée à la création du monde, il
     faudrait de toute façon la rendre changeable.
2. **Plusieurs mondes dans un même processus** (une « dimension » par expédition).
   - Pour : pas de reconnexion, pas de processus à gérer.
   - Contre : Veloren n'a qu'un terrain, une physique, une synchronisation, une simulation par processus ; c'est
     réécrire son cœur, s'éloigner de ses mises à jour, et ça ne se répartit pas sur plusieurs machines.
3. **Un serveur village permanent et un serveur d'instance par expédition**, lancé à la demande par un
   orchestrateur ; le client change de serveur derrière un écran de chargement.
   - Pour : nombre d'expéditions et taille des lieux sans plafond de conception (la borne est la machine, et on en
     ajoute) ; une instance qui plante ne fait pas tomber le village ; va dans le sens du moteur (un monde par
     processus) ; le voyage entre serveurs existe déjà (V.8) ; même code en solo, en LAN et en ligne.
   - Contre : c'est ce que `0016` a quitté (une fenêtre par lieu, un écran de connexion à chaque départ, un monde
     regénéré, horloge et sauvegarde à transférer). Ce sont des défauts de réalisation, traités un par un :
     orchestrateur sans console, jeton et écran de chargement, carte générique relue d'un fichier, un seul écrivain
     par fichier de la partie.

## Décision

**Option 3.** Dans une instance, on commence par **un monde générique relu d'un fichier, avec un seul emplacement**
où le lieu est tiré (le code de `donjon -Site …` et de la remise à neuf), et on vise **un monde qui n'est que le
lieu**, sans la simulation de Veloren (note à part après les mesures, IN.9).

- Le village donne à l'instance un **contrat** (sorte de lieu, graine, difficulté, profil, espèce, mission, groupe) ;
  l'instance rend un **résultat** (butin, morts, expérience) que le village applique.
- **Seul le village écrit** la caisse, le village, les zones et l'horloge ; un personnage n'appartient qu'à un
  serveur à la fois.
- L'orchestrateur est hébergé par le serveur village pour commencer ; sa logique est dans un crate pur.
- Les **instances préchauffées** (programme déjà lancé qui attend son contrat) demandent un site dont la sorte se
  choisit après le lancement ; on ne les fait que si le démarrage ne tient pas sous le compte à rebours (IN.8).

## Conséquences

- La campagne n'a plus d'emplacements : `icebreaker_slots`, `SLOT_DISTANCE`, le placement dans `civ` et
  `campagne.ron` partent en fin de jalon (IN.11). Le village n'a plus besoin de 4 km autour de lui.
- Le départ redevient un voyage (V.8) au lieu d'une téléportation (I.8) ; la remise à neuf (I.9 à I.12) ne sert
  plus qu'à tirer le lieu au lancement de l'instance.
- Rien n'a encore été mesuré (démarrage d'une instance, mémoire d'un serveur à vide, générateurs à grande taille) :
  c'est la première tâche (IN.1), et elle fixe l'ordre de la suite.
- En LAN : l'adresse donnée au client est celle de l'hôte sur le réseau, pas `localhost` ; le pare-feu doit laisser
  passer la plage de ports des instances.
