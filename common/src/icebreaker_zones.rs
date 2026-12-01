//! Icebreaker ZO : les zones d'expédition (`assets/icebreaker/zones.ron`, `docs/icebreaker/design/zones.md`).
//! Une zone = un lieu et son espèce ; elle a un niveau de 1 à 6 et de l'XP de zone. Ici : les règles pures,
//! le lot d'expéditions tiré par le serveur et l'XP rapportée par une expédition.

use crate::assets::{AssetExt, Ron};
use serde::{Deserialize, Serialize};

/// Une zone de `zones.ron`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Zone {
    /// Le nom affiché sur la carte du départ.
    pub nom: String,
    /// Le `nom` du lieu dans `lieux.ron` ; rien : la zone n'a pas encore de lieu (« Bientôt »).
    pub lieu: Option<String>,
    /// L'espèce qui peuple la zone (`human`, `orc`, `dwarf`, `elf`, `draugr`, `danari`).
    pub espece: String,
    /// Le nom de cette espèce affiché sur la carte (« Nains »).
    pub peuple: String,
    /// Le centre de son ruban sur la carte du départ, en pixels de l'image de 1600 × 1050.
    pub carte: (i32, i32),
}

impl Zone {
    /// Une zone qui a un lieu se choisit ; les autres sont « Bientôt ».
    pub fn ouverte(&self) -> bool { self.lieu.is_some() }
}

/// Une zone telle que le départ la montre : ce que le serveur envoie au client pour la carte (ZO.5).
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct VueZone {
    pub nom: String,
    /// Le nom de son espèce (« Nains »).
    pub peuple: String,
    /// Le `nom` de son lieu dans `lieux.ron` ; rien : « Bientôt ».
    pub lieu: Option<String>,
    pub niveau: u8,
    /// L'XP gagnée à ce niveau, et ce qu'il faut pour le quitter (rien au plus haut niveau).
    pub xp: u32,
    pub seuil: Option<u32>,
    /// Les difficultés de ses expéditions dans le lot.
    pub lot: Vec<u8>,
    /// Le centre de son ruban sur la carte, en pixels de l'image de 1600 × 1050.
    pub carte: (i32, i32),
}

impl VueZone {
    /// Une zone qui a un lieu se choisit ; les autres sont « Bientôt ».
    pub fn ouverte(&self) -> bool { self.lieu.is_some() }
}

/// Les réglages des zones.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct IcebreakerZones {
    pub zones: Vec<Zone>,
    /// Expéditions par zone ouverte dans le lot.
    pub expeditions_par_zone: usize,
    /// XP de survie, par difficulté (1 à 6).
    pub survie: Vec<u32>,
    /// Bonus de la mission réussie, par difficulté (1 à 6).
    pub bonus: Vec<u32>,
    /// XP pour passer du niveau N au niveau N+1 (N = 1 à 5).
    pub seuils: Vec<u32>,
}

/// Où en est une zone dans la partie : son niveau (1 à 6) et l'XP gagnée depuis qu'elle l'a atteint.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct EtatZone {
    pub niveau: u8,
    pub xp: u32,
}

impl Default for EtatZone {
    /// Une zone neuve : niveau 1, sans XP.
    fn default() -> Self { Self { niveau: 1, xp: 0 } }
}

impl IcebreakerZones {
    /// Réglages lus dans `assets/icebreaker/zones.ron` (rien si le fichier manque).
    pub fn actuel() -> Self { Ron::<Self>::load("icebreaker.zones").map_or_else(|_| Self::default(), |r| r.read().0.clone()) }

    /// L'espèce de la zone du lieu `lieu` (un `nom` de `lieux.ron`) ; rien si aucune zone n'a ce lieu.
    pub fn espece_du_lieu(&self, lieu: &str) -> Option<&str> {
        self.zones.iter().find(|z| z.lieu.as_deref() == Some(lieu)).map(|z| z.espece.as_str())
    }

    /// Le plus haut niveau d'une zone.
    pub fn niveau_max(&self) -> u8 { (self.seuils.len() + 1).min(u8::MAX as usize) as u8 }

    /// L'XP qu'il faut pour quitter le niveau `niveau` ; rien au niveau le plus haut.
    pub fn seuil(&self, niveau: u8) -> Option<u32> { self.seuils.get((niveau as usize).checked_sub(1)?).copied() }

