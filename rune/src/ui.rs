//! How tPad looks. Every colour comes from the theme, every size from the constants here.
use crate::{app::*, icons as ic, lang, store::{self, Mode}, textops as t, themes::Theme};
use rune::{Color, Cx, El, Family, Icon, PointerPress, ScrollSpec, Spring, TextEdit, TextHighlight, TextStyle, Transition, Tx, col, el, row, text};
use rune_kit::diff::{DiffMode, DiffView};
use rune_kit::{SplitPane, Dialog, DialogMetrics, CodeEditor, IconButton, IconButtonVariant, Kit, Menu, MenuEntry, MenuItem, PaletteSeed, Placement, SegmentedControl, Switch, TextInput, syntax::{Syntax, SyntaxTheme}};

pub const BAR: f32 = 48.0;
/// The frame showing around the page.
const FRAME: f32 = 8.0;
/// How far find and history float inside the page.
const FLOAT: f32 = 12.0;
const TAB_MAX: f32 = 184.0;
/// Corner radius of the page card.
const PAGE: f32 = 10.0;
const TAB_MIN: f32 = 124.0;
const SHELF: f32 = 232.0;
const QUICK: Spring = Spring::new(0.16, 0.0);

pub struct Look { bg: Color, panel: Color, raised: Color, hover: Color, line: Color, text: Color, muted: Color, faint: Color, accent: Color, sel: Color, k: Kit, syn: SyntaxTheme }
fn c(h: &str) -> Color { Color::srgb(u32::from_str_radix(&h[1..], 16).unwrap_or(0)) }
fn rgb(c: Color) -> [u8; 3] { crate::themes::hex(&c.hex()[..7]).unwrap_or_default() }
pub fn look(th: &Theme) -> Look {
    let (bg, panel, raised, hover, line) = (c(&th.bg), c(&th.panel), c(&th.raised), c(&th.hover), c(&th.line));
    let (tx, muted, faint, accent) = (c(&th.text), c(&th.muted), c(&th.faint), c(&th.accent));
    let mut k = Kit::from_palette(PaletteSeed { bg, fg: tx, accent });
    k.c.layer_01 = raised;
    k.c.layer_02 = raised;
    (k.c.text_base, k.c.text_muted, k.c.text_faint) = (tx, muted, faint);
    (k.c.icon_base, k.c.icon_muted, k.c.icon_faint) = (tx, muted, faint);
    (k.c.border_base, k.c.border_muted, k.c.border_focus) = (line, line, accent);
    (k.c.hover, k.c.bg_accent, k.c.text_accent, k.c.icon_accent, k.c.text_contrast) = (hover, accent, accent, accent, c(&th.on_accent));
    let (key, st, num, com, head) = (c(&th.key), c(&th.str), c(&th.num), c(&th.com), c(&th.head));
    let syn = [(Syntax::Keyword, key), (Syntax::String, st), (Syntax::Regex, st), (Syntax::Number, num), (Syntax::Type, num), (Syntax::Comment, com), (Syntax::Punctuation, muted), (Syntax::Operator, muted),
        (Syntax::Property, head), (Syntax::Attribute, head), (Syntax::Function, head), (Syntax::Heading, head), (Syntax::Link, accent), (Syntax::Parameter, tx), (Syntax::Variable, tx)]
        .into_iter().fold(SyntaxTheme::from_kit(&k), |s, (i, c)| s.with(i, c)).with_weight(Syntax::Heading, 700.0);
    k.metrics.dialog = Some(DialogMetrics { radius: 12.0, border_width: 1.0, ..DialogMetrics::kit(&k) });
    Look { bg, panel, raised, hover, line, text: tx, muted, faint, accent, sel: c(&th.sel), k, syn }
}
impl Look {
    fn label(&self, s: impl Into<String>) -> El { text(s.into()).font(self.k.ty.small).color(self.text).truncate() }
    fn note(&self, s: impl Into<String>) -> El { text(s.into()).font(self.k.ty.small).color(self.muted) }
    /// An icon button. `help` names the action, `keys` is its shortcut.
    fn icon(&self, i: &'static Icon, help: &str, keys: &str, on: bool, f: impl Fn(&mut App, &mut Tx) + 'static) -> El {
        let tip = if keys.is_empty() { help.to_string() } else { format!("{help} ({keys})") };
        IconButton::new(i).variant(IconButtonVariant::GhostMuted).label(help).side(28.0).pressed(on).on_press(f).build(&self.k).help(tip).press_scale(0.94)
    }
}

pub fn view(s: &App, cx: &mut Cx<App>) -> El {
    let l = look(&s.shown(cx.system_dark(), rgb(cx.accent())));
    let mut layer = vec![];
    // The page is a rounded card on the window's frame, which carries the tabs, the shelf and the status bar.
    let mut body = col().key("card-page").grow(1.0).h_full().min_w(0.0).radius(PAGE).fill(l.bg).border(1.0, l.line);
    if let Some(g) = &s.goto { body = body.child(goto_bar(s, g, &l)); }
    let wide = cx.window_width() - if s.set.shelf { SHELF } else { 0.0 } >= 560.0;
    body = body.child(match s.panes().filter(|_| wide) {
        _ if s.compare.is_some() => comparison(s, &l),
        Some((a, b)) => SplitPane::horizontal(s.set.split, pane(s, a, &l), pane(s, b, &l)).key("split").min_sizes(200.0, 200.0).divider_color(l.line).hover_color(l.accent).active_color(l.accent).label("Resize the two notes").tab_stop(true)
            .on_change_tx(|s: &mut App, r, tx| { s.set.split = r; s.mark_settings(tx) }).on_double_press_tx(|s: &mut App, tx| { s.set.split = 0.5; s.mark_settings(tx) }).build(&l.k).grow(1.0).min_h(0.0),
        None => editor(s, s.cur(), &l),
    });
    if let Some(n) = &s.notice { body = body.child(notice(n, &l)); }
    let main = row().grow(1.0).w_full().min_h(0.0).child(shelf(s, &l)).child(row().grow(1.0).h_full().min_w(0.0).pl(if s.set.shelf { 0.0 } else { FRAME }).pr(FRAME).child(body));
    let mut root = col().key("root").w_full().h_full().fill(l.panel).child(title_bar(s, cx, &l)).child(main).child(status(s, &l, &mut layer))
        .on_drop_files(|s: &mut App, p, tx| for p in p { s.open_path(p, tx) });
    match s.panel { Some(Panel::History) => root = root.child(panel(s, cx, &l)), Some(Panel::Settings) => settings(s, cx, &l, &mut layer), Some(Panel::Keys) => shortcuts(cx, &l, &mut layer), Some(Panel::About) => about(cx, &l, &mut layer), None => {} }
    if s.find.open { root = root.child(find_box(s, cx, &l)); }
    if let Some(m) = &s.menu { menu(s, m, &l, &mut layer); }
    root.children(layer)
}

