use std::{collections::HashMap, ops::Range, sync::Arc};

use bytemuck::{Pod, Zeroable};
use fent_ecs::prelude::*;
use stellar_assets::prelude::*;
use stellar_gpu::prelude::*;
use stellar_math::prelude::*;
use stellar_window::PrimaryWindow;

use crate::{
    camera::{Camera3d, CameraGpu},
    ext::MeshDraw,
    light::ShadowGpu,
    material::{Material, MeshMaterial3d},
    mesh::{Mesh, Mesh3d, MeshVertex},
};

#[derive(Resource)]
pub struct Render3dState {
    pub shader: AssetHandler<Shader>,
    pub skybox_shader: AssetHandler<Shader>,
    pub shadow_shader: AssetHandler<Shader>,
    pub camera_layout: wgpu::BindGroupLayout,
    pub material_layout: wgpu::BindGroupLayout,
    pub skybox_layout: wgpu::BindGroupLayout,
    pub shadow_layout: wgpu::BindGroupLayout,
    pub instances: Option<InstanceBuffer>,
    pub white: Texture,
}

pub struct InstanceBuffer {
    pub buffer: wgpu::Buffer,
    pub capacity: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct InstanceRaw {
    model: [[f32; 4]; 4],
}

struct DrawGroup {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    index_count: u32,
    material: wgpu::BindGroup,
    instances: Range<u32>,
}

pub(crate) fn init_render3d(
    mut cmd: Commands,
    gpu: Option<Res<Gpu>>,
    state: Option<Res<Render3dState>>,
    layouts: Option<ResMut<BindGroupLayouts>>,
    mut shaders: ResMut<Assets<Shader>>,
) {
    if state.is_some() {
        return;
    }
    let (Some(gpu), Some(mut layouts)) = (gpu, layouts) else {
        return;
    };

    let shader = shaders.add_source(ShaderSource(
        include_str!("../assets/shaders/mesh3d.wgsl").into(),
    ));
    let skybox_shader = shaders.add_source(ShaderSource(
        include_str!("../assets/shaders/skybox.wgsl").into(),
    ));
    let shadow_shader = shaders.add_source(ShaderSource(
        include_str!("../assets/shaders/shadow.wgsl").into(),
    ));

    let camera_layout = layouts.get(
        &gpu,
        "camera",
        &[
            uniform_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT),
            uniform_entry(1, wgpu::ShaderStages::FRAGMENT),
            depth_texture_entry(2, wgpu::ShaderStages::FRAGMENT),
            comparison_sampler_entry(3, wgpu::ShaderStages::FRAGMENT),
        ],
    );

    let material_layout = layouts.get(
        &gpu,
        "material",
        &[
            uniform_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT),
            texture_entry(1, wgpu::ShaderStages::FRAGMENT),
            sampler_entry(2, wgpu::ShaderStages::FRAGMENT),
        ],
    );

    let skybox_layout = layouts.get(
        &gpu,
        "skybox",
        &[
            cube_texture_entry(0, wgpu::ShaderStages::FRAGMENT),
            sampler_entry(1, wgpu::ShaderStages::FRAGMENT),
        ],
    );

    let shadow_layout = layouts.get(
        &gpu,
        "shadow pass",
        &[uniform_entry(0, wgpu::ShaderStages::VERTEX)],
    );

    let white = gpu
        .upload_texture(
            &TextureDesc {
                label: "white",
                size: [1, 1],
                ..Default::default()
            },
            &[255, 255, 255, 255],
        )
        .expect("failed to create the default texture");

    cmd.insert_resource(Render3dState {
        shader,
        skybox_shader,
        shadow_shader,
        camera_layout,
        material_layout,
        skybox_layout,
        shadow_layout,
        instances: None,
        white,
    });
}

pub(crate) fn target_format(
    target: WindowTarget,
    primary: &Query<&WindowSurface, With<PrimaryWindow>>,
    windows: &Query<&WindowSurface>,
) -> Option<wgpu::TextureFormat> {
    match target {
        WindowTarget::Primary => primary.iter().next().map(|s| s.format()),
        WindowTarget::Window(entity) => windows.get(entity).map(|s| s.format()),
        WindowTarget::All => windows.iter().next().map(|s| s.format()),
    }
}

