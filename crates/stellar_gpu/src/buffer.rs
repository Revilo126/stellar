use std::marker::PhantomData;

use bytemuck::Pod;

use crate::gpu::Gpu;

#[derive(Clone)]
pub struct VertexBuffer<V: Pod> {
    pub buffer: wgpu::Buffer,
    pub count: u32,
    _marker: PhantomData<V>,
}

#[derive(Clone)]
pub struct IndexBuffer {
    pub buffer: wgpu::Buffer,
    pub format: wgpu::IndexFormat,
    pub count: u32,
}

#[derive(Clone)]
pub struct UniformBuffer<T: Pod> {
    pub buffer: wgpu::Buffer,
    _marker: PhantomData<T>,
}

impl Gpu {
    pub fn create_vertex_buffer<V: Pod>(&self, label: &str, vertices: &[V]) -> VertexBuffer<V> {
        VertexBuffer {
            buffer: self.create_buffer(
                label,
                bytemuck::cast_slice(vertices),
                wgpu::BufferUsages::VERTEX,
            ),
            count: vertices.len() as u32,
            _marker: PhantomData,
        }
    }

    pub fn create_index_buffer_u16(&self, label: &str, indices: &[u16]) -> IndexBuffer {
        IndexBuffer {
            buffer: self.create_buffer(
                label,
                bytemuck::cast_slice(indices),
                wgpu::BufferUsages::INDEX,
            ),
            format: wgpu::IndexFormat::Uint16,
            count: indices.len() as u32,
        }
    }

    pub fn create_index_buffer_u32(&self, label: &str, indices: &[u32]) -> IndexBuffer {
        IndexBuffer {
            buffer: self.create_buffer(
                label,
                bytemuck::cast_slice(indices),
                wgpu::BufferUsages::INDEX,
            ),
            format: wgpu::IndexFormat::Uint32,
            count: indices.len() as u32,
        }
    }

    pub fn create_uniform_buffer<T: Pod>(&self, label: &str, value: &T) -> UniformBuffer<T> {
        UniformBuffer {
            buffer: self.create_buffer(
                label,
                bytemuck::bytes_of(value),
                wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            ),
            _marker: PhantomData,
        }
    }

    pub fn write_uniform<T: Pod>(&self, uniform: &UniformBuffer<T>, value: &T) {
        self.queue
            .write_buffer(&uniform.buffer, 0, bytemuck::bytes_of(value));
    }
}
