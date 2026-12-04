//! Le catalogue des gestes : tout ce que l'atelier peut jouer, lu dans le
//! registre du jeu (`registre()`) et dans le jeu de coups
//! (`icebreaker_jeu_coups`), jamais écrit à la main. Un jeu d'armes offre ses
//! gestes de base (clic gauche, clic droit, garde puis poussée) et chacune de
//! ses compétences, une fois par niveau où sa capacité change ; chaque classe
//! offre tous ses ultimes.

use crate::{
    banc::inventaire,
    simulation::{Geste, Requete},
};
use common::{
    comp::{
        InputKind,
        humanoid::{ALL_BODY_TYPES, ALL_SPECIES, BodyType, Species},
    },
    icebreaker_competences::{Competence, JeuArmes, NIVEAU_DEPART, Sorte, registre},
    icebreaker_jeu_coups,
};
use serde::Serialize;
use std::collections::BTreeSet;

/// Secondes de clic maintenu pour une arme de Veloren, et de garde tenue.
const SECONDES_MAINTENU: f32 = 1.0;

/// Un peuple jouable.
#[derive(Clone, Debug, Serialize)]
pub struct Peuple {
    /// Le nom du peuple en minuscules (`human`, `orc`...), comme `peuples.ron`.
    pub id: String,
    #[serde(skip)]
    pub espece: Species,
}

/// Un sexe du corps.
#[derive(Clone, Debug, Serialize)]
pub struct Sexe {
    pub id: String,
    #[serde(skip)]
    pub corps: BodyType,
}

/// Un geste à jouer : de quoi faire une `Requete`.
#[derive(Clone, Debug, Serialize)]
pub struct GesteCat {
    /// Unique dans le catalogue (`clic_gauche`, `competence:coup_brutal:3`...).
    pub id: String,
    /// Ce que le joueur lit.
    pub libelle: String,
    /// Le jeu d'armes avec lequel on le joue.
    pub jeu: String,
    pub niveau: u8,
    pub geste: Geste,
}

impl GesteCat {
    /// La requête de simulation de ce geste pour un peuple et un sexe.
    pub fn requete(&self, peuple: Species, sexe: BodyType) -> Requete {
        Requete {
            peuple,
            sexe,
            jeu: self.jeu.clone(),
            geste: self.geste.clone(),
            niveau: self.niveau,
        }
    }
}

/// Un jeu d'armes et ses gestes.
#[derive(Clone, Debug, Serialize)]
pub struct JeuCat {
    pub id: String,
    pub nom: String,
    pub classe: String,
    pub gestes: Vec<GesteCat>,
}

/// Une classe et ses ultimes (tous, pas seulement celui qui est placé).
#[derive(Clone, Debug, Serialize)]
pub struct ClasseCat {
    pub id: String,
    pub ultimes: Vec<GesteCat>,
}

/// Tout ce que l'atelier propose.
#[derive(Clone, Debug, Serialize)]
pub struct Catalogue {
    pub peuples: Vec<Peuple>,
    pub sexes: Vec<Sexe>,
    pub jeux: Vec<JeuCat>,
    pub classes: Vec<ClasseCat>,
}

/// Les niveaux où l'on liste une compétence : le premier, puis chaque niveau
/// dont l'entrée de `niveaux` change la capacité (le niveau `i + 2` pour
/// l'entrée `i`).
fn niveaux_listes(competence: &Competence) -> Vec<u8> {
    let changements = competence
        .niveaux
        .iter()
        .zip(NIVEAU_DEPART + 1..)
        .filter(|(n, _)| n.capacite.is_some())
        .map(|(_, niveau)| niveau);
    std::iter::once(NIVEAU_DEPART).chain(changements).collect()
}

