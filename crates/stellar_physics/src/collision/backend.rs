use glam::{Mat3, Quat, Vec3};
use parry3d::{
    math::{Pose, Rot3, Vector},
    query::{ContactManifold, DefaultQueryDispatcher, PersistentQueryDispatcher},
    shape::SharedShape,
};

use super::{
    contact::{ContactPoint, Manifold},
    material::MassProperties,
};
use crate::geometry::{Aabb, Isometry};

pub(crate) type Handle = SharedShape;

fn vector(v: Vec3) -> Vector {
    Vector::new(v.x, v.y, v.z)
}

fn vec3(v: Vector) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}

fn pose(iso: &Isometry) -> Pose {
    Pose::from_parts(
        vector(iso.position),
        Rot3::from_xyzw(
            iso.rotation.x,
            iso.rotation.y,
            iso.rotation.z,
            iso.rotation.w,
        ),
    )
}

pub(crate) fn ball(radius: f32) -> Handle {
    SharedShape::ball(radius)
}

pub(crate) fn cuboid(half_extents: Vec3) -> Handle {
    SharedShape::cuboid(half_extents.x, half_extents.y, half_extents.z)
}

pub(crate) fn capsule(half_height: f32, radius: f32) -> Handle {
    SharedShape::capsule_y(half_height, radius)
}

pub(crate) fn cylinder(half_height: f32, radius: f32) -> Handle {
    SharedShape::cylinder(half_height, radius)
}

pub(crate) fn convex_hull(points: &[Vec3]) -> Option<Handle> {
    let points: Vec<Vector> = points.iter().map(|p| vector(*p)).collect();

    SharedShape::convex_hull(&points)
}

pub(crate) fn trimesh(vertices: &[Vec3], indices: &[[u32; 3]]) -> Result<Handle, String> {
    let vertices: Vec<Vector> = vertices.iter().map(|v| vector(*v)).collect();

    SharedShape::trimesh(vertices, indices.to_vec()).map_err(|error| format!("{error:?}"))
}

pub(crate) fn aabb(shape: &Handle, iso: &Isometry) -> Aabb {
    let bounds = shape.compute_aabb(&pose(iso));

    Aabb::new(vec3(bounds.mins), vec3(bounds.maxs))
}

pub(crate) fn mass_properties(shape: &Handle, density: f32) -> MassProperties {
    let props = shape.mass_properties(density);

    let frame = props.principal_inertia_local_frame;
    let frame = Mat3::from_quat(Quat::from_xyzw(frame.x, frame.y, frame.z, frame.w));
    let principal = vec3(props.principal_inertia());

    MassProperties {
        mass: props.mass(),
        centre_of_mass: vec3(props.local_com),
        inertia: frame * Mat3::from_diagonal(principal) * frame.transpose(),
    }
}

pub(crate) fn manifolds(
    a: &Handle,
    iso_a: &Isometry,
    b: &Handle,
    iso_b: &Isometry,
    prediction: f32,
) -> Vec<Manifold> {
    let pose_a = pose(iso_a);
    let pose_b = pose(iso_b);
    let pose_ab = pose_a.inverse() * pose_b;

    let mut found: Vec<ContactManifold<(), ()>> = Vec::new();
    let mut workspace = None;

    let result = DefaultQueryDispatcher.contact_manifolds(
        &pose_ab,
        &**a,
        &**b,
        prediction,
        &mut found,
        &mut workspace,
    );

    if result.is_err() {
        return Vec::new();
    }

    found
        .into_iter()
        .filter_map(|manifold| {
            if manifold.points.is_empty() {
                return None;
            }

            let normal = iso_a.rotate(vec3(manifold.local_n1)).normalize_or_zero();

            let points = manifold
                .points
                .iter()
                .map(|contact| {
                    let on_a = iso_a.transform_point(vec3(contact.local_p1));
                    let on_b = iso_b.transform_point(vec3(contact.local_p2));

                    ContactPoint {
                        point: (on_a + on_b) * 0.5,
                        depth: -contact.dist,
                    }
                })
                .collect();

            Some(Manifold { normal, points })
        })
        .collect()
}
