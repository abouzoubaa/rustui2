// Modified by Longbridge for gpui-fast.
use crate::{FontId, GlyphId, Pixels, PlatformTextSystem, Point, SharedString, Size, point, px};
use collections::{FxHashMap, FxHashSet};
use itertools::Itertools;
use smallvec::SmallVec;
use std::{
    borrow::Borrow,
    cell::RefCell,
    hash::{Hash, Hasher},
    ops::Range,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use super::LineWrapper;

/// A laid out and styled line of text
#[derive(Default, Debug)]
pub struct LineLayout {
    /// The font size for this line
    pub font_size: Pixels,
    /// The width of the line
    pub width: Pixels,
    /// The ascent of the line
    pub ascent: Pixels,
    /// The descent of the line
    pub descent: Pixels,
    /// The shaped runs that make up this line
    pub runs: Vec<ShapedRun>,
    /// Shaper-supplied visual clusters. Cached layouts share the immutable geometry.
    pub bidi_clusters: Option<Arc<[WrappedGlyphCluster]>>,
    /// The length of the line in utf-8 bytes
    pub len: usize,
}

/// A run of text that has been shaped .
#[derive(Debug, Clone)]
pub struct ShapedRun {
    /// The font id for this run
    pub font_id: FontId,
    /// The glyphs that make up this run
    pub glyphs: Vec<ShapedGlyph>,
}

/// A single glyph, ready to paint.
#[derive(Clone, Debug)]
pub struct ShapedGlyph {
    /// The ID for this glyph, as determined by the text system.
    pub id: GlyphId,

    /// The position of this glyph in its containing line.
    pub position: Point<Pixels>,

    /// The index of this glyph in the original text.
    pub index: usize,

    /// Whether this glyph is an emoji
    pub is_emoji: bool,
}

/// A glyph cluster in a backend-shaped visual row. The byte range remains in
/// the original logical line; `x` is measured within the requested row width.
#[derive(Clone, Debug)]
pub struct WrappedGlyphCluster {
    pub bytes: Range<usize>,
    pub x: Pixels,
    pub width: Pixels,
    pub rtl: bool,
}

impl WrappedGlyphCluster {
    /// Unite glyphs that share a shaping cluster or an extended grapheme.
    /// Keep the result in visual order, including clusters from coalesced font runs.
    pub fn from_shaper(text: &str, mut glyphs: Vec<Self>) -> Arc<[Self]> {
        use unicode_segmentation::UnicodeSegmentation;
        if !text.is_ascii() {
            let boundaries: Vec<_> = text
                .grapheme_indices(true)
                .map(|(i, _)| i)
                .chain(std::iter::once(text.len()))
                .collect();
            for g in &mut glyphs {
                g.bytes.start = boundaries[boundaries.partition_point(|&i| i <= g.bytes.start) - 1];
                g.bytes.end = boundaries[boundaries.partition_point(|&i| i < g.bytes.end)];
            }
        }
        glyphs.sort_by_key(|g| g.bytes.start);
        let mut merged: Vec<Self> = Vec::with_capacity(glyphs.len());
        for glyph in glyphs {
            if let Some(prev) = merged.last_mut()
                && glyph.bytes.start < prev.bytes.end
            {
                let right = (prev.x + prev.width).max(glyph.x + glyph.width);
                prev.x = prev.x.min(glyph.x);
                prev.width = right - prev.x;
                prev.bytes.end = prev.bytes.end.max(glyph.bytes.end);
            } else {
                merged.push(glyph);
            }
        }
        // A zero-advance tab and the next visible cluster can share an origin.
        // Visit the tab before consuming the advance that starts there.
        merged.sort_by_key(|g| (g.x, g.width > Pixels::ZERO));
        merged.into()
    }
}

/// One visual row from a text backend that shapes with the final wrap width.
#[derive(Debug)]
pub struct BackendWrappedRow {
    pub layout: LineLayout,
    pub bytes: Range<usize>,
    pub clusters: Vec<WrappedGlyphCluster>,
}

/// Which logical cluster owns a caret at a shared byte boundary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClusterAffinity {
    /// The trailing edge of the preceding cluster.
    Upstream,
    /// The leading edge of the following cluster.
    Downstream,
}

/// At an exact visual junction, either adjoining cluster can own the hit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VisualSide {
    Left,
    Right,
}

impl WrappedGlyphCluster {
    fn edge(&self, side: VisualSide) -> (usize, ClusterAffinity) {
        if (side == VisualSide::Left) == self.rtl {
            (self.bytes.end, ClusterAffinity::Upstream)
        } else {
            (self.bytes.start, ClusterAffinity::Downstream)
        }
    }

    fn x_for_affinity(&self, affinity: ClusterAffinity) -> Pixels {
        if (affinity == ClusterAffinity::Downstream) == self.rtl {
            self.x + self.width
        } else {
            self.x
        }
    }
}

fn cluster_at_x(
    clusters: &[WrappedGlyphCluster],
    x: Pixels,
    side: VisualSide,
) -> Option<(&WrappedGlyphCluster, bool)> {
    // A zero-advance formatting glyph has no pointer target of its own.
    // A shared edge computed as x + advance can differ from the next origin
    // by a few floating-point ULPs after tab expansion or row rebasing.
    let tolerance = px(f32::EPSILON * 4. * f32::from(x).abs().max(1.));
    let candidates = clusters.iter().filter(|c| c.width > Pixels::ZERO);
    if let Some(c) = candidates.clone().find(|c| {
        let edge = match side {
            VisualSide::Right => c.x,
            VisualSide::Left => c.x + c.width,
        };
        (edge - x).abs() <= tolerance.min(c.width / 4.)
    }) {
        return Some((c, true));
    }
    let mut nearest = None;
    let mut best = px(f32::INFINITY);
    for c in candidates {
        let right = c.x + c.width;
        let inside = match side {
            VisualSide::Right => c.x <= x && x < right,
            VisualSide::Left => c.x < x && x <= right,
        };
        if inside {
            return Some((c, true));
        }
        let distance = (c.x - x).abs().min((right - x).abs());
        if distance < best {
            nearest = Some((c, false));
            best = distance;
        }
    }
    nearest
}

fn nearest_edge(c: &WrappedGlyphCluster, x: Pixels) -> (usize, ClusterAffinity) {
    c.edge(if x - c.x < c.width / 2. {
        VisualSide::Left
    } else {
        VisualSide::Right
    })
}

fn cluster_caret_x(
    clusters: &[WrappedGlyphCluster],
    byte: usize,
    affinity: ClusterAffinity,
) -> Option<Pixels> {
    let mut best = None;
    let mut distance = usize::MAX;
    for c in clusters {
        if c.bytes.start < byte && byte < c.bytes.end {
            return Some(c.x_for_affinity(affinity));
        }
        for (bound, edge) in [
            (c.bytes.start, ClusterAffinity::Downstream),
            (c.bytes.end, ClusterAffinity::Upstream),
        ] {
            if bound == byte && affinity == edge {
                return Some(c.x_for_affinity(edge));
            }
            let d = bound.abs_diff(byte);
            if d < distance {
                best = Some(c.x_for_affinity(edge));
                distance = d;
            }
        }
    }
    best
}

impl BackendWrappedRow {
    /// Translate the native row (which may already be right-aligned) into the
    /// requested physical alignment. Bounds are measured in cluster advances.
    /// Readers of row glyphs use the same offset as the painter.
    pub fn alignment_shift(&self, align: crate::TextAlign, width: Pixels) -> Pixels {
        let Some(first) = self.clusters.first() else {
            return Pixels::ZERO;
        };
        let last = self.clusters.last().unwrap();
        let content_width = last.x + last.width - first.x;
        let free = width - content_width;
        let left = match align {
            crate::TextAlign::Left => Pixels::ZERO,
            crate::TextAlign::Center => free / 2.,
            crate::TextAlign::Right => free,
        };
        left - first.x
    }