/// Les gestes de base du jeu d'armes `jeu` : ceux que le jeu offre pour les
/// armes tenues (notre jeu de coups s'il y en a un, sinon le combat de
/// Veloren).
fn gestes_de_base(jeu: &str) -> Vec<GesteCat> {
    let geste = |id: &str, libelle: String, geste: Geste| GesteCat {
        id: id.to_owned(),
        libelle,
        jeu: jeu.to_owned(),
        niveau: NIVEAU_DEPART,
        geste,
    };
    let coups = icebreaker_jeu_coups::registre()
        .nom_en_main(Some(&inventaire(jeu)))
        .and_then(|nom| icebreaker_jeu_coups::registre().jeu(nom));
    let Some(coups) = coups else {
        return vec![
            geste(
                "clic_gauche",
                "Clic gauche maintenu".to_owned(),
                Geste::Maintenu {
                    touche: InputKind::Primary,
                    secondes: SECONDES_MAINTENU,
                },
            ),
            geste(
                "clic_droit",
                "Clic droit maintenu".to_owned(),
                Geste::Maintenu {
                    touche: InputKind::Secondary,
                    secondes: SECONDES_MAINTENU,
                },
            ),
        ];
    };
    let noms: Vec<&str> = coups.leger.iter().map(|c| c.nom.as_str()).collect();
    let mut gestes = vec![geste(
        "clic_gauche",
        format!("Clic gauche enchaîné : {}", noms.join(", ")),
        Geste::Enchainement {
            touche: InputKind::Primary,
            coups: coups.leger.len() as u8,
        },
    )];
    if let Some(lourd) = &coups.lourd {
        gestes.push(geste(
            "clic_droit",
            format!("Clic droit maintenu : {}", lourd.coup.nom),
            Geste::Maintenu {
                touche: InputKind::Secondary,
                secondes: lourd.charge_max,
            },
        ));
    } else if coups.garde.is_some() {
        gestes.push(geste(
            "clic_droit",
            "Clic droit maintenu : garde".to_owned(),
            Geste::Maintenu {
                touche: InputKind::Secondary,
                secondes: SECONDES_MAINTENU,
            },
        ));
    }
    if let Some(poussee) = &coups.depuis_garde {
        gestes.push(geste(
            "garde_poussee",
            format!("Garde puis clic gauche : {}", poussee.nom),
            Geste::GardePuis {
                touche: InputKind::Primary,
            },
        ));
    }
    gestes
}

/// Le jeu d'armes `id` du registre, ou une erreur qui le nomme.
pub fn jeu_du_registre(id: &str) -> Result<&'static JeuArmes, String> {
    registre()
        .jeu(id)
        .ok_or_else(|| format!("jeu d'armes introuvable dans le registre : {id}"))
}

/// Les jeux d'armes du registre, avec leurs gestes.
fn jeux() -> Vec<JeuCat> {
    let registre = registre();
    let ids: BTreeSet<&str> = registre
        .competences()
        .iter()
        .filter_map(|e| match &e.sorte {
            Sorte::Arme { jeu } => Some(jeu.as_str()),
            Sorte::Ultime { .. } => None,
        })
        .collect();
    ids.into_iter()
        .map(|id| (id, jeu_du_registre(id).unwrap_or_else(|e| panic!("{e}"))))
        .map(|(id, jeu)| {
            let mut gestes = gestes_de_base(id);
            for (competence_id, competence) in &jeu.competences {
                let niveaux = niveaux_listes(competence);
                for &niveau in &niveaux {
                    let libelle = if niveaux.len() > 1 {
                        format!("{} (niveau {niveau})", competence.nom)
                    } else {
                        competence.nom.clone()
                    };
                    gestes.push(GesteCat {
                        id: format!("competence:{competence_id}:{niveau}"),
                        libelle,
                        jeu: id.to_owned(),
                        niveau,
                        geste: Geste::Competence {
                            id: competence_id.clone(),
                        },
                    });
                }
            }
            JeuCat {
                id: id.to_owned(),
                nom: jeu.nom.clone(),
                classe: jeu.classe.clone(),
                gestes,
            }
        })
        .collect()
}

/// Les classes qui ont des jeux d'armes, avec tous leurs ultimes (joués avec
/// le jeu d'armes par défaut de la classe).
fn classes(jeux: &[JeuCat]) -> Vec<ClasseCat> {
    let registre = registre();
    let ids: BTreeSet<&str> = jeux.iter().map(|j| j.classe.as_str()).collect();
    ids.into_iter()
        .map(|classe| {
            let jeu = registre
                .jeu_par_defaut(classe)
                .map(|(id, _)| id.to_owned())
                .unwrap_or_else(|| panic!("classe sans jeu d'armes dans le registre : {classe}"));
            let ultimes = registre
                .ultimes_de(classe)
                .iter()
                .map(|(id, ultime)| GesteCat {
                    id: format!("ultime:{id}"),
                    libelle: ultime.nom.clone(),
                    jeu: jeu.clone(),
                    niveau: NIVEAU_DEPART,
                    geste: Geste::Ultime { id: id.clone() },
                })
                .collect();
            ClasseCat {
                id: classe.to_owned(),
                ultimes,
            }
        })
        .collect()
}

/// Le catalogue complet : peuples, sexes, jeux d'armes et classes.
pub fn catalogue() -> Catalogue {
    let jeux = jeux();
    let classes = classes(&jeux);
    Catalogue {
        peuples: ALL_SPECIES
            .iter()
            .map(|&espece| Peuple {
                id: format!("{espece:?}").to_lowercase(),
                espece,
            })
            .collect(),
        sexes: ALL_BODY_TYPES
            .iter()
            .map(|&corps| Sexe {
                id: format!("{corps:?}").to_lowercase(),
                corps,
            })
            .collect(),
        jeux,
        classes,
    }
}
