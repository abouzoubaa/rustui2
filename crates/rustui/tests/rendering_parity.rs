//! Native pixel probes shared by the tagged and migrated renderers.
#![cfg(target_os = "macos")]

use gpui::{
    App, AppContext as _, BoxShadow, Context, DevicePixels, IntoElement, ParentElement as _,
    PlatformHeadlessRenderer as _, Render, Scene, Styled as _, TestAppContext, Window, black, div,
    point, px, rgb, size, white,
};

struct RenderProbe {
    dark: bool,
}

impl Render for RenderProbe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (paper, ink) = if self.dark {
            (black(), white())
        } else {
            (white(), black())
        };
        div()
            .relative()
            .size(px(128.))
            .bg(paper)
            .child(
                div()
                    .absolute()
                    .left(px(10.))
                    .top(px(10.))
                    .size(px(48.))
                    .rounded(px(12.))
                    .overflow_hidden()
                    .child(div().size(px(80.)).bg(rgb(0xff0000))),
            )
            .child(
                div()
                    .absolute()
                    .left(px(66.))
                    .top(px(10.))
                    .size(px(40.))
                    .bg(rgb(0x00ff00)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(78.))
                    .top(px(22.))
                    .size(px(40.))
                    .rounded(px(9.))
                    .bg(rgb(0x0000ff)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(30.))
                    .top(px(80.))
                    .w(px(60.))
                    .h(px(24.))
                    .rounded(px(4.))
                    .bg(ink)
                    .shadow(vec![BoxShadow {
                        color: ink,
                        offset: point(px(0.), px(3.)),
                        blur_radius: px(8.),
                        spread_radius: px(0.),
                        inset: false,
                    }]),
            )
    }
}

#[gpui::test]
fn metal_clip_overdraw_order_shadow_and_replay(cx: &mut TestAppContext) {
    let mut metal = gpui_apple::metal_renderer::MetalHeadlessRenderer::new().expect("native Metal");
    for dark in [false, true] {
        let window = cx.update(|app: &mut App| {
            app.open_window(Default::default(), |_, app| {
                app.new(|_| RenderProbe { dark })
            })
            .unwrap()
        });
        window
            .update(cx, |_, window, app| {
                window.draw(app).clear(app);
                let scale = window.scale_factor();
                let side = DevicePixels((128. * scale) as i32);
                let extent = size(side, side);
                let scene = window.painted_scene();
                assert!(!scene.shadows.is_empty(), "expected a real shadow draw");
                let rounded_blue = scene
                    .quads
                    .iter()
                    .filter(|quad| quad.background.as_solid() == Some(rgb(0x0000ff).into()))
                    .count();
                let unsplit =
                    std::env::var("RUSTUI_DIAGNOSTIC_UNSPLIT_ROUNDED").as_deref() == Ok("1");
                let cached =
                    std::env::var("RUSTUI_DIAGNOSTIC_CACHED_ROUNDED").as_deref() == Ok("1");
                assert_eq!(rounded_blue, if unsplit || cached { 1 } else { 5 });

                let image = metal.render_scene_to_image(scene, extent).unwrap();
                if cached {
                    let uploaded = metal.cached_rounded_geometry_count();
                    assert!(uploaded > 0, "the opaque interior pass must run");
                    let replayed = metal.render_scene_to_image(scene, extent).unwrap();
                    assert!(
                        replayed.as_raw() == image.as_raw(),
                        "cached replay changed pixels"
                    );
                    assert_eq!(metal.cached_rounded_geometry_count(), uploaded);
                }
                let pixel = |x: u32, y: u32| {
                    image
                        .get_pixel((x as f32 * scale) as u32, (y as f32 * scale) as u32)
                        .0
                };
                let background = if dark { [0, 0, 0, 255] } else { [255; 4] };
                assert_eq!(pixel(3, 3), background);
                assert_eq!(pixel(10, 10), background, "rounded corner");
                assert_eq!(pixel(35, 35), [255, 0, 0, 255], "visible clipped child");
                assert_eq!(pixel(60, 35), background, "child outside clip");
                assert_eq!(pixel(70, 14), [0, 255, 0, 255], "uncovered lower quad");
                assert_eq!(pixel(78, 22), [0, 255, 0, 255], "rounded overdraw corner");
                assert_eq!(pixel(90, 35), [0, 0, 255, 255], "top quad interior");
                let near = pixel(59, 106)[0];
                let far = pixel(59, 123)[0];
                assert!(
                    if dark { near > far } else { near < far },
                    "shadow falloff {near} -> {far}"
                );
                let mut replay = Scene::default();
                replay.replay(0..scene.len(), scene);
                replay.finish();
                let retained = metal.render_scene_to_image(&replay, extent).unwrap();
                assert!(
                    image.as_raw() == retained.as_raw(),
                    "replayed pixels differ from fresh paint"
                );
                if let Some(dir) = std::env::var_os("RUSTUI_RENDER_PROOF_IMAGES") {
                    let name = if dark { "dark.png" } else { "light.png" };
                    image.save(std::path::Path::new(&dir).join(name)).unwrap();
                }
            })
            .unwrap();
    }
}

