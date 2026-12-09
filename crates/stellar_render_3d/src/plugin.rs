use stellar_app::prelude::*;
use stellar_gpu::prelude::*;

use crate::{
    camera::{init_cameras, update_cameras},
    light::{AmbientLight, init_lights, update_lights},
    mesh::Meshes,
    render::{draw_meshes, init_render3d},
};

pub struct Render3DPlugin;

impl Plugin for Render3DPlugin {
    fn build(&self, app: &mut App) {
        app.get_mut_resource::<PassConfigs>()
            .expect("PassConfigs not inserted yet")
            .set(PassConfig {
                layer: 0,
                clear_color: Some(wgpu::Color {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 1.0,
                }),
                depth: Some(DepthConfig { clear: Some(0.0) }),
            });

        app.insert_resource(Meshes::default())
            .insert_resource(AmbientLight::default())
            .add_system(First, init_render3d)
            .add_system(First, init_lights)
            .add_system(Render, init_cameras)
            .add_system(Render, update_lights)
            .add_system(Render, update_cameras)
            .add_system(Render, draw_meshes);
    }
}