// Title bar, tabs and shelf
fn title_bar(s: &App, cx: &mut Cx<App>, l: &Look) -> El {
    let edge = cx.chrome_insets();
    cx.caption_color(l.text);
    let n = s.live().count().max(1) as f32;
    // Every tab is exactly this wide: they shrink together, then the row scrolls.
    let room = cx.window_width() - edge.leading - edge.trailing - 4.0 * 32.0 - 56.0;
    let w = (room / n).floor().clamp(TAB_MIN, TAB_MAX);
    let mut bar = row().key("bar").w_full().h(BAR).pl(edge.leading.max(FRAME)).pr(edge.trailing).gap(4.0).center_y().fill(l.panel).window_drag();
    bar = bar.child(if s.set.shelf { l.icon(&ic::TABS, "Show tabs", "Ctrl+Shift+E", false, flip) } else { l.icon(&ic::SHELF, "Show shelf", "Ctrl+Shift+E", false, flip) }.key("view"));
    if s.set.shelf {
        bar = bar.child(row().key("name").grow(1.0).min_w(0.0).h_full().px(8.0).center_y().window_drag().child(l.label(s.cur().title())).transition(Transition::opacity()));
    } else {
        let strip = s.notes.iter().fold(row().key("tabs").scroll_edge_fade(20.0).scroll_x().scroll_x_wheel(true).shrink().min_w(0.0).center_y().role("tablist").transition(Transition::opacity()), |r, n| r.child(tab(s, n, w, l)));
        bar = bar.child(strip).child(l.icon(&ic::PLUS, "New note", "Ctrl+T", false, |s, tx| { s.new_note("", tx); }).key("new")).child(el().key("drag").grow(1.0).h_full().window_drag());
    }
    bar.child(l.icon(&ic::HISTORY, "History", "Ctrl+Shift+F", s.panel == Some(Panel::History), |s, tx| s.toggle_panel(Panel::History, tx)).key("history"))
        .child(l.icon(&ic::SETTINGS, "Themes and settings", "Ctrl+,", s.panel == Some(Panel::Settings), |s, tx| s.toggle_panel(Panel::Settings, tx)).key("settings"))
}
fn flip(s: &mut App, tx: &mut Tx) { s.set.shelf ^= true; s.mark_settings(tx); s.focus_editor(tx); }

fn name(s: &App, n: &Note, l: &Look, active: bool) -> El {
    if let Some((id, e)) = &s.rename && *id == n.meta.id {
        return TextInput::new(e).label("Note name").on_edit(|s: &mut App| match &mut s.rename { Some((_, e)) => e, None => &mut s.query })
            .on_submit(|s: &mut App, tx| s.rename_end(true, tx)).build(&l.k).key("rename").grow(1.0).min_w(0.0);
    }
    l.label(n.title()).color(if active { l.text } else { l.muted }).grow(1.0).min_w(0.0)
}
fn marks(n: &Note, l: &Look) -> Option<El> {
    let (i, what) = if n.temp { (&ic::GHOST, "Not remembered") } else if n.meta.pinned { (&ic::PIN, "Pinned") } else { return None };
    Some(rune::icon(i, 14.0).color(l.accent).help(what))
}
/// The unsaved dot: a file with edits Ctrl+S hasn't written, or a note the next autosave hasn't reached.
fn unsaved(s: &App, n: &Note, l: &Look) -> Option<El> {
    let what = if n.meta.dirty { "Unsaved changes. Ctrl+S saves the file." } else if s.saving(n.meta.id) { "Saving" } else { return None };
    Some(el().key("unsaved").size(7.0, 7.0).radius(4.0).fill(l.accent).role("status").label(what).help(what))
}
fn closer(id: u64, l: &Look) -> El {
    IconButton::new(&ic::CLOSE).variant(IconButtonVariant::GhostMuted).label("Close").side(22.0).on_press(move |s: &mut App, tx: &mut Tx| s.close(id, tx)).build(&l.k).key(format!("x-{id}")).help("Close (Ctrl+W)")
}
fn tab(s: &App, n: &Note, w: f32, l: &Look) -> El {
    let (id, active) = (n.meta.id, n.meta.id == s.active && n.dying.is_none());
    let mut face = row().w(w - 6.0).h(34.0).pl(12.0).pr(5.0).gap(6.0).center_y().radius(7.0).fill(if active { l.raised } else { l.panel });
    if active { face = face.border(1.0, l.line); } else { face = face.hover_fill(l.hover); }
    if let Some(m) = marks(n, l) { face = face.child(m); }
    face = face.child(name(s, n, l, active));
    if let Some(d) = unsaved(s, n, l) { face = face.child(d); }
    if !n.meta.pinned { face = face.child(closer(id, l).opacity(if active || s.over == Some(id) { 1.0 } else { 0.55 }).motion(QUICK)); }
    let gone = n.born.is_some() || n.dying.is_some();
    row().key(format!("tab-{id}")).animated_width(if gone { 0.0 } else { w }, QUICK).h(BAR).center_y().clip_x().opacity(if gone { 0.0 } else { 1.0 }).motion(QUICK)
        .role("tab").label(n.title()).focusable(true).on_key(|s: &mut App, e, tx| s.tab_key(e, tx)).on_press(move |s: &mut App, tx: &mut Tx| s.select(id, tx)).on_double_press(move |s: &mut App, tx: &mut Tx| s.rename_start(id, tx))
        .on_middle_press(move |s: &mut App, tx: &mut Tx| s.close(id, tx)).on_secondary_press(move |s: &mut App, p: PointerPress, _| s.open_menu((p.x, p.y), MenuKind::Tab(id)))
        .on_hover_change(move |s: &mut App, on, _| if on { s.over = Some(id) } else if s.over == Some(id) { s.over = None })
        .child(face).child(el().key("sep").w(1.0).h(16.0).ml(2.5).radius(0.5).fill(l.muted.alpha(0.45)).opacity(if separated(s, id) { 1.0 } else { 0.0 }).motion(QUICK))
}
/// A line after this tab, as in a browser. None beside the active tab or the one under the pointer: their own shape separates them.
pub fn separated(s: &App, id: u64) -> bool {
    let row: Vec<u64> = s.live().map(|n| n.meta.id).collect();
    row.iter().position(|x| *x == id).is_some_and(|i| [Some(&id), row.get(i + 1)].into_iter().flatten().all(|x| *x != s.active && Some(*x) != s.over))
}
fn shelf(s: &App, l: &Look) -> El {
    let on = s.set.shelf;
    let mut list = col().key("shelf-list").grow(1.0).min_h(0.0).w_full().px(8.0).pb(8.0).scroll(ScrollSpec::default()).scroll_edge_fade(18.0);
    if on {
        for n in &s.notes {
            let (id, active) = (n.meta.id, n.meta.id == s.active && n.dying.is_none());
            let gone = n.born.is_some() || n.dying.is_some();
            let mut r = row().w_full().h(32.0).pl(10.0).pr(5.0).gap(6.0).center_y().radius(7.0);
            r = if active { r.fill(l.raised).border(1.0, l.line) } else { r.hover_fill(l.hover) };
            if let Some(m) = marks(n, l) { r = r.child(m); }
            r = r.child(name(s, n, l, active));
            if let Some(d) = unsaved(s, n, l) { r = r.child(d); }
            if !n.meta.pinned { r = r.child(closer(id, l)); }
            list = list.child(col().key(format!("row-{id}")).w_full().animated_height(if gone { 0.0 } else { 34.0 }, QUICK).clip_y().opacity(if gone { 0.0 } else { 1.0 }).motion(QUICK)
                .role("tab").label(n.title()).focusable(true).on_key(|s: &mut App, e, tx| s.tab_key(e, tx)).on_press(move |s: &mut App, tx: &mut Tx| s.select(id, tx)).on_double_press(move |s: &mut App, tx: &mut Tx| s.rename_start(id, tx))
                .on_middle_press(move |s: &mut App, tx: &mut Tx| s.close(id, tx)).on_secondary_press(move |s: &mut App, p: PointerPress, _| s.open_menu((p.x, p.y), MenuKind::Tab(id))).child(r));
        }
        let mut old: Vec<_> = s.closed.iter().collect();
        old.sort_by_key(|m| std::cmp::Reverse((m.closed, m.id)));
        if !old.is_empty() { list = list.child(l.note("Recently closed").key("old").pl(10.0).pt(14.0).pb(6.0)); }
        for m in old.into_iter().take(30) {
            let id = m.id;
            let t = m.label();
            list = list.child(row().key(format!("old-{id}")).w_full().h(30.0).px(10.0).center_y().radius(7.0).hover_fill(l.hover).role("button").label(format!("Reopen {t}"))
                .on_press(move |s: &mut App, tx: &mut Tx| s.reopen(Some(id), tx)).child(l.label(t).color(l.faint)));
        }
    }
    let head = row().w_full().h(40.0).pl(18.0).pr(8.0).center_y().child(l.note("Notes").grow(1.0)).child(l.icon(&ic::PLUS, "New note", "Ctrl+T", false, |s, tx| { s.new_note("", tx); }).key("shelf-new"));
    row().key("shelf").animated_width(if on { SHELF } else { 0.0 }, QUICK).h_full().clip_x().fill(l.panel).child(col().w(SHELF).h_full().child(head).child(list))
}