#[test]
fn rounded_split_and_unsplit_match_in_light_dark_and_scroll() {
    // Each child starts with a fresh renderer and reads its diagnostic setting once.
    let dir = std::env::temp_dir().join(format!(
        "rustui-rounded-parity-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let capture = |mode: &str| {
        for probe in [
            "metal_clip_overdraw_order_shadow_and_replay",
            "rounded_list_layers_match_full_redraw_on_scroll",
        ] {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", probe])
                .env(
                    "RUSTUI_DIAGNOSTIC_UNSPLIT_ROUNDED",
                    if mode == "1" { "1" } else { "0" },
                )
                .env(
                    "RUSTUI_DIAGNOSTIC_CACHED_ROUNDED",
                    if mode == "cached" { "1" } else { "0" },
                )
                .env("RUSTUI_RENDER_PROOF_IMAGES", &dir)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{probe} (unsplit={mode}) failed:\n{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
        }
        let mut names = vec!["light.png".to_owned(), "dark.png".to_owned()];
        names.extend((0..8).map(|frame| format!("rounded-scroll-{frame}.png")));
        names
            .into_iter()
            .map(|name| {
                let path = dir.join(name);
                let png = std::fs::read(&path).unwrap();
                std::fs::remove_file(path).unwrap();
                png
            })
            .collect::<Vec<_>>()
    };
    let split = capture("0");
    let unsplit = capture("1");
    let cached = capture("cached");
    std::fs::remove_dir(dir).unwrap();
    assert!(
        split == unsplit && split == cached,
        "rounded geometry changed the rendered pixels"
    );
}

struct ListProbe {
    radius: gpui::Pixels,
    built_rows: std::rc::Rc<std::cell::Cell<usize>>,
}

impl Render for ListProbe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let built_rows = self.built_rows.clone();
        let radius = self.radius;
        div().size_full().bg(white()).child(
            gpui::uniform_list("rows", 180, move |range, _, _| {
                if range != (0..1) {
                    built_rows.set(built_rows.get() + range.len());
                }
                range
                    .map(|row| {
                        div()
                            .w(px(80.))
                            .h(px(16.))
                            .rounded(radius)
                            .bg(rgb(0x305000 + row as u32))
                    })
                    .collect()
            })
            .w(px(80.))
            .h(px(64.)),
        )
    }
}

#[gpui::test]
fn metal_list_layers_match_independent_full_redraw_on_scroll(cx: &mut TestAppContext) {
    compare_scrolling_list_with_full_redraw(cx, px(0.));
}

#[gpui::test]
fn rounded_list_layers_match_full_redraw_on_scroll(cx: &mut TestAppContext) {
    compare_scrolling_list_with_full_redraw(cx, px(5.));
}

fn compare_scrolling_list_with_full_redraw(cx: &mut TestAppContext, radius: gpui::Pixels) {
    use gpui::{PlatformInput, ScrollDelta, ScrollEvent, TouchPhase};
    let counts: [_; 2] = std::array::from_fn(|_| std::rc::Rc::new(std::cell::Cell::new(0)));
    let make = |cx: &mut TestAppContext, i: usize| {
        cx.update(|app| {
            app.open_window(Default::default(), |window, app| {
                window.set_scroll_layers(i == 0);
                app.new(|_| ListProbe {
                    radius,
                    built_rows: counts[i].clone(),
                })
            })
            .unwrap()
        })
    };
    let handles = [make(cx, 0), make(cx, 1)];
    // Use independent renderer caches for the tiled and full-redraw paths.
    let mut renderers =
        handles.map(|_| gpui_apple::metal_renderer::MetalHeadlessRenderer::new().unwrap());
    let mut reused_rows = false;
    let mut first_row = 0i32;
    for (frame, dy) in [0, -16, -16, -16, -16, -16, 16, 16].into_iter().enumerate() {
        first_row -= dy / 16;
        for count in &counts {
            count.set(0);
        }
        let [actual, expected] = std::array::from_fn(|i| {
            cx.update_window(handles[i].into(), |_, window, app| {
                if dy != 0 {
                    window.dispatch_event(
                        PlatformInput::Scroll(ScrollEvent {
                            position: point(px(20.), px(20.)),
                            delta: ScrollDelta::Pixels(point(px(0.), px(dy as f32))),
                            touch_phase: TouchPhase::Moved,
                            ..Default::default()
                        }),
                        app,
                    );
                }
                window.draw(app).clear(app);
                let scene = window.painted_scene();

                if i == 1 {
                    assert!(scene.layers.frames.is_empty());
                }
                let scale = window.scale_factor();
                let extent = size(
                    DevicePixels((88. * scale) as i32),
                    DevicePixels((80. * scale) as i32),
                );
                let image = renderers[i].render_scene_to_image(scene, extent).unwrap();
                for slot in 0..4 {
                    let x = (20. * scale) as u32;
                    let y = ((8 + 16 * slot) as f32 * scale) as u32;
                    assert_eq!(
                        image.get_pixel(x, y).0,
                        [0x30, 0x50, (first_row + slot) as u8, 255],
                        "wrong visible row on frame at {first_row}"
                    );
                }
                assert_eq!(
                    image
                        .get_pixel((20. * scale) as u32, (70. * scale) as u32)
                        .0,
                    [255; 4],
                    "list viewport clip"
                );
                image
            })
            .unwrap()
        });
        if radius > px(0.)
            && let Some(dir) = std::env::var_os("RUSTUI_RENDER_PROOF_IMAGES")
        {
            actual
                .save(std::path::Path::new(&dir).join(format!("rounded-scroll-{frame}.png")))
                .unwrap();
        }
        reused_rows |= dy != 0 && counts[0].get() < counts[1].get();
        assert!(
            actual.as_raw() == expected.as_raw(),
            "composited frame differs at first row {first_row}"
        );
    }
    assert!(
        reused_rows,
        "the retained list must reuse visible rows on a scroll frame"
    );
}

