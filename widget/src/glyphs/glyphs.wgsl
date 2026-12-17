struct Uniforms {
    // Each pair is in physical pixels, relative to the widget.
    grid: vec4f,        // screen size and cell pitch
    image: vec4f,       // origin and fitted size
    frame: vec4f,       // origin and size in source texels
    glyph: vec4f,       // inset and painted size
    curve: vec4f,       // exposure gain, power, cutoff, lens radius
    motion: vec4f,      // pointer and drift offset
    flags: vec4u,       // band count, gradient, mask, sRGB target
    colors: array<vec4f, 3>,
    indices: array<vec4u, 32>,
}

const RAMP = 0u;
const BRAILLE = 2u;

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

// Scaling the unnormalized delta gives zero displacement at the center.
fn lens(delta: vec2f, radius: f32) -> vec3f {
    let r2 = dot(delta, delta) / (radius * radius);
    let fade = 1.0 - saturate(r2);
    let band = (r2 - 0.37) / 0.34;
    let glow = 1.0 - saturate(band * band);
    return vec3f(delta * (0.88 * fade * fade), 0.24 * glow * glow);
}

@fragment
fn fragment(input: Vertex) -> @location(0) vec4f {
    let pixel = floor(input.uv * params.grid.xy) + 0.5;
    let pitch = params.grid.zw;
    let origin = floor(pixel / pitch) * pitch;
    let spatial = params.flags.z == BRAILLE;
    let spacing = pitch * vec2f(0.5, 0.25);
    let position = floor((pixel - origin) / spacing);
    let dot_center = (position + 0.5) * spacing;
    let center = min(origin + select(pitch * 0.5, dot_center, spatial), params.grid.xy - 0.5);
    let edge = min(center, params.grid.xy - center);
    var lookup = center + params.motion.zw * saturate(edge / (2.0 * pitch));
    var halo = 0.0;
    let radius = params.curve.w;
    if radius > 0.0 {
        let offset = lens(center - params.motion.xy, radius);
        lookup -= offset.xy;
        halo = offset.z;
    }
    let uv = (lookup - params.image.xy) / params.image.zw;
    if any(uv < vec2f(0.0)) || any(uv > vec2f(1.0)) {
        return vec4f(0.0);
    }

    let texel = params.frame.xy + clamp(uv * params.frame.zw, vec2f(0.5), params.frame.zw - 0.5);
    let source_uv = texel / vec2f(textureDimensions(source, 0));
    let rgba = textureSampleLevel(source, linear, source_uv, 0.0);
    if rgba.a <= 0.0 {
        return vec4f(0.0);
    }
    let black = params.curve.z;
    let exposed = (rgba.rgb / rgba.a * params.curve.x - black) / (1.0 - black);
    let filtered = pow(saturate(exposed), vec3f(params.curve.y));
    let color = mix(filtered, vec3f(1.0), halo);
    let luma = saturate(dot(color, vec3f(0.2126, 0.7152, 0.0722)));

    var alpha = rgba.a;
    var tile = 0u;
    if params.flags.z == RAMP {
        let count = params.flags.x;
        let band = min(u32(luma * f32(count)), count - 1u);
        tile = params.indices[band / 4u][band % 4u];
    }
    if spatial || tile >= 0x2800u {
        let right = position.x > 0.0;
        let row = u32(position.y);
        if spatial {
            let ranks = select(vec4f(1, 7, 2, 8), vec4f(5, 3, 6, 4), right);
            if luma < ranks[row] / 9.0 {
                return vec4f(0.0);
            }
        } else {
            let bits = select(vec4u(0, 1, 2, 6), vec4u(3, 4, 5, 7), right);
            if (tile & (1u << bits[row])) == 0u {
                return vec4f(0.0);
            }
        }
        let dot_radius = 0.36 * min(spacing.x, spacing.y);
        alpha *= saturate(dot_radius + 0.5 - length(pixel - origin - dot_center));
    } else if params.flags.z == RAMP {
        let local = (pixel - origin - params.glyph.xy) / params.glyph.zw;
        if any(local < vec2f(0.0)) || any(local >= vec2f(1.0)) {
            return vec4f(0.0);
        }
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
