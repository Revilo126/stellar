use std::{error::Error, path::Path};

use image::ImageReader;

#[derive(PartialEq, Eq, Clone)]
pub struct Image {
    size: [u32; 2],
    pixels: Vec<u8>,
}

impl Image {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let rgba = image::load_from_memory(bytes)?.to_rgba8();

        Ok(Self {
            size: [rgba.width(), rgba.height()],
            pixels: rgba.into_raw(),
        })
    }

    #[inline]
    pub fn from_raw(size: [u32; 2], pixels: Vec<u8>) -> Self {
        Self { size, pixels }
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let rgba = ImageReader::open(path)?.decode()?.to_rgba8();

        Ok(Self {
            size: [rgba.width(), rgba.height()],
            pixels: rgba.into_raw(),
        })
    }

    #[inline]
    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    #[inline]
    pub fn width(&self) -> u32 {
        self.size[0]
    }

    #[inline]
    pub fn height(&self) -> u32 {
        self.size[1]
    }

    #[inline]
    pub fn pixels(&self) -> Vec<u8> {
        self.pixels.clone()
    }
}
