//! Settings > Right-click menu: the menu drawn as it looks and edited in place. Every piece has a place worked out from one
//! layout, so the others make room while one is dragged and everything glides to where it ends up.
use super::*;
use crate::store::MenuSet;
use rune::{Cursor, Key, KeyEvent};

/// Something the right-click menu can hold. Those with an action can also be an icon at the top; the rest open a list or are two rows.
pub struct Part { pub name: &'static str, pub keys: &'static str, when: When, pub act: Option<fn(&mut App, &mut Tx)> }
#[derive(Clone, Copy, PartialEq)]
enum When { Always, Selected, Nothing, Text }
const fn part(name: &'static str, keys: &'static str, when: When, act: Option<fn(&mut App, &mut Tx)>) -> Part { Part { name, keys, when, act } }
/// A line between rows, as settings keeps it.
pub const LINE: &str = "-";
pub const PARTS: [Part; 20] = [
    part("Cut", "Ctrl+X", When::Selected, Some(|s, tx| { s.cut(tx); s.focus_editor(tx) })),
    part("Copy", "Ctrl+C", When::Selected, Some(|s, tx| { tx.copy(s.cur().doc.selected()); s.focus_editor(tx) })),
    part("Paste", "Ctrl+V", When::Always, Some(|s, tx| { s.paste(tx); s.focus_editor(tx) })),
    part("Select all", "Ctrl+A", When::Text, Some(|s, tx| { let d = &mut s.cur_mut().doc; let n = d.text.len(); d.set_selection(0, n); tx.request_poll(); s.focus_editor(tx) })),
    part("Search Google", "Ctrl+E", When::Selected, Some(|s, tx| s.google(tx))),
    part("New note from selection", "Ctrl+Shift+N", When::Selected, Some(|s, tx| { let t = s.cur().doc.selected().to_string(); s.new_note(&t, tx); })),
    part("Copy as", "", When::Selected, None), part("Change case", "", When::Selected, None), part("Lines", "", When::Text, None), part("Convert", "", When::Text, None), part("Markdown", "", When::Selected, None),
    part("Comment lines", "Ctrl+/", When::Nothing, Some(|s, tx| { s.comment(tx); s.focus_editor(tx) })),
    part("Open recent", "", When::Nothing, None),
    part("Print", "", When::Nothing, Some(|s, tx| s.print(tx))),
    part("Compare", "", When::Nothing, None),
    part("Insert date and time", "F5", When::Nothing, Some(|s, tx| { let (a, z) = s.cur().doc.range(); s.edit(a..z, &date_time(), None, tx); s.focus_editor(tx) })),
    part("Language", "", When::Nothing, None),
    part("Pin note", "Ctrl+Shift+P", When::Nothing, Some(|s, tx| s.pin(s.active, tx))),
    part("Don't remember this note", "", When::Nothing, Some(|s, tx| { let on = !s.cur().temp; s.set_temp(s.active, on, tx) })),
    part("Customise this menu", "", When::Nothing, Some(|s, tx| if s.panel != Some(Panel::Menu) { s.toggle_panel(Panel::Menu, tx) })),
];
pub fn find(name: &str) -> Option<&'static Part> { PARTS.iter().find(|p| p.name == name && (name != "Print" || os::PRINTS)) }
/// Whether it can do anything right now. What can't is left out of the menu.
pub fn usable(s: &App, p: &Part) -> bool {
    let n = s.cur();
    let (a, z) = n.doc.range();
    let (some, any) = (a != z, !n.doc.text.is_empty());
    (match p.when { When::Always => true, When::Selected => some, When::Nothing => !some, When::Text => any }) && match p.name {
        "Comment lines" => lang::comment(n.lang()).is_some(), "Open recent" => !s.set.recent.is_empty(), "Print" | "Compare" => any, "Don't remember this note" => n.meta.path.is_none(), _ => true,
    }
}

/// One piece of the menu. Lines all have the same name, so each also has a number.
#[derive(Clone, Debug, PartialEq)]
struct Tag { key: String, name: String }
#[derive(Clone, Debug)]
struct Tags { top: Vec<Tag>, rows: Vec<Tag> }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum To { Top(usize), Row(usize), Out }
/// The piece being dragged: where the pointer is, and where on the piece it took hold.
#[derive(Clone, Debug)]
pub struct Held { key: String, x: f32, y: f32, grab: (f32, f32), from: (f32, f32) }

