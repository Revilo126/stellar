mod interact;
mod layout;
mod node;
mod paint;
mod render;
mod style;
mod text;

pub mod prelude {
    pub use crate::{
        UiConfig, UiPlugin, UiTheme,
        interact::{BlocksPointer, Button, ButtonColours, ButtonState, UiEvent, UiState},
        layout::UiLayout,
        node::{ComputedNode, Node, Order, Parent},
        paint::{Rectangle, Text, TexturedRectangle},
        style::{Align, Direction, Edges, Justify, Length, Placement, Style},
        text::Font,
    };
}

use fent_ecs::prelude::*;
use stellar_app::prelude::*;
use stellar_assets::{AppAssetsExt, prelude::*};
use stellar_gpu::prelude::*;

use crate::{
    interact::{UiState, style_buttons, ui_interaction},
    layout::{UiLayout, compute_layout},
    render::{draw_ui, init_ui},
    text::Font,
};

#[derive(Resource, Clone, Copy)]
pub struct UiConfig {
    pub scale: f32,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self { scale: 1.0 }
    }
}

#[derive(Resource, Clone, Default)]
pub struct UiTheme {
    pub font: Option<AssetHandler<Font>>,
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.get_mut_resource::<PassConfigs>()
            .expect("PassConfigs not inserted yet")
            .set(PassConfig {
                layer: LAYER_UI,
                clear_color: None,
                depth: None,
            });

        app.add_asset::<Font>()
            .insert_resource(UiConfig::default())
            .insert_resource(UiTheme::default())
            .insert_resource(UiLayout::default())
            .insert_resource(UiState::default())
            .add_system(Startup, default_theme)
            .add_system(First, init_ui)
            .add_system(PreUpdate, ui_interaction)
            .add_system(PostUpdate, compute_layout)
            .add_system(PostUpdate, style_buttons)
            .add_system(RenderPrepare, draw_ui);
    }
}

pub(crate) fn default_theme(mut theme: ResMut<UiTheme>, mut fonts: ResMut<Assets<Font>>) {
    let font = Font::from_bytes(include_bytes!("../assets/fonts/Inter.ttf"))
        .expect("failed to parse Inter font");
    theme.font = Some(fonts.add(font));
}
