//! Sound Plugin

use fent_ecs::prelude::*;
use rodio::{DeviceSinkBuilder, DeviceSinkError, MixerDeviceSink, Source, cpal};
use stellar_app::{app::App, base::Startup, plugins::Plugin};

use crate::backend::AudioBackend;

pub struct SoundPlugin; // TODO: Add more configs

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_system(Startup, setup_sound);
    }
}

fn setup_sound(mut cmd: Commands) {
    cmd.insert_resource(AudioBackend::new().expect("Failed to create audio backend"));
}
