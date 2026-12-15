use std::{
    borrow::Cow,
    cell::RefCell,
    ops::{Range, RangeInclusive},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use gpui::{HighlightStyle, SharedString, Task};
use gpui_base::input::{
    EditorState, FoldRange, HighlightStyleResolver, InputEdit as BaseInputEdit, InputHighlighter,
    InputHighlighterFactory, RopeExt as _,
};
use ropey::{LineType, Rope};
use tree_sitter::{InputEdit, ParseOptions, Point};

use super::{
    LanguageRegistry, SyntaxHighlighter,
    highlighter::{INJECTION_PARSE_TIMEOUT, parse_input_bytes},
};

#[path = "draw_first_folds.rs"]
mod draw_first_folds;

pub(crate) fn input_highlighter_factory() -> InputHighlighterFactory {
    Rc::new(|language| {
        LanguageRegistry::singleton().has_parser(language).then(|| {
            Box::new(TreeSitterInputHighlighter::new(language)) as Box<dyn InputHighlighter>
        })
    })
}

const SYNC_PARSE_TIMEOUT: Duration = Duration::from_millis(2);
const SYNC_PARSE_MAX_BYTES: usize = 256 * 1024;
const PARSE_DEBOUNCE: Duration = Duration::from_millis(150);
const HIGHLIGHT_VIEWPORT_PADDING: usize = 4096;

struct TreeSitterInputHighlighter {
    inner: Rc<RefCell<SyntaxHighlighter>>,
    parse_task: Rc<RefCell<Option<Task<()>>>>,
    fold_cache: Rc<RefCell<Option<Arc<draw_first_folds::Cache>>>>,
    pending_edits: Rc<RefCell<Vec<InputEdit>>>,
    revision: Rc<std::cell::Cell<u64>>,
    visible: RefCell<Range<usize>>,
}

impl TreeSitterInputHighlighter {
    fn new(language: &str) -> Self {
        Self {
            inner: Rc::new(RefCell::new(SyntaxHighlighter::new(language))),
            parse_task: Rc::new(RefCell::new(None)),
            fold_cache: Default::default(),
            pending_edits: Default::default(),
            revision: Default::default(),
            visible: RefCell::new(0..HIGHLIGHT_VIEWPORT_PADDING),
        }
    }

    fn record_edit(&self, edit: Option<InputEdit>) {
        self.revision.set(self.revision.get().wrapping_add(1));
        if let Some(edit) = edit {
            if self.fold_cache.borrow().is_some() {
                self.pending_edits.borrow_mut().push(edit);
            }
        } else {
            self.fold_cache.borrow_mut().take();
            self.pending_edits.borrow_mut().clear();
        }
    }

    /// Settle after the edits reached the tree: drop a pending background
    /// parse when the synchronous one `completed`, or schedule one for `text`.
    fn finish_update(
        &mut self,
        completed: bool,
        text: &Rope,
        folding: bool,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<EditorState>,
    ) {
        if completed {
            self.parse_task.borrow_mut().take();
            self.fold_cache.borrow_mut().take();
            self.pending_edits.borrow_mut().clear();
            return;
        }

        let highlighter = self.inner.clone();
        let parse_task = self.parse_task.clone();
        let fold_cache = self.fold_cache.clone();
        let previous = fold_cache.borrow().clone();
        let pending = self.pending_edits.clone();
        let edits = pending.borrow().clone();
        let revision = self.revision.clone();
        let requested = revision.get();
        let language = highlighter.borrow().language().clone();
        let old_tree = highlighter.borrow().tree().cloned();
        let injection_data = highlighter.borrow().injection_parse_data();
        let query = gpui::fast_draw_first_enabled()
            .then(|| highlighter.borrow().highlight_query())
            .flatten();
        let viewport = self.visible.borrow().clone();
        let viewport = viewport.start.min(text.len())..viewport.end.min(text.len());
        let mut index = highlighter.borrow().scoped_rust.clone();
        let text = text.clone();
        let text_for_apply = text.clone();
        let cancel = Arc::new(AtomicBool::new(false));

        let task = cx.spawn_in(window, async move |entity, cx| {
            struct CancelOnDrop(Arc<AtomicBool>);
            impl Drop for CancelOnDrop {
                fn drop(&mut self) {
                    self.0.store(true, Ordering::Relaxed);
                }
            }
            let _cancel_guard = CancelOnDrop(cancel.clone());
            if !gpui::fast_draw_first_enabled() {
                cx.background_executor().timer(PARSE_DEBOUNCE).await;
            }

            let parse_cancel = cancel.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    let (mut parser, grammar) =
                        LanguageRegistry::singleton().parser(&language).ok()?;
                    parser.set_language(&grammar).ok()?;
                    let mut progress = |_: &tree_sitter::ParseState| {
                        if parse_cancel.load(Ordering::Relaxed) {
                            std::ops::ControlFlow::Break(())
                        } else {
                            std::ops::ControlFlow::Continue(())
                        }
                    };
                    let options = ParseOptions::new().progress_callback(&mut progress);
                    let tree = parser.parse_with_options(
                        &mut |offset, _| parse_input_bytes(&text, offset),
                        old_tree.as_ref(),
                        Some(options),
                    )?;
                    if parse_cancel.load(Ordering::Relaxed) {
                        return None;
                    }
                    // `cancel` only reaches the host parse, so each injection layer
                    // keeps its fixed budget here, as before.
                    // The query is unbounded here: off the main thread it runs to
                    // completion.
                    let injections = injection_data
                        .and_then(|data| {
                            let captures = index
                                .as_mut()
                                .and_then(|idx| idx.update(&data, old_tree.as_ref(), &tree, &text));
                            SyntaxHighlighter::compute_layers(
                                data,
                                &tree,
                                &text,
                                Some(INJECTION_PARSE_TIMEOUT),
                                None,
                                captures,
                            )
                        })
                        .unwrap_or_default();
                    let folds = folding.then(|| {
                        Arc::new(draw_first_folds::Cache::update(
                            previous.as_deref(),
                            old_tree.as_ref(),
                            &tree,
                            &text,
                            &edits,
                            requested,
                        ))
                    });
                    let colors = query
                        .filter(|_| injections.deferred.is_empty())
                        .map(|query| {
                            super::highlighter::VisibleHighlights::build(
                                &tree,
                                &query,
                                &text,
                                &injections.layers,
                                viewport,
                            )
                        });
                    Some((tree, injections, folds, index, colors))
                })
                .await;

            if let Some((tree, injections, folds, index, colors)) = result {
                if revision.get() != requested {
                    return;
                }
                let _ = entity.update(cx, |state, cx| {
                    let mut syntax = highlighter.borrow_mut();
                    if !syntax.text().eq(&text_for_apply) {
                        return;
                    }
                    let ranges = folds
                        .as_ref()
                        .map(|c| c.ranges.as_ref().clone())
                        .unwrap_or_default();
                    fold_cache.replace(folds);
                    pending.borrow_mut().clear();
                    let same = state.highlighter_visible_range().is_some_and(|visible| {
                        colors
                            .as_ref()
                            .zip(syntax.visible_cache.as_ref())
                            .is_some_and(|(new, old)| new.same_visible(old, &visible))
                    });
                    syntax.apply_background_tree(tree, &text_for_apply, injections);
                    syntax.scoped_rust = index;
                    syntax.visible_cache = colors;
                    drop(syntax);
                    let _wake = gpui::fast_wake_cause(4);
                    state.apply_highlighter_fold_candidates_quiet(ranges, !same, cx);
                });
            }
        });
        parse_task.borrow_mut().replace(task);
    }
}

