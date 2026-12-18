//! One render pass with an independent uniform slot for each prepared draw.

use std::collections::HashMap;
use std::mem;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use iced_core::{Point, Rectangle, Size};
use iced_renderer::graphics::Viewport;
use iced_renderer::wgpu::{primitive, wgpu};

use super::{Atlas, Glyphs, Grid, Options, Palette, Source, atlas, motion, ramp};

const SHADER: &str = include_str!("glyphs.wgsl");

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    grid: [f32; 4],
    image: [f32; 4],
    frame: [f32; 4],
    glyph: [f32; 4],
    curve: [f32; 4],
    motion: [f32; 4],
    flags: [u32; 4],
    colors: [[f32; 4]; 3],
    indices: [u32; ramp::LIMIT],
}

#[derive(Debug)]
pub struct Draw {
    source: Source,
    options: Options,
    offset: motion::Offset,
    ramp: Arc<ramp::Prepared>,
    atlas: Arc<Atlas>,
    slot: AtomicUsize,
}

pub struct Pipeline {
    render: wgpu::RenderPipeline,
    srgb: bool,
    limit: u32,
    linear: wgpu::Sampler,
    nearest: wgpu::Sampler,
    atlases: HashMap<Option<atlas::Key>, Resident>,
    sources: HashMap<u64, Resident>,
    slots: Vec<Slot>,
    used: usize,
}

struct Resident {
    view: wgpu::TextureView,
    used: bool,
}

struct Slot {
    buffer: wgpu::Buffer,
    group: wgpu::BindGroup,
    previous: Option<Uniforms>,
    textures: wgpu::BindGroup,
    pair: (u64, Option<atlas::Key>),
}

impl Draw {
    pub(super) fn new(
        widget: &Glyphs<'_>,
        ramp: &Arc<ramp::Prepared>,
        atlas: &Arc<Atlas>,
        offset: motion::Offset,
    ) -> Self {
        Self {
            source: widget.source.clone(),
            options: widget.options,
            offset,
            ramp: Arc::clone(ramp),
            atlas: Arc::clone(atlas),
            slot: AtomicUsize::new(usize::MAX),
        }
    }

    fn uniforms(&self, size: Size, scale: f32, srgb: bool) -> Uniforms {
        let grid = Grid::new(&self.source, self.options, size, scale);
        let [gain, power, black] = self.options.filter.curve();
        let (cursor, radius) = match self.offset.cursor {
            Some(point) => (point, 78.0 * scale),
            None => (Point::ORIGIN, 0.0),
        };
        let drift = self.offset.drift;
        let (inset, glyph) = self.atlas.placement(grid.cell);
        let mut indices = [0; ramp::LIMIT];
        let tiles = self.ramp.tiles();
        indices[..tiles.len()].copy_from_slice(tiles);
        Uniforms {
            grid: [
                grid.pixels.width,
                grid.pixels.height,
                grid.cell.width,
                grid.cell.height,
            ]
            .map(|v| v as f32),
            image: [
                grid.image.x,
                grid.image.y,
                grid.image.width,
                grid.image.height,
            ],
            frame: self.source.tile(self.offset.frame),
            glyph: [inset.width, inset.height, glyph.width, glyph.height].map(|v| v as f32),
            curve: [gain, power, black, radius],
            motion: [cursor.x, cursor.y, drift.x, drift.y].map(|v| v * scale),
            flags: [
                tiles.len() as u32,
                u32::from(matches!(self.options.palette, Palette::Gradient(_))),
                self.options.mask() as u32,
                u32::from(srgb),
            ],
            colors: self.options.palette.colors(),
            indices,
        }
    }

    // Record the slot before clipping. Some prepared draws may be skipped.
    fn reserve(&self, next: &mut usize) -> usize {
        let index = *next;
        self.slot.store(index, Ordering::Relaxed);
        *next += 1;
        index
    }
}

impl primitive::Primitive for Draw {
    type Pipeline = Pipeline;

