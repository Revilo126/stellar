use std::f32::consts::PI;

use bytemuck::{Pod, Zeroable};
use fent_ecs::prelude::*;
use glam::Vec3;
use stellar_gpu::prelude::*;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct MeshVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

pub struct MeshData {
    pub vertices: Vec<MeshVertex>,
    pub indices: Vec<u32>,
}

impl MeshData {
    pub fn cube() -> Self {
        const FACES: [(Vec3, Vec3, Vec3); 6] = [
            (Vec3::X, Vec3::Y, Vec3::Z),
            (Vec3::NEG_X, Vec3::Z, Vec3::Y),
            (Vec3::Y, Vec3::Z, Vec3::X),
            (Vec3::NEG_Y, Vec3::X, Vec3::Z),
            (Vec3::Z, Vec3::X, Vec3::Y),
            (Vec3::NEG_Z, Vec3::Y, Vec3::X),
        ];

        let mut vertices = Vec::with_capacity(24);
        let mut indices = Vec::with_capacity(36);

        for (normal, u, v) in FACES {
            let base = vertices.len() as u32;
            let center = normal * 0.5;

            let corners = [
                (-0.5, -0.5, [0.0, 1.0]),
                (0.5, -0.5, [1.0, 1.0]),
                (0.5, 0.5, [1.0, 0.0]),
                (-0.5, 0.5, [0.0, 0.0]),
            ];

            for (du, dv, uv) in corners {
                let position = center + u * du + v * dv;
                vertices.push(MeshVertex {
                    position: position.to_array(),
                    normal: normal.to_array(),
                    uv,
                });
            }

            indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }

        Self { vertices, indices }
    }

    pub fn uv_sphere(segments: u32, rings: u32) -> Self {
        let segments = segments.max(3);
        let rings = rings.max(2);

        let mut vertices = Vec::with_capacity(((segments + 1) * (rings + 1)) as usize);
        let mut indices = Vec::with_capacity((segments * rings * 6) as usize);

        for ring in 0..=rings {
            let phi = PI * ring as f32 / rings as f32;
            let (sin_phi, cos_phi) = phi.sin_cos();

            for segment in 0..=segments {
                let theta = 2.0 * PI * segment as f32 / segments as f32;
                let (sin_theta, cos_theta) = theta.sin_cos();

                let normal = Vec3::new(sin_phi * cos_theta, cos_phi, sin_phi * sin_theta);

                vertices.push(MeshVertex {
                    position: (normal * 0.5).to_array(),
                    normal: normal.to_array(),
                    uv: [segment as f32 / segments as f32, ring as f32 / rings as f32],
                });
            }
        }

        let stride = segments + 1;
        for ring in 0..rings {
            for segment in 0..segments {
                let a = ring * stride + segment;
                let b = a + stride;

                indices.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
            }
        }

        Self { vertices, indices }
    }

    pub fn plane(size: f32) -> Self {
        let h = size * 0.5;
        let normal = [0.0, 1.0, 0.0];

        let vertices = vec![
            MeshVertex {
                position: [-h, 0.0, h],
                normal,
                uv: [0.0, 1.0],
            },
            MeshVertex {
                position: [h, 0.0, h],
                normal,
                uv: [1.0, 1.0],
            },
            MeshVertex {
                position: [h, 0.0, -h],
                normal,
                uv: [1.0, 0.0],
            },
            MeshVertex {
                position: [-h, 0.0, -h],
                normal,
                uv: [0.0, 0.0],
            },
        ];

        Self {
            vertices,
            indices: vec![0, 1, 2, 0, 2, 3],
        }
    }
}

pub struct Mesh {
    pub vertices: VertexBuffer<MeshVertex>,
    pub indices: IndexBuffer,
}

impl Mesh {
    pub fn upload(gpu: &Gpu, data: &MeshData) -> Self {
        Self {
            vertices: gpu.create_vertex_buffer("mesh vertices", &data.vertices),
            indices: gpu.create_index_buffer_u32("mesh indices", &data.indices),
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MeshHandle(pub usize);

#[derive(Resource, Default)]
pub struct Meshes {
    items: Vec<Mesh>,
}

impl Meshes {
    pub fn add(&mut self, mesh: Mesh) -> MeshHandle {
        self.items.push(mesh);
        MeshHandle(self.items.len() - 1)
    }

    pub fn get(&self, handle: MeshHandle) -> Option<&Mesh> {
        self.items.get(handle.0)
    }
}