impl SyntaxHighlighter {
    pub(crate) fn update_input(
        &mut self,
        edit: Option<BaseInputEdit>,
        text: &Rope,
        timeout: Option<Duration>,
    ) -> bool {
        self.update(edit.map(to_tree_sitter_edit), text, timeout)
    }
}

impl InputHighlighter for TreeSitterInputHighlighter {
    fn language(&self) -> SharedString {
        self.inner.borrow().language().clone()
    }

    fn update(
        &mut self,
        edit: Option<BaseInputEdit>,
        text: &Rope,
        folding: bool,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<EditorState>,
    ) {
        let edit = edit.map(to_tree_sitter_edit);
        self.record_edit(edit);
        let completed = {
            let mut highlighter = self.inner.borrow_mut();
            if gpui::fast_draw_first_enabled() || text.len() > SYNC_PARSE_MAX_BYTES {
                highlighter.edit_tree(edit, text);
                false
            } else {
                highlighter.update(edit, text, Some(SYNC_PARSE_TIMEOUT))
            }
        };
        self.finish_update(completed, text, folding, window, cx);
    }

    fn update_batch(
        &mut self,
        edits: &[(BaseInputEdit, Rope)],
        folding: bool,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<EditorState>,
    ) {
        let Some((_, text)) = edits.last() else {
            return;
        };
        let edits: Vec<InputEdit> = edits
            .iter()
            .map(|(edit, _)| to_tree_sitter_edit(*edit))
            .collect();
        for &edit in &edits {
            self.record_edit(Some(edit));
        }
        let completed = {
            let mut highlighter = self.inner.borrow_mut();
            if gpui::fast_draw_first_enabled() || text.len() > SYNC_PARSE_MAX_BYTES {
                for edit in edits {
                    highlighter.edit_tree(Some(edit), text);
                }
                false
            } else {
                highlighter.update_edits(&edits, text, Some(SYNC_PARSE_TIMEOUT))
            }
        };
        self.finish_update(completed, text, folding, window, cx);
    }

