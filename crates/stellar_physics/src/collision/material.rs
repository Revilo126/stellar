use glam::{Mat3, Quat, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct PhysicsMaterial {
    pub friction: f32,
    pub restitution: f32,
}

impl Default for PhysicsMaterial {
    fn default() -> Self {
        Self {
            friction: 0.5,
            restitution: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MassProperties {
    pub mass: f32,
    pub centre_of_mass: Vec3,
    pub inertia: Mat3,
}

impl MassProperties {
    pub fn scaled(self, factor: f32) -> Self {
        Self {
            mass: self.mass * factor,
            centre_of_mass: self.centre_of_mass,
            inertia: self.inertia * factor,
        }
    }

    pub fn transformed(self, translation: Vec3, rotation: Quat) -> Self {
        let r = Mat3::from_quat(rotation);

        Self {
            mass: self.mass,
            centre_of_mass: translation + rotation * self.centre_of_mass,
            inertia: r * self.inertia * r.transpose(),
        }
    }
}
