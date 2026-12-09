mod colour;
mod projection;
mod transform;

pub mod prelude {
    pub use crate::{
        colour::Colour,
        projection::{look_at_rh, perspective_reverse_z_infinite},
        transform::Transform,
    };

    pub use glam::{self, Mat2, Mat3, Mat4, Quat, Vec2, Vec3, Vec4};
}