    fn styles(
        &self,
        range: &Range<usize>,
        resolver: &dyn HighlightStyleResolver,
    ) -> Vec<(Range<usize>, HighlightStyle)> {
        let mut visible = self.visible.borrow_mut();
        // Styles are requested one line at a time. Keep the surrounding lines
        // in the worker's viewport until painting moves outside it.
        if range.start < visible.start || range.end > visible.end {
            *visible = range.start.saturating_sub(HIGHLIGHT_VIEWPORT_PADDING)
                ..range.end.saturating_add(HIGHLIGHT_VIEWPORT_PADDING);
        }
        drop(visible);
        self.inner.borrow().styles(range, resolver)
    }
    fn fold_ranges(&self, text: &Rope) -> Vec<FoldRange> {
        self.inner
            .borrow()
            .tree()
            .map(|tree| extract_fold_ranges(tree, text))
            .unwrap_or_default()
    }

    fn fold_ranges_for_edit(&self, range: Range<usize>, text: &Rope) -> Vec<FoldRange> {
        // `adjust_folds_for_edit` drops every candidate whose lines touch the
        // edit, so the re-extraction covers those lines, not just its bytes.
        let start_row = text.offset_to_point(range.start).row;
        let end_row = text.offset_to_point(range.end.min(text.len())).row;
        self.inner
            .borrow()
            .tree()
            .map(|tree| {
                let seek = if trim_editor_enabled() {
                    FoldSeek::Trimmed
                } else {
                    FoldSeek::Rows
                };
                extract_folds(tree, text, start_row..=end_row, seek)
            })
            .unwrap_or_default()
    }
}

fn to_tree_sitter_edit(edit: BaseInputEdit) -> InputEdit {
    InputEdit {
        start_byte: edit.start_byte,
        old_end_byte: edit.old_end_byte,
        new_end_byte: edit.new_end_byte,
        start_position: Point::new(edit.start_position.row, edit.start_position.column),
        old_end_position: Point::new(edit.old_end_position.row, edit.old_end_position.column),
        new_end_position: Point::new(edit.new_end_position.row, edit.new_end_position.column),
    }
}

fn extract_fold_ranges(tree: &tree_sitter::Tree, text: &Rope) -> Vec<FoldRange> {
    extract_fold_ranges_in_rows(tree, text, 0..=usize::MAX)
}

#[derive(Clone, Copy)]
enum FoldSeek {
    #[cfg(test)]
    FromStart,
    Rows,
    Trimmed,
}

fn trim_editor_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var_os("RUSTUI_G5_PROFILE").as_deref() == Some("1".as_ref())
            || std::env::var_os("RUSTUI_G5_TRIM_EDITOR").as_deref() == Some("1".as_ref())
    })
}

/// Fold ranges of the nodes whose rows intersect `rows`. A fold can end on the row after
/// its node (see [`fold_range_for_node`]), so that row counts as one of the node's.
fn extract_fold_ranges_in_rows(
    tree: &tree_sitter::Tree,
    text: &Rope,
    rows: RangeInclusive<usize>,
) -> Vec<FoldRange> {
    extract_folds(tree, text, rows, FoldSeek::Rows)
}

fn extract_folds(
    tree: &tree_sitter::Tree,
    text: &Rope,
    rows: RangeInclusive<usize>,
    seek: FoldSeek,
) -> Vec<FoldRange> {
    let mut ranges = Vec::new();
    let mut cursor = tree.walk();
    collect_fold_children(&mut cursor, text, &rows, &mut ranges, seek);
    ranges.sort_by_key(|range| range.start_line);
    ranges.dedup_by_key(|range| range.start_line);
    ranges
}