    fn index_for_x(&self, x: Pixels, closest: bool) -> Result<usize, usize> {
        // A wrapped shaper may suppress trailing blanks. Their zero-width
        // caret remains reachable from the outside of the row. Glyph hits
        // inside the row continue to use the positive-advance clusters.
        if closest {
            for (edge, left) in [(self.clusters.first(), true), (self.clusters.last(), false)] {
                if let Some(c) = edge
                    && c.width == Pixels::ZERO
                    && c.bytes.end == self.bytes.end
                    && c.rtl == left
                    && if left { x <= c.x } else { x >= c.x }
                {
                    return Err(self.bytes.end);
                }
            }
        }
        let Some((cluster, inside)) = cluster_at_x(&self.clusters, x, VisualSide::Right) else {
            return Err(self.bytes.start);
        };
        if inside && !closest {
            return Ok(cluster.bytes.start);
        }
        let byte = nearest_edge(cluster, x).0;
        if inside { Ok(byte) } else { Err(byte) }
    }
}

impl LineLayout {
    // Plain CoreText lines expose clusters in visual order. A strictly reversing
    // sequence of distinct byte offsets has its logical end at the left edge.
    fn reversed_cluster_edges(&self) -> Option<impl Iterator<Item = (Pixels, usize)> + '_> {
        let glyphs = || self.runs.iter().flat_map(|run| &run.glyphs);
        if glyphs().next()?.index == 0 || glyphs().next_back()?.index != 0 {
            return None;
        }
        if !glyphs()
            .map(|glyph| glyph.index)
            .is_sorted_by(|a, b| a >= b)
        {
            return None;
        }
        let mut preceding = self.len;
        let edges = glyphs().filter_map(move |glyph| {
            if glyph.index == preceding {
                return None;
            }
            Some((
                glyph.position.x,
                std::mem::replace(&mut preceding, glyph.index),
            ))
        });
        Some(edges.chain(std::iter::once((self.width, 0))))
    }

    /// The index for the character at the given x coordinate
    pub fn index_for_x(&self, x: Pixels) -> Option<usize> {
        if x >= self.width {
            return None;
        }
        if let Some(clusters) = &self.bidi_clusters
            && let Some((c, inside)) = cluster_at_x(clusters, x, VisualSide::Right)
        {
            return Some(if inside {
                c.bytes.start
            } else {
                nearest_edge(c, x).0
            });
        }
        for run in self.runs.iter().rev() {
            for glyph in run.glyphs.iter().rev() {
                if glyph.position.x <= x {
                    return Some(glyph.index);
                }
            }
        }
        Some(0)
    }

    /// closest_index_for_x returns the character boundary closest to the given x coordinate
    /// (e.g. to handle aligning up/down arrow keys)
    pub fn closest_index_for_x(&self, x: Pixels) -> usize {
        self.caret_for_x(x, VisualSide::Right).0
    }

    /// Resolve a pointer to a logical byte and the cluster side it selected.
    /// The visual side disambiguates two clusters sharing exactly the same x.
    pub fn caret_for_x(&self, x: Pixels, side: VisualSide) -> (usize, ClusterAffinity) {
        if let Some(clusters) = &self.bidi_clusters
            && let Some((c, _)) = cluster_at_x(clusters, x, side)
        {
            return nearest_edge(c, x);
        }
        (
            self.closest_unclustered_index(x),
            ClusterAffinity::Downstream,
        )
    }

    fn closest_unclustered_index(&self, x: Pixels) -> usize {
        if let Some(edges) = self.reversed_cluster_edges() {
            return edges
                .min_by(|(a, _), (b, _)| {
                    f32::from(*a - x).abs().total_cmp(&f32::from(*b - x).abs())
                })
                .map_or(0, |(_, index)| index);
        }
        let mut prev_index = 0;
        let mut prev_x = px(0.);

        for run in self.runs.iter() {
            for glyph in run.glyphs.iter() {
                if glyph.position.x >= x {
                    if glyph.position.x - x < x - prev_x {
                        return glyph.index;
                    } else {
                        return prev_index;
                    }
                }
                prev_index = glyph.index;
                prev_x = glyph.position.x;
            }
        }

        if self.len == 1 {
            if x > self.width / 2. {
                return 1;
            } else {
                return 0;
            }
        }

        self.len
    }

    /// The x position of the character at the given index
    pub fn x_for_index(&self, index: usize) -> Pixels {
        self.x_for_index_with_affinity(index, ClusterAffinity::Downstream)
    }

    /// Locate either visual caret at a logical direction boundary.
    pub fn x_for_index_with_affinity(&self, index: usize, affinity: ClusterAffinity) -> Pixels {
        if let Some(clusters) = &self.bidi_clusters
            && let Some(x) = cluster_caret_x(clusters, index, affinity)
        {
            return x;
        }
        if let Some(edges) = self.reversed_cluster_edges() {
            return edges
                .filter(|&(_, byte)| byte <= index)
                .map(|(edge, _)| edge)
                .next()
                .unwrap_or(self.width);
        }
        for run in &self.runs {
            for glyph in &run.glyphs {
                if glyph.index >= index {
                    return glyph.position.x;
                }
            }
        }
        self.width
    }

    /// The corresponding Font at the given index
    pub fn font_id_for_index(&self, index: usize) -> Option<FontId> {
        for run in &self.runs {
            for glyph in &run.glyphs {
                if glyph.index >= index {
                    return Some(run.font_id);
                }
            }
        }
        None
    }

    /// Select clusters in logical byte order while keeping their visual placement
    /// relative to one another. A mixed logical range need not be a glyph slice.
    fn visual_slice(
        &self,
        bytes: Range<usize>,
        clusters: &[WrappedGlyphCluster],
        rebase: bool,
    ) -> Self {
        let base = if rebase { bytes.start } else { 0 };
        let mut width = Pixels::ZERO;
        let mut shifts = Vec::new();
        let mut geometry = Vec::new();
        for c in clusters {
            let start = c.bytes.start.max(bytes.start);
            let end = c.bytes.end.min(bytes.end);
            if start >= end {
                continue;
            }
            // A split inside a ligature assigns its advance to the part with the
            // glyph start. The remaining UTF-8 bytes still have a caret.
            let advance = if start == c.bytes.start {
                c.width
            } else {
                Pixels::ZERO
            };
            shifts.push((start..end, width - c.x));
            geometry.push(WrappedGlyphCluster {
                bytes: start - base..end - base,
                x: width,
                width: advance,
                rtl: c.rtl,
            });
            width += advance;
        }
        shifts.sort_by_key(|(range, _)| range.start);
        let mut runs = Vec::new();
        for run in &self.runs {
            let glyphs: Vec<_> = run
                .glyphs
                .iter()
                .filter(|g| bytes.contains(&g.index))
                .map(|g| {
                    let i = shifts.partition_point(|(range, _)| range.end <= g.index);
                    let shift = shifts.get(i).map_or(Pixels::ZERO, |(_, shift)| *shift);
                    ShapedGlyph {
                        position: point(g.position.x + shift, g.position.y),
                        index: g.index - base,
                        ..g.clone()
                    }
                })
                .collect();
            if !glyphs.is_empty() {
                runs.push(ShapedRun {
                    font_id: run.font_id,
                    glyphs,
                });
            }
        }
        Self {
            font_size: self.font_size,
            width,
            ascent: self.ascent,
            descent: self.descent,
            runs,
            len: if rebase { bytes.len() } else { self.len },
            bidi_clusters: Some(geometry.into()),
        }
    }

    pub(crate) fn slice_clusters(
        &self,
        bytes: Range<usize>,
        x: Pixels,
    ) -> Option<Arc<[WrappedGlyphCluster]>> {
        let clusters = self.bidi_clusters.as_ref()?;
        Some(
            clusters
                .iter()
                .filter(|c| bytes.contains(&c.bytes.start))
                .map(|c| WrappedGlyphCluster {
                    bytes: c.bytes.start - bytes.start..c.bytes.end.min(bytes.end) - bytes.start,
                    x: c.x - x,
                    ..c.clone()
                })
                .collect(),
        )
    }

    /// Split this layout at a byte index, returning `(prefix, suffix)`.
    ///
    /// - `prefix` contains glyphs for bytes `[0, byte_index)` with original positions.
    ///   Its width equals the x-advance up to the split point.
    /// - `suffix` contains glyphs for bytes `[byte_index, len)` with positions
    ///   shifted left so the first glyph starts at x=0, and byte indices rebased to 0.
    /// - `font_size`, `ascent`, and `descent` are copied to both halves.
    pub fn split_at(&self, byte_index: usize) -> (LineLayout, LineLayout) {
        if let Some(clusters) = self.bidi_clusters.as_deref()
            && clusters.iter().any(|c| c.rtl)
        {
            return (
                self.visual_slice(0..byte_index, clusters, true),
                self.visual_slice(byte_index..self.len, clusters, true),
            );
        }
        let x_offset = self.x_for_index(byte_index);

        // Partition glyph runs. A single run may contribute glyphs to both halves.
        let mut left_runs = Vec::new();
        let mut right_runs = Vec::new();

        for run in &self.runs {
            let split_pos = run.glyphs.partition_point(|g| g.index < byte_index);

            if split_pos > 0 {
                left_runs.push(ShapedRun {
                    font_id: run.font_id,
                    glyphs: run.glyphs[..split_pos].to_vec(),
                });
            }

            if split_pos < run.glyphs.len() {
                let right_glyphs = run.glyphs[split_pos..]
                    .iter()
                    .map(|g| ShapedGlyph {
                        id: g.id,
                        position: point(g.position.x - x_offset, g.position.y),
                        index: g.index - byte_index,
                        is_emoji: g.is_emoji,
                    })
                    .collect();
                right_runs.push(ShapedRun {
                    font_id: run.font_id,
                    glyphs: right_glyphs,
                });
            }
        }

        let left = LineLayout {
            bidi_clusters: self.slice_clusters(0..byte_index, Pixels::ZERO),
            font_size: self.font_size,
            width: x_offset,
            ascent: self.ascent,
            descent: self.descent,
            runs: left_runs,
            len: byte_index,
        };

        let right = LineLayout {
            bidi_clusters: self.slice_clusters(byte_index..self.len, x_offset),
            font_size: self.font_size,
            width: self.width - x_offset,
            ascent: self.ascent,
            descent: self.descent,
            runs: right_runs,
            len: self.len - byte_index,
        };

        (left, right)
    }

    // A visual slice through an RTL run need not describe a contiguous slice of
    // source text. Choose the soft breaks in logical cluster order, so each row
    // owns a contiguous source interval for painting and hit-testing.
    fn logical_wraps(
        &self,
        text: &str,
        width: Pixels,
        max_lines: Option<usize>,
    ) -> SmallVec<[usize; 1]> {
        let clusters = self.bidi_clusters.as_deref().unwrap();
        let advances: FxHashMap<_, _> = clusters.iter().map(|c| (c.bytes.start, c.width)).collect();
        let breaks: Vec<_> = LineWrapper::break_indices(text)
            .filter(|i| advances.contains_key(i))
            .collect();
        let mut x = Pixels::ZERO;
        let logical = text.char_indices().filter_map(|(i, _)| {
            let advance = advances.get(&i)?;
            let start = x;
            x += *advance;
            Some((i, i, start))
        });
        Self::wrap_segments(text, width, max_lines, self.width, &breaks, logical, 0)
    }

    // Keep the native paragraph's bidi resolution, font fallback and glyph
    // substitutions. A logical row can span disjoint parts of its visual stream.
    fn reordered_rows(
        &self,
        text: &str,
        width: Pixels,
        max_lines: Option<usize>,
    ) -> Option<Vec<BackendWrappedRow>> {
        let clusters = self.bidi_clusters.as_deref()?;
        if self.width <= width
            || max_lines.is_some_and(|n| n <= 1)
            || !clusters.iter().any(|c| c.rtl)
        {
            return None;
        }
        let breaks = self.logical_wraps(text, width, max_lines);
        if breaks.is_empty() {
            return None;
        }
        let row_for = |byte| breaks.partition_point(|&end| end <= byte);
        let mut start = 0;
        let mut rows: Vec<_> = breaks
            .iter()
            .copied()
            .chain([text.len()])
            .map(|end| {
                let bytes = std::mem::replace(&mut start, end)..end;
                BackendWrappedRow {
                    bytes,
                    layout: LineLayout {
                        font_size: self.font_size,
                        ascent: self.ascent,
                        descent: self.descent,
                        len: self.len,
                        ..Default::default()
                    },
                    clusters: Vec::new(),
                }
            })
            .collect();
        for c in clusters {
            rows[row_for(c.bytes.start)].clusters.push(c.clone());
        }

        // DirectWrite's text format defaults to left-to-right. CoreText and
        // Cosmic resolve a natural base direction from the paragraph.
        let base_rtl = !cfg!(target_os = "windows")
            && unicode_bidi::get_base_direction(text) == unicode_bidi::Direction::Rtl;
        let mut placements = Vec::with_capacity(clusters.len());
        for (row_index, row) in rows.iter_mut().enumerate() {
            // UAX #9 L1 resets trailing whitespace and isolate controls at a
            // soft break. Other clusters retain their native visual ordering.
            use unicode_bidi::BidiClass::*;
            let trailing = text[row.bytes.clone()]
                .char_indices()
                .rev()
                .find(|&(_, ch)| {
                    !matches!(
                        unicode_bidi::bidi_class(ch),
                        WS | S | B | FSI | LRI | RLI | PDI | RLE | LRE | RLO | LRO | PDF | BN
                    )
                })
                .map_or(row.bytes.start, |(i, ch)| {
                    row.bytes.start + i + ch.len_utf8()
                });
            if trailing < row.bytes.end {
                row.clusters.sort_by_key(|c| {
                    if c.bytes.start < trailing {
                        (base_rtl, 0)
                    } else {
                        (
                            !base_rtl,
                            if base_rtl {
                                usize::MAX - c.bytes.start
                            } else {
                                c.bytes.start
                            },
                        )
                    }
                });
            }
            for (cluster_index, c) in row.clusters.iter_mut().enumerate() {
                if c.bytes.start >= trailing {
                    c.rtl = base_rtl;
                }
                placements.push((
                    c.bytes.clone(),
                    (row_index, cluster_index),
                    row.layout.width - c.x,
                ));
                c.x = row.layout.width;
                row.layout.width += c.width;
            }
            row.layout.bidi_clusters = Some(row.clusters.clone().into());
        }

        // Iterate glyphs in native order first, to retain mark order and face
        // substitutions within a cluster. L1 can move a trailing space across
        // an entire run. Both decoration painters consume the visual stream.
        placements.sort_unstable_by_key(|(bytes, _, _)| bytes.start);
        let mut glyphs = Vec::with_capacity(placements.len());
        for run in &self.runs {
            for glyph in &run.glyphs {
                let i = placements.partition_point(|(bytes, _, _)| bytes.end <= glyph.index);
                let (bytes, order, shift) = placements.get(i)?;
                if !bytes.contains(&glyph.index) {
                    return None;
                }
                glyphs.push((*order, run.font_id, glyph, *shift));
            }
        }
        glyphs.sort_by_key(|(order, _, _, _)| *order);
        for ((row_index, _), font_id, glyph, shift) in glyphs {
            let runs = &mut rows[row_index].layout.runs;
            if runs.last().is_none_or(|run| run.font_id != font_id) {
                runs.push(ShapedRun {
                    font_id,
                    glyphs: Vec::new(),
                });
            }
            let mut glyph = glyph.clone();
            glyph.position.x += shift;
            runs.last_mut().unwrap().glyphs.push(glyph);
        }
        Some(rows)
    }

    pub(crate) fn compute_wrap_boundaries(
        &self,
        text: &str,
        wrap_width: Pixels,
        max_lines: Option<usize>,
        scratch: &mut WrapScratch,
    ) -> SmallVec<[WrapBoundary; 1]> {
        // Shaping can combine characters across a line break opportunity, so we ignore those
        // break opportunities that would separate them.
        let WrapScratch {
            glyph_indices,
            break_indices,
        } = scratch;
        glyph_indices.clear();
        glyph_indices.extend(
            self.runs
                .iter()
                .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.index)),
        );
        break_indices.clear();
        break_indices
            .extend(LineWrapper::break_indices(text).filter(|index| glyph_indices.contains(index)));
        let glyphs = self
            .runs
            .iter()
            .enumerate()
            .flat_map(move |(run_ix, run)| {
                run.glyphs.iter().enumerate().map(move |(glyph_ix, glyph)| {
                    (
                        WrapBoundary { run_ix, glyph_ix },
                        glyph.index,
                        glyph.position.x,
                    )
                })
            })
            .dedup_by(|(_, previous_index, ..), (_, index, ..)| previous_index == index);

        Self::wrap_segments(
            text,
            wrap_width,
            max_lines,
            self.width,
            break_indices,
            glyphs,
            WrapBoundary {
                run_ix: 0,
                glyph_ix: 0,
            },
        )
    }

    // Both native visual glyphs and logical clusters use GPUI's break opportunities
    // and line clamp. The marker identifies the first item on the following row.
    fn wrap_segments<B: Ord + Copy>(
        text: &str,
        wrap_width: Pixels,
        max_lines: Option<usize>,
        line_width: Pixels,
        break_indices: &[usize],
        glyphs: impl Iterator<Item = (B, usize, Pixels)>,
        first: B,
    ) -> SmallVec<[B; 1]> {
        let mut glyphs = glyphs.peekable();
        let mut boundaries = SmallVec::new();
        let mut current_segment: Option<Range<usize>> = None;
        let mut last_candidate_ix = None;
        let mut last_candidate_x = px(0.);
        let mut last_boundary = first;
        let mut last_boundary_x = px(0.);
        while let Some((boundary, index, x)) = glyphs.next() {
            let byte = text.as_bytes()[index];
            if byte == b'\n' {
                continue;
            }

            if byte != b' '
                && current_segment
                    .as_ref()
                    .is_none_or(|segment| !segment.contains(&index))
            {
                // Detect transitions between line-break segments rather than matching glyph
                // indices directly, to accommodate RTL text. Workaround for the lack of complete
                // UAX #9 support.
                let segment = break_indices.partition_point(|break_index| *break_index <= index);
                if current_segment.is_some() {
                    last_candidate_ix = Some(boundary);
                    last_candidate_x = x;
                }
                let start = segment
                    .checked_sub(1)
                    .and_then(|previous| break_indices.get(previous))
                    .copied()
                    .unwrap_or(0);
                let end = break_indices.get(segment).copied().unwrap_or(text.len());
                current_segment = Some(start..end);
            }

            let next_x = glyphs.peek().map_or(line_width, |(_, _, x)| *x);
            let width = next_x - last_boundary_x;

            if width > wrap_width && boundary > last_boundary {
                // When used line_clamp, we should limit the number of lines.
                if let Some(max_lines) = max_lines
                    && boundaries.len() >= max_lines.saturating_sub(1)
                {
                    break;
                }

                if let Some(last_candidate_ix) = last_candidate_ix.take() {
                    last_boundary = last_candidate_ix;
                    last_boundary_x = last_candidate_x;
                } else {
                    last_boundary = boundary;
                    last_boundary_x = x;
                }
                boundaries.push(last_boundary);
            }
        }

        boundaries
    }
}

