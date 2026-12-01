//! Icebreaker : l'onglet « Difficulté » (jalon DF) — les six difficultés d'une expédition
//! (`assets/icebreaker/difficulte.ron`), et ce qu'elles donnent une fois leurs effets multipliés : les ennemis
//! comptés dans de vrais lieux générés, les PV à abattre et les dégâts reçus par rapport à la difficulté par défaut.

use crate::{
    donnees::Donnees,
    style::{self, Nb, Val, a1, col},
};
use anyhow::{Result, anyhow};
use common::icebreaker_difficulte::IcebreakerDifficulte;
use rust_xlsxwriter::{Color, ConditionalFormatDataBar, Format, Worksheet};
use vek::Vec3;
use world::icebreaker::{canyon, foret, grotte};

pub const ONGLET: &str = "Difficulté";
const ACCENT: u32 = 0xBE185D;
/// Grottes, forêts et canyons générés par difficulté (le donjon : les cas de l'onglet Expéditions).
const GRAINES: u64 = 6;

/// Une difficulté, ses réglages et ce qu'on a compté.
#[derive(Clone, Debug)]
pub struct Ligne {
    pub numero: u8,
    pub defaut: bool,
    pub nombre: f64,
    pub pv: f64,
    pub degats: f64,
    /// Les rôles dont le facteur de dégâts n'est pas celui de la ligne (« mage × 0,60 »), ou vide.
    pub degats_roles: String,
    pub habilete: String,
    /// Poids guerrier / archer / mage, ou « tirage du lieu ».
    pub classes: String,
    /// Ennemis en moyenne : donjon moyen, grotte, forêt, canyon.
    pub donjon: f64,
    pub grotte: f64,
    pub foret: f64,
    pub canyon: f64,
}

impl Ligne {
    /// Les ennemis des quatre lieux, ensemble.
    fn ennemis(&self) -> f64 { self.donjon + self.grotte + self.foret + self.canyon }
}

/// Les six lignes : les réglages lus, les lieux générés à chaque difficulté.
pub fn lire(d: &Donnees) -> Result<Vec<Ligne>> {
    let difficultes = IcebreakerDifficulte::actuel();
    let defaut = difficultes.borne(None);
    let mut grottes = grotte::Settings::load().map_err(|e| anyhow!("grotte.ron : {e}"))?;
    let mut forets = foret::Settings::load().map_err(|e| anyhow!("foret.ron : {e}"))?;
    let mut canyons = canyon::Settings::load().map_err(|e| anyhow!("canyon.ron : {e}"))?;
    let bouche = Vec3::new(0, 0, 200);
    let moyenne = |total: usize| (total as f64 / GRAINES as f64 * 10.0).round() / 10.0;
    (1..=difficultes.max())
        .map(|numero| {
            let niveau = difficultes.niveau(Some(numero));
            grottes.difficulte = niveau.clone();
            forets.difficulte = niveau.clone();
            canyons.difficulte = niveau.clone();
            let grotte: usize = (1..=GRAINES)
                .map(|graine| grotte::generate(&grottes, graine, bouche, None, None, &|_| bouche.z).inhabitants.len())
                .sum();
            let mut foret = 0;
            for graine in 1..=GRAINES {
                let lieu = foret::generate(&forets, graine, Vec3::new(2048, 2048, 200), None).map_err(|e| anyhow!("forêt : {e}"))?;
                foret += lieu.inhabitants.len();
            }
            // Icebreaker CY.9 : le canyon, sur son preset moyen.
            let mut canyon = 0;
            for graine in 1..=GRAINES {
                let lieu = canyon::generate(&canyons, graine, Vec3::new(2048, 2048, 300), Some("gorge")).map_err(|e| anyhow!("canyon : {e}"))?;
                canyon += lieu.inhabitants.len();
            }
            let donjon = d
                .donjon
                .cas
                .iter()
                .find(|c| c.taille == "medium" && c.menace == i32::from(numero) && c.densite == d.donjon.densite_defaut)
                .map_or(0.0, |c| c.par_sorte.iter().sum());
            let poids = |role: &str| niveau.classes.get(role).copied().unwrap_or(1.0);
            Ok(Ligne {
                numero,
                defaut: numero == defaut,
                nombre: f64::from(niveau.nombre),
                pv: f64::from(niveau.pv),
                degats: f64::from(niveau.degats),
                degats_roles: {
                    let mut roles: Vec<String> = niveau.degats_roles.iter().map(|(r, f)| format!("{r} × {f:.2}")).collect();
                    roles.sort();
                    roles.join(", ")
                },
                habilete: {
                    let rang = match niveau.competences.get("guerrier").and_then(|c| c.split('.').find(|m| m.starts_with("rank"))) {
                        Some(rang) => format!("rang {}", rang.trim_start_matches("rank")),
                        None => "rang des fiches".to_string(),
                    };
                    // Icebreaker IA.5 : ce que le cran change à sa façon de se battre (`ia/profils.ron`).
                    let ia = common::icebreaker_ia::profils().profil("", "guerrier", &niveau.ia);
                    let fait = |quoi: &str, oui: Option<bool>| if oui.unwrap_or(true) { format!(", {quoi}") } else { String::new() };
                    format!(
                        "{} ({rang} ; réaction {:.2} s, temps mort {:.2} s{}{})",
                        niveau.ia,
                        ia.reaction.unwrap_or(0.0),
                        ia.pause.unwrap_or(0.0),
                        fait("roule", ia.roule),
                        fait("pare", ia.pare)
                    )
                },
                classes: if niveau.classes.is_empty() {
                    "tirage du lieu".to_string()
                } else {
                    format!("{} / {} / {}", poids("guerrier"), poids("archer"), poids("mage"))
                },
                donjon,
                grotte: moyenne(grotte),
                foret: moyenne(foret),
                canyon: moyenne(canyon),
            })
        })
        .collect()
}

