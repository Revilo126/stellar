use std::{
    any::{Any, TypeId},
    collections::HashMap,
    mem,
};

use fent_ecs::prelude::*;

use crate::command::WindowTarget;

pub struct Submitted<T> {
    pub target: WindowTarget,
    pub layer: u8,
    pub item: T,
}

#[derive(Resource, Default)]
pub struct Submissions {
    queues: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl Submissions {
    pub(crate) fn push<T: Send + Sync + 'static>(&mut self, submitted: Submitted<T>) {
        self.queues
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Box::new(Vec::<Submitted<T>>::new()))
            .downcast_mut::<Vec<Submitted<T>>>()
            .expect("submission queue has the wrong type")
            .push(submitted);
    }

    pub fn drain<T: Send + Sync + 'static>(&mut self) -> Vec<Submitted<T>> {
        self.queues
            .get_mut(&TypeId::of::<T>())
            .and_then(|queue| queue.downcast_mut::<Vec<Submitted<T>>>())
            .map(mem::take)
            .unwrap_or_default()
    }

    pub(crate) fn clear(&mut self) {
        self.queues.clear();
    }
}
