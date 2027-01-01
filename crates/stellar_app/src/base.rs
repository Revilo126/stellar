//! Includes base functions of a Stellar app,
//! This includes default updating and exit handling.

// Base labels

use std::time::Instant;

use fent_ecs::prelude::*;

use crate::{app::App, lifecycle::ScheduleLabel, plugins::Plugin};

/// Runs at the beginning of every update (normally)
pub struct First;

impl ScheduleLabel for First {
    fn priority() -> isize {
        isize::MIN + 1
    }
}

pub struct PreUpdate;

impl ScheduleLabel for PreUpdate {
    fn priority() -> isize {
        -1
    }
}

/// Runs every update
pub struct Update;

impl ScheduleLabel for Update {
    fn priority() -> isize {
        0
    }
}

pub struct PostUpdate;

impl ScheduleLabel for PostUpdate {
    fn priority() -> isize {
        1
    }
}

/// Runs at the end of every update (normally)
pub struct Last;

impl ScheduleLabel for Last {
    fn priority() -> isize {
        isize::MAX - 1
    }
}

/// Runs only once at the start of an app
pub struct Startup;

impl ScheduleLabel for Startup {}

/// Runs at the end of an app
pub struct Exit;

impl ScheduleLabel for Exit {}

// Base resources

/// Allows [`fent_ecs::system::System`]'s to close/exit a running [`App`].
#[derive(Default, Resource)]
pub struct AppState {
    requested: bool,
}

impl AppState {
    pub fn request(&mut self) {
        self.requested = true;
    }

    pub fn is_requested(&self) -> bool {
        self.requested
    }
}

/// Allows the tracking of elapsed time between system calls,
///
/// Aswell as other useful methods for time management.
#[derive(Resource)]
pub struct Time {
    delta: f32,
    elapsed: f32,
    last: Instant,

    frame_count: u32,
    fps_timer: f32,
    fps: f32,
}

impl Default for Time {
    fn default() -> Self {
        Self {
            delta: 0.0,
            elapsed: 0.0,
            last: Instant::now(),

            frame_count: 0,
            fps_timer: 0.0,
            fps: 0.0,
        }
    }
}

impl Time {
    pub fn delta_secs(&self) -> f32 {
        self.delta
    }

    pub fn elapsed_secs(&self) -> f32 {
        self.elapsed
    }

    pub fn fps(&self) -> f32 {
        self.fps
    }

    pub fn frame_time_ms(&self) -> f32 {
        self.delta * 1000.0
    }
}

/// Random data I use for schedule conditions
#[derive(Resource)]
struct LabelData;

// Base systems

fn startup_add_data(mut cmd: Commands) {
    cmd.insert_resource(LabelData);
}

fn update_time(mut time: ResMut<Time>) {
    let now = Instant::now();
    time.delta = (now - time.last).as_secs_f32().min(0.1);
    time.elapsed += time.delta;
    time.last = now;

    time.frame_count += 1;
    time.fps_timer += time.delta;

    if time.fps_timer >= 0.5 {
        time.fps = time.frame_count as f32 / time.fps_timer;
        time.frame_count = 0;
        time.fps_timer = 0.0;
    }
}

// Base plugin

/// Adds all the base functionality of a Stellar [`App`].
pub struct BasePlugin;

impl Plugin for BasePlugin {
    fn build(&self, app: &mut App) {
        app.add_schedule::<First>()
            .add_schedule::<Update>()
            .add_schedule::<Last>()
            .add_schedule::<Startup>()
            .set_schedule_condition::<Startup, _>(|world| {
                world.get_resource::<LabelData>().is_none()
            })
            .add_schedule::<Exit>()
            .insert_resource(Time::default())
            .add_system(Startup, startup_add_data)
            .add_system(First, update_time);
    }
}
