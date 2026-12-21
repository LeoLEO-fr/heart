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
    let joints = phone.is_none() && std::env::var_os("PULSE_JOINTS").is_some();
    let composite = phone.is_none() && std::env::var_os("PULSE_COMPOSITE").is_some();
    let screens: &[&str] = if composite {
        &[
            "composite-closed",
            "composite-near-shell",
            "composite-near",
            "composite-inside-shell",
            "composite-inside",
            "composite-section-high",
            "composite-section-flow",
            "composite-section-mitral",
            "composite-section-tricuspid",
            "composite-systole",
            "composite-section-medium",
        ]
    } else if joints {
        &[
            "shoulder-high",
            "shoulder-medium",
            "shoulder-low",
            "axillary",
            "elbow",
            "thigh",
            "neck",
        ]
    } else if phone.is_some() {
        &mobile
    } else {
        &desktop
    };
    let mut shell_pixels = Vec::new();
    for (index, name) in screens.iter().enumerate() {
        use crate::realism::Realism;
        app.realism = match index {
            0..=5 => Realism::High,
            6 | 10 => Realism::Medium,
            _ => Realism::Low,
        };
        if joints {
            app.inspect_joint(name);
        }
        if composite {
            app.inspect_composite(name);
        }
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
            if !composite && phone.is_some() && matches!(n, 1 | 2) {
                let pos = if index == 1 {
                    // Heart is now a camera preset, not a navigation tab.
                    if w > h {
                        egui::pos2(w as f32 - 60., 169.)
                    } else {
                        egui::pos2(w as f32 * 5. / 6., h as f32 - 194.)
                    }
                } else {
                    let col = [0., 0., 1., 3., 4.][index];
                    egui::pos2(w as f32 / 2. + (col - 2.5) * (w as f32 / 6.).min(84.), 25.)
                };
                input.events.push(egui::Event::PointerMoved(pos));
                input.events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: n == 1,
                    modifiers: Default::default(),
                });
            } else if !composite
                && !joints
                && phone.is_none()
                && ((matches!(index, 0..=5 | 8 | 9) && matches!(n, 1 | 2))
                    || (matches!(index, 1 | 3 | 5) && (n == 5 || n == 6))
                    || (index == 4 && matches!(n, 5..=12)))
            {
                // Floating-card layout: nav card inset by margin m, segmented
                // mode track, sidebar/monitor cards, viewport presets.
                let m = 12.;
                let side_w = (w as f32 * 0.234).clamp(288., 354.);
                let mon_h = (h as f32 * 0.183).clamp(126., 190.);
                let side_left = w as f32 - m - side_w;
                let preset_y = h as f32 - mon_h - 57.; // viewport preset centre
                let slider_x = side_left + 22. + (side_w - 44.) * 0.6; // hr slider
                let pos = if index == 1 || index == 9 {
                    // Heart changes to Heart section after the first click.
                    egui::pos2(224., preset_y)
                } else if index == 8 {
                    egui::pos2(w as f32 - 252., 41.) // settings glyph
                } else if index == 4 && n > 3 {
                    match n {
                        5 | 6 => egui::pos2(262., 116.),       // Pulmonary circuit
                        7 | 8 => egui::pos2(360., 114.),       // Isolate
                        9 | 10 => egui::pos2(slider_x, 160.),  // raise heart rate
                        _ => egui::pos2(w as f32 - 172., 41.), // pause
                    }
                } else if index == 5 && n > 3 {
                    egui::pos2(212., preset_y) // Heart preset
                } else if index == 3 && n > 3 {
                    egui::pos2(60., preset_y) // Full body preset
                } else {
                    // Segmented mode tabs at fixed x within the nav card.
                    let tab_x = if index == 2 { 430. } else { 288. };
                    egui::pos2(tab_x, 41.)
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
        if composite {
            renderer
                .callback_resources
                .get_mut::<crate::renderer::Gpu>()
                .unwrap()
                .capture_interior_visible(!name.ends_with("-shell"));
        }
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
            if composite {
                // Inside tissue can be dark red: require a substantial tissue
                // area rather than a bright UI label or a white valve pixel.
                let tissue = pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|p| {
                        p[0] > 40
                            && p[0] > p[1].saturating_add(15)
                            && p[0] > p[2].saturating_add(15)
                    })
                    .count();
                assert!(
                    tissue > (w * h / 100) as usize,
                    "no visible tissue in {name}"
                );
            } else {
                assert!(pixels.as_chunks::<4>().0.iter().any(|p| p[0] > 180));
            }
            if name.starts_with("shoulder-") {
                check_shoulder(&pixels, w, h);
            }
            if name.ends_with("-shell") || *name == "composite-section-high" {
                shell_pixels = pixels.to_vec();
            } else if matches!(
                *name,
                "composite-near"
                    | "composite-inside"
                    | "composite-section-flow"
                    | "composite-systole"
            ) {
                // Compare the same camera with the internal layer enabled and
                // disabled. Also check that contraction visibly changes the section.
                let changed = pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(shell_pixels.as_chunks::<4>().0)
                    .filter(|(a, b)| {
                        a[..3]
                            .iter()
                            .zip(&b[..3])
                            .any(|(&a, &b)| a.abs_diff(b) > 20)
                    })
                    .count();
                if *name == "composite-section-flow" {
                    // Show active transit while leaving the chamber lining visible.
                    assert!(
                        (10..(w * h / 50) as usize).contains(&changed),
                        "missing or excessive section tracers ({changed} pixels)"
                    );
                } else if *name == "composite-near" {
                    assert!(
                        changed < (w * h / 10000) as usize,
                        "exposed tissue on the intact heart ({changed} pixels)"
                    );
                } else {
                    assert!(
                        changed > (w * h / 100) as usize,
                        "missing tissue or motion in {name} ({changed} pixels)"
                    );
                }
            }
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
        if joints || composite {
            continue;
        }
        if phone.is_some() {
            app.check_mobile(index);
        } else {
            app.check_mode(index);
        }
    }
}

// Sample the two previously exposed wedges on the outer bends between
// the right subclavian and axillary vessels. Size relative to vertical FOV.
fn check_shoulder(pixels: &[u8], w: u32, h: u32) {
    for (dx, dy, channel) in [(0.070, -0.214, 0), (-0.17, 0.12, 2)] {
        let x = (w as f32 * 0.5 + h as f32 * dx) as u32;
        let y = (h as f32 * (0.5 + dy)) as u32;
        for row in y - 2..=y + 2 {
            for col in x - 2..=x + 2 {
                let offset = ((row * w + col) * 4) as usize;
                let px = &pixels[offset..offset + 3];
                assert!(
                    px[channel] > px[2 - channel].saturating_add(20),
                    "open shoulder wall at {col}, {row}: {px:?}"
                );
            }
        }
    }
}
