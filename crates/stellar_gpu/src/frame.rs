use std::mem;

use fent_ecs::prelude::*;
use stellar_window::{
    glfw::{framebuffer_size, GlfwWindowId},
    window::Window,
    PrimaryWindow,
};

use crate::{
    colour::ColourExt, command::FrameQueue, gpu::Gpu, pass::PassConfigs, submissions::Submissions,
    surface::WindowSurface,
};

pub struct FrameTarget {
    pub(crate) texture: wgpu::SurfaceTexture,
    pub(crate) view: wgpu::TextureView,
}

pub(crate) fn frame_begin(
    gpu: Option<Res<Gpu>>,
    queue: Option<ResMut<FrameQueue>>,
    submissions: Option<ResMut<Submissions>>,
    configs: Option<Res<PassConfigs>>,
    mut windows: Query<(&GlfwWindowId, &mut WindowSurface)>,
    _marker: NonSendMarker,
) {
    if let Some(mut queue) = queue {
        queue.commands.clear();
        queue.encoders.clear();
    }

    if let Some(mut submissions) = submissions {
        submissions.clear();
    }

    let Some(gpu) = gpu else { return };
    let needs_depth = configs.as_ref().is_some_and(|c| c.needs_depth());

    for (id, ws) in windows.iter_mut() {
        if ws.frame.is_some() {
            continue;
        }

        let Some(frame) = ws.acquire(&gpu.device, framebuffer_size(id.0)) else {
            continue;
        };

        if needs_depth {
            ws.ensure_depth(&gpu.device);
        }

        ws.frame = Some(frame);
    }
}

pub(crate) fn frame_finish(
    gpu: Option<Res<Gpu>>,
    mut queue: ResMut<FrameQueue>,
    configs: Res<PassConfigs>,
    primary: Query<Entity, With<PrimaryWindow>>,
    mut windows: Query<(Entity, &mut WindowSurface, &Window)>,
) {
    let commands = mem::take(&mut queue.commands);
    let encoders = mem::take(&mut queue.encoders);

    let Some(gpu) = gpu else { return };
    let primary = primary.iter().next();

    let mut window_buffers = Vec::new();
    let mut textures = Vec::new();

    for (entity, ws, window) in windows.iter_mut() {
        let Some(frame) = ws.frame.take() else {
            continue;
        };

        let window_clear = window.clear_colour.map(|c| c.to_wgpu(ws.is_srgb()));
        let mut first_clear = true;
        let depth_view = ws.depth.as_ref().map(|d| &d.view);

        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("window frame"),
            });

        for config in configs.iter() {
            let depth_attachment = match (&config.depth, depth_view) {
                (Some(d), Some(view)) => Some(wgpu::RenderPassDepthStencilAttachment {
                    view,
                    depth_ops: Some(wgpu::Operations {
                        load: d.clear.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                (Some(_), None) => continue,
                (None, _) => None,
            };

            let clear = config.clear_color.map(|layer_color| {
                let color = if first_clear {
                    window_clear.unwrap_or(layer_color)
                } else {
                    layer_color
                };
                first_clear = false;
                color
            });

            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("layer pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &frame.view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: clear.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: depth_attachment,
                    ..Default::default()
                })
                .forget_lifetime();

            for queued in &commands {
                if queued.layer == config.layer && queued.target.matches(entity, primary) {
                    queued.command.run(&mut pass);
                }
            }
        }

        window_buffers.push(encoder.finish());
        textures.push(frame.texture);
    }

    if window_buffers.is_empty() {
        return;
    }

    let mut buffers = Vec::with_capacity(window_buffers.len() + 1);

    if !encoders.is_empty() {
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("pre-passes"),
            });

        for command in &encoders {
            command.run(&mut encoder);
        }

        buffers.push(encoder.finish());
    }

    buffers.extend(window_buffers);
    gpu.queue.submit(buffers);

    for texture in textures {
        gpu.queue.present(texture);
    }
}
