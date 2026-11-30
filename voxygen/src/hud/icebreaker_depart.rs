//! Icebreaker ZO.5 : la carte du départ (`docs/icebreaker/design/zones.md`, planche « Expedition » du canvas de
//! l'interface). Le décor de la maquette est une image (`ui/icebreaker/carte_expeditions.png`, 1600 × 1050) ;
//! par-dessus, pour chaque zone que le serveur envoie dans le panneau du Départ : son ruban, l'écu de son niveau, la
//! barre de son XP, son peuple, les pastilles de son lot (ou « Bientôt ») ; en bas à droite, la fiche de l'expédition
//! choisie et le bouton « Partir », qui envoie `/expedition zone <zone> <n>`.

use super::{
    icebreaker::{BORDURE, cadre},
    img_ids::Imgs,
};
use crate::ui::fonts::Fonts;
use common::icebreaker_zones::VueZone;
use conrod_core::{
    Color, Colorable, Positionable, Sizeable, UiCell, Widget,
    widget::{self, Image, Rectangle, Text},
    widget_ids,
};

/// La taille de l'image du décor ; les places de `zones.ron` sont dans ses pixels.
const IMAGE: [f64; 2] = [1600.0, 1050.0];
/// La marge laissée autour de la carte dans la fenêtre du jeu.
const MARGE: f64 = 30.0;
/// Le rayon d'une pastille, et l'écart entre deux pastilles d'une zone (dans les pixels de l'image).
const RAYON: f64 = 22.0;
const ECART: f64 = 62.0;
/// Sous le centre du ruban : la barre d'XP, le peuple, la rangée des pastilles.
const BARRE_Y: f64 = 34.0;
const PEUPLE_Y: f64 = 58.0;
const PASTILLES_Y: f64 = 98.0;

const PARCHEMIN: Color = Color::Rgba(0.984, 0.925, 0.784, 1.0);
const PARCHEMIN_GRIS: Color = Color::Rgba(0.902, 0.878, 0.824, 1.0);
const BRUN: Color = Color::Rgba(0.353, 0.204, 0.094, 1.0);
const BRUN_CLAIR: Color = Color::Rgba(0.541, 0.353, 0.169, 1.0);
const GRIS: Color = Color::Rgba(0.427, 0.400, 0.353, 1.0);
const BLEU: Color = Color::Rgba(0.290, 0.482, 0.816, 1.0);
const OR_PALE: Color = Color::Rgba(0.965, 0.843, 0.478, 1.0);
const ORANGE: Color = Color::Rgba(1.0, 0.541, 0.239, 1.0);
const CORAIL: Color = Color::Rgba(1.0, 0.478, 0.349, 1.0);
const BLANC: Color = Color::Rgba(1.0, 1.0, 1.0, 1.0);

/// La couleur d'une pastille de difficulté 1 à 6 (du vert au rouge sombre).
fn couleur_difficulte(difficulte: u8) -> Color {
    const COULEURS: [(f32, f32, f32); 6] = [
        (0.290, 0.604, 0.361),
        (0.373, 0.561, 0.180),
        (0.816, 0.541, 0.118),
        (0.878, 0.439, 0.184),
        (0.816, 0.290, 0.227),
        (0.659, 0.196, 0.290),
    ];
    let (r, g, b) = COULEURS[usize::from(difficulte.clamp(1, 6)) - 1];
    Color::Rgba(r, g, b, 1.0)
}

/// L'échelle de la carte dans une fenêtre de `fenetre` pixels : toute l'image, avec sa marge.
pub fn echelle(fenetre: [f64; 2]) -> f64 {
    ((fenetre[0] - 2.0 * MARGE) / IMAGE[0]).min((fenetre[1] - 2.0 * MARGE) / IMAGE[1]).max(0.1)
}

/// Un point de l'image (pixels, y vers le bas), relatif au centre de la carte à l'échelle `s` (y vers le haut).
pub fn vers_ui(s: f64, (x, y): (f64, f64)) -> [f64; 2] { [(x - IMAGE[0] / 2.0) * s, (IMAGE[1] / 2.0 - y) * s] }

/// Le décalage horizontal de chacune des `n` pastilles d'une zone, centrées sous son ruban.
pub fn decalages(n: usize) -> Vec<f64> { (0..n).map(|i| (i as f64 - (n as f64 - 1.0) / 2.0) * ECART).collect() }