#[test]
fn stage_g_copy_and_scissored_clear_preserve_every_bgra_byte() {
    gpui_apple::metal_renderer::MetalRenderer::test_damage_shader_pixels().unwrap();
}

#[test]
fn stage_g_damage_planner_classifies_scene_changes() {
    gpui_apple::metal_renderer::MetalRenderer::test_base_damage_planner();
}

#[test]
fn stage_g_partial_scene_matches_full_draw_with_depth_and_tiled_paths() {
    gpui_apple::metal_renderer::MetalRenderer::test_scissored_scene_pixels().unwrap();
}

struct TextureProbe {
    texture: gpui::DynamicTexture,
}

impl Render for TextureProbe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let texture = self.texture;
        gpui::canvas(
            |_, _, _| (),
            move |bounds, (), window, _| window.paint_dynamic_texture(bounds, texture).unwrap(),
        )
        .size(px(32.))
    }
}

#[gpui::test]
fn metal_texture_upload_updates_retained_scene_pixels(cx: &mut TestAppContext) {
    let mut metal = gpui_apple::metal_renderer::MetalHeadlessRenderer::new().unwrap();
    let handle = cx.update(|app| {
        app.open_window(Default::default(), |window, app| {
            // Premultiplied BGRA red, eight device pixels on each side.
            let texture = window
                .create_dynamic_texture(
                    size(DevicePixels(8), DevicePixels(8)),
                    &[0, 0, 255, 255].repeat(64),
                    32,
                )
                .unwrap();
            app.new(|_| TextureProbe { texture })
        })
        .unwrap()
    });
    let texture = handle.update(cx, |probe, _, _| probe.texture).unwrap();
    cx.update_window(handle.into(), |_, window, app| {
        window.draw(app).clear(app);
        let extent = size(DevicePixels(64), DevicePixels(64));
        let mut kept = Scene::default();
        let painted = window.painted_scene();
        assert_eq!(painted.polychrome_sprites.len(), 1);
        kept.replay(0..painted.len(), painted);
        kept.finish();
        let initial = metal.render_scene_to_image(&kept, extent).unwrap();
        assert_eq!(initial.get_pixel(12, 12).0, [255, 0, 0, 255]);
        window
            .update_dynamic_texture(
                texture,
                gpui::Bounds::new(
                    point(DevicePixels(0), DevicePixels(0)),
                    size(DevicePixels(4), DevicePixels(4)),
                ),
                &[255, 0, 0, 255].repeat(16),
                16,
            )
            .unwrap();

        // The CPU scene retains the original sprite. Only the sampled texture changed.
        let after = metal.render_scene_to_image(&kept, extent).unwrap();
        assert_eq!(after.get_pixel(12, 12).0, [0, 0, 255, 255]);
        assert_eq!(after.get_pixel(52, 52).0, [255, 0, 0, 255]);
        window.draw(app).clear(app);
        let fresh = metal
            .render_scene_to_image(window.painted_scene(), extent)
            .unwrap();
        assert!(
            after.as_raw() == fresh.as_raw(),
            "retained texture differs from fresh paint"
        );
        window.remove_dynamic_texture(texture);
    })
    .unwrap();
}

#[gpui::test]
fn metal_texture_upload_precedes_other_renderer_readback(cx: &mut TestAppContext) {
    // Isolate the process-wide upload queue from the other rendering tests.
    const CHILD: &str = "RUSTUI_METAL_UPLOAD_ORDER_TEST_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "metal_texture_upload_precedes_other_renderer_readback",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(
            child.status.success(),
            "isolated Metal upload ordering test failed\n{}{}",
            String::from_utf8_lossy(&child.stdout),
            String::from_utf8_lossy(&child.stderr),
        );
        return;
    }

    use gpui_apple::metal_renderer::MetalHeadlessRenderer;
    let mut reader = MetalHeadlessRenderer::new().unwrap();
    let mut peer = MetalHeadlessRenderer::new().unwrap();
    let handle = cx.update(|app| {
        app.open_window(Default::default(), |window, app| {
            let texture = window
                .create_dynamic_texture(
                    size(DevicePixels(8), DevicePixels(8)),
                    &[0, 0, 255, 255].repeat(64),
                    32,
                )
                .unwrap();
            app.new(|_| TextureProbe { texture })
        })
        .unwrap()
    });
    let texture = handle.update(cx, |probe, _, _| probe.texture).unwrap();
    cx.update_window(handle.into(), |_, window, app| {
        window.draw(app).clear(app);
        let extent = size(DevicePixels(64), DevicePixels(64));
        let scene = window.painted_scene();
        let initial = reader.render_scene_to_image(scene, extent).unwrap();
        assert_eq!(initial.get_pixel(12, 12).0, [255, 0, 0, 255]);

        window
            .update_dynamic_texture(
                texture,
                gpui::Bounds::new(
                    point(DevicePixels(0), DevicePixels(0)),
                    size(DevicePixels(4), DevicePixels(4)),
                ),
                &[255, 0, 0, 255].repeat(16),
                16,
            )
            .unwrap();
        let scene = window.painted_scene();
        let before_peer_submit = reader
            .test_readback_before_peer_submit(&mut peer, scene, extent)
            .unwrap();
        let after_peer_submit = reader.render_scene_to_image(scene, extent).unwrap();
        // The upload scheduled a repaint, so close the window before dropping its texture.
        window.remove_window();
        window.remove_dynamic_texture(texture);

        assert_eq!(after_peer_submit.get_pixel(12, 12).0, [0, 0, 255, 255]);
        assert_eq!(
            before_peer_submit.get_pixel(12, 12).0,
            [0, 0, 255, 255],
            "the reader must see the upload before the peer frame submits"
        );
        assert_eq!(before_peer_submit.get_pixel(52, 52).0, [255, 0, 0, 255]);
    })
    .unwrap();
}

