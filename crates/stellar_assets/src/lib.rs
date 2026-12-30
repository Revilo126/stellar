pub(crate) mod asset;
pub(crate) mod assets;
pub(crate) mod handle;
pub(crate) mod pool;
pub(crate) mod system;

pub mod prelude {
    pub use crate::{
        AppAssetsExt,
        AssetConfig,
        AssetPlugin,
        asset::{Asset, AssetError, Prepare},
        assets::{Assets, LoadState},
        handle::{AssetHandler, AssetId},
        pool::JobPool,
        system::StaticParam, // Prob should move it to a different crate
    };
}

use std::{path::PathBuf, sync::Arc};

use fent_ecs::prelude::*;
use stellar_app::prelude::*;

use crate::{asset::Asset, assets::Assets, pool::JobPool, system::StaticParam};

#[derive(Resource, Clone)]
pub struct AssetConfig {
    pub root: PathBuf,
    pub pool: Arc<JobPool>,
}

pub struct AssetPlugin {
    pub root: PathBuf,
    pub threads: usize,
}

impl Default for AssetPlugin {
    fn default() -> Self {
        Self {
            root: PathBuf::from("assets"),
            threads: 2,
        }
    }
}

impl Plugin for AssetPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AssetConfig {
            root: self.root.clone(),
            pool: Arc::new(JobPool::new(self.threads)),
        });
    }
}

pub fn prepare_assets<T: Asset>(mut assets: ResMut<Assets<T>>, mut param: StaticParam<T::Param>) {
    assets.prepare_pending(&mut *param);
}

pub fn flush_assets<T: Asset>(mut assets: ResMut<Assets<T>>) {
    assets.flush_dropped();
}

fn ensure_config(app: &mut App) -> AssetConfig {
    if let Some(config) = app.get_resource::<AssetConfig>() {
        return config.clone();
    }

    let defaults = AssetPlugin::default();
    let config = AssetConfig {
        root: defaults.root,
        pool: Arc::new(JobPool::new(defaults.threads)),
    };

    log::info!(
        "AssetPlugin was not added, using defaults (root: {})",
        config.root.display()
    );
    app.insert_resource(config.clone());
    config
}

pub trait AppAssetsExt {
    fn add_asset<T: Asset>(&mut self) -> &mut Self;
}

impl AppAssetsExt for App {
    fn add_asset<T: Asset>(&mut self) -> &mut Self {
        let config = ensure_config(self);

        self.insert_resource(Assets::<T>::new(config.root, config.pool))
            .add_system(First, prepare_assets::<T>)
            .add_system(Last, flush_assets::<T>)
    }
}
