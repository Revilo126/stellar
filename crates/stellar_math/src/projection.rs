use glam::{Mat4, Vec3, Vec4};

pub fn perspective_reverse_z_infinite(fov_y: f32, aspect: f32, near: f32) -> Mat4 {
    let f = 1.0 / (fov_y * 0.5).tan();

    Mat4::from_cols(
        Vec4::new(f / aspect, 0.0, 0.0, 0.0),
        Vec4::new(0.0, f, 0.0, 0.0),
        Vec4::new(0.0, 0.0, 0.0, -1.0),
        Vec4::new(0.0, 0.0, near, 0.0),
    )
}

pub fn look_at_rh(eye: Vec3, center: Vec3, up: Vec3) -> Mat4 {
    let f = (center - eye).normalize();
    let s = f.cross(up).normalize();
    let u = s.cross(f);

    Mat4::from_cols(
        Vec4::new(s.x, u.x, -f.x, 0.0),
        Vec4::new(s.y, u.y, -f.y, 0.0),
        Vec4::new(s.z, u.z, -f.z, 0.0),
        Vec4::new(-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0),
    )
}

pub fn orthographic_rh(half_extent: f32, near: f32, far: f32) -> Mat4 {
    let range = near - far;

    Mat4::from_cols(
        Vec4::new(1.0 / half_extent, 0.0, 0.0, 0.0),
        Vec4::new(0.0, 1.0 / half_extent, 0.0, 0.0),
        Vec4::new(0.0, 0.0, 1.0 / range, 0.0),
        Vec4::new(0.0, 0.0, near / range, 1.0),
    )
}

pub fn directional_shadow_matrix(
    direction: Vec3,
    focus: Vec3,
    half_extent: f32,
    depth: f32,
    resolution: u32,
) -> Mat4 {
    let forward = direction.normalize();
    let up_hint = if forward.y.abs() > 0.99 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    let right = forward.cross(up_hint).normalize();
    let up = right.cross(forward);

    let texel = 2.0 * half_extent / resolution as f32;
    let snap = |v: f32| (v / texel).round() * texel;
    let centre =
        right * snap(focus.dot(right)) + up * snap(focus.dot(up)) + forward * focus.dot(forward);

    let eye = centre - forward * depth;
    orthographic_rh(half_extent, 0.0, depth * 2.0) * look_at_rh(eye, centre, up)
}
