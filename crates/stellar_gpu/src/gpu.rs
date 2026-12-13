use std::error::Error;

use fent_ecs::prelude::*;
use stellar_window::{
    NoRenderer,
    glfw::{GlfwWindowId, framebuffer_size, with_window},
};
use wgpu::rwh::{DisplayHandle, HandleError, HasDisplayHandle, RawDisplayHandle};

use crate::{
    shader::Shader,
    surface::{WindowSurface, create_surface},
};

#[derive(Debug)]
struct OwnedDisplay(RawDisplayHandle);

unsafe impl Send for OwnedDisplay {}
unsafe impl Sync for OwnedDisplay {}

impl HasDisplayHandle for OwnedDisplay {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(unsafe { DisplayHandle::borrow_raw(self.0) })
    }
}

#[derive(Resource)]
pub struct Gpu {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

impl Gpu {
    pub fn new(instance: wgpu::Instance, surface: &wgpu::Surface) -> Result<Self, Box<dyn Error>> {
        let (adapter, device, queue) = create_device(&instance, surface)?;

        Ok(Self {
            instance,
            adapter,
            device,
            queue,
        })
    }

    pub fn create_shader(&self, name: &str, wgsl: &str) -> Shader {
        let module = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(name),
                source: wgpu::ShaderSource::Wgsl(wgsl.into()),
            });

        Shader::new(module)
    }

    pub fn create_buffer(
        &self,
        label: &str,
        contents: &[u8],
        usage: wgpu::BufferUsages,
    ) -> wgpu::Buffer {
        use wgpu::util::DeviceExt;

        self.device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
    }
}

pub(crate) fn create_instance(
    window: &impl HasDisplayHandle,
) -> Result<wgpu::Instance, Box<dyn Error>> {
    let raw = window.display_handle()?.as_raw();

    Ok(wgpu::Instance::new(
        wgpu::InstanceDescriptor::new_with_display_handle(Box::new(OwnedDisplay(raw))),
    ))
}

pub(crate) fn create_device(
    instance: &wgpu::Instance,
    surface: &wgpu::Surface,
) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue), Box<dyn Error>> {
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: Some(surface),
        force_fallback_adapter: false,
        ..Default::default()
    }))?;

    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("stellar device"),
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::defaults(),
        ..Default::default()
    }))?;

    Ok((adapter, device, queue))
}

#[allow(clippy::type_complexity)]
pub(crate) fn init_gpu(
    mut cmd: Commands,
    windows: Query<(Entity, &GlfwWindowId), (Without<WindowSurface>, Without<NoRenderer>)>,
    gpu: Option<Res<Gpu>>,
    _marker: NonSendMarker,
) {
    if gpu.is_some() {
        return;
    }

    for (entity, id) in windows.iter() {
        let Some((w, h)) = framebuffer_size(id.0).filter(|&(w, h)| w > 0 && h > 0) else {
            continue;
        };

        let created = with_window(id.0, |_, win| {
            let instance = create_instance(win)?;
            let surface = create_surface(&instance, win)?;
            Ok::<_, Box<dyn Error>>((instance, surface))
        });

        let (instance, surface) = match created {
            Some(Ok(pair)) => pair,
            Some(Err(e)) => {
                log::error!("Instance/surface creation failed: {e}");
                cmd.insert_component(entity, NoRenderer);
                continue;
            }
            None => continue,
        };

        let gpu = match Gpu::new(instance, &surface) {
            Ok(g) => g,
            Err(e) => {
                log::error!("GPU init failed: {e}");
                cmd.insert_component(entity, NoRenderer);
                continue;
            }
        };

        match WindowSurface::new(surface, &gpu.adapter, &gpu.device, [w, h]) {
            Some(ws) => cmd.insert_component(entity, ws),
            None => cmd.insert_component(entity, NoRenderer),
        }

        cmd.insert_resource(gpu);
        return;
    }
}

#[derive(Resource)]
pub struct GpuConfig {
    pub vsync: bool,
}