/// Par rapport à la difficulté par défaut : (ennemis, PV à abattre, dégâts reçus par seconde).
pub fn relatif(ligne: &Ligne, lignes: &[Ligne]) -> (f64, f64, f64) {
    let reference = lignes.iter().find(|l| l.defaut).map_or(1.0, Ligne::ennemis).max(1.0);
    let ennemis = ligne.ennemis() / reference;
    (ennemis, ennemis * ligne.pv, ennemis * ligne.degats)
}

pub fn ecrire(feuille: &mut Worksheet, lignes: &[Ligne]) -> Result<()> {
    feuille.set_name(ONGLET)?;
    let colonnes = [
        col("Difficulté", 10.0, Nb::Entier),
        col("Repère", 11.0, Nb::Texte),
        col("Nombre d'ennemis", 10.0, Nb::Fois),
        col("PV des ennemis", 10.0, Nb::Fois),
        col("Dégâts des ennemis", 10.0, Nb::Fois),
        col("Dégâts, par exception", 14.0, Nb::Texte),
        col("Habileté", 58.0, Nb::Texte),
        col("Poids guerrier / archer / mage", 16.0, Nb::Texte),
        col("Ennemis, donjon moyen", 10.0, Nb::Dec1),
        col("Ennemis, grotte", 10.0, Nb::Dec1),
        col("Ennemis, forêt", 10.0, Nb::Dec1),
        col("Ennemis, canyon (gorge)", 10.0, Nb::Dec1),
        col("Ennemis à affronter", 11.0, Nb::Fois),
        col("PV à abattre", 11.0, Nb::Fois),
        col("Dégâts reçus par seconde", 11.0, Nb::Fois),
        col("Coups pour tuer un ennemi", 11.0, Nb::Fois),
        col("Coups encaissés avant de mourir", 11.0, Nb::Fois),
    ];
    let ligne = style::bandeau(
        feuille,
        "Difficulté : les six difficultés d'une expédition",
        &format!(
            "Réglages lus dans assets/icebreaker/difficulte.ron. Ennemis comptés dans de vrais lieux générés (donjon \
             moyen : les cas de l'onglet Expéditions ; grotte, forêt et canyon : {GRAINES} graines). Les colonnes de droite \
             multiplient les effets, par rapport à la difficulté par défaut ; l'habileté n'y est pas comptée."
        ),
        ACCENT,
        colonnes.len() as u16,
    )?;
    style::section(feuille, ligne, colonnes.len() as u16 - 1, "Les six difficultés", ACCENT)?;
    let groupes = [
        (0, 1, "L'expédition".to_string()),
        (2, 7, "Réglages (difficulte.ron)".to_string()),
        (8, 11, "Ennemis comptés".to_string()),
        (12, 16, "Par rapport à la difficulté par défaut".to_string()),
    ];
    // Les lignes de données commencent après l'intertitre, les groupes et l'en-tête.
    let premiere = ligne + 3;
    let reference = premiere + lignes.iter().position(|l| l.defaut).unwrap_or(0) as u32;
    let total = |l: u32| format!("({}+{}+{}+{})", a1(l, 8), a1(l, 9), a1(l, 10), a1(l, 11));
    let valeurs: Vec<Vec<Val>> = lignes
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let l = premiere + i as u32;
            let (ennemis, pv, degats) = relatif(x, lignes);
            vec![
                Val::N(f64::from(x.numero)),
                if x.defaut { Val::t("par défaut") } else { Val::Vide },
                Val::N(x.nombre),
                Val::N(x.pv),
                Val::N(x.degats),
                Val::t(x.degats_roles.clone()),
                Val::t(x.habilete.clone()),
                Val::t(x.classes.clone()),
                Val::N(x.donjon),
                Val::N(x.grotte),
                Val::N(x.foret),
                Val::N(x.canyon),
                Val::F(format!("={}/{}", total(l), total(reference)), ennemis),
                Val::F(format!("={}*{}", a1(l, 12), a1(l, 3)), pv),
                Val::F(format!("={}*{}", a1(l, 12), a1(l, 4)), degats),
                Val::F(format!("={}/{}", a1(l, 3), a1(reference, 3)), x.pv),
                Val::F(format!("={}/{}", a1(reference, 4), a1(l, 4)), 1.0 / x.degats),
            ]
        })
        .collect();
    let (_, debut, fin) = style::tableau(feuille, ligne + 1, 0, ACCENT, &groupes, &colonnes, &valeurs, |i| i.to_string())?;
    debug_assert_eq!(debut, premiere);
    for (colonne, couleur) in [(12, 0x9FD8B0), (13, 0xF2A7A7), (14, 0xF5B58A)] {
        let barres = ConditionalFormatDataBar::new().set_fill_color(Color::RGB(couleur)).set_solid_fill(true);
        feuille.add_conditional_format(debut, colonne, fin, colonne, &barres)?;
    }
    let gras = Format::new().set_bold();
    let defaut = rust_xlsxwriter::ConditionalFormatFormula::new()
        .set_rule(format!("=${}=\"par défaut\"", a1(debut, 1)).as_str())
        .set_format(&gras);
    feuille.add_conditional_format(debut, 0, fin, colonnes.len() as u16 - 1, &defaut)?;
    ecrire_zones(feuille, fin + 3)?;
    Ok(())
}

