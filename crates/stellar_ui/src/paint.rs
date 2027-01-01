use fent_ecs::prelude::*;
use stellar_assets::prelude::*;
use stellar_gpu::prelude::*;
use stellar_math::prelude::*;

use crate::text::Font;

#[derive(Component, Clone)]
pub struct Rectangle {
    pub colour: Colour,
    pub border_colour: Colour,
    pub border_width: f32,
    pub radius: f32,
}

impl Rectangle {
    pub fn new(colour: Colour) -> Self {
        Self {
            colour,
            border_colour: Colour::linear(0.0, 0.0, 0.0, 0.0),
            border_width: 0.0,
            radius: 0.0,
        }
    }

    pub fn rounded(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn bordered(mut self, colour: Colour, width: f32) -> Self {
        self.border_colour = colour;
        self.border_width = width;
        self
    }
}

#[derive(Component, Clone)]
pub struct TexturedRectangle {
    pub image: AssetHandler<Texture>,
    pub tint: Colour,
    pub uv: [f32; 4],
    pub radius: f32,
}

impl TexturedRectangle {
    pub fn new(image: AssetHandler<Texture>) -> Self {
        Self {
            image,
            tint: Colour::linear(1.0, 1.0, 1.0, 1.0),
            uv: [0.0, 0.0, 1.0, 1.0],
            radius: 0.0,
        }
    }

    pub fn with_tint(mut self, tint: Colour) -> Self {
        self.tint = tint;
        self
    }

    pub fn with_uv(mut self, uv: [f32; 4]) -> Self {
        self.uv = uv;
        self
    }

    pub fn rounded(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

#[derive(Component, Clone)]
pub struct Text {
    pub value: String,
    pub size: f32,
    pub colour: Colour,
    pub font: Option<AssetHandler<Font>>,
}

impl Text {
    pub fn new(value: impl Into<String>, size: f32) -> Self {
        Self {
            value: value.into(),
            size,
            colour: Colour::linear(1.0, 1.0, 1.0, 1.0),
            font: None,
        }
    }

    pub fn with_colour(mut self, colour: Colour) -> Self {
        self.colour = colour;
        self
    }

    pub fn with_font(mut self, font: AssetHandler<Font>) -> Self {
        self.font = Some(font);
        self
    }
}
