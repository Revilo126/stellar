use bytemuck::{Pod, Zeroable};
use fent_ecs::prelude::*;
use stellar_gpu::prelude::*;
use stellar_math::prelude::*;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct MaterialUniform {
    base_color: [f32; 4],
}

pub struct Material {
    uniform: UniformBuffer<MaterialUniform>,
    pub(crate) group: wgpu::BindGroup,
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MaterialHandle(pub usize);

#[derive(Resource)]
pub struct Materials {
    items: Vec<Material>,
    layout: wgpu::BindGroupLayout,
    white: Texture,
}

impl Materials {
    pub(crate) fn new(layout: wgpu::BindGroupLayout, white: Texture) -> Self {
        Self {
            items: Vec::new(),
            layout,
            white,
        }
    }

    pub fn create(
        &mut self,
        gpu: &Gpu,
        colour: Colour,
        texture: Option<&Texture>,
    ) -> MaterialHandle {
        let texture = texture.unwrap_or(&self.white);

        let uniform = gpu.create_uniform_buffer(
            "material",
            &MaterialUniform {
                base_color: colour.to_array(),
            },
        );

        let group = gpu.create_bind_group(
            "material",
            &self.layout,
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

        self.items.push(Material { uniform, group });
        MaterialHandle(self.items.len() - 1)
    }

    pub fn get(&self, handle: MaterialHandle) -> Option<&Material> {
        self.items.get(handle.0)
    }

    pub fn set_colour(&self, gpu: &Gpu, handle: MaterialHandle, colour: Colour) {
        if let Some(material) = self.get(handle) {
            gpu.write_uniform(
                &material.uniform,
                &MaterialUniform {
                    base_color: colour.to_array(),
                },
            );
        }
    }
}
