//! La logique du serveur HTTP de l'atelier : une requête (méthode, chemin et
//! paramètres) devient une réponse, sans réseau, pour être testée. Le `main` du
//! binaire `atelier-animations` ne fait que lire le socket et appeler
//! `repondre`.
//!
//! `GET /` la page, `GET /animations.js` son script ; `GET /catalogue` ; `GET
//! /modele?famille=&peuple=&sexe=&jeu=` ; `GET /clip?famille=&peuple=&sexe=&
//! jeu=&geste=[&niveau=]`. Tout en JSON ; requête mal formée ou inconnue : 400
//! avec un message ; chemin inconnu : 404.

use crate::famille::FamilleDeCorps;
use serde::Serialize;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// La page de l'atelier, relue à chaque requête (on la modifie sans relancer).
pub const PAGE: &str = "icebreaker-animations/web/animations.html";
/// Le script de la page, relu lui aussi à chaque requête.
pub const SCRIPT: &str = "icebreaker-animations/web/animations.js";

const TEXTE: &str = "text/plain; charset=utf-8";
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";
const JAVASCRIPT: &str = "text/javascript; charset=utf-8";

/// Ce qu'on renvoie au navigateur.
#[derive(Clone, Debug)]
pub struct Reponse {
    pub statut: u16,
    pub genre: &'static str,
    pub corps: Vec<u8>,
}

impl Reponse {
    fn texte(statut: u16, message: impl Into<String>) -> Self {
        Self {
            statut,
            genre: TEXTE,
            corps: message.into().into_bytes(),
        }
    }

    fn json(valeur: &impl Serialize) -> Self {
        match serde_json::to_vec(valeur) {
            Ok(corps) => Self {
                statut: 200,
                genre: JSON,
                corps,
            },
            Err(e) => Self::texte(500, format!("JSON impossible : {e}")),
        }
    }

    /// La ligne d'état HTTP (`200 OK`).
    pub fn ligne_etat(&self) -> &'static str {
        match self.statut {
            200 => "200 OK",
            400 => "400 Bad Request",
            404 => "404 Not Found",
            405 => "405 Method Not Allowed",
            _ => "500 Internal Server Error",
        }
    }
}

/// Défait l'encodage d'URL (`%3A`, `+`) ; `None` si un `%` est cassé.
fn decoder(texte: &str) -> Option<String> {
    let octets = texte.as_bytes();
    let mut sortie = Vec::with_capacity(octets.len());
    let mut i = 0;
    while i < octets.len() {
        match octets[i] {
            b'%' => {
                let hex = texte.get(i + 1..i + 3)?;
                sortie.push(u8::from_str_radix(hex, 16).ok()?);
                i += 3;
            },
            b'+' => {
                sortie.push(b' ');
                i += 1;
            },
            c => {
                sortie.push(c);
                i += 1;
            },
        }
    }
    String::from_utf8(sortie).ok()
}

/// Les paramètres `clé=valeur` de la requête, décodés.
fn parametres(requete: &str) -> Result<Vec<(String, String)>, String> {
    requete
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (cle, valeur) = p.split_once('=').unwrap_or((p, ""));
            match (decoder(cle), decoder(valeur)) {
                (Some(c), Some(v)) if !c.is_empty() => Ok((c, v)),
                _ => Err(format!("paramètre illisible : {p}")),
            }
        })
        .collect()
}

/// La réponse à `methode cible` (`cible` : chemin et requête). `familles` :
/// les familles de corps servies, par nom ; la première est celle du
/// catalogue.
pub fn repondre(familles: &[(&str, &dyn FamilleDeCorps)], methode: &str, cible: &str) -> Reponse {
    let cible = cible.split('#').next().unwrap_or("");
    let (chemin, requete) = cible.split_once('?').unwrap_or((cible, ""));
    if methode != "GET" {
        return Reponse::texte(405, "seul GET est permis");
    }
    let resultat = catch_unwind(AssertUnwindSafe(|| match chemin {
        "/" | "/index.html" => Ok(fichier(PAGE, HTML)),
        "/animations.js" => Ok(fichier(SCRIPT, JAVASCRIPT)),
        "/catalogue" | "/modele" | "/clip" => parametres(requete)
            .map_err(|e| (400, e))
            .and_then(|p| donnees(familles, chemin, &p)),
        _ => Err((404, "introuvable".to_owned())),
    }));
    match resultat {
        Ok(Ok(reponse)) => reponse,
        Ok(Err((statut, message))) => Reponse::texte(statut, message),
        Err(_) => Reponse::texte(500, "erreur interne en jouant la requête"),
    }
}