fn collect_fold_children(
    cursor: &mut tree_sitter::TreeCursor<'_>,
    text: &Rope,
    rows: &RangeInclusive<usize>,
    out: &mut Vec<FoldRange>,
    seek: FoldSeek,
) {
    // A fold can include one row past its syntax node. A child ending
    // anywhere on the row two before `first` cannot overlap the edit.
    let first = *rows.start();
    let seek_column = match seek {
        #[cfg(test)]
        FoldSeek::FromStart => None,
        FoldSeek::Rows => Some(0),
        FoldSeek::Trimmed => Some(u32::MAX as usize),
    };
    let found = match seek_column {
        Some(column) if first > 2 => cursor
            .goto_first_child_for_point(Point::new(first - 2, column))
            .is_some(),
        _ => cursor.goto_first_child(),
    };
    if !found {
        return;
    }
    loop {
        let node = cursor.node();
        let start = node.start_position().row;
        let end = node.end_position().row;
        if start > *rows.end() {
            break;
        }
        if node.is_named() && end > start && end.saturating_add(1) >= first {
            if let Some(range) = fold_range_for_node(node, text) {
                out.push(range);
            }
            collect_fold_children(cursor, text, rows, out, seek);
        }
        if !cursor.goto_next_sibling() {
            break;
        }
    }
    cursor.goto_parent();
}

/// The fold of a multi-row node. The node's last row goes with the fold (hidden), unless it
/// closes a bracket that the first row opens (`FROM (` … `) t;`: the closer stays visible, as
/// VS Code and Zed do) or more code follows the node on that row (`) t; SELECT 1`).
fn fold_range_for_node(node: tree_sitter::Node, text: &Rope) -> Option<FoldRange> {
    let start = node.start_position().row;
    let mut end = node.end_position().row;
    let mut end_byte = node.end_byte();
    if node.has_changes() && end > start {
        #[cfg(feature = "tree-sitter-rust")]
        if node.kind() == "line_comment" && *node.language() == tree_sitter_rust::LANGUAGE.into() {
            // The edited tree may still treat text on both sides of an
            // inserted newline as one comment. Neither line can fold it.
            return None;
        }

        // Tree::edit can extend a node over whitespace inserted at its
        // trailing boundary. Keep that synthetic row out of provisional
        // gutter geometry until the worker returns a fresh tree.
        let bytes = text.try_slice(node.byte_range()).ok()?;
        let trailing = bytes
            .chars_at(bytes.len())
            .reversed()
            .take_while(char::is_ascii_whitespace)
            .count();
        end_byte -= trailing;
        end = text.byte_to_line_idx(end_byte, LineType::LF);
    }
    if end <= start {
        return None;
    }
    fold_range_at(text, start, end, end_byte)
}

fn fold_range_at(text: &Rope, start: usize, end: usize, end_byte: usize) -> Option<FoldRange> {
    let start_line = Cow::from(text.get_line(start, LineType::LF)?);
    if end >= text.len_lines(LineType::LF) {
        return None;
    }
    let line_start = text.line_to_byte_idx(end, LineType::LF);
    let line_end = text.line_to_byte_idx(end + 1, LineType::LF);
    let end_line = Cow::from(text.slice(line_start..line_end));
    let rest = end_line.get(end_byte.checked_sub(line_start)?..)?;
    if closes_opened_bracket(&start_line, &end_line) || has_code_after(rest) {
        (end - start >= 2).then(|| FoldRange::new(start, end))
    } else {
        Some(FoldRange::new(start, end + 1))
    }
}

/// The first row ends with an opening bracket and the last row starts with its closer.
fn closes_opened_bracket(first_row: &str, last_row: &str) -> bool {
    let Some(open) = first_row.trim_end().chars().last() else {
        return false;
    };
    let close = match open {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        _ => return false,
    };
    last_row.trim_start().starts_with(close)
}