#[test]
fn standalone_metal_renderer_defers_presentation_order_registration() {
    const CHILD: &str = "RUSTUI_STANDALONE_PRESENTATION_ORDER_TEST_CHILD";
    if std::env::var_os(CHILD).is_some() {
        gpui_apple::metal_renderer::MetalHeadlessRenderer::test_standalone_presentation_order()
            .unwrap();
        return;
    }

    // The presentation toggle is process-wide and read once by Fast.
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "standalone_metal_renderer_defers_presentation_order_registration",
        ])
        .env(CHILD, "1")
        .env("GPUI_FAST_IMMEDIATE_PRESENT", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "isolated presentation order test failed\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

#[test]
fn metal_texture_upload_setup_failure_preserves_pending_data() {
    use gpui_apple::metal_renderer::MetalHeadlessRenderer;
    MetalHeadlessRenderer::test_upload_setup_failure_preserves_pending().unwrap();
}

#[test]
fn stage_g_retained_surfaces_obey_the_window_budget_on_metal() {
    gpui_apple::metal_renderer::MetalRenderer::test_retained_texture_allocations().unwrap();
}

#[test]
fn stage_g_scroll_blits_and_repairs_match_fresh_frames_in_both_directions() {
    gpui_apple::metal_renderer::MetalRenderer::test_retained_scroll_blits().unwrap();
}

#[test]
fn stage_g_retained_frame_modes_preserve_pixels_and_skip_acquisition() {
    gpui_apple::metal_renderer::MetalRenderer::test_damage_frames().unwrap();
}
#[test]
fn stage_g_planned_partial_frames_preserve_pixels() {
    gpui_apple::metal_renderer::MetalRenderer::test_damage_partials().unwrap();
}
#[test]
fn stage_g_verification_disables_a_window_on_first_bad_pixel() {
    gpui_apple::metal_renderer::MetalRenderer::test_damage_verify().unwrap();
}

#[test]
fn deferred_layer_replay_preserves_each_painted_quads_owner_and_revision() {
    use gpui::{Bounds, ContentMask, Quad, ScaledPixels};
    Scene::with_fast_damage_provenance(|| {
        let bounds = |x, width| {
            Bounds::new(
                point(ScaledPixels(x), ScaledPixels(0.)),
                size(ScaledPixels(width), ScaledPixels(20.)),
            )
        };
        let paint_bounds = bounds(0., 60.);
        let mut original = Scene::default();
        original.push_layer(paint_bounds);
        for (x, owner, revision) in [(0., 11, 31), (30., 12, 32)] {
            let b = bounds(x, 10.);
            Scene::with_test_scroll_owner(owner, || {
                original.with_test_damage_region(b, revision, |scene| {
                    scene.insert_primitive(Quad {
                        bounds: b,
                        content_mask: ContentMask {
                            bounds: paint_bounds,
                        },
                        background: rgb(0x009955).into(),
                        ..Default::default()
                    });
                });
            });
        }
        original.pop_layer();
        original.finish();
        let mut replayed = Scene::default();
        replayed.replay(0..original.len(), &original);
        replayed.finish();
        let mut ids = Vec::new();
        for (scene, reused) in [(&original, false), (&replayed, true)] {
            assert_eq!(scene.quads.len(), 2);
            for (i, quad) in scene.quads.iter().enumerate() {
                let (owner, rev) = if quad.bounds.origin.x == ScaledPixels(0.) {
                    (11, 31)
                } else {
                    assert_eq!(quad.bounds.origin.x, ScaledPixels(30.));
                    (12, 32)
                };
                assert_eq!(scene.fast_scroll_owner(0, i), owner);
                let region = scene.fast_damage_region(0, i).unwrap();
                assert_eq!((region.bounds, region.revision), (quad.bounds, rev));
                let (id, replay) = scene.fast_damage_source(0, i).unwrap();
                assert_ne!(id, 0);
                assert_eq!(replay, reused);
                if reused {
                    assert_eq!(ids[i], id);
                } else {
                    ids.push(id);
                }
            }
        }
        assert_ne!(ids[0], ids[1]);
    });
}

#[test]
fn mixed_primitive_batches_keep_the_same_order_and_pixels_after_replay() {
    use gpui::{Bounds, ContentMask, Quad, ScaledPixels, Underline};

    let bounds = Bounds::new(
        point(ScaledPixels(0.), ScaledPixels(0.)),
        size(ScaledPixels(32.), ScaledPixels(32.)),
    );
    let mask = ContentMask { bounds };
    let quad = |color| Quad {
        bounds,
        content_mask: mask,
        background: rgb(color).into(),
        ..Default::default()
    };
    let mut painted = Scene::default();
    painted.insert_primitive(quad(0x123456));
    painted.push_layer(bounds);
    painted.insert_primitive(Underline {
        order: 0,
        pad: 0,
        bounds,
        content_mask: mask,
        color: rgb(0xf81731).into(),
        thickness: ScaledPixels(1.),
        wavy: false.into(),
    });
    painted.pop_layer();
    painted.insert_primitive(Quad {
        bounds: Bounds::new(
            point(ScaledPixels(16.), ScaledPixels(0.)),
            size(ScaledPixels(16.), ScaledPixels(32.)),
        ),
        ..quad(0x328a57)
    });
    painted.finish();

    let mut replayed = Scene::default();
    replayed.replay(0..painted.len(), &painted);
    replayed.finish();
    for scene in [&painted, &replayed] {
        assert_eq!(
            scene
                .batches()
                .map(|batch| batch.label())
                .collect::<Vec<_>>(),
            ["quads (1)", "underlines (1)", "quads (1)"]
        );
    }

    let viewport = size(DevicePixels(32), DevicePixels(32));
    let render = |scene| {
        gpui_apple::metal_renderer::MetalHeadlessRenderer::new()
            .unwrap()
            .render_scene_to_image(scene, viewport)
            .unwrap()
    };
    let original = render(&painted);
    assert_ne!(original.get_pixel(4, 4), original.get_pixel(20, 4));
    assert_eq!(original, render(&replayed));
}

#[test]
fn clipping_uses_transformed_sprite_bounds_for_overlap_and_replay() {
    use gpui::{
        AtlasTextureId, AtlasTextureKind, AtlasTile, Bounds, ContentMask, MonochromeSprite, Quad,
        ScaledPixels, SpriteAnimationId, SubpixelSprite, TileId, TransformationMatrix,
    };

    let square = |x| {
        Bounds::new(
            point(ScaledPixels(x), ScaledPixels(0.)),
            size(ScaledPixels(8.), ScaledPixels(8.)),
        )
    };
    let mask = ContentMask { bounds: square(8.) };
    let tile = |kind| AtlasTile {
        texture_id: AtlasTextureId { index: 0, kind },
        tile_id: TileId(0),
        padding: 0,
        bounds: Bounds::new(
            point(DevicePixels(0), DevicePixels(0)),
            size(DevicePixels(8), DevicePixels(8)),
        ),
    };
    let shifted = TransformationMatrix::unit().translate(point(ScaledPixels(8.), ScaledPixels(0.)));
    let mono = MonochromeSprite {
        order: 0,
        animation: SpriteAnimationId::NONE,
        tile: tile(AtlasTextureKind::Monochrome),
        bounds: square(0.),
        content_mask: mask,
        color: black(),
        transformation: shifted,
    };
    let subpixel = SubpixelSprite {
        order: 0,
        pad: 0,
        tile: tile(AtlasTextureKind::Subpixel),
        bounds: square(0.),
        content_mask: mask,
        color: black(),
        transformation: shifted,
    };

    let mut scene = Scene::default();
    scene.insert_primitive(MonochromeSprite {
        transformation: TransformationMatrix::unit(),
        ..mono
    });
    scene.insert_primitive(SubpixelSprite {
        transformation: TransformationMatrix::unit(),
        ..subpixel
    });
    scene.insert_primitive(mono);
    scene.insert_primitive(subpixel);
    scene.insert_primitive(Quad {
        bounds: mask.bounds,
        content_mask: mask,
        background: white().into(),
        ..Default::default()
    });
    scene.finish();

    let mut replayed = Scene::default();
    replayed.replay(0..scene.len(), &scene);
    replayed.finish();
    for scene in [&scene, &replayed] {
        assert_eq!(scene.monochrome_sprites.len(), 1);
        assert_eq!(scene.subpixel_sprites.len(), 1);
        assert!(scene.monochrome_sprites[0].order < scene.quads[0].order);
        assert!(scene.subpixel_sprites[0].order < scene.quads[0].order);
    }
}

#[test]
fn declared_editor_row_invalidates_on_style_only_changes() {
    use gpui::{StrikethroughStyle, TextRun, TextSystem, UnderlineStyle, WindowTextSystem, font};
    use std::sync::Arc;

    let text = WindowTextSystem::new(Arc::new(TextSystem::new(Arc::new(
        gpui_apple::AppleTextSystem::new(),
    ))));
    let base = TextRun {
        len: 3,
        font: font(".SystemUIFont"),
        color: black(),
        ..Default::default()
    };
    let shape = |runs: &[TextRun]| text.shape_line("row".into(), px(16.), runs, None);
    let original = shape(std::slice::from_ref(&base));
    assert!(original.same_paint_as(&shape(std::slice::from_ref(&base))));
    for styled in [
        TextRun {
            color: white(),
            ..base.clone()
        },
        TextRun {
            background_color: Some(white()),
            ..base.clone()
        },
        TextRun {
            underline: Some(UnderlineStyle {
                thickness: px(1.),
                ..Default::default()
            }),
            ..base.clone()
        },
        TextRun {
            strikethrough: Some(StrikethroughStyle {
                thickness: px(1.),
                ..Default::default()
            }),
            ..base.clone()
        },
    ] {
        assert!(!original.same_paint_as(&shape(std::slice::from_ref(&styled))));
        let first = shape(&[
            TextRun {
                len: 1,
                ..styled.clone()
            },
            TextRun {
                len: 2,
                ..base.clone()
            },
        ]);
        let second = shape(&[
            TextRun { len: 2, ..styled },
            TextRun {
                len: 1,
                ..base.clone()
            },
        ]);
        assert!(
            !first.same_paint_as(&second),
            "moving a decoration boundary must invalidate the row"
        );
    }
}

#[test]
fn metal_distinguishes_srgb_and_oklab_gradient_pixels() {
    use gpui::{
        Bounds, ColorSpace, ContentMask, Quad, ScaledPixels, linear_color_stop, linear_gradient,
    };
    let mut metal = gpui_apple::metal_renderer::MetalHeadlessRenderer::new().unwrap();
    let gradient = linear_gradient(
        90.,
        linear_color_stop(rgb(0xff0000), 0.),
        linear_color_stop(rgb(0x0000ff), 1.),
    );
    let bounds = Bounds::new(
        point(ScaledPixels(8.), ScaledPixels(8.)),
        size(ScaledPixels(32.), ScaledPixels(32.)),
    );
    let mut draw = |space| {
        let mut scene = Scene::default();
        scene.insert_primitive(Quad {
            bounds,
            content_mask: ContentMask { bounds },
            background: gradient.color_space(space),
            ..Default::default()
        });
        scene.finish();
        metal
            .render_scene_to_image(&scene, size(DevicePixels(48), DevicePixels(48)))
            .unwrap()
    };
    let srgb = draw(ColorSpace::Srgb);
    let oklab = draw(ColorSpace::Oklab);
    assert_ne!(srgb.get_pixel(24, 24), oklab.get_pixel(24, 24));
    assert_eq!(srgb.get_pixel(0, 0), oklab.get_pixel(0, 0));
}

#[gpui::test]
fn paint_order_trace_identifies_flat_and_rounded_quads_by_element(cx: &mut gpui::TestAppContext) {
    use gpui::{
        AppContext as _, Bounds, Corners, IntoElement, Render, Styled as _, fill, point, px, rgb,
        size,
    };
    // OnceLock reads these switches at startup. Run the probe in an isolated process.
    if std::env::var("RUSTUI_DAMAGE").as_deref() != Ok("1")
        || std::env::var("RUSTUI_G_R2_ORDER_TRACE").as_deref() != Ok("1")
    {
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "paint_order_trace_identifies_flat_and_rounded_quads_by_element",
            ])
            .env("RUSTUI_DAMAGE", "1")
            .env("RUSTUI_G_R2_ORDER_TRACE", "1")
            .output()
            .unwrap();
        assert!(
            child.status.success(),
            "isolated paint-order probe failed\n{}{}",
            String::from_utf8_lossy(&child.stdout),
            String::from_utf8_lossy(&child.stderr),
        );
        return;
    }
    struct Owners;
    impl Render for Owners {
        fn render(
            &mut self,
            _: &mut gpui::Window,
            _: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            gpui::canvas(
                |_, _, _| (),
                |_, (), window, _| {
                    for (name, color, y) in [("first", 0xf81731, 8.), ("second", 0x328a57, 64.)] {
                        window.with_id(name, |window| {
                            let bounds =
                                |x| Bounds::new(point(px(x), px(y)), size(px(32.), px(32.)));
                            window.paint_quad(fill(bounds(8.), rgb(color)));
                            window.paint_quad(
                                fill(bounds(56.), rgb(color)).corner_radii(Corners::all(px(6.))),
                            );
                        });
                    }
                },
            )
            .size(px(128.))
        }
    }
    let handle = cx.update(|app| {
        app.open_window(Default::default(), |_, app| app.new(|_| Owners))
            .unwrap()
    });
    handle
        .update(cx, |_, window, app| {
            window.draw(app).clear(app);
            let scene = window.painted_scene();
            let mut owners = Vec::new();
            for color in [0xf81731, 0x328a57] {
                let mut ids = Vec::new();
                for (i, quad) in scene.quads.iter().enumerate() {
                    if quad.background.as_solid() == Some(rgb(color).into()) {
                        ids.push(
                            scene
                                .fast_damage_order_identity(0, i)
                                .expect("every quad piece must retain its element and paint index"),
                        );
                    }
                }
                assert!(ids.len() >= 2, "must include both flat and rounded paint");
                assert!(ids.iter().all(|id| id.0 == ids[0].0));
                let mut indices: Vec<_> = ids.iter().map(|id| id.1).collect();
                indices.sort_unstable();
                indices.dedup();
                assert_eq!(
                    indices.len(),
                    ids.len(),
                    "each piece has its own paint operation"
                );
                owners.push(ids[0].0);
            }
            assert_ne!(owners[0], owners[1]);
        })
        .unwrap();
}

