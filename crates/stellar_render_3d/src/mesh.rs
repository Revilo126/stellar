use std::{f32::consts::PI, io::Cursor};

use bytemuck::{Pod, Zeroable};
use fent_ecs::prelude::*;
use glam::Vec3;
use stellar_assets::prelude::*;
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

    pub fn from_obj(bytes: &[u8]) -> Result<Self, AssetError> {
        let (models, _) = tobj::load_obj_buf(
            &mut Cursor::new(bytes),
            &tobj::LoadOptions {
                triangulate: true,
                single_index: true,
                ..Default::default()
            },
            |_| Ok(Default::default()),
        )?;

        let mut vertices: Vec<MeshVertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();

        for model in models {
            let mesh = model.mesh;
            let base = vertices.len() as u32;
            let has_normals = !mesh.normals.is_empty();
            let has_uvs = !mesh.texcoords.is_empty();

            for i in 0..mesh.positions.len() / 3 {
                vertices.push(MeshVertex {
                    position: [
                        mesh.positions[3 * i],
                        mesh.positions[3 * i + 1],
                        mesh.positions[3 * i + 2],
                    ],
                    normal: if has_normals {
                        [
                            mesh.normals[3 * i],
                            mesh.normals[3 * i + 1],
                            mesh.normals[3 * i + 2],
                        ]
                    } else {
                        [0.0; 3]
                    },
                    uv: if has_uvs {
                        [mesh.texcoords[2 * i], 1.0 - mesh.texcoords[2 * i + 1]]
                    } else {
                        [0.0; 2]
                    },
                });
            }

            indices.extend(mesh.indices.iter().map(|i| base + i));
        }

        if vertices.is_empty() {
            return Err("OBJ contained no geometry".into());
        }

        let mut data = Self { vertices, indices };
        data.fill_missing_normals();
        Ok(data)
    }

    fn fill_missing_normals(&mut self) {
        let mut accumulated = vec![Vec3::ZERO; self.vertices.len()];

        for triangle in self.indices.as_chunks::<3>().0 {
            let [a, b, c] = [
                triangle[0] as usize,
                triangle[1] as usize,
                triangle[2] as usize,
            ];

            let pa = Vec3::from(self.vertices[a].position);
            let pb = Vec3::from(self.vertices[b].position);
            let pc = Vec3::from(self.vertices[c].position);

            let face = (pb - pa).cross(pc - pa);

            for index in [a, b, c] {
                if self.vertices[index].normal == [0.0; 3] {
                    accumulated[index] += face;
                }
            }
        }

        for (vertex, normal) in self.vertices.iter_mut().zip(accumulated) {
            if vertex.normal == [0.0; 3] {
                vertex.normal = normal.normalize_or_zero().to_array();
            }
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

impl Asset for Mesh {
    type Source = MeshData;
    type Param = Option<Res<'static, Gpu>>;

    fn extensions() -> &'static [&'static str] {
        &["obj"]
    }

    fn decode(bytes: &[u8]) -> Result<MeshData, AssetError> {
        MeshData::from_obj(bytes)
    }

    fn prepare(data: MeshData, gpu: &mut Option<Res<'_, Gpu>>) -> Prepare<Self> {
        let Some(gpu) = gpu.as_deref() else {
            return Prepare::Retry(data);
        };

        Prepare::Ready(Mesh::upload(gpu, &data))
    }
}

#[derive(Component, Clone)]
pub struct Mesh3d(pub AssetHandler<Mesh>);
