use fent_ecs::prelude::*;
use stellar_image::Image;
use stellar_math::prelude::Colour;

#[derive(Component, Clone)]
pub struct Window {
    pub title: String,
    pub inner_size: WindowSize,
    pub resizable: bool,
    pub cursor_mode: Option<CursorMode>,
    pub render: bool,
    pub clear_colour: Option<Colour>,
    pub icon: Option<Image>,
    pub icon_changed: bool,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            title: "Stellar Window".to_string(),
            inner_size: (1280, 720).into(),
            resizable: true,
            cursor_mode: None,
            render: true,
            clear_colour: None,
            icon: None,
            icon_changed: false,
        }
    }
}

impl Window {
    pub fn set_title(&mut self, title: String) {
        self.title = title;
    }

    pub fn set_cursor_mode(&mut self, cursor_mode: CursorMode) {
        self.cursor_mode = Some(cursor_mode);
    }

    pub fn set_clear_colour(&mut self, clear_colour: Colour) {
        self.clear_colour = Some(clear_colour);
    }

    pub fn set_icon(&mut self, icon: Image) {
        self.icon = Some(icon);
        self.icon_changed = true;
    }
}

#[derive(Clone, Copy)]
pub struct WindowSize {
    width: u32,
    height: u32,
}

impl Default for WindowSize {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
        }
    }
}

impl From<(u32, u32)> for WindowSize {
    fn from(value: (u32, u32)) -> Self {
        WindowSize {
            width: value.0,
            height: value.1,
        }
    }
}

impl WindowSize {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    #[inline]
    pub fn width(&self) -> u32 {
        self.width
    }

    #[inline]
    pub fn height(&self) -> u32 {
        self.height
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum CursorMode {
    #[default]
    Normal,
    Hidden,
    Captured,
    Disabled,
}
