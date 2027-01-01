//! Contains the [`DefaultPlugins`] for the a normal Stellar application.

use stellar_app::prelude::*;
use stellar_assets::AssetPlugin;
use stellar_gpu::GpuPlugin;
use stellar_log::LogPlugin;
use stellar_physics::PhysicsPlugin;
use stellar_render_3d::Render3dPlugin;
use stellar_ui::UiPlugin;
use stellar_window::WindowPlugin;

pub struct DefaultPlugins;

impl PluginGroup for DefaultPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start()
            .add(BasePlugin)
            .add(LogPlugin::info())
            .add(AssetPlugin::default())
            .add(WindowPlugin::default())
            .add(GpuPlugin::default())
            .add(Render3dPlugin::default())
            .add(UiPlugin)
            .add(PhysicsPlugin::default())
    }
}
