//! Basic example that just opens a window.
//!
//! There is no renderer so the screen is blank.

use stellar::prelude::*;

fn main() {
    App::new()
        .add_plugin(BasePlugin)
        .add_plugin(WindowPlugin::default())
        .run();
}
