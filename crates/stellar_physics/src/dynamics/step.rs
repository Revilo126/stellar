use fent_ecs::prelude::*;
use glam::{Quat, Vec3};
use stellar_app::prelude::*;
use stellar_math::prelude::Transform3d;

use super::{BodyKind, BodyState, RigidBody, solver::solve};
use crate::collision::{BroadphaseEntry, Collider, find_pairs};

#[derive(Resource, Clone, Copy)]
pub struct Gravity(pub Vec3);

#[derive(Resource, Clone, Copy)]
pub struct PhysicsConfig {
    pub fixed_dt: f32,
    pub max_steps_per_frame: u32,
    pub solver_iterations: u32,
    pub contact_margin: f32,
}

pub(crate) fn physics_step(
    time: Res<Time>,
    gravity: Res<Gravity>,
    config: Res<PhysicsConfig>,
    mut accumulator: Local<f32>,
    mut bodies: Query<(&mut RigidBody, &Collider, &mut Transform3d)>,
) {
    for (body, collider, _) in bodies.iter_mut() {
        if body.mass_dirty {
            body.refresh_mass(collider);
        }
    }

    *accumulator += time.delta_secs();

    let mut states: Vec<BodyState> = Vec::new();
    let mut steps = 0;

    while *accumulator >= config.fixed_dt && steps < config.max_steps_per_frame {
        if steps == 0 {
            states = bodies
                .iter_mut()
                .map(|(body, collider, transform)| BodyState::new(body, collider, transform))
                .collect();
        }

        step(&mut states, gravity.0, &config);

        *accumulator -= config.fixed_dt;
        steps += 1;
    }

    if steps == config.max_steps_per_frame {
        *accumulator = 0.0;
    }

    if steps > 0 {
        for ((body, _, transform), state) in bodies.iter_mut().zip(states.iter()) {
            state.write_back(body, transform);
        }
    }
}

pub(crate) fn step(states: &mut [BodyState], gravity: Vec3, config: &PhysicsConfig) {
    let dt = config.fixed_dt;

    for state in states.iter_mut() {
        state.grounded = false;
        integrate_velocity(state, gravity, dt);
    }

    let entries: Vec<BroadphaseEntry> = states
        .iter()
        .map(|state| {
            let reach = config.contact_margin + state.linear_velocity.length() * dt;

            BroadphaseEntry {
                bounds: state.collider.aabb(&state.pose).expanded(reach),
                layers: state.collider.layers,
                movable: state.kind != BodyKind::Static,
            }
        })
        .collect();

    let pairs = find_pairs(&entries);

    solve(states, &pairs, config);

    for state in states.iter_mut() {
        integrate_position(state, dt);
    }
}

pub(crate) fn integrate_velocity(state: &mut BodyState, gravity: Vec3, dt: f32) {
    if state.kind != BodyKind::Dynamic || state.inverse_mass == 0.0 {
        return;
    }

    state.linear_velocity += gravity * dt;
    state.linear_velocity *= 1.0 / (1.0 + dt * state.linear_damping);
    state.angular_velocity *= 1.0 / (1.0 + dt * state.angular_damping);
}

pub(crate) fn integrate_position(state: &mut BodyState, dt: f32) {
    if state.kind == BodyKind::Static {
        return;
    }

    let com = state.centre_of_mass() + state.linear_velocity * dt;

    let w = state.angular_velocity;
    let spin = Quat::from_xyzw(w.x, w.y, w.z, 0.0) * state.pose.rotation;
    state.pose.rotation = (state.pose.rotation + spin * (0.5 * dt)).normalize();

    state.pose.position = com - state.pose.rotation * state.local_com;
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::collision::Shape3d;

    fn config() -> PhysicsConfig {
        PhysicsConfig {
            fixed_dt: 1.0 / 60.0,
            max_steps_per_frame: 8,
            solver_iterations: 10,
            contact_margin: 0.02,
        }
    }

    fn state(body: &mut RigidBody, collider: &Collider, position: Vec3) -> BodyState {
        body.refresh_mass(collider);

        BodyState::new(body, collider, &Transform3d::from_position(position))
    }

    #[test]
    fn falling_body_follows_gravity() {
        let collider = Collider::new(Shape3d::cuboid(1.0, 1.0, 1.0));
        let mut body = RigidBody::dynamic();
        let mut state = state(&mut body, &collider, Vec3::ZERO);

        for _ in 0..60 {
            integrate_velocity(&mut state, Vec3::new(0.0, -9.81, 0.0), 1.0 / 60.0);
            integrate_position(&mut state, 1.0 / 60.0);
        }

        assert!((state.pose.position.y + 4.905).abs() < 0.1);
    }

    #[test]
    fn static_bodies_do_not_move() {
        let collider = Collider::new(Shape3d::cuboid(1.0, 1.0, 1.0));
        let mut body = RigidBody::fixed();
        let mut state = state(&mut body, &collider, Vec3::ZERO);

        integrate_velocity(&mut state, Vec3::new(0.0, -9.81, 0.0), 1.0);
        integrate_position(&mut state, 1.0);

        assert_eq!(state.pose.position, Vec3::ZERO);
    }

    #[test]
    fn spinning_body_keeps_a_unit_rotation() {
        let collider = Collider::new(Shape3d::cuboid(1.0, 1.0, 1.0));
        let mut body = RigidBody::dynamic().with_angular_velocity(Vec3::new(1.0, 2.0, 3.0));
        let mut state = state(&mut body, &collider, Vec3::ZERO);

        for _ in 0..600 {
            integrate_position(&mut state, 1.0 / 60.0);
        }

        assert!((state.pose.rotation.length() - 1.0).abs() < 1e-4);
    }

    #[test]
    fn cube_comes_to_rest_on_a_floor() {
        let floor_collider = Collider::new(Shape3d::cuboid(20.0, 1.0, 20.0));
        let cube_collider = Collider::new(Shape3d::cuboid(1.0, 1.0, 1.0));

        let mut floor_body = RigidBody::fixed();
        let mut cube_body = RigidBody::dynamic();

        let mut states = vec![
            state(&mut floor_body, &floor_collider, Vec3::new(0.0, -0.5, 0.0)),
            state(&mut cube_body, &cube_collider, Vec3::new(0.0, 3.0, 0.0)),
        ];

        for _ in 0..300 {
            step(&mut states, Vec3::new(0.0, -9.81, 0.0), &config());
        }

        let cube = &states[1];

        assert!((cube.pose.position.y - 0.5).abs() < 0.05);
        assert!(cube.linear_velocity.length() < 0.2);
    }

    #[test]
    fn capsule_stands_and_reports_grounded() {
        let floor_collider = Collider::new(Shape3d::cuboid(20.0, 1.0, 20.0));
        let capsule_collider = Collider::new(Shape3d::capsule(0.55, 0.35));

        let mut floor_body = RigidBody::fixed();
        let mut capsule_body = RigidBody::dynamic().with_locked_rotation();

        let mut states = vec![
            state(&mut floor_body, &floor_collider, Vec3::new(0.0, -0.5, 0.0)),
            state(
                &mut capsule_body,
                &capsule_collider,
                Vec3::new(0.0, 3.0, 0.0),
            ),
        ];

        for _ in 0..300 {
            step(&mut states, Vec3::new(0.0, -9.81, 0.0), &config());
        }

        let capsule = &states[1];

        assert!(capsule.grounded);
        assert!((capsule.pose.position.y - 0.9).abs() < 0.05);
        assert!(capsule.angular_velocity.length() < 1e-3);
    }
}
