struct Uniforms {
    // Each pair is in physical pixels, relative to the widget.
    grid: vec4f,        // screen size and cell pitch
    image: vec4f,       // origin and fitted size
    glyph: vec4f,       // inset and painted size
    curve: vec4f,       // exposure gain, power, cutoff, reserved
    flags: vec4u,       // band count, gradient, solid, sRGB target
    colors: array<vec4f, 3>,
    indices: array<vec4u, 32>,
}

@group(0) @binding(0) var<uniform> params: Uniforms;
@group(1) @binding(0) var source: texture_2d<f32>;
@group(1) @binding(1) var linear: sampler;
@group(1) @binding(2) var atlas: texture_2d<f32>;
@group(1) @binding(3) var nearest: sampler;

struct Vertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
}

@vertex
fn vertex(@builtin(vertex_index) index: u32) -> Vertex {
    let uv = vec2f(f32((index << 1u) & 2u), f32(index & 2u));
    return Vertex(vec4f(uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0), uv);
}

@fragment
fn fragment(input: Vertex) -> @location(0) vec4f {
    let pixel = floor(input.uv * params.grid.xy) + 0.5;
    let pitch = params.grid.zw;
    let origin = floor(pixel / pitch) * pitch;
    let center = min(origin + pitch * 0.5, params.grid.xy - 0.5);
    let uv = (center - params.image.xy) / params.image.zw;
    if any(uv < vec2f(0.0)) || any(uv > vec2f(1.0)) {
        return vec4f(0.0);
    }

    let rgba = textureSampleLevel(source, linear, uv, 0.0);
    if rgba.a <= 0.0 {
        return vec4f(0.0);
    }
    let black = params.curve.z;
    let exposed = (rgba.rgb / rgba.a * params.curve.x - black) / (1.0 - black);
    let color = pow(saturate(exposed), vec3f(params.curve.y));
    let luma = saturate(dot(color, vec3f(0.2126, 0.7152, 0.0722)));

    var alpha = rgba.a;
    if params.flags.z == 0u {
        let local = (pixel - origin - params.glyph.xy) / params.glyph.zw;
        if any(local < vec2f(0.0)) || any(local >= vec2f(1.0)) {
            return vec4f(0.0);
        }
        let count = params.flags.x;
        let band = min(u32(luma * f32(count)), count - 1u);
        let tile = params.indices[band / 4u][band % 4u];
        let extent = vec2f(textureDimensions(atlas, 0));
        let size = extent / vec2f(11.0, 9.0);
        let offset = vec2f(vec2u(tile % 11u, tile / 11u)) * size;
        let coord = (offset + floor(local * size) + 0.5) / extent;
        alpha *= textureSampleLevel(atlas, nearest, coord, 0.0).r;
    }

    var ink = vec4f(color, 1.0);
    if params.flags.y != 0u {
        let i = select(0u, 1u, luma >= 0.5);
        ink = mix(params.colors[i], params.colors[i + 1u], 2.0 * luma - f32(i));
    }
    alpha *= ink.a;
    var rgb = ink.rgb;
    if params.flags.w != 0u {
        rgb = select(pow((rgb + 0.055) / 1.055, vec3f(2.4)), rgb / 12.92, rgb <= vec3f(0.04045));
    }
    return vec4f(rgb * alpha, alpha);
}
