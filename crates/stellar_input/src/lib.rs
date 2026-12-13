//! Input module for the Stellar engine.

pub mod keyboard;
pub mod mouse;

pub mod prelude {
    pub use crate::{
        keyboard::{KeyCode, KeyEvent, Modifiers},
        mouse::{MouseButton, MouseEvent, WheelUnit},
    };
}
