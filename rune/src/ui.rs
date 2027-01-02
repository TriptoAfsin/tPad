//! How tPad looks. Every colour comes from the theme, every size from the constants here.
use crate::{app::*, files, icons as ic, lang, os, store::{self, Mode}, textops as t, themes::Theme};
use rune::{Anim, Color, Curve, Cx, Easing, Effect, El, Family, Icon, PointerPress, ScrollSpec, Spring, SpringPair, TextEdit, TextHighlight, TextStyle, Transition, Tx, col, el, row, text};
use rune_kit::diff::{DiffMode, DiffView};
use rune_kit::{IndentStyle, ScrollBar, SplitPane, Dialog, DialogMetrics, CodeEditor, IconButton, IconButtonVariant, Kit, Menu, MenuEntry, MenuItem, PaletteSeed, Placement, SegmentedControl, Slider, Switch, TextInput, syntax::{Syntax, SyntaxTheme}};

#[path = "settings.rs"]
mod settings;
#[path = "builder.rs"]
pub mod builder;
pub use settings::visit;
/// The heights and gaps that differ between the usual spacing and the compact one.
pub struct Sizes { /// The row of tabs.
    pub bar: f32, /// The menu bar's row. It sits above the tabs and has the window's buttons, when it is switched on.
    menus: f32, tab: f32, /// The frame showing around the page.
    frame: f32, status: f32, /// A note in the shelf.
    row: f32, /// Around the text of a note.
    page: (f32, f32) }
pub const USUAL: Sizes = Sizes { bar: 42.0, menus: 32.0, tab: 32.0, frame: 8.0, status: 26.0, row: 34.0, page: (20.0, 14.0) };
const COMPACT: Sizes = Sizes { bar: 34.0, menus: 28.0, tab: 26.0, frame: 4.0, status: 22.0, row: 28.0, page: (14.0, 8.0) };
fn sizes(s: &App) -> &'static Sizes { if s.set.compact { &COMPACT } else { &USUAL } }
fn menus_on(s: &App) -> bool { s.set.menu_bar && !os::MAC }
/// Where the page starts.
fn top(s: &App) -> f32 { let z = sizes(s); if menus_on(s) { z.bar + z.menus } else { z.bar } }
/// How far find and history float inside the page.
const FLOAT: f32 = 12.0;
const TAB_MAX: f32 = 184.0;
/// Corner radius of the page card.
const PAGE: f32 = 10.0;
const TAB_MIN: f32 = 124.0;
const SHELF: f32 = 232.0;
const QUICK: Spring = Spring::new(0.16, 0.0);
/// Tabs opening, closing and making room: Chrome's 200 ms and its ease-out, 1 - (1 - t)^2. Everything in the row moves on this one curve.
fn glide() -> Anim { Curve::tween(ANIM as f32, Easing::cubic(1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0, 1.0)).into() }
/// What the pointer lights fades in, and fades out a little slower. Set once on the root, so everything follows it.
const WARM: Spring = Spring::new(0.12, 0.0);
const COOL: Spring = Spring::new(0.2, 0.0);
/// A highlight moving to another choice, and parts that fold open and shut.
const SLIDE: Spring = Spring::new(0.22, 0.0);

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
        let tip = if keys.is_empty() { help.to_string() } else { format!("{help} ({})", os::keys(keys)) };
        IconButton::new(i).variant(IconButtonVariant::GhostMuted).label(help).side(28.0).pressed(on).on_press(f).build(&self.k).help(tip).press_scale(0.94)
    }
}

pub fn view(s: &App, cx: &mut Cx<App>) -> El {
    let l = look(&s.shown(cx.system_dark(), rgb(cx.accent())));
    let size = s.set.ui.clamp(UI_SIZES[0], UI_SIZES[UI_SIZES.len() - 1]);
    cx.zoom(size);
    cx.titlebar_height(if menus_on(s) { sizes(s).menus } else { sizes(s).bar } * size);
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
    let main = row().grow(1.0).w_full().min_h(0.0).child(shelf(s, &l)).child(row().grow(1.0).h_full().min_w(0.0).pl(if s.set.shelf { 0.0 } else { sizes(s).frame }).pr(sizes(s).frame).child(body));
    let edge = cx.chrome_insets();
    let bar = menus_on(s).then(|| row().key("menu-row").w_full().h(sizes(s).menus).pl(edge.leading.max(sizes(s).frame)).pr(edge.trailing.max(sizes(s).frame)).center_y().window_drag().child(crate::menus::bar(s, &l.k, &mut layer)).child(el().key("menu-drag").grow(1.0).h_full().window_drag()));
    let bottom = if s.set.status.any() { status(s, &l, &mut layer) } else { el().key("status").w_full().h(sizes(s).frame) };
    let mut root = col().key("root").hover_motion_within(WARM, COOL).w_full().h_full().fill(l.panel).children(bar).child(title_bar(s, cx, &l, &mut layer)).child(main).child(bottom)
        .on_drop_files(|s: &mut App, p, tx| for p in p { s.open_path(p, tx) });
    // Option+Z types an omega on a Mac, so it has to be caught before the note gets it.
    if os::MAC { root = root.on_key_preview(|s: &mut App, e, tx| e.mods.alt && !e.mods.cmd && matches!(&e.key, rune::Key::Text(c) if c.eq_ignore_ascii_case("z") || c == "\u{3a9}") && s.key(e, tx)); }
    match s.panel { Some(Panel::History) => root = root.child(panel(s, cx, &l)), Some(page) => settings::dialog(s, page, cx, &l, &mut layer), None => {} }
    if s.find.open { root = root.child(find_box(s, cx, &l)); }
    let under = layer.len();
    if let Some(m) = &s.menu { menu(s, m, &l, &mut layer); }
    for e in layer.drain(under..).map(appear).collect::<Vec<_>>() { layer.push(e); }
    if let Some(q) = &s.asking { ask(s, q, &l, &mut layer); }
    root.children(layer)
}