/// A line of text that has been wrapped to fit a given width
#[derive(Default, Debug)]
pub struct WrappedLineLayout {
    /// The line layout, pre-wrapping.
    pub unwrapped_layout: Arc<LineLayout>,

    /// The boundaries at which the line was wrapped
    pub wrap_boundaries: SmallVec<[WrapBoundary; 1]>,

    /// The width of the line, if it was wrapped
    pub wrap_width: Option<Pixels>,
    /// Backend-shaped rows whose glyph positions already include wrapping.
    pub backend_rows: Option<Vec<BackendWrappedRow>>,
}

/// A boundary at which a line was wrapped
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct WrapBoundary {
    /// The index in the run just before the line was wrapped
    pub run_ix: usize,
    /// The index of the glyph just before the line was wrapped
    pub glyph_ix: usize,
}

impl WrappedLineLayout {
    pub(crate) fn can_reuse_unconstrained_size(&self) -> bool {
        self.backend_rows.is_none() && self.wrap_boundaries.is_empty()
    }

    /// The length of the underlying text, in utf8 bytes.
    pub fn len(&self) -> usize {
        self.unwrapped_layout.len
    }

    /// The width of this line, in pixels, whether or not it was wrapped.
    pub fn width(&self) -> Pixels {
        self.wrap_width
            .unwrap_or(Pixels::MAX)
            .min(self.unwrapped_layout.width)
    }

