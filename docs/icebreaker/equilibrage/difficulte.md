# Difficulté : les six difficultés d'une expédition

> Fichier généré par `cargo run -p icebreaker-equilibrage` (ou `.\icebreaker.ps1 equilibrage`) depuis les fichiers du jeu : ne pas le modifier à la main. Mêmes chiffres que `docs/icebreaker/equilibrage.xlsx`.

Réglages lus dans assets/icebreaker/difficulte.ron. Ennemis comptés dans de vrais lieux générés (donjon moyen : les cas de l'onglet Expéditions ; grotte, forêt et canyon : 6 graines). Les colonnes de droite multiplient les effets, par rapport à la difficulté par défaut ; l'habileté n'y est pas comptée.

## Les six difficultés

| Difficulté | Repère | Nombre d'ennemis | PV des ennemis | Dégâts des ennemis | Dégâts, par exception | Habileté | Poids guerrier / archer / mage | Ennemis, donjon moyen | Ennemis, grotte | Ennemis, forêt | Ennemis, canyon (gorge) | Ennemis à affronter | PV à abattre | Dégâts reçus par seconde | Coups pour tuer un ennemi | Coups encaissés avant de mourir |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 |  | 0.7 | 0.6 | 0.35 | mage × 0.60 | base (rang des fiches ; réaction 0.80 s, temps mort 1.40 s) | 3 / 1 / 0 | 30.9 | 18.3 | 25.5 | 12.0 | 0.7 | 0.42 | 0.24 | 0.6 | 2.86 |
| 2 |  | 0.85 | 0.8 | 0.65 | mage × 0.80 | base (rang des fiches ; réaction 0.80 s, temps mort 1.40 s) | 3 / 2 / 1 | 37.8 | 23.0 | 30.7 | 14.3 | 0.85 | 0.68 | 0.56 | 0.8 | 1.54 |
| 3 | par défaut | 1 | 1 | 1 |  | base (rang des fiches ; réaction 0.80 s, temps mort 1.40 s) | tirage du lieu | 43.5 | 26.7 | 37.2 | 16.5 | 1 | 1 | 1 | 1 | 1 |
| 4 |  | 1.15 | 1.2 | 1.15 |  | aguerri (rang 3 ; réaction 0.45 s, temps mort 0.70 s, pare) | tirage du lieu | 49.7 | 29.0 | 42.7 | 17.3 | 1.12 | 1.34 | 1.29 | 1.2 | 0.87 |
| 5 |  | 1.3 | 1.4 | 1.3 |  | aguerri (rang 3 ; réaction 0.45 s, temps mort 0.70 s, pare) | 2 / 2 / 2 | 56.7 | 34.2 | 49.2 | 22.0 | 1.31 | 1.83 | 1.7 | 1.4 | 0.77 |
| 6 |  | 1.45 | 1.6 | 1.45 |  | veteran (rang 5 ; réaction 0.25 s, temps mort 0.15 s, roule, pare) | 2 / 2 / 3 | 62.9 | 38.7 | 55.7 | 22.7 | 1.45 | 2.32 | 2.11 | 1.6 | 0.69 |

## XP de zone (zones.ron)

| Difficulté (et niveau de zone) | XP de survie | Bonus de réussite | XP d'une réussite | XP pour quitter ce niveau | Réussites à ce niveau pour monter | Réussites en difficulté 1 pour monter |
|---|---|---|---|---|---|---|
| 1 | 10 | 10 | 20 | 60 | 3 | 3 |
| 2 | 20 | 20 | 40 | 120 | 3 | 6 |
| 3 | 40 | 40 | 80 | 240 | 3 | 12 |
| 4 | 80 | 80 | 160 | 480 | 3 | 24 |
| 5 | 160 | 160 | 320 | 960 | 3 | 48 |
| 6 | 320 | 320 | 640 | niveau max |  |  |
