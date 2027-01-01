use stellar_assets::prelude::*;
use stellar_gpu::prelude::*;
use stellar_math::prelude::Transform3d;

use crate::{material::Material, mesh::Mesh};

pub(crate) struct MeshDraw {
    pub mesh: AssetHandler<Mesh>,
    pub material: AssetHandler<Material>,
    pub transform: Transform3d,
}

pub trait RenderContext3d {
    fn draw_mesh(
        &mut self,
        mesh: &AssetHandler<Mesh>,
        material: &AssetHandler<Material>,
        transform: Transform3d,
    ) -> &mut Self;
}

impl RenderContext3d for RenderContext<'_> {
    fn draw_mesh(
        &mut self,
        mesh: &AssetHandler<Mesh>,
        material: &AssetHandler<Material>,
        transform: Transform3d,
    ) -> &mut Self {
        self.set_layer(LAYER_3D);
        self.submit(MeshDraw {
            mesh: mesh.clone(),
            material: material.clone(),
            transform,
        })
    }
}
