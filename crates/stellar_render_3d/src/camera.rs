use bytemuck::{Pod, Zeroable};
use fent_ecs::prelude::*;
use glam::Mat4;
use stellar_gpu::prelude::*;
use stellar_math::prelude::*;
use stellar_window::PrimaryWindow;

use crate::{
    light::{LightsGpu, ShadowGpu},
    render::Render3dState,
};

#[derive(Component)]
pub struct Camera3d {
    pub fov_y: f32,
    pub near: f32,
    pub target: WindowTarget,
    pub offset: Vec3,
    pub is_active: bool,
}

impl Default for Camera3d {
    fn default() -> Self {
        Self {
            fov_y: 60f32.to_radians(),
            near: 0.1,
            target: WindowTarget::Primary,
            offset: Vec3::ZERO,
            is_active: true,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct CameraUniform {
    pub view_proj: [[f32; 4]; 4],
    pub position: [f32; 4],
    pub sky_inv: [[f32; 4]; 4],
}

#[derive(Component)]
pub(crate) struct CameraGpu {
    pub uniform: UniformBuffer<CameraUniform>,
    pub group: wgpu::BindGroup,
}

pub(crate) fn init_cameras(
    mut cmd: Commands,
    gpu: Option<Res<Gpu>>,
    state: Option<Res<Render3dState>>,
    lights: Option<Res<LightsGpu>>,
    shadow: Option<Res<ShadowGpu>>,
    cameras: Query<Entity, (With<Camera3d>, Without<CameraGpu>)>,
) {
    let (Some(gpu), Some(state), Some(lights), Some(shadow)) = (gpu, state, lights, shadow) else {
        return;
    };

    for entity in cameras.iter() {
        let uniform = gpu.create_uniform_buffer("camera", &CameraUniform::zeroed());

        let group = gpu.create_bind_group(
            "camera",
            &state.camera_layout,
            &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: lights.uniform.buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&shadow.view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&shadow.sampler),
                },
            ],
        );

        cmd.insert_component(entity, CameraGpu { uniform, group });
    }
}

fn target_size(
    target: WindowTarget,
    primary: &Query<&WindowSurface, With<PrimaryWindow>>,
    windows: &mut Query<&WindowSurface>,
) -> Option<[u32; 2]> {
    match target {
        WindowTarget::Primary => primary.iter().next().map(|s| s.size()),
        WindowTarget::Window(entity) => windows.get(entity).map(|s| s.size()),
        WindowTarget::All => windows.iter().next().map(|s| s.size()),
    }
}

pub(crate) fn update_cameras(
    gpu: Option<Res<Gpu>>,
    primary: Query<&WindowSurface, With<PrimaryWindow>>,
    mut windows: Query<&WindowSurface>,
    cameras: Query<(&Camera3d, &Transform3d, &CameraGpu)>,
) {
    let Some(gpu) = gpu else { return };

    for (camera, transform, camera_gpu) in cameras.iter() {
        if !camera.is_active {
            continue;
        }

        let Some([w, h]) = target_size(camera.target, &primary, &mut windows) else {
            continue;
        };
        if w == 0 || h == 0 {
            continue;
        }

        let position = transform.position + transform.rotation * camera.offset;
        let view = Mat4::from_rotation_translation(transform.rotation, position).inverse();
        let proj = perspective_reverse_z_infinite(camera.fov_y, w as f32 / h as f32, camera.near);
        let p = transform.position;

        let sky_inv = (proj * Mat4::from_quat(transform.rotation.inverse())).inverse();

        gpu.write_uniform(
            &camera_gpu.uniform,
            &CameraUniform {
                view_proj: (proj * view).to_cols_array_2d(),
                position: [p.x, p.y, p.z, 1.0],
                sky_inv: sky_inv.to_cols_array_2d(),
            },
        );
    }
}