    /// L'XP de zone rapportée par une expédition de difficulté `difficulte` : la survie si au moins un membre
    /// est sorti vivant, le bonus en plus si la mission est réussie, rien si tout le groupe y est resté.
    pub fn gain(&self, difficulte: u8, survivant: bool, reussie: bool) -> u32 {
        if !survivant {
            return 0;
        }
        let rang = (difficulte as usize).saturating_sub(1);
        let survie = self.survie.get(rang).copied().unwrap_or(0);
        let bonus = if reussie { self.bonus.get(rang).copied().unwrap_or(0) } else { 0 };
        survie + bonus
    }

    /// La zone après un gain d'XP : chaque seuil franchi la monte d'un niveau, le reste de l'XP est gardé ; au
    /// niveau le plus haut elle ne monte plus.
    pub fn ajouter(&self, etat: EtatZone, gain: u32) -> EtatZone {
        let mut etat = EtatZone { xp: etat.xp.saturating_add(gain), ..etat };
        while let Some(seuil) = self.seuil(etat.niveau)
            && etat.xp >= seuil
        {
            etat = EtatZone { niveau: etat.niveau + 1, xp: etat.xp - seuil };
        }
        if self.seuil(etat.niveau).is_none() {
            // Au plus haut niveau, l'XP ne sert plus.
            etat.xp = 0;
        }
        etat
    }
}

/// Le lot d'expéditions : pour chaque zone (rien : zone fermée), les difficultés proposées, rangées dans
/// l'ordre. Règles (`design/zones.md`, « Le lot d'expéditions ») : `par_zone` expéditions par zone ouverte,
/// (1) chacune au plus au niveau de sa zone, (2) au moins une au niveau de chaque zone, (3) toutes zones
/// confondues, chaque difficulté de 1 au plus haut niveau ; si les places ne suffisent pas, la zone la plus
/// haute en reçoit de plus. Même graine, même lot.
pub fn tirer_lot(niveaux: &[Option<u8>], par_zone: usize, graine: u64) -> Vec<Vec<u8>> {
    let mut hasard = Hasard(graine);
    // (2) Chaque zone ouverte a une expédition à son niveau.
    let mut lot: Vec<Vec<u8>> = niveaux.iter().map(|n| n.map(|n| vec![n.max(1)]).unwrap_or_default()).collect();
    let max = niveaux.iter().flatten().copied().max().unwrap_or(0);
    // (3) Chaque difficulté qui manque va dans une zone assez haute qui a une place libre, la plus haute
    // difficulté d'abord : les zones qui peuvent la prendre sont alors les moins nombreuses, et celles des
    // difficultés plus basses les contiennent toutes ; sans place, la zone la plus haute en reçoit une de plus.
    for d in (1..=max).rev() {
        if lot.iter().flatten().any(|&x| x == d) {
            continue;
        }
        let libres: Vec<usize> = (0..lot.len())
            .filter(|&i| niveaux[i].is_some_and(|n| n >= d) && lot[i].len() < par_zone)
            .collect();
        let zone = if libres.is_empty() {
            (0..lot.len()).find(|&i| niveaux[i] == Some(max)).unwrap_or(0)
        } else {
            libres[hasard.sous(libres.len())]
        };
        lot[zone].push(d);
    }
    // Le reste des places : une difficulté au hasard, jusqu'au niveau de la zone (1).
    for (i, difficultes) in lot.iter_mut().enumerate() {
        if let Some(n) = niveaux[i] {
            while difficultes.len() < par_zone {
                difficultes.push(1 + hasard.sous(n.max(1) as usize) as u8);
            }
            difficultes.sort_unstable();
        }
    }
    lot
}

/// Un petit tirage reproductible (splitmix64) : même graine, mêmes nombres.
struct Hasard(u64);