// Title bar, tabs and shelf
fn title_bar(s: &App, cx: &mut Cx<App>, l: &Look, layer: &mut Vec<El>) -> El {
    // Under the menu bar the whole row is free: the window's buttons are up there.
    let (left, right) = if menus_on(s) { (sizes(s).frame, sizes(s).frame) } else { let e = cx.chrome_insets(); (if e.leading > 0.0 { e.leading + sizes(s).frame } else { sizes(s).frame }, e.trailing.max(sizes(s).frame)) };
    cx.caption_color(l.text);
    let count = s.live().count();
    let n = count.max(s.hold).max(1) as f32;
    // Every tab is exactly this wide: they shrink together, then the row scrolls.
    let room = cx.window_width() - left - right - (3 + [s.set.bar.history, s.set.bar.on_top, s.set.bar.settings].iter().filter(|b| **b).count()) as f32 * 32.0 - 32.0;
    let hidden = n * TAB_MIN > room;
    let room = if hidden { room - 52.0 } else { room };
    let w = (room / n).floor().clamp(TAB_MIN, TAB_MAX);
    let mut bar = row().key("bar").w_full().h(sizes(s).bar).pl(left).pr(right).gap(4.0).center_y().fill(l.panel).window_drag().on_hover_change(|s: &mut App, on, _| if !on { s.hold = 0 });
    bar = bar.child(if s.set.shelf { l.icon(&ic::TABS, "Show tabs", "Ctrl+Shift+E", false, flip) } else { l.icon(&ic::SHELF, "Show shelf", "Ctrl+Shift+E", false, flip) }.key("view"));
    if s.set.shelf {
        bar = bar.child(row().key("name").grow(1.0).min_w(0.0).h_full().px(8.0).center_y().window_drag().child(l.label(s.cur().title())).transition(Transition::opacity()));
    } else {
        let strip = s.notes.iter().fold(row().key("tabs").scroll_edge_fade(20.0).scroll_x().scroll_x_wheel(true).shrink().min_w(0.0).center_y().role("tablist").transition(Transition::opacity()), |r, n| r.child(tab(s, n, w, l)));
        // The wheel moves along the tabs from anywhere in the bar, not only over them.
        bar = bar.on_wheel(|_: &mut App, e, tx| { tx.forward_wheel_event_to("tabs", e); true });
        bar = bar.child(strip).child(l.icon(&ic::PLUS, "New note", "Ctrl+T", false, |s, tx| { s.new_note("", tx); }).key("new")).child(el().key("drag").grow(1.0).h_full().window_drag());
    }
    // Once tabs scroll out of sight: how many there are, and a way to all of them.
    if !s.set.shelf {
        let chip = row().key("all-notes").w(48.0).center().hover_group().h(26.0).px(8.0).gap(4.0).center_y().radius(6.0).border(1.0, l.line).hover_fill(l.hover).hover_border(l.faint).press_scale(0.97).role("button").label(format!("All {n} notes")).help(format!("All {n} notes ({})", os::keys("Ctrl+P"))).focusable(true)
            .on_press(|s: &mut App, tx: &mut Tx| s.toggle_panel(Panel::History, tx)).child(l.note(format!("{count}")).group_color(l.text)).child(rune::icon(&ic::DOWN, 12.0).color(l.muted).group_color(l.text));
        // It makes and gives back its room along with the tabs.
        bar = bar.child(row().key("all-room").animated_width(if hidden { 52.0 } else { 0.0 }, glide()).h_full().center_y().clip_x().opacity(if hidden { 1.0 } else { 0.0 }).motion(COOL).children(hidden.then(|| chip.ml(4.0))));
    }
    if s.set.bar.on_top {
        let (on, help) = (s.set.on_top, if s.set.on_top { "Stop keeping tPad on top" } else { "Keep tPad above other windows" });
        // In the accent colour while it's on, so it doesn't look like one of the panels beside it being open.
        let top = row().key("on-top").hover_group().size(28.0, 28.0).center().radius(6.0).hover_fill(l.hover).press_scale(0.94).role("button").label(help).help(format!("{help} ({})", os::keys("Ctrl+Shift+A"))).focusable(true)
            .on_press(top_flip).child(rune::icon(&ic::TOP, 16.0).color(if on { l.accent } else { l.muted }).group_color(if on { l.accent } else { l.text }));
        bar = bar.child(if on { top.fill(l.hover) } else { top });
    }
    if s.set.bar.history { bar = bar.child(l.icon(&ic::HISTORY, "History", "Ctrl+Shift+F", s.panel == Some(Panel::History), |s, tx| s.toggle_panel(Panel::History, tx)).key("history")); }
    if s.set.bar.settings { bar = bar.child(l.icon(&ic::SETTINGS, "Themes and settings", "Ctrl+,", s.panel.is_some_and(|p| p != Panel::History), |s, tx| s.toggle_panel(Panel::Settings, tx)).key("settings")); }
    bar.child(more(s, l, layer))
}
fn top_flip(s: &mut App, tx: &mut Tx) { s.set.on_top ^= true; s.mark_settings(tx) }
/// The three dots: everything the end of the tab bar can hold, whether or not it has a button there too.
fn more(s: &App, l: &Look, layer: &mut Vec<El>) -> El {
    let open = s.menu.as_ref().is_some_and(|m| m.kind == MenuKind::More);
    // A dot while tPad is kept on top and no button says so.
    let dot = (s.set.on_top && !s.set.bar.on_top).then(|| el().key("more-dot").absolute(19.0, 4.0).size(6.0, 6.0).radius(3.0).fill(l.accent));
    let face = row().key("more").hover_group().size(28.0, 28.0).center().radius(6.0).hover_fill(l.hover).press_scale(0.94).role("button").label("More").focusable(true)
        .child(rune::icon(&ic::DOTS, 16.0).color(if open { l.text } else { l.muted }).group_color(l.text)).children(dot);
    let (face, mut own) = (if open { face.fill(l.hover) } else { face.help("More") }, vec![]);
    let m = Menu::new("more-menu").trigger(face).open(open).placement(Placement::BottomEnd).min_width(220.0).label("More").on_close_tx(|s: &mut App, tx| { s.menu = None; s.focus_editor(tx) })
        .on_toggle(|s: &mut App| if s.menu.is_some() { s.menu = None } else { s.open_menu((0.0, 0.0), MenuKind::More) })
        .item(item("Always on top", "Ctrl+Shift+A", |s, tx| { top_flip(s, tx); s.focus_editor(tx) }).checked(s.set.on_top))
        .item(item("History", "Ctrl+Shift+F", |s, tx| s.toggle_panel(Panel::History, tx))).separator()
        .item(item("Settings", "Ctrl+,", |s, tx| s.toggle_panel(Panel::Settings, tx)))
        .item(item("Customise the tab bar", "", |s, tx| s.toggle_panel(Panel::Window, tx)))
        .item(item("About tPad", "", |s, tx| s.toggle_panel(Panel::About, tx)).access_key('b')).build(&l.k, &mut own);
    layer.extend(own.into_iter().map(appear));
    m
}
fn flip(s: &mut App, tx: &mut Tx) { s.set.shelf ^= true; s.mark_settings(tx); s.focus_editor(tx); }