#[test]
fn ascii_source_runs_match_incremental_core_text_insertion() {
    use gpui::{FontRun, LineLayout, PlatformTextSystem, font};

    let fonts = gpui_apple::AppleTextSystem::new();
    let body = fonts.font_id(&font("Menlo")).unwrap();
    let keyword = fonts.font_id(&font(".SystemUIFont")).unwrap();
    let text = "    let value_5004 = 5004;";
    let runs = [
        FontRun {
            font_id: body,
            len: 4,
        },
        FontRun {
            font_id: keyword,
            len: 0,
        },
        FontRun {
            font_id: keyword,
            len: 3,
        },
        FontRun {
            font_id: body,
            len: text.len() - 7,
        },
    ];
    let glyphs = |shape: &LineLayout| {
        shape
            .runs
            .iter()
            .flat_map(|run| {
                run.glyphs
                    .iter()
                    .map(|g| (run.font_id, g.id, g.position, g.index, g.is_emoji))
            })
            .collect::<Vec<_>>()
    };

    // The suffix lies outside the runs. The non-ASCII suffix selects
    // incremental insertion while CoreText shapes the same prefix.
    let expected = fonts.layout_line(&format!("{text}é"), px(13.), &runs);
    let actual = fonts.layout_line(&format!("{text}!~"), px(13.), &runs);
    assert_eq!(actual.len, expected.len);
    assert_eq!(actual.width, expected.width);
    assert_eq!(actual.ascent, expected.ascent);
    assert_eq!(actual.descent, expected.descent);
    assert_eq!(glyphs(&actual), glyphs(&expected));

    let fully_covered = fonts.layout_line(text, px(13.), &runs);
    assert_eq!(fully_covered.len, text.len());
    assert_eq!(fully_covered.width, actual.width);
    assert_eq!(glyphs(&fully_covered), glyphs(&actual));
}

