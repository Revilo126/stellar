//! A stellar module designed to allow rendering using [`wgpu`] as the backend.

mod bind_group;
mod buffer;
mod colour;
mod command;
mod context;
mod depth;
mod error;
mod frame;
mod gpu;
mod pass;
mod pipeline;
mod shader;
mod submissions;
mod surface;
mod texture;

pub mod prelude {

    pub use wgpu;

    pub use crate::{
        GpuConfig, GpuPlugin, Render, RenderBegin, RenderEnd, RenderPrepare,
        bind_group::{
            BindGroupLayouts, comparison_sampler_entry, cube_texture_entry, depth_texture_entry,
            sampler_entry, texture_entry, uniform_entry,
        },
        buffer::{IndexBuffer, UniformBuffer, VertexBuffer},
        colour::ColourExt,
        command::{RenderCommand, RenderCommands, WindowTarget},
        context::{LAYER_2D, LAYER_3D, LAYER_UI, RenderContext},
        depth::DepthTarget,
        gpu::Gpu,
        pass::{DepthConfig, PassConfig, PassConfigs},
        pipeline::{PipelineCache, PipelineDesc, VertexLayout},
        shader::{Shader, ShaderSource},
        submissions::{Submissions, Submitted},
        surface::WindowSurface,
        texture::{Texture, TextureDesc},
    };
}

use bind_group::BindGroupLayouts;
use command::FrameQueue;
use fent_ecs::prelude::*;
use frame::{frame_begin, frame_finish};
use gpu::init_gpu;
use pass::PassConfigs;
use pipeline::PipelineCache;
use stellar_app::prelude::*;
use stellar_assets::AppAssetsExt;
use stellar_derive::ScheduleLabel;
use stellar_math::prelude::Colour;
use surface::{init_surfaces, on_resize};

use crate::{shader::Shader, submissions::Submissions, texture::Texture};

#[derive(ScheduleLabel)]
#[schedule(priority = 3000)]
pub struct RenderBegin;

#[derive(ScheduleLabel)]
#[schedule(priority = 2000)]
pub struct Render;

#[derive(ScheduleLabel)]
#[schedule(priority = 1500)]
pub struct RenderPrepare;

#[derive(ScheduleLabel)]
#[schedule(priority = 1000)]
pub struct RenderEnd;

/// The [`Plugin`] used to enable all Gpu-related functionality
#[derive(Default)]
pub struct GpuPlugin {
    /// The default colour used when clearing
    pub clear_colour: Option<Colour>,
}

/// Stored options for the Gpu
#[derive(Resource)]
pub struct GpuConfig {
    /// The default colour used when clearing
    pub clear_colour: Option<Colour>,
}

impl Plugin for GpuPlugin {
    fn build(&self, app: &mut App) {
        app.add_asset::<Shader>()
            .add_asset::<Texture>()
            .insert_resource(FrameQueue::default())
            .insert_resource(PassConfigs::default())
            .insert_resource(PipelineCache::default())
            .insert_resource(BindGroupLayouts::default())
            .insert_resource(Submissions::default())
            .insert_resource(GpuConfig {
                clear_colour: self.clear_colour,
            })
            .add_system(Startup, setup_resize_event)
            .add_system(First, init_gpu)
            .add_system(First, init_surfaces)
            .add_system(RenderBegin, frame_begin)
            .add_system(RenderEnd, frame_finish);
    }
}

fn setup_resize_event(mut cmd: Commands) {
    cmd.on(on_resize);
}
