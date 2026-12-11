"""Install the frozen observer scopes in a disposable copy of the pinned sources."""
from pathlib import Path

HERE = Path(__file__).resolve().parent

def cache_observations(arm, scratch, own, rep):
    g = 'crates/rustui-gpui-fast/src/'
    f = 'crates/rustui-gpui-base/src/input/base/prepaint_reuse.rs'
    rep(f, 'let _rp=gpui::rp_probe::begin(row,||text.to_string());', '')
    reason = 'if gpui::rp_probe::reasons(){\n   if let Some((old,indices))=self.old {\n     let exact_text=text.to_string();\n     let row_text=indices.binary_search(&row).ok().and_then(|i|old.lines.get(i)).map(|r| &r.text);\n     let texts:Vec<_>=old.lines.iter().filter(|r|r.text==exact_text).collect();\n     let styled=texts.iter().filter(|r|runs_match(runs.clone(),&r.runs)).count();\n     let wrapped=texts.iter().filter(|r|r.indent==indent && &r.wraps==wraps ROWS_CHECK).count();\n     println!("WHY {row} {:?} same_index={row_text:?} previous_span={:?}..{:?} same_text={} matched_styles={styled} matched_wrap={wrapped} hit={}",exact_text,indices.first(),indices.last(),texts.len(),prior.is_some());\n   } else {println!("WHY {row} no previous row set with compatible settings");}\n }\n '
    reason = reason.replace('ROWS_CHECK', '' if arm == 'tag' else '&& r.shaped_rows==shaped_rows')
    rep(f, 'drop(lookup);if let Some(row) = prior {', reason + 'drop(lookup);if let Some(row) = prior {')
    f = 'crates/rustui-gpui-base/src/input/base/element.rs'
    x = 'for (index, &row) in layout.visible_buffer_lines.iter().enumerate() {'
    rep(f, x, x + 'let _rp=gpui::rp_probe::begin(row,||state.text.slice_line(row).to_string());let _parent=gpui::rp_probe::scope(14);')
    f = g + 'text_system/line_layout.rs'
    x = 'let mut layout = crate::fast::text::shape_line'
    code = 'if crate::rp_probe::reasons() && crate::rp_probe::on(){\n let n1=current_frame.lines.keys().filter(|k|k.text==text).count();\n let n2=previous_frame.lines.keys().filter(|k|k.text==text).count();\n println!("EXACT {:?} same_text_current={n1} same_text_previous={n2} font_gen={} cached_gen={} size={font_size:?} font_runs={runs:?} force_width={force_width:?}",text,self.font_generation.load(Ordering::Acquire),self.cached_font_generation.load(Ordering::Acquire));\n }\n '
    rep(f, x, code + x)
    f = g + 'fast/text.rs'
    x = 'crate::rp_probe::counter(10,1);'
    code = 'if crate::rp_probe::reasons() && crate::rp_probe::on(){\n let cache=self.recent.lock();\n let n1=cache.current.values().flatten().filter(|s|s.text.as_ref()==text).count();\n let n2=cache.old.values().flatten().filter(|s|s.text.as_ref()==text).count();\n println!("RECENT {:?} same_text_new={n1} same_text_old={n2} global_font_gen={} recent_font_gen={}",text,fonts_generation(),cache.fonts_generation);\n }'
    rep(f, x, x + code)

def native_attributes(arm, scratch, own, rep):
    f = 'crates/rustui-gpui-fast-apple/src/text_system.rs'
    q = own(f)
    s = q.read_text()
    start = s.index('fn layout_line(&mut self, text:')
    end = s.index('let typographic_bounds = line.get_typographic_bounds();', start)
    a = s[start:end]
    a = a.replace('let mut string = CFMutableAttributedString::new();', 'let mut string ={let _r=gpui::rp_probe::scope(15);gpui::rp_probe::counter(15,1);CFMutableAttributedString::new()};')
    import re
    a = re.sub('(string\\.replace_str\\([^;]+\\);)', '{let _r=gpui::rp_probe::scope(15);gpui::rp_probe::counter(16,1);\\1}', a)
    pattern = 'string\\.set_attribute\\(\\s*cf_range,\\s*kCTFontAttributeName,\\s*&(?P<call>crate::fast::text_system::SizedFonts::get\\([\\s\\S]*?\\n\\s*\\)),\\s*\\);'

    def split(m):
        return 'let native={let _r=gpui::rp_probe::scope(16);' + m['call'] + '};{let _r=gpui::rp_probe::scope(17);gpui::rp_probe::counter(17,1);string.set_attribute(cf_range,kCTFontAttributeName,&native);}'
    a, n = re.subn(pattern, split, a)
    assert n == 1, (arm, n)
    q.write_text(s[:start] + a + s[end:])