fn tags(m: &MenuSet) -> Tags {
    let (mut seen, mut lines) = (vec![], 0);
    let mut tag = |n: &String, top: bool| {
        if n == LINE && !top { lines += 1; return Some(Tag { key: format!("line-{lines}"), name: n.clone() }); }
        let p = find(n)?;
        if seen.contains(&p.name) || top && p.act.is_none() { return None; }
        seen.push(p.name);
        Some(Tag { key: n.clone(), name: n.clone() })
    };
    Tags { top: m.top.iter().filter_map(|n| tag(n, true)).collect(), rows: m.rows.iter().filter_map(|n| tag(n, false)).collect() }
}
impl Tags {
    /// What isn't in the menu, in the usual order, with a line to add at the head.
    fn out(&self) -> Vec<Tag> {
        let has = |n: &str| self.top.iter().chain(&self.rows).any(|t| t.name == n);
        std::iter::once(Tag { key: "line-new".into(), name: LINE.into() }).chain(PARTS.iter().filter(|p| find(p.name).is_some() && !has(p.name)).map(|p| Tag { key: p.name.into(), name: p.name.into() })).collect()
    }
    fn place(&self, key: &str) -> To {
        if let Some(i) = self.top.iter().position(|t| t.key == key) { To::Top(i) } else if let Some(i) = self.rows.iter().position(|t| t.key == key) { To::Row(i) } else { To::Out }
    }
    /// Takes a piece from where it is and puts it at `to`, counted without it.
    fn moved(mut self, key: &str, to: To) -> Tags {
        let t = Tag { key: key.into(), name: if key.starts_with("line-") { LINE.into() } else { key.into() } };
        self.top.retain(|t| t.key != key); self.rows.retain(|t| t.key != key);
        match to { To::Top(i) => self.top.insert(i.min(self.top.len()), t), To::Row(i) => self.rows.insert(i.min(self.rows.len()), t), To::Out => {} }
        self
    }
    fn set(&self) -> MenuSet { let names = |v: &[Tag]| v.iter().map(|t| t.name.clone()).collect(); MenuSet { top: names(&self.top), rows: names(&self.rows) } }
}

const MENU: f32 = 284.0;
const PAD: f32 = 6.0;
const ROW: f32 = 26.0;
const RULE: f32 = 12.0;
const CELL: (f32, f32) = (34.0, 30.0);
/// Where the rows begin, under the icons and their line.
const ROWS: f32 = PAD + CELL.1 + 10.0;
/// How many icons fit side by side.
pub const MOST: usize = 7;
/// The column beside the menu, at its widest and its narrowest.
const SIDE: (f32, f32) = (308.0, 276.0);
const GAP: f32 = 24.0;
/// The card that says what is picked, above the pieces that aren't in the menu.
const CARD: f32 = 124.0;
const HEAD: f32 = 32.0;
const SPARE: f32 = 28.0;

