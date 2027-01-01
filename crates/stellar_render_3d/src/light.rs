use bytemuck::{Pod, Zeroable};
use fent_ecs::prelude::*;
use glam::Vec3;
use stellar_gpu::prelude::*;
use stellar_math::prelude::*;

use crate::{camera::Camera3d, render::Render3dState};

#[derive(Component)]
pub struct DirectionalLight {
    pub colour: Colour,
    pub intensity: f32,
}

impl Default for DirectionalLight {
    fn default() -> Self {
        Self {
            colour: Colour::linear(1.0, 1.0, 1.0, 1.0),
            intensity: 1.0,
        }
    }
}

/// Light affectant throughout an entire world.
#[derive(Resource, Clone, Copy)]
pub struct AmbientLight(pub Colour);

impl Default for AmbientLight {
    fn default() -> Self {
        Self(Colour::linear(0.08, 0.08, 0.1, 1.0))
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct LightsUniform {
    pub ambient: [f32; 4],
    pub dir_direction: [f32; 4],
    pub dir_colour: [f32; 4],
    pub light_view_proj: [[f32; 4]; 4],
    pub shadow_params: [f32; 4],
}

pub(crate) const SHADOW_SIZE: u32 = 2048;
pub(crate) const SHADOW_EXTENT: f32 = 30.0;
pub(crate) const SHADOW_DEPTH: f32 = 100.0;

#[derive(Resource)]
pub(crate) struct LightsGpu {
    pub uniform: UniformBuffer<LightsUniform>,
}

#[derive(Resource)]
pub(crate) struct ShadowGpu {
    pub view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
    pub pass_group: wgpu::BindGroup,
    _texture: wgpu::Texture,
}

pub(crate) fn init_lights(
    mut cmd: Commands,
    gpu: Option<Res<Gpu>>,
    state: Option<Res<Render3dState>>,
    lights: Option<Res<LightsGpu>>,
) {
    if lights.is_some() {
        return;
    }
    let (Some(gpu), Some(state)) = (gpu, state) else {
        return;
    };

    let uniform = gpu.create_uniform_buffer("lights", &LightsUniform::zeroed());

    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("shadow map"),
        size: wgpu::Extent3d {
            width: SHADOW_SIZE,
            height: SHADOW_SIZE,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

    let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("shadow sampler"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        compare: Some(wgpu::CompareFunction::LessEqual),
        ..Default::default()
    });

    let pass_group = gpu.create_bind_group(
        "shadow pass",
        &state.shadow_layout,
        &[wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform.buffer.as_entire_binding(),
        }],
    );

    cmd.insert_resource(ShadowGpu {
        view,
        sampler,
        pass_group,
        _texture: texture,
    });
    cmd.insert_resource(LightsGpu { uniform });
}

pub(crate) fn update_lights(
    gpu: Option<Res<Gpu>>,
    lights: Option<Res<LightsGpu>>,
    ambient: Option<Res<AmbientLight>>,
    suns: Query<(&DirectionalLight, &Transform3d)>,
    cameras: Query<(&Camera3d, &Transform3d)>,
) {
    let (Some(gpu), Some(lights)) = (gpu, lights) else {
        return;
    };

    let ambient = ambient.map(|a| *a).unwrap_or_default().0;

    let (direction, colour) = match suns.iter().next() {
        Some((light, transform)) => {
            let forward = (transform.rotation * Vec3::NEG_Z).normalize();
            let c = light.colour;
            (
                [forward.x, forward.y, forward.z, 0.0],
                [
                    c.r * light.intensity,
                    c.g * light.intensity,
                    c.b * light.intensity,
                    1.0,
                ],
            )
        }
        None => ([0.0, -1.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]),
    };

    let focus = cameras
        .iter()
        .find(|(camera, _)| camera.is_active)
        .map_or(Vec3::ZERO, |(_, t)| t.position);

    let light_view_proj = directional_shadow_matrix(
        Vec3::from_slice(&direction[..3]),
        focus,
        SHADOW_EXTENT,
        SHADOW_DEPTH,
        SHADOW_SIZE,
    );

    gpu.write_uniform(
        &lights.uniform,
        &LightsUniform {
            ambient: ambient.to_array(),
            dir_direction: direction,
            dir_colour: colour,
            light_view_proj: light_view_proj.to_cols_array_2d(),
            shadow_params: [0.0003, 0.04, 1.0 / SHADOW_SIZE as f32, 0.0],
        },
    );
}
