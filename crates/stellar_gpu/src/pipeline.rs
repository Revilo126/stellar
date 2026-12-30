use std::collections::HashMap;

use fent_ecs::prelude::*;

use stellar_assets::prelude::*;

use crate::{gpu::Gpu, shader::Shader};

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct VertexLayout {
    pub stride: u64,
    pub step_mode: wgpu::VertexStepMode,
    pub attributes: Vec<wgpu::VertexAttribute>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PipelineDesc {
    pub label: &'static str,
    pub shader: AssetId<Shader>,
    pub vs_entry: &'static str,
    pub fs_entry: &'static str,
    pub vertex_layouts: Vec<VertexLayout>,
    pub bind_group_layouts: Vec<wgpu::BindGroupLayout>,
    pub color_format: Option<wgpu::TextureFormat>,
    pub blend: Option<wgpu::BlendState>,
    pub depth_format: Option<wgpu::TextureFormat>,
    pub depth_write: bool,
    pub depth_compare: wgpu::CompareFunction,
    pub topology: wgpu::PrimitiveTopology,
    pub cull_mode: Option<wgpu::Face>,
}

#[derive(Resource, Default)]
pub struct PipelineCache {
    pipelines: HashMap<(PipelineDesc, u32), wgpu::RenderPipeline>,
}

impl PipelineCache {
    pub fn get(
        &mut self,
        gpu: &Gpu,
        shaders: &Assets<Shader>,
        desc: &PipelineDesc,
    ) -> Option<wgpu::RenderPipeline> {
        let version = shaders.version(desc.shader)?;
        let key = (desc.clone(), version);

        if let Some(pipeline) = self.pipelines.get(&key) {
            return Some(pipeline.clone());
        }

        let shader = shaders.get(desc.shader)?;
        let pipeline = build_pipeline(gpu, shader, desc);
        self.pipelines.insert(key, pipeline.clone());
        Some(pipeline)
    }

    pub fn retain_current(&mut self, shaders: &Assets<Shader>) {
        self.pipelines
            .retain(|(desc, version), _| shaders.version(desc.shader) == Some(*version));
    }
}
fn build_pipeline(gpu: &Gpu, shader: &Shader, desc: &PipelineDesc) -> wgpu::RenderPipeline {
    let buffers: Vec<Option<wgpu::VertexBufferLayout>> = desc
        .vertex_layouts
        .iter()
        .map(|l| {
            Some(wgpu::VertexBufferLayout {
                array_stride: l.stride,
                step_mode: l.step_mode,
                attributes: &l.attributes,
            })
        })
        .collect();

    let layout = if desc.bind_group_layouts.is_empty() {
        None
    } else {
        let refs: Vec<Option<&wgpu::BindGroupLayout>> =
            desc.bind_group_layouts.iter().map(Some).collect();

        Some(
            gpu.device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some(desc.label),
                    bind_group_layouts: &refs,
                    ..Default::default()
                }),
        )
    };

    let depth_stencil = desc.depth_format.map(|format| wgpu::DepthStencilState {
        format,
        depth_write_enabled: Some(desc.depth_write),
        depth_compare: Some(desc.depth_compare),
        stencil: wgpu::StencilState::default(),
        bias: wgpu::DepthBiasState::default(),
    });

    let targets = desc.color_format.map(|format| {
        [Some(wgpu::ColorTargetState {
            format,
            blend: desc.blend,
            write_mask: wgpu::ColorWrites::ALL,
        })]
    });

    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(desc.label),
            layout: layout.as_ref(),
            vertex: wgpu::VertexState {
                module: &shader.module,
                entry_point: Some(desc.vs_entry),
                compilation_options: Default::default(),
                buffers: &buffers,
            },
            fragment: targets.as_ref().map(|targets| wgpu::FragmentState {
                module: &shader.module,
                entry_point: Some(desc.fs_entry),
                compilation_options: Default::default(),
                targets,
            }),
            primitive: wgpu::PrimitiveState {
                topology: desc.topology,
                cull_mode: desc.cull_mode,
                ..Default::default()
            },
            depth_stencil,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        })
}