fn high(t: &Tag) -> f32 { if t.name == LINE { RULE } else { ROW } }
fn tall(t: &Tags) -> f32 { ROWS + t.rows.iter().map(high).sum::<f32>() + PAD }
/// Where each piece goes: x, y, width, height. `low` puts the spare ones under the menu, for a narrow window, and `side` is how wide they are.
fn lay(t: &Tags, low: bool, side: f32) -> Vec<(Tag, To, [f32; 4])> {
    let mut all: Vec<_> = t.top.iter().enumerate().map(|(i, t)| (t.clone(), To::Top(i), [PAD + i as f32 * (CELL.0 + 4.0), PAD, CELL.0, CELL.1])).collect();
    let mut y = ROWS;
    for (i, t) in t.rows.iter().enumerate() { all.push((t.clone(), To::Row(i), [PAD, y, MENU - 2.0 * PAD, high(t)])); y += high(t); }
    let (x, y) = spare(t, low);
    all.extend(t.out().into_iter().enumerate().map(|(i, t)| (t, To::Out, [x, y + HEAD + i as f32 * SPARE, side, SPARE])));
    all
}
fn spare(t: &Tags, low: bool) -> (f32, f32) { if low { (0.0, tall(t) + 16.0) } else { (MENU + GAP, CARD + 16.0) } }
/// Where the piece would land with the pointer here. `t` is the menu without it.
fn aim(t: &Tags, name: &str, x: f32, y: f32) -> To {
    if !(-24.0..MENU + GAP * 0.5).contains(&x) || !(-24.0..tall(t) + 24.0).contains(&y) { return To::Out; }
    if y < ROWS - 5.0 && t.top.len() < MOST && find(name).is_some_and(|p| p.act.is_some()) { return To::Top((((x - PAD) / (CELL.0 + 4.0)).floor().max(0.0) as usize).min(t.top.len())); }
    let mut top = ROWS;
    To::Row(t.rows.iter().take_while(|t| { let mid = top + high(t) * 0.5; top += high(t); mid < y }).count())
}

impl App {
    fn held_to(&self, h: &Held) -> (Tags, To) {
        let t = tags(&self.set.menu).moved(&h.key, To::Out);
        let to = aim(&t, if h.key.starts_with("line-") { LINE } else { &h.key }, h.x, h.y);
        (t.moved(&h.key, to), to)
    }
    /// Moves a piece and keeps it picked. Lines are numbered from the top, so a moved one can get another number.
    pub fn menu_put(&mut self, key: &str, to: To, tx: &mut Tx) {
        let t = tags(&self.set.menu).moved(key, to);
        self.set.menu = t.set();
        let now = tags(&self.set.menu);
        self.picked = match to { To::Top(i) => now.top.get(i.min(now.top.len().saturating_sub(1))), To::Row(i) => now.rows.get(i.min(now.rows.len().saturating_sub(1))), To::Out => None }.map(|t| t.key.clone());
        if let Some(k) = &self.picked { tx.focus_when_shown(format!("part-{k}"), false); }
        self.mark_settings(tx);
    }
    /// One place up or down, or left or right among the icons.
    fn menu_step(&mut self, key: &str, back: bool, tx: &mut Tx) {
        let t = tags(&self.set.menu);
        let step = |i: usize, n: usize| if back { i.checked_sub(1) } else { (i + 1 < n).then_some(i + 1) };
        let to = match t.place(key) { To::Top(i) => step(i, t.top.len()).map(To::Top), To::Row(i) => step(i, t.rows.len()).map(To::Row), To::Out => None };
        if let Some(to) = to { self.menu_put(key, to, tx) }
    }
    fn menu_drag(&mut self, key: &str, from: (f32, f32), d: &rune::Drag, tx: &mut Tx) {
        match d.phase {
            rune::Phase::Move if self.held.is_some() || d.dx.hypot(d.dy) > 4.0 => {
                let h = self.held.get_or_insert_with(|| Held { key: key.into(), x: 0.0, y: 0.0, grab: (d.start_x, d.start_y), from: (from.0 + d.start_x, from.1 + d.start_y) });
                (h.x, h.y) = (h.from.0 + d.dx, h.from.1 + d.dy);
            }
            rune::Phase::Up => if let Some(h) = self.held.take() && !d.cancelled && !d.escaped { let to = self.held_to(&h).1; self.menu_put(&h.key, to, tx) },
            _ => {}
        }
    }
    fn menu_key(&mut self, key: &str, e: &KeyEvent, tx: &mut Tx) -> bool {
        let t = tags(&self.set.menu);
        let (back, arrow) = (matches!(e.key, Key::Up | Key::Left), matches!(e.key, Key::Up | Key::Left | Key::Down | Key::Right));
        if arrow && e.mods.alt { self.menu_step(key, back, tx); return true; }
        if arrow {
            let all: Vec<Tag> = t.top.iter().chain(&t.rows).cloned().chain(t.out()).collect();
            let Some(i) = all.iter().position(|t| t.key == key) else { return false };
            if let Some(n) = if back { i.checked_sub(1) } else { Some(i + 1) }.and_then(|i| all.get(i)) { tx.focus(format!("part-{}", n.key), true); }
            return true;
        }
        if matches!(e.key, Key::Delete | Key::Backspace) && t.place(key) != To::Out { self.menu_put(key, To::Out, tx); return true; }
        false
    }
}