#[test]
fn gutter_digit_pair_probes_keep_native_positions_and_fallback_fonts() {
    use gpui::{FontRun, PlatformTextSystem as _};
    use std::sync::Arc;

    let native = Arc::new(gpui_apple::AppleTextSystem::new());
    let window = gpui::WindowTextSystem::new(Arc::new(gpui::TextSystem::new(native.clone())));
    let mut fallback = gpui::font("Zapf Dingbats");
    fallback.fallbacks = Some(gpui::FontFallbacks::from_fonts(vec!["Menlo".into()]));
    let requests = [
        gpui::font("Menlo"),
        gpui::font("Hoefler Text"),
        gpui::font("Times").italic(),
        fallback,
    ];
    fn assert_layout_eq(actual: &gpui::LineLayout, reference: &gpui::LineLayout, label: &str) {
        assert_eq!(actual.font_size, reference.font_size, "{label}");
        assert_eq!(actual.width, reference.width, "{label}");
        assert_eq!(
            (actual.ascent, actual.descent, actual.len),
            (reference.ascent, reference.descent, reference.len),
            "{label}"
        );
        assert_eq!(actual.runs.len(), reference.runs.len(), "{label}");
        for (a, b) in actual.runs.iter().zip(&reference.runs) {
            assert_eq!(
                (a.font_id, a.glyphs.len()),
                (b.font_id, b.glyphs.len()),
                "{label}"
            );
            for (a, b) in a.glyphs.iter().zip(&b.glyphs) {
                assert_eq!(
                    (a.id, a.index, a.position, a.is_emoji),
                    (b.id, b.index, b.position, b.is_emoji),
                    "{label}"
                );
            }
        }
    }
    for (index, font) in requests.into_iter().enumerate() {
        let id = native.font_id(&font).unwrap();
        if index == 3 {
            assert!(
                native.glyph_for_char(id, '5').is_none(),
                "fixture needs a native fallback"
            );
        }
        for size in [13., 16.] {
            for text in ["5", "05", "06", "07", "5005", "5006", "5007"] {
                let run = gpui::TextRun {
                    len: text.len(),
                    font: font.clone(),
                    ..Default::default()
                };
                let actual = window.layout_line(text, gpui::px(size), &[run], None);
                // A zero-byte trailing run selects the generic native path without
                // moving any glyph or changing the configured point size.
                let generic = |s: &str| {
                    native.layout_line(
                        s,
                        gpui::px(size),
                        &[
                            FontRun {
                                len: s.len(),
                                font_id: id,
                            },
                            FontRun {
                                len: 0,
                                font_id: id,
                            },
                        ],
                    )
                };
                let mut reference = generic(text);
                let probe = native.layout_line(
                    text,
                    gpui::px(size),
                    &[FontRun {
                        len: text.len(),
                        font_id: id,
                    }],
                );
                let label = format!("{text} at {size} in {font:?}");
                assert_layout_eq(&probe, &reference, &label);
                if index == 3 {
                    assert!(reference.runs.iter().all(|run| run.font_id != id));
                } else if text.len() > 2 {
                    // The predecessor accumulates measured glyph advances and pair
                    // adjustments in f32. CoreText sums the full line in f64.
                    // Reconstruct the original x positions from independent native
                    // measurements. The native IDs, fonts and other metrics stay exact.
                    assert_eq!(reference.runs.len(), 1);
                    let glyphs = &mut reference.runs[0].glyphs;
                    assert_eq!(glyphs.len(), text.len());
                    let mut x = 0.0_f32;
                    for right in 1..text.len() {
                        let left_advance = f32::from(generic(&text[right - 1..right]).width);
                        let pair = generic(&text[right - 1..=right]);
                        let native_x = f32::from(pair.runs[0].glyphs[1].position.x);
                        let kern = native_x - left_advance;
                        x += left_advance + kern;
                        glyphs[right].position.x = gpui::px(x);
                    }
                    reference.width =
                        gpui::px(x + f32::from(generic(&text[text.len() - 1..]).width));
                }
                assert_layout_eq(&actual, &reference, &label);
            }
        }
    }
}

