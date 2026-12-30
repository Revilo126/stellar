use fent_ecs::prelude::*;

use stellar_assets::prelude::*;
use stellar_gpu::prelude::*;
use stellar_image::*;
use stellar_window::PrimaryWindow;

use crate::{
    camera::{Camera3d, CameraGpu},
    render::{Render3dState, apply_target, target_format},
};

pub struct CubemapFaces(pub [Image; 6]); // +X, -X, +Y, -Y, +Z, -Z

pub struct Cubemap {
    _texture: wgpu::Texture,
    pub(crate) group: wgpu::BindGroup,
}

impl Asset for Cubemap {
    type Source = CubemapFaces;
    type Param = (
        Option<Res<'static, Gpu>>,
        Option<Res<'static, Render3dState>>,
    );

    fn extensions() -> &'static [&'static str] {
        &["png", "jpg"]
    }

    fn decode(bytes: &[u8]) -> Result<CubemapFaces, AssetError> {
        let strip = Image::from_bytes(bytes)?;
        let [w, h] = strip.size();

        if h == 0 || w != h * 6 {
            return Err(format!("cubemap strip must be 6 faces wide, got {w}x{h}").into());
        }

        let row_bytes = (w * 4) as usize;
        let face_bytes = (h * 4) as usize;
        let pixels = strip.pixels();

        Ok(CubemapFaces(std::array::from_fn(|i| {
            let mut face = Vec::with_capacity(face_bytes * h as usize);

            for y in 0..h as usize {
                let start = y * row_bytes + i * face_bytes;
                face.extend_from_slice(&pixels[start..start + face_bytes]);
            }

            Image::from_raw([h, h], face)
        })))
    }

    fn prepare(
        faces: CubemapFaces,
        (gpu, state): &mut (Option<Res<'_, Gpu>>, Option<Res<'_, Render3dState>>),
    ) -> Prepare<Self> {
        let (Some(gpu), Some(state)) = (gpu.as_deref(), state.as_deref()) else {
            return Prepare::Retry(faces);
        };

        let size = faces.0[0].size()[0];
        if faces.0.iter().any(|f| f.size() != [size, size]) {
            return Prepare::Failed("cubemap faces must be square and the same size".into());
        }

        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cubemap"),
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 6,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: Some(wgpu::TextureViewDimension::Cube),
        });

        for (layer, face) in faces.0.iter().enumerate() {
            gpu.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: layer as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &face.pixels(),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(size * 4),
                    rows_per_image: Some(size),
                },
                wgpu::Extent3d {
                    width: size,
                    height: size,
                    depth_or_array_layers: 1,
                },
            );
        }

        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::Cube),
            ..Default::default()
        });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let group = gpu.create_bind_group(
            "skybox",
            &state.skybox_layout,
            &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        );

        Prepare::Ready(Cubemap {
            _texture: texture,
            group,
        })
    }
}

#[derive(Component, Clone)]
pub struct Skybox {
    pub cubemap: AssetHandler<Cubemap>,
    pub is_active: bool,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_skybox(
    mut ctx: RenderContext,
    gpu: Option<Res<Gpu>>,
    state: Option<Res<Render3dState>>,
    cache: Option<ResMut<PipelineCache>>,
    cubemaps: Res<Assets<Cubemap>>,
    cameras: Query<(&Camera3d, &CameraGpu, &Skybox)>,
    primary: Query<&WindowSurface, With<PrimaryWindow>>,
    windows: Query<&WindowSurface>,
    shaders: Res<Assets<Shader>>,
) {
    let (Some(gpu), Some(state), Some(mut cache)) = (gpu, state, cache) else {
        return;
    };

    for (camera, camera_gpu, skybox) in cameras.iter() {
        if !camera.is_active || !skybox.is_active {
            continue;
        }

        let Some(cubemap) = cubemaps.get(&skybox.cubemap) else {
            continue;
        };
        let Some(format) = target_format(camera.target, &primary, &windows) else {
            continue;
        };

        let Some(pipeline) = cache.get(
            &gpu,
            &shaders,
            &PipelineDesc {
                label: "skybox",
                shader: state.skybox_shader.id(),
                vs_entry: "vs_main",
                fs_entry: "fs_main",
                vertex_layouts: vec![],
                bind_group_layouts: vec![state.camera_layout.clone(), state.skybox_layout.clone()],
                color_format: Some(format),
                blend: None,
                depth_format: Some(DepthTarget::FORMAT),
                depth_write: false,
                depth_compare: wgpu::CompareFunction::GreaterEqual,
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
            },
        ) else {
            continue;
        };

        let camera_group = camera_gpu.group.clone();
        let sky_group = cubemap.group.clone();

        ctx.set_layer(0);
        apply_target(&mut ctx, camera.target);

        ctx.push(move |pass: &mut wgpu::RenderPass<'_>| {
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &camera_group, &[]);
            pass.set_bind_group(1, &sky_group, &[]);
            pass.draw(0..3, 0..1);
        });

        ctx.clear_window();
    }
}
