//! Basic example that just opens a window.

use stellar::prelude::*;

fn main() {
    App::new()
        .add_plugin(BasePlugin)
        .add_plugin(LogPlugin::debug())
        .add_plugin(WindowPlugin::default())
        .run();
}
