use glam::{Mat3, Vec3};

use super::{BodyState, step::PhysicsConfig};
use crate::collision::collide;

const BETA: f32 = 0.2;
const SLOP: f32 = 0.005;
const RESTITUTION_THRESHOLD: f32 = 1.0;
const GROUND_SLOPE: f32 = 0.6;

struct PointConstraint {
    arm_a: Vec3,
    arm_b: Vec3,
    normal_mass: f32,
    tangent_mass: [f32; 2],
    min_normal_velocity: f32,
    normal_impulse: f32,
    tangent_impulse: [f32; 2],
}

struct Constraint {
    a: usize,
    b: usize,
    normal: Vec3,
    tangents: [Vec3; 2],
    friction: f32,
    inverse_inertia_a: Mat3,
    inverse_inertia_b: Mat3,
    points: Vec<PointConstraint>,
}

fn tangents(normal: Vec3) -> [Vec3; 2] {
    let helper = if normal.x.abs() < 0.9 {
        Vec3::X
    } else {
        Vec3::Y
    };
    let first = normal.cross(helper).normalize();
    let second = normal.cross(first);

    [first, second]
}

fn effective_mass(
    a: &BodyState,
    b: &BodyState,
    inertia_a: &Mat3,
    inertia_b: &Mat3,
    arm_a: Vec3,
    arm_b: Vec3,
    direction: Vec3,
) -> f32 {
    let angular = (*inertia_a * arm_a.cross(direction)).cross(arm_a)
        + (*inertia_b * arm_b.cross(direction)).cross(arm_b);

    let k = a.inverse_mass + b.inverse_mass + direction.dot(angular);

    if k > 1e-9 { 1.0 / k } else { 0.0 }
}

fn relative_velocity(a: &BodyState, b: &BodyState, arm_a: Vec3, arm_b: Vec3) -> Vec3 {
    (b.linear_velocity + b.angular_velocity.cross(arm_b))
        - (a.linear_velocity + a.angular_velocity.cross(arm_a))
}

fn apply_impulse(
    a: &mut BodyState,
    b: &mut BodyState,
    inertia_a: &Mat3,
    inertia_b: &Mat3,
    arm_a: Vec3,
    arm_b: Vec3,
    impulse: Vec3,
) {
    a.linear_velocity -= impulse * a.inverse_mass;
    a.angular_velocity -= *inertia_a * arm_a.cross(impulse);
    b.linear_velocity += impulse * b.inverse_mass;
    b.angular_velocity += *inertia_b * arm_b.cross(impulse);
}

fn pair_mut(states: &mut [BodyState], i: usize, j: usize) -> (&mut BodyState, &mut BodyState) {
    let (left, right) = states.split_at_mut(j);

    (&mut left[i], &mut right[0])
}

fn build_constraints(
    states: &[BodyState],
    pairs: &[(usize, usize)],
    config: &PhysicsConfig,
) -> Vec<Constraint> {
    let dt = config.fixed_dt;
    let mut constraints = Vec::new();

    for &(i, j) in pairs {
        let (a, b) = (&states[i], &states[j]);

        let speed = a.linear_velocity.length() + b.linear_velocity.length();
        let prediction = config.contact_margin + speed * dt;

        let manifolds = collide(&a.collider, &a.pose, &b.collider, &b.pose, prediction);

        if manifolds.is_empty() {
            continue;
        }

        let inertia_a = a.inverse_inertia_world();
        let inertia_b = b.inverse_inertia_world();
        let com_a = a.centre_of_mass();
        let com_b = b.centre_of_mass();

        let friction = (a.collider.material.friction * b.collider.material.friction).sqrt();
        let restitution = a
            .collider
            .material
            .restitution
            .max(b.collider.material.restitution);

        for manifold in manifolds {
            let tangents = tangents(manifold.normal);
            let mut points = Vec::with_capacity(manifold.points.len());

            for contact in &manifold.points {
                let arm_a = contact.point - com_a;
                let arm_b = contact.point - com_b;

                let normal_velocity = relative_velocity(a, b, arm_a, arm_b).dot(manifold.normal);
                let gap = -contact.depth;

                let mut min_normal_velocity = if gap > 0.0 {
                    -gap / dt
                } else {
                    BETA * (contact.depth - SLOP).max(0.0) / dt
                };

                if gap <= 0.0 && normal_velocity < -RESTITUTION_THRESHOLD {
                    min_normal_velocity = min_normal_velocity.max(-restitution * normal_velocity);
                }

                points.push(PointConstraint {
                    arm_a,
                    arm_b,
                    normal_mass: effective_mass(
                        a,
                        b,
                        &inertia_a,
                        &inertia_b,
                        arm_a,
                        arm_b,
                        manifold.normal,
                    ),
                    tangent_mass: [
                        effective_mass(a, b, &inertia_a, &inertia_b, arm_a, arm_b, tangents[0]),
                        effective_mass(a, b, &inertia_a, &inertia_b, arm_a, arm_b, tangents[1]),
                    ],
                    min_normal_velocity,
                    normal_impulse: 0.0,
                    tangent_impulse: [0.0; 2],
                });
            }

            constraints.push(Constraint {
                a: i,
                b: j,
                normal: manifold.normal,
                tangents,
                friction,
                inverse_inertia_a: inertia_a,
                inverse_inertia_b: inertia_b,
                points,
            });
        }
    }

    constraints
}

pub(crate) fn solve(states: &mut [BodyState], pairs: &[(usize, usize)], config: &PhysicsConfig) {
    let mut constraints = build_constraints(states, pairs, config);

    for _ in 0..config.solver_iterations {
        for constraint in constraints.iter_mut() {
            let (inertia_a, inertia_b) =
                (constraint.inverse_inertia_a, constraint.inverse_inertia_b);
            let (normal, tangents, friction) =
                (constraint.normal, constraint.tangents, constraint.friction);

            let (a, b) = pair_mut(states, constraint.a, constraint.b);

            for point in constraint.points.iter_mut() {
                for axis in 0..2 {
                    let velocity =
                        relative_velocity(a, b, point.arm_a, point.arm_b).dot(tangents[axis]);
                    let lambda = -velocity * point.tangent_mass[axis];
                    let limit = friction * point.normal_impulse;
                    let next = (point.tangent_impulse[axis] + lambda).clamp(-limit, limit);
                    let delta = next - point.tangent_impulse[axis];

                    point.tangent_impulse[axis] = next;

                    apply_impulse(
                        a,
                        b,
                        &inertia_a,
                        &inertia_b,
                        point.arm_a,
                        point.arm_b,
                        tangents[axis] * delta,
                    );
                }
            }

            for point in constraint.points.iter_mut() {
                let velocity = relative_velocity(a, b, point.arm_a, point.arm_b).dot(normal);
                let lambda = (point.min_normal_velocity - velocity) * point.normal_mass;
                let next = (point.normal_impulse + lambda).max(0.0);
                let delta = next - point.normal_impulse;

                point.normal_impulse = next;

                apply_impulse(
                    a,
                    b,
                    &inertia_a,
                    &inertia_b,
                    point.arm_a,
                    point.arm_b,
                    normal * delta,
                );
            }
        }
    }

    for constraint in &constraints {
        if !constraint
            .points
            .iter()
            .any(|point| point.normal_impulse > 0.0)
        {
            continue;
        }

        let up = constraint.normal.dot(Vec3::Y);

        if up > GROUND_SLOPE {
            states[constraint.b].grounded = true;
        }

        if -up > GROUND_SLOPE {
            states[constraint.a].grounded = true;
        }
    }
}
