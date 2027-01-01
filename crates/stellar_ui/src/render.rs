use std::{collections::HashMap, ops::Range, sync::Arc};

use bytemuck::{Pod, Zeroable};
use fent_ecs::prelude::*;
use stellar_assets::prelude::*;
use stellar_gpu::prelude::*;
use stellar_window::prelude::*;

use crate::{
    LAYER_UI, UiConfig, UiTheme,
    layout::UiLayout,
    paint::{Rectangle, Text, TexturedRectangle},
    text::{Font, GlyphAtlas},
};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct UiInstance {
    rect: [f32; 4],
    uv: [f32; 4],
    colour: [f32; 4],
    border_colour: [f32; 4],
    clip: [f32; 4],
    params: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ScreenUniform {
    size: [f32; 2],
    padding: [f32; 2],
}

#[derive(Resource)]
pub(crate) struct UiGpu {
    shader: AssetHandler<Shader>,
    screen_layout: wgpu::BindGroupLayout,
    texture_layout: wgpu::BindGroupLayout,
    screen: UniformBuffer<ScreenUniform>,
    screen_group: wgpu::BindGroup,
    white_group: wgpu::BindGroup,
    image_groups: HashMap<AssetId<Texture>, (u32, wgpu::BindGroup)>,
    instances: Option<(wgpu::Buffer, u64)>,
}

impl UiGpu {
    fn image_group(
        &mut self,
        gpu: &Gpu,
        textures: &Assets<Texture>,
        id: AssetId<Texture>,
    ) -> Option<wgpu::BindGroup> {
        let version = textures.version(id)?;

        if let Some((cached, group)) = self.image_groups.get(&id)
            && *cached == version
        {
            return Some(group.clone());
        }

        let texture = textures.get(id)?;

        let group = gpu.create_bind_group(
            "ui image",
            &self.texture_layout,
            &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&texture.sampler),
                },
            ],
        );

        self.image_groups.insert(id, (version, group.clone()));
        Some(group)
    }
}

pub(crate) fn init_ui(
    mut cmd: Commands,
    gpu: Option<Res<Gpu>>,
    existing: Option<Res<UiGpu>>,
    layouts: Option<ResMut<BindGroupLayouts>>,
    shaders: Option<ResMut<Assets<Shader>>>,
) {
    if existing.is_some() {
        return;
    }

    let (Some(gpu), Some(mut layouts), Some(mut shaders)) = (gpu, layouts, shaders) else {
        return;
    };

    let shader = shaders.add_source(ShaderSource(
        include_str!("../assets/shaders/ui.wgsl").into(),
    ));

    let screen_layout = layouts.get(
        &gpu,
        "ui screen",
        &[uniform_entry(0, wgpu::ShaderStages::VERTEX)],
    );

    let texture_layout = layouts.get(
        &gpu,
        "ui texture",
        &[
            texture_entry(0, wgpu::ShaderStages::FRAGMENT),
            sampler_entry(1, wgpu::ShaderStages::FRAGMENT),
        ],
    );

    let screen = gpu.create_uniform_buffer(
        "ui screen",
        &ScreenUniform {
            size: [1.0, 1.0],
            padding: [0.0; 2],
        },
    );

    let screen_group = gpu.create_bind_group(
        "ui screen",
        &screen_layout,
        &[wgpu::BindGroupEntry {
            binding: 0,
            resource: screen.buffer.as_entire_binding(),
        }],
    );

    let white = gpu
        .upload_texture(
            &TextureDesc {
                label: "ui white",
                size: [1, 1],
                ..Default::default()
            },
            &[255, 255, 255, 255],
        )
        .expect("failed to create the UI white texture");

    let white_group = gpu.create_bind_group(
        "ui white",
        &texture_layout,
        &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&white.view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&white.sampler),
            },
        ],
    );

    cmd.insert_resource(GlyphAtlas::new(&gpu, &texture_layout));
    cmd.insert_resource(UiGpu {
        shader,
        screen_layout,
        texture_layout,
        screen,
        screen_group,
        white_group,
        image_groups: HashMap::new(),
        instances: None,
    });
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    White,
    Atlas,
    Image(AssetId<Texture>),
}

struct Batcher {
    instances: Vec<UiInstance>,
    runs: Vec<(Source, Range<u32>)>,
}

impl Batcher {
    fn push(&mut self, source: Source, instance: UiInstance) {
        let index = self.instances.len() as u32;
        self.instances.push(instance);

        if let Some((last, range)) = self.runs.last_mut()
            && *last == source
        {
            range.end = index + 1;
            return;
        }

        self.runs.push((source, index..index + 1));
    }
}

