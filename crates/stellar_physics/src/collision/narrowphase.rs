use super::{Collider, backend, contact::Manifold};
use crate::geometry::Isometry;

pub fn collide(
    a: &Collider,
    body_a: &Isometry,
    b: &Collider,
    body_b: &Isometry,
    prediction: f32,
) -> Vec<Manifold> {
    if a.sensor || b.sensor || !a.layers.interacts_with(&b.layers) {
        return Vec::new();
    }

    backend::manifolds(
        a.shape.handle(),
        &a.world_pose(body_a),
        b.shape.handle(),
        &b.world_pose(body_b),
        prediction,
    )
}

#[cfg(test)]
mod test {
    use glam::Vec3;

    use super::*;
    use crate::collision::Shape3d;

    #[test]
    fn box_resting_in_a_floor_reports_an_upward_normal() {
        let floor = Collider::new(Shape3d::cuboid(20.0, 1.0, 20.0));
        let cube = Collider::new(Shape3d::cuboid(1.0, 1.0, 1.0));

        let manifolds = collide(
            &floor,
            &Isometry::from_position(Vec3::new(0.0, -0.5, 0.0)),
            &cube,
            &Isometry::from_position(Vec3::new(0.0, 0.45, 0.0)),
            0.02,
        );

        assert!(!manifolds.is_empty());
        assert!(manifolds[0].normal.y > 0.99);

        let deepest = manifolds[0]
            .points
            .iter()
            .map(|p| p.depth)
            .fold(f32::MIN, f32::max);

        assert!(deepest > 0.04);
    }

    #[test]
    fn distant_boxes_produce_nothing() {
        let a = Collider::new(Shape3d::cuboid(1.0, 1.0, 1.0));
        let b = Collider::new(Shape3d::cuboid(1.0, 1.0, 1.0));

        let manifolds = collide(
            &a,
            &Isometry::IDENTITY,
            &b,
            &Isometry::from_position(Vec3::new(10.0, 0.0, 0.0)),
            0.02,
        );

        assert!(manifolds.is_empty());
    }
}