def gutter(arm, scratch, own, rep):
    gp = 'crates/rustui-gpui-fast/src/'
    f = gp + 'gpui.rs'
    q = own(f)
    s = q.read_text()
    anchor = 'pub fn window(v: bool)'
    assert s.count(anchor) == 1
    q.write_text(s.replace(anchor, 'pub fn gutter_mode()->bool {static S:std::sync::OnceLock<bool>=std::sync::OnceLock::new();*S.get_or_init(||std::env::var_os("RP_GUTTER").is_some())}\n    pub fn gutter_scope(k:usize)->Scope{if gutter_mode(){scope(k)}else{Scope(usize::MAX)}}\n    pub fn gc(k:usize,v:usize){if gutter_mode(){counter(k,v);}}\n    ' + anchor).replace('if !WINDOW.get() {', 'if !WINDOW.get() || gutter_mode() != (row > usize::MAX/2) {'))
    f = 'crates/rustui-gpui-base/src/input/base/element.rs'
    x = 'let line_no = self.line_number_renderer.shape_line_number('
    rep(f, x, 'let _g=gpui::rp_probe::begin(usize::MAX-buffer_line,||format!("gutter {}",buffer_line+1));' + x)
    f = gp + 'fast/number_shaping.rs'
    x = 'let [run] = runs else {'
    rep(f, x, 'let _num=crate::rp_probe::gutter_scope(19);' + x)
    x = 'if let Some(glyph) = font.glyphs[slot] {'
    rep(f, x, x + 'crate::rp_probe::gc(18,1);')
    x = 'let text = &CHARACTERS[slot..slot + 1];'
    rep(f, x, 'crate::rp_probe::gc(19,1);' + x)
    x = 'if let Some(kerning) = font.kerning[pair] {'
    rep(f, x, x + 'crate::rp_probe::gc(20,1);')
    x = 'let text = [CHARACTERS[left], CHARACTERS[right]];'
    rep(f, x, 'crate::rp_probe::gc(21,1);' + x)
    x = 'let shaped = platform.layout_line(text, font_size, runs);'
    rep(f, x, 'crate::rp_probe::gc(22,1);' + x)
    f = 'crates/rustui-gpui-fast-apple/src/text_system.rs'
    q = own(f)
    s = q.read_text()
    a = s.index('fn layout_line(&mut self, text:')
    b = s.index('let typographic_bounds = line.get_typographic_bounds();', a)
    chunk = s[a:b]
    if 'crate::fast::synthetic_italic::record_range(' in chunk:
        x = 'crate::fast::synthetic_italic::record_range('
        i = chunk.index(x)
        j = chunk.index(');', i) + 2
        chunk = chunk[:i] + '{let _g=gpui::rp_probe::gutter_scope(18);gpui::rp_probe::gc(23,1);' + chunk[i:j] + '}' + chunk[j:]
    else:
        x = 'let needs_italic = || {'
        assert chunk.count(x) == 1
        chunk = chunk.replace(x, x + 'let _g=gpui::rp_probe::gutter_scope(18);gpui::rp_probe::gc(23,1);')
    q.write_text(s[:a] + chunk + s[b:])

