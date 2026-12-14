//! L9: index the two rooted Rust injection patterns across successive editor revisions.
//! Layer construction, including deferred parsing, remains the Kit pipeline.
use super::*;
use std::ops::Range as ByteRange;
use tree_sitter::Range as NodeRange;

const PINNED_QUERY: &str = "((macro_invocation\n  (token_tree) @injection.content)\n (#set! injection.language \"rust\")\n (#set! injection.include-children))\n\n((macro_rule\n  (token_tree) @injection.content)\n (#set! injection.language \"rust\")\n (#set! injection.include-children))";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Capture {
    // The matcher is rooted at the macro, not at the injected token tree.
    scope: NodeRange,
    content: NodeRange,
}

fn bytes(range: NodeRange) -> ByteRange<usize> {
    range.start_byte..range.end_byte
}

fn intersects(a: ByteRange<usize>, b: &ByteRange<usize>) -> bool {
    a.start < a.end && a.start < b.end && b.start < a.end
}

fn affected_ranges(
    old: &Tree,
    tree: &Tree,
    structural: Vec<ByteRange<usize>>,
    edits: &[InputEdit],
    len: usize,
) -> Vec<ByteRange<usize>> {
    let mut ranges = structural;
    // Structural ranges omit some text edits. The one-byte halo also
    // discovers zero-width deletions and changes at node boundaries.
    for (i, edit) in edits.iter().enumerate() {
        let mut range = NodeRange {
            start_byte: edit.start_byte,
            end_byte: edit.new_end_byte,
            start_point: edit.start_position,
            end_point: edit.new_end_position,
        };
        for subsequent in &edits[i + 1..] {
            subsequent.edit_range(&mut range);
        }
        ranges.push(
            range.start_byte.saturating_sub(1).min(len)..range.end_byte.saturating_add(1).min(len),
        );
    }
    // Damage may touch a macro name rather than the captured token tree.
    // Include the enclosing match root at either edge on both trees.
    let affected = ranges.clone();
    for range in affected.iter().filter(|r| !r.is_empty()) {
        for syntax in [old, tree] {
            for byte in [range.start, range.end - 1] {
                let mut node = syntax
                    .root_node()
                    .descendant_for_byte_range(byte, byte.saturating_add(1));
                while let Some(current) = node {
                    if matches!(current.kind(), "macro_invocation" | "macro_rule") {
                        ranges.push(current.byte_range());
                    }
                    node = current.parent();
                }
            }
        }
    }
    ranges.sort_unstable_by_key(|r| r.start);
    let mut merged: Vec<ByteRange<usize>> = Vec::with_capacity(ranges.len());
    for range in ranges.into_iter().filter(|r| !r.is_empty()) {
        if let Some(last) = merged.last_mut().filter(|last| last.end >= range.start) {
            last.end = last.end.max(range.end);
        } else {
            merged.push(range);
        }
    }
    merged
}

fn collect(
    data: &InjectionParseData,
    tree: &Tree,
    text: &Rope,
    scope: Option<ByteRange<usize>>,
    captures: &mut Vec<Capture>,
) -> bool {
    let mut cursor = QueryCursor::new();
    if let Some(scope) = &scope {
        cursor.set_byte_range(scope.clone());
    }
    let mut matches = cursor.matches(&data.query, tree.root_node(), TextProvider(text));
    while let Some(m) = matches.next() {
        for cap in m
            .captures
            .iter()
            .filter(|cap| Some(cap.index) == data.content_capture_index)
        {
            let Some(root) = cap.node.parent() else {
                return false;
            };
            let capture = Capture {
                scope: root.range(),
                content: cap.node.range(),
            };
            if scope
                .as_ref()
                .is_none_or(|dirty| intersects(bytes(capture.scope), dirty))
            {
                captures.push(capture);
            }
        }
    }
    drop(matches);
    !cursor.did_exceed_match_limit()
}

#[derive(Clone)]
pub(in crate::highlighter) struct Index {
    generation: u64,
    query: Arc<Query>,
    #[cfg(test)]
    pub(super) empty_hits: usize,
    captures: Option<Arc<[Capture]>>,
    edits: Vec<InputEdit>,
}

impl Index {
    pub(super) fn new(
        config: &super::super::LanguageConfig,
        grammar: &tree_sitter::Language,
        generation: u64,
        query: Option<&Arc<Query>>,
    ) -> Option<Self> {
        let enabled = gpui::fast_g5_profile_enabled()
            || std::env::var("RUSTUI_G5_L9_SCOPED").as_deref() == Ok("1")
            || std::env::var("RUSTUI_HL_FASTPATH").as_deref() == Ok("1");
        Self::new_if_enabled(config, grammar, generation, query, enabled)
    }

