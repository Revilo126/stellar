mod collision;
mod dynamics;
mod geometry;

pub mod prelude {
    pub use crate::{
        PhysicsPlugin,
        collision::{
            Collider, CollisionLayers, ContactPoint, Manifold, MassProperties, PhysicsMaterial,
            Shape3d, ShapeError, ShapeKind, collide,
        },
        dynamics::{BodyKind, Gravity, PhysicsConfig, RigidBody},
        geometry::{Aabb, Isometry},
    };
}

use glam::Vec3;
use stellar_app::prelude::*;

use crate::dynamics::{Gravity, PhysicsConfig, physics_step};

pub struct PhysicsPlugin {
    pub gravity: Vec3,
    pub fixed_dt: f32,
    pub solver_iterations: u32,
    pub contact_margin: f32,
}

impl Default for PhysicsPlugin {
    fn default() -> Self {
        Self {
            gravity: Vec3::new(0.0, -9.81, 0.0),
            fixed_dt: 1.0 / 60.0,
            solver_iterations: 10,
            contact_margin: 0.02,
        }
    }
}

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Gravity(self.gravity))
            .insert_resource(PhysicsConfig {
                fixed_dt: self.fixed_dt,
                max_steps_per_frame: 8,
                solver_iterations: self.solver_iterations,
                contact_margin: self.contact_margin,
            })
            .add_system(Update, physics_step);
    }
}
