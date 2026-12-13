use std::{
    cmp::Ordering,
    fmt,
    hash::{Hash, Hasher},
    marker::PhantomData,
    sync::{Arc, mpsc},
};

pub struct AssetId<T> {
    pub(crate) index: u32,
    pub(crate) generation: u32,
    _marker: PhantomData<fn() -> T>,
}

impl<T> AssetId<T> {
    pub(crate) fn new(index: u32, generation: u32) -> Self {
        Self {
            index,
            generation,
            _marker: PhantomData,
        }
    }
}

impl<T> Clone for AssetId<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for AssetId<T> {}
impl<T> PartialEq for AssetId<T> {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index && self.generation == other.generation
    }
}
impl<T> Eq for AssetId<T> {}
impl<T> Hash for AssetId<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.index.hash(state);
        self.generation.hash(state);
    }
}
impl<T> PartialOrd for AssetId<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<T> Ord for AssetId<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.index, self.generation).cmp(&(other.index, other.generation))
    }
}
impl<T> fmt::Debug for AssetId<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AssetId({}v{})", self.index, self.generation)
    }
}

pub(crate) struct DropGuard {
    pub(crate) index: u32,
    pub(crate) generation: u32,
    pub(crate) sender: mpsc::Sender<(u32, u32)>,
}

impl Drop for DropGuard {
    fn drop(&mut self) {
        let _ = self.sender.send((self.index, self.generation));
    }
}

pub struct AssetHandler<T> {
    pub(crate) id: AssetId<T>,
    pub(crate) guard: Arc<DropGuard>,
}

impl<T> Clone for AssetHandler<T> {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            guard: self.guard.clone(),
        }
    }
}

impl<T> AssetHandler<T> {
    pub fn id(&self) -> AssetId<T> {
        self.id
    }

    pub(crate) fn from_guard(guard: Arc<DropGuard>) -> Self {
        Self {
            id: AssetId::new(guard.index, guard.generation),
            guard,
        }
    }
}

impl<T> From<&AssetHandler<T>> for AssetId<T> {
    fn from(handle: &AssetHandler<T>) -> Self {
        handle.id
    }
}
