mod solver;
mod step;

pub(crate) use step::physics_step;
pub use step::{Gravity, PhysicsConfig};

use fent_ecs::prelude::*;
use glam::{Mat3, Quat, Vec3};
use stellar_math::prelude::Transform3d;

use crate::{collision::Collider, geometry::Isometry};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyKind {
    Static,
    Dynamic,
    Kinematic,
}

#[derive(Component, Clone, Debug)]
pub struct RigidBody {
    pub kind: BodyKind,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub mass: Option<f32>,
    pub lock_rotation: bool,
    pub grounded: bool,

    pub(crate) inverse_mass: f32,
    pub(crate) inverse_inertia_local: Mat3,
    pub(crate) centre_of_mass: Vec3,
    pub(crate) mass_dirty: bool,
}

impl RigidBody {
    pub fn new(kind: BodyKind) -> Self {
        Self {
            kind,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            linear_damping: 0.0,
            angular_damping: 0.0,
            mass: None,
            lock_rotation: false,
            grounded: false,

            inverse_mass: 0.0,
            inverse_inertia_local: Mat3::ZERO,
            centre_of_mass: Vec3::ZERO,
            mass_dirty: true,
        }
    }

    pub fn dynamic() -> Self {
        Self::new(BodyKind::Dynamic)
    }

    pub fn fixed() -> Self {
        Self::new(BodyKind::Static)
    }

    pub fn kinematic() -> Self {
        Self::new(BodyKind::Kinematic)
    }

    pub fn with_mass(mut self, mass: f32) -> Self {
        self.mass = Some(mass);
        self
    }

    pub fn with_linear_velocity(mut self, velocity: Vec3) -> Self {
        self.linear_velocity = velocity;
        self
    }

    pub fn with_angular_velocity(mut self, velocity: Vec3) -> Self {
        self.angular_velocity = velocity;
        self
    }

    pub fn with_damping(mut self, linear: f32, angular: f32) -> Self {
        self.linear_damping = linear;
        self.angular_damping = angular;
        self
    }

    pub fn with_locked_rotation(mut self) -> Self {
        self.lock_rotation = true;
        self
    }

    pub fn is_grounded(&self) -> bool {
        self.grounded
    }

    pub fn inverse_mass(&self) -> f32 {
        self.inverse_mass
    }

    pub fn centre_of_mass_local(&self) -> Vec3 {
        self.centre_of_mass
    }

    pub fn inverse_inertia_world(&self, rotation: Quat) -> Mat3 {
        let r = Mat3::from_quat(rotation);
        r * self.inverse_inertia_local * r.transpose()
    }

    pub fn mark_mass_dirty(&mut self) {
        self.mass_dirty = true;
    }

    pub(crate) fn refresh_mass(&mut self, collider: &Collider) {
        self.mass_dirty = false;

        let props = collider.mass_properties();
        self.centre_of_mass = props.map_or(collider.offset.position, |p| p.centre_of_mass);

        if self.kind != BodyKind::Dynamic {
            self.inverse_mass = 0.0;
            self.inverse_inertia_local = Mat3::ZERO;
            return;
        }

        let Some(mut props) = props else {
            log::warn!(
                "A dynamic body has a collider with no volume (a trimesh); treating it as static"
            );
            self.inverse_mass = 0.0;
            self.inverse_inertia_local = Mat3::ZERO;
            return;
        };

        if let Some(mass) = self.mass
            && props.mass > 0.0
        {
            props = props.scaled(mass / props.mass);
        }

        self.inverse_mass = if props.mass > 0.0 {
            1.0 / props.mass
        } else {
            0.0
        };

        self.inverse_inertia_local = if props.inertia.determinant().abs() > 1e-12 {
            props.inertia.inverse()
        } else {
            Mat3::ZERO
        };

        if self.lock_rotation {
            self.inverse_inertia_local = Mat3::ZERO;
        }
    }
}

pub(crate) struct BodyState {
    pub kind: BodyKind,
    pub pose: Isometry,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub inverse_mass: f32,
    pub inverse_inertia_local: Mat3,
    pub local_com: Vec3,
    pub collider: Collider,
    pub grounded: bool,
}

impl BodyState {
    pub fn new(body: &RigidBody, collider: &Collider, transform: &Transform3d) -> Self {
        Self {
            kind: body.kind,
            pose: Isometry::from(transform),
            linear_velocity: body.linear_velocity,
            angular_velocity: body.angular_velocity,
            linear_damping: body.linear_damping,
            angular_damping: body.angular_damping,
            inverse_mass: body.inverse_mass,
            inverse_inertia_local: body.inverse_inertia_local,
            local_com: body.centre_of_mass,
            collider: collider.clone(),
            grounded: false,
        }
    }

    pub fn centre_of_mass(&self) -> Vec3 {
        self.pose.transform_point(self.local_com)
    }

    pub fn inverse_inertia_world(&self) -> Mat3 {
        let r = Mat3::from_quat(self.pose.rotation);
        r * self.inverse_inertia_local * r.transpose()
    }

    pub fn write_back(&self, body: &mut RigidBody, transform: &mut Transform3d) {
        if self.kind == BodyKind::Static {
            return;
        }

        body.grounded = self.grounded;

        body.linear_velocity = self.linear_velocity;
        body.angular_velocity = self.angular_velocity;
        transform.position = self.pose.position;
        transform.rotation = self.pose.rotation;
    }
}
