//! Stellar engine

pub mod prelude {
    pub use stellar_app::prelude::*;
    pub use stellar_derive::ScheduleLabel;
    pub use stellar_gpu::prelude::*;
    pub use stellar_input::prelude::*;
    pub use stellar_log::prelude::*;
    pub use stellar_math::prelude::*;
    pub use stellar_render_3d::prelude::*;
    pub use stellar_window::prelude::*;

    pub use fent_ecs::prelude::*;
}

#[cfg(test)]
mod test {
    use std::time::Instant;

    use glam::EulerRot;

    use crate::prelude::*;

    #[derive(Component)]
    struct Spin;

    #[derive(Resource)]
    struct SceneState {
        start: Instant,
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

    fn setup_scene(
        mut cmd: Commands,
        gpu: Option<Res<Gpu>>,
        materials: Option<ResMut<Materials>>,
        meshes: Option<ResMut<Meshes>>,
        scene: Option<Res<SceneState>>,
    ) {
        if scene.is_some() {
            return;
        }

        let (Some(gpu), Some(mut materials), Some(mut meshes)) = (gpu, materials, meshes) else {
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

        let cube = meshes.add(Mesh::upload(&gpu, &MeshData::cube()));
        let material = materials.create(&gpu, Colour::hex(0xe8742a), Some(&texture));

        cmd.spawn((Transform::default(), cube, material, Spin));

        cmd.spawn((
            Camera3d {
                target: WindowTarget::All,
                ..Default::default()
            },
            Transform {
                position: Vec3::new(0.0, 1.5, 4.0),
                rotation: Quat::from_rotation_x(-0.36),
                ..Default::default()
            },
        ));

        cmd.spawn((
            DirectionalLight::default(),
            Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, 0.5, 0.0)),
        ));

        cmd.insert_resource(SceneState {
            start: Instant::now(),
        });
    }

    fn spin(scene: Option<Res<SceneState>>, mut q: Query<&mut Transform, With<Spin>>) {
        let Some(scene) = scene else { return };
        let t = scene.start.elapsed().as_secs_f32();

        for transform in q.iter_mut() {
            transform.rotation = Quat::from_rotation_y(t) * Quat::from_rotation_x(t * 0.5);
        }
    }

    #[test]
    fn cube() {
        App::default()
            .add_plugin(BasePlugin)
            .add_plugin(LogPlugin::debug())
            .add_plugin(WindowPlugin::default())
            .add_plugin(GpuPlugin)
            .add_plugin(Render3DPlugin)
            .add_system(First, setup_scene)
            .add_system(First, spin)
            .run();
    }
}
