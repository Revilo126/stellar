use fent_ecs::prelude::*;
use rodio::{DeviceSinkBuilder, DeviceSinkError, MixerDeviceSink, Source, cpal};

#[derive(Resource)]
pub struct AudioBackend {
    device: MixerDeviceSink,
}

impl AudioBackend {
    pub(crate) fn new() -> Result<Self, DeviceSinkError> {
        let device = DeviceSinkBuilder::open_default_sink()?;
        Ok(Self { device })
    }

    pub fn play<S>(&self, source: S)
    where
        S: Source + Send + 'static,
        f32: cpal::Sample,
    {
        self.device.mixer().add(source);
    }
}
