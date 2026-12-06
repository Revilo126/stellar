use fent_ecs::prelude::*;

use crate::backend::AudioBackend;

#[derive(SystemParam)]
pub struct AudioPlayer<'w> {
    backend: Res<'w, AudioBackend>,
}