// Editor, find, notices and status
/// One side of a split window: a name strip, brighter for the pane you're typing in, over its editor.
fn pane(s: &App, id: u64, l: &Look) -> El {
    let Some(n) = s.ix(id).map(|i| &s.notes[i]) else { return el() };
    let on = id == s.active;
    let mut head = row().w_full().h(34.0).pl(20.0).pr(6.0).gap(6.0).center_y().border_sides([0.0, 0.0, 1.0, 0.0], l.line)
        .child(l.label(n.title()).color(if on { l.text } else { l.muted }).grow(1.0).min_w(0.0));
    if let Some(d) = unsaved(s, n, l) { head = head.child(d); }
    if on { head = head.child(l.icon(&ic::DIFF, "Compare the two notes", "F8", false, |s, tx| s.compare_key(tx)).key("cmp")); }
    head = head.child(l.icon(&ic::CLOSE, "Close this pane", "Ctrl+\\", false, move |s, tx| { if s.active == id && let Some(b) = s.set.beside { s.select(b, tx) } s.set.beside = None; s.mark_settings(tx); s.focus_editor(tx) }).key("unsplit"));
    col().key(format!("pane-{id}")).w_full().h_full().min_w(0.0).child(head).child(editor(s, n, l)).on_focus_within_change(move |s: &mut App, inside, tx| if inside { s.front(id, tx) })
}
/// Two texts side by side, lines matched up, with the changed words marked.
fn comparison(s: &App, l: &Look) -> El {
    let Some((old, new)) = &s.compare else { return el() };
    let (add, del) = s.diff.files().iter().fold((0, 0), |(a, d), f| (a + f.additions(), d + f.deletions()));
    let split = s.diff.mode() == DiffMode::Split;
    let bar = row().key("diff-bar").w_full().h(44.0).pl(20.0).pr(8.0).gap(8.0).center_y().border_sides([0.0, 0.0, 1.0, 0.0], l.line)
        .child(l.label(format!("{old} \u{2192} {new}")).min_w(0.0)).child(l.note(format!("+{add} \u{2212}{del}"))).child(el().grow(1.0))
        .child(SegmentedControl::new(&["Side by side", "In one column"], Some(!split as usize)).key("diff-mode").label("Layout").on_pick(|s: &mut App, i, _: &mut Tx| { s.column = i == 1; s.diff.set_mode(if i == 0 { DiffMode::Split } else { DiffMode::Unified }) }).build(&l.k))
        .child(l.icon(&ic::UP, "Previous change", "Shift+F7", false, |s, tx| { s.diff.next_hunk(false, tx); }).key("d-up")).child(l.icon(&ic::DOWN, "Next change", "F7", false, |s, tx| { s.diff.next_hunk(true, tx); }).key("d-down"))
        .child(l.icon(&ic::COPY, "Copy as a patch", "", false, |s, tx| if let Some(f) = s.diff.files().first() { tx.copy(f.patch()); s.say("Patch copied", Some(tx)) }).key("d-copy"))
        .child(l.icon(&ic::CLOSE, "Close", "Esc", false, |s, tx| { s.compare = None; s.focus_editor(tx) }).key("d-close"));
    let view = DiffView::new(|s: &App| &s.diff, |s: &mut App| &mut s.diff).key("diff").sticky_headers(false).header_height(1.0).syntax_theme(l.syn).file_header(|_: &App, _, _| el()).focusable(true).build(s, &l.k);
    col().key("compare").grow(1.0).w_full().min_h(0.0).transition(Transition::opacity()).child(bar).child(col().grow(1.0).w_full().min_h(0.0).px(1.0).pb(PAGE).child(view.grow(1.0).w_full().min_h(0.0)))
}
fn editor(s: &App, n: &Note, l: &Look) -> El {
    let id = n.meta.id;
    // The line numbers sit on the page, not in a box of their own.
    let mut k = l.k.clone();
    (k.c.layer_01, k.c.border_muted) = (l.bg, l.bg);
    let size = s.set.font_size * s.set.zoom;
    let style = TextStyle { family: Family::intern(&format!("\"{}\", Cascadia Mono, Consolas", s.set.font)), size, line_height: (size * 1.6).round(), ..l.k.ty.mono };
    let here = s.hit_at();
    let marks = if s.find.open && id == s.active { s.find.hits.iter().enumerate().take(2000).map(|(i, r)| TextHighlight::new(r.clone(), if Some(i) == here { l.accent.alpha(0.45) } else { l.accent.alpha(0.2) })).collect() } else { vec![] };
    let e = CodeEditor::new(&n.doc).key(format!("ed-{}", n.meta.id)).label(n.title()).language_opt(lang::highlighter(n.lang()).map(String::from)).syntax_theme(l.syn)
        .on_edit(move |s: &mut App| s.doc(id)).on_change(move |s: &mut App, tx| { s.front(id, tx); s.changed(tx) }).on_key(move |s: &mut App, e, tx| { s.front(id, tx); s.editor_key(e, tx) })
        .on_input_paste(|s: &mut App, c, _| { s.guess(c.text()); false })
        .plain().style(style).padding(20.0, 14.0).line_numbers(s.set.numbers).wrap(s.set.wrap).tab_width(4).auto_indent(true).highlight_active_line(s.set.numbers).highlight_matching_brackets(!n.prose())
        .caret_color(l.accent).selection_color(l.sel).spellcheck(s.set.spell && n.prose()).text_highlights(marks).scroll_bar(true)
        .placeholder("Type or paste anything. It's saved as you go.")
        .without_field_menu().on_secondary_press(move |s: &mut App, p, tx| { s.front(id, tx); s.open_menu((p.x, p.y), MenuKind::Editor) }).build(&k);
    let e = tune(e, s.unspelled.get(&id).map_or(&[], |u| &u.1), s.set.wrap && !s.set.numbers);
    col().key("paper").grow(1.0).w_full().min_h(0.0).py(4.0).px(1.0).child(e.grow(1.0).w_full().min_h(0.0))
        .on_wheel(|s: &mut App, e, tx| { if !e.mods.ctrl { return false; } s.zoom(if e.dy > 0.0 { 0.1 } else { -0.1 }, tx); true })
}
/// What the kit's editor has no setting for goes on the text field inside it: words the spelling check
/// leaves alone, and wrapping a word that is longer than the line, such as a pasted token. Not with line
/// numbers on: their column doesn't know about those extra rows and would count wrong.
fn tune(mut e: El, skip: &[std::ops::Range<usize>], wrap: bool) -> El {
    if e.cold.input.is_some() {
        if !skip.is_empty() { e = e.spellcheck_skip(skip.iter().cloned()); }
        if wrap { e = e.wrap_anywhere(); }
        return e;
    }
    for c in &mut e.children { *c = tune(std::mem::replace(c, el()), skip, wrap); }
    e
}
fn field(l: &Look, e: &TextEdit, key: &str, label: &str, f: impl for<'a> Fn(&'a mut App) -> &'a mut TextEdit + 'static, enter: impl Fn(&mut App, &mut Tx) + 'static, change: impl Fn(&mut App, &mut Tx) + 'static) -> El {
    TextInput::new(e).label(label).placeholder(label).on_edit(f).on_submit(enter).on_change(change).build(&l.k).key(key.to_string())
}
/// Find and replace: a floating dialog. The page behind it stays lit and live, so the matches can be seen.
fn find_box(s: &App, cx: &mut Cx<App>, l: &Look) -> El {
    let (f, n) = (&s.find, s.cur());
    let at = s.hit_at();
    let count = if f.q.text.is_empty() { String::new() } else if f.hits.is_empty() { "No matches".into() } else { match at { Some(i) => format!("{} of {}", i + 1, f.hits.len()), None => format!("{} found", f.hits.len()) } };
    let tabs = SegmentedControl::new(&["Find", "Replace"], Some(f.replace as usize)).key("find-mode").label("Find or replace").on_pick(|s: &mut App, i, tx: &mut Tx| { s.find.replace = i == 1; tx.focus("find-q", false) }).build(&l.k);
    let (w, h) = (cx.window_width(), cx.window_height());
    let mut b = col().key("find").pin(None, Some(BAR + FLOAT), Some(if w < 448.0 { FRAME } else { FRAME + FLOAT }), None).w(400f32.min(w - 16.0)).max_h(h - BAR - 56.0).padding(12.0).gap(10.0).radius(12.0).fill(l.raised).border(1.0, l.line).shadow(10.0, 36.0, Color::BLACK.alpha(0.3)).hit()
        .role("dialog").label("Find and replace").transition(Transition::offset(0.0, -10.0))
        .child(row().w_full().center_y().child(tabs).child(el().grow(1.0)).child(l.icon(&ic::CLOSE, "Close", "Esc", false, |s, tx| s.close_find(tx)).key("f-close")))
        .child(field(l, &f.q, "find-q", "Find in this note", |s| &mut s.find.q, |s, tx| s.find_step(false, tx), |s, _| s.refresh()).w_full());
    if f.replace { b = b.child(field(l, &f.with, "find-with", "Replace with", |s| &mut s.find.with, |s, tx| s.replace_one(tx), |_, _| {}).w_full()); }
    b = b.child(row().w_full().gap(4.0).center_y()
        .child(l.icon(&ic::CASE, "Match case", "", f.case, |s, _| { s.find.case ^= true; s.refresh() }).key("f-case")).child(l.icon(&ic::WORD, "Whole word", "", f.word, |s, _| { s.find.word ^= true; s.refresh() }).key("f-word"))
        .child(el().grow(1.0)).child(l.note(count).role("status").pr(4.0))
        .child(l.icon(&ic::UP, "Previous match", "Shift+F3", false, |s, tx| s.find_step(true, tx)).key("f-up")).child(l.icon(&ic::DOWN, "Next match", "F3", false, |s, tx| s.find_step(false, tx)).key("f-down")));
    if f.replace && !f.hits.is_empty() { b = b.child(row().key("rep").w_full().gap(8.0).child(el().grow(1.0)).child(words(l, "Replace", "rep-1", |s, tx| s.replace_one(tx))).child(words(l, "Replace all", "rep-all", |s, tx| s.replace_all(tx)))); }
    // A window of matches around the current one, each with its line.
    const SHOWN: usize = 6;
    if !f.hits.is_empty() && h > 420.0 {
        let from = at.unwrap_or(0).saturating_sub(SHOWN / 2).min(f.hits.len().saturating_sub(SHOWN));
        let mut list = col().key("found").w_full().pt(6.0).border_sides([1.0, 0.0, 0.0, 0.0], l.line);
        for (i, hit) in f.hits.iter().enumerate().skip(from).take(SHOWN) {
            let d = &n.doc;
            let line = d.line_of_byte(hit.start);
            let (text, mark) = t::snippet(&d.text, d.line_range(line), hit.clone());
            list = list.child(row().key(format!("found-{i}")).w_full().h(28.0).px(8.0).gap(10.0).center_y().radius(6.0).fill(if at == Some(i) { l.sel } else { l.raised }).hover_fill(l.hover).focusable(true).role("button").label(format!("Line {}: {text}", line + 1))
                .on_press(move |s: &mut App, tx: &mut Tx| s.show_hit(i, tx)).child(l.note(format!("{}", line + 1)).min_w(24.0)).child(l.label(text).text_highlight(TextHighlight::new(mark, l.accent.alpha(0.3))).grow(1.0).min_w(0.0)));
        }
        b = b.child(list);
    }
    b
}
fn goto_bar(s: &App, g: &TextEdit, l: &Look) -> El {
    row().key("goto").w_full().px(12.0).py(8.0).gap(8.0).center_y().border_sides([0.0, 0.0, 1.0, 0.0], l.line).transition(Transition::offset(0.0, -8.0))
        .child(field(l, g, "goto-q", "Go to line", |s| match &mut s.goto { Some(g) => g, None => &mut s.query }, |s, tx| s.goto_end(true, tx), |_, _| {}).w(160.0))
        .child(l.note(format!("of {}", s.cur().doc.line_of_byte(s.cur().doc.text.len()) + 1)).grow(1.0)).child(l.icon(&ic::CLOSE, "Close", "Esc", false, |s, tx| s.goto_end(false, tx)).key("goto-close"))
}
fn words(l: &Look, s: &str, key: &str, f: impl Fn(&mut App, &mut Tx) + 'static) -> El {
    row().key(key).h(28.0).px(10.0).center().radius(6.0).border(1.0, l.line).fill(l.raised).hover_fill(l.hover).role("button").label(s).focusable(true).on_press(f).child(l.label(s))
}
fn notice(n: &Notice, l: &Look) -> El {
    let mut r = row().key("notice").mx(8.0).my(8.0).pl(12.0).pr(6.0).py(6.0).gap(8.0).center_y().radius(8.0).fill(l.raised).border(1.0, l.line).role("status").transition(Transition::offset(0.0, 8.0))
        .child(l.note(&n.text).color(l.text).truncate().grow(1.0).min_w(0.0));
    for (i, (name, f)) in n.fixes.iter().enumerate() { let f = *f; r = r.child(words(l, name, &format!("fix-{i}"), move |s, tx| s.fix(f, tx))); }
    r.child(l.icon(&ic::CLOSE, "Dismiss", "", false, |s, _| s.notice = None).key("n-close"))
}
fn language(s: &App, l: &Look, layer: &mut Vec<El>) -> El {
    let open = s.menu.as_ref().is_some_and(|m| m.kind == MenuKind::Language);
    let face = row().key("lang").h(22.0).px(6.0).center().radius(5.0).hover_fill(l.hover).role("button").label("Language").focusable(true).child(l.note(lang::label(s.cur().lang())));
    let m = Menu::new("lang-menu").trigger(face).open(open).placement(Placement::TopEnd).min_width(180.0).label("Language").on_close_tx(|s: &mut App, tx| { s.menu = None; s.focus_editor(tx) })
        .on_toggle(|s: &mut App| if s.menu.is_some() { s.menu = None } else { s.open_menu((0.0, 0.0), MenuKind::Language) });
    languages(s).into_iter().fold(m, |m, i| m.item(i)).build(&l.k, layer)
}
fn status(s: &App, l: &Look, layer: &mut Vec<El>) -> El {
    let n = s.cur();
    let d = &n.doc;
    let (a, b) = d.range();
    let line = d.line_of_byte(b);
    let column = d.text[d.line_range(line).start..b].chars().count() + 1;
    let plural = |n: usize, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "s" });
    let count = if a == b { format!("{}, {}", plural(s.counts.words, "word"), plural(s.counts.chars, "character")) }
        else { let t = &d.text[a..b]; format!("{}, {} selected", plural(t::count_words(t), "word"), plural(t.chars().count(), "character")) };
    let mut r = row().key("status").w_full().h(28.0).px(FRAME + 12.0).gap(16.0).center_y().fill(l.panel)
        .child(l.note(format!("Ln {}, Col {column}", line + 1))).child(l.note(count).truncate().min_w(0.0)).child(el().grow(1.0))
        .child(language(s, l, layer));
    if n.meta.path.is_some() { r = r.child(l.note(n.enc.label())).child(l.note(if n.crlf { "CRLF" } else { "LF" })); }
    if s.set.zoom != 1.0 { r = r.child(l.note(format!("{:.0}%", s.set.zoom * 100.0))); }
    r
}

