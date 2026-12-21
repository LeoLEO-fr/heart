use crate::realism::Realism;
use anatomy::{Mesh, Vertex};
use bytemuck::{Pod, Zeroable};
use eframe::{
    egui,
    egui_wgpu::{CallbackResources, CallbackTrait, ScreenDescriptor},
};
use simulation::Cell;
use tracing::{debug, info};
use wgpu::{util::DeviceExt, *};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct Frame {
    pub vp: [[f32; 4]; 4],
    pub eye: [f32; 4],
    pub beat: [f32; 4],
    pub view: [f32; 4],
    pub flow: [f32; 4],
    pub options: [f32; 4],
    pub palette: [f32; 4],
    pub landmarks: [[f32; 4]; 8],
}
fn buffer<T: Pod>(d: &Device, data: &[T], usage: BufferUsages) -> Buffer {
    d.create_buffer_init(&util::BufferInitDescriptor {
        label: None,
        contents: bytemuck::cast_slice(data),
        usage,
    })
}

struct Geometry {
    v: Buffer,
    i: Buffer,
    count: u32,
}
impl Geometry {
    fn new(d: &Device, m: Mesh) -> Self {
        Self {
            v: buffer(d, &m.vertices, BufferUsages::VERTEX),
            i: buffer(d, &m.indices, BufferUsages::INDEX),
            count: m.indices.len() as u32,
        }
    }
    fn draw(&self, pass: &mut RenderPass<'_>, instances: u32) {
        self.draw_indices(pass, self.count, instances);
    }
    fn draw_indices(&self, pass: &mut RenderPass<'_>, count: u32, instances: u32) {
        pass.set_vertex_buffer(0, self.v.slice(..));
        pass.set_index_buffer(self.i.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(0..count, 0, 0..instances);
    }
}
fn pipeline(
    d: &Device,
    format: TextureFormat,
    layout: &BindGroupLayout,
    shader: &ShaderModule,
    entry: &str,
    write: bool,
) -> RenderPipeline {
    let layout = d.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[layout],
        push_constant_ranges: &[],
    });
    let attrs = vertex_attr_array![0=>Float32x4,1=>Float32x4,2=>Float32x4,3=>Float32x4];
    let instance = vertex_attr_array![4=>Float32x4,5=>Float32x4,6=>Float32x4];
    let buffers = [
        VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &attrs,
        },
        VertexBufferLayout {
            array_stride: size_of::<Cell>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &instance,
        },
    ];
    let depth_only = entry == "wall_depth";
    let n = match entry {
        "sky" => 0,
        "cell" => 2,
        _ => 1,
    };
    d.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(entry),
        layout: Some(&layout),
        vertex: VertexState {
            module: shader,
            entry_point: Some(if depth_only { "organ" } else { entry }),
            buffers: &buffers[..n],
            compilation_options: Default::default(),
        },
        primitive: Default::default(),
        depth_stencil: Some(DepthStencilState {
            format: TextureFormat::Depth24Plus,
            depth_write_enabled: write,
            depth_compare: CompareFunction::LessEqual,
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: MultisampleState {
            // eframe's web painter always has a single-sample depth attachment.
            count: if cfg!(target_arch = "wasm32") { 1 } else { 4 },
            ..Default::default()
        },
        fragment: Some(FragmentState {
            module: shader,
            entry_point: Some(match entry {
                "sky" => "background",
                "wall_depth" => "wall_depth",
                _ => "shade",
            }),
            targets: &[Some(ColorTargetState {
                format,
                blend: Some(BlendState::ALPHA_BLENDING),
                write_mask: if depth_only {
                    ColorWrites::empty()
                } else {
                    ColorWrites::ALL
                },
            })],
            compilation_options: Default::default(),
        }),
        multiview: None,
        cache: None,
    })
}

