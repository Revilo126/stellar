use fent_ecs::prelude::*;

use stellar_assets::prelude::*;

use crate::gpu::Gpu;

pub struct ShaderSource(pub String);

pub struct Shader {
    pub(crate) module: wgpu::ShaderModule,
}

impl Asset for Shader {
    type Source = ShaderSource;
    type Param = Option<Res<'static, Gpu>>;

    fn extensions() -> &'static [&'static str] {
        &["wgsl"]
    }

    fn decode(bytes: &[u8]) -> Result<ShaderSource, AssetError> {
        Ok(ShaderSource(String::from_utf8(bytes.to_vec())?))
    }

    fn prepare(source: ShaderSource, gpu: &mut Option<Res<'_, Gpu>>) -> Prepare<Self> {
        let Some(gpu) = gpu.as_deref() else {
            return Prepare::Retry(source);
        };

        let error_scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);

        let module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: None,
                source: wgpu::ShaderSource::Wgsl(source.0.as_str().into()),
            });

        match pollster::block_on(error_scope.pop()) {
            Some(error) => Prepare::Failed(error.to_string().into()),
            None => Prepare::Ready(Shader { module }),
        }
    }
}