/// Icebreaker ZO : l'XP de zone par difficulté (`assets/icebreaker/zones.ron`, `docs/icebreaker/design/zones.md`) et
/// ce qu'il faut d'expéditions réussies pour faire monter une zone, à son niveau ou en difficulté 1.
fn ecrire_zones(feuille: &mut Worksheet, ligne: u32) -> Result<()> {
    let zones = common::icebreaker_zones::IcebreakerZones::actuel();
    let colonnes = [
        col("Difficulté (et niveau de zone)", 12.0, Nb::Entier),
        col("XP de survie", 10.0, Nb::Entier),
        col("Bonus de réussite", 10.0, Nb::Entier),
        col("XP d'une réussite", 10.0, Nb::Entier),
        col("XP pour quitter ce niveau", 12.0, Nb::Entier),
        col("Réussites à ce niveau pour monter", 12.0, Nb::Entier),
        col("Réussites en difficulté 1 pour monter", 12.0, Nb::Entier),
    ];
    style::section(feuille, ligne, colonnes.len() as u16 - 1, "XP de zone (zones.ron)", ACCENT)?;
    let groupes = [
        (0, 0, "La difficulté".to_string()),
        (1, 3, "XP rapportée (zones.ron)".to_string()),
        (4, 6, "Le niveau de zone".to_string()),
    ];
    // Combien de réussites à la difficulté `d` pour réunir `seuil` XP (arrondi au-dessus).
    let reussites = |seuil: u32, d: u8| {
        let gain = zones.gain(d, true, true).max(1);
        f64::from(seuil.div_ceil(gain))
    };
    let valeurs: Vec<Vec<Val>> = (1..=zones.niveau_max())
        .map(|d| {
            let seuil = zones.seuil(d);
            vec![
                Val::N(f64::from(d)),
                Val::N(f64::from(zones.gain(d, true, false))),
                Val::N(f64::from(zones.gain(d, true, true) - zones.gain(d, true, false))),
                Val::N(f64::from(zones.gain(d, true, true))),
                seuil.map_or(Val::t("niveau max"), |s| Val::N(f64::from(s))),
                seuil.map_or(Val::Vide, |s| Val::N(reussites(s, d))),
                seuil.map_or(Val::Vide, |s| Val::N(reussites(s, 1))),
            ]
        })
        .collect();
    style::tableau(feuille, ligne + 1, 0, ACCENT, &groupes, &colonnes, &valeurs, |i| i.to_string())?;
    Ok(())
}

/// Le tableau de la vue d'ensemble, en Markdown.
pub fn resume(lignes: &[Ligne]) -> String {
    let colonnes: Vec<String> = [
        "Difficulté",
        "Nombre",
        "PV",
        "Dégâts",
        "Habileté",
        "Guerrier / archer / mage",
        "Ennemis (donjon moyen, grotte, forêt, canyon)",
        "PV à abattre",
        "Dégâts reçus par seconde",
    ]
    .iter()
    .map(|c| c.to_string())
    .collect();
    let corps: Vec<Vec<String>> = lignes
        .iter()
        .map(|x| {
            let (_, pv, degats) = relatif(x, lignes);
            vec![
                if x.defaut { format!("{} (par défaut)", x.numero) } else { x.numero.to_string() },
                format!("× {:.2}", x.nombre),
                format!("× {:.2}", x.pv),
                if x.degats_roles.is_empty() { format!("× {:.2}", x.degats) } else { format!("× {:.2} ({})", x.degats, x.degats_roles) },
                x.habilete.clone(),
                x.classes.clone(),
                format!("{:.0}, {:.0}, {:.0}, {:.0}", x.donjon, x.grotte, x.foret, x.canyon),
                format!("× {pv:.2}"),
                format!("× {degats:.2}"),
            ]
        })
        .collect();
    format!(
        "\n## Les six difficultés\n\nRéglages de `assets/icebreaker/difficulte.ron` ; ennemis comptés dans de vrais lieux \
         générés ; les deux dernières colonnes multiplient les effets, par rapport à la difficulté par défaut \
         (l'habileté n'y est pas comptée).\n\n{}",
        crate::texte::tableau(&colonnes, &corps)
    )
}
