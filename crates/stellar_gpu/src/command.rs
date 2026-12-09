use fent_ecs::prelude::*;

use crate::submissions::Submissions;

pub trait RenderCommand: Send + Sync + 'static {
    fn run(&self, pass: &mut wgpu::RenderPass<'_>);
}

impl<F: Fn(&mut wgpu::RenderPass<'_>) + Send + Sync + 'static> RenderCommand for F {
    fn run(&self, pass: &mut wgpu::RenderPass<'_>) {
        self(pass)
    }
}

#[derive(Clone, Copy, Default)]
pub enum WindowTarget {
    #[default]
    All,
    Primary,
    Window(Entity),
}

impl WindowTarget {
    pub(crate) fn matches(self, entity: Entity, primary: Option<Entity>) -> bool {
        match self {
            WindowTarget::All => true,
            WindowTarget::Primary => primary == Some(entity),
            WindowTarget::Window(e) => e == entity,
        }
    }
}

pub(crate) struct QueuedCommand {
    pub(crate) layer: u8,
    pub(crate) target: WindowTarget,
    pub(crate) command: Box<dyn RenderCommand>,
}

#[allow(clippy::type_complexity)]
#[derive(Default)]
pub struct RenderCommands {
    pub(crate) commands: Vec<QueuedCommand>,
    pub(crate) pending: Vec<Box<dyn FnOnce(&mut Submissions) + Send + Sync>>,
}

#[derive(Resource, Default)]
pub(crate) struct FrameQueue {
    pub(crate) commands: Vec<QueuedCommand>,
}