    /// Number of visual rows, including a single empty hard line.
    pub fn row_count(&self) -> usize {
        self.backend_rows
            .as_ref()
            .map_or(self.wrap_boundaries.len() + 1, Vec::len)
    }

    /// Physical advance occupied by one painted row, independent of alignment.
    pub fn row_width(&self, row: usize) -> Pixels {
        if let Some(rows) = &self.backend_rows {
            let clusters = &rows[row].clusters;
            return clusters
                .first()
                .zip(clusters.last())
                .map_or(Pixels::ZERO, |(a, b)| b.x + b.width - a.x);
        }
        let x = |boundary: &WrapBoundary| {
            self.unwrapped_layout.runs[boundary.run_ix].glyphs[boundary.glyph_ix]
                .position
                .x
        };
        let start = row
            .checked_sub(1)
            .map_or(Pixels::ZERO, |i| x(&self.wrap_boundaries[i]));
        self.wrap_boundaries
            .get(row)
            .map_or(self.unwrapped_layout.width, x)
            - start
    }

    /// The size of the whole wrapped text, for the given line_height.
    /// can span multiple lines if there are multiple wrap boundaries.
    pub fn size(&self, line_height: Pixels) -> Size<Pixels> {
        Size {
            width: self.width(),
            height: line_height * self.row_count(),
        }
    }

    /// The ascent of a line in this layout
    pub fn ascent(&self) -> Pixels {
        self.unwrapped_layout.ascent
    }

    /// The descent of a line in this layout
    pub fn descent(&self) -> Pixels {
        self.unwrapped_layout.descent
    }

    /// The wrap boundaries in this layout
    pub fn wrap_boundaries(&self) -> &[WrapBoundary] {
        &self.wrap_boundaries
    }

    /// The font size of this layout
    pub fn font_size(&self) -> Pixels {
        self.unwrapped_layout.font_size
    }

    /// The runs in this layout, sans wrapping
    pub fn runs(&self) -> &[ShapedRun] {
        &self.unwrapped_layout.runs
    }

    /// The index corresponding to a given position in this layout for the given line height.
    ///
    /// See also [`Self::closest_index_for_position`].
    pub fn index_for_position(
        &self,
        position: Point<Pixels>,
        line_height: Pixels,
    ) -> Result<usize, usize> {
        self._index_for_position(position, line_height, false)
    }