struct Model {
    level: Realism,
    group: BindGroup,
    heart: Geometry,
    overview: Option<Geometry>,
    interior: Option<Interior>,
}
struct Interior {
    group: BindGroup,
    geometry: Geometry,
    fitted_indices: u32,
}
fn material_group(
    d: &Device,
    frame: &Buffer,
    bindings: &BindGroupLayout,
    textures: &[TextureView; 3],
) -> BindGroup {
    let sampler = d.create_sampler(&SamplerDescriptor {
        min_filter: FilterMode::Linear,
        mag_filter: FilterMode::Linear,
        ..Default::default()
    });
    d.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: bindings,
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: frame.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 1,
                resource: BindingResource::TextureView(&textures[0]),
            },
            BindGroupEntry {
                binding: 2,
                resource: BindingResource::TextureView(&textures[1]),
            },
            BindGroupEntry {
                binding: 3,
                resource: BindingResource::TextureView(&textures[2]),
            },
            BindGroupEntry {
                binding: 4,
                resource: BindingResource::Sampler(&sampler),
            },
        ],
    })
}
impl Model {
    fn new(
        d: &Device,
        q: &Queue,
        frame: &Buffer,
        bindings: &BindGroupLayout,
        a: &anatomy::Atlas,
        level: Realism,
    ) -> Self {
        let (mesh, textures) = crate::exterior::load(d, q, a, level);
        let group = material_group(d, frame, bindings, &textures);
        let high = level == Realism::High;
        Self {
            level,
            group,
            heart: Geometry::new(d, mesh),
            overview: high.then(|| Geometry::new(d, crate::exterior::overview())),
            interior: None,
        }
    }

    fn prepare_interior(
        &mut self,
        d: &Device,
        q: &Queue,
        frame: &Buffer,
        bindings: &BindGroupLayout,
    ) {
        if self.interior.is_none() {
            let (mesh, fitted_indices, textures) = crate::exterior::load_interior(d, q, self.level);
            self.interior = Some(Interior {
                fitted_indices,
                group: material_group(d, frame, bindings, &textures),
                geometry: Geometry::new(d, mesh),
            });
        }
    }
}

