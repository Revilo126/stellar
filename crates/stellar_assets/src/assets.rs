use std::{
    collections::HashMap,
    mem,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, Weak, mpsc},
};

use fent_ecs::prelude::*;

use crate::{
    asset::{Asset, AssetError, Prepare},
    handle::{AssetHandler, AssetId, DropGuard},
    pool::JobPool,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadState {
    Loading,
    Loaded,
    Failed,
}

struct Slot<T> {
    generation: u32,
    version: u32,
    state: LoadState,
    value: Option<T>,
}

struct AllocState {
    generations: Vec<u32>,
    free: Vec<u32>,
}

struct Allocator {
    state: Mutex<AllocState>,
}

impl Allocator {
    fn new() -> Self {
        Self {
            state: Mutex::new(AllocState {
                generations: Vec::new(),
                free: Vec::new(),
            }),
        }
    }

    fn allocate(&self) -> (u32, u32) {
        let mut s = self.state.lock().unwrap();
        match s.free.pop() {
            Some(index) => (index, s.generations[index as usize]),
            None => {
                s.generations.push(0);
                ((s.generations.len() - 1) as u32, 0)
            }
        }
    }

    fn is_live(&self, index: u32, generation: u32) -> bool {
        let s = self.state.lock().unwrap();
        s.generations.get(index as usize) == Some(&generation)
    }

    fn release(&self, index: u32, generation: u32) -> Option<u32> {
        let mut s = self.state.lock().unwrap();
        let current = s.generations.get_mut(index as usize)?;

        if *current != generation {
            return None;
        }

        *current += 1;
        let next = *current;
        s.free.push(index);
        Some(next)
    }
}

type Decoded<T> = (
    AssetId<T>,
    PathBuf,
    Result<<T as Asset>::Source, AssetError>,
);

struct Shared<T: Asset> {
    root: PathBuf,
    pool: Arc<JobPool>,
    allocator: Allocator,
    live: Mutex<HashMap<PathBuf, Weak<DropGuard>>>,
    dropped_tx: mpsc::Sender<(u32, u32)>,
    decoded_tx: mpsc::Sender<Decoded<T>>,
}

#[derive(Resource)]
pub struct Assets<T: Asset> {
    slots: Vec<Slot<T>>,
    pending: Vec<(AssetId<T>, T::Source)>,
    shared: Arc<Shared<T>>,
    dropped_rx: Mutex<mpsc::Receiver<(u32, u32)>>,
    decoded_rx: Mutex<mpsc::Receiver<Decoded<T>>>,
}

impl<T: Asset> Assets<T> {
    pub fn new(root: impl Into<PathBuf>, pool: Arc<JobPool>) -> Self {
        let (dropped_tx, dropped_rx) = mpsc::channel();
        let (decoded_tx, decoded_rx) = mpsc::channel();

        Self {
            slots: Vec::new(),
            pending: Vec::new(),
            shared: Arc::new(Shared {
                root: root.into(),
                pool,
                allocator: Allocator::new(),
                live: Mutex::new(HashMap::new()),
                dropped_tx,
                decoded_tx,
            }),
            dropped_rx: Mutex::new(dropped_rx),
            decoded_rx: Mutex::new(decoded_rx),
        }
    }

    pub fn reserve(&self) -> AssetHandler<T> {
        let (index, generation) = self.shared.allocator.allocate();

        AssetHandler::from_guard(Arc::new(DropGuard {
            index,
            generation,
            sender: self.shared.dropped_tx.clone(),
        }))
    }

    pub fn load(&self, path: impl AsRef<Path>) -> AssetHandler<T> {
        let path = self.shared.root.join(path);
        let mut live = self.shared.live.lock().unwrap();

        if let Some(guard) = live.get(&path).and_then(Weak::upgrade) {
            return AssetHandler::from_guard(guard);
        }

        let handler = self.reserve();
        live.insert(path.clone(), Arc::downgrade(&handler.guard));
        drop(live);

        let id = handler.id;
        let sender = self.shared.decoded_tx.clone();

        self.shared.pool.spawn(move || {
            let result = std::fs::read(&path)
                .map_err(|e| Box::new(e) as AssetError)
                .and_then(|bytes| T::decode(&bytes));

            let _ = sender.send((id, path, result));
        });

        handler
    }

    pub fn add(&mut self, asset: T) -> AssetHandler<T> {
        let handler = self.reserve();
        self.set(handler.id, asset);
        handler
    }

    pub fn add_source(&mut self, source: T::Source) -> AssetHandler<T> {
        let handler = self.reserve();
        self.pending.push((handler.id, source));
        handler
    }

    pub fn set(&mut self, id: AssetId<T>, asset: T) -> bool {
        match self.slot_mut(id) {
            Some(slot) => {
                slot.value = Some(asset);
                slot.version += 1;
                slot.state = LoadState::Loaded;
                true
            }
            None => false,
        }
    }

    pub fn get(&self, id: impl Into<AssetId<T>>) -> Option<&T> {
        let id = id.into();

        self.slots
            .get(id.index as usize)
            .filter(|s| s.generation == id.generation)
            .and_then(|s| s.value.as_ref())
    }

    pub fn get_mut(&mut self, id: impl Into<AssetId<T>>) -> Option<&mut T> {
        let slot = self.slot_mut(id.into())?;
        slot.version += 1;
        slot.value.as_mut()
    }

    pub fn version(&self, id: impl Into<AssetId<T>>) -> Option<u32> {
        let id = id.into();

        self.slots
            .get(id.index as usize)
            .filter(|s| s.generation == id.generation && s.value.is_some())
            .map(|s| s.version)
    }

    pub fn load_state(&self, id: impl Into<AssetId<T>>) -> Option<LoadState> {
        let id = id.into();

        if !self.shared.allocator.is_live(id.index, id.generation) {
            return None;
        }

        Some(
            self.slots
                .get(id.index as usize)
                .filter(|s| s.generation == id.generation)
                .map_or(LoadState::Loading, |s| s.state),
        )
    }

    pub fn iter(&self) -> impl Iterator<Item = (AssetId<T>, &T)> {
        self.slots.iter().enumerate().filter_map(|(index, slot)| {
            slot.value
                .as_ref()
                .map(|value| (AssetId::new(index as u32, slot.generation), value))
        })
    }

    pub(crate) fn prepare_pending(&mut self, param: &mut <T::Param as SystemParam>::Item<'_>) {
        self.take_decoded();

        for (id, source) in mem::take(&mut self.pending) {
            if !self.shared.allocator.is_live(id.index, id.generation) {
                continue;
            }

            match T::prepare(source, param) {
                Prepare::Ready(asset) => {
                    self.set(id, asset);
                }
                Prepare::Retry(source) => self.pending.push((id, source)),
                Prepare::Failed(e) => {
                    log::error!("Failed to prepare {}: {e}", std::any::type_name::<T>());
                    self.mark_failed(id);
                }
            }
        }
    }

    pub(crate) fn flush_dropped(&mut self) {
        let dropped: Vec<(u32, u32)> = self.dropped_rx.get_mut().unwrap().try_iter().collect();

        for (index, generation) in dropped {
            let Some(next) = self.shared.allocator.release(index, generation) else {
                continue;
            };

            if let Some(slot) = self.slots.get_mut(index as usize) {
                slot.value = None;
                slot.state = LoadState::Loading;
                slot.generation = next;
            }
        }

        self.shared
            .live
            .lock()
            .unwrap()
            .retain(|_, weak| weak.strong_count() > 0);
    }

    fn take_decoded(&mut self) {
        let decoded: Vec<Decoded<T>> = self.decoded_rx.get_mut().unwrap().try_iter().collect();

        for (id, path, result) in decoded {
            match result {
                Ok(source) => self.pending.push((id, source)),
                Err(e) => {
                    log::error!("Failed to load {}: {e}", path.display());
                    self.mark_failed(id);
                }
            }
        }
    }

    fn mark_failed(&mut self, id: AssetId<T>) {
        if let Some(slot) = self.slot_mut(id) {
            slot.state = LoadState::Failed;
        }
    }

    fn slot_mut(&mut self, id: AssetId<T>) -> Option<&mut Slot<T>> {
        if !self.shared.allocator.is_live(id.index, id.generation) {
            return None;
        }

        let index = id.index as usize;

        while self.slots.len() <= index {
            self.slots.push(Slot {
                generation: 0,
                version: 0,
                state: LoadState::Loading,
                value: None,
            });
        }

        let slot = &mut self.slots[index];

        if slot.generation != id.generation {
            slot.generation = id.generation;
            slot.value = None;
            slot.state = LoadState::Loading;
        }

        Some(slot)
    }
}