    /// The closest index to a given position in this layout for the given line height.
    ///
    /// Closest means the character boundary closest to the given position.
    ///
    /// See also [`LineLayout::closest_index_for_x`].
    pub fn closest_index_for_position(
        &self,
        position: Point<Pixels>,
        line_height: Pixels,
    ) -> Result<usize, usize> {
        self._index_for_position(position, line_height, true)
    }

    fn _index_for_position(
        &self,
        position: Point<Pixels>,
        line_height: Pixels,
        closest: bool,
    ) -> Result<usize, usize> {
        if let Some(rows) = &self.backend_rows {
            if position.y < Pixels::ZERO {
                return Err(0);
            }
            let row_index = (position.y / line_height) as usize;
            return rows
                .get(row_index)
                .map_or(Err(self.len()), |row| row.index_for_x(position.x, closest));
        }
        let wrapped_line_ix = (position.y / line_height) as usize;

        let wrapped_line_start_index;
        let wrapped_line_start_x;
        if wrapped_line_ix > 0 {
            let Some(line_start_boundary) = self.wrap_boundaries.get(wrapped_line_ix - 1) else {
                return Err(0);
            };
            let run = &self.unwrapped_layout.runs[line_start_boundary.run_ix];
            let glyph = &run.glyphs[line_start_boundary.glyph_ix];
            wrapped_line_start_index = glyph.index;
            wrapped_line_start_x = glyph.position.x;
        } else {
            wrapped_line_start_index = 0;
            wrapped_line_start_x = Pixels::ZERO;
        };

        let wrapped_line_end_index;
        let wrapped_line_end_x;
        if wrapped_line_ix < self.wrap_boundaries.len() {
            let next_wrap_boundary_ix = wrapped_line_ix;
            let next_wrap_boundary = self.wrap_boundaries[next_wrap_boundary_ix];
            let run = &self.unwrapped_layout.runs[next_wrap_boundary.run_ix];
            let glyph = &run.glyphs[next_wrap_boundary.glyph_ix];
            wrapped_line_end_index = glyph.index;
            wrapped_line_end_x = glyph.position.x;
        } else {
            wrapped_line_end_index = self.unwrapped_layout.len;
            wrapped_line_end_x = self.unwrapped_layout.width;
        };

        let mut position_in_unwrapped_line = position;
        position_in_unwrapped_line.x += wrapped_line_start_x;
        if position_in_unwrapped_line.x < wrapped_line_start_x {
            Err(if self.unwrapped_layout.bidi_clusters.is_some() {
                self.unwrapped_layout
                    .caret_for_x(wrapped_line_start_x, VisualSide::Right)
                    .0
            } else {
                wrapped_line_start_index
            })
        } else if position_in_unwrapped_line.x >= wrapped_line_end_x {
            Err(if self.unwrapped_layout.bidi_clusters.is_some() {
                self.unwrapped_layout
                    .caret_for_x(wrapped_line_end_x, VisualSide::Left)
                    .0
            } else {
                wrapped_line_end_index
            })
        } else {
            if closest {
                Ok(self
                    .unwrapped_layout
                    .closest_index_for_x(position_in_unwrapped_line.x))
            } else {
                // The shaper can place a trailing zero-width wrap boundary glyph slightly past
                // the line's width, so the row can extend past where `index_for_x` has glyphs.
                self.unwrapped_layout
                    .index_for_x(position_in_unwrapped_line.x)
                    .ok_or(wrapped_line_end_index)
            }
        }
    }

    /// Returns the pixel position for the given byte index.
    pub fn position_for_index(&self, index: usize, line_height: Pixels) -> Option<Point<Pixels>> {
        self.position_for_index_with_affinity(index, line_height, ClusterAffinity::Downstream)
    }

    /// Locate a caret on its owning side of a direction or soft-row boundary.
    pub fn position_for_index_with_affinity(
        &self,
        index: usize,
        line_height: Pixels,
        affinity: ClusterAffinity,
    ) -> Option<Point<Pixels>> {
        if let Some(rows) = &self.backend_rows {
            if index > self.len() {
                return None;
            }
            let row_index = rows
                .iter()
                .position(|row| {
                    index < row.bytes.end
                        || (index == row.bytes.end && affinity == ClusterAffinity::Upstream)
                })
                .unwrap_or(rows.len().checked_sub(1)?);
            let row = &rows[row_index];
            let x = cluster_caret_x(&row.clusters, index, affinity).unwrap_or_default();
            return Some(point(x, line_height * row_index));
        }
        if let Some(clusters) = self.unwrapped_layout.bidi_clusters.as_deref()
            && clusters.iter().any(|c| c.rtl)
        {
            if index > self.len() {
                return None;
            }
            let x = self
                .unwrapped_layout
                .x_for_index_with_affinity(index, affinity);
            // The fallback painter wraps the visual glyph stream. Use the same
            // physical boundaries, including which row owns an exact wrap edge.
            let owns_left = clusters
                .iter()
                .any(|c| c.x + c.width == x && c.edge(VisualSide::Right) == (index, affinity));
            let mut start_x = Pixels::ZERO;
            let mut row = 0;
            for boundary in &self.wrap_boundaries {
                let next = self.unwrapped_layout.runs[boundary.run_ix].glyphs[boundary.glyph_ix]
                    .position
                    .x;
                if x < next || (x == next && owns_left) {
                    break;
                }
                start_x = next;
                row += 1;
            }
            return Some(point(x - start_x, line_height * row));
        }
        let mut line_start_ix = 0;
        let line_end_indices = self
            .wrap_boundaries
            .iter()
            .map(|wrap_boundary| {
                let run = &self.unwrapped_layout.runs[wrap_boundary.run_ix];
                let glyph = &run.glyphs[wrap_boundary.glyph_ix];
                glyph.index
            })
            .chain([self.len()])
            .enumerate();
        for (ix, line_end_ix) in line_end_indices {
            let line_y = ix as f32 * line_height;
            if index < line_start_ix {
                break;
            } else if index > line_end_ix {
                line_start_ix = line_end_ix;
                continue;
            } else {
                let line_start_x = self.unwrapped_layout.x_for_index(line_start_ix);
                let x = self.unwrapped_layout.x_for_index(index) - line_start_x;
                return Some(point(x, line_y));
            }
        }

        None
    }
}

pub(crate) struct LineLayoutCache {
    state: RefCell<LineLayoutCacheState>,
    wrap_scratch: RefCell<WrapScratch>,
    pub(crate) platform_text_system: Arc<dyn PlatformTextSystem>,
    /// Advances when [`TextSystem::add_fonts`] successfully changes the font database.
    font_generation: Arc<AtomicUsize>,
    /// Records the generation represented by both frame caches.
    cached_font_generation: AtomicUsize,
    pub(crate) shaping: crate::fast::text::LineShaping,
}

#[derive(Default)]
pub(crate) struct WrapScratch {
    glyph_indices: FxHashSet<usize>,
    break_indices: Vec<usize>,
}

#[derive(Default)]
struct LineLayoutCacheState {
    previous_frame: FrameCache,
    current_frame: FrameCache,
}

#[derive(Default)]
pub(crate) struct FrameCache {
    pub(crate) lines: FxHashMap<Arc<CacheKey>, Arc<LineLayout>>,
    pub(crate) wrapped_lines: FxHashMap<Arc<CacheKey>, Arc<WrappedLineLayout>>,
    pub(crate) used_lines: Vec<Arc<CacheKey>>,
    pub(crate) used_wrapped_lines: Vec<Arc<CacheKey>>,
}

