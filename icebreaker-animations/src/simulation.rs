//! `simuler_clip` : un geste joué en vraies entrées sur le banc, image par
//! image, jusqu'au retour à `Wielding` (plafond 10 s).

use crate::banc::{Banc, IMAGES_PAR_SECONDE, InfoMelee, InfoRayon, Place, Tir};
use anim::MAX_BONE_COUNT;
use common::{
    comp::{
        self, CharacterState, InputKind,
        humanoid::{BodyType, Species},
    },
    icebreaker_competences::{TOUCHE_ULTIME, registre},
    states::utils::StageSection,
};
use serde::Serialize;
use vek::Vec3;
use voxygen::scene::icebreaker_coups::{GenreZone, zone_du_coup};

/// Plafond d'un clip, en secondes.
const PLAFOND_SECONDES: u32 = 10;
/// Temps de garde tenue avant de pousser, en images (la garde est montée).
const IMAGES_DE_GARDE: u32 = 30;
/// Images gardées après le retour en `Wielding`, pour voir le lissage du client
/// ramener la pose en garde.
pub const IMAGES_APRES_RETOUR: u32 = 20;

/// Ce que le joueur fait de ses touches.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub enum Geste {
    /// `coups` clics sur `touche`, chacun donné une fois le précédent frappé.
    Enchainement { touche: InputKind, coups: u8 },
    /// `touche` tenue `secondes`, puis relâchée.
    Maintenu { touche: InputKind, secondes: f32 },
    /// Garde (clic droit) tenue, puis `touche` pour pousser, puis tout relâché.
    GardePuis { touche: InputKind },
    /// La compétence d'arme `id` du registre, mise sur la touche 1, un appui.
    Competence { id: String },
    /// L'ultime `id` du registre, mis sur la touche d'ultime, un appui.
    Ultime { id: String },
}

/// Ce qu'on veut voir jouer.
#[derive(Clone, Debug)]
pub struct Requete {
    pub peuple: Species,
    pub sexe: BodyType,
    /// L'id du jeu d'armes (`jeux_armes/<id>.ron`), dont la classe est déduite.
    pub jeu: String,
    pub geste: Geste,
    pub niveau: u8,
}

/// La zone d'un coup de notre jeu de coups à cette image, dans le repère du
/// personnage (regard = +y), telle que le jeu la dessine avec « Afficher les
/// hitboxes ».
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Zone {
    pub genre: GenreAtelier,
    /// Les segments (début, fin), relatifs à `centre`, à l'échelle du corps.
    pub segments: Vec<([f32; 3], [f32; 3])>,
    /// Le point du personnage où la zone s'accroche : le milieu du corps pour
    /// un coup, ses pieds pour un rayon ou un projectile.
    pub centre: [f32; 3],
    /// Le jeu teste cette zone à cette image. Une mêlée de Veloren n'est testée
    /// qu'à l'image où `melee::Sys` passe son `Melee` à `applied` (sauf coup
    /// soutenu : testé à chaque image) ; chaque coup d'un enchaînement a son
    /// `Melee`, donc sa propre image testée. Les autres images ne sont que
    /// dessinées.
    pub testee: bool,
}

/// Ce que montre une zone : celles de notre jeu de coups (genre du client,
/// inchangé) et, côté atelier, celles des compétences de Veloren.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum GenreAtelier {
    /// Une zone du jeu de coups GU (couleur selon la phase).
    Gu(GenreZone),
    /// L'arc de mêlée d'une compétence de Veloren (portée et demi-angle).
    Melee,
    /// Le cône d'un rayon.
    Rayon,
    /// La trajectoire d'un projectile tiré.
    Projectile,
}

