use fent_ecs::prelude::*;

#[derive(Clone, Copy)]
pub struct DepthConfig {
    pub clear: Option<f32>,
}

#[derive(Clone)]
pub struct PassConfig {
    pub layer: u8,
    pub clear_color: Option<wgpu::Color>,
    pub depth: Option<DepthConfig>,
}

#[derive(Resource)]
pub struct PassConfigs {
    configs: Vec<PassConfig>,
}

impl Default for PassConfigs {
    fn default() -> Self {
        Self {
            configs: vec![PassConfig {
                layer: 0,
                clear_color: Some(wgpu::Color {
                    r: 0.05,
                    g: 0.05,
                    b: 0.1,
                    a: 1.0,
                }),
                depth: None,
            }],
        }
    }
}

impl PassConfigs {
    pub fn set(&mut self, config: PassConfig) {
        match self.configs.iter_mut().find(|c| c.layer == config.layer) {
            Some(existing) => *existing = config,
            None => self.configs.push(config),
        }
        self.configs.sort_by_key(|c| c.layer);
    }

    pub fn get(&self, layer: u8) -> Option<&PassConfig> {
        self.configs.iter().find(|c| c.layer == layer)
    }

    pub fn iter(&self) -> impl Iterator<Item = &PassConfig> {
        self.configs.iter()
    }

    pub fn needs_depth(&self) -> bool {
        self.configs.iter().any(|c| c.depth.is_some())
    }
}