#[derive(Clone, Default)]
pub(crate) struct LineLayoutIndex {
    pub(crate) font_generation: usize,
    pub(crate) lines_index: usize,
    pub(crate) wrapped_lines_index: usize,
}

impl LineLayoutCache {
    pub fn new(
        platform_text_system: Arc<dyn PlatformTextSystem>,
        font_generation: Arc<AtomicUsize>,
    ) -> Self {
        let cached_font_generation = font_generation.load(Ordering::Acquire);
        Self {
            state: RefCell::default(),
            wrap_scratch: RefCell::default(),
            platform_text_system,
            font_generation,
            cached_font_generation: AtomicUsize::new(cached_font_generation),
            shaping: crate::fast::text::LineShaping::default(),
        }
    }

    pub fn layout_index(&self) -> LineLayoutIndex {
        let font_generation = self.clear_if_font_generation_changed();
        let state = self.state.borrow();
        let frame = &state.current_frame;
        LineLayoutIndex {
            font_generation,
            lines_index: frame.used_lines.len(),
            wrapped_lines_index: frame.used_wrapped_lines.len(),
        }
    }

    pub fn reuse_layouts(&self, range: Range<LineLayoutIndex>) {
        let font_generation = self.clear_if_font_generation_changed();
        if range.start.font_generation != font_generation
            || range.end.font_generation != font_generation
        {
            return;
        }
        let mut state = self.state.borrow_mut();
        let LineLayoutCacheState {
            previous_frame,
            current_frame,
        } = &mut *state;

        for key in &previous_frame.used_lines[range.start.lines_index..range.end.lines_index] {
            if let Some((key, line)) = previous_frame.lines.remove_entry(key) {
                current_frame.lines.insert(key, line);
            }
            current_frame.used_lines.push(key.clone());
        }

        for key in &previous_frame.used_wrapped_lines
            [range.start.wrapped_lines_index..range.end.wrapped_lines_index]
        {
            if let Some((key, line)) = previous_frame.wrapped_lines.remove_entry(key) {
                current_frame.wrapped_lines.insert(key, line);
            }
            current_frame.used_wrapped_lines.push(key.clone());
        }
    }

    pub fn truncate_layouts(&self, index: LineLayoutIndex) {
        let font_generation = self.clear_if_font_generation_changed();
        if index.font_generation != font_generation {
            return;
        }
        let mut state = self.state.borrow_mut();
        let current_frame = &mut state.current_frame;
        current_frame.used_lines.truncate(index.lines_index);
        current_frame
            .used_wrapped_lines
            .truncate(index.wrapped_lines_index);
    }

    pub fn finish_frame(&self) {
        let _font_generation = self.clear_if_font_generation_changed();
        let LineLayoutCacheState {
            previous_frame,
            current_frame,
        } = &mut *self.state.borrow_mut();
        crate::fast::text::carry_over_line_layouts(previous_frame, current_frame);
    }

    pub fn layout_wrapped_line<Text>(
        &self,
        text: Text,
        font_size: Pixels,
        runs: &[FontRun],
        wrap_width: Option<Pixels>,
        max_lines: Option<usize>,
    ) -> Arc<WrappedLineLayout>
    where
        Text: AsRef<str>,
        SharedString: From<Text>,
    {
        let _font_generation = self.clear_if_font_generation_changed();
        let key = &CacheKeyRef {
            text: text.as_ref(),
            font_size,
            runs,
            wrap_width,
            max_lines,
            force_width: None,
        } as &dyn AsCacheKeyRef;

        let state = self.state.borrow();
        if let Some(layout) = state.current_frame.wrapped_lines.get(key) {
            return layout.clone();
        }
        drop(state);

        let mut state = self.state.borrow_mut();
        let previous_frame_entry = state.previous_frame.wrapped_lines.remove_entry(key);
        if let Some((key, layout)) = previous_frame_entry {
            state
                .current_frame
                .wrapped_lines
                .insert(key.clone(), layout.clone());
            state.current_frame.used_wrapped_lines.push(key);
            layout
        } else {
            drop(state);
            let text = SharedString::from(text);
            let unwrapped_layout = self.layout_line::<&SharedString>(&text, font_size, runs, None);
            let backend_rows = wrap_width.and_then(|width| {
                self.shaping
                    .counters
                    .wrapped(|| {
                        self.platform_text_system.layout_line_wrapped(
                            text.as_ref(),
                            font_size,
                            runs,
                            width,
                            max_lines,
                        )
                    })
                    .or_else(|| unwrapped_layout.reordered_rows(text.as_ref(), width, max_lines))
            });
            let wrap_boundaries = if backend_rows.is_none()
                && let Some(wrap_width) = wrap_width
            {
                unwrapped_layout.compute_wrap_boundaries(
                    text.as_ref(),
                    wrap_width,
                    max_lines,
                    &mut self.wrap_scratch.borrow_mut(),
                )
            } else {
                SmallVec::new()
            };
            let layout = Arc::new(WrappedLineLayout {
                unwrapped_layout,
                wrap_boundaries,
                wrap_width,
                backend_rows,
            });
            let key = Arc::new(CacheKey {
                text,
                font_size,
                runs: SmallVec::from(runs),
                wrap_width,
                max_lines,
                force_width: None,
            });

            let mut state = self.state.borrow_mut();
            state
                .current_frame
                .wrapped_lines
                .insert(key.clone(), layout.clone());
            state.current_frame.used_wrapped_lines.push(key);

            layout
        }
    }

    pub fn layout_line<Text>(
        &self,
        text: Text,
        font_size: Pixels,
        runs: &[FontRun],
        force_width: Option<Pixels>,
    ) -> Arc<LineLayout>
    where
        Text: AsRef<str>,
        SharedString: From<Text>,
    {
        let _font_generation = self.clear_if_font_generation_changed();
        let key = &CacheKeyRef {
            text: text.as_ref(),
            font_size,
            runs,
            wrap_width: None,
            max_lines: None,
            force_width,
        } as &dyn AsCacheKeyRef;

        let state = self.state.borrow();
        if let Some(layout) = state.current_frame.lines.get(key) {
            return layout.clone();
        }
        drop(state);

        let mut state = self.state.borrow_mut();
        let LineLayoutCacheState {
            previous_frame,
            current_frame,
        } = &mut *state;
        if let Some((key, layout)) = previous_frame.lines.remove_entry(key) {
            current_frame.lines.insert(key.clone(), layout.clone());
            current_frame.used_lines.push(key);
            layout
        } else {
            let text = SharedString::from(text);
            let mut layout = crate::fast::text::shape_line(self, &text, font_size, runs);

            if let Some(force_width) = force_width {
                apply_force_width_to_layout(&mut layout, force_width);
            }

            let key = Arc::new(CacheKey {
                text,
                font_size,
                runs: SmallVec::from(runs),
                wrap_width: None,
                max_lines: None,
                force_width,
            });
            let layout = Arc::new(layout);
            current_frame.lines.insert(key.clone(), layout.clone());
            current_frame.used_lines.push(key);
            layout
        }
    }

    fn clear_if_font_generation_changed(&self) -> usize {
        let font_generation = self.font_generation.load(Ordering::Acquire);
        if self.cached_font_generation.load(Ordering::Acquire) == font_generation {
            return font_generation;
        }

        let mut state = self.state.borrow_mut();
        if self.cached_font_generation.load(Ordering::Acquire) == font_generation {
            return font_generation;
        }

        *state = LineLayoutCacheState::default();
        self.cached_font_generation
            .store(font_generation, Ordering::Release);
        font_generation
    }
}