def instrument(arm, scratch):

    def own(rel):
        p = scratch / rel
        for a in reversed(p.parents):
            if a.is_relative_to(scratch) and a.is_symlink():
                src = a.resolve()
                a.unlink()
                a.mkdir()
                for c in src.iterdir():
                    (a / c.name).symlink_to(c, target_is_directory=c.is_dir())
        if p.is_symlink():
            b = p.read_bytes()
            p.unlink()
            p.write_bytes(b)
        assert p.resolve().is_relative_to(scratch)
        return p

    def rep(path, src, dst, count=1):
        f = own(path)
        s = f.read_text()
        assert s.count(src) >= count, (path, src, s.count(src))
        f.write_text(s.replace(src, dst, count))
    gp = 'crates/rustui-gpui-fast/src/'

    def after(path, signature, code):
        f = own(path)
        s = f.read_text()
        i = s.index(signature)
        i = s.index('{', i) + 1
        f.write_text(s[:i] + code + s[i:])

    def app(path, code):
        f = own(path)
        f.write_text(f.read_text() + code)
    app(gp + 'gpui.rs', (HERE / 'observer.rs').read_text())
    app('apps/rustui-lab/benches/headless.rs', (HERE / 'allocator.rs').read_text())
    f = 'apps/rustui-lab/src/g0/headless_warm.rs'
    rep(f, '    let start = Mark::take();', '    gpui::rp_probe::window(true);let start = Mark::take();')
    rep(f, 'frame = Some(Mark::take());', 'frame = Some(Mark::take());gpui::rp_probe::window(false);')
    f = 'apps/rustui-lab/src/g0/headless_edits.rs'
    x = '        let mut expected = edit.before.clone();'
    rep(f, x, '        if !matches!(edit.name,"block-close"|"string-close"|"newline-middle"){continue;}\n' + x)
    x = 'let sample = measure_key(&mut fixture, index, edit.key);'
    rep(f, x, 'println!("CASE {} {index}",edit.name);' + x)
    f = 'crates/rustui-gpui-base/src/input/base/prepaint_reuse.rs'
    after(f, "pub(super) fn line<'r>(", 'let _rp=gpui::rp_probe::begin(row,||text.to_string());\nif self.old.is_none(){gpui::rp_probe::counter(0,1);}\nlet lookup=gpui::rp_probe::scope(1);\n')
    x = 'let matches = |cached: &&Rc<CachedLine>| {'
    rep(f, x, x + 'gpui::rp_probe::counter(1,1);')
    x = 'if let Some(row) = prior {'
    rep(f, x, 'drop(lookup);' + x + 'gpui::rp_probe::counter(2,1);')
    x = 'let text: String = text.into();'
    rep(f, x, 'let cp=gpui::rp_probe::scope(2);gpui::rp_probe::counter(3,text.len());' + x)
    x = 'let layout = shape(&text, &runs);'
    rep(f, x, 'gpui::rp_probe::counter(4,runs.len());drop(cp);' + x)
    x = 'let prior = self.old.and_then(|(old, indices)| {'
    rep(f, x, x + '\n if gpui::rp_probe::on(){\n  gpui::rp_probe::counter(12,usize::from(indices.binary_search(&row).is_ok()));\n  gpui::rp_probe::counter(13,usize::from(old.buffer_line_count!=self.buffer_line_count));\n }\n')
    f = 'crates/rustui-gpui-base/src/input/base/element.rs'
    row = 'fn shape_plain_line(' if arm == 'tag' else 'fn shape_editor_row('
    after(f, row, 'let _s=gpui::rp_probe::scope(3);')
    x = 'let sub_line: SharedString = '
    s = (scratch / f).read_text()
    i = s.index(row)
    i = s.index(x, i)
    e = s.index(';', i)
    code = s[i:e + 1]
    rep(f, code, 'gpui::rp_probe::counter(5,' + ('line_text[range.clone()].len()' if 'range' in code else 'line_text.len()') + ');' + code)
    f = gp + 'text_system.rs'
    after(f, 'pub fn shape_line(', 'let _s=crate::rp_probe::scope(4);')
    if arm == 'tag':
        after(f, '    pub fn layout_line(', 'let _s=crate::rp_probe::scope(5);')
    else:
        after(f, 'fn font_runs(&self', 'let _s=crate::rp_probe::scope(5);')
    f = gp + 'text_system/line_layout.rs'
    after(f, '    pub fn layout_line<Text>(', 'let _s=crate::rp_probe::scope(6);')
    x = 'if let Some(layout) = state.current_frame.lines.get(key) {'
    rep(f, x, x + 'crate::rp_probe::counter(6,1);')
    x = 'if let Some((key, layout)) = previous_frame.lines.remove_entry(key) {'
    rep(f, x, x + 'crate::rp_probe::counter(7,1);')
    x = 'let mut layout = crate::fast::text::shape_line'
    rep(f, x, 'crate::rp_probe::counter(8,1);' + x)
    f = gp + 'fast/text.rs'
    x = 'let hash = RecentShapes::hash(text, font_size, runs);'
    rep(f, x, 'let _s=crate::rp_probe::scope(7);' + x)
    x = 'if let Some(layout) = self.recent.lock().get(hash, text, font_size, runs) {'
    rep(f, x, x + 'crate::rp_probe::counter(9,1);')
    x = 'let layout = self.shape_line_uncached'
    rep(f, x, 'crate::rp_probe::counter(10,1);' + x)
    x = 'fn copy_layout('
    after(f, x, 'let _s=crate::rp_probe::scope(8);crate::rp_probe::counter(11,layout.runs.iter().map(|r|r.glyphs.len()).sum());')
    f = 'crates/rustui-gpui-fast-apple/src/text_system.rs'
    after(f, 'fn layout_line(&mut self, text: &str', 'let _s=gpui::rp_probe::scope(9);')
    x = 'let mut string = CFMutableAttributedString::new();'
    rep(f, x, 'let attrib=gpui::rp_probe::scope(10);' + x)
    x = 'let line = CTLine::new_with_attributed_string(string.as_concrete_TypeRef());'
    rep(f, x, 'drop(attrib);let ct=gpui::rp_probe::scope(11);' + x + 'drop(ct);')
    x = 'let attributes = run.attributes().unwrap();'
    rep(f, x, 'let attrs=gpui::rp_probe::scope(12);' + x)
    x = 'let glyphs = match runs.last_mut()'
    rep(f, x, 'drop(attrs);let _copy=gpui::rp_probe::scope(13);gpui::rp_probe::counter(14,run.glyph_count() as usize);' + x)
    cache_observations(arm, scratch, own, rep)
    native_attributes(arm, scratch, own, rep)
    if arm in ('after', 'gutter'):
        gutter(arm, scratch, own, rep)