    fn new_if_enabled(
        config: &super::super::LanguageConfig,
        grammar: &tree_sitter::Language,
        generation: u64,
        query: Option<&Arc<Query>>,
        enabled: bool,
    ) -> Option<Self> {
        #[cfg(feature = "tree-sitter-rust")]
        if enabled
            && config.name.as_ref() == "rust"
            && config.injections.as_ref() == PINNED_QUERY
            && grammar == &tree_sitter_rust::LANGUAGE.into()
        {
            return Some(Self {
                generation,
                query: query?.clone(),
                #[cfg(test)]
                empty_hits: 0,
                captures: None,
                edits: Vec::new(),
            });
        }
        let _ = (config, grammar, generation, query, enabled);
        None
    }

    pub(super) fn edit(&mut self, edit: Option<InputEdit>) {
        if let Some(edit) = edit {
            if self.captures.is_some() {
                self.edits.push(edit);
            }
        } else {
            self.captures = None;
            self.edits.clear();
        }
    }

    pub(in crate::highlighter) fn update(
        &mut self,
        data: &InjectionParseData,
        old: Option<&Tree>,
        tree: &Tree,
        text: &Rope,
    ) -> Option<&[Capture]> {
        // A registry replacement may keep the same name with different grammar resources.
        if self.generation != LanguageRegistry::singleton().generation()
            || !Arc::ptr_eq(&self.query, &data.query)
        {
            self.edit(None);
            return None;
        }
        let mut captures = Vec::new();
        if let Some((old, saved)) = old.zip(self.captures.as_ref()) {
            let mut structural = old.changed_ranges(tree).peekable();
            // Only these two pinned patterns depend solely on the presence
            // of a macro token tree. An error-free, structure-preserving edit
            // cannot create one in a document already proved free of them.
            if saved.is_empty()
                && self.edits.len() == 1
                && !old.root_node().has_error()
                && !tree.root_node().has_error()
                && structural.peek().is_none()
            {
                self.edits.clear();
                #[cfg(test)]
                {
                    self.empty_hits += 1;
                }
                return self.captures.as_deref();
            }
            let structural = structural.map(|r| r.start_byte..r.end_byte).collect();
            let dirty = affected_ranges(old, tree, structural, &self.edits, text.len());
            captures.extend(saved.iter().copied().filter_map(|mut cap| {
                for edit in &self.edits {
                    edit.edit_range(&mut cap.scope);
                    edit.edit_range(&mut cap.content);
                }
                (!bytes(cap.scope).is_empty()
                    && !dirty.iter().any(|r| intersects(bytes(cap.scope), r)))
                .then_some(cap)
            }));
            for scope in dirty {
                if !collect(data, tree, text, Some(scope), &mut captures) {
                    self.edit(None);
                    return None;
                }
            }
        } else {
            #[cfg(feature = "p2-counters")]
            gpui::p2_work::note_full_syntax(true);
            if !collect(data, tree, text, None, &mut captures) {
                self.edit(None);
                return None;
            }
        }
        captures.sort_unstable_by_key(|c| (c.content.start_byte, c.content.end_byte));
        captures.dedup();
        self.captures = Some(captures.into());
        self.edits.clear();
        self.captures.as_deref()
    }
}

impl Capture {
    pub(super) fn range(&self) -> NodeRange {
        self.content
    }
}

#[cfg(all(test, feature = "tree-sitter-rust"))]
mod tests {
    use super::*;
    use tree_sitter::{Parser, Point};

    fn point(s: &str, byte: usize) -> Point {
        let prefix = &s[..byte];
        Point::new(
            prefix.bytes().filter(|b| *b == b'\n').count(),
            prefix.rsplit('\n').next().unwrap().len(),
        )
    }