    fn prepare(
        &self,
        pipeline: &mut Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bounds: &Rectangle,
        viewport: &Viewport,
    ) {
        let extent = self.source.extent();
        if extent.width.max(extent.height) > pipeline.limit {
            self.slot.store(usize::MAX, Ordering::Relaxed);
            return;
        }
        let pair = (self.source.id(), self.atlas.key());
        let source = pipeline.sources.entry(pair.0).or_insert_with(|| {
            let view = upload(
                device,
                queue,
                extent,
                wgpu::TextureFormat::Rgba8Unorm,
                self.source.pixels(),
            );
            #[cfg(debug_assertions)]
            super::SOURCE_UPLOADS.fetch_add(1, Ordering::Relaxed);
            Resident { view, used: true }
        });
        source.used = true;
        let atlas = pipeline.atlases.entry(pair.1).or_insert_with(|| {
            let view = upload(
                device,
                queue,
                self.atlas.size(),
                wgpu::TextureFormat::R8Unorm,
                self.atlas.pixels(),
            );
            #[cfg(debug_assertions)]
            super::ATLAS_UPLOADS.fetch_add(1, Ordering::Relaxed);
            Resident { view, used: true }
        });
        atlas.used = true;
        let bind = || {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("glyphs textures"),
                layout: &pipeline.render.get_bind_group_layout(1),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&source.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&pipeline.linear),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&atlas.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::Sampler(&pipeline.nearest),
                    },
                ],
            })
        };

        let index = self.reserve(&mut pipeline.used);
        if index == pipeline.slots.len() {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("glyphs uniforms"),
                size: mem::size_of::<Uniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("glyphs slot"),
                layout: &pipeline.render.get_bind_group_layout(0),
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            });
            pipeline.slots.push(Slot {
                buffer,
                group,
                previous: None,
                textures: bind(),
                pair,
            });
        } else if pipeline.slots[index].pair != pair {
            pipeline.slots[index].textures = bind();
            pipeline.slots[index].pair = pair;
        }
        let uniforms = self.uniforms(bounds.size(), viewport.scale_factor(), pipeline.srgb);
        let slot = &mut pipeline.slots[index];
        if slot.previous != Some(uniforms) {
            queue.write_buffer(&slot.buffer, 0, bytemuck::bytes_of(&uniforms));
            slot.previous = Some(uniforms);
        }
    }

    fn draw(&self, pipeline: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        let Some(slot) = pipeline.slots.get(self.slot.load(Ordering::Relaxed)) else {
            return true;
        };
        pass.set_pipeline(&pipeline.render);
        pass.set_bind_group(0, &slot.group, &[]);
        pass.set_bind_group(1, &slot.textures, &[]);
        pass.draw(0..3, 0..1);
        true
    }
}

impl primitive::Pipeline for Pipeline {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("glyphs"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let render = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("glyphs"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Self {
            render,
            srgb: format.has_srgb_suffix(),
            limit: device.limits().max_texture_dimension_2d,
            linear: device.create_sampler(&wgpu::SamplerDescriptor {
                min_filter: wgpu::FilterMode::Linear,
                mag_filter: wgpu::FilterMode::Linear,
                ..wgpu::SamplerDescriptor::default()
            }),
            nearest: device.create_sampler(&wgpu::SamplerDescriptor::default()),
            atlases: HashMap::new(),
            sources: HashMap::new(),
            slots: Vec::new(),
            used: 0,
        }
    }

    fn trim(&mut self) {
        self.slots.truncate(self.used);
        self.used = 0;
        self.atlases.retain(|_, atlas| mem::take(&mut atlas.used));
        self.sources.retain(|_, source| mem::take(&mut source.used));
    }
}

fn upload(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    size: Size<u32>,
    format: wgpu::TextureFormat,
    pixels: &[u8],
) -> wgpu::TextureView {
    use iced_renderer::wgpu::wgpu::util::{DeviceExt, TextureDataOrder};

    let texture = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: Some("glyphs"),
            size: wgpu::Extent3d {
                width: size.width,
                height: size.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        },
        TextureDataOrder::default(),
        pixels,
    );
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

#[cfg(test)]
mod tests {
    use iced_core::Vector;
    use naga::front::wgsl;
    use naga::valid::{Capabilities, ValidationFlags, Validator};

    use super::*;
    use crate::glyphs::{Ramp, glyphs, source};

    #[test]
    fn shader_validates_and_matches_uniform_size() {
        let module = wgsl::parse_str(SHADER)
            .unwrap_or_else(|error| panic!("{}", error.emit_to_string(SHADER)));
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&module)
            .unwrap();
        let bindings: Vec<_> = module
            .global_variables
            .iter()
            .filter_map(|(_, var)| var.binding.as_ref())
            .map(|b| (b.group, b.binding))
            .collect();
        assert_eq!(bindings, [(0, 0), (1, 0), (1, 1), (1, 2), (1, 3)]);
        let uniforms = module
            .types
            .iter()
            .find(|(_, ty)| ty.name.as_deref() == Some("Uniforms"))
            .unwrap()
            .1;
        let naga::TypeInner::Struct { span, .. } = uniforms.inner else {
            panic!("expected a uniform struct")
        };
        assert_eq!(span as usize, mem::size_of::<Uniforms>());
    }

