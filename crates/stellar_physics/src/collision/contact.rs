use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct ContactPoint {
    pub point: Vec3,
    pub depth: f32,
}

#[derive(Clone, Debug)]
pub struct Manifold {
    pub normal: Vec3,
    pub points: Vec<ContactPoint>,
}
