# Game design — Zones, niveau de zone et lot d'expéditions

Décidé le 2026-11-30 (Flo). Jalon ZO, tâches dans `PLAN-ZONES.md`. Chiffres : `assets/icebreaker/zones.ron`. Suite
de Q56 (zones, 2026-11-16) et de `design/difficulte.md` (« Le lot d'expéditions », ex-Q68). Maquette : planche
« Expedition » du canvas de l'interface.

## Les zones

Une **zone** est un lieu d'expédition avec son espèce d'ennemis. Pour le moment, une zone = une espèce :

| Zone | Espèce | État |
|---|---|---|
| Donjon | morts-vivants (draugr) | ouverte |
| Grotte | nains | ouverte |
| Forêt | danari | ouverte |
| Ville | humains | bientôt (pas de lieu) |
| Cieux | elfes | bientôt (pas de lieu) |
| Canyon | orcs | ouverte (jalon CY, 2026-12-01) |

Une zone « bientôt » est grisée sur la carte et ne se choisit pas. Plus tard on pourra croiser plusieurs espèces dans
une zone (des nains dans la ville) : pas dans cette version.

## La mission

Une seule pour le moment : **tuer le chef** (`design/mission.md`). Réussie quand le chef est abattu.

## Le niveau de zone et l'XP de zone

- Chaque zone a un **niveau de 1 à 6**, qui commence à 1. Il est gardé dans la partie (survit à une relance du
  serveur).
- Le niveau **plafonne la difficulté** des expéditions proposées dans la zone (`design/difficulte.md`).
- Une expédition dans la zone rapporte de l'**XP de zone** :
  - l'**XP de survie** si au moins un membre sort vivant du lieu ;
  - un **bonus** si la mission est réussie ;
  - rien si tout le groupe y reste.
- L'XP rapportée **croît vite avec la difficulté**. Il faut **environ 3 expéditions réussies à la difficulté N** pour
  faire passer une zone du niveau N au niveau N+1. Toutes les difficultés comptent, mais il faut beaucoup
  d'expéditions de difficulté 1 pour faire monter une zone de niveau 4.
- Au niveau 6, la zone ne monte plus.

Chiffres de départ (`zones.ron`) : survie 10, 20, 40, 80, 160, 320 selon la difficulté, bonus égal ; seuil du niveau
N au niveau N+1 : 60, 120, 240, 480, 960 (trois réussites à la difficulté N). Une réussite en difficulté 1 rapporte
20 : il en faut 24 pour passer une zone du niveau 4 au niveau 5.

## Le lot d'expéditions

Le panneau Départ ne laisse plus choisir la difficulté : il propose un **lot**, tiré par le serveur, de **4
expéditions par zone ouverte** (réglage). Chaque expédition du lot a sa difficulté, et le lot respecte trois règles :

1. **Plafond** : la difficulté d'une expédition ne dépasse pas le niveau de sa zone.
2. **Le niveau de la zone** : chaque zone a au moins une expédition à son niveau.
3. **Toutes les difficultés** : toutes zones confondues, chaque difficulté de 1 jusqu'au plus haut niveau de zone
   apparaît au moins une fois. (C'est la règle de Q68, « toujours au moins une difficulté 1 », étendue.)

Exemple valide : zone A niveau 2 : 1 1 2 2 ; zone B niveau 5 : 1 3 5 5 ; zone C niveau 4 : 1 1 1 4 (de 1 à 5, tout y
est ; pas de 6, aucune zone n'est de niveau 6).
Exemple invalide : A niveau 2 : 1 1 2 2 ; B niveau 5 : 1 3 5 5 ; C niveau 5 : 1 3 2 5 (il manque un 4).

Quand les places ne suffisent pas (une zone au niveau 6, les autres au niveau 1 : 2, 3, 4 et 5 ne tiennent pas dans
les 3 places libres de la zone 6), la zone la plus haute reçoit des expéditions en plus, juste assez.

Le lot est tiré au lancement du serveur et après chaque retour d'expédition ; même graine, même lot.

## Pas dans cette version

- Les boss de zone aux niveaux 2, 4 et 6 (B.20, Q56) : le niveau monte sans boss pour le moment.
- Les autres missions (explorer, nettoyer, collecter : B.17, B.18).
- Les lieux ville et cieux.
- La récompense selon la difficulté (même butin partout, ex-Q67).