pub(crate) fn apply_target(ctx: &mut RenderContext, target: WindowTarget) {
    match target {
        WindowTarget::Primary => {
            ctx.set_primary_window();
        }
        WindowTarget::Window(entity) => {
            ctx.set_window(entity);
        }
        WindowTarget::All => {
            ctx.clear_window();
        }
    }
}

fn mesh_vertex_layouts() -> Vec<VertexLayout> {
    vec![
        VertexLayout {
            stride: std::mem::size_of::<MeshVertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: wgpu::vertex_attr_array![
                0 => Float32x3,
                1 => Float32x3,
                2 => Float32x2
            ]
            .to_vec(),
        },
        VertexLayout {
            stride: std::mem::size_of::<InstanceRaw>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: wgpu::vertex_attr_array![
                3 => Float32x4,
                4 => Float32x4,
                5 => Float32x4,
                6 => Float32x4
            ]
            .to_vec(),
        },
    ]
}

fn shadow_vertex_layouts() -> Vec<VertexLayout> {
    let mut layouts = mesh_vertex_layouts();

    layouts[0].attributes = wgpu::vertex_attr_array![0 => Float32x3].to_vec();

    layouts
}

fn mesh_pipeline_desc(state: &Render3dState, format: wgpu::TextureFormat) -> PipelineDesc {
    PipelineDesc {
        label: "mesh3d",
        shader: state.shader.id(),
        vs_entry: "vs_main",
        fs_entry: "fs_main",
        vertex_layouts: vec![
            VertexLayout {
                stride: 32,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes:
                    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2]
                        .to_vec(),
            },
            VertexLayout {
                stride: 64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: wgpu::vertex_attr_array![
                    3 => Float32x4,
                    4 => Float32x4,
                    5 => Float32x4,
                    6 => Float32x4
                ]
                .to_vec(),
            },
        ],
        bind_group_layouts: vec![state.camera_layout.clone(), state.material_layout.clone()],
        color_format: Some(format),
        blend: None,
        depth_format: Some(DepthTarget::FORMAT),
        depth_write: true,
        depth_compare: wgpu::CompareFunction::Greater,
        topology: wgpu::PrimitiveTopology::TriangleList,
        cull_mode: Some(wgpu::Face::Back),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_meshes(
    mut ctx: RenderContext,
    gpu: Option<Res<Gpu>>,
    state: Option<ResMut<Render3dState>>,
    materials: Res<Assets<Material>>,
    cache: Option<ResMut<PipelineCache>>,
    shadow: Option<Res<ShadowGpu>>,
    shaders: Res<Assets<Shader>>,
    meshes: Res<Assets<Mesh>>,
    mut submissions: ResMut<Submissions>,
    objects: Query<(&Transform3d, &Mesh3d, &MeshMaterial3d)>,
    cameras: Query<(&Camera3d, &CameraGpu)>,
    primary: Query<&WindowSurface, With<PrimaryWindow>>,
    windows: Query<&WindowSurface>,
    pass_configs: Option<Res<PassConfigs>>,
) {
    let Some(pass_configs) = pass_configs else {
        return;
    };
    if !pass_configs.get(0).is_some_and(|c| c.depth.is_some()) {
        return;
    }

    let (Some(gpu), Some(mut state), Some(mut cache)) = (gpu, state, cache) else {
        return;
    };

    let drawn = submissions.drain::<MeshDraw>();

    let mut buckets: HashMap<(AssetId<Mesh>, AssetId<Material>), Vec<InstanceRaw>> = HashMap::new();

    for (transform, mesh, material) in objects.iter() {
        buckets
            .entry((mesh.0.id(), material.0.id()))
            .or_default()
            .push(InstanceRaw {
                model: transform.matrix().to_cols_array_2d(),
            });
    }

    for d in drawn {
        buckets
            .entry((d.item.mesh.id(), d.item.material.id()))
            .or_default()
            .push(InstanceRaw {
                model: d.item.transform.matrix().to_cols_array_2d(),
            });
    }

    if buckets.is_empty() {
        return;
    }

    let mut keys: Vec<(AssetId<Mesh>, AssetId<Material>)> = buckets.keys().copied().collect();
    keys.sort_unstable();

    let mut all: Vec<InstanceRaw> = Vec::new();
    let mut groups: Vec<DrawGroup> = Vec::new();

    for key in keys {
        let (Some(mesh), Some(material)) = (meshes.get(key.0), materials.get(key.1)) else {
            continue;
        };

        let instances = &buckets[&key];
        let start = all.len() as u32;
        all.extend_from_slice(instances);

        groups.push(DrawGroup {
            vertices: mesh.vertices.buffer.clone(),
            indices: mesh.indices.buffer.clone(),
            index_count: mesh.indices.count,
            material: material.group.clone(),
            instances: start..all.len() as u32,
        });
    }

    if groups.is_empty() {
        return;
    }

    let needed = (all.len() * std::mem::size_of::<InstanceRaw>()) as u64;
    let outgrown = state
        .instances
        .as_ref()
        .is_none_or(|buffer| buffer.capacity < needed);

    if outgrown {
        let capacity = needed.next_power_of_two().max(64 * 64);
        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mesh3d instances"),
            size: capacity,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        state.instances = Some(InstanceBuffer { buffer, capacity });
    }

    let Some(instance_buffer) = state.instances.as_ref().map(|i| i.buffer.clone()) else {
        return;
    };
    gpu.queue
        .write_buffer(&instance_buffer, 0, bytemuck::cast_slice(&all));

    let groups = Arc::new(groups);

    if let Some(shadow) = shadow.as_ref() {
        let desc = PipelineDesc {
            label: "shadow",
            shader: state.shadow_shader.id(),
            vs_entry: "vs_main",
            fs_entry: "",
            vertex_layouts: shadow_vertex_layouts(),
            bind_group_layouts: vec![state.shadow_layout.clone()],
            color_format: None,
            blend: None,
            depth_format: Some(DepthTarget::FORMAT),
            depth_write: true,
            depth_compare: wgpu::CompareFunction::Less,
            topology: wgpu::PrimitiveTopology::TriangleList,
            cull_mode: None,
        };

        if let Some(pipeline) = cache.get(&gpu, &shaders, &desc) {
            let view = shadow.view.clone();
            let pass_group = shadow.pass_group.clone();
            let instance_buffer = instance_buffer.clone();
            let groups = groups.clone();

            ctx.push_encoder(move |encoder: &mut wgpu::CommandEncoder| {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("shadow pass"),
                    color_attachments: &[],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });

                pass.set_pipeline(&pipeline);
                pass.set_bind_group(0, &pass_group, &[]);
                pass.set_vertex_buffer(1, instance_buffer.slice(..));

                for group in groups.iter() {
                    pass.set_vertex_buffer(0, group.vertices.slice(..));
                    pass.set_index_buffer(group.indices.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..group.index_count, 0, group.instances.clone());
                }
            });
        }
    }

    for (camera, camera_gpu) in cameras.iter() {
        if !camera.is_active {
            continue;
        }

        let Some(format) = target_format(camera.target, &primary, &windows) else {
            continue;
        };

        let Some(pipeline) = cache.get(&gpu, &shaders, &mesh_pipeline_desc(&state, format)) else {
            continue;
        };

        let camera_group = camera_gpu.group.clone();
        let instance_buffer = instance_buffer.clone();
        let groups = groups.clone();

        ctx.set_layer(0);
        apply_target(&mut ctx, camera.target);

        ctx.push(move |pass: &mut wgpu::RenderPass<'_>| {
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &camera_group, &[]);
            pass.set_vertex_buffer(1, instance_buffer.slice(..));

            for group in groups.iter() {
                pass.set_bind_group(1, &group.material, &[]);
                pass.set_vertex_buffer(0, group.vertices.slice(..));
                pass.set_index_buffer(group.indices.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..group.index_count, 0, group.instances.clone());
            }
        });

        ctx.clear_window();
    }
}
