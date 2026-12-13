use std::error::Error;

use fent_ecs::prelude::*;

use stellar_assets::prelude::*;
use stellar_image::Image;

use crate::gpu::Gpu;

#[derive(Clone)]
pub struct Texture {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
    pub size: [u32; 2],
    pub format: wgpu::TextureFormat,
}

impl Asset for Texture {
    type Source = Image;
    type Param = Option<Res<'static, Gpu>>;

    fn extensions() -> &'static [&'static str] {
        &["png", "jpg", "jpeg"]
    }

    fn decode(bytes: &[u8]) -> Result<Image, AssetError> {
        Image::from_bytes(bytes)
    }

    fn prepare(image: Image, gpu: &mut Option<Res<'_, Gpu>>) -> Prepare<Self> {
        let Some(gpu) = gpu.as_deref() else {
            return Prepare::Retry(image);
        };
        match gpu.upload_texture(
            &TextureDesc {
                size: image.size(),
                ..Default::default()
            },
            &image.to_bytes(),
        ) {
            Ok(texture) => Prepare::Ready(texture),
            Err(e) => Prepare::Failed(e),
        }
    }
}

pub struct TextureDesc<'a> {
    pub label: &'a str,
    pub size: [u32; 2],
    pub format: wgpu::TextureFormat,
    pub usage: wgpu::TextureUsages,
    pub filter: wgpu::FilterMode,
}

impl Default for TextureDesc<'_> {
    fn default() -> Self {
        Self {
            label: "texture",
            size: [1, 1],
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            filter: wgpu::FilterMode::Nearest,
        }
    }
}

impl Gpu {
    pub fn create_texture(&self, desc: &TextureDesc) -> Texture {
        let [width, height] = desc.size;

        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(desc.label),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: desc.format,
            usage: desc.usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        let sampler = self.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some(desc.label),
            mag_filter: desc.filter,
            min_filter: desc.filter,
            ..Default::default()
        });

        Texture {
            texture,
            view,
            sampler,
            size: desc.size,
            format: desc.format,
        }
    }

    pub fn upload_texture(
        &self,
        desc: &TextureDesc,
        rgba: &[u8],
    ) -> Result<Texture, Box<dyn Error + Send + Sync>> {
        let [width, height] = desc.size;

        if rgba.len() != (width * height * 4) as usize {
            return Err(format!(
                "Texture '{}' expected {} bytes, got {}",
                desc.label,
                width * height * 4,
                rgba.len()
            )
            .into());
        }

        let texture = self.create_texture(desc);

        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );

        Ok(texture)
    }
}
