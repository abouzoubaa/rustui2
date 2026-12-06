//! R-PERF-1c diagnostic. Keep the logical quad for scene replay and damage.
//! Metal draws its safely opaque interior at the quad's original depth.
use std::{cell::RefCell, collections::HashMap, mem, ptr::NonNull};

use gpui::{Corners, Quad, Scene};
use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_metal::{
    MTLBuffer, MTLDevice, MTLPrimitiveType, MTLRenderCommandEncoder, MTLRenderPipelineState,
    MTLResourceOptions,
};

use super::QuadInputIndex;

struct Geometry {
    buffer: Retained<ProtocolObject<dyn MTLBuffer>>,
    minimum_size: [f32; 2],
}

type Cache = HashMap<[u32; 8], Geometry>;

pub(super) struct RoundedInteriors {
    pipeline: Retained<ProtocolObject<dyn MTLRenderPipelineState>>,
    geometry: RefCell<Cache>,
}

impl RoundedInteriors {
    pub(super) fn new(pipeline: Retained<ProtocolObject<dyn MTLRenderPipelineState>>) -> Self {
        Self {
            pipeline,
            geometry: RefCell::default(),
        }
    }

    // These four distances bound the corner arcs and borders on every side.
    // The one-pixel guard excludes antialiasing. Position, clip, and paint
    // order come from the retained quad and never invalidate the geometry.
    fn insets(quad: &Quad) -> [f32; 4] {
        let c = quad.corner_radii;
        let b = quad.border_widths;
        [
            c.top_left.0.max(c.bottom_left.0).max(b.left.0) + 1.,
            c.top_left.0.max(c.top_right.0).max(b.top.0) + 1.,
            c.top_right.0.max(c.bottom_right.0).max(b.right.0) + 1.,
            c.bottom_left.0.max(c.bottom_right.0).max(b.bottom.0) + 1.,
        ]
    }

    fn geometry<'a>(
        cache: &'a mut Cache,
        device: &ProtocolObject<dyn MTLDevice>,
        quad: &Quad,
    ) -> Option<&'a Geometry> {
        let c = quad.corner_radii;
        let b = quad.border_widths;
        let key = [
            c.top_left,
            c.top_right,
            c.bottom_right,
            c.bottom_left,
            b.left,
            b.top,
            b.right,
            b.bottom,
        ]
        .map(|v| v.0.to_bits());
        let full = cache.len() >= 256;
        match cache.entry(key) {
            std::collections::hash_map::Entry::Occupied(entry) => Some(entry.into_mut()),
            std::collections::hash_map::Entry::Vacant(entry) => {
                // Exhaustion or allocation failure uses the original rounded shader.
                if full {
                    return None;
                }
                let insets = Self::insets(quad);
                // SAFETY: Metal copies exactly these four initialized floats.
                let buffer = unsafe {
                    device.newBufferWithBytes_length_options(
                        NonNull::from(&insets).cast(),
                        mem::size_of_val(&insets),
                        MTLResourceOptions::StorageModeShared,
                    )
                }?;
                Some(entry.insert(Geometry {
                    buffer,
                    minimum_size: [insets[0] + insets[2], insets[1] + insets[3]],
                }))
            }
        }
    }

    #[cfg(feature = "test-support")]
    pub(super) fn geometry_count(&self) -> usize {
        self.geometry.borrow().len()
    }

    pub(super) fn draw(
        &self,
        scene: &Scene,
        device: &ProtocolObject<dyn MTLDevice>,
        encoder: &ProtocolObject<dyn MTLRenderCommandEncoder>,
    ) {
        let mut cache = self.geometry.borrow_mut();
        let mut bound = false;
        for (id, q) in scene.quads.iter().enumerate().rev() {
            if q.corner_radii == Corners::default()
                || !q
                    .background
                    .as_solid()
                    .is_some_and(|color| color.is_opaque())
            {
                continue;
            }
            let Some(geometry) = Self::geometry(&mut cache, device, q) else {
                continue;
            };
            if q.bounds.size.width.0 <= geometry.minimum_size[0]
                || q.bounds.size.height.0 <= geometry.minimum_size[1]
            {
                continue;
            }
            if !bound {
                encoder.setRenderPipelineState(&self.pipeline);
                bound = true;
            }
            // SAFETY: The opaque pass already bound this scene's original quad
            // buffer. baseInstance selects its original sorted index and depth.
            unsafe {
                encoder.setVertexBuffer_offset_atIndex(
                    Some(&geometry.buffer),
                    0,
                    QuadInputIndex::QuadCount as usize,
                );
                encoder.drawPrimitives_vertexStart_vertexCount_instanceCount_baseInstance(
                    MTLPrimitiveType::TriangleStrip,
                    0,
                    4,
                    1,
                    id,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::ScaledPixels;
    use objc2_metal::MTLCreateSystemDefaultDevice;

    #[test]
    fn retained_interior_buffer_survives_motion_and_clip_changes() {
        let device = MTLCreateSystemDefaultDevice().expect("Metal device");
        let mut cache = Cache::new();
        let mut q = Quad::default();
        q.corner_radii.top_left = ScaledPixels(5.0);
        let buffer = RoundedInteriors::geometry(&mut cache, &device, &q)
            .unwrap()
            .buffer
            .clone();
        q.bounds.origin.x = ScaledPixels(16.5);
        q.content_mask.bounds.size.width = ScaledPixels(42.0);
        let reused = RoundedInteriors::geometry(&mut cache, &device, &q).unwrap();
        assert!(std::ptr::eq(&*buffer, &*reused.buffer));
        assert_eq!(cache.len(), 1);
        q.border_widths.left = ScaledPixels(9.0);
        let changed = RoundedInteriors::geometry(&mut cache, &device, &q).unwrap();
        assert!(!std::ptr::eq(&*buffer, &*changed.buffer));
        assert_eq!(changed.minimum_size, [11., 7.]);
    }
}
