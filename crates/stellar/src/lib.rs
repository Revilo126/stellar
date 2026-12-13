//! Stellar engine

pub(crate) mod default;

pub mod prelude {
    pub use crate::default::DefaultPlugins; // DOESNT WORK YET

    pub use stellar_app::prelude::*;
    pub use stellar_assets::prelude::*;
    pub use stellar_derive::ScheduleLabel;
    pub use stellar_gpu::prelude::*;
    pub use stellar_image::*;
    pub use stellar_input::prelude::*;
    pub use stellar_log::prelude::*;
    pub use stellar_math::prelude::*;
    pub use stellar_render_3d::prelude::*;
    pub use stellar_window::prelude::*;

    pub use fent_ecs::prelude::*;
}

#[cfg(test)]
mod test {
    use std::{collections::HashSet, time::Instant};

    use crate::prelude::*;

    #[test]
    fn draw_mesh_test() {
        #[derive(Resource)]
        struct Scene {
            cube: AssetHandler<Mesh>,
            material: MaterialHandle,
            start: Instant,
        }

        #[derive(Component)]
        struct FlyCamera {
            speed: f32,
            sensitivity: f32,
            yaw: f32,
            pitch: f32,
            keys: HashSet<KeyCode>,
            last_update: Option<Instant>,
        }

        fn checkerboard() -> Vec<u8> {
            let mut pixels = Vec::with_capacity(8 * 8 * 4);

            for y in 0..8 {
                for x in 0..8 {
                    let value = if (x + y) % 2 == 0 { 255 } else { 90 };
                    pixels.extend_from_slice(&[value, value, value, 255]);
                }
            }

            pixels
        }

        fn spawn_scene(mut cmd: Commands) {
            cmd.spawn((
                Camera3d {
                    target: WindowTarget::All,
                    ..Default::default()
                },
                FlyCamera {
                    speed: 4.0,
                    sensitivity: 0.002,
                    yaw: 0.0,
                    pitch: -0.36,
                    keys: HashSet::new(),
                    last_update: None,
                },
                Transform::from_position(Vec3::new(0.0, 0.0, 4.0)),
            ));

            cmd.spawn((
                DirectionalLight::default(),
                Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, 0.5, 0.0)),
            ));
        }

        fn fly_camera(
            mut key_events: MessageReader<KeyEvent>,
            mut mouse_events: MessageReader<MouseEvent>,
            mut key_changes: Local<Vec<(KeyCode, bool)>>,
            mut cameras: Query<(&mut FlyCamera, &mut Transform)>,
        ) {
            key_changes.clear();
            let mut look_delta = Vec2::ZERO;

            for event in key_events.read() {
                match event {
                    KeyEvent::KeyDown {
                        key_code: Some(k), ..
                    } => key_changes.push((*k, true)),
                    KeyEvent::KeyUp {
                        key_code: Some(k), ..
                    } => key_changes.push((*k, false)),
                    _ => {}
                }
            }

            for event in mouse_events.read() {
                if let MouseEvent::MouseMotion { delta, .. } = event {
                    look_delta += *delta
                }
            }

            let now = Instant::now();
            let max_pitch = 89f32.to_radians();

            for (fly, transform) in cameras.iter_mut() {
                for &(key, down) in key_changes.iter() {
                    if down {
                        fly.keys.insert(key);
                    } else {
                        fly.keys.remove(&key);
                    }
                }

                let dt = fly
                    .last_update
                    .map_or(0.0, |t| (now - t).as_secs_f32().min(0.1));
                fly.last_update = Some(now);

                if look_delta != Vec2::ZERO {
                    let sens = fly.sensitivity;
                    fly.yaw -= look_delta.x * sens;
                    fly.pitch = (fly.pitch - look_delta.y * sens).clamp(-max_pitch, max_pitch);
                    transform.rotation = Quat::from_euler(EulerRot::YXZ, fly.yaw, fly.pitch, 0.0);
                }

                if fly.keys.is_empty() || dt <= 0.0 {
                    continue;
                }

                let rot = transform.rotation;
                let mut direction = Vec3::ZERO;
                if fly.keys.contains(&KeyCode::KeyW) {
                    direction += rot * Vec3::NEG_Z;
                }
                if fly.keys.contains(&KeyCode::KeyS) {
                    direction -= rot * Vec3::NEG_Z;
                }
                if fly.keys.contains(&KeyCode::KeyD) {
                    direction += rot * Vec3::X;
                }
                if fly.keys.contains(&KeyCode::KeyA) {
                    direction -= rot * Vec3::X;
                }
                if fly.keys.contains(&KeyCode::Space) {
                    direction += Vec3::Y;
                }
                if fly.keys.contains(&KeyCode::ShiftLeft) {
                    direction -= Vec3::Y;
                }

                let direction = direction.normalize_or_zero();
                if direction == Vec3::ZERO {
                    continue;
                }

                let boost = if fly.keys.contains(&KeyCode::ControlLeft) {
                    4.0
                } else {
                    1.0
                };
                transform.position += direction * (fly.speed * boost * dt);
            }
        }

        fn mouse_lock(
            mut mouse_events: MessageReader<MouseEvent>,
            mut windows: Query<&mut Window, With<PrimaryWindow>>,
        ) {
            let window = windows.iter_mut().next().expect("window not initialised");

            for event in mouse_events.read() {
                if let MouseEvent::ButtonDown { window: _, button } = event {
                    match button {
                        MouseButton::Left => window.set_cursor_mode(CursorMode::Disabled),
                        MouseButton::Right => window.set_cursor_mode(CursorMode::Normal),
                        _ => {}
                    }
                }
            }
        }

        fn draw_cube(
            mut ctx: RenderContext,
            mut cmd: Commands,
            scene: Option<Res<Scene>>,
            materials: Option<ResMut<Materials>>,
            mut meshes: ResMut<Assets<Mesh>>,
        ) {
            let Some(scene) = scene else {
                let (Some(gpu), Some(mut materials)) = (ctx.gpu(), materials) else {
                    return;
                };

                let texture = gpu
                    .upload_texture(
                        &TextureDesc {
                            label: "checkerboard",
                            size: [8, 8],
                            ..Default::default()
                        },
                        &checkerboard(),
                    )
                    .expect("failed to upload the checkerboard");

                let cube = meshes.add(Mesh::upload(gpu, &MeshData::cube()));
                let material = materials.create(gpu, Colour::hex(0xe8742a), Some(&texture));

                cmd.insert_resource(Scene {
                    cube,
                    material,
                    start: Instant::now(),
                });
                return;
            };

            let t = scene.start.elapsed().as_secs_f32();

            ctx.draw_mesh(
                &scene.cube,
                scene.material,
                Transform {
                    rotation: Quat::from_rotation_y(t) * Quat::from_rotation_x(t * 0.5),
                    ..Default::default()
                },
            );
        }

        fn update_title(mut window: Query<&mut Window, With<PrimaryWindow>>, time: Res<Time>) {
            window.iter_mut().for_each(|win| {
                win.set_title(format!(
                    "Steller Window (FPS: {})",
                    time.fps().round() as u32
                ));
            });
        }

        App::default()
            .add_plugin(BasePlugin)
            .add_plugin(LogPlugin::info())
            .add_plugin(AssetPlugin::default())
            .add_plugin(WindowPlugin::default())
            .add_plugin(GpuPlugin)
            .add_plugin(Render3dPlugin::default())
            .add_system(First, update_title)
            .add_system(Startup, spawn_scene)
            .add_system(First, fly_camera)
            .add_system(First, mouse_lock)
            .add_system(Render, draw_cube)
            .run();
    }
}