    #[test]
    fn px3_scoped_captures_and_deferred_layers_match_the_full_query() {
        let highlighter = SyntaxHighlighter::new("rust");
        let mut index = highlighter
            .scoped_rust
            .clone()
            .expect("the pinned Rust query");
        let mut source = format!(
            "fn f() {{\n{}\n}}",
            " println!(\"value\");\n".repeat(MAX_NON_COMBINED_INJECTION_PARSES + 2)
        );
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .unwrap();
        let mut old = None;
        for (from, to) in [
            ("", ""),
            ("println!", "print"),
            ("print(", "println!("),
            ("value", "תוכן"),
        ] {
            if !from.is_empty() {
                let start = source.find(from).unwrap();
                let old_end = start + from.len();
                let next = source.replacen(from, to, 1);
                let new_end = start + to.len();
                let edit = InputEdit {
                    start_byte: start,
                    old_end_byte: old_end,
                    new_end_byte: new_end,
                    start_position: point(&source, start),
                    old_end_position: point(&source, old_end),
                    new_end_position: point(&next, new_end),
                };
                if let Some(tree) = old.as_mut() {
                    Tree::edit(tree, &edit);
                }
                index.edit(Some(edit));
                source = next;
            }
            let tree = parser.parse(&source, old.as_ref()).unwrap();
            let text = Rope::from(source.as_str());
            let data = highlighter.injection_parse_data().unwrap();
            let indexed = index.update(&data, old.as_ref(), &tree, &text).unwrap();
            let mut full = Vec::new();
            assert!(collect(&data, &tree, &text, None, &mut full));
            full.sort_unstable_by_key(|c| (c.content.start_byte, c.content.end_byte));
            full.dedup();
            assert_eq!(indexed, full);
            let scanned =
                SyntaxHighlighter::compute_injection_layers(data, &tree, &text, None, None)
                    .unwrap();
            let scoped = SyntaxHighlighter::compute_layers(
                highlighter.injection_parse_data().unwrap(),
                &tree,
                &text,
                None,
                None,
                Some(indexed),
            )
            .unwrap();
            let ranges = |out: ComputedInjections| {
                (
                    out.layers
                        .into_iter()
                        .map(|l| l.byte_range)
                        .collect::<Vec<_>>(),
                    out.deferred
                        .into_iter()
                        .map(|l| l.byte_range)
                        .collect::<Vec<_>>(),
                )
            };
            assert!(!scanned.deferred.is_empty());
            assert_eq!(ranges(scoped), ranges(scanned));
            old = Some(tree);
        }
    }
}

#[cfg(all(test, feature = "tree-sitter-rust"))]
mod eligibility_tests {
    use super::*;

    #[test]
    fn explicit_rust_opt_in_constructs_an_index_for_the_pinned_query_only() {
        let registry = LanguageRegistry::singleton();
        let config = registry.language("rust").unwrap();
        let grammar = tree_sitter_rust::LANGUAGE.into();
        let query = Arc::new(Query::new(&grammar, &config.injections).unwrap());
        let index = |config: &_, enabled| {
            Index::new_if_enabled(
                config,
                &grammar,
                registry.generation(),
                Some(&query),
                enabled,
            )
        };

        assert!(index(&config, false).is_none());
        assert!(index(&config, true).is_some());
        let mut changed = config;
        changed.injections = "; different query".into();
        assert!(index(&changed, true).is_none());
    }

    #[test]
    fn px3_other_grammars_and_a_changed_rust_query_use_kit() {
        let json = SyntaxHighlighter::new("json");
        assert!(json.scoped_rust.is_none());
        let mut config = LanguageRegistry::singleton().language("rust").unwrap();
        let rust: tree_sitter::Language = tree_sitter_rust::LANGUAGE.into();
        config.injections = "; different query".into();
        assert!(
            Index::new(
                &config,
                &rust,
                LanguageRegistry::singleton().generation(),
                None
            )
            .is_none()
        );
    }
}

#[cfg(all(test, feature = "tree-sitter-rust"))]
mod empty_proof_tests {
    use super::*;

    #[test]
    fn px3_only_reuses_a_proven_empty_result_after_a_nonstructural_edit() {
        let h = SyntaxHighlighter::new("rust");
        let mut index = h.scoped_rust.clone().unwrap();
        let data = h.injection_parse_data().unwrap();
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .unwrap();
        let a = "fn f() { a(); }";
        let b = "fn f() { b(); }";
        let c = "fn f() { b!(); }";
        let mut tree = parser.parse(a, None).unwrap();
        assert!(
            index
                .update(&data, None, &tree, &Rope::from(a))
                .unwrap()
                .is_empty()
        );
        let initial = index.captures.clone().unwrap();
        for (text, start, old_end, new_end, empty) in [(b, 9, 10, 10, true), (c, 10, 10, 11, false)]
        {
            let edit = InputEdit {
                start_byte: start,
                old_end_byte: old_end,
                new_end_byte: new_end,
                start_position: tree_sitter::Point::new(0, start),
                old_end_position: tree_sitter::Point::new(0, old_end),
                new_end_position: tree_sitter::Point::new(0, new_end),
            };
            index.edit(Some(edit));
            tree.edit(&edit);
            let next = parser.parse(text, Some(&tree)).unwrap();
            assert_eq!(
                index
                    .update(&data, Some(&tree), &next, &Rope::from(text))
                    .unwrap()
                    .is_empty(),
                empty
            );
            assert_eq!(
                Arc::ptr_eq(&initial, index.captures.as_ref().unwrap()),
                empty
            );
            tree = next;
        }
        index.edit(None);
        assert!(index.captures.is_none());
    }
}