/// Une image du clip.
#[derive(Clone, Debug, Serialize)]
pub struct Image {
    /// Les matrices des 16 os, colonne par colonne (celles du client).
    pub os: [[f32; 16]; MAX_BONE_COUNT],
    /// La phase du coup (préparation, frappe, récupération...), si l'état en a.
    pub phase: Option<StageSection>,
    /// Le nom de l'état du personnage (`IcebreakerCoups`, `ComboMelee2`...).
    pub etat: String,
    /// L'id de capacité de l'état (ce qui choisit la variante d'animation).
    pub capacite: Option<String>,
    /// Les zones de l'image : celle du coup en cours (jeu de coups ou mêlée de
    /// Veloren), le cône d'un rayon, les trajectoires des tirs de l'image.
    pub zones: Vec<Zone>,
}

/// Le geste joué, à `images_par_seconde`.
#[derive(Clone, Debug, Serialize)]
pub struct Clip {
    pub images_par_seconde: u32,
    pub images: Vec<Image>,
}

/// L'échelle du personnage du banc.
const ECHELLE: f32 = 1.0;

/// La zone de l'état `etat` du corps `corps`, avec le même calcul que le jeu
/// (`zone_du_coup`) et le même point d'accroche (`maintenir_zones`).
fn zone(etat: &CharacterState, corps: &comp::Body) -> Option<Zone> {
    let CharacterState::IcebreakerCoups(s) = etat else {
        return None;
    };
    let (segments, genre) = zone_du_coup(s, corps)?;
    Some(Zone {
        genre: GenreAtelier::Gu(genre),
        segments: segments
            .into_iter()
            .map(|(a, b)| ((a * ECHELLE).into_array(), (b * ECHELLE).into_array()))
            .collect(),
        centre: [0.0, 0.0, 0.5 * corps.height() * ECHELLE],
        testee: true,
    })
}

/// Pas, en degrés, entre deux points d'un arc ou d'un anneau.
const PAS_DEGRES: f32 = 10.0;

/// L'arc de la mêlée de Veloren posée par le jeu : la portée du jeu est
/// `rayon de l'attaquant + échelle * range` (`melee.rs`), demi-angle
/// `max_angle` autour du regard, à mi-corps. Le jeu y ajoute le rayon de la
/// cible (`rad_b`, `atan(rad_b / dist)`), propre à chaque cible : pas montré.
fn zone_melee(melee: InfoMelee, corps: &comp::Body, testee: bool) -> Zone {
    let portee = ECHELLE * (corps.max_radius() + melee.range);
    let demi = melee.max_angle.to_degrees();
    let n = ((2.0 * demi / PAS_DEGRES).ceil() as usize).max(1);
    let point = |deg: f32| {
        let r = deg.to_radians();
        [portee * r.sin(), portee * r.cos(), 0.0]
    };
    let mut segments = vec![([0.0; 3], point(-demi)), ([0.0; 3], point(demi))];
    for i in 0..n {
        let a = -demi + 2.0 * demi * i as f32 / n as f32;
        let b = -demi + 2.0 * demi * (i + 1) as f32 / n as f32;
        segments.push((point(a), point(b)));
    }
    Zone {
        genre: GenreAtelier::Melee,
        segments,
        centre: [0.0, 0.0, 0.5 * corps.height() * ECHELLE],
        testee,
    }
}

/// Le cône d'un rayon : l'axe, quatre arêtes et l'anneau du bout.
fn zone_rayon(rayon: InfoRayon) -> Zone {
    let axe = rayon.direction.normalized();
    let haut = if axe.z.abs() > 0.99 {
        Vec3::unit_y()
    } else {
        Vec3::unit_z()
    };
    let droite = axe.cross(haut).normalized();
    let haut = droite.cross(axe).normalized();
    let fin = rayon.depart + axe * rayon.portee;
    let mut segments = vec![(rayon.depart.into_array(), fin.into_array())];
    for dir in [haut, -haut, droite, -droite] {
        segments.push((
            (rayon.depart + dir * rayon.rayon_depart).into_array(),
            (fin + dir * rayon.rayon_fin).into_array(),
        ));
    }
    let n = (360.0 / PAS_DEGRES) as usize;
    let anneau = |i: usize| {
        let r = (i as f32 * PAS_DEGRES).to_radians();
        (fin + (droite * r.cos() + haut * r.sin()) * rayon.rayon_fin).into_array()
    };
    segments.extend((0..n).map(|i| (anneau(i), anneau(i + 1))));
    Zone {
        genre: GenreAtelier::Rayon,
        segments,
        centre: [0.0; 3],
        testee: true,
    }
}