/// Text after a node on its last row is code, not just separators or a trailing comment.
fn has_code_after(rest: &str) -> bool {
    let rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == ';' || c == ',');
    !(rest.is_empty() || rest.starts_with("--") || rest.starts_with("//") || rest.starts_with('#'))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fold ranges of `source` parsed as `language`, as `(start_line, end_line)`.
    fn fold_spans(language: &str, source: &str) -> Vec<(usize, usize)> {
        let text = Rope::from(source);
        let mut highlighter = SyntaxHighlighter::new(language);
        highlighter.update(None, &text, None);
        let tree = highlighter
            .tree()
            .expect("the highlighter parsed the source");
        extract_fold_ranges(tree, &text)
            .iter()
            .map(|range| (range.start_line, range.end_line))
            .collect()
    }

    #[test]
    fn statement_without_brackets_hides_its_last_line() {
        // `WHERE id = 1;` is the last row of the statement and of the WHERE clause,
        // so both folds hide it.
        assert_eq!(
            fold_spans("sql", "SELECT id\nFROM users\nWHERE id = 1;\n"),
            [(0, 3), (1, 3)]
        );
    }

    #[test]
    fn statement_ending_on_the_last_text_line_still_folds() {
        assert_eq!(
            fold_spans("sql", "SELECT 1\nFROM t\nWHERE a = 1"),
            [(0, 3), (1, 3)]
        );
    }

    #[test]
    fn closing_bracket_line_stays_visible() {
        assert_eq!(
            fold_spans("json", "{\n  \"a\": 1,\n  \"b\": 2\n}"),
            [(0, 3)]
        );
        assert_eq!(
            fold_spans("rust", "fn main() {\n    let x = 1;\n}\n"),
            [(0, 2)]
        );
    }

    #[test]
    fn code_after_the_node_on_its_last_line_stays_visible() {
        // The statement ends with `;` on row 2, and `SELECT 3` follows it there.
        assert_eq!(
            fold_spans("sql", "SELECT 1\nFROM t\nWHERE a = 1; SELECT 3\n"),
            [(0, 2)]
        );
    }

    #[test]
    fn separators_and_comments_after_the_node_do_not_count_as_code() {
        assert_eq!(
            fold_spans("sql", "SELECT id\nFROM users\nWHERE id = 1; -- done\n"),
            [(0, 3), (1, 3)]
        );
    }

    #[test]
    fn two_line_node_folds_its_last_line() {
        assert_eq!(fold_spans("sql", "SELECT id\nFROM users;\n"), [(0, 2)]);
    }

    #[test]
    fn one_line_node_is_not_a_fold() {
        assert!(fold_spans("sql", "SELECT 1;\n").is_empty());
    }
}

#[cfg(all(test, feature = "tree-sitter-rust"))]
mod scoped_fold_tests {
    use super::*;

    #[test]
    fn newline_at_type_item_end_does_not_create_a_provisional_fold() {
        let source = "pub type Micros = u64;// G0 source block 0\nfn f() {\n let x = 1;\n}\n";
        let offset = source.find(";//").unwrap() + 1;
        assert_no_provisional_fold_at_newline(source, offset, "type_item");
    }

    #[test]
    fn newline_between_line_comments_does_not_create_a_provisional_fold() {
        let source = "// Timing limits for a motion recorder.// G0 source block 0\nfn f() {\n let x = 1;\n}\n";
        let offset = source.find(".//").unwrap() + 1;
        assert_no_provisional_fold_at_newline(source, offset, "line_comment");
    }

    fn assert_no_provisional_fold_at_newline(source: &str, offset: usize, kind: &str) {
        let edited = format!("{}\n{}", &source[..offset], &source[offset..]);
        let text = Rope::from(edited.as_str());
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .unwrap();
        let mut provisional = parser.parse(source, None).unwrap();
        provisional.edit(&InputEdit {
            start_byte: offset,
            old_end_byte: offset,
            new_end_byte: offset + 1,
            start_position: Point::new(0, offset),
            old_end_position: Point::new(0, offset),
            new_end_position: Point::new(1, 0),
        });
        let first = provisional.root_node().named_child(0).unwrap();
        assert_eq!(first.kind(), kind);
        assert!(first.has_changes());
        assert_eq!(first.end_position().row, 1);
        let parsed = parser.parse(&edited, None).unwrap();
        let expected = extract_fold_ranges_in_rows(&parsed, &text, 0..=5);
        assert!(!expected.is_empty(), "retain the genuine function fold");
        assert_eq!(
            extract_fold_ranges_in_rows(&provisional, &text, 0..=5),
            expected
        );
    }

