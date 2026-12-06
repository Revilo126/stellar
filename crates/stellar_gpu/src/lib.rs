mod bind_group;
mod buffer;
mod command;
mod context;
mod depth;
mod error;
mod frame;
mod gpu;
mod pass;
mod pipeline;
mod shader;
mod surface;
mod texture;

pub mod prelude {

    pub use wgpu;

    pub use crate::bind_group::{BindGroupLayouts, sampler_entry, texture_entry, uniform_entry};
    pub use crate::buffer::{IndexBuffer, UniformBuffer, VertexBuffer};
    pub use crate::command::{RenderCommand, RenderCommands, WindowTarget};
    pub use crate::context::RenderContext;
    pub use crate::depth::DepthTarget;
    pub use crate::gpu::Gpu;
    pub use crate::pass::{DepthConfig, PassConfig, PassConfigs};
    pub use crate::pipeline::{PipelineCache, PipelineDesc, VertexLayout};
    pub use crate::shader::Shader;
    pub use crate::surface::WindowSurface;
    pub use crate::texture::{Texture, TextureDesc};
    pub use crate::{GpuPlugin, Render, RenderBegin, RenderEnd};
}

use bind_group::BindGroupLayouts;
use command::FrameQueue;
use fent_ecs::prelude::*;
use frame::{frame_begin, frame_finish};
use gpu::init_gpu;
use pass::PassConfigs;
use pipeline::PipelineCache;
use stellar_app::{
    app::App,
    base::{First, Startup},
    plugins::Plugin,
};
use stellar_derive::ScheduleLabel;
use surface::{init_surfaces, on_resize};

#[derive(ScheduleLabel)]
#[schedule(priority = 3000)]
pub struct RenderBegin;

#[derive(ScheduleLabel)]
#[schedule(priority = 2000)]
pub struct Render;

#[derive(ScheduleLabel)]
#[schedule(priority = 1000)]
pub struct RenderEnd;

pub struct GpuPlugin;

impl Plugin for GpuPlugin {
    fn build(&self, app: &mut App) {
        app.add_system(Startup, setup_gpu)
            .add_system(First, init_gpu)
            .add_system(First, init_surfaces)
            .add_system(RenderBegin, frame_begin)
            .add_system(RenderEnd, frame_finish);
    }
}

fn setup_gpu(mut cmd: Commands) {
    cmd.insert_resource(FrameQueue::default());
    cmd.insert_resource(PassConfigs::default());
    cmd.insert_resource(PipelineCache::default());
    cmd.insert_resource(BindGroupLayouts::default());
    cmd.on(on_resize);
}
