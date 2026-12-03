// SPDX-License-Identifier: Apache-2.0
//! Copy retained pixels between distinct targets, then repair exposed and dirty regions.
use super::{
    frame::Mode,
    plan::{Sig, scroll::ScrollPlan},
    retained::Target,
};
use super::{partial, plan::Area, shaders::Pipelines};
use crate::metal_renderer::MetalRenderer;
use anyhow::{Context as _, Result, ensure};
use gpui::{DevicePixels, Scene, Size};
use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_metal::{
    MTLBlitCommandEncoder, MTLCommandBuffer, MTLCommandEncoder, MTLCommandQueue, MTLOrigin,
    MTLSize, MTLTexture,
};

type Command = Retained<ProtocolObject<dyn MTLCommandBuffer>>;
type Texture = Retained<ProtocolObject<dyn MTLTexture>>;

fn blit(
    command: &Command,
    source: &Texture,
    dest: &Texture,
    copies: &[(Area, Area)],
) -> Result<()> {
    ensure!(
        !std::ptr::eq(&**source, &**dest),
        "aliased retained scroll surfaces"
    );
    for &(from, to) in copies {
        let fits = |r: Area, t: &Texture| {
            r.pixels() == r
                && !r.is_empty()
                && r.x0 >= 0.
                && r.y0 >= 0.
                && r.x1 <= t.width() as f32
                && r.y1 <= t.height() as f32
        };
        ensure!(
            fits(from, source)
                && fits(to, dest)
                && from.x1 - from.x0 == to.x1 - to.x0
                && from.y1 - from.y0 == to.y1 - to.y0,
            "invalid scroll copy geometry"
        );
    }
    let encoder = command
        .blitCommandEncoder()
        .context("creating scroll blit encoder")?;
    for &(from, to) in copies {
        let origin = |r: Area| MTLOrigin {
            x: r.x0 as usize,
            y: r.y0 as usize,
            z: 0,
        };
        let size = MTLSize {
            width: (from.x1 - from.x0) as usize,
            height: (from.y1 - from.y0) as usize,
            depth: 1,
        };
        // All copies are clipped to equal-sized integer rectangles on distinct BGRA targets.
        unsafe {
            encoder.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(source,0,0,origin(from),size,dest,0,0,origin(to));
        }
    }
    encoder.endEncoding();
    Ok(())
}

#[cfg(any(test, feature = "test-support"))]
pub(super) fn encode(
    renderer: &mut MetalRenderer,
    scene: &Scene,
    source: &Texture,
    destination: &Texture,
    copies: &[(Area, Area)],
    dirty: &[Area],
    pipelines: &Pipelines,
) -> Result<Command> {
    ensure!(
        source.width() == destination.width() && source.height() == destination.height(),
        "retained scroll surfaces differ in size"
    );
    let size = gpui::size(
        DevicePixels(i32::try_from(destination.width())?),
        DevicePixels(i32::try_from(destination.height())?),
    );
    let command = renderer
        .command_queue
        .commandBuffer()
        .context("scroll command buffer")?;
    blit(&command, source, destination, copies)?;
    for &area in dirty {
        let scope = partial::Scope::new(destination.clone(), area, pipelines.clone(), true)?;
        renderer.render_frame_on(scene, destination, size, Some(command.clone()))?;
        let pass = scope.finish();
        ensure!(
            pass.encoders == 1 && pass.prefills == 1,
            "each tiled repair requires one scissored, prefilled scene pass"
        );
    }
    Ok(command)
}

#[cfg(any(test, feature = "test-support"))]
mod proof;

