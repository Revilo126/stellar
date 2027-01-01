use glam::{Quat, Vec3};
use stellar_math::prelude::Transform3d;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Isometry {
    pub position: Vec3,
    pub rotation: Quat,
}

impl Isometry {
    pub const IDENTITY: Self = Self {
        position: Vec3::ZERO,
        rotation: Quat::IDENTITY,
    };

    pub fn new(position: Vec3, rotation: Quat) -> Self {
        Self { position, rotation }
    }

    pub fn from_position(position: Vec3) -> Self {
        Self {
            position,
            rotation: Quat::IDENTITY,
        }
    }

    pub fn rotate(&self, vector: Vec3) -> Vec3 {
        self.rotation * vector
    }

    pub fn inverse_rotate(&self, vector: Vec3) -> Vec3 {
        self.rotation.inverse() * vector
    }

    pub fn transform_point(&self, point: Vec3) -> Vec3 {
        self.position + self.rotation * point
    }

    pub fn inverse_transform_point(&self, point: Vec3) -> Vec3 {
        self.rotation.inverse() * (point - self.position)
    }

    pub fn inverse(&self) -> Self {
        let rotation = self.rotation.inverse();

        Self {
            position: -(rotation * self.position),
            rotation,
        }
    }

    pub fn compose(&self, other: &Isometry) -> Isometry {
        Isometry {
            position: self.transform_point(other.position),
            rotation: self.rotation * other.rotation,
        }
    }
}

impl From<&Transform3d> for Isometry {
    fn from(transform: &Transform3d) -> Self {
        Self {
            position: transform.position,
            rotation: transform.rotation,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub const EMPTY: Self = Self {
        min: Vec3::splat(f32::INFINITY),
        max: Vec3::splat(f32::NEG_INFINITY),
    };

    pub fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }

    pub fn from_points(points: impl IntoIterator<Item = Vec3>) -> Self {
        points
            .into_iter()
            .fold(Self::EMPTY, |aabb, point| aabb.include(point))
    }

    pub fn is_empty(&self) -> bool {
        self.min.x > self.max.x
    }

    pub fn include(self, point: Vec3) -> Self {
        Self {
            min: self.min.min(point),
            max: self.max.max(point),
        }
    }

    pub fn union(self, other: Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    pub fn intersects(&self, other: &Self) -> bool {
        self.min.cmple(other.max).all() && other.min.cmple(self.max).all()
    }

    pub fn contains_point(&self, point: Vec3) -> bool {
        self.min.cmple(point).all() && point.cmple(self.max).all()
    }

    pub fn centre(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn half_extents(&self) -> Vec3 {
        (self.max - self.min) * 0.5
    }

    pub fn expanded(self, margin: f32) -> Self {
        Self {
            min: self.min - Vec3::splat(margin),
            max: self.max + Vec3::splat(margin),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn aabb_overlap() {
        let a = Aabb::new(Vec3::ZERO, Vec3::ONE);
        let b = Aabb::new(Vec3::splat(0.5), Vec3::splat(2.0));
        let c = Aabb::new(Vec3::splat(3.0), Vec3::splat(4.0));

        assert!(a.intersects(&b));
        assert!(!a.intersects(&c));
    }

    #[test]
    fn empty_aabb_unions_cleanly() {
        let a = Aabb::new(Vec3::ZERO, Vec3::ONE);
        let merged = Aabb::EMPTY.union(a);

        assert_eq!(merged.min, a.min);
        assert_eq!(merged.max, a.max);
    }

    #[test]
    fn isometry_round_trips() {
        let pose = Isometry::new(Vec3::new(1.0, 2.0, 3.0), Quat::from_rotation_y(0.7));
        let point = Vec3::new(0.3, -0.4, 0.9);
        let back = pose.inverse_transform_point(pose.transform_point(point));

        assert!((back - point).length() < 1e-5);
    }
}
