//! Exercise the real egui callback and pipeline offscreen, including compute.
use crate::ui::Atlas;
use eframe::{egui, egui_wgpu};
use wgpu::*;
#[test]
#[ignore = "needs a Vulkan ICD"]
fn capture() {
    if std::env::var_os("PULSE_TEST_GREEK").is_some() {
        crate::locale::select(crate::locale::Language::Greek).unwrap();
    }
    let light = std::env::var_os("PULSE_THEME").is_some_and(|v| v == "light");
    if light {
        crate::theme::select(crate::theme::Theme::Light).unwrap();
    }
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::VULKAN,
        ..Default::default()
    });
    let adapter =
        pollster::block_on(instance.request_adapter(&RequestAdapterOptions::default())).unwrap();
    println!("{:?}", adapter.get_info());
    let (d, q) =
        pollster::block_on(adapter.request_device(&DeviceDescriptor::default(), None)).unwrap();
    let ctx = egui::Context::default();
    let format = TextureFormat::Rgba8Unorm;
    let depth = TextureFormat::Depth24Plus;
    let mut renderer = egui_wgpu::Renderer::new(&d, format, Some(depth), 4, false);
    let (mut app, gpu) = Atlas::new(
        &ctx,
        &d,
        format,
        &adapter,
        std::env::var_os("PULSE_CPU").is_none(),
    );
    renderer.callback_resources.insert(gpu);
    let phone = std::env::var("PULSE_PHONE").ok();
    let (w, h) = if let Some(size) = &phone {
        if size == "landscape" {
            (832, 390)
        } else {
            (384, 844)
        }
    } else if std::env::var_os("SMALL").is_some() {
        (960, 660)
    } else {
        (1408, 940)
    };
    let desc = egui_wgpu::ScreenDescriptor {
        size_in_pixels: [w, h],
        pixels_per_point: 1.,
    };
    let size = Extent3d {
        width: w,
        height: h,
        depth_or_array_layers: 1,
    };
    let make = |format, sample_count| {
        d.create_texture(&TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count,
            dimension: TextureDimension::D2,
            format,
            usage: TextureUsages::RENDER_ATTACHMENT
                | if sample_count == 1 {
                    TextureUsages::COPY_SRC
                } else {
                    TextureUsages::empty()
                },
            view_formats: &[],
        })
    };
    let target = make(format, 1);
    let msaa = make(format, 4).create_view(&Default::default());
    let output = target.create_view(&Default::default());
    let depth = make(depth, 4).create_view(&Default::default());
    let buf = d.create_buffer(&BufferDescriptor {
        label: None,
        size: (w * h * 4) as u64,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let desktop = [
        "thorax",
        "heart",
        "micro",
        "body",
        "pulmonary",
        "exterior",
        "medium",
        "low",
        "settings",
        "section-low",
        "section-medium",
    ];
    let mobile = [
        "phone",
        "phone-heart",
        "phone-micro",
        "phone-controls",
        "phone-settings",
    ];
    let screens: &[&str] = if phone.is_some() { &mobile } else { &desktop };
    for (index, name) in screens.iter().enumerate() {
        use crate::realism::Realism;
        app.realism = match index {
            0..=5 => Realism::High,
            6 | 10 => Realism::Medium,
            _ => Realism::Low,
        };
        let mut frame = egui::FullOutput::default();
        for n in 0..15 {
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(w as f32, h as f32),
                )),
                ..Default::default()
            };
            if index == 9 && n == 0 {
                input.events.push(egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                });
            }
            if phone.is_some() && matches!(n, 1 | 2) {
                let col = [0., 1., 2., 4., 5.][index];
                let pos = egui::pos2(w as f32 / 2. + (col - 3.) * (w as f32 / 7.).min(84.), 25.);
                input.events.push(egui::Event::PointerMoved(pos));
                input.events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: n == 1,
                    modifiers: Default::default(),
                });
            } else if phone.is_none()
                && ((matches!(index, 0..=5 | 8 | 9) && matches!(n, 1 | 2))
                    || (matches!(index, 3 | 5) && (n == 5 || n == 6))
                    || (index == 4 && matches!(n, 5..=12)))
            {
                let pos = if index == 9 {
                    egui::pos2((w as f32 * 0.27).max(213.) + 175., 30.)
                } else if index == 8 {
                    egui::pos2(w as f32 - 240., 32.)
                } else if index == 4 && n > 3 {
                    let side = (w as f32 * 0.234).clamp(288., 354.);
                    match n {
                        5 | 6 => egui::pos2(248., 99.),
                        7 | 8 => egui::pos2(340., 99.),
                        9 | 10 => egui::pos2(w as f32 - side * 0.54, 159.),
                        _ => egui::pos2(w as f32 - 145., 31.),
                    }
                } else if index == 5 && n > 3 {
                    egui::pos2(212., h as f32 - (h as f32 * 0.183).max(126.) - 34.)
                } else if index == 3 && n > 3 {
                    egui::pos2(60., h as f32 - (h as f32 * 0.183).max(126.) - 34.)
                } else {
                    egui::pos2(
                        (w as f32 * 0.27).max(213.) + [50., 175., 320., 50., 50., 50.][index],
                        30.,
                    )
                };
                input.events.push(egui::Event::PointerMoved(pos));
                input.events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: n % 2 == 1,
                    modifiers: Default::default(),
                });
            }
            frame.append(ctx.run(input, |ctx| app.render(ctx, 0.05)));
        }
        let jobs = ctx.tessellate(frame.shapes, 1.);
        for (id, delta) in frame.textures_delta.set {
            renderer.update_texture(&d, &q, id, &delta)
        }
        let mut enc = d.create_command_encoder(&Default::default());
        let commands = renderer.update_buffers(&d, &q, &mut enc, &jobs, &desc);
        {
            let mut pass = enc
                .begin_render_pass(&RenderPassDescriptor {
                    label: None,
                    color_attachments: &[Some(RenderPassColorAttachment {
                        view: &msaa,
                        resolve_target: Some(&output),
                        ops: Operations {
                            load: LoadOp::Clear(Color::BLACK),
                            store: StoreOp::Discard,
                        },
                    })],
                    depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                        view: &depth,
                        depth_ops: Some(Operations {
                            load: LoadOp::Clear(1.),
                            store: StoreOp::Discard,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                })
                .forget_lifetime();
            renderer.render(&mut pass, &jobs, &desc);
        }
        enc.copy_texture_to_buffer(
            target.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &buf,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w * 4),
                    rows_per_image: None,
                },
            },
            size,
        );
        q.submit(commands.into_iter().chain([enc.finish()]));
        buf.slice(..).map_async(MapMode::Read, |r| r.unwrap());
        d.poll(Maintain::Wait);
        {
            let pixels = buf.slice(..).get_mapped_range();
            assert!(pixels.as_chunks::<4>().0.iter().any(|p| p[0] > 180));
            let out = std::fs::File::create(format!(
                "../target/{name}{}.png",
                if light { "-light" } else { "" }
            ))
            .unwrap();
            let mut png = png::Encoder::new(out, w, h);
            png.set_color(png::ColorType::Rgba);
            png.write_header()
                .unwrap()
                .write_image_data(&pixels)
                .unwrap();
        }
        buf.unmap();
        renderer
            .callback_resources
            .get::<crate::renderer::Gpu>()
            .unwrap()
            .assert_parity(&d, &q);
        if phone.is_some() {
            app.check_mobile(index);
        } else {
            app.check_mode(index);
        }
    }
}
