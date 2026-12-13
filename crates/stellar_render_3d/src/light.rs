use bytemuck::{Pod, Zeroable};
use fent_ecs::prelude::*;
use glam::Vec3;
use stellar_gpu::prelude::*;
use stellar_math::prelude::{Colour, Transform};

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
}

#[derive(Resource)]
pub(crate) struct LightsGpu {
    pub uniform: UniformBuffer<LightsUniform>,
}

pub(crate) fn init_lights(
    mut cmd: Commands,
    gpu: Option<Res<Gpu>>,
    lights: Option<Res<LightsGpu>>,
) {
    if lights.is_some() {
        return;
    }
    let Some(gpu) = gpu else { return };

    let uniform = gpu.create_uniform_buffer("lights", &LightsUniform::zeroed());
    cmd.insert_resource(LightsGpu { uniform });
}

pub(crate) fn update_lights(
    gpu: Option<Res<Gpu>>,
    lights: Option<Res<LightsGpu>>,
    ambient: Option<Res<AmbientLight>>,
    suns: Query<(&DirectionalLight, &Transform)>,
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

    gpu.write_uniform(
        &lights.uniform,
        &LightsUniform {
            ambient: ambient.to_array(),
            dir_direction: direction,
            dir_colour: colour,
        },
    );
}
