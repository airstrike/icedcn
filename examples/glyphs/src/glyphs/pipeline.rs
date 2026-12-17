//! One render pass with an independent uniform slot for each prepared draw.

use std::collections::HashMap;
use std::mem;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use iced_core::{Rectangle, Size};
use iced_renderer::graphics::Viewport;
use iced_renderer::wgpu::{primitive, wgpu};

use super::{Atlas, Glyphs, Grid, Options, Palette, Source, atlas, ramp};

const SHADER: &str = include_str!("glyphs.wgsl");

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    grid: [f32; 4],
    image: [f32; 4],
    glyph: [f32; 4],
    curve: [f32; 4],
    flags: [u32; 4],
    colors: [[f32; 4]; 3],
    indices: [u32; ramp::LIMIT],
}

#[derive(Debug)]
pub struct Draw {
    source: Source,
    options: Options,
    ramp: Arc<ramp::Prepared>,
    atlas: Arc<Atlas>,
    slot: AtomicUsize,
}

pub struct Pipeline {
    render: wgpu::RenderPipeline,
    srgb: bool,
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
    pub(super) fn new(widget: &Glyphs<'_>, ramp: &Arc<ramp::Prepared>, atlas: &Arc<Atlas>) -> Self {
        Self {
            source: widget.source.clone(),
            options: widget.options,
            ramp: Arc::clone(ramp),
            atlas: Arc::clone(atlas),
            slot: AtomicUsize::new(0),
        }
    }

    fn uniforms(&self, grid: Grid, srgb: bool) -> Uniforms {
        let [gain, power, black] = self.options.filter.curve();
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
            glyph: [inset.width, inset.height, glyph.width, glyph.height].map(|v| v as f32),
            curve: [gain, power, black, 0.0],
            flags: [
                tiles.len() as u32,
                u32::from(matches!(self.options.palette, Palette::Gradient(_))),
                u32::from(self.options.solid),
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
        let pair = (self.source.id(), self.atlas.key());
        let source = pipeline.sources.entry(pair.0).or_insert_with(|| {
            let view = upload(
                device,
                queue,
                self.source.size(),
                wgpu::TextureFormat::Rgba8Unorm,
                self.source.pixels(),
            );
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
        let grid = Grid::new(
            &self.source,
            self.options,
            bounds.size(),
            viewport.scale_factor(),
        );
        let uniforms = self.uniforms(grid, pipeline.srgb);
        let slot = &mut pipeline.slots[index];
        if slot.previous != Some(uniforms) {
            queue.write_buffer(&slot.buffer, 0, bytemuck::bytes_of(&uniforms));
            slot.previous = Some(uniforms);
        }
    }

    fn draw(&self, pipeline: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        let slot = &pipeline.slots[self.slot.load(Ordering::Relaxed)];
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
            srgb: format.is_srgb(),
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
        },
        TextureDataOrder::default(),
        pixels,
    );
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

#[cfg(test)]
mod tests {
    use naga::front::wgsl;
    use naga::valid::{Capabilities, ValidationFlags, Validator};

    use super::*;
    use crate::glyphs::{Ramp, glyphs};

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
    fn two_draws_keep_independent_uniforms_in_reverse_order() {
        let source = Source::from_rgba([1, 1], [255; 4]).unwrap();
        let a = Draw::new(
            &glyphs(&source),
            &Arc::new(Ramp::CLASSIC.prepare().unwrap()),
            &atlas::BITMAP,
        );
        let b = Draw::new(
            &glyphs(&source).solid(true),
            &Arc::new(Ramp::BLOCKS.prepare().unwrap()),
            &atlas::BITMAP,
        );
        let grid = Grid::new(&source, a.options, Size::new(60.0, 100.0), 1.0);
        let mut slots = [None, None];
        let mut next = 0;
        for draw in [&a, &b] {
            slots[draw.reserve(&mut next)] = Some(draw.uniforms(grid, false));
        }
        let flags = |draw: &Draw| slots[draw.slot.load(Ordering::Relaxed)].unwrap().flags;
        assert_eq!(flags(&b), [5, 0, 1, 0]);
        assert_eq!(flags(&a), [10, 0, 0, 0]);
        assert_eq!(a.reserve(&mut 0), 0);
    }
}