/// How a piece looks: an icon at the top, a row of the menu, or a spare one waiting beside it.
fn piece(s: &App, l: &Look, t: &Tag, to: To, at: (f32, f32), rect: [f32; 4], held: bool) -> El {
    let [x, y, w, h] = rect;
    let (line, p) = (t.name == LINE, find(&t.name));
    let name = if line { "Divider" } else { &t.name };
    let picked = held || s.held.is_none() && to != To::Out && s.picked.as_ref() == Some(&t.key);
    let icon = |size: f32| rune::icon(if line { &ic::BLANK } else { ic::for_menu(&t.name).unwrap_or(&ic::LINES) }, size).color(if to == To::Out { l.muted } else { l.text });
    let mut e = row().key(format!("part-{}", t.key)).absolute(0.0, 0.0).size(w, h).center_y().radius(6.0).hover_group().cursor(if held { Cursor::Grabbing } else { Cursor::Grab });
    e = match to {
        To::Top(_) => e.center().child(icon(16.0)),
        To::Row(_) if line && !held => e.px(4.0).child(el().grow(1.0).h(1.0).fill(l.line)),
        _ => e.px(8.0).gap(10.0).child(icon(15.0)).child(l.label(name).color(if to == To::Out { l.muted } else { l.text }).group_color(l.text).grow(1.0).min_w(0.0))
            .child(if to == To::Out { rune::icon(&ic::PLUS, 14.0).color(l.accent) } else if let Some(p) = p.filter(|p| p.act.is_some()) { l.note(os::keys(p.keys)).color(l.faint) } else { l.note("\u{203a}").color(l.faint) }),
    };
    e = if held { e.fill(l.hover).border(1.0, l.accent).raise() } else if picked { e.fill(l.hover).border(1.5, l.accent) } else { e.hover_fill(l.hover) };
    let (k, k2, k3, out) = (t.key.clone(), t.key.clone(), t.key.clone(), to == To::Out);
    let help = if out { format!("{name}: click to add, or drag it in") } else { format!("{name}: drag to move, click for options") };
    let e = e.role("button").label(name).focusable(true)
        .on_press(move |s: &mut App, tx: &mut Tx| if out { let n = tags(&s.set.menu).rows.len(); s.menu_put(&k, To::Row(n), tx) } else { s.picked = if s.picked.as_ref() == Some(&k) { None } else { Some(k.clone()) } })
        .on_drag(move |s: &mut App, d: &mut rune::Drag, tx| s.menu_drag(&k2, at, d, tx))
        .on_key(move |s: &mut App, e, tx| s.menu_key(&k3, e, tx));
    let e = if s.held.is_some() { e } else { e.help(help) };
    e.offset(x, y).offset_motion(if held { Anim::INSTANT } else { SLIDE.into() })
}
/// What is picked and what can be done with it, or how the whole thing works.
fn card(s: &App, l: &Look, t: &Tags, side: f32) -> El {
    let c = col().key("menu-card").w(side).h(CARD).px(14.0).py(12.0).gap(4.0).radius(12.0).fill(l.panel).border(1.0, l.line);
    let Some(k) = s.picked.clone().filter(|k| t.place(k) != To::Out) else {
        let usual = s.set.menu == MenuSet::default();
        return c.child(settings::strong(l, "This is your menu", 13.0)).child(l.note("Drag a row to move it, or drag it out to remove it. Drop it in the strip at the top to make it an icon.").wrap()).child(el().grow(1.0))
            .children((!usual).then(|| row().child(words(l, "Back to the usual menu", "menu-reset", |s, tx| { s.set.menu = MenuSet::default(); s.picked = None; s.mark_settings(tx) }))));
    };
    let (place, p) = (t.place(&k), find(&k));
    let when = match p.map(|p| p.when) { None => "Splits the menu into groups.", Some(When::Always) => "Always shown.", Some(When::Selected) => "Shown when text is selected.", Some(When::Nothing) => "Shown when no text is selected.", Some(When::Text) => "Shown when the note has text." };
    let (top, i, n) = match place { To::Top(i) => (true, i, t.top.len()), To::Row(i) => (false, i, t.rows.len()), To::Out => unreachable!() };
    let b = |name: &str, key: &str, f: Box<dyn Fn(&mut App, &mut Tx)>| words(l, name, key, f);
    let mut r = row().gap(6.0);
    if i > 0 { let k = k.clone(); r = r.child(b(if top { "Left" } else { "Up" }, "menu-back", Box::new(move |s, tx| s.menu_step(&k, true, tx)))); }
    if i + 1 < n { let k = k.clone(); r = r.child(b(if top { "Right" } else { "Down" }, "menu-on", Box::new(move |s, tx| s.menu_step(&k, false, tx)))); }
    if top { let k = k.clone(); r = r.child(b("Show as row", "menu-row-it", Box::new(move |s, tx| s.menu_put(&k, To::Row(0), tx)))); }
    else if t.top.len() < MOST && p.is_some_and(|p| p.act.is_some()) { let (k, n) = (k.clone(), t.top.len()); r = r.child(b("Show as icon", "menu-icon-it", Box::new(move |s, tx| s.menu_put(&k, To::Top(n), tx)))); }
    let name = if p.is_some() { k.clone() } else { "Divider".into() };
    r = r.child(b("Remove", "menu-out", Box::new(move |s, tx| s.menu_put(&k, To::Out, tx))));
    c.child(row().w_full().child(settings::strong(l, &name, 13.0).grow(1.0).min_w(0.0))).child(l.note(when).wrap()).child(el().grow(1.0)).child(r)
}
pub fn page(s: &App, l: &Look, width: f32) -> El {
    let side = (width - MENU - GAP).min(SIDE.0);
    let low = side < SIDE.1;
    // In a narrow window the card sits above the menu, and everything else under it.
    let (side, down) = if low { (width.clamp(MENU, SIDE.0), CARD + 16.0) } else { (side, 0.0) };
    let now = tags(&s.set.menu);
    // While one is dragged, everything is drawn as it would be after the drop.
    let t = s.held.as_ref().map_or_else(|| now.clone(), |h| s.held_to(h).0);
    let (sx, sy) = spare(&t, low);
    let menu = el().key("menu-sheet").absolute(0.0, down).size(MENU, tall(&t)).radius(12.0).fill(l.raised).border(1.0, if s.held.is_some() { l.accent } else { l.line });
    let strip = row().key("menu-strip").absolute(PAD, down + PAD).size(MENU - 2.0 * PAD, CELL.1).center().radius(7.0).fill(l.panel).children(t.top.is_empty().then(|| l.note("Drop here to show as an icon").color(l.faint)));
    let card = card(s, l, &now, side).absolute(if low { 0.0 } else { sx }, 0.0);
    let mut all = lay(&t, low, side);
    let high = all.iter().map(|p| p.2[1] + p.2[3]).fold(tall(&t), f32::max);
    // Always in the same order, so that moving one never rebuilds another.
    all.sort_by(|a, b| a.0.key.cmp(&b.0.key));
    let mut e = el().key("menu-builder").w_full().h(down + high + 4.0).child(menu).child(strip)
        .child(el().key("menu-rule").absolute(PAD + 4.0, down + ROWS - 6.0).size(MENU - 2.0 * PAD - 8.0, 1.0).fill(l.line)).child(card)
        .child(settings::strong(l, "Not in the menu", 13.0).key("menu-spare").absolute(0.0, down).offset(sx, sy + 4.0).offset_motion(SLIDE));
    for (tag, to, mut r) in all {
        let at = (r[0], r[1]);
        let held = s.held.as_ref().filter(|h| h.key == tag.key);
        if let Some(h) = held { r[0] = h.x - h.grab.0.min(r[2] * 0.5); r[1] = h.y - h.grab.1.min(r[3] * 0.5); }
        r[1] += down;
        e = e.child(piece(s, l, &tag, to, at, r, held.is_some()));
    }
    e
}
