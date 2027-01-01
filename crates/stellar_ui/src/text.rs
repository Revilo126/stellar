use std::collections::HashMap;

use fent_ecs::prelude::*;
use glam::Vec2;
use stellar_assets::prelude::*;
use stellar_gpu::prelude::*;

use crate::UiConfig;

pub struct Font {
    inner: fontdue::Font,
}

impl Font {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, AssetError> {
        let inner = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default())
            .map_err(AssetError::from)?;

        Ok(Self { inner })
    }

    pub(crate) fn metrics(&self, ch: char, px: f32) -> fontdue::Metrics {
        self.inner.metrics(ch, px)
    }

    pub(crate) fn ascent(&self, px: f32) -> f32 {
        self.inner
            .horizontal_line_metrics(px)
            .map_or(px * 0.8, |metrics| metrics.ascent)
    }

    pub(crate) fn line_height(&self, px: f32) -> f32 {
        self.inner
            .horizontal_line_metrics(px)
            .map_or(px * 1.2, |metrics| metrics.new_line_size)
    }

    pub fn measure(&self, text: &str, px: f32) -> Vec2 {
        let mut width = 0.0f32;
        let mut lines = 0;

        for line in text.split('\n') {
            lines += 1;

            let line_width: f32 = line
                .chars()
                .map(|ch| self.inner.metrics(ch, px).advance_width)
                .sum();

            width = width.max(line_width);
        }

        Vec2::new(width, self.line_height(px) * lines as f32)
    }
}

impl Asset for Font {
    type Source = Font;
    type Param = Option<Res<'static, UiConfig>>;

    fn extensions() -> &'static [&'static str] {
        &["ttf", "otf"]
    }

    fn decode(bytes: &[u8]) -> Result<Font, AssetError> {
        Font::from_bytes(bytes)
    }

    fn prepare(font: Font, _: &mut Option<Res<'_, UiConfig>>) -> Prepare<Self> {
        Prepare::Ready(font)
    }
}

const ATLAS_SIZE: u32 = 1024;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct GlyphKey {
    font: AssetId<Font>,
    ch: char,
    px: u32,
}

#[derive(Resource)]
pub struct GlyphAtlas {
    texture: wgpu::Texture,
    pub(crate) group: wgpu::BindGroup,
    queue: wgpu::Queue,
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
    slots: HashMap<GlyphKey, Option<[f32; 4]>>,
}

impl GlyphAtlas {
    pub(crate) fn new(gpu: &Gpu, layout: &wgpu::BindGroupLayout) -> Self {
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ui glyph atlas"),
            size: wgpu::Extent3d {
                width: ATLAS_SIZE,
                height: ATLAS_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ui glyph sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let group = gpu.create_bind_group(
            "ui glyph atlas",
            layout,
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

        Self {
            texture,
            group,
            queue: gpu.queue.clone(),
            cursor_x: 0,
            cursor_y: 0,
            row_height: 0,
            slots: HashMap::new(),
        }
    }

    pub(crate) fn slot(
        &mut self,
        font: &Font,
        font_id: AssetId<Font>,
        ch: char,
        px: f32,
    ) -> Option<[f32; 4]> {
        let key = GlyphKey {
            font: font_id,
            ch,
            px: px as u32,
        };

        if let Some(slot) = self.slots.get(&key) {
            return *slot;
        }

        let (metrics, bitmap) = font.inner.rasterize(ch, px);

        if metrics.width == 0 || metrics.height == 0 {
            self.slots.insert(key, None);
            return None;
        }

        let (width, height) = (metrics.width as u32, metrics.height as u32);

        let Some((x, y)) = self.allocate(width, height) else {
            log::warn!("The UI glyph atlas is full");
            return None;
        };

        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            &bitmap,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );

        let size = ATLAS_SIZE as f32;
        let uv = [
            x as f32 / size,
            y as f32 / size,
            (x + width) as f32 / size,
            (y + height) as f32 / size,
        ];

        self.slots.insert(key, Some(uv));
        Some(uv)
    }

    fn allocate(&mut self, width: u32, height: u32) -> Option<(u32, u32)> {
        if width + 1 > ATLAS_SIZE || height + 1 > ATLAS_SIZE {
            return None;
        }

        if self.cursor_x + width + 1 > ATLAS_SIZE {
            self.cursor_x = 0;
            self.cursor_y += self.row_height;
            self.row_height = 0;
        }

        if self.cursor_y + height + 1 > ATLAS_SIZE {
            return None;
        }

        let position = (self.cursor_x, self.cursor_y);

        self.cursor_x += width + 1;
        self.row_height = self.row_height.max(height + 1);

        Some(position)
    }
}