fn name(s: &App, n: &Note, l: &Look, active: bool) -> El {
    if let Some((id, e)) = &s.rename && *id == n.meta.id {
        return TextInput::new(e).label("Note name").on_edit(|s: &mut App| match &mut s.rename { Some((_, e)) => e, None => &mut s.query })
            .on_submit(|s: &mut App, tx| s.rename_end(true, tx)).build(&l.k).key("rename").grow(1.0).min_w(0.0);
    }
    l.label(n.title()).color(if active { l.text } else { l.muted }).group_color(l.text).grow(1.0).min_w(0.0)
}
fn marks(n: &Note, l: &Look) -> Option<El> {
    let (i, what) = if n.temp { (&ic::GHOST, "Not remembered") } else if n.meta.pinned { (&ic::PIN, "Pinned") } else { return None };
    Some(rune::icon(i, 14.0).color(l.accent).help(what))
}
/// The unsaved dot: a file with edits Ctrl+S hasn't written, or a note the next autosave hasn't reached.
fn unsaved(s: &App, n: &Note, l: &Look) -> Option<El> {
    let what = if n.meta.dirty { &format!("Unsaved changes. {} saves the file.", os::keys("Ctrl+S")) } else if s.saving(n.meta.id) { "Saving" } else { return None };
    Some(el().key("unsaved").size(7.0, 7.0).radius(4.0).fill(l.accent).role("status").label(what).help(what))
}
fn closer(id: u64, l: &Look, row: bool) -> El {
    IconButton::new(&ic::CLOSE).variant(IconButtonVariant::GhostMuted).label("Close").side(22.0).on_press(move |s: &mut App, tx: &mut Tx| if row { s.close_here(id, tx) } else { s.close_ask(vec![id], tx) }).build(&l.k).key(format!("x-{id}")).help(format!("Close ({})", os::keys("Ctrl+W")))
}
fn tab(s: &App, n: &Note, w: f32, l: &Look) -> El {
    let (id, active) = (n.meta.id, n.meta.id == s.active && n.dying.is_none());
    let held = s.drag.is_some_and(|d| d.id == id);
    // As wide as the tab is at that moment, so an opening or closing one keeps its rounded shape.
    let mut face = row().grow(1.0).min_w(0.0).clip_x().h(sizes(s).tab).pl(12.0).pr(if n.meta.pinned { 12.0 } else { 5.0 }).gap(6.0).center_y().radius(7.0).fill(if active || held { l.raised } else { l.panel });
    if active || held { face = face.border(1.0, l.line); } else { face = face.group_fill(l.hover); }
    if let Some(m) = marks(n, l) { face = face.child(m); }
    face = face.child(name(s, n, l, active));
    if let Some(d) = unsaved(s, n, l) { face = face.child(d); }
    if !n.meta.pinned { face = face.child(closer(id, l, true).opacity(if active || s.over == Some(id) { 1.0 } else { 0.55 }).motion(QUICK)); }
    let gone = n.born.is_some() || n.dying.is_some();
    carried(s, id, w, false, row().key(format!("tab-{id}"))).hover_group().animated_width(if gone { 0.0 } else { w }, glide()).h(sizes(s).bar).center_y().clip_x()
        .role("tab").label(n.title()).focusable(true).on_key(|s: &mut App, e, tx| s.tab_key(e, tx)).on_press(move |s: &mut App, tx: &mut Tx| s.select(id, tx)).on_double_press(move |s: &mut App, tx: &mut Tx| s.rename_start(id, tx))
        .on_middle_press(move |s: &mut App, tx: &mut Tx| s.close_here(id, tx)).on_secondary_press(move |s: &mut App, p: PointerPress, _| s.open_menu((p.x, p.y), MenuKind::Tab(id)))
        .on_hover_change(move |s: &mut App, on, _| if on { s.over = Some(id) } else if s.over == Some(id) { s.over = None })
        .child(face).child(el().key("sep").w(1.0).h(16.0).ml(2.5).mr(2.5).radius(0.5).fill(l.muted.alpha(0.45)).opacity(if separated(s, id) { 1.0 } else { 0.0 }).motion(QUICK))
}
/// What lets a tab or a shelf row be dragged. The one held follows the pointer, and the others make room where it would land.
fn carried(s: &App, id: u64, size: f32, down: bool, e: El) -> El {
    let e = e.on_drag(move |s: &mut App, d: &mut rune::Drag, tx| {
        let (by, whole) = if down { (d.dy, d.h) } else { (d.dx, d.w) };
        s.drag_tab(id, d.phase, by / whole.max(1.0), by.abs() > 6.0, d.cancelled || d.escaped, tx)
    });
    let Some((from, to, by)) = s.slot() else { return e.offset_motion(Anim::INSTANT) };
    let Some(at) = s.live().position(|n| n.meta.id == id) else { return e };
    let (by, motion): (f32, Anim) = if at == from { (by, Anim::INSTANT) } else if at > from && at <= to { (-1.0, QUICK.into()) } else if at < from && at >= to { (1.0, QUICK.into()) } else { (0.0, QUICK.into()) };
    let e = if down { e.offset(0.0, by * size) } else { e.offset(by * size, 0.0) }.offset_motion(motion);
    if at == from { e.raise() } else { e }
}
/// A line after this tab, as in a browser. None beside the active tab or the one under the pointer: their own shape separates them.
pub fn separated(s: &App, id: u64) -> bool {
    if s.drag.is_some() { return false; }
    let mut row = s.live().map(|n| n.meta.id).skip_while(|x| *x != id).take(2).peekable();
    row.peek().is_some() && row.all(|x| x != s.active && Some(x) != s.over)
}
fn shelf(s: &App, l: &Look) -> El {
    let on = s.set.shelf;
    let mut list = col().key("shelf-list").grow(1.0).min_h(0.0).w_full().px(8.0).pb(8.0).scroll(ScrollSpec::default()).scroll_edge_fade(18.0);
    if on {
        for n in &s.notes {
            let (id, active) = (n.meta.id, n.meta.id == s.active && n.dying.is_none());
            let gone = n.born.is_some() || n.dying.is_some();
            let mut r = row().w_full().h(sizes(s).row - 2.0).pl(10.0).pr(if n.meta.pinned { 10.0 } else { 5.0 }).gap(6.0).center_y().radius(7.0);
            r = if active || s.drag.is_some_and(|d| d.id == id) { r.fill(l.raised).border(1.0, l.line) } else { r.group_fill(l.hover) };
            if let Some(m) = marks(n, l) { r = r.child(m); }
            r = r.child(name(s, n, l, active));
            if let Some(d) = unsaved(s, n, l) { r = r.child(d); }
            if !n.meta.pinned { r = r.child(closer(id, l, false).group_opacity(if active { 1.0 } else { 0.55 }, 1.0)); }
            list = list.child(carried(s, id, sizes(s).row, true, col().key(format!("row-{id}"))).hover_group().w_full().animated_height(if gone { 0.0 } else { sizes(s).row }, glide()).clip_y().opacity(if gone { 0.0 } else { 1.0 }).motion(COOL)
                .role("tab").label(n.title()).focusable(true).on_key(|s: &mut App, e, tx| s.tab_key(e, tx)).on_press(move |s: &mut App, tx: &mut Tx| s.select(id, tx)).on_double_press(move |s: &mut App, tx: &mut Tx| s.rename_start(id, tx))
                .on_middle_press(move |s: &mut App, tx: &mut Tx| s.close_ask(vec![id], tx)).on_secondary_press(move |s: &mut App, p: PointerPress, _| s.open_menu((p.x, p.y), MenuKind::Tab(id))).child(r));
        }
        let mut old: Vec<_> = s.closed.iter().collect();
        old.sort_by_key(|m| std::cmp::Reverse((m.closed, m.id)));
        if !old.is_empty() { list = list.child(l.note("Recently closed").key("old").pl(10.0).pt(14.0).pb(6.0)); }
        for m in old.into_iter().take(30) {
            let id = m.id;
            let t = m.label();
            list = list.child(row().key(format!("old-{id}")).hover_group().w_full().h(sizes(s).row - 4.0).px(10.0).center_y().radius(7.0).hover_fill(l.hover).role("button").label(format!("Reopen {t}"))
                .on_press(move |s: &mut App, tx: &mut Tx| s.reopen(Some(id), tx)).on_secondary_press(move |s: &mut App, p: PointerPress, _| s.open_menu((p.x, p.y), MenuKind::Closed(id))).child(l.label(t).color(l.faint).group_color(l.text)));
        }
    }
    let head = row().w_full().h(sizes(s).row + 6.0).pl(18.0).pr(8.0).center_y().child(l.note(match s.live().count() { 1 => "Notes".into(), n => format!("{n} notes") }).grow(1.0)).child(l.icon(&ic::PLUS, "New note", "Ctrl+T", false, |s, tx| { s.new_note("", tx); }).key("shelf-new"));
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
    let style = TextStyle { family: Family::intern(&format!("\"{}\", {}", s.set.font, os::MONO)), size, line_height: (size * 1.6).round(), ..l.k.ty.mono };
    let here = s.hit_at();
    let marks = if s.find.open && id == s.active { s.find.hits.iter().enumerate().take(2000).map(|(i, r)| TextHighlight::new(r.clone(), if Some(i) == here { l.accent.alpha(0.45) } else { l.accent.alpha(0.2) })).chain(s.find.scope.iter().map(|(_, r, _)| TextHighlight::new(r.clone(), l.accent.alpha(0.08)))).collect() } else { vec![] };
    let e = CodeEditor::new(&n.doc).key(format!("ed-{}", n.meta.id)).label(n.title()).language_opt(lang::highlighter(n.lang()).map(String::from)).syntax_theme(l.syn)
        .on_edit(move |s: &mut App| s.doc(id)).on_change(move |s: &mut App, tx| { s.front(id, tx); s.changed(tx) }).on_key(move |s: &mut App, e, tx| { s.front(id, tx); s.editor_key(e, tx) })
        .on_input_paste(|s: &mut App, c, _| { s.guess(c.text()); false })
        .plain().style(style).padding(sizes(s).page.0, sizes(s).page.1).line_numbers(s.set.numbers).wrap(s.set.wrap).indent(if s.set.tabs { IndentStyle::Tabs } else { IndentStyle::Spaces(s.set.tab.clamp(1, 8)) }).auto_indent(true).highlight_active_line(s.set.numbers).highlight_matching_brackets(!n.prose())
        .caret_color(l.accent).selection_color(l.sel).spellcheck(s.set.spell && n.prose()).text_highlights(marks).internal_scroll(false)
        .placeholder("Type or paste anything. It's saved as you go.")
        .without_field_menu().on_secondary_press(move |s: &mut App, p, tx| { s.front(id, tx); s.open_menu((p.x, p.y), MenuKind::Editor) }).build(&k);
    let tab = std::num::NonZeroU8::new(s.set.tab.clamp(1, 8) as u8).unwrap_or(std::num::NonZeroU8::MIN);
    let e = tune(e, tab, s.unspelled.get(&id).map_or(&[], |u| &u.1), s.set.wrap && !s.set.numbers);
    // The page does the scrolling: the kit's editor only does so at a fixed height.
    // Another note is simply there. Fading it in would redraw the whole page for a third of a second on each Ctrl+Tab.
    let page = col().key(page_key(id)).transition(Transition::none()).instant_entrances().grow(1.0).w_full().min_h(0.0);
    let page = if s.set.wrap { page.scroll(ScrollSpec::default()) } else { page.scroll_xy() };
    col().key("paper").grow(1.0).w_full().min_h(0.0).py(4.0).px(1.0).child(page.child(e.grow(1.0).w_full()).scroll_bar(&k).grow(1.0).w_full().min_h(0.0))
        .on_wheel(move |s: &mut App, mut e, tx| {
            if e.mods.ctrl || e.mods.cmd { s.zoom(if e.dy > 0.0 { 0.1 } else { -0.1 }, tx); return true; }
            if !e.notch || e.precise || e.mods.shift || e.dy == 0.0 || !s.set.speed_up { return false; }
            // Every notch goes this way: after one is passed on untouched, the rest of the turn no longer comes here.
            e.dy *= s.wheel.turn(e.dy > 0.0, std::time::Instant::now());
            tx.forward_wheel_event_to(page_key(id), e);
            false
        })
}
/// The name of the scroll area a note is shown in.
pub fn page_key(id: u64) -> String { format!("page-{id}") }
/// What the kit's editor has no setting for goes on the text field inside it: how wide a tab is, words the spelling check
/// leaves alone, and wrapping a word that is longer than the line, such as a pasted token. Not with line
/// numbers on: their column doesn't know about those extra rows and would count wrong.
fn tune(mut e: El, tab: std::num::NonZeroU8, skip: &[std::ops::Range<usize>], wrap: bool) -> El {
    if e.cold.input.is_some() {
        e = e.mono_tab_columns(tab);
        if !skip.is_empty() { e = e.spellcheck_skip(skip.iter().cloned()); }
        if wrap { e = e.wrap_anywhere(); }
        return e;
    }
    for c in &mut e.children { *c = tune(std::mem::replace(c, el()), tab, skip, wrap); }
    e
}
fn field(l: &Look, e: &TextEdit, key: &str, label: &str, f: impl for<'a> Fn(&'a mut App) -> &'a mut TextEdit + 'static, enter: impl Fn(&mut App, &mut Tx) + 'static, change: impl Fn(&mut App, &mut Tx) + 'static) -> El {
    TextInput::new(e).label(label).placeholder(label).on_edit(f).on_submit(enter).on_change(change).build(&l.k).key(key.to_string())
}
/// Find and replace: a floating dialog. The page behind it stays lit and live, so the matches can be seen.
fn find_box(s: &App, cx: &mut Cx<App>, l: &Look) -> El {
    let (f, n) = (&s.find, s.cur());
    let at = s.hit_at();
    let count = if f.q.text.is_empty() { String::new() } else if f.bad { "Not a pattern yet".into() } else if f.hits.is_empty() { "No matches".into() } else { match at { Some(i) => format!("{} of {}", i + 1, f.hits.len()), None => format!("{} found", f.hits.len()) } };
    let tabs = SegmentedControl::new(&["Find", "Replace"], Some(f.replace as usize)).key("find-mode").label("Find or replace").on_pick(|s: &mut App, i, tx: &mut Tx| { s.find.replace = i == 1; tx.focus("find-q", false) }).build(&l.k);
    let (w, h) = (cx.window_width(), cx.window_height());
    let mut b = col().key("find").pin(None, Some(top(s) + FLOAT), Some(if w < 448.0 { sizes(s).frame } else { sizes(s).frame + FLOAT }), None).w(400f32.min(w - 16.0)).max_h(h - top(s) - 56.0).padding(12.0).gap(10.0).radius(12.0).fill(l.raised).border(1.0, l.line).shadow(10.0, 36.0, Color::BLACK.alpha(0.3)).hit()
        .role("dialog").label("Find and replace").transition(Transition::offset(0.0, -10.0))
        .child(row().w_full().center_y().child(tabs).child(el().grow(1.0)).child(l.icon(&ic::CLOSE, "Close", "Esc", false, |s, tx| s.close_find(tx)).key("f-close")))
        .child(field(l, &f.q, "find-q", "Find in this note", |s| &mut s.find.q, |s, tx| s.find_step(false, tx), |s, _| s.refresh()).w_full());
    // Folds open under the first field, so nothing below it jumps.
    let fold = |key: &str, open: bool, e: &dyn Fn() -> El| { let f = col().key(key.to_string()).w_full().animated_height_auto(open, SLIDE); if open { f.child(e()) } else { f } };
    b = b.child(col().w_full().child(fold("with", f.replace, &|| col().w_full().pb(10.0).child(field(l, &f.with, "find-with", if f.regex { "Replace with ($1 is the first group)" } else { "Replace with" }, |s| &mut s.find.with, |s, tx| s.replace_one(tx), |_, _| {}).w_full()))).child(row().w_full().gap(4.0).center_y()
        .child(l.icon(&ic::CASE, "Match case", "", f.case, |s, _| { s.find.case ^= true; s.refresh() }).key("f-case")).child(l.icon(&ic::WORD, "Whole word", "", f.word, |s, _| { s.find.word ^= true; s.refresh() }).key("f-word"))
        .child(l.icon(&ic::PATTERN, "Pattern (regular expression)", "", f.regex, |s, _| { s.find.regex ^= true; s.refresh() }).key("f-pattern")).child(l.icon(&ic::WITHIN, "Only in the selection", "", f.scope.is_some(), |s, tx| s.find_within(tx)).key("f-within"))
        .child(el().grow(1.0)).child(l.note(count).role("status").pr(4.0))
        .child(l.icon(&ic::UP, "Previous match", "Shift+F3", false, |s, tx| s.find_step(true, tx)).key("f-up")).child(l.icon(&ic::DOWN, "Next match", "F3", false, |s, tx| s.find_step(false, tx)).key("f-down")))
        .child(fold("rep", f.replace && !f.hits.is_empty(), &|| row().w_full().pt(10.0).gap(8.0).child(el().grow(1.0)).child(words(l, "Replace", "rep-1", |s, tx| s.replace_one(tx))).child(words(l, "Replace all", "rep-all", |s, tx| s.replace_all(tx))))));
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
    row().key(key).h(28.0).px(10.0).center().radius(6.0).border(1.0, l.line).fill(l.raised).hover_fill(l.hover).hover_border(l.faint).press_scale(0.97).role("button").label(s).focusable(true).on_press(f).child(l.label(s))
}
fn notice(n: &Notice, l: &Look) -> El {
    let mut r = row().key("notice").mx(8.0).my(8.0).pl(12.0).pr(6.0).py(6.0).gap(8.0).center_y().radius(8.0).fill(l.raised).border(1.0, l.line).role("status").transition(Transition::offset(0.0, 8.0))
        .child(l.note(&n.text).color(l.text).truncate().grow(1.0).min_w(0.0));
    for (i, (name, f)) in n.fixes.iter().enumerate() { let f = *f; r = r.child(words(l, name, &format!("fix-{i}"), move |s, tx| s.fix(f, tx))); }
    r.child(l.icon(&ic::CLOSE, "Dismiss", "", false, |s, _| s.notice = None).key("n-close"))
}
/// A part of the status bar that does something when pressed.
fn part(s: &App, l: &Look, key: &str, now: impl Into<String>, help: &str, f: impl Fn(&mut App, &mut Tx) + 'static) -> El {
    row().key(format!("st-{key}")).hover_group().h(sizes(s).status - 4.0).px(6.0).center().radius(5.0).hover_fill(l.hover).role("button").label(help).help(help.to_string()).focusable(true).on_press(f).child(l.note(now).group_color(l.text))
}
/// A part of the status bar that opens a list to pick from.
fn pick(s: &App, l: &Look, layer: &mut Vec<El>, kind: MenuKind, name: &'static str, now: &str, all: Vec<MenuItem>) -> El {
    let key = name.split(' ').next().unwrap_or(name).to_lowercase();
    let open = s.menu.as_ref().is_some_and(|m| m.kind == kind);
    let face = row().key(format!("st-{key}")).hover_group().h(sizes(s).status - 4.0).px(6.0).center().radius(5.0).hover_fill(l.hover).role("button").label(name).focusable(true).child(l.note(now).group_color(l.text));
    let m = Menu::new(format!("{key}-menu")).trigger(face).open(open).placement(Placement::TopEnd).min_width(180.0).label(name).on_close_tx(|s: &mut App, tx| { s.menu = None; s.focus_editor(tx) })
        .on_toggle(move |s: &mut App| if s.menu.is_some() { s.menu = None } else { s.open_menu((0.0, 0.0), kind.clone()) });
    all.into_iter().fold(m, |m, i| m.item(i)).build(&l.k, layer)
}
fn language(s: &App, l: &Look, layer: &mut Vec<El>) -> El { pick(s, l, layer, MenuKind::Language, "Language", lang::label(s.cur().lang()), languages(s)) }
fn status(s: &App, l: &Look, layer: &mut Vec<El>) -> El {
    let n = s.cur();
    let d = &n.doc;
    let (a, b) = d.range();
    let line = d.line_of_byte(b);
    let column = d.text[d.line_range(line).start..b].chars().count() + 1;
    let plural = |n: usize, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "s" });
    let count = if d.has_extra_carets() { plural(d.carets().len(), "cursor") } else if a == b { format!("{}, {}", plural(s.counts.words, "word"), plural(s.counts.chars, "character")) }
        else { let t = &d.text[a..b]; format!("{}, {} selected", plural(t::count_words(t), "word"), plural(t.chars().count(), "character")) };
    let on = &s.set.status;
    let mut r = row().key("status").w_full().h(sizes(s).status).px(sizes(s).frame + 12.0).gap(16.0).center_y().fill(l.panel);
    if on.position { r = r.child(part(s, l, "at", format!("Ln {}, Col {column}", line + 1), &format!("Go to line ({})", os::keys("Ctrl+G")), |s, tx| s.open_goto(tx)).ml(-6.0)); }
    if on.counts { r = r.child(l.note(count).truncate().min_w(0.0)); }
    if on.size { r = r.child(l.note(files::size_text(s.counts.bytes))); }
    match n.meta.path.as_ref().filter(|_| on.path) {
        Some(p) => { let (p, all) = (p.clone(), p.display().to_string()); r = r.child(l.note(&all).key("path").truncate_middle().grow(1.0).min_w(0.0).hover_group().group_color(l.text).role("button").label("Copy the file's path").help(format!("{all}\nClick to copy")).on_press(move |s: &mut App, tx: &mut Tx| { tx.copy(p.to_string_lossy()); s.say("Path copied", Some(tx)) })) }
        None => r = r.child(el().grow(1.0)),
    }
    if on.language { r = r.child(language(s, l, layer)); }
    if on.encoding && n.meta.path.is_some() {
        r = r.child(pick(s, l, layer, MenuKind::Encoding, "Encoding", n.enc.label(), files::Enc::ALL.iter().map(|e| { let e = *e; item(e.label(), "", move |s, tx| { let c = s.cur().crlf; s.save_as_format(e, c, tx) }).radio(n.enc == e) }).collect()))
            .child(pick(s, l, layer, MenuKind::Ends, "Line endings", if n.crlf { "CRLF" } else { "LF" }, [("CRLF (Windows)", true), ("LF (Linux and macOS)", false)].into_iter().map(|(t, crlf)| item(t, "", move |s, tx| { let e = s.cur().enc; s.save_as_format(e, crlf, tx) }).radio(n.crlf == crlf)).collect()));
    }
    if on.zoom && s.set.zoom != 1.0 { r = r.child(part(s, l, "zoom", format!("{:.0}%", s.set.zoom * 100.0), &format!("Back to 100% ({})", os::keys("Ctrl+0")), |s, tx| s.zoom(0.0, tx))); }
    r
}

