struct Screen {
    size: vec2<f32>,
    padding: vec2<f32>,
};

@group(0) @binding(0) var<uniform> screen: Screen;
@group(1) @binding(0) var image: texture_2d<f32>;
@group(1) @binding(1) var image_sampler: sampler;

struct Instance {
    @location(0) rect: vec4<f32>,
    @location(1) uv: vec4<f32>,
    @location(2) colour: vec4<f32>,
    @location(3) border_colour: vec4<f32>,
    @location(4) clip: vec4<f32>,
    @location(5) params: vec4<f32>,
};

struct VsOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) pixel: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) @interpolate(flat) colour: vec4<f32>,
    @location(3) @interpolate(flat) border_colour: vec4<f32>,
    @location(4) @interpolate(flat) rect: vec4<f32>,
    @location(5) @interpolate(flat) clip: vec4<f32>,
    @location(6) @interpolate(flat) params: vec4<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32, instance: Instance) -> VsOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
    );

    let corner = corners[index];
    let pixel = instance.rect.xy + corner * instance.rect.zw;

    var out: VsOut;
    out.clip_position = vec4<f32>(
        pixel.x / screen.size.x * 2.0 - 1.0,
        1.0 - pixel.y / screen.size.y * 2.0,
        0.0,
        1.0,
    );
    out.pixel = pixel;
    out.uv = mix(instance.uv.xy, instance.uv.zw, corner);
    out.colour = instance.colour;
    out.border_colour = instance.border_colour;
    out.rect = instance.rect;
    out.clip = instance.clip;
    out.params = instance.params;
    return out;
}

fn rounded_box(p: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let q = abs(p) - half_size + vec2<f32>(radius);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    if in.pixel.x < in.clip.x || in.pixel.y < in.clip.y || in.pixel.x > in.clip.z || in.pixel.y > in.clip.w {
        discard;
    }

    let half_size = in.rect.zw * 0.5;
    let radius = min(in.params.x, min(half_size.x, half_size.y));
    let border = in.params.y;
    let is_glyph = in.params.z > 0.5;

    let d = rounded_box(in.pixel - (in.rect.xy + half_size), half_size, radius);
    let coverage = select(clamp(0.5 - d, 0.0, 1.0), 1.0, is_glyph);

    let sampled = textureSampleLevel(image, image_sampler, in.uv, 0.0);

    var fill = in.colour * sampled;
    if is_glyph {
        fill = vec4<f32>(in.colour.rgb, in.colour.a * sampled.r);
    }

    var colour = fill;
    if border > 0.0 {
        colour = mix(in.border_colour, fill, clamp(0.5 - (d + border), 0.0, 1.0));
    }

    colour.a = colour.a * coverage;
    return colour;
}
