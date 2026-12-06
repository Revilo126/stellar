use std::{
    hash::{Hash, Hasher},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone)]
pub struct Shader {
    id: u64,
    pub(crate) module: wgpu::ShaderModule,
}

impl Shader {
    pub(crate) fn new(module: wgpu::ShaderModule) -> Self {
        Self {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            module,
        }
    }
}

impl PartialEq for Shader {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Shader {}

impl Hash for Shader {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}
