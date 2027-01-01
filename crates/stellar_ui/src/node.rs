use fent_ecs::prelude::*;
use glam::Vec2;

use crate::style::Style;

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Node {
    pub style: Style,
}

impl Node {
    pub fn new(style: Style) -> Self {
        Self { style }
    }
}

#[derive(Component, Clone, Copy)]
pub struct Parent(pub Entity);

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Order(pub i32);

#[derive(Clone, Copy, Debug, Default)]
pub struct ComputedNode {
    pub position: Vec2,
    pub size: Vec2,
    pub content_position: Vec2,
    pub clip: [f32; 4],
}

impl ComputedNode {
    pub fn contains(&self, point: Vec2) -> bool {
        point.x >= self.position.x
            && point.y >= self.position.y
            && point.x <= self.position.x + self.size.x
            && point.y <= self.position.y + self.size.y
    }

    pub(crate) fn hit(&self, point: Vec2) -> bool {
        self.contains(point)
            && point.x >= self.clip[0]
            && point.y >= self.clip[1]
            && point.x <= self.clip[2]
            && point.y <= self.clip[3]
    }
}