#[test]
fn view_size_sampling_counts_nested_primitives_only_when_enabled() {
    const CHILD: &str = "RUSTUI_VIEW_SIZE_TEST_CHILD";
    const FLAG: &str = "RUSTUI_G_R2_VIEW_SIZES";
    const RECORD: &str = "RUSTUI_G_R2_VIEW_SIZE ";
    if std::env::var_os(CHILD).is_some() {
        gpui_apple::metal_renderer::MetalRenderer::test_sample_recursive_view_sizes();
        return;
    }

    for enabled in [false, true] {
        let mut probe = std::process::Command::new(std::env::current_exe().unwrap());
        probe
            .args([
                "--exact",
                "view_size_sampling_counts_nested_primitives_only_when_enabled",
            ])
            .env(CHILD, "1")
            .env("RUSTUI_FRAME_LOG", "0")
            .env_remove(FLAG);
        if enabled {
            probe.env(FLAG, "1");
        }
        let result = probe.output().unwrap();
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(result.status.success(), "sampler probe failed: {stderr}");
        let records: Vec<_> = stderr
            .lines()
            .filter_map(|line| line.strip_prefix(RECORD))
            .collect();
        if enabled {
            // One root quad, one rounded-clip sprite, and two child quads.
            assert_eq!(records, ["0 4"]);
        } else {
            assert!(records.is_empty(), "disabled sampler emitted {records:?}");
        }
    }
}

