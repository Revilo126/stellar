use std::{
    any::{TypeId, type_name},
    collections::HashMap,
    mem,
};

use crate::{app::App, plugins::Plugin};

struct Entry {
    plugin: Box<dyn Plugin>,
    enabled: bool,
}

#[derive(Default)]
pub struct PluginGroupBuilder {
    order: Vec<TypeId>,
    entries: HashMap<TypeId, Entry>,
}

impl PluginGroupBuilder {
    pub fn start() -> Self {
        Self::default()
    }

    pub fn add<T: Plugin>(mut self, plugin: T) -> Self {
        let index = self.order.len();
        self.insert(index, plugin);
        self
    }

    pub fn add_before<Target: Plugin, T: Plugin>(mut self, plugin: T) -> Self {
        let index = self.index_of::<Target>();
        self.insert(index, plugin);
        self
    }

    pub fn add_after<Target: Plugin, T: Plugin>(mut self, plugin: T) -> Self {
        let index = self.index_of::<Target>() + 1;
        self.insert(index, plugin);
        self
    }

    pub fn set<T: Plugin>(mut self, plugin: T) -> Self {
        self.entry_mut::<T>().plugin = Box::new(plugin);
        self
    }

    pub fn disable<T: Plugin>(mut self) -> Self {
        self.entry_mut::<T>().enabled = false;
        self
    }

    pub fn add_group(mut self, group: impl PluginGroup) -> Self {
        let mut other = group.build();

        for id in mem::take(&mut other.order) {
            let Some(entry) = other.entries.remove(&id) else {
                continue;
            };

            if self.entries.contains_key(&id) {
                self.entries.insert(id, entry);
            } else {
                self.order.push(id);
                self.entries.insert(id, entry);
            }
        }

        self
    }

    pub fn finish(mut self, app: &mut App) {
        for id in mem::take(&mut self.order) {
            let Some(entry) = self.entries.remove(&id) else {
                continue;
            };

            if entry.enabled {
                app.add_plugin(entry.plugin);
            }
        }
    }

    fn insert<T: Plugin>(&mut self, index: usize, plugin: T) {
        let id = TypeId::of::<T>();

        self.order.retain(|other| *other != id);
        let index = index.min(self.order.len());
        self.order.insert(index, id);

        self.entries.insert(
            id,
            Entry {
                plugin: Box::new(plugin),
                enabled: true,
            },
        );
    }

    fn index_of<T: Plugin>(&self) -> usize {
        self.order
            .iter()
            .position(|id| *id == TypeId::of::<T>())
            .unwrap_or_else(|| panic!("{} is not part of this plugin group", type_name::<T>()))
    }

    fn entry_mut<T: Plugin>(&mut self) -> &mut Entry {
        self.entries
            .get_mut(&TypeId::of::<T>())
            .unwrap_or_else(|| panic!("{} is not part of this plugin group", type_name::<T>()))
    }
}

pub trait PluginGroup: Sized {
    fn build(self) -> PluginGroupBuilder;

    fn set<T: Plugin>(self, plugin: T) -> PluginGroupBuilder {
        self.build().set(plugin)
    }

    fn disable<T: Plugin>(self) -> PluginGroupBuilder {
        self.build().disable::<T>()
    }

    fn add<T: Plugin>(self, plugin: T) -> PluginGroupBuilder {
        self.build().add(plugin)
    }
}

impl PluginGroup for PluginGroupBuilder {
    fn build(self) -> PluginGroupBuilder {
        self
    }
}

impl Plugin for Box<dyn Plugin> {
    fn build(&self, app: &mut App) {
        (**self).build(app)
    }
}
