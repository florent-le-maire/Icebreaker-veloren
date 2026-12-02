# 0026 — Le monde d'une instance : garder le terrain de Veloren

- **Date** : 2026-12-02
- **Statut** : recommandation de l'agent, à valider par l'équipe (tâches IN.8 et IN.9 de `PLAN-INSTANCES.md`).
  Complète `0025`.

## Problème

`0025` visait, à terme, une instance dont le monde ne contient que notre lieu, sans la simulation de Veloren
(relief, érosion, civilisations), et des instances « préchauffées » (lancées d'avance, en attente d'un contrat).
Les deux devaient rendre le départ plus rapide. Avant de les faire, on a mesuré.

## Ce que disent les mesures (poste de Flo, build de développement, 2026-12-02)

| | Mesure |
|---|---|
| Démarrage d'une instance, carte commune relue | 0,5 à 1,6 s (jusqu'à 6,4 s pour un canyon « immense ») |
| Dont la lecture de la carte de 4 km | moins de 0,1 s |
| Première instance d'une machine (carte à générer) | 8 s, une seule fois |
| Terrain autour du centre, rayon 12 tronçons (environ 530 tronçons) | 1,1 à 1,4 s, donjon, grotte, forêt ou canyon |
| Voile de l'arrivée dans le vrai client (forêt) | environ 1,5 s |
| Mémoire d'une instance vide | 56 à 190 Mo |
| Mémoire d'un canyon « immense » avec un joueur | 508 Mo, surtout la grille du générateur |

Le temps du départ se partage aujourd'hui entre le compte à rebours (5 s, voulu), le lancement de l'instance (1 à
3 s après le compte à rebours) et le voyage du client (reconnexion, liste des personnages, voile).

## Options

1. **Le monde est le lieu** : écrire un générateur de tronçons qui ne passe pas par `WorldSim`.
   - Pour : plus de carte à relire ni de relief à échantillonner ; un monde de la taille exacte du lieu.
   - Contre : `generate_chunk` s'appuie sur la simulation à chaque colonne (altitude, eau, biome, lumière) et tout
     le reste du serveur aussi (rtsim, météo, carte du client) : c'est une branche lourde à entretenir à chaque
     mise à jour de Veloren. Le gain mesurable est inférieur à 0,1 s au démarrage et à peu près nul sur les
     tronçons, déjà générés à 2 ou 3 ms pièce. La forêt et le canyon ont besoin d'un paysage autour d'eux.
2. **Instances préchauffées** : un programme déjà lancé, un site dont la sorte se choisit à l'arrivée du contrat.
   - Pour : le lancement (1 à 3 s) disparaît de l'attente.
   - Contre : il faut un site polyvalent (les quatre lieux dans une seule sorte de site, emprise maximale
     réservée) et un contrat remis après le lancement ; de la mémoire prise par des instances qui attendent. Le
     même gain s'obtient en lançant l'instance au début du compte à rebours au lieu de la fin.
3. **Garder le terrain de Veloren, et ne retirer que ce qui ne sert pas** (fait en IN.7) : pas de civilisation dans
   une instance, pas de décor de surface au-dessus d'un donjon ou d'une grotte, carte commune relue.

## Recommandation

**Option 3 : on en reste là.** Ni « le monde est le lieu » (IN.9) ni les instances préchauffées (IN.8) ne se
justifient par les mesures.

Ce qui reste à gagner sur le départ, par ordre d'intérêt :

- **Lancer l'instance au début du compte à rebours** (elle est prête quand il finit) : une petite tâche dans
  `sys/icebreaker_expedition.rs`, avec l'abandon de l'instance si le départ est annulé.
- **Un fondu au départ**, côté client, avant l'écran des étapes.
- **La grille des générateurs par morceaux** (IN.12), seulement si l'équipe veut des lieux plus de deux fois plus
  larges qu'aujourd'hui : c'est elle, pas le terrain de Veloren, qui pèse en mémoire.

À reprendre si : une instance met plus de 3 s à démarrer sur le VPS (à mesurer en build release sur la machine
réelle), ou si un lieu doit exister sans paysage autour (une île dans le vide, par exemple).
