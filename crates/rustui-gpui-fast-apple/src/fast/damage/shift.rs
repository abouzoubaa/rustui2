// SPDX-License-Identifier: Apache-2.0
//! Copy retained pixels between distinct targets, then repair exposed and dirty regions.
use super::{partial, plan::Area, shaders::Pipelines};
use crate::metal_renderer::MetalRenderer;
use anyhow::{Context as _, Result, ensure};
use gpui::{DevicePixels, Scene};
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
        let scope = partial::Scope::new(destination.clone(), area, pipelines.clone(), false)?;
        renderer.render_frame_on(scene, destination, size, Some(command.clone()))?;
        ensure!(
            scope.finish().encoders > 0,
            "scroll repair did not encode a scene pass"
        );
    }
    Ok(command)
}

mod proof;