// Panels
fn ago(t: u64) -> String {
    let m = store::now().saturating_sub(t) / 60;
    match m { 0 => "just now".into(), 1..60 => format!("{m} min ago"), 60..1440 => format!("{} h ago", m / 60), _ => format!("{} d ago", m / 1440) }
}
fn panel(s: &App, cx: &mut Cx<App>, l: &Look) -> El {
    let (w, h) = (cx.window_width(), cx.window_height());
    let card = col().key("card").w(400f32.min(w - 16.0)).max_h(h - top(s) - 56.0).radius(12.0).fill(l.raised).border(1.0, l.line).shadow(8.0, 28.0, Color::BLACK.alpha(0.28)).hit()
        .on_key_preview(|s: &mut App, e, tx| s.pick_key(e, tx)).transition(Transition::offset(24.0, 0.0));
    let card = history(s, card, l);
    el().key("panel").absolute(0.0, top(s)).w_full().h(h - top(s)).child(el().key("away").absolute(0.0, 0.0).w_full().h_full().on_press(move |s: &mut App, tx: &mut Tx| if s.panel == Some(Panel::History) { s.toggle_panel(Panel::History, tx) })).child(card.pin(None, Some(FLOAT), Some(if w < 448.0 { sizes(s).frame } else { sizes(s).frame + FLOAT }), None))
}
fn history(s: &App, card: El, l: &Look) -> El {
    let mut list = col().key("hits").w_full().px(6.0).pb(6.0).min_h(0.0).shrink().scroll(ScrollSpec::default());
    for (i, h) in s.hits.iter().take(200).enumerate() {
        let id = h.id;
        let Some((m, open)) = s.live().find(|n| n.meta.id == id).map(|n| (&n.meta, true)).or_else(|| s.closed.iter().find(|m| m.id == id).map(|m| (m, false))) else { continue };
        let name = m.label();
        let r = col().key(format!("hit-{id}")).w_full().px(10.0).py(7.0).gap(2.0).radius(7.0).fill(if i == s.pick { l.hover } else { l.raised }).hover_fill(l.hover).focusable(true).role("button").label(&name).on_press(move |s: &mut App, tx: &mut Tx| { s.toggle_panel(Panel::History, tx); s.reopen(Some(id), tx) })
            .child(row().w_full().h(16.0).gap(8.0).center_y().child(l.label(&name).grow(1.0).min_w(0.0)).child(l.note(if open { "Open".into() } else { ago(m.closed.unwrap_or(m.edited)) })).children((!open).then(|| if s.doomed == Some(id) { words(l, "Delete for good?", &format!("del-{id}"), move |s, tx| s.delete_closed(id, tx)).h(22.0) } else {
                IconButton::new(&ic::TRASH).variant(IconButtonVariant::GhostMuted).label(format!("Delete {name}")).side(22.0).on_press(move |s: &mut App, _: &mut Tx| s.doomed = Some(id)).build(&l.k).key(format!("del-{id}")).help("Delete for good (Shift+Del)").group_opacity(if i == s.pick { 1.0 } else { 0.0 }, 1.0) })));
        let mut r = r;
        if !h.line.is_empty() {
            let mut line = l.note(&h.line).truncate();
            if h.len > 0 { line = line.text_highlight(TextHighlight::new(h.at..h.at + h.len, l.accent.alpha(0.3))); }
            r = r.child(line);
        }
        list = list.child(r);
    }
    let card = card.child(row().w_full().padding(10.0).child(field(l, &s.query, "history-q", "Search every note", |s| &mut s.query, |s, tx| if let Some(h) = s.hits.get(s.pick) { let id = h.id; s.toggle_panel(Panel::History, tx); s.reopen(Some(id), tx) }, |s, _| s.search()).grow(1.0)));
    let card = if s.hits.is_empty() { card.child(l.note(format!("Nothing matches \u{201c}{}\u{201d}", s.query.text)).px(16.0).pb(18.0)) } else { card.child(list) };
    if s.closed.is_empty() { return card; }
    let n = s.closed.len();
    card.child(row().w_full().px(10.0).py(8.0).border_sides([1.0, 0.0, 0.0, 0.0], l.line).child(words(l, &if s.clear_armed { format!("Delete {n} closed note{} for good?", if n == 1 { "" } else { "s" }) } else { "Clear history".into() }, "clear", |s, tx| s.clear_history(tx))))
}
fn font(s: &App, l: &Look) -> El {
    let pick = row().key("font").hover_group().grow(1.0).min_w(0.0).h(30.0).px(10.0).gap(8.0).center_y().radius(6.0).border(1.0, l.line).hover_border(l.faint).hover_fill(l.hover).role("button").label("Font").expanded(s.font_list).focusable(true).on_press(|s: &mut App, tx: &mut Tx| s.toggle_fonts(tx))
        .child(l.label(&s.set.font).grow(1.0).min_w(0.0)).child(rune::icon(if s.font_list { &ic::UP } else { &ic::DOWN }, 14.0).color(l.muted).group_color(l.text));
    let top = row().w_full().gap(4.0).center_y().child(pick).child(l.icon(&ic::MINUS, "Smaller text", "", false, |s, tx| s.font_size(-1.0, tx)).key("font-less"))
        .child(l.label(format!("{:.0}", s.set.font_size)).w(20.0)).child(l.icon(&ic::PLUS, "Larger text", "", false, |s, tx| s.font_size(1.0, tx)).key("font-more"));
    let mut drop = col().key("font-drop").w_full().animated_height_auto(s.font_list, SLIDE);
    if s.font_list {
        let q = s.font_q.text.trim().to_lowercase();
        let found = s.fonts.iter().filter(|f| f.to_lowercase().contains(&q)).take(40);
        let list = found.fold(col().key("fonts").w_full().max_h(190.0).scroll(ScrollSpec::default()), |c, f| {
            let (name, on) = (f.clone(), *f == s.set.font);
            c.child(row().key(format!("font-{f}")).w_full().h(30.0).px(10.0).center_y().radius(6.0).fill(if on { l.sel } else { l.raised }).hover_fill(l.hover).role("radio").checked(on).label(f).focusable(true)
                .on_press(move |s: &mut App, tx: &mut Tx| { s.set.font = name.clone(); s.mark_settings(tx) }).child(l.label(f).font(TextStyle { family: Family::intern(f), ..l.k.ty.body })))
        });
        drop = drop.child(col().key("font-box").w_full().pt(6.0).gap(4.0).transition(Transition::opacity()).child(field(l, &s.font_q, "font-q", "Search fonts", |s| &mut s.font_q, |_, _| {}, |_, _| {})).child(list));
    }
    col().w_full().child(top).child(drop)
}

