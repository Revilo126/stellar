use bytemuck::{Pod, Zeroable};
use fent_ecs::prelude::*;
use stellar_assets::prelude::*;
use stellar_gpu::prelude::*;
use stellar_math::prelude::*;

use crate::render::Render3dState;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct MaterialUniform {
    base_color: [f32; 4],
    surface: [f32; 4], // roughness, reflectivity, padding, padding
}

#[derive(Component, Clone)]
pub struct MeshMaterial3d(pub AssetHandler<Material>);

pub struct MaterialSource {
    pub base_color: Colour,
    pub texture: Option<AssetHandler<Texture>>,
    pub roughness: f32,
    pub reflectivity: f32,
}

pub struct Material {
    _texture: Option<AssetHandler<Texture>>,
    pub(crate) group: wgpu::BindGroup,
}

impl Asset for Material {
    type Source = MaterialSource;
    type Param = (
        Option<Res<'static, Gpu>>,
        Option<Res<'static, Render3dState>>,
        Option<Res<'static, Assets<Texture>>>,
    );

    fn extensions() -> &'static [&'static str] {
        &["material"]
    }

    fn prepare(
        source: MaterialSource,
        param: &mut <Self::Param as SystemParam>::Item<'_>,
    ) -> Prepare<Self> {
        let (gpu, state, textures) = param;

        let (Some(gpu), Some(state), Some(textures)) =
            (gpu.as_deref(), state.as_deref(), textures.as_deref())
        else {
            return Prepare::Retry(source);
        };

        let texture = if let Some(handler) = source.texture.as_ref() {
            match textures.get(handler.id()) {
                Some(texture) => texture,
                None => {
                    return match textures.load_state(handler.id()) {
                        Some(LoadState::Failed) => {
                            Prepare::Failed("Material texture failed to load".into())
                        }
                        Some(LoadState::Loading | LoadState::Loaded) => Prepare::Retry(source),
                        None => Prepare::Failed("Material texture handle is invalid".into()),
                    };
                }
            }
        } else {
            &state.white
        };

        let uniform = gpu.create_uniform_buffer(
            "material",
            &MaterialUniform {
                base_color: source.base_color.to_array(),
                surface: [source.roughness, source.reflectivity, 0.0, 0.0],
            },
        );

        let group = gpu.create_bind_group(
            "material",
            &state.material_layout,
            &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&texture.sampler),
                },
            ],
        );

        Prepare::Ready(Material {
            _texture: source.texture,
            group,
        })
    }
}
