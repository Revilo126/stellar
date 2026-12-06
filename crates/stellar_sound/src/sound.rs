use std::{
    io::{Read, Seek},
    num::NonZero,
    path::Path,
    sync::Arc,
};

use rodio::buffer::SamplesBuffer;

use crate::error::AudioError;

pub struct Sound {
    data: Arc<SoundData>,
}

impl Sound {
    // pub fn from_file(path: impl AsRef<Path>) -> Result<Self, AudioError>;
    // pub fn from_reader(reader: impl Read + Seek + Send + 'static) -> Result<Self, AudioError>;
}

pub struct SoundData {
    source: SamplesBuffer,
}

impl SoundData {
    pub fn from_samples(samples: Vec<f32>, channels: u16, sample_rate: u32) -> Self {
        Self {
            source: SamplesBuffer::new(
                NonZero::new(channels).expect("channels must be nonzero"),
                NonZero::new(sample_rate).expect("sample rate must be nonzero"),
                samples,
            ),
        }
    }

    pub fn make_source(&self) -> SamplesBuffer {
        self.source.clone()
    }
}