    #[test]
    fn lens_has_finite_center_local_distortion_and_a_dark_field_halo() {
        // Evaluate the shader's arithmetic with Naga's constant folder, without a GPU.
        let body = SHADER.split_once("fn lens(").unwrap().1;
        let body = body
            .split_once('{')
            .unwrap()
            .1
            .split_once('}')
            .unwrap()
            .0
            .replace("let ", "const ")
            .replace("return ", "const offset = ");
        for (delta, check) in [
            ("0, 0", "all(offset == vec3f(0))"),
            ("0, 78", "all(offset == vec3f(0))"),
            ("90, 90", "all(offset == vec3f(0))"),
            (
                "-30, 0",
                "offset.x < -12 && offset.x > -30 && offset.y == 0",
            ),
            ("0, 47", "offset.z > 0.2 && offset.z < 0.3"),
        ] {
            let test = format!(
                "const delta = vec2f({delta}); const radius = 78.0f; {body} const_assert {check};"
            );
            wgsl::parse_str(&test)
                .unwrap_or_else(|error| panic!("{}", error.emit_to_string(&test)));
        }
    }

    #[test]
    fn braille_modes_use_the_same_uniform_layout_and_preserve_literal_masks() {
        let source = Source::from_rgba([1, 1], [255; 4]).unwrap();
        let ramp = Arc::new(Ramp::from(" ⠁⠟⣿").prepare().unwrap());
        let uniforms = |widget: Glyphs<'_>| {
            Draw::new(&widget, &ramp, &atlas::BITMAP, motion::Offset::default()).uniforms(
                Size::new(60.0, 100.0),
                1.0,
                false,
            )
        };
        let literal = uniforms(glyphs(&source));
        assert_eq!(literal.flags, [4, 0, 0, 0]);
        assert_eq!(&literal.indices[..4], &[0, 0x2801, 0x281f, 0x28ff]);
        let spatial = uniforms(glyphs(&source).braille(true));
        assert_eq!(spatial.flags, [4, 0, 2, 0]);
        assert_eq!(literal.grid, spatial.grid);
        let solid = uniforms(glyphs(&source).solid(true).braille(true));
        assert_eq!(solid.flags, [4, 0, 1, 0]);
    }

    #[test]
    fn two_draws_keep_independent_uniforms_in_reverse_order() {
        use iced_core::time::Duration;

        let mut frames = source::Frames::new([1, 1], 2).unwrap();
        frames.push([255; 4], Duration::ZERO).unwrap();
        frames.push([0; 4], Duration::ZERO).unwrap();
        let source = frames.finish(source::Repeat::Infinite).unwrap();
        let a = Draw::new(
            &glyphs(&source),
            &Arc::new(Ramp::CLASSIC.prepare().unwrap()),
            &atlas::BITMAP,
            motion::Offset::default(),
        );
        let b = Draw::new(
            &glyphs(&source).solid(true).lens(true).drift(true),
            &Arc::new(Ramp::BLOCKS.prepare().unwrap()),
            &atlas::BITMAP,
            motion::Offset {
                cursor: Some(Point::new(15.0, 25.0)),
                drift: Vector::new(3.0, -2.0),
                frame: 1,
            },
        );
        let size = Size::new(60.0, 100.0);
        let mut slots = [None, None];
        let mut next = 0;
        for draw in [&a, &b] {
            slots[draw.reserve(&mut next)] = Some(draw.uniforms(size, 2.0, false));
        }
        let slot = |draw: &Draw| slots[draw.slot.load(Ordering::Relaxed)].unwrap();
        assert_eq!(slot(&b).flags, [5, 0, 1, 0]);
        assert_eq!(slot(&b).motion, [30.0, 50.0, 6.0, -4.0]);
        assert_eq!(slot(&b).curve[3], 156.0);
        assert_eq!(slot(&a).flags, [10, 0, 0, 0]);
        assert_eq!(slot(&a).motion, [0.0; 4]);
        assert_eq!(slot(&a).curve[3], 0.0);
        assert_eq!(slot(&a).frame, [0.0, 0.0, 1.0, 1.0]);
        assert_eq!(slot(&b).frame, [1.0, 0.0, 1.0, 1.0]);
        assert_eq!(slot(&a).grid, slot(&b).grid);
        assert_eq!(slot(&a).image, slot(&b).image);
        assert_eq!(a.reserve(&mut 0), 0);
    }
}
