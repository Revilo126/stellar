//! Stellar engine

pub(crate) mod default;

pub mod prelude {
    pub use crate::default::DefaultPlugins;

    pub use stellar_app::prelude::*;
    pub use stellar_assets::prelude::*;
    pub use stellar_derive::ScheduleLabel;
    pub use stellar_gpu::prelude::*;
    pub use stellar_image::*;
    pub use stellar_input::prelude::*;
    pub use stellar_log::prelude::*;
    pub use stellar_math::prelude::*;
    pub use stellar_physics::prelude::*;
    pub use stellar_render_3d::prelude::*;
    pub use stellar_window::prelude::*;

    pub use fent_ecs::prelude::*;
}

#[cfg(test)]
mod test {
    use std::collections::HashSet;

    use crate::prelude::*;

    fn debug_cubemap() -> CubemapFaces {
        const COLOURS: [[u8; 3]; 6] = [
            [255, 0, 0],
            [110, 0, 0],
            [0, 255, 0],
            [0, 110, 0],
            [0, 0, 255],
            [0, 0, 110],
        ];

        CubemapFaces(COLOURS.map(|[r, g, b]| {
            let pixels = [r, g, b, 255].repeat(64 * 64);
            Image::from_raw([64, 64], pixels)
        }))
    }

    fn update_title(mut window: Query<&mut Window, With<PrimaryWindow>>, time: Res<Time>) {
        window.iter_mut().for_each(|win| {
            win.set_title(format!(
                "Steller Window (FPS: {})",
                time.fps().round() as u32
            ));
        });
    }

    #[test]
    fn walker_test() {
        const WALK_SPEED: f32 = 5.0;
        const SPRINT: f32 = 1.8;
        const JUMP_SPEED: f32 = 5.5;
        const GROUND_ACCEL: f32 = 60.0;
        const AIR_ACCEL: f32 = 12.0;
        const SENSITIVITY: f32 = 0.002;
        const MAX_PITCH: f32 = 89.0 * std::f32::consts::PI / 180.0;
        const EYE_HEIGHT: f32 = 0.7;

        #[derive(Component)]
        struct Player {
            yaw: f32,
            pitch: f32,
        }

        #[derive(Component)]
        struct PlayerCamera;

        fn spawn_scene(
            mut cmd: Commands,
            mut cubemaps: ResMut<Assets<Cubemap>>,
            mut meshes: ResMut<Assets<Mesh>>,
            mut materials: ResMut<Assets<Material>>,
        ) {
            let cube = meshes.add_source(MeshData::cube());
            let plane = meshes.add_source(MeshData::plane(60.0));

            let grey = materials.add_source(MaterialSource {
                base_color: Colour::hex(0x8a8f98),
                texture: None,
                roughness: 0.9,
                reflectivity: 0.0,
            });
            let orange = materials.add_source(MaterialSource {
                base_color: Colour::hex(0xe8742a),
                texture: None,
                roughness: 0.5,
                reflectivity: 0.2,
            });

            cmd.spawn((
                Player {
                    yaw: 0.0,
                    pitch: 0.0,
                },
                Transform::from_position(Vec3::new(0.0, 2.0, 6.0)),
                RigidBody::dynamic().with_mass(70.0).with_locked_rotation(),
                Collider::new(Shape3d::capsule(0.55, 0.35)).with_material(PhysicsMaterial {
                    friction: 0.0,
                    restitution: 0.0,
                }),
            ));

            cmd.spawn((
                PlayerCamera,
                Camera3d::default(),
                Skybox {
                    cubemap: cubemaps.add_source(debug_cubemap()),
                    is_active: true,
                },
                Transform::from_position(Vec3::new(0.0, 2.7, 6.0)),
            ));

            cmd.spawn((
                DirectionalLight::default(),
                Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, 0.5, 0.0)),
            ));

            cmd.spawn((
                Mesh3d(plane),
                MeshMaterial3d(grey.clone()),
                Transform::from_position(Vec3::ZERO),
                RigidBody::fixed(),
                Collider::new(Shape3d::cuboid(60.0, 1.0, 60.0))
                    .with_offset(Isometry::from_position(Vec3::new(0.0, -0.5, 0.0)))
                    .with_material(PhysicsMaterial {
                        friction: 0.8,
                        restitution: 0.0,
                    }),
            ));

