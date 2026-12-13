use std::error::Error;

use fent_ecs::prelude::*;
use stellar_window::{
    NoRenderer, WindowResized,
    glfw::{GlfwWindowId, framebuffer_size, with_window},
};
use wgpu::rwh::{HasDisplayHandle, HasWindowHandle};

use crate::{
    depth::DepthTarget,
    frame::FrameTarget,
    gpu::{Gpu, GpuConfig},
};

#[derive(Component)]
pub struct WindowSurface {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    pub(crate) frame: Option<FrameTarget>,
    pub(crate) depth: Option<DepthTarget>,
    pending_size: Option<[u32; 2]>,
    needs_reconfigure: bool,
}

impl WindowSurface {
    pub(crate) fn new(
        surface: wgpu::Surface<'static>,
        adapter: &wgpu::Adapter,
        device: &wgpu::Device,
        [width, height]: [u32; 2],
    ) -> Option<Self> {
        let caps = surface.get_capabilities(adapter);

        let Some(format) = caps
            .formats
            .iter()
            .copied()
            .find(|f| is_srgb(*f))
            .or_else(|| caps.formats.first().copied())
        else {
            log::error!("Surface is not supported by the selected adapter");
            return None;
        };

        let alpha_mode = *caps.alpha_modes.first()?;

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width,
            height,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(device, &config);

        Some(Self {
            surface,
            config,
            frame: None,
            depth: None,
            pending_size: None,
            needs_reconfigure: false,
        })
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.config.format
    }

    pub fn size(&self) -> [u32; 2] {
        [self.config.width, self.config.height]
    }

    pub(crate) fn ensure_depth(&mut self, device: &wgpu::Device) {
        let size = self.size();

        if self.depth.as_ref().is_some_and(|d| d.size() == size) {
            return;
        }

        self.depth = Some(DepthTarget::new(device, size));
    }

    pub(crate) fn acquire(
        &mut self,
        device: &wgpu::Device,
        fallback_size: Option<(u32, u32)>,
    ) -> Option<FrameTarget> {
        if let Some([w, h]) = self.pending_size.take() {
            self.config.width = w;
            self.config.height = h;
            self.needs_reconfigure = true;
        }

        if self.config.width == 0 || self.config.height == 0 {
            return None;
        }

        if self.needs_reconfigure {
            self.surface.configure(device, &self.config);
            self.needs_reconfigure = false;
        }

        let texture = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) => t,
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => {
                self.needs_reconfigure = true;
                t
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return None;
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                if let Some((w, h)) = fallback_size.filter(|&(w, h)| w > 0 && h > 0) {
                    self.config.width = w;
                    self.config.height = h;
                }
                self.needs_reconfigure = true;
                return None;
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                log::error!("Surface lost");
                self.needs_reconfigure = true;
                return None;
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                log::error!("Validation error acquiring surface texture");
                return None;
            }
        };

        let view = texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        Some(FrameTarget { texture, view })
    }

    pub fn is_srgb(&self) -> bool {
        is_srgb(self.config.format)
    }
}

pub(crate) fn create_surface<W: HasWindowHandle + HasDisplayHandle>(
    instance: &wgpu::Instance,
    window: &W,
) -> Result<wgpu::Surface<'static>, Box<dyn Error>> {
    unsafe {
        let target = wgpu::SurfaceTargetUnsafe::from_window(window)?;
        Ok(instance.create_surface_unsafe(target)?)
    }
}

#[allow(clippy::type_complexity)]
pub(crate) fn init_surfaces(
    mut cmd: Commands,
    gpu: Option<Res<Gpu>>,
    windows: Query<(Entity, &GlfwWindowId), (Without<WindowSurface>, Without<NoRenderer>)>,
    _marker: NonSendMarker,
) {
    let Some(gpu) = gpu else { return };

    for (entity, id) in windows.iter() {
        let Some((w, h)) = framebuffer_size(id.0).filter(|&(w, h)| w > 0 && h > 0) else {
            continue;
        };

        let surface = match with_window(id.0, |_, win| create_surface(&gpu.instance, win)) {
            Some(Ok(s)) => s,
            Some(Err(e)) => {
                log::error!("Surface creation failed: {e}");
                cmd.insert_component(entity, NoRenderer);
                continue;
            }
            None => continue,
        };

        match WindowSurface::new(surface, &gpu.adapter, &gpu.device, [w, h]) {
            Some(ws) => cmd.insert_component(entity, ws),
            None => cmd.insert_component(entity, NoRenderer),
        }
    }
}

pub(crate) fn on_resize(event: &WindowResized, mut surfaces: Query<&mut WindowSurface>) {
    if event.width == 0 || event.height == 0 {
        return;
    }

    let Some(ws) = surfaces.get_mut(event.entity) else {
        return;
    };

    ws.pending_size = Some([event.width, event.height]);
}

// TODO: Fix this thingy since it doesnt set the fucking thing
pub(crate) fn apply_vsync(gpu_config: Res<GpuConfig>, mut surfaces: Query<&mut WindowSurface>) {
    if !gpu_config.is_changed() || gpu_config.is_added() {
        return;
    }

    let present_mode = if gpu_config.vsync {
        wgpu::PresentMode::Fifo
    } else {
        wgpu::PresentMode::AutoNoVsync
    };

    for surface in surfaces.iter_mut() {
        if surface.config.present_mode != present_mode {
            surface.config.present_mode = present_mode;
            surface.needs_reconfigure = true;
        }
    }
}

pub(crate) fn is_srgb(format: wgpu::TextureFormat) -> bool {
    matches!(
        format,
        wgpu::TextureFormat::Rgba8UnormSrgb | wgpu::TextureFormat::Bgra8UnormSrgb
    )
}