// Combining marks (e.g. Thai vowel signs, Arabic diacritics) are shaped by
// HarfBuzz at the same x position as their base character. The force-width
// loop must not advance the cell counter for these zero-advance glyphs,
// otherwise they get displaced into the next cell. We detect them by checking
// whether shaped x has advanced by at least half a cell beyond the last base.
fn apply_force_width_to_layout(layout: &mut LineLayout, force_width: Pixels) {
    let mut glyph_pos: usize = 0;
    // NEG_INFINITY ensures the first glyph is always classified as a base.
    let mut last_base_shaped_x = px(f32::NEG_INFINITY);
    let mut last_base_actual_x = px(0.);

    let mut cell_edges = Vec::new();
    let mut adjusted = false;
    for run in layout.runs.iter_mut() {
        for glyph in run.glyphs.iter_mut() {
            let shaped_x = glyph.position.x;

            if shaped_x > last_base_shaped_x + force_width * 0.5 {
                let forced_x = glyph_pos * force_width;
                if (shaped_x - forced_x).abs() > px(1.) {
                    glyph.position.x = forced_x;
                    adjusted = true;
                }
                if layout.bidi_clusters.is_some() {
                    cell_edges.push((shaped_x, glyph.position.x));
                }
                last_base_shaped_x = shaped_x;
                last_base_actual_x = glyph.position.x;
                glyph_pos += 1;
            } else {
                glyph.position.x = last_base_actual_x + (shaped_x - last_base_shaped_x);
            }
        }
    }
    if adjusted && let Some(clusters) = &mut layout.bidi_clusters {
        // Map the shaper's edges into the same forced cells as the glyphs.
        // Within a cell preserve the relative positions of its graphemes.
        let project = |x: Pixels| {
            let next = cell_edges.partition_point(|&(old, _)| old <= x);
            let Some(&(old, actual)) = next.checked_sub(1).and_then(|i| cell_edges.get(i)) else {
                return x;
            };
            if let Some(&(end, to)) = cell_edges.get(next) {
                actual + (to - actual) * ((x - old) / (end - old))
            } else {
                actual + (x - old)
            }
        };
        for c in Arc::make_mut(clusters) {
            let right = project(c.x + c.width);
            c.x = project(c.x);
            c.width = right - c.x;
        }
        layout.width = project(layout.width);
    }
}

/// A run of text with a single font.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
#[expect(missing_docs)]
pub struct FontRun {
    pub len: usize,
    pub font_id: FontId,
}

trait AsCacheKeyRef {
    fn as_cache_key_ref(&self) -> CacheKeyRef<'_>;
}

#[derive(Clone, Debug, Eq)]
pub(crate) struct CacheKey {
    text: SharedString,
    font_size: Pixels,
    runs: SmallVec<[FontRun; 1]>,
    wrap_width: Option<Pixels>,
    max_lines: Option<usize>,
    force_width: Option<Pixels>,
}

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
struct CacheKeyRef<'a> {
    text: &'a str,
    font_size: Pixels,
    runs: &'a [FontRun],
    wrap_width: Option<Pixels>,
    max_lines: Option<usize>,
    force_width: Option<Pixels>,
}

impl PartialEq for dyn AsCacheKeyRef + '_ {
    fn eq(&self, other: &dyn AsCacheKeyRef) -> bool {
        self.as_cache_key_ref() == other.as_cache_key_ref()
    }
}

impl Eq for dyn AsCacheKeyRef + '_ {}

impl Hash for dyn AsCacheKeyRef + '_ {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_cache_key_ref().hash(state)
    }
}

impl AsCacheKeyRef for CacheKey {
    fn as_cache_key_ref(&self) -> CacheKeyRef<'_> {
        CacheKeyRef {
            text: &self.text,
            font_size: self.font_size,
            runs: self.runs.as_slice(),
            wrap_width: self.wrap_width,
            max_lines: self.max_lines,
            force_width: self.force_width,
        }
    }
}

impl PartialEq for CacheKey {
    fn eq(&self, other: &Self) -> bool {
        self.as_cache_key_ref().eq(&other.as_cache_key_ref())
    }
}

impl Hash for CacheKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_cache_key_ref().hash(state);
    }
}

impl<'a> Borrow<dyn AsCacheKeyRef + 'a> for Arc<CacheKey> {
    fn borrow(&self) -> &(dyn AsCacheKeyRef + 'a) {
        self.as_ref() as &dyn AsCacheKeyRef
    }
}