// Fast scrolling lists consist of quads and monochrome glyphs. Preserve the
// original finished batch order, and upload just the instances the scissor can
// see. A complex scene still uses the ordinary renderer with the same scissor.
fn repair<'a>(
    scene: &'a Scene,
    signatures: &[Sig],
    area: Area,
    slot: &'a mut Option<Box<Scene>>,
) -> &'a Scene {
    if !scene.layers.frames.is_empty()
        || !scene.shadows.is_empty()
        || !scene.paths.is_empty()
        || !scene.underlines.is_empty()
        || !scene.surfaces.is_empty()
        || !scene.subpixel_sprites.is_empty()
        || !scene.polychrome_sprites.is_empty()
    {
        return scene;
    }
    let sub = slot.get_or_insert_with(Default::default);
    if signatures.len() != scene.quads.len() + scene.monochrome_sprites.len() {
        // Interior rows have no signatures. Cull their uploads from actual device bounds.
        sub.quads.clear();
        sub.monochrome_sprites.clear();
        sub.quads.extend(
            scene
                .quads
                .iter()
                .filter(|q| {
                    !Area::of(&q.bounds)
                        .and(&Area::of(&q.content_mask.bounds))
                        .and(&area)
                        .is_empty()
                })
                .copied(),
        );
        sub.monochrome_sprites.extend(
            scene
                .monochrome_sprites
                .iter()
                .filter(|g| {
                    !super::plan::transformed(&g.bounds, &g.transformation)
                        .grown(1.)
                        .and(&Area::of(&g.content_mask.bounds))
                        .and(&area)
                        .is_empty()
                })
                .copied(),
        );
        return sub;
    }
    let (quads, glyphs) = signatures.split_at(scene.quads.len());
    sub.quads.clear();
    sub.monochrome_sprites.clear();
    sub.quads.extend(
        scene
            .quads
            .iter()
            .zip(quads)
            .filter(|(_, s)| !area.and(&s.reach).is_empty())
            .map(|(quad, _)| *quad),
    );
    sub.monochrome_sprites.extend(
        scene
            .monochrome_sprites
            .iter()
            .zip(glyphs)
            .filter(|(_, s)| !area.and(&s.reach).is_empty())
            .map(|(glyph, _)| *glyph),
    );
    sub
}
pub(super) fn render(
    renderer: &mut MetalRenderer,
    scene: &Scene,
    drawable: &ProtocolObject<dyn MTLTexture>,
    size: Size<DevicePixels>,
    mode: Mode,
    plan: Option<&ScrollPlan>,
    signatures: Option<&[Sig]>,
    repair_scene: &mut Option<Box<Scene>>,
    current: &Target,
    next: &mut Target,
    magenta: bool,
) -> Result<Command> {
    let cmd = renderer
        .command_queue
        .commandBuffer()
        .context("creating retained scroll command")?;
    if mode == Mode::Retained {
        renderer.render_frame_on(scene, &next.texture, size, Some(cmd.clone()))?;
    } else {
        ensure!(current.valid, "scroll copy from invalid retained frame");
        let full = Area {
            x0: 0.,
            y0: 0.,
            x1: size.width.0 as f32,
            y1: size.height.0 as f32,
        };
        let whole = [(full, full)];
        let copies = plan.map_or(&whole[..], |p| p.copies.as_slice());
        blit(&cmd, &current.texture, &next.texture, copies)?;
        let single;
        let rects = if let Some(p) = plan {
            &p.damage[..]
        } else if let Mode::Partial(area) = mode {
            single = [area];
            &single[..]
        } else {
            &[]
        };
        for &area in rects {
            let scope = partial::Scope::new(
                next.texture.clone(),
                area,
                renderer.damage_pipelines()?,
                magenta,
            )?;
            let sub = if plan.is_some()
                && let Some(sigs) = signatures
            {
                repair(scene, sigs, area, repair_scene)
            } else {
                scene
            };
            renderer.render_frame_on(sub, &next.texture, size, Some(cmd.clone()))?;
            let encoders = scope.finish().encoders;
            ensure!(encoders > 0, "missing scroll repair encoder");
        }
    }
    renderer
        .damage_pipelines()?
        .copy(&cmd, &next.texture, drawable)?;
    next.valid = true;
    Ok(cmd)
}