// Panels
fn ago(t: u64) -> String {
    let m = store::now().saturating_sub(t) / 60;
    match m { 0 => "just now".into(), 1..60 => format!("{m} min ago"), 60..1440 => format!("{} h ago", m / 60), _ => format!("{} d ago", m / 1440) }
}
fn panel(s: &App, cx: &mut Cx<App>, l: &Look) -> El {
    let (w, h) = (cx.window_width(), cx.window_height());
    let card = col().key("card").w(400f32.min(w - 16.0)).max_h(h - BAR - 56.0).radius(12.0).fill(l.raised).border(1.0, l.line).shadow(8.0, 28.0, Color::BLACK.alpha(0.28)).hit()
        .transition(Transition::offset(0.0, -6.0));
    let card = history(s, card, l);
    el().key("panel").absolute(0.0, BAR).w_full().h(h - BAR).child(el().key("away").absolute(0.0, 0.0).w_full().h_full().on_press(move |s: &mut App, tx: &mut Tx| if s.panel == Some(Panel::History) { s.toggle_panel(Panel::History, tx) })).child(card.pin(None, Some(FLOAT), Some(if w < 448.0 { FRAME } else { FRAME + FLOAT }), None))
}
fn history(s: &App, card: El, l: &Look) -> El {
    let mut list = col().key("hits").w_full().px(6.0).pb(6.0).min_h(0.0).shrink().scroll(ScrollSpec::default());
    for h in s.hits.iter().take(200) {
        let id = h.id;
        let Some((m, open)) = s.live().find(|n| n.meta.id == id).map(|n| (&n.meta, true)).or_else(|| s.closed.iter().find(|m| m.id == id).map(|m| (m, false))) else { continue };
        let name = m.label();
        let mut r = col().key(format!("hit-{id}")).w_full().px(10.0).py(7.0).gap(2.0).radius(7.0).hover_fill(l.hover).focusable(true).role("button").label(&name).on_press(move |s: &mut App, tx: &mut Tx| { s.toggle_panel(Panel::History, tx); s.reopen(Some(id), tx) })
            .child(row().w_full().gap(8.0).child(l.label(name).grow(1.0).min_w(0.0)).child(l.note(if open { "Open".into() } else { ago(m.closed.unwrap_or(m.edited)) })));
        if !h.line.is_empty() {
            let mut line = l.note(&h.line).truncate();
            if h.len > 0 { line = line.text_highlight(TextHighlight::new(h.at..h.at + h.len, l.accent.alpha(0.3))); }
            r = r.child(line);
        }
        list = list.child(r);
    }
    let card = card.child(row().w_full().padding(10.0).child(field(l, &s.query, "history-q", "Search every note", |s| &mut s.query, |s, tx| if let Some(h) = s.hits.first() { let id = h.id; s.toggle_panel(Panel::History, tx); s.reopen(Some(id), tx) }, |s, _| s.search()).grow(1.0)));
    let card = if s.hits.is_empty() { card.child(l.note(format!("Nothing matches \u{201c}{}\u{201d}", s.query.text)).px(16.0).pb(18.0)) } else { card.child(list) };
    if s.closed.is_empty() { return card; }
    let n = s.closed.len();
    card.child(row().w_full().px(10.0).py(8.0).border_sides([1.0, 0.0, 0.0, 0.0], l.line).child(words(l, &if s.clear_armed { format!("Delete {n} closed note{} for good?", if n == 1 { "" } else { "s" }) } else { "Clear history".into() }, "clear", |s, tx| s.clear_history(tx))))
}
fn settings(s: &App, cx: &mut Cx<App>, l: &Look, layer: &mut Vec<El>) {
    let group = |dark: bool| {
        let want = if dark { &s.set.dark } else { &s.set.light };
        s.themes.iter().filter(|t| t.dark() == dark).fold(row().w_full().flex_wrap().gap(6.0), |r, th| {
            let (name, on) = (th.name.clone(), &th.name == want);
            let dots = [&th.accent, &th.key, &th.str].into_iter().fold(row().gap(3.0), |r, h| r.child(el().size(7.0, 7.0).radius(4.0).fill(c(h))));
            r.child(col().key(format!("theme-{}", th.name)).w(120.0).h(52.0).padding(8.0).justify_between().radius(7.0).fill(c(&th.bg)).border(if on { 2.0 } else { 1.0 }, if on { l.accent } else { l.line }).role("radio").checked(on).focusable(true).label(&th.name).press_scale(0.97)
                .on_press(move |s: &mut App, tx: &mut Tx| s.pick_theme(name.clone(), dark, tx))
                .child(text(th.name.clone()).font(l.k.ty.small).color(c(&th.text)).truncate()).child(dots))
        })
    };
    let switch = |name: &'static str, on: bool, f: fn(&mut App)| row().w_full().h(32.0).center_y().child(l.label(name).grow(1.0)).child(Switch::new(on).label(name).hide_label().key(name).on_toggle_tx(move |s: &mut App, tx| { f(s); s.mark_settings(tx) }).build(&l.k));
    let mode = SegmentedControl::new(&["System", "Light", "Dark"], Some(s.set.mode as usize)).key("mode").label("Mode").on_pick(|s: &mut App, i, tx| { s.set.mode = [Mode::System, Mode::Light, Mode::Dark][i]; s.mark_settings(tx) }).build(&l.k);
    let (w, h, dark) = (cx.window_width(), cx.window_height(), cx.system_dark());
    let windows = rgb(cx.accent());
    let body = col().key("set").w_full().gap(10.0).child(mode)
        .child(l.note("Light theme")).child(group(false)).child(l.note("Dark theme")).child(group(true))
        .child(row().gap(8.0).child(words(l, "New theme (JSON)", "new-theme", move |s, tx| s.new_theme(dark, windows, tx))).child(words(l, "Open themes folder", "themes", |s, tx| { let d = s.themes_dir(); let _ = std::fs::create_dir_all(&d); if tx.reveal_path(&d).is_err() { s.say("Couldn't open the folder", Some(tx)) } })))
        .child(l.note("Accent")).child(accent(s, windows, dark, l))
        .child(l.note("Font")).child(font(s, l))
        .child(switch("Word wrap", s.set.wrap, |s| s.set.wrap ^= true)).child(switch("Line numbers", s.set.numbers, |s| s.set.numbers ^= true)).child(switch("Check spelling", s.set.spell, |s| s.set.spell ^= true));
    let foot = row().gap(8.0).child(words(l, "Keyboard shortcuts", "keys", |s, tx| s.toggle_panel(Panel::Keys, tx))).child(words(l, "About tPad", "about", |s, tx| s.toggle_panel(Panel::About, tx)));
    Dialog::new("settings-box", "Settings").open(true).width(428f32.min(w - 24.0)).height(620f32.min(h - 24.0)).close_label("Close settings (Esc)").body_padded(true).body_scrollable(true).body_scroll_edge_fade(16.0).child(body).footer(foot)
        .on_close_tx(|s: &mut App, tx| if s.panel == Some(Panel::Settings) { s.toggle_panel(Panel::Settings, tx) }).build(&l.k, layer);
}