    #[test]
    fn seeking_fold_children_preserves_ranges_and_edit_boundaries() {
        let source = (0..30)
            .map(|n| {
                format!("fn f{n}() {{\n if true {{\n  println!(\"x\");\n }}\n}} // trailing\n")
            })
            .collect::<String>();
        let text = Rope::from(source.as_str());
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .unwrap();
        let tree = parser.parse(&source, None).unwrap();
        for first in 0..150 {
            let rows = first..=first + 2;
            let expected = extract_folds(&tree, &text, rows.clone(), FoldSeek::FromStart);
            assert_eq!(
                extract_fold_ranges_in_rows(&tree, &text, rows.clone()),
                expected,
                "default seek at row {first}"
            );
            assert_eq!(
                extract_folds(&tree, &text, rows, FoldSeek::Trimmed),
                expected,
                "opt-in trim at row {first}"
            );
        }
    }
}

#[cfg(test)]
mod fold_end_tests {
    use super::*;

    #[test]
    fn last_line_visibility_uses_closing_brackets_and_trailing_code() {
        let visible = |first: &str, last: &str, end: usize| {
            let source = format!("{first}\nbody\n{last}");
            let byte = first.len() + "\nbody\n".len() + end;
            fold_range_at(&Rope::from(source.as_str()), 0, 2, byte)
                .unwrap()
                .end_line
        };
        assert_eq!(visible("f(", ") // done", 1), 2);
        assert_eq!(visible("select", "end; more()", 3), 2);
        assert_eq!(visible("select", "end; // done", 3), 3);
    }

    #[test]
    fn fold_end_visibility_survives_rope_chunks_and_utf8() {
        let filler = "é".repeat(4096);
        let source = format!("select\r\nbody\r\nend; // {filler}\r\n");
        let text = Rope::from(source.as_str());
        assert!(text.get_line(2, LineType::LF).unwrap().as_str().is_none());
        let end = source.find("end;").unwrap() + "end".len();
        assert_eq!(fold_range_at(&text, 0, 2, end).unwrap().end_line, 3);
        assert!(fold_range_at(&text, 0, 2, source.find('é').unwrap() + 1).is_none());

        let source = format!("select\r\nbody\r\nend; {filler}()");
        let text = Rope::from(source.as_str());
        assert_eq!(fold_range_at(&text, 0, 2, end).unwrap().end_line, 2);
    }
}

#[cfg(all(test, feature = "tree-sitter-rust"))]
mod worker_parity_tests {
    use super::*;
    use gpui::{AppContext as _, TestAppContext};

    #[test]
    fn visible_lines_share_a_worker_viewport_until_the_window_scrolls() {
        let adapter = TreeSitterInputHighlighter::new("rust");
        let theme = crate::highlighter::HighlightTheme::default_dark();
        adapter.styles(&(0..16), theme.as_ref());
        adapter.styles(&(20..36), theme.as_ref());
        assert_eq!(*adapter.visible.borrow(), 0..HIGHLIGHT_VIEWPORT_PADDING);

        let scroll = 10_000..10_032;
        adapter.styles(&scroll, theme.as_ref());
        let expected =
            scroll.start - HIGHLIGHT_VIEWPORT_PADDING..scroll.end + HIGHLIGHT_VIEWPORT_PADDING;
        adapter.styles(&(scroll.end + 4..scroll.end + 20), theme.as_ref());
        assert_eq!(*adapter.visible.borrow(), expected);
    }

