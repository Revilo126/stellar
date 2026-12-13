//! Contains the [`DefaultPlugins`] for the a normal Stellar application.

use stellar_app::prelude::*;
use stellar_gpu::GpuPlugin;
use stellar_log::LogPlugin;
use stellar_render_3d::prelude::Render3dPlugin;
use stellar_window::WindowPlugin;

pub struct DefaultPlugins; // {
//pub log_plugin: Option<LogPlugin>,

//pub window_plugin: Option<WindowPlugin>,

//pub gpu_plugin: Option<GpuPlugin>,
//pub render_3d_plugin: Option<Render3dPlugin>,
// }

impl Plugin for DefaultPlugins {
    fn build(&self, app: &mut App) {
        app.add_plugin(BasePlugin)
            .add_plugin(LogPlugin::default())
            .add_plugin(WindowPlugin::default())
            .add_plugin(GpuPlugin)
            .add_plugin(Render3dPlugin::default());
    }
}
