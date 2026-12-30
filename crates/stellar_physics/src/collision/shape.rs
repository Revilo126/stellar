use std::fmt;

use glam::Vec3;

use super::{backend, material::MassProperties};
use crate::geometry::{Aabb, Isometry};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShapeKind {
    Sphere { radius: f32 },
    Box { half_extents: Vec3 },
    Capsule { half_height: f32, radius: f32 },
    Cylinder { half_height: f32, radius: f32 },
    ConvexHull,
    TriMesh,
}

#[derive(Debug)]
pub enum ShapeError {
    TooFewPoints,
    Degenerate,
    TriMesh(String),
}

impl fmt::Display for ShapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ShapeError::TooFewPoints => write!(f, "a convex hull needs at least four points"),
            ShapeError::Degenerate => write!(f, "the points are coplanar, collinear or coincident"),
            ShapeError::TriMesh(message) => write!(f, "invalid triangle mesh: {message}"),
        }
    }
}

impl std::error::Error for ShapeError {}

#[derive(Clone)]
pub struct Shape3d {
    kind: ShapeKind,
    handle: backend::Handle,
}

impl fmt::Debug for Shape3d {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Shape3d").field("kind", &self.kind).finish()
    }
}

impl Shape3d {
    pub fn sphere(radius: f32) -> Self {
        assert!(radius > 0.0, "sphere radius must be positive");

        Self {
            kind: ShapeKind::Sphere { radius },
            handle: backend::ball(radius),
        }
    }

    pub fn cuboid(x: f32, y: f32, z: f32) -> Self {
        assert!(x > 0.0 && y > 0.0 && z > 0.0, "box sizes must be positive");

        let half_extents = Vec3::new(x, y, z) * 0.5;

        Self {
            kind: ShapeKind::Box { half_extents },
            handle: backend::cuboid(half_extents),
        }
    }

    pub fn capsule(half_height: f32, radius: f32) -> Self {
        assert!(half_height >= 0.0 && radius > 0.0, "invalid capsule size");

        Self {
            kind: ShapeKind::Capsule {
                half_height,
                radius,
            },
            handle: backend::capsule(half_height, radius),
        }
    }

    pub fn cylinder(half_height: f32, radius: f32) -> Self {
        assert!(half_height > 0.0 && radius > 0.0, "invalid cylinder size");

        Self {
            kind: ShapeKind::Cylinder {
                half_height,
                radius,
            },
            handle: backend::cylinder(half_height, radius),
        }
    }

    pub fn convex_hull(points: &[Vec3]) -> Result<Self, ShapeError> {
        if points.len() < 4 {
            return Err(ShapeError::TooFewPoints);
        }

        let handle = backend::convex_hull(points).ok_or(ShapeError::Degenerate)?;

        Ok(Self {
            kind: ShapeKind::ConvexHull,
            handle,
        })
    }

    pub fn trimesh(vertices: &[Vec3], indices: &[[u32; 3]]) -> Result<Self, ShapeError> {
        let handle = backend::trimesh(vertices, indices).map_err(ShapeError::TriMesh)?;

        Ok(Self {
            kind: ShapeKind::TriMesh,
            handle,
        })
    }

    pub fn kind(&self) -> ShapeKind {
        self.kind
    }

    pub fn is_convex(&self) -> bool {
        self.kind != ShapeKind::TriMesh
    }

    pub fn aabb(&self, pose: &Isometry) -> Aabb {
        backend::aabb(&self.handle, pose)
    }

    pub fn mass_properties(&self, density: f32) -> Option<MassProperties> {
        match self.kind {
            ShapeKind::TriMesh => None,
            _ => Some(backend::mass_properties(&self.handle, density)),
        }
    }

    pub(crate) fn handle(&self) -> &backend::Handle {
        &self.handle
    }
}

#[cfg(test)]
mod test {
    use std::f32::consts::PI;

    use super::*;

    #[test]
    fn box_mass_and_inertia() {
        let props = Shape3d::cuboid(2.0, 2.0, 2.0).mass_properties(1.0).unwrap();

        assert!((props.mass - 8.0).abs() < 1e-3);
        assert!((props.inertia.x_axis.x - 8.0 * 8.0 / 12.0).abs() < 1e-2);
    }

    #[test]
    fn sphere_mass() {
        let props = Shape3d::sphere(1.0).mass_properties(1.0).unwrap();

        assert!((props.mass - 4.0 / 3.0 * PI).abs() < 1e-3);
    }

    #[test]
    fn hull_of_a_cube_matches_the_box() {
        let points: Vec<Vec3> = (0..8)
            .map(|i| {
                Vec3::new(
                    if i & 1 == 0 { -0.5 } else { 0.5 },
                    if i & 2 == 0 { -0.5 } else { 0.5 },
                    if i & 4 == 0 { -0.5 } else { 0.5 },
                )
            })
            .collect();

        let props = Shape3d::convex_hull(&points)
            .unwrap()
            .mass_properties(1.0)
            .unwrap();

        assert!((props.mass - 1.0).abs() < 1e-2);
        assert!(props.centre_of_mass.length() < 1e-3);
    }

    // #[test]
    // fn hull_rejects_flat_input() {
    //     let flat = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::new(1.0, 1.0, 0.0)];
    //
    //     assert!(Shape3d::convex_hull(&flat).is_err());
    // }

    #[test]
    fn trimesh_has_no_volume() {
        let mesh = Shape3d::trimesh(&[Vec3::ZERO, Vec3::X, Vec3::Y], &[[0, 1, 2]]).unwrap();

        assert!(mesh.mass_properties(1.0).is_none());
    }
}
