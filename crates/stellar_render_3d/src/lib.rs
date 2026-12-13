pub(crate) mod camera;
pub(crate) mod ext;
pub(crate) mod light;
pub(crate) mod material;
pub(crate) mod mesh;
pub(crate) mod render;
// pub(crate) mod skybox;

pub mod prelude {
    pub use crate::{
        Render3dPlugin,
        camera::Camera3d,
        ext::RenderContext3d,
        light::{AmbientLight, DirectionalLight},
        material::{Material, MaterialHandle, Materials},
        mesh::{Mesh, Mesh3d, MeshData, MeshVertex},
    };
}

use stellar_app::prelude::*;
use stellar_assets::AppAssetsExt;
use stellar_gpu::prelude::*;

use crate::{
    camera::{init_cameras, update_cameras},
    light::{AmbientLight, init_lights, update_lights},
    mesh::Mesh,
    render::{draw_meshes, init_render3d},
};

/// The [`Plugin`] to enable 3d rendering.
#[derive(Default)]
pub struct Render3dPlugin {
    /// If [`None`] then a default [`AmbientLight`] is added to the world.
    pub ambient_light: Option<AmbientLight>,
}

impl Plugin for Render3dPlugin {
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

        app.add_asset::<Mesh>()
            .insert_resource(self.ambient_light.unwrap_or_default())
            .add_system(First, init_render3d)
            .add_system(First, init_lights)
            .add_system(Render, init_cameras)
            .add_system(Render, update_lights)
            .add_system(Render, update_cameras)
            .add_system(RenderPrepare, draw_meshes);
    }
}