/// Accent swatches, each in the exact shade this theme will show, and a box for any other colour.
fn accent(s: &App, windows: [u8; 3], dark: bool, l: &Look) -> El {
    let t = s.theme(dark);
    let shade = |h: [u8; 3]| c(&t.with_accent(h).accent);
    let all = [("Theme's own", "", c(&t.accent)), (os::NAME, "windows", shade(windows))].into_iter().chain(crate::themes::ACCENTS.iter().map(|(n, h)| (*n, *h, shade(crate::themes::hex(h).unwrap_or_default()))));
    let row_of = all.fold(row().w_full().flex_wrap().gap(4.0).center_y(), |r, (name, v, colour)| {
        let on = s.set.accent == v;
        r.child(el().key(format!("accent-{name}")).size(26.0, 26.0).center().radius(13.0).border(2.0, if on { l.text } else { l.raised }).hover_fill(l.hover).role("radio").checked(on).focusable(true).label(name).help(name).hover_group().press_scale(0.94)
            .on_press(move |s: &mut App, tx: &mut Tx| { s.set.accent = v.into(); s.accent_q = TextEdit::new(""); s.mark_settings(tx) })
            .child(el().size(16.0, 16.0).radius(8.0).fill(colour).group_scale(1.15)))
    });
    let take = |s: &mut App, tx: &mut Tx| if let Some(h) = crate::themes::hex(&s.accent_q.text) { s.set.accent = crate::themes::show(h); s.mark_settings(tx) };
    row_of.child(field(l, &s.accent_q, "accent-q", "#hex", |s| &mut s.accent_q, take, take).w(84.0))
}
pub const TAGLINE: &str = "Room for every thought.";
pub const SUBTITLE: &str = "A fast, light notepad for notes, code and quick thoughts.";
const HOME: &str = "https://github.com/TriptoAfsin/tPad";
/// The icon, drawn by `scripts/icon.py`.
fn mark() -> &'static rune::Pixels {
    static MARK: std::sync::OnceLock<rune::Pixels> = std::sync::OnceLock::new();
    MARK.get_or_init(|| rune::Pixels::from_rgba(128, 128, include_bytes!("../../assets/tpad-128.rgba").to_vec()))
}
/// Every shortcut, as F1 shows them.
pub const KEYS: &[(&str, &[(&str, &str)])] = &[
    ("Notes", &[("New note", "Ctrl+T"), ("New note from selection", "Ctrl+Shift+N"), ("Close note", "Ctrl+W"), ("Reopen closed note", "Ctrl+Shift+T"), ("Next or previous note", "Ctrl+Tab"), ("Note 1 to 8, or the last", "Ctrl+1"),
        ("Move a tab left or right", "Ctrl+Shift+PageUp"), ("Rename", "F2"), ("Pin or unpin", "Ctrl+Shift+P"), ("Duplicate note", "Ctrl+Shift+D"), ("Search every note", "Ctrl+Shift+F"), ("Open file", "Ctrl+O"), ("Save to file", "Ctrl+S"), ("Save as", "Ctrl+Shift+S")]),
    ("Editing", &[("Undo", "Ctrl+Z"), ("Redo", "Ctrl+Y"), ("Find", "Ctrl+F"), ("Replace", "Ctrl+H"), ("Next match", "F3"), ("Go to line", "Ctrl+G"), ("Select line", "Ctrl+L"), ("Duplicate line", "Ctrl+D"), ("Delete line", "Ctrl+Shift+K"), ("Move line", "Alt+Up"), ("Comment lines", "Ctrl+/"), ("Select next match", "Ctrl+J"), ("Cursor above or below", "Ctrl+Alt+Up"),
        ("UPPERCASE", "Ctrl+Shift+U"), ("lowercase", "Ctrl+U"), ("Insert date and time", "F5"), ("Search Google", "Ctrl+E"), ("Copy as code block", "Ctrl+Shift+C"), ("Format JSON", "Ctrl+Shift+J")]),
    ("Markdown", &[("Bold", "Ctrl+B"), ("Italic", "Ctrl+I"), ("Link", "Ctrl+K"), ("Task on or off", "Ctrl+Enter")]),
    ("Window", &[("Right-click menu", "Shift+F10"), ("Tabs or shelf", "Ctrl+Shift+E"), ("Split the window", "Ctrl+\\"), ("Compare", "F8"), ("Next change", "F7"), ("Move between notes and tabs", "F6"), ("Settings", "Ctrl+,"), ("Always on top", "Ctrl+Shift+A"), ("Word wrap", "Alt+Z"), ("Zoom in", "Ctrl+="), ("Zoom out", "Ctrl+-"), ("Zoom back to normal", "Ctrl+0"), ("Full screen", "F11"), ("This list", "F1")]),
];