fn font(s: &App, l: &Look) -> El {
    let pick = row().key("font").grow(1.0).min_w(0.0).h(30.0).px(10.0).gap(8.0).center_y().radius(6.0).border(1.0, l.line).hover_fill(l.hover).role("button").label("Font").expanded(s.font_list).focusable(true).on_press(|s: &mut App, tx: &mut Tx| s.toggle_fonts(tx))
        .child(l.label(&s.set.font).grow(1.0).min_w(0.0)).child(rune::icon(if s.font_list { &ic::UP } else { &ic::DOWN }, 14.0).color(l.muted));
    let top = row().w_full().gap(4.0).center_y().child(pick).child(l.icon(&ic::MINUS, "Smaller text", "", false, |s, tx| s.font_size(-1.0, tx)).key("font-less"))
        .child(l.label(format!("{:.0}", s.set.font_size)).w(20.0)).child(l.icon(&ic::PLUS, "Larger text", "", false, |s, tx| s.font_size(1.0, tx)).key("font-more"));
    let mut all = col().w_full().gap(6.0).child(top);
    if s.font_list {
        let q = s.font_q.text.trim().to_lowercase();
        let found = s.fonts.iter().filter(|f| f.to_lowercase().contains(&q)).take(40);
        let list = found.fold(col().key("fonts").w_full().max_h(190.0).scroll(ScrollSpec::default()), |c, f| {
            let (name, on) = (f.clone(), *f == s.set.font);
            c.child(row().key(format!("font-{f}")).w_full().h(30.0).px(10.0).center_y().radius(6.0).fill(if on { l.sel } else { l.raised }).hover_fill(l.hover).role("radio").checked(on).label(f).focusable(true)
                .on_press(move |s: &mut App, tx: &mut Tx| { s.set.font = name.clone(); s.mark_settings(tx) }).child(l.label(f).font(TextStyle { family: Family::intern(f), ..l.k.ty.body })))
        });
        all = all.child(col().key("font-box").w_full().gap(4.0).transition(Transition::opacity()).child(field(l, &s.font_q, "font-q", "Search fonts", |s| &mut s.font_q, |_, _| {}, |_, _| {})).child(list));
    }
    all
}

