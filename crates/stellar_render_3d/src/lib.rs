pub(crate) mod camera;
pub(crate) mod ext;
pub(crate) mod light;
pub(crate) mod material;
pub(crate) mod mesh;
pub(crate) mod plugin;
pub(crate) mod render;

pub mod prelude {
    pub use crate::{
        camera::Camera3d,
        ext::RenderContext3d,
        light::{AmbientLight, DirectionalLight},
        material::{Material, MaterialHandle, Materials},
        mesh::{Mesh, MeshData, MeshHandle, MeshVertex, Meshes},
        plugin::Render3DPlugin,
    };
}
