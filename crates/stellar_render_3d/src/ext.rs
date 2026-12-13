use stellar_assets::prelude::*;
use stellar_gpu::prelude::*;
use stellar_math::prelude::Transform;

use crate::{material::MaterialHandle, mesh::Mesh};

pub(crate) struct MeshDraw {
    pub mesh: AssetHandler<Mesh>,
    pub material: MaterialHandle,
    pub transform: Transform,
}

pub trait RenderContext3d {
    fn draw_mesh(
        &mut self,
        mesh: &AssetHandler<Mesh>,
        material: MaterialHandle,
        transform: Transform,
    ) -> &mut Self;
}

impl RenderContext3d for RenderContext<'_> {
    fn draw_mesh(
        &mut self,
        mesh: &AssetHandler<Mesh>,
        material: MaterialHandle,
        transform: Transform,
    ) -> &mut Self {
        self.set_layer(LAYER_3D);
        self.submit(MeshDraw {
            mesh: mesh.clone(),
            material,
            transform,
        })
    }
}