fn instance_layout() -> VertexLayout {
    VertexLayout {
        stride: std::mem::size_of::<UiInstance>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: wgpu::vertex_attr_array![
            0 => Float32x4,
            1 => Float32x4,
            2 => Float32x4,
            3 => Float32x4,
            4 => Float32x4,
            5 => Float32x4
        ]
        .to_vec(),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_ui(
    mut ctx: RenderContext,
    gpu: Option<Res<Gpu>>,
    ui: Option<ResMut<UiGpu>>,
    atlas: Option<ResMut<GlyphAtlas>>,
    cache: Option<ResMut<PipelineCache>>,
    shaders: Res<Assets<Shader>>,
    fonts: Res<Assets<Font>>,
    textures: Res<Assets<Texture>>,
    config: Res<UiConfig>,
    theme: Res<UiTheme>,
    layout: Res<UiLayout>,
    painted: Query<(
        Option<&Rectangle>,
        Option<&TexturedRectangle>,
        Option<&Text>,
    )>,
    windows: Query<&WindowSurface, With<PrimaryWindow>>,
) {
    let (Some(gpu), Some(mut ui), Some(mut atlas), Some(mut cache)) = (gpu, ui, atlas, cache)
    else {
        return;
    };

    let Some(surface) = windows.iter().next() else {
        return;
    };

    let [width, height] = surface.size();
    if width == 0 || height == 0 {
        return;
    }

    ui.image_groups
        .retain(|id, entry| textures.version(*id) == Some(entry.0));

    let scale = config.scale;
    let mut batcher = Batcher {
        instances: Vec::new(),
        runs: Vec::new(),
    };

    for &entity in &layout.order {
        let Some(computed) = layout.computed.get(&entity) else {
            continue;
        };

        let Some((rectangle, image, text)) = painted.get(entity) else {
            continue;
        };

        let clip = computed.clip.map(|value| value * scale);
        let rect = [
            computed.position.x * scale,
            computed.position.y * scale,
            computed.size.x * scale,
            computed.size.y * scale,
        ];

        if let Some(rectangle) = rectangle {
            batcher.push(
                Source::White,
                UiInstance {
                    rect,
                    uv: [0.0, 0.0, 1.0, 1.0],
                    colour: rectangle.colour.to_array(),
                    border_colour: rectangle.border_colour.to_array(),
                    clip,
                    params: [
                        rectangle.radius * scale,
                        rectangle.border_width * scale,
                        0.0,
                        0.0,
                    ],
                },
            );
        }

        if let Some(image) = image {
            batcher.push(
                Source::Image(image.image.id()),
                UiInstance {
                    rect,
                    uv: image.uv,
                    colour: image.tint.to_array(),
                    border_colour: [0.0; 4],
                    clip,
                    params: [image.radius * scale, 0.0, 0.0, 0.0],
                },
            );
        }

        if let Some(text) = text {
            let Some(handle) = text.font.as_ref().or(theme.font.as_ref()) else {
                continue;
            };
            let Some(font) = fonts.get(handle) else {
                continue;
            };
            let font_id = handle.id();

            let px = (text.size * scale).round().max(1.0);
            let ascent = font.ascent(px);
            let line_height = font.line_height(px);
            let origin = computed.content_position * scale;
            let colour = text.colour.to_array();

            for (line_index, line) in text.value.split('\n').enumerate() {
                let baseline = origin.y + ascent + line_height * line_index as f32;
                let mut pen = origin.x;

                for ch in line.chars() {
                    let metrics = font.metrics(ch, px);

                    if let Some(uv) = atlas.slot(font, font_id, ch, px) {
                        batcher.push(
                            Source::Atlas,
                            UiInstance {
                                rect: [
                                    (pen + metrics.xmin as f32).round(),
                                    (baseline - metrics.height as f32 - metrics.ymin as f32)
                                        .round(),
                                    metrics.width as f32,
                                    metrics.height as f32,
                                ],
                                uv,
                                colour,
                                border_colour: [0.0; 4],
                                clip,
                                params: [0.0, 0.0, 1.0, 0.0],
                            },
                        );
                    }

                    pen += metrics.advance_width;
                }
            }
        }
    }

    if batcher.instances.is_empty() {
        return;
    }

    let bytes: &[u8] = bytemuck::cast_slice(&batcher.instances);
    let needed = bytes.len() as u64;

    let reallocate = ui
        .instances
        .as_ref()
        .is_none_or(|(_, capacity)| *capacity < needed);

    if reallocate {
        let capacity = needed.next_power_of_two().max(4096);

        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui instances"),
            size: capacity,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        ui.instances = Some((buffer, capacity));
    }

    let Some(buffer) = ui.instances.as_ref().map(|(buffer, _)| buffer.clone()) else {
        return;
    };

    gpu.queue.write_buffer(&buffer, 0, bytes);

    gpu.write_uniform(
        &ui.screen,
        &ScreenUniform {
            size: [width as f32, height as f32],
            padding: [0.0; 2],
        },
    );

    let runs = std::mem::take(&mut batcher.runs);
    let batches: Vec<(wgpu::BindGroup, Range<u32>)> = runs
        .into_iter()
        .filter_map(|(source, range)| {
            let group = match source {
                Source::White => Some(ui.white_group.clone()),
                Source::Atlas => Some(atlas.group.clone()),
                Source::Image(id) => ui.image_group(&gpu, &textures, id),
            };

            group.map(|group| (group, range))
        })
        .collect();

    if batches.is_empty() {
        return;
    }

    let desc = PipelineDesc {
        label: "ui",
        shader: ui.shader.id(),
        vs_entry: "vs_main",
        fs_entry: "fs_main",
        vertex_layouts: vec![instance_layout()],
        bind_group_layouts: vec![ui.screen_layout.clone(), ui.texture_layout.clone()],
        color_format: Some(surface.format()),
        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
        depth_format: None,
        depth_write: false,
        depth_compare: wgpu::CompareFunction::Always,
        topology: wgpu::PrimitiveTopology::TriangleList,
        cull_mode: None,
    };

    let Some(pipeline) = cache.get(&gpu, &shaders, &desc) else {
        return;
    };

    let screen_group = ui.screen_group.clone();
    let batches = Arc::new(batches);

    ctx.set_layer(LAYER_UI);
    ctx.set_primary_window();

    ctx.push(move |pass: &mut wgpu::RenderPass<'_>| {
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &screen_group, &[]);
        pass.set_vertex_buffer(0, buffer.slice(..));

        for (group, range) in batches.iter() {
            pass.set_bind_group(1, group, &[]);
            pass.draw(0..6, range.clone());
        }
    });

    ctx.clear_window();
}