/// Un fichier de la page, servi tel quel.
fn fichier(chemin: &str, genre: &'static str) -> Reponse {
    match std::fs::read(chemin) {
        Ok(corps) => Reponse {
            statut: 200,
            genre,
            corps,
        },
        Err(e) => Reponse::texte(404, format!("{chemin} : {e}")),
    }
}

/// La valeur du paramètre `nom`, ou un 400 qui le nomme.
fn exiger<'a>(p: &'a [(String, String)], nom: &str) -> Result<&'a str, (u16, String)> {
    p.iter()
        .find(|(c, _)| c == nom)
        .map(|(_, v)| v.as_str())
        .ok_or_else(|| (400, format!("paramètre manquant : {nom}")))
}

/// Le plus haut niveau du geste : celui de sa compétence ; un autre geste
/// (clic, garde, ultime) se joue au niveau du personnage, sans plafond propre.
fn niveau_max(geste: &crate::catalogue::GesteCat) -> u8 {
    use crate::simulation::Geste;
    match &geste.geste {
        Geste::Competence { id } => crate::catalogue::jeu_du_registre(&geste.jeu)
            .ok()
            .and_then(|j| j.competences.iter().find(|(i, _)| i == id))
            .map_or(common::icebreaker_competences::NIVEAU_DEPART, |(_, c)| {
                c.niveau_max()
            }),
        _ => u8::MAX,
    }
}

/// Les points JSON : catalogue, modèle et clip.
fn donnees(
    familles: &[(&str, &dyn FamilleDeCorps)],
    chemin: &str,
    p: &[(String, String)],
) -> Result<Reponse, (u16, String)> {
    let nom = p
        .iter()
        .find(|(c, _)| c == "famille")
        .map(|(_, v)| v.as_str());
    let famille = match nom {
        None if chemin == "/catalogue" => familles.first(),
        None => return Err((400, "paramètre manquant : famille".to_owned())),
        Some(nom) => familles.iter().find(|(n, _)| *n == nom),
    }
    .map(|(_, f)| *f)
    .ok_or_else(|| (400, format!("famille inconnue : {}", nom.unwrap_or(""))))?;
    let catalogue = famille.catalogue();
    if chemin == "/catalogue" {
        return Ok(Reponse::json(&catalogue));
    }
    let peuple = exiger(p, "peuple")?;
    let peuple = catalogue
        .peuples
        .iter()
        .find(|c| c.id == peuple)
        .ok_or_else(|| (400, format!("peuple inconnu : {peuple}")))?;
    let sexe = exiger(p, "sexe")?;
    let sexe = catalogue
        .sexes
        .iter()
        .find(|c| c.id == sexe)
        .ok_or_else(|| (400, format!("sexe inconnu : {sexe}")))?;
    let jeu = exiger(p, "jeu")?;
    if !catalogue.jeux.iter().any(|j| j.id == jeu) {
        return Err((400, format!("jeu d'armes inconnu : {jeu}")));
    }
    if chemin == "/modele" {
        // Le trait demande une requête : le modèle n'en lit que le corps et le jeu.
        let requete = crate::simulation::Requete {
            peuple: peuple.espece,
            sexe: sexe.corps,
            jeu: jeu.to_owned(),
            geste: crate::simulation::Geste::Maintenu {
                touche: common::comp::InputKind::Primary,
                secondes: 0.0,
            },
            niveau: common::icebreaker_competences::NIVEAU_DEPART,
        };
        return Ok(Reponse::json(&famille.modele(&requete)));
    }
    // /clip : le geste est celui du catalogue, pour ce jeu (un ultime se joue
    // avec le jeu par défaut de sa classe).
    let id = exiger(p, "geste")?;
    let geste = catalogue
        .jeux
        .iter()
        .flat_map(|j| &j.gestes)
        .chain(catalogue.classes.iter().flat_map(|k| &k.ultimes))
        .find(|g| g.id == id && g.jeu == jeu)
        .ok_or_else(|| (400, format!("geste inconnu pour {jeu} : {id}")))?;
    let mut requete = geste.requete(peuple.espece, sexe.corps);
    if let Some((_, niveau)) = p.iter().find(|(c, _)| c == "niveau") {
        requete.niveau = niveau
            .parse::<u8>()
            .ok()
            .filter(|n| {
                (common::icebreaker_competences::NIVEAU_DEPART..=niveau_max(geste)).contains(n)
            })
            .ok_or_else(|| (400, format!("niveau illisible : {niveau}")))?;
    }
    Ok(Reponse::json(&famille.clip(&requete)))
}
