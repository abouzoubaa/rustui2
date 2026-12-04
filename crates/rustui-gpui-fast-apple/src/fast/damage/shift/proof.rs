// SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::fast::damage::{inputs, plan, retained, shaders::proof::read};
use gpui::{Bounds, ContentMask, Quad, ScaledPixels, point, size};

fn bounds(x: f32, y: f32, w: f32, h: f32) -> Bounds<ScaledPixels> {
    Bounds::new(
        point(ScaledPixels(x), ScaledPixels(y)),
        size(ScaledPixels(w), ScaledPixels(h)),
    )
}
fn scene(offset: f32, stripe: u32, footer: u32) -> Scene {
    let mut scene = Scene::default();
    let view = bounds(0., 0., 128., 128.);
    let clip = bounds(8., 8., 96., 112.);
    let mut quad = |bounds, mask, color| {
        scene.insert_primitive(Quad {
            bounds,
            content_mask: ContentMask { bounds: mask },
            background: gpui::rgb(color).into(),
            ..Quad::default()
        });
    };
    quad(view, view, 0x304050);
    for row in -3i32..20 {
        let color = 0x008800 + (row + 5) as u32 * 0x10003;
        quad(
            bounds(12., 10. + row as f32 * 10. + offset, 82., 8.),
            clip,
            color,
        );
    }
    // A stationary stripe inside the moving clip and a stationary footer outside it.
    quad(bounds(48., 40., 8., 5.), clip, stripe);
    quad(bounds(0., 122., 128., 4.), view, footer);
    scene.finish();
    scene
}

impl MetalRenderer {
    /// Check forward and reverse GPU shifts against full redraws, including stationary pixels.
    pub fn test_retained_scroll_blits() -> Result<()> {
        objc2::rc::autoreleasepool(|_| {
            let mut renderer = Self::new_headless(Default::default())?;
            let library = Self::shader_library(&renderer.device)?;
            let pipelines = Pipelines::new(&renderer.device, &library)?;
            let mut previous = retained::texture(&renderer.device, 128, 128)?;
            let mut next = retained::texture(&renderer.device, 128, 128)?;
            let reference = retained::texture(&renderer.device, 128, 128)?;
            let size = gpui::size(DevicePixels(128), DevicePixels(128));
            let view = Area::of(&bounds(0., 0., 128., 128.));
            let mut old_scene = scene(0., 0xffff00, 0xffffff);
            let command = renderer.render_frame(&old_scene, &previous, size)?;
            let mut old_pixels = read(&renderer, &command, &previous)?;
            for dy in [-3., -6., -9., -6., -3., 0.] {
                let new_scene = scene(dy, 0xffff00, 0xffffff);
                let sigs = |s| {
                    plan::signatures(s, &Default::default(), &inputs::dynamic)
                        .context("scroll scene signatures")
                };
                let plan = plan::plan(&sigs(&old_scene)?, &sigs(&new_scene)?, view)
                    .context("expected a usable scroll plan")?;
                let (from, to) = plan
                    .shift
                    .context("expected scrolling pixels to be copied")?;
                ensure!(!plan.damage.is_empty(), "expected an exposed strip");
                // Preserve the four stationary strips around the destination of the shift.
                let mut copies = vec![(from, to)];
                for strip in [
                    Area { y1: to.y0, ..view },
                    Area { y0: to.y1, ..view },
                    Area {
                        x1: to.x0,
                        y0: to.y0,
                        y1: to.y1,
                        ..view
                    },
                    Area {
                        x0: to.x1,
                        y0: to.y0,
                        y1: to.y1,
                        ..view
                    },
                ] {
                    if !strip.is_empty() {
                        copies.push((strip, strip));
                    }
                }
                let command = encode(
                    &mut renderer,
                    &new_scene,
                    &previous,
                    &next,
                    &copies,
                    &plan.damage,
                    &pipelines,
                )?;
                let actual = read(&renderer, &command, &next)?;
                let command = renderer.render_frame(&new_scene, &reference, size)?;
                let expected = read(&renderer, &command, &reference)?;
                ensure!(old_pixels != expected, "this scroll must change pixels");
                if let Some(i) = actual.iter().zip(&expected).position(|(a, b)| a != b) {
                    anyhow::bail!(
                        "offset {dy}, pixel ({}, {}), channel {}: {} != {}",
                        i / 4 % 128,
                        i / 4 / 128,
                        i % 4,
                        actual[i],
                        expected[i]
                    );
                }
                std::mem::swap(&mut previous, &mut next);
                old_scene = new_scene;
                old_pixels = expected;
            }
            // Two disjoint changes require the second encoder to load the first repair.
            let changed = scene(0., 0x0000ff, 0xff0000);
            let dirty = [
                Area::of(&bounds(48., 40., 8., 5.)),
                Area::of(&bounds(0., 122., 128., 4.)),
            ];
            let command = renderer.render_frame(&changed, &reference, size)?;
            let expected = read(&renderer, &command, &reference)?;
            for repairs in [&dirty[..1], &dirty[..]] {
                let command = encode(
                    &mut renderer,
                    &changed,
                    &previous,
                    &next,
                    &[(view, view)],
                    repairs,
                    &pipelines,
                )?;
                let actual = read(&renderer, &command, &next)?;
                if repairs.len() == 1 {
                    let footer = 4 * (123 * 128 + 1);
                    ensure!(
                        actual[footer..footer + 4] != expected[footer..footer + 4],
                        "omitting the footer must leave its old pixel"
                    );
                } else {
                    ensure!(
                        actual == expected,
                        "two disjoint repair passes must preserve every pixel"
                    );
                }
            }
            Ok(())
        })
    }
}
