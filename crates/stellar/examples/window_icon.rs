//! Basic example that demonstrates how you can set a windows icon.

use stellar::prelude::*;

pub fn main() {
    let icon = Image::load("./crates/stellar/assets/textures/test-icon.png").unwrap();

    App::new()
        .add_plugin(BasePlugin)
        .add_plugin(WindowPlugin::with_window(Window {
            icon: Some(icon),
            ..Default::default()
        }))
        .run();
}
