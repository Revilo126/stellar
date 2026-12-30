struct Camera {
    view_proj: mat4x4<f32>,
    position: vec4<f32>,
    sky_inv: mat4x4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;
@group(1) @binding(0) var sky_texture: texture_cube<f32>;
@group(1) @binding(1) var sky_sampler: sampler;

struct VsOut {
    @builtin(position) position: vec4<f32>,
    @location(0) direction: vec3<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VsOut {
    let x = f32((index << 1u) & 2u);
    let y = f32(index & 2u);
    let ndc = vec2<f32>(x * 2.0 - 1.0, y * 2.0 - 1.0);

    var out: VsOut;
    out.position = vec4<f32>(ndc, 0.0, 1.0);

    let world = camera.sky_inv * vec4<f32>(ndc, 1.0, 1.0);
    out.direction = world.xyz / world.w;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    return textureSample(sky_texture, sky_sampler, normalize(in.direction));
}
