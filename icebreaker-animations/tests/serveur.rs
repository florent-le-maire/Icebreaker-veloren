//! AN.4 : la logique du serveur HTTP (requête → réponse), sans réseau.

use icebreaker_animations::{FamilleDeCorps, Humanoides, serveur::repondre};
use std::collections::BTreeSet;

fn get(cible: &str) -> icebreaker_animations::serveur::Reponse {
    let famille: &dyn FamilleDeCorps = &Humanoides;
    repondre(&[("humanoides", famille)], "GET", cible)
}

fn json(cible: &str) -> serde_json::Value {
    let r = get(cible);
    assert_eq!(
        r.statut,
        200,
        "{cible} : {}",
        String::from_utf8_lossy(&r.corps)
    );
    serde_json::from_slice(&r.corps).expect("JSON")
}

#[test]
fn requete_inconnue_400() {
    let base = "famille=humanoides&peuple=human&sexe=male&jeu=grande_epee";
    for cible in [
        // peuple inconnu, sexe inconnu, jeu inconnu, famille inconnue
        "/modele?famille=humanoides&peuple=gobelin&sexe=male&jeu=grande_epee".to_owned(),
        "/modele?famille=humanoides&peuple=human&sexe=x&jeu=grande_epee".to_owned(),
        "/modele?famille=humanoides&peuple=human&sexe=male&jeu=baguette".to_owned(),
        "/modele?famille=dragons&peuple=human&sexe=male&jeu=grande_epee".to_owned(),
        // paramètre manquant
        "/modele?famille=humanoides&sexe=male&jeu=grande_epee".to_owned(),
        "/modele".to_owned(),
        "/clip?famille=humanoides&peuple=human&sexe=male&jeu=grande_epee".to_owned(),
        // geste inconnu, niveau illisible
        format!("/clip?{base}&geste=danse&niveau=1"),
        format!("/clip?{base}&geste=clic_gauche&niveau=beaucoup"),
        // niveau au-dessus du maximum de la compétence, ou zéro
        format!("/clip?{base}&geste=clic_gauche&niveau=0"),
        "/clip?famille=humanoides&peuple=human&sexe=male&jeu=hache&geste=competence:coup_brutal:1&\
         niveau=99"
            .to_owned(),
        // pourcentage cassé, requête sans sens
        format!("/clip?{base}&geste=%zz&niveau=1"),
        "/modele?=&&==".to_owned(),
    ] {
        let r = get(&cible);
        assert_eq!(r.statut, 400, "{cible}");
        assert!(!r.corps.is_empty(), "{cible} : message attendu");
    }
    // Un chemin inconnu : 404 ; une autre méthode : pas de panique, pas 200.
    assert_eq!(get("/nimporte/quoi").statut, 404);
    let famille: &dyn FamilleDeCorps = &Humanoides;
    assert_eq!(
        repondre(&[("humanoides", famille)], "POST", "/catalogue").statut,
        405
    );
}

#[test]
fn catalogue_modele_et_clip_en_json() {
    let c = json("/catalogue");
    assert!(c["jeux"].as_array().is_some_and(|j| !j.is_empty()));
    // Les peuples du catalogue sont les clés qu'accepte /modele.
    let peuples: BTreeSet<&str> = c["peuples"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    assert!(peuples.contains("orc") && peuples.contains("danari"));
    let m = json("/modele?famille=humanoides&peuple=orc&sexe=female&jeu=epee_bouclier");
    assert_eq!(m["os"].as_array().unwrap().len(), 16);
    // Un geste du catalogue, y compris à identifiant avec « : » encodé ou non.
    for geste in [
        "clic_gauche",
        "competence:coup_brutal:3",
        "competence%3Acoup_brutal%3A3",
    ] {
        let cible = format!(
            "/clip?famille=humanoides&peuple=human&sexe=male&jeu=hache&geste={geste}&niveau=3"
        );
        let clip = json(&cible);
        assert!(clip["images_par_seconde"].as_u64().unwrap() > 0);
        assert!(!clip["images"].as_array().unwrap().is_empty());
    }
    // La page, cherchée depuis la racine du dépôt comme le fait le serveur.
    std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/..")).unwrap();
    let page = get("/");
    assert_eq!(page.statut, 200);
    assert!(page.genre.starts_with("text/html"));
    let script = get("/animations.js");
    assert_eq!(script.statut, 200);
    assert!(script.genre.starts_with("text/javascript"));
}

#[test]
fn zone_de_melee_dans_le_json() {
    // La page (AN.6) dessine les zones : le genre et les segments sont dans le
    // JSON.
    let clip = json(
        "/clip?famille=humanoides&peuple=human&sexe=male&jeu=hache&geste=competence:coup_brutal:1&\
         niveau=1",
    );
    let zones: Vec<_> = clip["images"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|i| i["zones"].as_array().unwrap())
        .collect();
    assert!(zones.iter().any(|z| z["genre"] == "Melee"));
    assert!(
        zones
            .iter()
            .all(|z| !z["segments"].as_array().unwrap().is_empty())
    );
}