            cmd.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(grey),
                Transform {
                    position: Vec3::new(0.0, 0.5, -4.0),
                    scale: Vec3::new(4.0, 1.0, 4.0),
                    ..Default::default()
                },
                RigidBody::fixed(),
                Collider::new(Shape3d::cuboid(4.0, 1.0, 4.0)),
            ));

            for i in 0..5 {
                cmd.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(orange.clone()),
                    Transform::from_position(Vec3::new(
                        -3.0 + i as f32 * 1.5,
                        0.5 + i as f32 * 1.2,
                        2.0,
                    )),
                    RigidBody::dynamic(),
                    Collider::new(Shape3d::cuboid(1.0, 1.0, 1.0)).with_material(PhysicsMaterial {
                        friction: 0.6,
                        restitution: 0.1,
                    }),
                ));
            }
        }

        fn player_controller(
            time: Res<Time>,
            mut key_events: MessageReader<KeyEvent>,
            mut mouse_events: MessageReader<MouseEvent>,
            mut held: Local<HashSet<KeyCode>>,
            mut captured: Local<bool>,
            mut windows: Query<&mut Window, With<PrimaryWindow>>,
            mut players: Query<(&mut Player, &mut RigidBody, &mut Transform)>,
        ) {
            let Some(window) = windows.iter_mut().next() else {
                return;
            };

            let mut jump = false;

            for event in key_events.read() {
                match event {
                    KeyEvent::KeyDown {
                        key_code: Some(KeyCode::Escape),
                        ..
                    } => {
                        *captured = false;
                        window.set_cursor_mode(CursorMode::Normal);
                    }
                    KeyEvent::KeyDown {
                        key_code: Some(KeyCode::Space),
                        repeat: false,
                        ..
                    } => {
                        jump = true;
                    }
                    KeyEvent::KeyDown {
                        key_code: Some(key),
                        ..
                    } => {
                        held.insert(*key);
                    }
                    KeyEvent::KeyUp {
                        key_code: Some(key),
                        ..
                    } => {
                        held.remove(key);
                    }
                    _ => {}
                }
            }

            let mut look = Vec2::ZERO;

            for event in mouse_events.read() {
                match event {
                    MouseEvent::ButtonDown {
                        button: MouseButton::Left,
                        ..
                    } => {
                        *captured = true;
                        window.set_cursor_mode(CursorMode::Disabled);
                    }
                    MouseEvent::MouseMotion { delta, .. } if *captured => look += *delta,
                    _ => {}
                }
            }

            let axis = |plus: KeyCode, minus: KeyCode| {
                held.contains(&plus) as i32 as f32 - held.contains(&minus) as i32 as f32
            };
            let input = Vec2::new(
                axis(KeyCode::KeyD, KeyCode::KeyA),
                axis(KeyCode::KeyW, KeyCode::KeyS),
            );
            let sprint = if held.contains(&KeyCode::ShiftLeft) {
                SPRINT
            } else {
                1.0
            };
            let dt = time.delta_secs();

            for (player, body, transform) in players.iter_mut() {
                player.yaw -= look.x * SENSITIVITY;
                player.pitch = (player.pitch - look.y * SENSITIVITY).clamp(-MAX_PITCH, MAX_PITCH);

                let yaw = Quat::from_rotation_y(player.yaw);
                transform.rotation = yaw;

                let wish = (yaw * Vec3::new(input.x, 0.0, -input.y)).normalize_or_zero()
                    * (WALK_SPEED * sprint);

                let current = Vec3::new(body.linear_velocity.x, 0.0, body.linear_velocity.z);
                let accel = if body.grounded {
                    GROUND_ACCEL
                } else {
                    AIR_ACCEL
                };

                let mut change = wish - current;
                let limit = accel * dt;

                if change.length() > limit {
                    change = change.normalize() * limit;
                }

                body.linear_velocity.x += change.x;
                body.linear_velocity.z += change.z;

                if jump && body.grounded {
                    body.linear_velocity.y = JUMP_SPEED;
                }
            }
        }

        fn follow_player(
            players: Query<(Entity, &Player)>,
            cameras: Query<Entity, With<PlayerCamera>>,
            mut transforms: Query<&mut Transform>,
        ) {
            let Some((player_entity, player)) = players.iter().next() else {
                return;
            };

            let (yaw, pitch) = (player.yaw, player.pitch);

            let Some(position) = transforms.get_mut(player_entity).map(|t| t.position) else {
                return;
            };

            for camera in cameras.iter() {
                let Some(transform) = transforms.get_mut(camera) else {
                    continue;
                };

                transform.position = position + Vec3::Y * EYE_HEIGHT;
                transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
            }
        }

        App::default()
            .add_plugins(DefaultPlugins)
            .add_system(Startup, spawn_scene)
            .add_system(First, update_title)
            .add_system(First, player_controller)
            .add_system(Update, follow_player)
            .run();
    }
}
