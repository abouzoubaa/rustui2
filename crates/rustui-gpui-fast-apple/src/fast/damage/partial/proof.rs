// SPDX-License-Identifier: Apache-2.0
// Frame modes adapted from Havunen/gpui-ce, commit 28045891bfe87768a2c8e0aefd43403939844318,
// crates/gpui_apple/src/metal_renderer.rs and crates/gpui_render/src/retained.rs.
// Copyright 2022 - 2025 Zed Industries, Inc.; Havunen and gpui-ce contributors.
// RustUI modifications: headless byte comparisons and real display-link skip assertions.
use super::Scope;
use crate::{
    fast::damage::{
        inputs,
        plan::{self, Area},
        shaders::{Pipelines, proof::read},
    },
    metal_renderer::MetalRenderer,
};
use anyhow::{Context as _, Result};
use gpui::{DevicePixels, Scene};

use crate::fast::damage::retained::texture;

fn box_at(x: f32, y: f32, w: f32, h: f32) -> gpui::Bounds<gpui::ScaledPixels> {
    gpui::Bounds {
        origin: gpui::point(gpui::ScaledPixels(x), gpui::ScaledPixels(y)),
        size: gpui::size(gpui::ScaledPixels(w), gpui::ScaledPixels(h)),
    }
}
fn quad(scene: &mut Scene, x: f32, y: f32, w: f32, h: f32, color: gpui::Hsla, radius: f32) {
    scene.insert_primitive(gpui::Quad {
        bounds: box_at(x, y, w, h),
        content_mask: gpui::ContentMask {
            bounds: box_at(0., 0., 256., 256.),
            ..Default::default()
        },
        corner_radii: gpui::Corners::all(gpui::ScaledPixels(radius)),
        background: color.into(),
        ..Default::default()
    });
}
pub(in crate::fast::damage) fn partial_scene(case: &str, changed: bool) -> Result<Scene> {
    let mut scene = Scene::default();
    let color = |h, a| gpui::Hsla {
        h,
        s: 0.6,
        l: 0.45,
        a,
    };
    quad(
        &mut scene,
        0.,
        0.,
        256.,
        256.,
        color(0.6, if case == "translucent" { 0.2 } else { 1. }),
        0.,
    );
    match case {
        "gradient interpolation" | "path gradient interpolation" => {
            let bounds = box_at(12., 16., 48., 32.);
            let space = if changed {
                gpui::ColorSpace::Oklab
            } else {
                gpui::ColorSpace::Srgb
            };
            let background = gpui::linear_gradient(
                90.,
                gpui::linear_color_stop(gpui::rgb(0xff0000), 0.),
                gpui::linear_color_stop(gpui::rgb(0x0000ff), 1.),
            )
            .color_space(space);
            if case == "path gradient interpolation" {
                let mut shape = gpui::PathBuilder::fill();
                shape.move_to(gpui::point(gpui::px(12.), gpui::px(16.)));
                shape.line_to(gpui::point(gpui::px(60.), gpui::px(16.)));
                shape.line_to(gpui::point(gpui::px(12.), gpui::px(48.)));
                shape.close();
                scene.insert_primitive(gpui::PaintedPath::new(
                    shape.build()?,
                    1.,
                    gpui::ContentMask {
                        bounds: gpui::Bounds::new(
                            gpui::point(gpui::px(0.), gpui::px(0.)),
                            gpui::size(gpui::px(256.), gpui::px(256.)),
                        ),
                    },
                    background,
                ));
            } else {
                scene.insert_primitive(gpui::Quad {
                    bounds,
                    content_mask: gpui::ContentMask { bounds },
                    background,
                    ..Default::default()
                });
            }
        }
        "row hover" => {
            for row in 0..3 {
                quad(
                    &mut scene,
                    12.,
                    32. + row as f32 * 24.,
                    220.,
                    18.,
                    color(if row == 1 && changed { 0.1 } else { 0.7 }, 1.),
                    0.,
                );
                // Text-shaped unchanged foreground strokes cross the highlight.
                quad(
                    &mut scene,
                    24.,
                    38. + row as f32 * 24.,
                    72.,
                    3.,
                    color(0.9, 1.),
                    0.,
                );
            }
        }
        "caret blink" => {
            quad(&mut scene, 20., 40., 100., 3., color(0.8, 1.), 0.);
            if !changed {
                quad(&mut scene, 124., 36., 2., 14., color(0.2, 1.), 0.);
            }
        }
        "card move" | "translucent" => {
            quad(
                &mut scene,
                if changed { 54. } else { 40. },
                100.,
                48.,
                36.,
                color(0.15, 0.55),
                6.,
            );
            quad(&mut scene, 60., 112., 60., 40., color(0.8, 0.65), 8.);
        }
        "interleaved tiled paths" => {
            let path = |x: f32, color: gpui::Hsla| -> Result<gpui::PaintedPath> {
                let mut builder = gpui::PathBuilder::fill();
                builder.move_to(gpui::point(gpui::px(x), gpui::px(x)));
                builder.line_to(gpui::point(gpui::px(x + 30.), gpui::px(x)));
                builder.line_to(gpui::point(gpui::px(x), gpui::px(x + 30.)));
                builder.close();
                Ok(gpui::PaintedPath::new(
                    builder.build()?,
                    1.,
                    gpui::ContentMask {
                        bounds: gpui::Bounds::new(
                            gpui::point(gpui::px(0.), gpui::px(0.)),
                            gpui::size(gpui::px(256.), gpui::px(256.)),
                        ),
                    },
                    color.into(),
                ))
            };
            scene.insert_primitive(path(12., color(0.1, 0.7))?);
            quad(&mut scene, 8., 8., 40., 40., color(0.9, 0.3), 0.);
            scene.insert_primitive(path(16., color(if changed { 0.6 } else { 0.3 }, 0.7))?);
        }
        _ => anyhow::bail!("unknown partial proof"),
    }
    scene.finish();
    Ok(scene)
}