fn needs_interior(level: Realism, frame: &Frame) -> bool {
    level != Realism::Low
        && frame.view[0] != 2.
        && (frame.options[1] > 0.
            || glam::Vec3::from_slice(&frame.eye).distance(glam::vec3(0.6, -1., 0.35)) < 12.)
}
pub struct Gpu {
    frame: Buffer,
    bindings: BindGroupLayout,
    atlas: std::sync::Arc<anatomy::Atlas>,
    model: Option<Model>,
    // Low and Medium share vessel geometry. Build each resolution on first use.
    vessels: [Option<Geometry>; 2],
    sky: RenderPipeline,
    solid: RenderPipeline,
    wall_depth: RenderPipeline,
    ghost: RenderPipeline,
    particles: RenderPipeline,
    section: Geometry,
    schematic_shell: Geometry,
    reference: Geometry,
    micro: Geometry,
    cells: [Geometry; 2],
    instances: Buffer,
    micro_instances: Buffer,
    compute: Option<(ComputePipeline, BindGroup)>,
    blood: std::sync::Arc<simulation::blood::Blood>,
    fallback: Vec<Cell>,
}
impl Gpu {
    pub fn new(
        d: &Device,
        format: TextureFormat,
        a: std::sync::Arc<anatomy::Atlas>,
        blood: std::sync::Arc<simulation::blood::Blood>,
        compute: bool,
    ) -> Self {
        let frame = buffer(
            d,
            &[Frame::zeroed()],
            BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        );
        let texture_slot = |binding| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: true },
                view_dimension: TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let bindings = d.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::VERTEX_FRAGMENT,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                texture_slot(1),
                texture_slot(2),
                texture_slot(3),
                BindGroupLayoutEntry {
                    binding: 4,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let shader = d.create_shader_module(ShaderModuleDescriptor {
            label: Some("Anatomy"),
            source: ShaderSource::Wgsl(
                concat!(include_str!("frame.wgsl"), include_str!("scene.wgsl")).into(),
            ),
        });
        let make = |entry, write| pipeline(d, format, &bindings, &shader, entry, write);
        let instances = buffer(
            d,
            &blood.seeds,
            BufferUsages::VERTEX
                | BufferUsages::COPY_SRC
                | BufferUsages::COPY_DST
                | if compute {
                    BufferUsages::STORAGE
                } else {
                    BufferUsages::empty()
                },
        );
        let compute = compute.then(|| {
            let seg = buffer(d, &blood.segments.geometry, BufferUsages::STORAGE);
            let runs = buffer(d, &blood.segments.runs, BufferUsages::STORAGE);
            let routes = buffer(d, &blood.segments.routes, BufferUsages::STORAGE);
            let shader = d.create_shader_module(ShaderModuleDescriptor {
                label: Some("Tracer advection"),
                source: ShaderSource::Wgsl(
                    concat!(include_str!("frame.wgsl"), include_str!("flow.wgsl")).into(),
                ),
            });
            let pipe = d.create_compute_pipeline(&ComputePipelineDescriptor {
                label: None,
                layout: None,
                module: &shader,
                entry_point: Some("advance"),
                compilation_options: Default::default(),
                cache: None,
            });
            let group = d.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &pipe.get_bind_group_layout(0),
                entries: &[
                    BindGroupEntry {
                        binding: 0,
                        resource: frame.as_entire_binding(),
                    },
                    BindGroupEntry {
                        binding: 1,
                        resource: seg.as_entire_binding(),
                    },
                    BindGroupEntry {
                        binding: 2,
                        resource: instances.as_entire_binding(),
                    },
                    BindGroupEntry {
                        binding: 3,
                        resource: runs.as_entire_binding(),
                    },
                    BindGroupEntry {
                        binding: 4,
                        resource: routes.as_entire_binding(),
                    },
                ],
            });
            (pipe, group)
        });
        let geo = |m| Geometry::new(d, m);
        let gpu = Self {
            frame,
            model: None,
            vessels: [None, None],
            sky: make("sky", false),
            solid: make("organ", true),
            wall_depth: make("wall_depth", true),
            ghost: make("organ", false),
            particles: make("cell", true),
            bindings,
            section: geo(Mesh::heart_interior(&a)),
            schematic_shell: geo(Mesh::heart_shell(true)),
            reference: geo(Mesh::reference(&a)),
            atlas: a,
            micro: geo(Mesh::micro()),
            cells: [false, true].map(|detail| geo(Mesh::cell(detail))),
            instances,
            micro_instances: buffer(
                d,
                &[Cell::zeroed(); MICRO_COUNT],
                BufferUsages::VERTEX | BufferUsages::COPY_DST,
            ),
            fallback: if compute.is_none() || cfg!(test) {
                blood.seeds.clone()
            } else {
                Vec::new()
            },
            compute,
            blood,
        };
        info!("gpu resources ready");
        gpu
    }
}
const MICRO_COUNT: usize = 132;

// Match the radial hash in scene.wgsl. Reducing the shared distance modulo
// the lumen length before applying the parabolic profile would cause jumps.
fn micro_instance(index: usize, distance: f64) -> Cell {
    let x = 2_f32 * 0.1031;
    let y = (index as f32 * 0.11369).fract();
    let z = 2_f32 * 0.13787;
    let dot = x * (y + 19.19) + y * (z + 19.19) + z * (x + 19.19);
    let rho = (((x + dot) + (y + dot)) * (z + dot)).fract().sqrt() * 0.72;
    let travel = distance * (1. - f64::from(rho).powi(2));
    let turn = index as f64 + travel * 0.35;
    let wrap = |angle: f64| angle.rem_euclid(std::f64::consts::TAU) as f32;
    Cell {
        pos: [
            travel.rem_euclid(30.) as f32,
            rho,
            wrap(turn),
            wrap(turn * 0.28),
        ],
        ..Cell::zeroed()
    }
}