impl AsCacheKeyRef for CacheKeyRef<'_> {
    fn as_cache_key_ref(&self) -> CacheKeyRef<'_> {
        *self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GlyphId, NoopTextSystem, TextRun, TextSystem, WindowTextSystem, font};

    #[test]
    fn shape_line_shares_its_text_with_the_layout_cache() {
        let text_system =
            WindowTextSystem::new(Arc::new(TextSystem::new(Arc::new(NoopTextSystem::new()))));
        // Long enough to be stored on the heap rather than inline.
        let text = SharedString::from("let value = compute_something(argument_one, argument_two);");
        let runs = [TextRun {
            len: text.len(),
            font: font(".ZedMono"),
            ..Default::default()
        }];

        text_system.shape_line(text.clone(), px(14.), &runs, None);
        let state = text_system.line_layout_cache.state.borrow();
        let (key, _) = state.current_frame.lines.iter().next().unwrap();
        assert_eq!(key.text.as_ptr(), text.as_ptr());
    }

    #[test]
    fn layouts_held_outside_the_cache_outlive_frames_that_dont_use_them() {
        let text_system =
            WindowTextSystem::new(Arc::new(TextSystem::new(Arc::new(NoopTextSystem::new()))));
        let shape = |text: &'static str| {
            let runs = [TextRun {
                len: text.len(),
                font: font(".ZedMono"),
                ..Default::default()
            }];
            text_system
                .shape_text(text.into(), px(14.), &runs, Some(px(100.)), None)
                .unwrap()
                .remove(0)
                .layout
        };

        let held = shape("held");
        let dropped = Arc::downgrade(&shape("dropped").unwrapped_layout);
        for _ in 0..3 {
            text_system.finish_frame();
        }

        assert!(Arc::ptr_eq(&shape("held"), &held));
        assert!(dropped.upgrade().is_none());
    }

    fn glyph_at(x: f32, index: usize) -> ShapedGlyph {
        ShapedGlyph {
            id: GlyphId(0),
            position: point(px(x), px(0.)),
            index,
            is_emoji: false,
        }
    }

    fn make_layout(glyphs: Vec<ShapedGlyph>) -> LineLayout {
        LineLayout {
            bidi_clusters: None,
            font_size: px(16.),
            width: px(100.),
            ascent: px(12.),
            descent: px(4.),
            runs: vec![ShapedRun {
                font_id: FontId(0),
                glyphs,
            }],
            len: 0,
        }
    }

    fn glyph_x_positions(layout: &LineLayout) -> Vec<f32> {
        layout.runs[0]
            .glyphs
            .iter()
            .map(|g| f32::from(g.position.x))
            .collect()
    }

    #[test]
    fn test_wrap_preserves_shaped_clusters() {
        let mut layout = make_layout(vec![
            glyph_at(0., 0),
            glyph_at(5., 0),
            glyph_at(10., 3),
            glyph_at(15., 3),
        ]);
        layout.width = px(20.);
        layout.len = "你好".len();
        assert_eq!(
            layout
                .compute_wrap_boundaries("你好", px(15.), None, &mut WrapScratch::default())
                .as_slice(),
            &[WrapBoundary {
                run_ix: 0,
                glyph_ix: 2
            }],
        );

        let mut layout = make_layout(vec![glyph_at(0., 0), glyph_at(10., 0)]);
        layout.width = px(20.);
        layout.len = 1;
        assert!(
            layout
                .compute_wrap_boundaries("a", px(10.), None, &mut WrapScratch::default())
                .is_empty()
        );
    }

    #[test]
    fn test_wrap_right_to_left_text() {
        for (text, indices, expected_boundaries) in [
            ("אבג דהו", vec![11, 9, 7, 6, 4, 2, 0], vec![4]),
            ("a אבג b", vec![0, 1, 6, 4, 2, 8, 9], vec![2, 6]),
        ] {
            let mut layout = make_layout(
                indices
                    .iter()
                    .enumerate()
                    .map(|(position, index)| glyph_at(position as f32 * 10., *index))
                    .collect(),
            );
            layout.width = px(indices.len() as f32 * 10.);
            layout.len = text.len();
            assert_eq!(
                layout.compute_wrap_boundaries(text, px(40.), None, &mut WrapScratch::default()),
                expected_boundaries
                    .into_iter()
                    .map(|glyph_ix| WrapBoundary {
                        run_ix: 0,
                        glyph_ix
                    })
                    .collect::<SmallVec<[WrapBoundary; 1]>>(),
                "{text:?}",
            );
        }
    }

    #[test]
    fn test_wrap_ignores_breaks_inside_shaped_clusters() {
        let text = "x a-bcde";
        let mut layout = make_layout(
            [0, 1, 2, 5, 6, 7]
                .into_iter()
                .map(|index| glyph_at(index as f32 * 10., index))
                .collect(),
        );
        layout.width = px(80.);
        layout.len = text.len();
        assert_eq!(
            layout
                .compute_wrap_boundaries(text, px(60.), None, &mut WrapScratch::default())
                .as_slice(),
            &[WrapBoundary {
                run_ix: 0,
                glyph_ix: 2
            }],
        );
    }

    #[test]
    fn backend_wrapped_rows_use_row_local_bidi_geometry_for_caret_and_hits() {
        let mut unwrapped = make_layout(vec![]);
        unwrapped.len = 12;
        let layout = WrappedLineLayout {
            unwrapped_layout: Arc::new(unwrapped),
            wrap_boundaries: SmallVec::new(),
            wrap_width: Some(px(100.)),
            backend_rows: Some(vec![
                BackendWrappedRow {
                    layout: make_layout(vec![]),
                    bytes: 0..6,
                    clusters: vec![WrappedGlyphCluster {
                        bytes: 0..6,
                        x: px(80.),
                        width: px(20.),
                        rtl: true,
                    }],
                },
                BackendWrappedRow {
                    layout: make_layout(vec![]),
                    bytes: 6..12,
                    clusters: vec![WrappedGlyphCluster {
                        bytes: 6..12,
                        x: px(0.),
                        width: px(20.),
                        rtl: false,
                    }],
                },
            ]),
        };
        assert_eq!(layout.size(px(20.)).height, px(40.));
        assert_eq!(
            layout.position_for_index(0, px(20.)),
            Some(point(px(100.), px(0.)))
        );
        assert_eq!(
            layout.position_for_index(6, px(20.)),
            Some(point(px(0.), px(20.)))
        );
        assert_eq!(
            layout.closest_index_for_position(point(px(82.), px(0.)), px(20.)),
            Ok(6)
        );
        assert_eq!(
            layout.closest_index_for_position(point(px(98.), px(0.)), px(20.)),
            Ok(0)
        );
        assert_eq!(
            layout.closest_index_for_position(point(px(18.), px(20.)), px(20.)),
            Ok(12)
        );
    }

    #[test]
    fn test_force_width_latin_unchanged() {
        let cell_width = px(8.);
        let mut layout = make_layout(vec![glyph_at(0., 0), glyph_at(8., 1), glyph_at(16., 2)]);

        apply_force_width_to_layout(&mut layout, cell_width);

        let positions = glyph_x_positions(&layout);
        assert_eq!(positions, vec![0., 8., 16.]);
    }

    #[test]
    fn test_force_width_combining_marks_not_advanced() {
        let cell_width = px(8.);
        // Simulates Thai "กี" — base consonant at x=0, combining vowel also at x=0
        let mut layout = make_layout(vec![
            glyph_at(0., 0), // ก (base)
            glyph_at(0., 3), // ี (combining mark, same x)
        ]);

        apply_force_width_to_layout(&mut layout, cell_width);

        let positions = glyph_x_positions(&layout);
        assert_eq!(positions, vec![0., 0.]);
    }

    #[test]
    fn test_force_width_base_after_combining_mark() {
        let cell_width = px(8.);
        let mut layout = make_layout(vec![glyph_at(0., 0), glyph_at(0., 3), glyph_at(8., 6)]);

        apply_force_width_to_layout(&mut layout, cell_width);

        let positions = glyph_x_positions(&layout);
        assert_eq!(positions, vec![0., 0., 8.]);
    }

    #[test]
    fn test_force_width_multiple_combining_marks() {
        let cell_width = px(8.);
        // Simulates "ก้" — base + vowel + tone mark (two combining marks stacked)
        let mut layout = make_layout(vec![
            glyph_at(0., 0), // ก (base)
            glyph_at(0., 3), // vowel (combining)
            glyph_at(0., 6), // tone mark (combining)
            glyph_at(8., 9), // next base
        ]);

        apply_force_width_to_layout(&mut layout, cell_width);

        let positions = glyph_x_positions(&layout);
        assert_eq!(positions, vec![0., 0., 0., 8.]);
    }

    #[test]
    fn test_force_width_corrects_drifted_base_positions() {
        let cell_width = px(8.);
        // Font metrics don't perfectly match cell grid — glyphs drift >1px from cell boundary
        let mut layout = make_layout(vec![
            glyph_at(0.5, 0),  // within 1px tolerance, kept as-is
            glyph_at(10.2, 1), // >1px off from 8.0, corrected
            glyph_at(19.8, 2), // >1px off from 16.0, corrected
        ]);

        apply_force_width_to_layout(&mut layout, cell_width);

        let positions = glyph_x_positions(&layout);
        assert_eq!(positions, vec![0.5, 8., 16.]);
    }

    #[test]
    fn test_force_width_combining_mark_after_within_tolerance_base() {
        let cell_width = px(8.);
        // Base glyph is within 1px of grid so it keeps its shaped position.
        // The combining mark must align to the base's actual position, not the grid slot.
        let mut layout = make_layout(vec![glyph_at(0.5, 0), glyph_at(0.5, 3)]);

        apply_force_width_to_layout(&mut layout, cell_width);

        let positions = glyph_x_positions(&layout);
        assert_eq!(positions, vec![0.5, 0.5]);
    }

    #[test]
    fn test_wrap_ignores_the_sign_of_a_zero_wrap_width_in_the_cache() {
        let runs = [FontRun {
            len: 2,
            font_id: FontId(1),
        }];

        let cold_cache = LineLayoutCache::new(Arc::new(NoopTextSystem::new()), Arc::default());
        let cold = cold_cache.layout_wrapped_line("ab", px(0.), &runs, Some(px(0.)), None);

        let warm_cache = LineLayoutCache::new(Arc::new(NoopTextSystem::new()), Arc::default());
        warm_cache.layout_wrapped_line("ab", px(0.), &runs, Some(-px(0.)), None);
        let warm = warm_cache.layout_wrapped_line("ab", px(0.), &runs, Some(px(0.)), None);

        assert_eq!(warm.wrap_boundaries, cold.wrap_boundaries);
    }

    #[test]
    fn test_wrap_cache_distinguishes_max_lines() {
        let text = "one two three four five six";
        let runs = [FontRun {
            len: text.len(),
            font_id: FontId(1),
        }];
        let cache = LineLayoutCache::new(Arc::new(NoopTextSystem::new()), Arc::default());

        let unclamped = cache.layout_wrapped_line(text, px(14.), &runs, Some(px(50.)), None);
        assert!(unclamped.wrap_boundaries.len() > 1);

        let clamped = cache.layout_wrapped_line(text, px(14.), &runs, Some(px(50.)), Some(1));
        assert!(clamped.wrap_boundaries.is_empty());
    }
}
