use stellar_gpu::prelude::{LAYER_3D, RenderContext};
use stellar_math::prelude::Transform;

use crate::{material::MaterialHandle, mesh::MeshHandle};

pub(crate) struct MeshDraw {
    pub mesh: MeshHandle,
    pub material: MaterialHandle,
    pub transform: Transform,
}

pub trait RenderContext3d {
    fn draw_mesh(
        &mut self,
        mesh: MeshHandle,
        material: MaterialHandle,
        transform: Transform,
    ) -> &mut Self;
}

impl RenderContext3d for RenderContext<'_> {
    fn draw_mesh(
        &mut self,
        mesh: MeshHandle,
        material: MaterialHandle,
        transform: Transform,
    ) -> &mut Self {
        self.set_layer(LAYER_3D);
        self.submit(MeshDraw {
            mesh,
            material,
            transform,
        })
    }
}