pub struct Draw {
    pub micro_distance: f64,
    pub realism: Realism,
    pub frame: Frame,
    pub detail: bool,
    pub heart_detail: bool,
    pub reset: bool,
    pub references: bool,
    pub show_cells: bool,
}
impl CallbackTrait for Draw {
    fn prepare(
        &self,
        d: &Device,
        q: &Queue,
        _: &ScreenDescriptor,
        enc: &mut CommandEncoder,
        res: &mut CallbackResources,
    ) -> Vec<CommandBuffer> {
        let g = res.get_mut::<Gpu>().unwrap();
        let cutaway = self.frame.options[1] > 0.;
        if g.model.as_ref().map(|m| m.level) != Some(self.realism) {
            if let Some(previous) = g.model.take()
                && (previous.level == Realism::High) != (self.realism == Realism::High)
            {
                g.vessels = [None, None];
            }
            g.model = Some(Model::new(
                d,
                q,
                &g.frame,
                &g.bindings,
                &g.atlas,
                self.realism,
            ));
            debug!(
                realism = self.realism.name(),
                retained_bytes = crate::exterior::retained_bytes(),
                "anatomy model built"
            );
        }
        // Do not decode/upload another set of 4K maps for a distant opaque
        // heart. The interior is loaded once when a section or close view needs it.
        if needs_interior(self.realism, &self.frame) {
            g.model
                .as_mut()
                .unwrap()
                .prepare_interior(d, q, &g.frame, &g.bindings);
        }
        if self.frame.view[0] != 2. && !cutaway {
            g.vessels[usize::from(self.detail)].get_or_insert_with(|| {
                let mesh = if self.realism == Realism::High {
                    Mesh::realistic_vessels(&g.atlas, self.detail)
                } else {
                    Mesh::vessels(&g.atlas, self.detail)
                };
                let (vertices, indices) = (mesh.vertices.len(), mesh.indices.len());
                let geometry = Geometry::new(d, mesh);
                debug!(vertices, indices, "vessel geometry built");
                geometry
            });
        }
        if self.frame.view[0] == 2. && self.show_cells {
            let cells: [Cell; MICRO_COUNT] =
                std::array::from_fn(|i| micro_instance(i, self.micro_distance));
            q.write_buffer(&g.micro_instances, 0, bytemuck::cast_slice(&cells));
        }
        q.write_buffer(&g.frame, 0, bytemuck::bytes_of(&self.frame));
        if self.reset {
            if g.compute.is_none() || cfg!(test) {
                g.fallback.clone_from(&g.blood.seeds);
            }
            if g.compute.is_some() || self.frame.flow[0] == 0. {
                q.write_buffer(&g.instances, 0, bytemuck::cast_slice(&g.blood.seeds));
            }
        }
        if self.frame.flow[0] > 0. {
            if let Some((pipe, group)) = &g.compute {
                #[cfg(test)]
                for c in &mut g.fallback {
                    c.advance(&g.blood.segments, self.frame.flow)
                }
                let mut pass = enc.begin_compute_pass(&ComputePassDescriptor::default());
                pass.set_pipeline(pipe);
                pass.set_bind_group(0, group, &[]);
                pass.dispatch_workgroups((g.blood.seeds.len() as u32).div_ceil(64), 1, 1);
            } else {
                for c in &mut g.fallback {
                    c.advance(&g.blood.segments, self.frame.flow)
                }
                q.write_buffer(&g.instances, 0, bytemuck::cast_slice(&g.fallback));
            }
        }
        vec![]
    }
    fn paint(
        &self,
        _: egui::PaintCallbackInfo,
        pass: &mut RenderPass<'static>,
        res: &CallbackResources,
    ) {
        let g = res.get::<Gpu>().unwrap();
        let model = g.model.as_ref().expect("prepared anatomy");
        let mode = self.frame.view[0] as usize;
        let micro = mode == 2;
        let cutaway = self.frame.options[1] > 0.;
        pass.set_pipeline(&g.sky);
        pass.set_bind_group(0, &model.group, &[]);
        pass.draw(0..3, 0..1);
        pass.set_pipeline(&g.solid);
        if micro {
            g.micro.draw(pass, 1)
        } else if mode == 1 {
            // The study mesh includes its own unbroken rim and vessel roots.
            if !cutaway {
                g.schematic_shell.draw(pass, 1);
                g.section.draw(pass, 1)
            }
        } else if !self.heart_detail {
            model
                .overview
                .as_ref()
                .unwrap_or(&model.heart)
                .draw(pass, 1)
        } else {
            model.heart.draw(pass, 1)
        }
        if needs_interior(self.realism, &self.frame)
            && let Some(interior) = &model.interior
        {
            pass.set_bind_group(0, &interior.group, &[]);
            let count = if cutaway {
                interior.geometry.count
            } else {
                interior.fitted_indices.min(interior.geometry.count)
            };
            interior.geometry.draw_indices(pass, count, 1);
            // Particles and surrounding anatomy must use the exterior's group.
            pass.set_bind_group(0, &model.group, &[]);
        }
        if self.show_cells {
            pass.set_pipeline(&g.particles);
            let instances = if micro {
                &g.micro_instances
            } else {
                &g.instances
            };
            pass.set_vertex_buffer(1, instances.slice(..));
            g.cells[usize::from(micro)].draw(
                pass,
                if micro {
                    MICRO_COUNT as u32
                } else {
                    g.blood.seeds.len() as u32
                },
            );
        }
        if !micro && !cutaway {
            let walls = g.vessels[usize::from(self.detail)]
                .as_ref()
                .expect("prepared vessels");
            // Resolve the nearest wall before alpha blending. Otherwise a vein
            // changes colour exactly where its triangles follow a crossing artery
            // in the index buffer. Cells have already contributed their colour.
            pass.set_pipeline(&g.wall_depth);
            walls.draw(pass, 1);
            pass.set_pipeline(&g.solid);
            walls.draw(pass, 1);
            if self.references && mode == 0 {
                pass.set_pipeline(&g.ghost);
                g.reference.draw(pass, 1);
            }
        }
    }
}

