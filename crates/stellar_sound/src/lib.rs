//! A useful sound library to be used with the stellar engine.

pub mod prelude {
    pub use rodio;

    pub use crate::plugin::SoundPlugin;
}

pub(crate) mod backend;
pub(crate) mod error;
pub(crate) mod player;
pub(crate) mod plugin;
pub(crate) mod sound;