// Menus
fn item(name: impl Into<String>, keys: &str, f: impl Fn(&mut App, &mut Tx) + 'static) -> MenuItem {
    let name = name.into();
    let mut m = MenuItem::new(name.clone()).on_select_tx(move |s: &mut App, tx| { s.menu = None; f(s, tx) });
    if let Some(i) = ic::for_menu(&name) { m = m.icon(i); }
    if let Some(k) = name.chars().find(|c| c.is_alphanumeric()) { m = m.access_key(k); }
    if keys.is_empty() { m } else { m.shortcut(os::keys(keys)) }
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
/// Menus fade in from a touch smaller, out of the pointer. The kit's own just appear.
fn appear(e: El) -> El { e.transition(Transition { insertion: Effect::opacity(0.0), removal: Effect::opacity(0.0), springs: SpringPair::new(Spring::new(0.14, 0.0), Spring::new(0.12, 0.0)), ..Transition::identity() }) }
/// The question before a tab closes.
fn ask(s: &App, q: &Asking, l: &Look, layer: &mut Vec<El>) {
    let one = if let [id] = q.ids[..] { s.ix(id).map(|i| &s.notes[i]) } else { None };
    let n = q.ids.len();
    let rest = n - q.files - q.private;
    let (title, body) = match one {
        Some(x) if q.files > 0 => (format!("Save changes to {}?", x.title()), "If you don't, the file stays as it was. tPad keeps your version in history.".to_string()),
        Some(_) if q.private > 0 => ("Close this private note?".into(), "tPad isn't remembering it, so closing it deletes the text. You can keep it in history instead.".into()),
        Some(x) => (format!("Close {}?", x.title()), format!("It isn't saved as a file. It stays in history, and {} brings it back.", os::keys("Ctrl+Shift+T"))),
        None => {
            let mut says = vec![];
            if q.files > 0 { says.push(format!("{} unsaved changes.", if q.files == 1 { "1 file has".into() } else { format!("{} files have", q.files) })); }
            if q.private > 0 { says.push(format!("{} deleted, because tPad isn't remembering {}.", if q.private == 1 { "1 private note is".into() } else { format!("{} private notes are", q.private) }, if q.private == 1 { "it" } else { "them" })); }
            if rest > 0 { says.push(if q.files + q.private > 0 { "The rest stay in history.".into() } else { "They stay in history, and you can undo this.".into() }); }
            (format!("Close {n} notes?"), says.join(" "))
        }
    };
    let (save, close) = if q.files > 0 { (Some(if q.files > 1 { "Save all" } else { "Save" }), "Don't save") } else if q.private > 0 { (Some("Keep in history"), if n > 1 { "Close them" } else { "Close" }) } else if n == 1 { (Some("Save as\u{2026}"), "Close") } else { (None, "Close them") };
    // Enter takes the answer that loses nothing.
    let safe = q.files + q.private > 0;
    let b = |name: &str, main: bool, a: Answer| {
        let key = if main { "ask-yes" } else { match a { Answer::Cancel => "ask-cancel", Answer::Save => "ask-save", Answer::Close => "ask-close" } };
        if !main { return words(l, name, key, move |s, tx| s.answer(a, tx)).h(32.0).px(14.0); }
        row().key(key).h(32.0).px(14.0).center().radius(6.0).fill(l.accent).hover_fill(l.accent.mix(l.text, 0.12)).press_scale(0.97).role("button").label(name).focusable(true).on_press(move |s: &mut App, tx: &mut Tx| s.answer(a, tx)).child(l.label(name).color(l.k.c.text_contrast))
    };
    let mut foot = row().w_full().gap(8.0).center_y();
    if !safe { foot = foot.child(words(l, "Don't ask again", "ask-less", |s, tx| s.ask_less(tx)).h(32.0)); }
    foot = foot.child(el().grow(1.0)).child(b("Cancel", false, Answer::Cancel));
    if safe { foot = foot.child(b(close, false, Answer::Close)); if let Some(t) = save { foot = foot.child(b(t, true, Answer::Save)); } }
    else { if let Some(t) = save { foot = foot.child(b(t, false, Answer::Save)); } foot = foot.child(b(close, true, Answer::Close)); }
    let inside = col().w_full().px(20.0).py(18.0).gap(8.0).child(settings::strong(l, &title, 15.0).wrap()).child(l.note(body).wrap()).child(el().h(8.0)).child(foot);
    Dialog::alert("ask", title).header(false).open(true).width(460.0).fit().child(inside).on_close_tx(|s: &mut App, tx| s.answer(Answer::Cancel, tx)).build(&l.k, layer);
}
fn menu(s: &App, m: &OpenMenu, l: &Look, layer: &mut Vec<El>) {
    let mut b = Menu::new("menu").at(m.at.0, m.at.1).open(true).min_width(248.0).label("Menu").on_close_tx(|s: &mut App, tx| { s.menu = None; s.focus_editor(tx) });
    match m.kind {
        MenuKind::Language | MenuKind::Encoding | MenuKind::Ends | MenuKind::More => return,
        MenuKind::Closed(id) => b = b.item(item("Reopen", "", move |s, tx| s.reopen(Some(id), tx))).separator().item(item("Delete for good", "", move |s, tx| s.delete_closed(id, tx))),
        MenuKind::Tab(id) => {
            let Some(n) = s.ix(id).map(|i| &s.notes[i]) else { return };
            b = b.item(item("New note", "Ctrl+T", |s, tx| { s.new_note("", tx); })).separator();
            b = b.item(item("Rename", "F2", move |s, tx| s.rename_start(id, tx))).item(item(if n.meta.pinned { "Unpin" } else { "Pin" }, "Ctrl+Shift+P", move |s, tx| s.pin(id, tx))).item(item("Duplicate", "Ctrl+Shift+D", move |s, tx| s.duplicate(id, tx)));
            if let Some(p) = n.meta.path.clone() {
                let q = p.clone();
                b = b.separator().item(item("Copy path", "", move |_, tx| tx.copy(p.to_string_lossy()))).item(item(os::SHOW_FILE, "", move |s, tx| if tx.reveal_path(&q).is_err() { s.say("Couldn't show the file", Some(tx)) }));
            }
            b = b.separator().item(item("Open beside", "", move |s, tx| s.open_beside(id, tx)));
            if id != s.active { b = b.item(item("Compare with current note", "", move |s, tx| s.compare_with(id, tx))); }
            if id == s.active && n.meta.dirty { b = b.item(item("Compare with saved file", "F8", |s, tx| s.compare_saved(tx))); }
            b = b.separator().item(item("Close", "Ctrl+W", move |s, tx| s.close_ask(vec![id], tx)));
            let (right, left) = if s.set.shelf { ("Close those below", "Close those above") } else { ("Close to the right", "Close to the left") };
            let all = if s.live().any(|n| n.meta.pinned) { "Close all but pinned" } else { "Close all" };
            for (name, key, g) in [("Close others", 'o', Group::Others), (right, 'r', Group::Right), (left, 'l', Group::Left), (all, 'a', Group::All)] {
                if !s.group(id, g).is_empty() { b = b.item(item(name, "", move |s, tx| { let v = s.group(id, g); s.close_ask(v, tx) }).access_key(key)); }
            }
            if !s.closed.is_empty() { b = b.separator().item(item("Reopen closed note", "Ctrl+Shift+T", |s, tx| s.reopen(None, tx)).access_key('e')); }
        }
        MenuKind::Editor => b = editor_menu(s, m, l, b),
    }
    let _ = b.build(&l.k, layer);
}
fn editor_menu(s: &App, m: &OpenMenu, l: &Look, mut b: Menu) -> Menu {
    if let Some(sp) = &m.spelling {
        for f in &sp.fixes { let (f2, r) = (f.clone(), sp.range.clone()); b = b.item(item(f, "", move |s, tx| { s.edit(r.clone(), &f2, None, tx); s.focus_editor(tx) }).icon(&ic::SPELL)); }
        if sp.fixes.is_empty() { b = b.group_label("No suggestions"); }
        let w = sp.word.clone();
        b = b.item(item("Add to dictionary", "", move |s, tx| { rune::spell::learn(&w); s.focus_editor(tx) })).separator();
    }
    let top: Vec<_> = s.set.menu.top.iter().filter_map(|n| builder::find(n)).filter(|p| builder::usable(s, p)).filter_map(|p| Some((p, p.act?))).take(builder::MOST).collect();
    if !top.is_empty() { b = b.custom(top.iter().fold(row().w_full().px(6.0).py(2.0).gap(4.0), |r, (p, f)| { let f = *f; r.child(l.icon(ic::for_menu(p.name).unwrap_or(&ic::LINES), p.name, p.keys, false, move |s, tx| { s.menu = None; f(s, tx) }).key(p.name)) })).separator(); }
    if let Some(u) = m.link.clone() {
        let v = u.clone();
        b = b.item(item("Open link", "", move |s, tx| if tx.open_url(&u).is_err() { s.say("Couldn't open that link", Some(tx)) })).item(item("Copy link", "", move |_, tx| tx.copy(&*v))).separator();
    }
    // The rows in the order settings has them. A line shows only between two rows that do.
    let (mut first, mut line) = (true, false);
    for name in &s.set.menu.rows {
        if name == builder::LINE { line = true; continue; }
        for x in builder::find(name).filter(|p| builder::usable(s, p)).map_or(vec![], |p| rows(s, m, p)) {
            if line && !first { b = b.separator(); }
            (first, line) = (false, false);
            b = b.item(x);
        }
    }
    // A menu with nothing in it would have no way back.
    if first && top.is_empty() { b = rows(s, m, builder::find("Customise this menu").unwrap()).into_iter().fold(b, |b, x| b.item(x)); }
    b
}
/// What one piece of the menu puts in it.
fn rows(s: &App, m: &OpenMenu, p: &builder::Part) -> Vec<MenuItem> {
    let n = s.cur();
    if let Some(f) = p.act {
        let name = match p.name { "Pin note" if n.meta.pinned => "Unpin note", "Don't remember this note" if n.temp => "Remember this note", x => x };
        let x = item(name, p.keys, f);
        return vec![match p.name { "Cut" | "Print" => x.access_key('t'), "Customise this menu" => x.access_key('u'), _ => x }];
    }
    match p.name {
        "Copy as" => vec![sub(m, "Copy as", vec![
                item("Code block", "Ctrl+Shift+C", |s, tx| { let n = s.cur(); let l = if n.prose() { "" } else { n.lang() }; tx.copy(t::code_block(n.doc.selected(), l)) }),
                item("One line", "", |s, tx| tx.copy(t::one_line(s.cur().doc.selected()))), item("JSON string", "", |s, tx| tx.copy(t::json_string(s.cur().doc.selected())))])],
        "Change case" => vec![sub(m, "Change case", vec![tool("UPPERCASE", false, |x| x.to_uppercase()).shortcut("Ctrl+Shift+U"), tool("lowercase", false, |x| x.to_lowercase()).shortcut("Ctrl+U"), tool("Title Case", false, t::title), tool("camelCase", false, t::camel), tool("snake_case", false, t::snake), tool("kebab-case", false, t::kebab)])],
        "Lines" => vec![sub(m, "Lines", vec![tool("Sort", true, t::sort), tool("Reverse", true, t::reverse), tool("Remove duplicates", true, t::dedupe), tool("Remove blank lines", true, t::drop_blank), tool("Trim line ends", true, t::trim_ends), tool("Join into one", true, t::join)])],
        "Convert" => vec![sub(m, "Convert", vec![attempt("Format JSON", t::json_format).shortcut("Ctrl+Shift+J"), attempt("Minify JSON", t::json_minify), tool("Encode Base64", false, t::b64_encode), attempt("Decode Base64", t::b64_decode), tool("Encode for URL", false, t::url_encode), attempt("Decode from URL", t::url_decode)])],
        "Markdown" => vec![sub(m, "Markdown", vec![item("Bold", "Ctrl+B", |s, tx| s.wrap("**", tx)), item("Italic", "Ctrl+I", |s, tx| s.wrap("*", tx)), item("Code", "", |s, tx| s.wrap("`", tx)), item("Link", "Ctrl+K", |s, tx| s.link(tx)), tool("Quote", true, t::quote), tool("Checklist", true, t::checklist).shortcut("Ctrl+Enter")])],
        "Language" => vec![sub(m, "Language", languages(s))],
        "Open recent" => {
            let mut all: Vec<MenuItem> = s.recent().into_iter().map(|(name, p)| item(name, "", move |s, tx| s.open_path(&p, tx))).collect();
            all.push(item("Clear this list", "", |s, tx| { s.set.recent.clear(); s.mark_settings(tx) }));
            vec![sub(m, "Open recent", all)]
        }
        "Compare" => {
            let mut all = vec![item("Compare with clipboard", "", |s, tx| s.compare_clipboard(tx))];
            if n.meta.dirty { all.push(item("Compare with saved file", "F8", |s, tx| s.compare_saved(tx))); }
            all
        }
        _ => vec![],
    }
}