#[test]
fn internal_tissue_is_lazy_and_quality_aware() {
    let mut frame = Frame::zeroed();
    frame.eye = [0., 0., 29., 1.];
    assert!(!needs_interior(Realism::High, &frame));
    frame.options[1] = 1.;
    assert!(needs_interior(Realism::High, &frame));
    assert!(needs_interior(Realism::Medium, &frame));
    assert!(!needs_interior(Realism::Low, &frame));
    frame.view[0] = 2.;
    assert!(!needs_interior(Realism::High, &frame));
    frame.options[1] = 0.;
    frame.view[0] = 0.;
    frame.eye = [0., -1., 2., 1.];
    assert!(needs_interior(Realism::High, &frame));
}

#[cfg(test)]
impl Gpu {
    pub fn capture_interior_visible(&mut self, visible: bool) {
        if let Some(interior) = self.model.as_mut().and_then(|m| m.interior.as_mut()) {
            interior.geometry.count = if visible {
                (interior.geometry.i.size() / 4) as u32
            } else {
                0
            };
        }
    }

    pub fn assert_parity(&self, d: &Device, q: &Queue) {
        if self.compute.is_none() {
            return;
        }
        let size = self.instances.size();
        let buf = d.create_buffer(&BufferDescriptor {
            label: None,
            size,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = d.create_command_encoder(&Default::default());
        enc.copy_buffer_to_buffer(&self.instances, 0, &buf, 0, size);
        q.submit([enc.finish()]);
        buf.slice(..).map_async(MapMode::Read, |r| r.unwrap());
        d.poll(Maintain::Wait);
        let mapped = buf.slice(..).get_mapped_range();
        let actual = bytemuck::cast_slice::<u8, Cell>(&mapped);
        assert_eq!(actual.len(), self.fallback.len());
        for (c, reference) in actual.iter().zip(&self.fallback) {
            assert!(c.center().distance(reference.center()) < 0.001);
            assert!((c.data[0] - reference.data[0]).abs() < 0.001);
        }
    }
}

#[test]
fn micro_motion_wraps_each_cell_without_jumps() {
    for i in 0..MICRO_COUNT {
        let start = 100_000_000.;
        let a = micro_instance(i, start).pos;
        let b = micro_instance(i, start + 0.05).pos;
        let step = 0.05 * (1. - a[1] * a[1]);
        for (axis, period, scale) in [
            (0, 30., 1.),
            (2, std::f32::consts::TAU, 0.35),
            (3, std::f32::consts::TAU, 0.35 * 0.28),
        ] {
            assert!((0. ..period).contains(&a[axis]));
            assert!(((b[axis] - a[axis]).rem_euclid(period) - step * scale).abs() < 0.00001);
        }
    }
    let a = micro_instance(0, 0.).pos;
    let boundary = 30. / (1. - f64::from(a[1]).powi(2));
    assert!(micro_instance(0, boundary - 0.01).pos[0] > 29.98);
    assert!(micro_instance(0, boundary + 0.01).pos[0] < 0.02);
}
