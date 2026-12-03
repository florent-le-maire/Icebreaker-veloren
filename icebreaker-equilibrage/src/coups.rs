//! Icebreaker GU.10 : les jeux de coups de mêlée (jalon GU, `docs/icebreaker/PLAN-GUERRIER.md`) dans l'onglet
//! Combat, sous les compétences : un coup par ligne, lu dans `assets/icebreaker/coups/` par le registre du jeu.

use crate::{
    hyp::Hyp,
    style::{self, Nb, Val, a1, accent, col, col_longue},
};
use anyhow::Result;
use common::icebreaker_jeu_coups::{
    coups::{Coup, Forme, JeuDeCoups, Sens},
    registre,
};
use rust_xlsxwriter::Worksheet;

/// Un coup à écrire : le coup, le clic qui le lance, sa charge (lourd), s'il s'enchaîne (léger).
struct Ligne<'a> {
    jeu: &'a str,
    coup: &'a Coup,
    clic: String,
    charge: Option<(f32, f32, f32)>,
    enchaine: bool,
    note: String,
}

fn lignes_de<'a>(nom: &'a str, jeu: &'a JeuDeCoups) -> Vec<Ligne<'a>> {
    let mut lignes: Vec<Ligne> = jeu
        .leger
        .iter()
        .enumerate()
        .map(|(i, coup)| Ligne {
            jeu: nom,
            coup,
            clic: format!("clic gauche {}", i + 1),
            charge: None,
            enchaine: true,
            note: String::new(),
        })
        .collect();
    if let Some(lourd) = &jeu.lourd {
        lignes.push(Ligne {
            jeu: nom,
            coup: &lourd.coup,
            clic: "clic droit tenu".into(),
            charge: Some((lourd.charge_max, lourd.endurance_par_seconde, lourd.bonus_max)),
            enchaine: false,
            note: "chargé à fond".into(),
        });
    }
    if let Some(coup) = &jeu.depuis_garde {
        let garde = jeu.garde.as_ref().map_or(String::new(), |g| {
            format!(
                "garde (clic droit tenu) : {:.0}° devant, parade {:.2} s au lever, déplacement × {:.2}",
                g.angle, g.parade, g.vitesse_deplacement
            )
        });
        lignes.push(Ligne {
            jeu: nom,
            coup,
            clic: "clic gauche en garde".into(),
            charge: None,
            enchaine: false,
            note: garde,
        });
    }
    lignes
}

fn zone(forme: &Forme) -> String {
    match forme {
        Forme::Arc { portee, angle, sens, .. } => {
            let sens = match sens {
                Sens::GaucheDroite => "gauche→droite",
                Sens::DroiteGauche => "droite→gauche",
            };
            format!("arc {angle:.0}° sur {portee:.1} blocs, {sens}")
        },
        Forme::Bande { portee, largeur, .. } => format!("bande de {largeur:.1} sur {portee:.1} blocs, de haut en bas"),
        Forme::Estoc { portee, largeur } => format!("estoc de {largeur:.1} sur {portee:.1} blocs"),
    }
}