/// La place (pixels de l'image) de la pastille `i` parmi `n` d'une zone dont le ruban est en `carte`.
pub fn place_pastille(carte: (i32, i32), i: usize, n: usize) -> (f64, f64) {
    (f64::from(carte.0) + decalages(n)[i], f64::from(carte.1) + PASTILLES_Y)
}

/// Les deux lignes de la fiche de l'expédition `rang` de `zone`.
pub fn fiche(zone: &VueZone, rang: usize) -> (String, String) {
    let difficulte = zone.lot.get(rang).copied().unwrap_or(1);
    (format!("{} · Tuer le chef", zone.nom), format!("{} · difficulté {difficulte}", zone.peuple))
}

/// La ligne sous le ruban : le peuple, et l'XP de la zone si elle est ouverte.
pub fn sous_ruban(zone: &VueZone) -> String {
    match (zone.ouverte(), zone.seuil) {
        (false, _) => zone.peuple.clone(),
        (true, Some(seuil)) => format!("{} · XP {} / {seuil}", zone.peuple, zone.xp),
        (true, None) => format!("{} · niveau max", zone.peuple),
    }
}

/// Ce que le joueur a fait sur la carte.
pub enum Sortie {
    /// Une commande à envoyer (`expedition zone <zone> <n>`).
    Commande(Vec<String>),
    /// Il ferme la carte.
    Fermer,
}

widget_ids! {
    struct Ids {
        fond,
        image,
        titre_fond,
        titre,
        sous_titre,
        fermer,
        fermer_texte,
        rubans[],
        ruban_noms[],
        ecus[],
        ecu_textes[],
        barres_fond[],
        barres[],
        peuples_fond[],
        peuples[],
        bientots[],
        bientot_textes[],
        pastilles[],
        pastille_textes[],
        halo,
        fiche_fond,
        fiche_label,
        fiche_titre,
        fiche_sous,
        partir,
        partir_texte,
    }
}

pub struct CarteDepart {
    ids: Ids,
    /// L'expédition choisie : (zone, rang dans son lot).
    choix: Option<(usize, usize)>,
}

impl CarteDepart {
    pub fn new(generateur: widget::id::Generator) -> Self { Self { ids: Ids::new(generateur), choix: None } }

    /// Oublie le choix (la carte se rouvre sans pastille choisie).
    pub fn oublier(&mut self) { self.choix = None; }

    /// Choisit l'expédition `rang` de la zone `zone` (pilotage sans les mains).
    pub fn choisir(&mut self, zone: usize, rang: usize) { self.choix = Some((zone, rang)); }