/// La trajectoire d'un tir, de proche en proche.
fn zone_tir(tir: &Tir) -> Zone {
    Zone {
        genre: GenreAtelier::Projectile,
        segments: tir
            .points
            .windows(2)
            .map(|w| (w[0].into_array(), w[1].into_array()))
            .collect(),
        centre: [0.0; 3],
        testee: true,
    }
}

/// Toutes les zones de l'image que le banc vient de jouer ; `appliquee_avant` :
/// le `Melee` de l'image d'avant avait déjà été testé par `melee::Sys` (le jeu
/// ne teste une zone qu'une fois, sauf coup soutenu).
pub fn zones(banc: &Banc, etat: &CharacterState, appliquee_avant: bool) -> Vec<Zone> {
    let corps = banc.corps_complet();
    let mut zones: Vec<Zone> = zone(etat, &corps).into_iter().collect();
    // Une mêlée à zone GU est déjà montrée ci-dessus.
    zones.extend(
        banc.melee()
            .filter(|m| !m.zone_gu)
            .map(|m| zone_melee(m, &corps, m.appliquee && (!appliquee_avant || m.soutenu))),
    );
    zones.extend(banc.rayon().map(zone_rayon));
    zones.extend(banc.tirs().iter().map(zone_tir));
    zones
}

/// Le nom de la variante d'un état.
fn nom_etat(etat: &CharacterState) -> String {
    format!("{etat:?}")
        .chars()
        .take_while(|c| c.is_alphanumeric())
        .collect()
}

/// Les touches à appuyer ou relâcher à chaque image, selon le geste.
struct Joueur {
    geste: Geste,
    /// Images passées depuis le début.
    image: u32,
    /// Coups commencés (entrées en préparation), pour l'enchaînement.
    commences: u8,
    /// Une touche a été appuyée l'image d'avant : on la relâche.
    a_relacher: Vec<InputKind>,
    /// Nombre de coups commencés au dernier appui d'enchaînement.
    appui_pour: Option<u8>,
    en_preparation: bool,
}

impl Joueur {
    fn new(geste: Geste) -> Self {
        Self {
            geste,
            image: 0,
            commences: 0,
            a_relacher: Vec::new(),
            appui_pour: None,
            en_preparation: false,
        }
    }

    /// Les entrées de la prochaine image, vu l'état de la dernière.
    fn entrees(&mut self, banc: &mut Banc) {
        for touche in self.a_relacher.drain(..) {
            banc.relacher(touche);
        }
        let etat = banc.etat();
        let phase = etat.stage_section();
        let i = self.image;
        match self.geste {
            Geste::Enchainement { touche, coups } => {
                let prep = phase == Some(StageSection::Buildup);
                if prep && !self.en_preparation {
                    self.commences += 1;
                }
                self.en_preparation = prep;
                // Premier clic tout de suite ; les suivants quand le coup en
                // cours a frappé (ou récupère) : c'est là qu'on enchaîne.
                let frappe = matches!(phase, Some(StageSection::Action | StageSection::Recover));
                let pret = i == 0 || frappe;
                if self.commences < coups
                    && pret
                    && self.appui_pour != Some(self.commences)
                    && (i == 0 || self.commences > 0)
                {
                    self.appui_pour = Some(self.commences);
                    banc.appuyer(touche);
                    self.a_relacher.push(touche);
                }
            },
            Geste::Maintenu { touche, secondes } => {
                if i == 0 {
                    banc.appuyer(touche);
                }
                if i == (secondes * IMAGES_PAR_SECONDE as f32).round() as u32 {
                    banc.relacher(touche);
                }
            },
            Geste::GardePuis { touche } => {
                if i == 0 {
                    banc.appuyer(InputKind::Secondary);
                } else if i == IMAGES_DE_GARDE {
                    banc.appuyer(touche);
                } else if i == IMAGES_DE_GARDE + 1 {
                    banc.relacher(touche);
                    banc.relacher(InputKind::Secondary);
                }
            },
            Geste::Competence { .. } => self.un_appui(banc, InputKind::Ability(0)),
            Geste::Ultime { .. } => self.un_appui(banc, InputKind::Ability(TOUCHE_ULTIME)),
        }
        self.image += 1;
    }

