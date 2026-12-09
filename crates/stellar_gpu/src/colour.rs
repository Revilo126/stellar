use stellar_math::prelude::Colour;

pub trait ColourExt {
    fn to_wgpu(self, srgb_surface: bool) -> wgpu::Color;
}

impl ColourExt for Colour {
    fn to_wgpu(self, srgb_surface: bool) -> wgpu::Color {
        let [r, g, b] = if srgb_surface {
            [self.r, self.g, self.b]
        } else {
            self.to_srgb()
        };

        wgpu::Color {
            r: r as f64,
            g: g as f64,
            b: b as f64,
            a: self.a as f64,
        }
    }
}
