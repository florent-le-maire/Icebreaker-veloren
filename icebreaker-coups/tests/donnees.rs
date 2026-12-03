//! GU.1 : le format des jeux de coups, lu dans les vrais fichiers de `assets/icebreaker/coups/`.

use icebreaker_coups::{Armes, JeuDeCoups, Peuples, effectif};

fn lire<T: serde::de::DeserializeOwned>(nom: &str) -> T {
    let chemin = format!("{}/../assets/icebreaker/coups/{nom}.ron", env!("CARGO_MANIFEST_DIR"));
    let texte = std::fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{chemin} : {e}"));
    ron::from_str(&texte).unwrap_or_else(|e| panic!("{chemin} : {e}"))
}

// GU-5, GU-6 : la grande épée a trois coups légers et un lourd ; l'épée-bouclier trois coups, une garde et une poussée.
#[test]
fn grande_epee_et_epee_bouclier_se_chargent() {
    let ge: JeuDeCoups = lire("grande_epee");
    ge.valider().unwrap();
    assert_eq!(ge.leger.len(), 3);
    assert!(ge.lourd.is_some());
    assert!(ge.garde.is_none());

    let eb: JeuDeCoups = lire("epee_bouclier");
    eb.valider().unwrap();
    assert_eq!(eb.leger.len(), 3);
    assert!(eb.garde.is_some());
    assert!(eb.depuis_garde.is_some());
    assert!(eb.lourd.is_none());
}

#[test]
fn valider_refuse_un_temps_nul() {
    let mut jeu: JeuDeCoups = lire("grande_epee");
    jeu.leger[1].frappe = 0.0;
    assert!(jeu.valider().is_err());
    let mut jeu: JeuDeCoups = lire("grande_epee");
    jeu.leger[0].preparation = -0.1;
    assert!(jeu.valider().is_err());
}

#[test]
fn valider_refuse_un_enchainement_vide() {
    let mut jeu: JeuDeCoups = lire("epee_bouclier");
    jeu.leger.clear();
    assert!(jeu.valider().is_err());
}

#[test]
fn valider_refuse_une_charge_nulle() {
    let mut jeu: JeuDeCoups = lire("grande_epee");
    jeu.lourd.as_mut().unwrap().charge_max = 0.0;
    assert!(jeu.valider().is_err());
}

// GU-1 : le jeu vient des mains tenues ; une arme sans jeu garde le combat de Veloren.
#[test]
fn armes_trouve_le_jeu_selon_les_mains() {
    let armes: Armes = lire("armes");
    assert_eq!(armes.jeu_pour(("Sword", "Two"), None), Some("grande_epee"));
    assert_eq!(
        armes.jeu_pour(("Sword", "One"), Some("Shield")),
        Some("epee_bouclier")
    );
    assert_eq!(armes.jeu_pour(("Sword", "One"), None), None);
    assert_eq!(armes.jeu_pour(("Axe", "Two"), None), None);
}

// Chaque jeu nommé dans armes.ron existe.
#[test]
fn chaque_jeu_de_armes_existe() {
    let armes: Armes = lire("armes");
    for entree in &armes.jeux {
        let jeu: JeuDeCoups = lire(&entree.jeu);
        jeu.valider().unwrap();
    }
}

// GU-1 : un peuple change vitesse, dégâts et portée.
#[test]
fn un_peuple_plus_lent_allonge_les_temps() {
    let jeu: JeuDeCoups = lire("grande_epee");
    let coup = &jeu.leger[0];
    let lent = icebreaker_coups::Facteurs {
        vitesse: 0.8,
        degats: 1.5,
        portee: 1.25,
    };
    let e = effectif(coup, &lent);
    assert!((e.preparation - coup.preparation / 0.8).abs() < 1e-5);
    assert!((e.frappe - coup.frappe / 0.8).abs() < 1e-5);
    assert!((e.recuperation - coup.recuperation / 0.8).abs() < 1e-5);
    assert!((e.enchainer - coup.enchainer / 0.8).abs() < 1e-5);
    assert!((e.degats - coup.degats * 1.5).abs() < 1e-5);
    assert!((e.zone.portee() - coup.zone.portee() * 1.25).abs() < 1e-5);
}

#[test]
fn race_absente_vaut_un() {
    let peuples: Peuples = lire("peuples");
    let f = peuples.facteurs("inconnue");
    assert_eq!((f.vitesse, f.degats, f.portee), (1.0, 1.0, 1.0));
}

// Le fichier des peuples a les six races (clés de `ennemis/races.ron`), et l'orc frappe plus lentement que l'humain.
#[test]
fn peuples_connait_les_six_races() {
    let peuples: Peuples = lire("peuples");
    for race in ["human", "orc", "dwarf", "elf", "draugr", "danari"] {
        assert!(peuples.races.contains_key(race), "race {race} absente");
    }
    assert!(peuples.facteurs("orc").vitesse < peuples.facteurs("human").vitesse);
}

// GU-1 (GU.8) : un peuple joue le même jeu de coups avec ses chiffres : tous ses coups (légers, lourd, poussée) passent
// par `effectif`.
#[test]
fn le_jeu_d_un_peuple_lent_a_tous_ses_coups_plus_longs() {
    let lent = icebreaker_coups::Facteurs {
        vitesse: 0.8,
        degats: 1.2,
        portee: 1.0,
    };
    let ge: JeuDeCoups = lire("grande_epee");
    let ge_lent = ge.pour_peuple(&lent);
    for (a, b) in ge.leger.iter().zip(&ge_lent.leger) {
        assert!(b.preparation > a.preparation && b.degats > a.degats, "{}", a.nom);
    }
    let (lourd, lourd_lent) = (ge.lourd.unwrap(), ge_lent.lourd.unwrap());
    assert!(lourd_lent.coup.frappe > lourd.coup.frappe);

    let eb: JeuDeCoups = lire("epee_bouclier");
    let eb_lent = eb.pour_peuple(&lent);
    assert!(eb_lent.depuis_garde.unwrap().recuperation > eb.depuis_garde.unwrap().recuperation);
}

// GU.10 : `/entrainement arme` dit ce que font les clics (GU-5, GU-6).
#[test]
fn touches_disent_ce_que_font_les_clics() {
    let ge: JeuDeCoups = lire("grande_epee");
    assert_eq!(
        ge.touches(),
        "clic gauche : Slash horizontal → Slash horizontal retour → Slash vertical ; clic droit tenu : Attaque lourde \
         (abattue verticale)"
    );
    let eb: JeuDeCoups = lire("epee_bouclier");
    assert_eq!(
        eb.touches(),
        "clic gauche : Slash gauche-droite → Slash droite-gauche → Estoc ; clic droit tenu : garde ; clic gauche en \
         garde : Poussée au bouclier"
    );
}
