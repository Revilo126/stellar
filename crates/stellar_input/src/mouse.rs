//! Inputs for mouses

use fent_ecs::prelude::*;
use glam::Vec2;

#[derive(Message)]
pub enum MouseEvent {
    ButtonDown {
        window: Entity,
        button: MouseButton,
    },
    ButtonUp {
        window: Entity,
        button: MouseButton,
    },
    CursorMoved {
        window: Entity,
        position: Vec2,
    },
    MouseMotion {
        window: Entity,
        delta: Vec2,
    },
    Wheel {
        window: Entity,
        delta: Vec2,
        unit: WheelUnit,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
    Other(u16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WheelUnit {
    Lines,
    Pixels,
}