/// Accent swatches, each in the exact shade this theme will show, and a box for any other colour.
fn accent(s: &App, windows: [u8; 3], dark: bool, l: &Look) -> El {
    let t = s.theme(dark);
    let shade = |h: [u8; 3]| c(&t.with_accent(h).accent);
    let all = [("Theme's own", "", c(&t.accent)), ("Windows", "windows", shade(windows))].into_iter().chain(crate::themes::ACCENTS.iter().map(|(n, h)| (*n, *h, shade(crate::themes::hex(h).unwrap_or_default()))));
    let row_of = all.fold(row().w_full().flex_wrap().gap(4.0).center_y(), |r, (name, v, colour)| {
        let on = s.set.accent == v;
        r.child(el().key(format!("accent-{name}")).size(26.0, 26.0).center().radius(13.0).border(2.0, if on { l.text } else { l.raised }).hover_fill(l.hover).role("radio").checked(on).focusable(true).label(name).help(name).press_scale(0.94)
            .on_press(move |s: &mut App, tx: &mut Tx| { s.set.accent = v.into(); s.accent_q = TextEdit::new(""); s.mark_settings(tx) })
            .child(el().size(16.0, 16.0).radius(8.0).fill(colour)))
    });
    let take = |s: &mut App, tx: &mut Tx| if let Some(h) = crate::themes::hex(&s.accent_q.text) { s.set.accent = crate::themes::show(h); s.mark_settings(tx) };
    row_of.child(field(l, &s.accent_q, "accent-q", "#hex", |s| &mut s.accent_q, take, take).w(84.0))
}
const HOME: &str = "https://github.com/TriptoAfsin/tPad";
/// The icon, drawn by `scripts/icon.py`.
fn mark() -> &'static rune::Pixels {
    static MARK: std::sync::OnceLock<rune::Pixels> = std::sync::OnceLock::new();
    MARK.get_or_init(|| rune::Pixels::from_rgba(128, 128, include_bytes!("../../assets/tpad-128.rgba").to_vec()))
}
fn about(cx: &mut Cx<App>, l: &Look, layer: &mut Vec<El>) {
    fn visit(s: &mut App, page: &str, tx: &mut Tx) { if tx.open_url(&format!("{HOME}{page}")).is_err() { s.say("Couldn't open your browser", Some(tx)) } }
    let body = col().key("about").w_full().items_center().gap(4.0).pb(8.0)
        .child(el().key("mark").size(64.0, 64.0).pixels(mark()))
        .child(text("tPad").font(rune::TextStyle { size: 22.0, weight: 600.0, line_height: 28.0, ..l.k.ty.body }).color(l.text).pt(8.0))
        .child(l.note(concat!("Version ", env!("CARGO_PKG_VERSION"))))
        .child(l.label("A fast notepad where a new tab is a new note.").pt(8.0))
        .child(l.note("Built with Rust and Rune. Free under the MIT licence."))
        .child(row().gap(8.0).pt(14.0).child(words(l, "Source code", "source", |s, tx| visit(s, "", tx))).child(words(l, "Report a problem", "report", |s, tx| visit(s, "/issues", tx))).child(words(l, "Licence", "licence", |s, tx| visit(s, "/blob/main/LICENSE", tx))));
    Dialog::new("about-box", "About tPad").open(true).width(400f32.min(cx.window_width() - 24.0)).height(284f32.min(cx.window_height() - 24.0)).close_label("Close (Esc)").body_padded(true).child(body)
        .on_close_tx(|s: &mut App, tx| if s.panel == Some(Panel::About) { s.toggle_panel(Panel::About, tx) }).build(&l.k, layer);
}
fn shortcuts(cx: &mut Cx<App>, l: &Look, layer: &mut Vec<El>) {
    let mut body = col().key("keys").w_full().gap(4.0);
    for (group, rows) in KEYS {
        body = body.child(l.note(*group).pt(8.0));
        for (what, keys) in *rows {
            let caps = keys.split('+').fold(row().gap(3.0), |r, k| r.child(row().h(20.0).px(6.0).center().radius(5.0).border(1.0, l.line).fill(l.panel).child(l.note(k))));
            body = body.child(row().w_full().h(26.0).center_y().child(l.label(*what).grow(1.0).min_w(0.0)).child(caps));
        }
    }
    let (w, h) = (cx.window_width(), cx.window_height());
    Dialog::new("keys-box", "Keyboard shortcuts").open(true).width(428f32.min(w - 24.0)).height(620f32.min(h - 24.0)).close_label("Close shortcuts (Esc)").body_padded(true).body_scrollable(true).body_scroll_edge_fade(16.0).child(body)
        .on_close_tx(|s: &mut App, tx| if s.panel == Some(Panel::Keys) { s.toggle_panel(Panel::Keys, tx) }).build(&l.k, layer);
}
/// Every shortcut, as F1 shows them.
pub const KEYS: &[(&str, &[(&str, &str)])] = &[
    ("Notes", &[("New note", "Ctrl+T"), ("New note from selection", "Ctrl+Shift+N"), ("Close note", "Ctrl+W"), ("Reopen closed note", "Ctrl+Shift+T"), ("Next or previous note", "Ctrl+Tab"), ("Note 1 to 8, or the last", "Ctrl+1"),
        ("Rename", "F2"), ("Pin or unpin", "Ctrl+Shift+P"), ("Duplicate note", "Ctrl+Shift+D"), ("Search every note", "Ctrl+Shift+F"), ("Open file", "Ctrl+O"), ("Save to file", "Ctrl+S"), ("Save as", "Ctrl+Shift+S")]),
    ("Editing", &[("Undo", "Ctrl+Z"), ("Redo", "Ctrl+Y"), ("Find", "Ctrl+F"), ("Replace", "Ctrl+H"), ("Next match", "F3"), ("Go to line", "Ctrl+G"), ("Select line", "Ctrl+L"), ("Duplicate line", "Ctrl+D"), ("Delete line", "Ctrl+Shift+K"), ("Move line", "Alt+Up"),
        ("UPPERCASE", "Ctrl+Shift+U"), ("lowercase", "Ctrl+U"), ("Insert date and time", "F5"), ("Search Google", "Ctrl+E"), ("Copy as code block", "Ctrl+Shift+C"), ("Format JSON", "Ctrl+Shift+J")]),
    ("Markdown", &[("Bold", "Ctrl+B"), ("Italic", "Ctrl+I"), ("Link", "Ctrl+K"), ("Task on or off", "Ctrl+Enter")]),
    ("Window", &[("Right-click menu", "Shift+F10"), ("Tabs or shelf", "Ctrl+Shift+E"), ("Split the window", "Ctrl+\\"), ("Compare", "F8"), ("Next change", "F7"), ("Move between notes and tabs", "F6"), ("Settings", "Ctrl+,"), ("Word wrap", "Alt+Z"), ("Zoom in", "Ctrl+="), ("Zoom out", "Ctrl+-"), ("Zoom back to normal", "Ctrl+0"), ("Full screen", "F11"), ("This list", "F1")]),
];

