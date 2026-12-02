//! Icebreaker IN.13 : l'écran de chargement de l'arrivée (`docs/icebreaker/PLAN-INSTANCES.md`). Tant que le voile
//! de l'arrivée est baissé (`crate::icebreaker::voile_leve` : le terrain autour du joueur n'est pas encore reçu
//! et dessiné), le HUD couvre tout l'écran d'une des images de chargement de Veloren, avec son astuce en bas, comme
//! l'écran de connexion du menu : on ne voit ni le noir, ni le monde se construire.

use crate::{
    game_input::GameInput,
    hud::{Graphic, Ui},
    settings::ControlSettings,
    ui::fonts::Fonts,
};
use conrod_core::{
    Colorable, Positionable, Sizeable, UiCell, Widget, color, image,
    widget::{self, Image, Rectangle, Text},
    widget_ids,
};
use common::assets::AssetExt;
use i18n::Localization;

/// Hauteur de la bande du bas, où sont l'étape et l'astuce.
const BANDE: f64 = 110.0;

widget_ids! {
    struct Ids {
        fond,
        image,
        bande,
        etape,
        astuce,
    }
}

pub struct Chargement {
    ids: Ids,
    /// L'image de fond, chargée la première fois que l'écran se montre.
    image: Option<image::Id>,
    /// L'astuce tirée pour cette arrivée.
    astuce: u16,
}

impl Chargement {
    pub fn new(generateur: widget::id::Generator) -> Self {
        Self {
            ids: Ids::new(generateur),
            image: None,
            astuce: rand::random(),
        }
    }

    /// Charge une image de fond au hasard, parmi celles du menu, la première fois que l'écran se montre (avant
    /// de poser les widgets).
    pub fn maintenir(&mut self, ui: &mut Ui, actif: bool) {
        if actif && self.image.is_none() {
            let image = common::assets::Image::load_expect(crate::menu::main::rand_bg_image_spec()).read().to_image();
            self.image = Some(ui.add_graphic(Graphic::Image(image, None)));
        }
    }

    /// Couvre l'écran : l'image, puis une bande sombre en bas avec l'étape et une astuce.
    pub fn dessiner(&mut self, ui: &mut UiCell, fonts: &Fonts, i18n: &Localization, controls: &ControlSettings) {
        let Some(image) = self.image else {
            return;
        };
        let ids = &self.ids;
        let (largeur, hauteur) = (ui.win_w, ui.win_h);
        Rectangle::fill([largeur, hauteur])
            .color(color::BLACK)
            .x_y(0.0, 0.0)
            .floating(true)
            .set(ids.fond, ui);
        Image::new(image)
            .w_h(largeur, hauteur)
            .middle_of(ids.fond)
            .floating(true)
            .set(ids.image, ui);
        Rectangle::fill([largeur, BANDE])
            .color(color::Color::Rgba(0.0, 0.0, 0.0, 0.75))
            .mid_bottom_of(ids.fond)
            .floating(true)
            .set(ids.bande, ui);
        Text::new(&format!("{}…", i18n.get_msg("icebreaker-etape-arrivee")))
            .font_id(fonts.cyri.conrod_id)
            .font_size(fonts.cyri.scale(26))
            .color(color::WHITE)
            .mid_top_with_margin_on(ids.bande, 16.0)
            .floating(true)
            .set(ids.etape, ui);
        // The same tips as the loading screen of the main menu, with the player's own keys.
        let touche = |entree| match controls.keybindings.get(&entree) {
            Some(Some(touche)) => touche.display_string(),
            Some(None) => i18n.get_msg("main-unbound_key_tip").into_owned(),
            None => match ControlSettings::default_binding(entree) {
                Some(touche) => touche.display_string(),
                None => i18n.get_msg("main-unbound_key_tip").into_owned(),
            },
        };
        let touches = i18n::fluent_args! {
            "gameinput-togglelantern" => touche(GameInput::ToggleLantern),
            "gameinput-controls" => touche(GameInput::Controls),
            "gameinput-settings" => touche(GameInput::Settings),
            "gameinput-social" => touche(GameInput::Social),
            "gameinput-dance" => touche(GameInput::Dance),
            "gameinput-glide" => touche(GameInput::Glide),
            "gameinput-sit" => touche(GameInput::Sit),
            "gameinput-crafting" => touche(GameInput::Crafting),
            "gameinput-roll" => touche(GameInput::Roll),
            "gameinput-screenshot" => touche(GameInput::Screenshot),
        };
        let astuce = format!(
            "{} {}",
            i18n.get_msg("main-tip"),
            i18n.get_variation_ctx("loading-tips", self.astuce, &touches)
        );
        Text::new(&astuce)
            .font_id(fonts.cyri.conrod_id)
            .font_size(fonts.cyri.scale(18))
            .color(color::Color::Rgba(0.85, 0.85, 0.85, 1.0))
            .mid_bottom_with_margin_on(ids.bande, 18.0)
            .floating(true)
            .set(ids.astuce, ui);
    }
}