fn partial_pixels(case: &str) -> Result<()> {
    let mut renderer = MetalRenderer::new_headless(Default::default())?;
    renderer.update_transparency(case == "translucent");
    let size = gpui::size(DevicePixels(256), DevicePixels(256));
    let target = texture(&renderer.device, 256, 256)?;
    let reference = texture(&renderer.device, 256, 256)?;
    let old = partial_scene(case, false)?;
    let new = partial_scene(case, true)?;
    let view = Area::of(&box_at(0., 0., 256., 256.));
    let signatures = |s: &Scene| {
        plan::signatures(s, &Default::default(), &inputs::dynamic).context("signature extraction")
    };
    let plan = plan::plan(&signatures(&old)?, &signatures(&new)?, view)
        .context("expected a partial update")?;
    anyhow::ensure!(plan.shift.is_none(), "unexpected pixel shift");
    let area = plan
        .damage
        .into_iter()
        .reduce(|a, b| a.union(&b))
        .context("expected dirty pixels")?;
    anyhow::ensure!(
        area.area() < view.area() * plan::MAX_DAMAGE,
        "must execute a partial redraw"
    );
    let command = renderer.render_frame(&old, &target, size)?;
    let original = read(&renderer, &command, &target)?;
    let command = renderer.render_frame(&new, &reference, size)?;
    let expected = read(&renderer, &command, &reference)?;
    assert!(original != expected, "{case} must visibly change");
    let library = MetalRenderer::shader_library(&renderer.device)?;
    let pipelines = Pipelines::new(&renderer.device, &library)?;
    let scope = Scope::new(target.clone(), area, pipelines, true)?;
    let command = renderer.render_frame(&new, &target, size)?;
    let stats = scope.finish();
    assert!(
        stats.encoders >= 1,
        "{case}: must scissor the real scene pass"
    );
    assert_eq!(stats.prefills, 1, "{case}: one magenta prefill");
    let actual = read(&renderer, &command, &target)?;
    if let Some(i) = actual.iter().zip(&expected).position(|(a, b)| a != b) {
        anyhow::bail!(
            "{case}: partial pixel ({},{}) channel {}: {} != {}",
            i / 4 % 256,
            i / 4 / 256,
            i % 4,
            actual[i],
            expected[i]
        );
    }
    Ok(())
}

impl MetalRenderer {
    /// Compare real depth-tested partial scene passes with independent full redraws.
    pub fn test_scissored_scene_pixels() -> Result<()> {
        objc2::rc::autoreleasepool(|_| {
            for case in [
                "row hover",
                "caret blink",
                "card move",
                "translucent",
                "interleaved tiled paths",
            ] {
                partial_pixels(case)?;
            }
            Ok(())
        })
    }
}