// Menus
fn item(name: impl Into<String>, keys: &str, f: impl Fn(&mut App, &mut Tx) + 'static) -> MenuItem {
    let name = name.into();
    let mut m = MenuItem::new(name.clone()).on_select_tx(move |s: &mut App, tx| { s.menu = None; f(s, tx) });
    if let Some(i) = ic::for_menu(&name) { m = m.icon(i); }
    if let Some(k) = name.chars().find(|c| c.is_alphanumeric()) { m = m.access_key(k); }
    if keys.is_empty() { m } else { m.shortcut(keys) }
}
fn sub(m: &OpenMenu, id: &'static str, items: Vec<MenuItem>) -> MenuItem {
    MenuItem::new(id).icon(ic::for_menu(id).unwrap_or(&ic::LINES)).access_key(id.chars().next().unwrap_or('m')).submenu(items.into_iter().map(MenuEntry::item).collect(), m.sub == Some(id))
        .on_submenu(move |s: &mut App, on| if let Some(m) = &mut s.menu { if on { m.sub = Some(id) } else if m.sub == Some(id) { m.sub = None } })
}
fn tool(name: &str, whole_lines: bool, f: fn(&str) -> String) -> MenuItem { item(name, "", move |s, tx| s.apply(whole_lines, |x| Ok(f(x)), tx)) }
fn attempt(name: &str, f: fn(&str) -> Result<String, String>) -> MenuItem { item(name, "", move |s, tx| s.apply(false, f, tx)) }
fn languages(s: &App) -> Vec<MenuItem> {
    lang::LANGS.iter().map(|x| item(x.1, "", move |s, tx| { s.cur_mut().meta.lang = Some(x.0.into()); s.mark_settings(tx); s.focus_editor(tx) }).radio(s.cur().lang() == x.0)).collect()
}
fn menu(s: &App, m: &OpenMenu, l: &Look, layer: &mut Vec<El>) {
    let mut b = Menu::new("menu").at(m.at.0, m.at.1).open(true).min_width(248.0).label("Menu").on_close_tx(|s: &mut App, tx| { s.menu = None; s.focus_editor(tx) });
    match m.kind {
        MenuKind::Language => return,
        MenuKind::Tab(id) => {
            let Some(n) = s.ix(id).map(|i| &s.notes[i]) else { return };
            b = b.item(item("Rename", "F2", move |s, tx| s.rename_start(id, tx))).item(item(if n.meta.pinned { "Unpin" } else { "Pin" }, "Ctrl+Shift+P", move |s, tx| s.pin(id, tx))).item(item("Duplicate", "Ctrl+Shift+D", move |s, tx| s.duplicate(id, tx)));
            if let Some(p) = n.meta.path.clone() {
                let q = p.clone();
                b = b.separator().item(item("Copy path", "", move |_, tx| tx.copy(p.to_string_lossy()))).item(item("Show in Explorer", "", move |s, tx| if tx.reveal_path(&q).is_err() { s.say("Couldn't show the file", Some(tx)) }));
            }
            b = b.separator().item(item("Open beside", "", move |s, tx| s.open_beside(id, tx)));
            if id != s.active { b = b.item(item("Compare with current note", "", move |s, tx| s.compare_with(id, tx))); }
            if id == s.active && n.meta.dirty { b = b.item(item("Compare with saved file", "F8", |s, tx| s.compare_saved(tx))); }
            b = b.separator().item(item("Close", "Ctrl+W", move |s, tx| s.close(id, tx)));
            if !s.others(id, false).is_empty() { b = b.item(item("Close others", "", move |s, tx| { let v = s.others(id, false); s.close_many(v, tx) })); }
            if !s.others(id, true).is_empty() { b = b.item(item(if s.set.shelf { "Close those below" } else { "Close to the right" }, "", move |s, tx| { let v = s.others(id, true); s.close_many(v, tx) })); }
        }
        MenuKind::Editor => b = editor_menu(s, m, l, b),
    }
    let _ = b.build(&l.k, layer);
}
fn editor_menu(s: &App, m: &OpenMenu, l: &Look, mut b: Menu) -> Menu {
    let n = s.cur();
    let (a, z) = n.doc.range();
    let (some, any) = (a != z, !n.doc.text.is_empty());
    if let Some(sp) = &m.spelling {
        for f in &sp.fixes { let (f2, r) = (f.clone(), sp.range.clone()); b = b.item(item(f, "", move |s, tx| { s.edit(r.clone(), &f2, None, tx); s.focus_editor(tx) }).icon(&ic::SPELL)); }
        if sp.fixes.is_empty() { b = b.group_label("No suggestions"); }
        let w = sp.word.clone();
        b = b.item(item("Add to dictionary", "", move |s, tx| { rune::spell::learn(&w); s.focus_editor(tx) })).separator();
    }
    let top = |i, name: &str, keys: &str, f: fn(&mut App, &mut Tx)| l.icon(i, name, keys, false, move |s, tx| { s.menu = None; f(s, tx); s.focus_editor(tx) }).key(name.to_string());
    let mut r = row().w_full().px(6.0).py(2.0).gap(4.0);
    if some { r = r.child(top(&ic::CUT, "Cut", "Ctrl+X", |s, tx| s.cut(tx))).child(top(&ic::COPY, "Copy", "Ctrl+C", |s, tx| tx.copy(s.cur().doc.selected()))); }
    r = r.child(top(&ic::PASTE, "Paste", "Ctrl+V", |s, tx| s.paste(tx)));
    if any { r = r.child(top(&ic::ALL, "Select all", "Ctrl+A", |s, tx| { let d = &mut s.cur_mut().doc; let n = d.text.len(); d.set_selection(0, n); tx.request_poll() })); }
    b = b.custom(r).separator();
    if let Some(u) = m.link.clone() {
        let v = u.clone();
        b = b.item(item("Open link", "", move |s, tx| if tx.open_url(&u).is_err() { s.say("Couldn't open that link", Some(tx)) })).item(item("Copy link", "", move |_, tx| tx.copy(&*v))).separator();
    }
    if some {
        b = b.item(item("Search Google", "Ctrl+E", |s, tx| s.google(tx))).item(item("New note from selection", "Ctrl+Shift+N", |s, tx| { let t = s.cur().doc.selected().to_string(); s.new_note(&t, tx); }))
            .item(sub(m, "Copy as", vec![
                item("Code block", "Ctrl+Shift+C", |s, tx| { let n = s.cur(); let l = if n.prose() { "" } else { n.lang() }; tx.copy(t::code_block(n.doc.selected(), l)) }),
                item("One line", "", |s, tx| tx.copy(t::one_line(s.cur().doc.selected()))), item("JSON string", "", |s, tx| tx.copy(t::json_string(s.cur().doc.selected())))]))
            .item(sub(m, "Change case", vec![tool("UPPERCASE", false, |x| x.to_uppercase()).shortcut("Ctrl+Shift+U"), tool("lowercase", false, |x| x.to_lowercase()).shortcut("Ctrl+U"), tool("Title Case", false, t::title), tool("camelCase", false, t::camel), tool("snake_case", false, t::snake), tool("kebab-case", false, t::kebab)]));
    }
    if any {
        b = b.item(sub(m, "Lines", vec![tool("Sort", true, t::sort), tool("Reverse", true, t::reverse), tool("Remove duplicates", true, t::dedupe), tool("Remove blank lines", true, t::drop_blank), tool("Trim line ends", true, t::trim_ends), tool("Join into one", true, t::join)]))
            .item(sub(m, "Convert", vec![attempt("Format JSON", t::json_format).shortcut("Ctrl+Shift+J"), attempt("Minify JSON", t::json_minify), tool("Encode Base64", false, t::b64_encode), attempt("Decode Base64", t::b64_decode), tool("Encode for URL", false, t::url_encode), attempt("Decode from URL", t::url_decode)]));
    }
    if some {
        return b.item(sub(m, "Markdown", vec![item("Bold", "Ctrl+B", |s, tx| s.wrap("**", tx)), item("Italic", "Ctrl+I", |s, tx| s.wrap("*", tx)), item("Code", "", |s, tx| s.wrap("`", tx)), item("Link", "Ctrl+K", |s, tx| s.link(tx)), tool("Quote", true, t::quote), tool("Checklist", true, t::checklist).shortcut("Ctrl+Enter")]));
    }
    let (id, temp) = (n.meta.id, n.temp);
    if any { b = b.item(item("Compare with clipboard", "", |s, tx| s.compare_clipboard(tx))); }
    if n.meta.dirty { b = b.item(item("Compare with saved file", "F8", |s, tx| s.compare_saved(tx))); }
    b = b.item(item("Insert date and time", "F5", |s, tx| { let (a, z) = s.cur().doc.range(); s.edit(a..z, &date_time(), None, tx); s.focus_editor(tx) })).item(sub(m, "Language", languages(s)))
        .separator().item(item(if n.meta.pinned { "Unpin note" } else { "Pin note" }, "Ctrl+Shift+P", move |s, tx| s.pin(id, tx)));
    if n.meta.path.is_none() { b = b.item(item(if temp { "Remember this note" } else { "Don't remember this note" }, "", move |s, tx| s.set_temp(id, !temp, tx))); }
    b
}