mod appkit_prompt {
    use super::*;
    use std::{
        ffi::{c_char, c_void},
        process::{Command, Stdio},
        time::{Duration, Instant},
    };

    const CHILD: &str = "RUSTUI_APPKIT_PROMPT_TEST_CHILD";
    const SHEET_TIMEOUT: Duration = Duration::from_secs(5);
    const CHILD_TIMEOUT: Duration = Duration::from_secs(15);
    // NSAlertSecondButtonReturn.
    const RESPONSE: isize = 1001;
    const EXPECTED_RESPONSE: usize = 1001;

    #[test]
    fn shipping_sheet_delivers_response() {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .env(CHILD, "1")
            .args([
                "--list",
                "--exact",
                "appkit_prompt::shipping_sheet_delivers_response",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + CHILD_TIMEOUT;
        let timed_out = loop {
            if child.try_wait().unwrap().is_some() {
                break false;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                break true;
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        let output = child.wait_with_output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !timed_out
                && output.status.success()
                && stderr.contains(&format!("received AppKit response {EXPECTED_RESPONSE}")),
            "AppKit child failed (timeout: {timed_out}, status: {}):\n{stderr}",
            output.status,
        );
        eprint!("{stderr}");
    }

    // libtest runs tests on workers. In the dedicated child only, the Mach-O
    // initializer registers a main-thread exit callback. The child only lists
    // tests, so the callback runs after GPUI has registered its AppKit classes.
    #[used]
    #[unsafe(link_section = "__DATA,__mod_init_func,mod_init_funcs")]
    static APPKIT_CHILD: extern "C" fn() = register_child;

    unsafe extern "C" {
        fn atexit(callback: extern "C" fn()) -> std::ffi::c_int;
        fn _exit(status: std::ffi::c_int) -> !;
    }

    fn finish_child(status: i32) -> ! {
        // SAFETY: This dedicated child is already exiting. Do not re-enter atexit.
        unsafe { _exit(status) }
    }

    extern "C" fn register_child() {
        if std::env::var_os(CHILD).as_deref() != Some(std::ffi::OsStr::new("1")) {
            return;
        }

        // SAFETY: The callback is a static C ABI function and owns the child run.
        if unsafe { atexit(run_child) } != 0 {
            finish_child(1);
        }
    }

    extern "C" fn run_child() {
        let result = std::panic::catch_unwind(|| {
            gpui_platform::application().run(|cx| {
                let window = cx
                    .open_window(Default::default(), |_, cx| {
                        cx.new(|_| RenderProbe { dark: false })
                    })
                    .expect("open real AppKit window");
                cx.activate(true);
                let mut receiver = window
                    .update(cx, |_, window, cx| {
                        window.activate_window();
                        window.prompt(
                            gpui::PromptLevel::Info,
                            "Rendering parity: native sheet",
                            None,
                            &["First", "Second"],
                            cx,
                        )
                    })
                    .expect("request shipping prompt");
                let timer = cx.background_executor().clone();

                cx.spawn(async move |_| {
                    let deadline = Instant::now() + SHEET_TIMEOUT;
                    while !end_attached_sheet() {
                        if Instant::now() >= deadline {
                            eprintln!("no AppKit sheet attached within {SHEET_TIMEOUT:?}");
                            finish_child(1);
                        }
                        timer.timer(Duration::from_millis(10)).await;
                    }
                    eprintln!("attached AppKit sheet dismissed with response {RESPONSE}");

                    loop {
                        match receiver.try_recv() {
                            Ok(Some(actual)) if actual == EXPECTED_RESPONSE => {
                                eprintln!("received AppKit response {actual}");
                                finish_child(0);
                            }
                            Ok(None) if Instant::now() < deadline => {
                                timer.timer(Duration::from_millis(10)).await;
                            }
                            result => {
                                eprintln!("expected response {EXPECTED_RESPONSE} within {SHEET_TIMEOUT:?}, got {result:?}");
                                finish_child(1);
                            }
                        }
                    }
                })
                .detach();
            });
        });
        eprintln!("AppKit child returned without proving the response: {result:?}");
        finish_child(1);
    }

    fn end_attached_sheet() -> bool {
        type Object = *mut c_void;
        type Selector = *const c_void;

        #[link(name = "objc")]
        unsafe extern "C" {
            fn objc_getClass(name: *const c_char) -> Object;
            fn sel_registerName(name: *const c_char) -> Selector;
            fn objc_msgSend();
        }

        // SAFETY: This runs on the AppKit main thread. The getters return
        // Objective-C objects, and endSheet:returnCode: takes a window and
        // an NSInteger. The child owns the only document window in this app.
        unsafe {
            let get: unsafe extern "C" fn(Object, Selector) -> Object =
                std::mem::transmute(objc_msgSend as *const ());
            let end: unsafe extern "C" fn(Object, Selector, Object, isize) =
                std::mem::transmute(objc_msgSend as *const ());
            let app = get(
                objc_getClass(c"NSApplication".as_ptr()),
                sel_registerName(c"sharedApplication".as_ptr()),
            );
            let window = get(app, sel_registerName(c"mainWindow".as_ptr()));
            let sheet = get(window, sel_registerName(c"attachedSheet".as_ptr()));
            if sheet.is_null() {
                return false;
            }
            end(
                window,
                sel_registerName(c"endSheet:returnCode:".as_ptr()),
                sheet,
                RESPONSE,
            );
            true
        }
    }
}