    pub fn dessiner(&mut self, ui: &mut UiCell, imgs: &Imgs, fonts: &Fonts, zones: &[VueZone]) -> Option<Sortie> {
        let s = echelle([ui.win_w, ui.win_h]);
        let taille = |n: f64| fonts.cyri.scale((n * s).round().max(8.0) as u32);
        let titre_taille = |n: f64| fonts.alkhemi.scale((n * s).round().max(8.0) as u32);
        let ids = &mut self.ids;
        let mut sortie = None;
        // Un choix qui n'est plus dans le lot (nouveau lot) est oublié.
        if self.choix.is_some_and(|(z, r)| zones.get(z).is_none_or(|zone| r >= zone.lot.len() || !zone.ouverte())) {
            self.choix = None;
        }

        cadre([IMAGE[0] * s + 8.0, IMAGE[1] * s + 8.0], BORDURE, BORDURE, 2.0).x_y(0.0, 0.0).set(ids.fond, ui);
        Image::new(imgs.icebreaker_carte_expeditions)
            .w_h(IMAGE[0] * s, IMAGE[1] * s)
            .middle_of(ids.fond)
            .set(ids.image, ui);
        let a = |p: (f64, f64)| vers_ui(s, p);

        // Le titre, en haut à gauche.
        let [x, y] = a((216.0, 65.0));
        cadre([372.0 * s, 78.0 * s], PARCHEMIN, BRUN_CLAIR, 4.0 * s)
            .x_y_relative_to(ids.image, x, y)
            .set(ids.titre_fond, ui);
        Text::new("Partir en expédition")
            .font_id(fonts.alkhemi.conrod_id)
            .font_size(titre_taille(27.0))
            .color(BRUN)
            .mid_top_with_margin_on(ids.titre_fond, 10.0 * s)
            .graphics_for(ids.titre_fond)
            .set(ids.titre, ui);
        Text::new("Choisis une zone, puis une expédition")
            .font_id(fonts.cyri.conrod_id)
            .font_size(taille(15.0))
            .color(BRUN_CLAIR)
            .mid_bottom_with_margin_on(ids.titre_fond, 10.0 * s)
            .graphics_for(ids.titre_fond)
            .set(ids.sous_titre, ui);

        // Fermer, en haut à droite.
        let [x, y] = a((1560.0, 40.0));
        let survol = ui.widget_input(ids.fermer).mouse().is_some();
        cadre([48.0 * s, 48.0 * s], if survol { CORAIL } else { PARCHEMIN }, BRUN_CLAIR, 3.0 * s)
            .x_y_relative_to(ids.image, x, y)
            .set(ids.fermer, ui);
        Text::new("X")
            .font_id(fonts.cyri.conrod_id)
            .font_size(taille(24.0))
            .color(BRUN)
            .middle_of(ids.fermer)
            .graphics_for(ids.fermer)
            .set(ids.fermer_texte, ui);
        if ui.widget_input(ids.fermer).clicks().left().next().is_some() {
            sortie = Some(Sortie::Fermer);
        }

        // Les zones.
        let n = zones.len();
        let total: usize = zones.iter().map(|z| z.lot.len()).sum();
        for (liste, nombre) in [
            (&mut ids.rubans, n),
            (&mut ids.ruban_noms, n),
            (&mut ids.ecus, n),
            (&mut ids.ecu_textes, n),
            (&mut ids.barres_fond, n),
            (&mut ids.barres, n),
            (&mut ids.peuples_fond, n),
            (&mut ids.peuples, n),
            (&mut ids.bientots, n),
            (&mut ids.bientot_textes, n),
            (&mut ids.pastilles, total),
            (&mut ids.pastille_textes, total),
        ] {
            if liste.len() < nombre {
                liste.resize(nombre, &mut ui.widget_id_generator());
            }
        }
        let mut p = 0;
        for (z, zone) in zones.iter().enumerate() {
            let c = (f64::from(zone.carte.0), f64::from(zone.carte.1));
            let ouverte = zone.ouverte();
            let [x, y] = a(c);
            cadre(
                [236.0 * s, 46.0 * s],
                if ouverte { PARCHEMIN } else { PARCHEMIN_GRIS },
                if ouverte { BRUN_CLAIR } else { GRIS },
                3.0 * s,
            )
            .x_y_relative_to(ids.image, x, y)
            .set(ids.rubans[z], ui);
            Text::new(&zone.nom)
                .font_id(fonts.alkhemi.conrod_id)
                .font_size(titre_taille(28.0))
                .color(if ouverte { BRUN } else { GRIS })
                .middle_of(ids.rubans[z])
                .graphics_for(ids.rubans[z])
                .set(ids.ruban_noms[z], ui);
            // L'écu du niveau (« — » pour une zone fermée).
            let [ex, ey] = a((c.0 + 150.0, c.1));
            widget::Circle::fill(20.0 * s)
                .color(if ouverte { BLEU } else { GRIS })
                .x_y_relative_to(ids.image, ex, ey)
                .set(ids.ecus[z], ui);
            Text::new(&if ouverte { zone.niveau.to_string() } else { "—".to_string() })
                .font_id(fonts.cyri.conrod_id)
                .font_size(taille(19.0))
                .color(BLANC)
                .middle_of(ids.ecus[z])
                .graphics_for(ids.ecus[z])
                .set(ids.ecu_textes[z], ui);
            // La barre d'XP.
            if ouverte {
                let part = zone.seuil.map_or(1.0, |seuil| (f64::from(zone.xp) / f64::from(seuil.max(1))).clamp(0.0, 1.0));
                let [bx, by] = a((c.0, c.1 + BARRE_Y));
                Rectangle::fill_with([192.0 * s, 7.0 * s], Color::Rgba(0.353, 0.204, 0.094, 0.45))
                    .x_y_relative_to(ids.image, bx, by)
                    .set(ids.barres_fond[z], ui);
                Rectangle::fill_with([(192.0 * part).max(1.0) * s, 7.0 * s], ORANGE)
                    .mid_left_of(ids.barres_fond[z])
                    .set(ids.barres[z], ui);
            }
            // Le peuple et l'XP.
            let [px, py] = a((c.0, c.1 + PEUPLE_Y));
            cadre([210.0 * s, 24.0 * s], if ouverte { PARCHEMIN } else { PARCHEMIN_GRIS }, BRUN_CLAIR, 1.0)
                .x_y_relative_to(ids.image, px, py)
                .set(ids.peuples_fond[z], ui);
            Text::new(&sous_ruban(zone))
                .font_id(fonts.cyri.conrod_id)
                .font_size(taille(15.0))
                .color(if ouverte { BRUN } else { GRIS })
                .middle_of(ids.peuples_fond[z])
                .graphics_for(ids.peuples_fond[z])
                .set(ids.peuples[z], ui);
            if !ouverte {
                let [bx, by] = a((c.0, c.1 + PASTILLES_Y));
                cadre([200.0 * s, 44.0 * s], CORAIL, Color::Rgba(0.769, 0.314, 0.184, 1.0), 3.0 * s)
                    .x_y_relative_to(ids.image, bx, by)
                    .set(ids.bientots[z], ui);
                Text::new("Bientôt")
                    .font_id(fonts.alkhemi.conrod_id)
                    .font_size(titre_taille(28.0))
                    .color(BLANC)
                    .middle_of(ids.bientots[z])
                    .graphics_for(ids.bientots[z])
                    .set(ids.bientot_textes[z], ui);
                continue;
            }
            // Les pastilles du lot.
            for (i, difficulte) in zone.lot.iter().enumerate() {
                let [qx, qy] = a(place_pastille(zone.carte, i, zone.lot.len()));
                let id = ids.pastilles[p];
                let choisie = self.choix == Some((z, i));
                if choisie {
                    widget::Circle::fill((RAYON + 9.0) * s)
                        .color(BLANC)
                        .x_y_relative_to(ids.image, qx, qy)
                        .set(ids.halo, ui);
                }
                let survol = ui.widget_input(id).mouse().is_some();
                widget::Circle::fill(if survol || choisie { RAYON + 3.0 } else { RAYON } * s)
                    .color(couleur_difficulte(*difficulte))
                    .x_y_relative_to(ids.image, qx, qy)
                    .set(id, ui);
                Text::new(&difficulte.to_string())
                    .font_id(fonts.cyri.conrod_id)
                    .font_size(taille(22.0))
                    .color(BLANC)
                    .middle_of(id)
                    .graphics_for(id)
                    .set(ids.pastille_textes[p], ui);
                if ui.widget_input(id).clicks().left().next().is_some() {
                    self.choix = Some((z, i));
                }
                p += 1;
            }
        }

        // La fiche de l'expédition choisie, et « Partir ».
        let [fx, fy] = a((1320.0, 976.0));
        cadre([500.0 * s, 108.0 * s], PARCHEMIN, BRUN_CLAIR, 6.0 * s)
            .x_y_relative_to(ids.image, fx, fy)
            .set(ids.fiche_fond, ui);
        Text::new("EXPÉDITION CHOISIE")
            .font_id(fonts.cyri.conrod_id)
            .font_size(taille(13.0))
            .color(BRUN_CLAIR)
            .top_left_with_margins_on(ids.fiche_fond, 14.0 * s, 24.0 * s)
            .graphics_for(ids.fiche_fond)
            .set(ids.fiche_label, ui);
        let choisie = self.choix.and_then(|(z, r)| zones.get(z).map(|zone| fiche(zone, r)));
        let (titre, sous) = choisie
            .clone()
            .unwrap_or_else(|| ("Aucune".to_string(), "Choisis une pastille sur la carte.".to_string()));
        Text::new(&titre)
            .font_id(fonts.alkhemi.conrod_id)
            .font_size(titre_taille(24.0))
            .color(BRUN)
            .top_left_with_margins_on(ids.fiche_fond, 36.0 * s, 24.0 * s)
            .graphics_for(ids.fiche_fond)
            .set(ids.fiche_titre, ui);
        Text::new(&sous)
            .font_id(fonts.cyri.conrod_id)
            .font_size(taille(14.0))
            .color(BRUN_CLAIR)
            .bottom_left_with_margins_on(ids.fiche_fond, 14.0 * s, 24.0 * s)
            .graphics_for(ids.fiche_fond)
            .set(ids.fiche_sous, ui);
        let permis = choisie.is_some();
        let survol = permis && ui.widget_input(ids.partir).mouse().is_some();
        cadre(
            [110.0 * s, 46.0 * s],
            if !permis {
                PARCHEMIN_GRIS
            } else if survol {
                OR_PALE
            } else {
                CORAIL
            },
            BRUN_CLAIR,
            3.0 * s,
        )
        .mid_right_with_margin_on(ids.fiche_fond, 20.0 * s)
        .set(ids.partir, ui);
        Text::new("Partir")
            .font_id(fonts.alkhemi.conrod_id)
            .font_size(titre_taille(22.0))
            .color(if permis { BLANC } else { GRIS })
            .middle_of(ids.partir)
            .graphics_for(ids.partir)
            .set(ids.partir_texte, ui);
        if permis
            && ui.widget_input(ids.partir).clicks().left().next().is_some()
            && let Some((z, r)) = self.choix
        {
            sortie = Some(Sortie::Commande(vec![
                "expedition".to_string(),
                "zone".to_string(),
                (z + 1).to_string(),
                (r + 1).to_string(),
            ]));
        }
        sortie
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::icebreaker_zones::IcebreakerZones;

    #[test]
    fn la_carte_tient_dans_la_fenetre() {
        for fenetre in [[1280.0, 720.0], [1920.0, 1080.0], [2560.0, 1440.0], [1024.0, 1024.0]] {
            let s = echelle(fenetre);
            assert!(IMAGE[0] * s <= fenetre[0] - 2.0 * MARGE + 1e-6 && IMAGE[1] * s <= fenetre[1] - 2.0 * MARGE + 1e-6);
        }
        assert_eq!(vers_ui(1.0, (800.0, 525.0)), [0.0, 0.0]);
        assert_eq!(vers_ui(0.5, (1600.0, 0.0)), [400.0, 262.5]);
    }

    #[test]
    fn les_pastilles_d_une_zone_ne_se_touchent_pas() {
        for n in 1..=8 {
            let d = decalages(n);
            assert!((d.iter().sum::<f64>()).abs() < 1e-9, "centrées");
            assert!(d.windows(2).all(|p| p[1] - p[0] >= 2.0 * RAYON + 4.0));
        }
    }

    /// Les places de `zones.ron` : le ruban, la ligne du peuple et cinq pastilles (le lot peut en donner une de plus)
    /// tiennent dans l'image et ne passent pas sur la fiche ni le titre.
    #[test]
    fn les_zones_du_fichier_tiennent_sur_la_carte() {
        let fiche = ((1070.0, 922.0), (1570.0, 1030.0));
        let titre = ((30.0, 26.0), (402.0, 104.0));
        let dedans = |(x, y): (f64, f64), ((x0, y0), (x1, y1)): ((f64, f64), (f64, f64))| x > x0 && x < x1 && y > y0 && y < y1;
        for zone in IcebreakerZones::actuel().zones {
            let (cx, cy) = (f64::from(zone.carte.0), f64::from(zone.carte.1));
            assert!(cx - 132.0 >= 0.0 && cx + 170.0 <= IMAGE[0] && cy - 23.0 >= 0.0, "{}", zone.nom);
            for i in 0..5 {
                let (x, y) = place_pastille(zone.carte, i, 5);
                assert!(x - RAYON >= 0.0 && x + RAYON <= IMAGE[0] && y + RAYON <= IMAGE[1], "{} : pastille {i}", zone.nom);
                assert!(!dedans((x, y), fiche) && !dedans((x, y), titre), "{} : pastille {i} sur la fiche", zone.nom);
            }
        }
    }

    #[test]
    fn la_fiche_dit_la_mission_et_la_difficulte() {
        let zone = VueZone {
            nom: "Forêt".into(),
            peuple: "Danari".into(),
            lieu: Some("Forêt".into()),
            niveau: 3,
            xp: 60,
            seuil: Some(240),
            lot: vec![1, 2, 3, 3],
            carte: (0, 0),
        };
        assert_eq!(fiche(&zone, 2), ("Forêt · Tuer le chef".to_string(), "Danari · difficulté 3".to_string()));
        assert_eq!(sous_ruban(&zone), "Danari · XP 60 / 240");
        assert_eq!(sous_ruban(&VueZone { lieu: None, ..zone.clone() }), "Danari");
        assert_eq!(sous_ruban(&VueZone { seuil: None, ..zone }), "Danari · niveau max");
    }
}