/// Écrit le tableau à partir de `depart` ; `largeurs` : celles des colonnes du tableau du haut, remises après.
/// Renvoie le nombre de coups écrits.
pub fn ecrire(feuille: &mut Worksheet, depart: u32, hyp: &Hyp, largeurs: &[f64]) -> Result<usize> {
    let jeux = registre().jeux();
    let lignes: Vec<Ligne> = jeux.iter().flat_map(|(nom, jeu)| lignes_de(nom, jeu)).collect();
    if lignes.is_empty() {
        return Ok(0);
    }
    let colonnes = [
        col("Jeu de coups", 14.0, Nb::Texte),
        col("Coup", 22.0, Nb::Texte),
        col("Clic", 14.0, Nb::Texte),
        col("Préparation", 9.0, Nb::Secondes),
        col("Frappe", 9.0, Nb::Secondes),
        col("Récupération", 9.0, Nb::Secondes),
        col("Charge", 9.0, Nb::Secondes),
        col("Temps du coup seul", 9.0, Nb::Secondes),
        col("Temps dans l'enchaînement", 10.0, Nb::Secondes),
        col("Dégâts de base", 9.0, Nb::Dec1),
        col("Puissance de l'arme", 9.0, Nb::Fois),
        col("Contre une créature", 9.0, Nb::Fois),
        col("Dégâts par coup", 9.0, Nb::Dec1),
        col("Endurance", 9.0, Nb::Dec1),
        col("Dégâts par seconde (enchaînement)", 11.0, Nb::Dec1),
        col("Dégâts par point d'endurance", 11.0, Nb::Dec2),
        col("Équilibre", 9.0, Nb::Dec1),
        col("Zone", 30.0, Nb::Texte),
        col_longue("Notes", 60.0),
    ];
    style::section(
        feuille,
        depart,
        colonnes.len() as u16 - 1,
        "Jeux de coups (grande épée, épée et bouclier : clics gauche et droit, jalon GU)",
        accent::COMBAT,
    )?;
    let entete = depart + 1;
    let melee = hyp.v("combat.melee");
    let valeurs: Vec<Vec<Val>> = lignes
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let r = entete + 1 + i as u32;
            let c = l.coup;
            let (charge, par_seconde, bonus) = l.charge.unwrap_or((0.0, 0.0, 0.0));
            let (prep, frappe, recup) = (f64::from(c.preparation), f64::from(c.frappe), f64::from(c.recuperation));
            let seul = prep + frappe + recup + f64::from(charge);
            // GU-4 : un clic pendant la frappe lance le coup suivant dès la fin de la frappe, sans récupération.
            let (enchaine_f, enchaine) = if l.enchaine {
                (format!("={}+{}", a1(r, 3), a1(r, 4)), prep + frappe)
            } else {
                (format!("={}", a1(r, 7)), seul)
            };
            let base = f64::from(c.degats * (1.0 + bonus));
            let cle = format!("jeu.{}.puissance", l.jeu);
            let (puissance_v, puissance) = if hyp.existe(&cle) {
                (Val::F(format!("={}", hyp.r(&cle)), hyp.v(&cle)), hyp.v(&cle))
            } else {
                (Val::N(1.0), 1.0)
            };
            let par_coup = base * puissance * melee;
            let endurance = f64::from(c.endurance + charge * par_seconde);
            let mut notes = Vec::new();
            if l.charge.is_some() {
                notes.push(format!(
                    "{} ; dégâts de base × {:.1} à charge pleine, {par_seconde:.0} d'endurance par seconde tenue",
                    l.note,
                    1.0 + bonus
                ));
            } else if !l.note.is_empty() {
                notes.push(l.note.clone());
            }
            if l.enchaine {
                notes.push(format!("fenêtre d'enchaînement : la frappe et {:.2} s après", c.enchainer));
            }
            vec![
                Val::t(l.jeu),
                Val::t(&c.nom),
                Val::t(&l.clic),
                Val::N(prep),
                Val::N(frappe),
                Val::N(recup),
                if l.charge.is_some() { Val::N(f64::from(charge)) } else { Val::Vide },
                Val::F(format!("=SUM({}:{})", a1(r, 3), a1(r, 6)), seul),
                Val::F(enchaine_f, enchaine),
                Val::N(base),
                puissance_v,
                Val::F(format!("={}", hyp.r("combat.melee")), melee),
                Val::F(format!("={}*{}*{}", a1(r, 9), a1(r, 10), a1(r, 11)), par_coup),
                Val::N(endurance),
                Val::F(format!("={}/{}", a1(r, 12), a1(r, 8)), par_coup / enchaine),
                Val::F(format!("={}/{}", a1(r, 12), a1(r, 13)), par_coup / endurance),
                Val::N(f64::from(c.equilibre)),
                Val::t(zone(&c.zone)),
                Val::t(notes.join(" ; ")),
            ]
        })
        .collect();
    style::tableau(feuille, entete, 0, accent::COMBAT, &[], &colonnes, &valeurs, |i| lignes[i].jeu.to_string())?;
    // Les largeurs des colonnes restent celles du tableau du haut.
    for (i, largeur) in largeurs.iter().enumerate() {
        feuille.set_column_width(i as u16, *largeur)?;
    }
    Ok(lignes.len())
}