    #[gpui::test]
    fn stale_worker_cannot_publish_syntax_or_folds(cx: &mut TestAppContext) {
        assert!(gpui::fast_draw_first_enabled());
        cx.update(crate::init);
        let window = cx.add_empty_window();
        let original = "fn original() {\n    let value = 1;\n}\n";
        let replacement = "fn replacement() {\n    if true {\n        let value = 2;\n    }\n}\n";

        for latest in [original, replacement] {
            let editor = window.update(|window, app| app.new(|cx| EditorState::new(window, cx)));
            let mut adapter = TreeSitterInputHighlighter::new("rust");
            let latest_text = Rope::from(latest);
            window.update(|w, app| {
                editor.update(app, |state, cx| {
                    state.set_value(latest, w, cx);
                    adapter.update(None, &Rope::from(original), true, w, cx);
                    // Let the old worker finish while the new parse is still unscheduled.
                    // When the bytes match, an edit and undo have superseded its revision.
                    // With different bytes, exercise the separate text check directly.
                    if latest == original {
                        adapter.record_edit(None);
                        adapter
                            .inner
                            .borrow_mut()
                            .edit_tree(None, &Rope::from(replacement));
                        adapter.record_edit(None);
                    }
                    adapter.inner.borrow_mut().edit_tree(None, &latest_text);
                });
            });
            window.run_until_parked();
            assert!(adapter.inner.borrow().tree().is_none());
            assert!(adapter.fold_cache.borrow().is_none());
            window.update(|_, app| assert!(editor.read(app).fold_candidates().is_empty()));

            window.update(|w, app| {
                editor.update(app, |_, cx| {
                    adapter.finish_update(false, &latest_text, true, w, cx)
                })
            });
            window.run_until_parked();
            let mut fresh = SyntaxHighlighter::new("rust");
            assert!(fresh.update(None, &latest_text, None));
            let expected_tree = fresh.tree().unwrap();
            let expected_folds = extract_fold_ranges(expected_tree, &latest_text);
            assert!(!expected_folds.is_empty());
            let syntax = adapter.inner.borrow();
            assert_eq!(syntax.text(), &latest_text);
            assert_eq!(
                syntax.tree().unwrap().root_node().to_sexp(),
                expected_tree.root_node().to_sexp(),
            );
            assert_eq!(
                adapter
                    .fold_cache
                    .borrow()
                    .as_ref()
                    .unwrap()
                    .ranges
                    .as_slice(),
                expected_folds
            );
            window.update(|_, app| assert_eq!(editor.read(app).fold_candidates(), expected_folds));
        }
    }

    // L-0161–L-0165. Use the actual editor adapter, executor, injected Rust
    // ranges and viewport resolver for a replacement, undo and stale worker.
    #[gpui::test]
    fn latest_edit_wins_and_offscreen_styles_match_a_fresh_parse(cx: &mut TestAppContext) {
        assert!(gpui::fast_draw_first_enabled());
        cx.update(crate::init);
        let window = cx.add_empty_window();
        let editor = window.update(|window, app| app.new(|cx| EditorState::new(window, cx)));
        let mut adapter = TreeSitterInputHighlighter::new("rust");
        let theme = crate::highlighter::HighlightTheme::default_dark();
        let initial = "fn main() {\n let first = 1;\n println!(\"text\");\n}\n";
        let mut latest = Rope::from(initial);
        window.update(|w, app| {
            editor.update(app, |_, cx| adapter.update(None, &latest, true, w, cx))
        });
        window.run_until_parked();
        let visible = 0..initial.find("println!").unwrap();
        adapter.styles(&visible, theme.as_ref());
        for replacements in [&["2", "value", "42"][..], &["1"][..], &["名前", "2"][..]] {
            for replacement in replacements {
                let old = latest.to_string();
                let start = old.find("= ").unwrap() + 2;
                let end = start + old[start..].find(';').unwrap();
                let mut next = old.clone();
                next.replace_range(start..end, replacement);
                let next = Rope::from(next.as_str());
                let edit = BaseInputEdit {
                    start_byte: start,
                    old_end_byte: end,
                    new_end_byte: start + replacement.len(),
                    start_position: latest.offset_to_point(start),
                    old_end_position: latest.offset_to_point(end),
                    new_end_position: next.offset_to_point(start + replacement.len()),
                };
                // Queue another edit before permitting the previous worker to apply.
                window.update(|w, app| {
                    editor.update(app, |_, cx| adapter.update(Some(edit), &next, true, w, cx))
                });
                latest = next;
            }
            window.run_until_parked();
            let mut full = SyntaxHighlighter::new("rust");
            assert!(full.update(None, &latest, None));
            let expected_tree = full.tree().unwrap();
            let actual = adapter.inner.borrow();
            assert_eq!(
                actual.tree().unwrap().root_node().to_sexp(),
                expected_tree.root_node().to_sexp()
            );
            assert_eq!(actual.text(), &latest);
            assert_eq!(
                adapter
                    .fold_cache
                    .borrow()
                    .as_ref()
                    .unwrap()
                    .ranges
                    .as_slice(),
                extract_fold_ranges(expected_tree, &latest)
            );
            for range in [visible.clone(), visible.end..latest.len(), 0..latest.len()] {
                assert_eq!(
                    adapter.styles(&range, theme.as_ref()),
                    full.styles(&range, theme.as_ref())
                );
            }
        }
    }
}