    fn un_appui(&mut self, banc: &mut Banc, touche: InputKind) {
        if self.image == 0 {
            banc.appuyer(touche);
            self.a_relacher.push(touche);
        }
    }

    /// Le geste est donné en entier (il n'y a plus de touche à venir).
    fn fini(&self) -> bool {
        match self.geste {
            Geste::Enchainement { coups, .. } => self.commences >= coups,
            Geste::Maintenu { secondes, .. } => {
                self.image > (secondes * IMAGES_PAR_SECONDE as f32).round() as u32
            },
            Geste::GardePuis { .. } => self.image > IMAGES_DE_GARDE + 1,
            Geste::Competence { .. } | Geste::Ultime { .. } => self.image > 0,
        }
    }
}

/// Joue la requête avec le vrai système de combat et rend toutes les images.
pub fn simuler_clip(requete: &Requete) -> Clip {
    let classe = registre()
        .jeu(&requete.jeu)
        .unwrap_or_else(|| panic!("jeu d'armes inconnu : {}", requete.jeu))
        .classe
        .clone();
    let place = match &requete.geste {
        Geste::Competence { id } => Some(Place::Competence(id.clone())),
        Geste::Ultime { id } => Some(Place::Ultime(id.clone())),
        _ => None,
    };
    let mut banc = Banc::nouveau_place(
        requete.peuple,
        requete.sexe,
        &classe,
        &requete.jeu,
        requete.niveau,
        place.as_ref(),
    );
    // Avant le premier appui, la pose arme sortie (images non enregistrées).
    banc.mettre_en_place();
    let plafond = PLAFOND_SECONDES * IMAGES_PAR_SECONDE;
    let mut joueur = Joueur::new(requete.geste.clone());
    let mut images = Vec::new();
    // Le geste a commencé quand l'état a quitté `Wielding` au moins une fois.
    let mut commence = false;
    // Image où le geste est fini et le personnage de retour en garde.
    let mut retour: Option<usize> = None;
    // `melee::Sys` avait testé le `Melee` de l'image d'avant ?
    let mut appliquee_avant = false;
    // Les trajectoires de tirs encore en vol : (dernière image, zone).
    let mut en_vol: Vec<(usize, Zone)> = Vec::new();
    while (images.len() as u32) < plafond {
        joueur.entrees(&mut banc);
        banc.image();
        let etat = banc.etat();
        let attente = matches!(etat, CharacterState::Wielding(_));
        commence |= !attente;
        let numero = images.len();
        let mut zones = zones(&banc, &etat, appliquee_avant);
        appliquee_avant = banc.melee().is_some_and(|m| m.appliquee);
        // Un tir reste dessiné de son image jusqu'à la fin de sa vie.
        en_vol.retain(|(fin, _)| *fin >= numero);
        zones.extend(en_vol.iter().map(|(_, z)| z.clone()));
        for tir in banc.tirs() {
            let vie = (tir.duree * IMAGES_PAR_SECONDE as f32) as usize;
            en_vol.push((numero + vie, zone_tir(tir)));
        }
        images.push(Image {
            os: banc.os(),
            phase: etat.stage_section(),
            etat: nom_etat(&etat),
            capacite: banc.capacite(),
            zones,
        });
        if commence && attente && joueur.fini() {
            let depuis = *retour.get_or_insert(numero);
            if numero - depuis >= IMAGES_APRES_RETOUR as usize {
                break;
            }
        }
    }
    Clip {
        images_par_seconde: IMAGES_PAR_SECONDE,
        images,
    }
}
