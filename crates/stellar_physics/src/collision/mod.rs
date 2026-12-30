mod backend;
mod broadphase;
mod contact;
mod material;
mod narrowphase;
mod shape;

pub(crate) use broadphase::{BroadphaseEntry, find_pairs};
pub use contact::{ContactPoint, Manifold};
pub use material::{MassProperties, PhysicsMaterial};
pub use narrowphase::collide;
pub use shape::{Shape3d, ShapeError, ShapeKind};

use fent_ecs::prelude::*;

use crate::geometry::{Aabb, Isometry};

#[derive(Clone, Copy, Debug)]
pub struct CollisionLayers {
    pub memberships: u32,
    pub filter: u32,
}

impl Default for CollisionLayers {
    fn default() -> Self {
        Self {
            memberships: 1,
            filter: u32::MAX,
        }
    }
}

impl CollisionLayers {
    pub fn interacts_with(&self, other: &CollisionLayers) -> bool {
        self.memberships & other.filter != 0 && other.memberships & self.filter != 0
    }
}

#[derive(Component, Clone, Debug)]
pub struct Collider {
    pub shape: Shape3d,
    pub material: PhysicsMaterial,
    pub density: f32,
    pub offset: Isometry,
    pub sensor: bool,
    pub layers: CollisionLayers,
}

impl Collider {
    pub fn new(shape: Shape3d) -> Self {
        Self {
            shape,
            material: PhysicsMaterial::default(),
            density: 1.0,
            offset: Isometry::IDENTITY,
            sensor: false,
            layers: CollisionLayers::default(),
        }
    }

    pub fn with_material(mut self, material: PhysicsMaterial) -> Self {
        self.material = material;
        self
    }

    pub fn with_density(mut self, density: f32) -> Self {
        self.density = density;
        self
    }

    pub fn with_offset(mut self, offset: Isometry) -> Self {
        self.offset = offset;
        self
    }

    pub fn as_sensor(mut self) -> Self {
        self.sensor = true;
        self
    }

    pub fn with_layers(mut self, layers: CollisionLayers) -> Self {
        self.layers = layers;
        self
    }

    pub fn world_pose(&self, body: &Isometry) -> Isometry {
        body.compose(&self.offset)
    }

    pub fn aabb(&self, body: &Isometry) -> Aabb {
        self.shape.aabb(&self.world_pose(body))
    }

    pub fn mass_properties(&self) -> Option<MassProperties> {
        let props = self.shape.mass_properties(self.density)?;

        Some(props.transformed(self.offset.position, self.offset.rotation))
    }
}
