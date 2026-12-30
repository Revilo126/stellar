use std::mem;

use fent_ecs::{
    prelude::*,
    system::{
        access::{Access, AccessError},
        meta::SystemMeta,
    },
    world::{change_detection::Tick, unsafe_world_cell::UnsafeWorldCell},
};

use crate::{
    command::{
        EncoderCommand, FrameQueue, QueuedCommand, RenderCommand, RenderCommands, WindowTarget,
    },
    gpu::Gpu,
    submissions::{Submissions, Submitted},
};

// Layer constants
pub static LAYER_3D: u8 = 0;
pub static LAYER_2D: u8 = 10;
pub static LAYER_UI: u8 = 20;

type GpuParam<'w> = Option<Res<'w, Gpu>>;
type GpuState = <GpuParam<'static> as SystemParam>::State;

pub struct RenderContext<'w> {
    gpu: GpuParam<'w>,
    commands: &'w mut RenderCommands,
    target: WindowTarget,
    layer: u8,
}

impl RenderContext<'_> {
    pub fn gpu(&self) -> Option<&Gpu> {
        self.gpu.as_deref()
    }

    pub fn set_window(&mut self, entity: Entity) -> &mut Self {
        self.target = WindowTarget::Window(entity);
        self
    }

    pub fn set_primary_window(&mut self) -> &mut Self {
        self.target = WindowTarget::Primary;
        self
    }

    pub fn clear_window(&mut self) -> &mut Self {
        self.target = WindowTarget::All;
        self
    }

    pub fn set_layer(&mut self, layer: u8) -> &mut Self {
        self.layer = layer;
        self
    }

    pub fn push(&mut self, command: impl RenderCommand) -> &mut Self {
        self.commands.commands.push(QueuedCommand {
            layer: self.layer,
            target: self.target,
            command: Box::new(command),
        });
        self
    }

    pub fn push_encoder(&mut self, command: impl EncoderCommand) -> &mut Self {
        self.commands.encoders.push(Box::new(command));
        self
    }

    pub fn submit<T: Send + Sync + 'static>(&mut self, item: T) -> &mut Self {
        let (target, layer) = (self.target, self.layer);
        self.commands
            .pending
            .push(Box::new(move |s: &mut Submissions| {
                s.push(Submitted {
                    target,
                    layer,
                    item,
                });
            }));
        self
    }
}

impl SystemParam for RenderContext<'_> {
    type State = (GpuState, RenderCommands);
    type Item<'w> = RenderContext<'w>;

    fn init_state(world: &mut World, meta: &mut SystemMeta) -> Self::State {
        (
            <GpuParam<'static> as SystemParam>::init_state(world, meta),
            RenderCommands::default(),
        )
    }

    fn access(state: &Self::State, access: &mut Access) -> Result<(), AccessError> {
        <GpuParam<'static> as SystemParam>::access(&state.0, access)
    }

    unsafe fn get_param<'w>(
        state: &'w mut Self::State,
        meta: &SystemMeta,
        world: UnsafeWorldCell<'w>,
        this_run: Tick,
    ) -> Self::Item<'w> {
        let (gpu_state, commands) = state;

        RenderContext {
            gpu: unsafe {
                <GpuParam<'static> as SystemParam>::get_param(gpu_state, meta, world, this_run)
            },
            commands,
            target: WindowTarget::All,
            layer: 0,
        }
    }

    fn apply(state: &mut Self::State, world: &mut World) {
        <GpuParam<'static> as SystemParam>::apply(&mut state.0, world);

        let drained = mem::take(&mut state.1.commands);
        if !drained.is_empty()
            && let Some(queue) = world.get_mut_resource::<FrameQueue>()
        {
            queue.commands.extend(drained);
        }

        let pending = mem::take(&mut state.1.pending);
        if !pending.is_empty() {
            match world.get_mut_resource::<Submissions>() {
                Some(submissions) => {
                    for push in pending {
                        push(submissions);
                    }
                }
                None => log::error!("Submissions resource is missing, dropping draws"),
            }
        }

        let encoders = mem::take(&mut state.1.encoders);
        if !encoders.is_empty()
            && let Some(queue) = world.get_mut_resource::<FrameQueue>()
        {
            queue.encoders.extend(encoders);
        }
    }
}