impl Hasard {
    fn suivant(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Un nombre de 0 à `n - 1`.
    fn sous(&mut self, n: usize) -> usize { (self.suivant() % n.max(1) as u64) as usize }
}

/// Le lot `lot` respecte-t-il les trois règles pour des zones à `niveaux` ?
pub fn lot_valide(niveaux: &[Option<u8>], lot: &[Vec<u8>]) -> bool {
    if niveaux.len() != lot.len() {
        return false;
    }
    let zones_bonnes = niveaux.iter().zip(lot).all(|(niveau, difficultes)| match niveau {
        None => difficultes.is_empty(),
        Some(n) => difficultes.iter().all(|d| (1..=*n).contains(d)) && difficultes.contains(n),
    });
    let max = niveaux.iter().flatten().copied().max().unwrap_or(0);
    zones_bonnes && (1..=max).all(|d| lot.iter().flatten().any(|&x| x == d))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fichier() -> IcebreakerZones { Ron::<IcebreakerZones>::load_expect("icebreaker.zones").read().0.clone() }

    /// Des niveaux de zones variés, pour éprouver le tirage : (niveaux, graine).
    fn cas() -> Vec<Vec<Option<u8>>> {
        let mut cas = Vec::new();
        for a in 1..=6u8 {
            for b in 1..=6u8 {
                for c in 1..=6u8 {
                    cas.push(vec![Some(a), Some(b), Some(c), None, None, None]);
                }
            }
        }
        cas.push(vec![Some(6)]);
        cas.push(vec![None, Some(1), None]);
        cas
    }

    // « Exemple valide » et « exemple invalide » de Flo (design/zones.md).
    #[test]
    fn les_exemples_de_flo() {
        let niveaux = [Some(2), Some(5), Some(4)];
        assert!(lot_valide(&niveaux, &[vec![1, 1, 2, 2], vec![1, 3, 5, 5], vec![1, 1, 1, 4]]));
        let niveaux = [Some(2), Some(5), Some(5)];
        assert!(!lot_valide(&niveaux, &[vec![1, 1, 2, 2], vec![1, 3, 5, 5], vec![1, 2, 3, 5]]), "il manque un 4");
    }

    #[test]
    fn le_validateur_voit_chaque_regle() {
        let niveaux = [Some(2), Some(3)];
        // (1) Plafond : une difficulté 3 dans une zone de niveau 2.
        assert!(!lot_valide(&niveaux, &[vec![1, 2, 3, 2], vec![1, 2, 3, 3]]));
        // (2) Le niveau de la zone : la zone de niveau 3 n'a pas de 3.
        assert!(!lot_valide(&niveaux, &[vec![1, 2, 2, 2], vec![1, 2, 2, 1]]));
        // (3) Toutes les difficultés : pas de 1.
        assert!(!lot_valide(&niveaux, &[vec![2, 2, 2, 2], vec![2, 3, 3, 3]]));
        // Une zone fermée ne propose rien.
        assert!(!lot_valide(&[None, Some(1)], &[vec![1], vec![1, 1, 1, 1]]));
        assert!(lot_valide(&[None, Some(1)], &[vec![], vec![1, 1, 1, 1]]));
    }

    #[test]
    fn le_lot_tire_respecte_les_trois_regles() {
        for niveaux in cas() {
            for graine in 0..20 {
                let lot = tirer_lot(&niveaux, 4, graine);
                assert!(lot_valide(&niveaux, &lot), "{niveaux:?}, graine {graine} : {lot:?}");
            }
        }
    }

    #[test]
    fn quatre_expeditions_par_zone_ouverte_quand_elles_suffisent() {
        let niveaux = [Some(2), Some(5), Some(4), None];
        for graine in 0..50 {
            let lot = tirer_lot(&niveaux, 4, graine);
            assert_eq!(lot.iter().map(Vec::len).collect::<Vec<_>>(), vec![4, 4, 4, 0]);
            for difficultes in &lot {
                assert!(difficultes.windows(2).all(|p| p[0] <= p[1]), "rangées dans l'ordre : {difficultes:?}");
            }
        }
    }

    #[test]
    fn la_zone_la_plus_haute_recoit_les_places_qui_manquent() {
        // Une zone 6, deux zones 1 : 2, 3, 4 et 5 ne tiennent que dans la zone 6, qui n'a que 3 places libres.
        let niveaux = [Some(1), Some(6), Some(1)];
        for graine in 0..50 {
            let lot = tirer_lot(&niveaux, 4, graine);
            assert!(lot_valide(&niveaux, &lot));
            assert_eq!(lot.iter().map(Vec::len).collect::<Vec<_>>(), vec![4, 5, 4], "juste assez : {lot:?}");
        }
    }

    #[test]
    fn meme_graine_meme_lot() {
        let niveaux = [Some(3), Some(5), Some(2)];
        assert_eq!(tirer_lot(&niveaux, 4, 7), tirer_lot(&niveaux, 4, 7));
        let differents = (0..20).map(|g| tirer_lot(&niveaux, 4, g)).collect::<std::collections::HashSet<_>>();
        assert!(differents.len() > 5, "la graine change le lot");
    }

    #[test]
    fn les_zones_du_fichier() {
        let z = fichier();
        assert_eq!(z.niveau_max(), 6);
        let especes: Vec<(&str, &str, bool)> =
            z.zones.iter().map(|zone| (zone.nom.as_str(), zone.espece.as_str(), zone.ouverte())).collect();
        // design/zones.md, « Les zones ».
        assert!(especes.contains(&("Donjon", "draugr", true)));
        assert!(especes.contains(&("Grotte", "dwarf", true)));
        assert!(especes.contains(&("Forêt", "danari", true)));
        assert!(especes.contains(&("Ville", "human", false)));
        assert!(especes.contains(&("Cieux", "elf", false)));
        // Icebreaker CY.8 : le canyon a son lieu.
        assert!(especes.contains(&("Canyon", "orc", true)));
    }

    // « Une zone est un lieu d'expédition avec son espèce d'ennemis. »
    #[test]
    fn l_espece_du_lieu() {
        let z = fichier();
        assert_eq!(z.espece_du_lieu("Donjon généré"), Some("draugr"));
        assert_eq!(z.espece_du_lieu("Grotte"), Some("dwarf"));
        assert_eq!(z.espece_du_lieu("Forêt"), Some("danari"));
        assert_eq!(z.espece_du_lieu("Canyon"), Some("orc"));
        assert_eq!(z.espece_du_lieu("Entraînement"), None);
    }

    // « rien si tout le groupe y reste » ; « un bonus si la mission est réussie ».
    #[test]
    fn survie_et_bonus() {
        let z = fichier();
        for d in 1..=6 {
            assert_eq!(z.gain(d, false, false), 0);
            assert_eq!(z.gain(d, false, true), 0, "tout le groupe y est resté");
            assert!(z.gain(d, true, false) > 0);
            assert!(z.gain(d, true, true) > z.gain(d, true, false));
        }
    }

    // « L'XP rapportée croît vite avec la difficulté. »
    #[test]
    fn le_gain_croit_avec_la_difficulte() {
        let z = fichier();
        for d in 1..6 {
            assert!(z.gain(d + 1, true, true) > z.gain(d, true, true));
            assert!(z.gain(d + 1, true, false) > z.gain(d, true, false));
        }
    }

    /// Le nombre de réussites à la difficulté `d` pour faire quitter le niveau `niveau` à une zone neuve à ce
    /// niveau.
    fn reussites_pour_monter(z: &IcebreakerZones, niveau: u8, d: u8) -> u32 {
        let mut etat = EtatZone { niveau, xp: 0 };
        let mut n = 0;
        while etat.niveau == niveau {
            etat = z.ajouter(etat, z.gain(d, true, true));
            n += 1;
            assert!(n < 1000);
        }
        n
    }

    // « environ 3 expéditions réussies à la difficulté N pour passer du niveau N au niveau N+1 ».
    #[test]
    fn trois_reussites_au_niveau_de_la_zone() {
        let z = fichier();
        for n in 1..6 {
            assert_eq!(reussites_pour_monter(&z, n, n), 3, "niveau {n}");
        }
    }

    // « il faut beaucoup d'expéditions de difficulté 1 pour faire monter une zone de niveau 4 ».
    #[test]
    fn la_difficulte_1_fait_peu_monter_une_zone_haute() {
        let z = fichier();
        assert!(reussites_pour_monter(&z, 4, 1) >= 10);
        assert!(reussites_pour_monter(&z, 4, 1) > reussites_pour_monter(&z, 4, 3));
    }

    #[test]
    fn le_reste_de_l_xp_est_garde_et_le_niveau_6_ne_monte_plus() {
        let z = fichier();
        let seuil = z.seuil(1).unwrap();
        assert_eq!(z.ajouter(EtatZone::default(), seuil + 5), EtatZone { niveau: 2, xp: 5 });
        // Assez pour plusieurs niveaux d'un coup.
        let tout: u32 = z.seuils.iter().sum();
        assert_eq!(z.ajouter(EtatZone::default(), tout * 2).niveau, 6);
        assert_eq!(z.seuil(6), None);
        assert_eq!(z.ajouter(EtatZone { niveau: 6, xp: 0 }, 10_000).niveau, 6);
    }
}
