# tPad design

Quiet, dense and quick. The text is the interface, and everything else steps back.

## Layers

Three surfaces, and nothing nests deeper.

| Layer | Theme colour | Carries |
|---|---|---|
| Frame | `panel` | Title bar, tabs, shelf, status bar |
| Page | `bg` | The note. A card with 10-point corners, a 1-point `line` border and a 8-point gap to the window's edge |
| Raised | `raised` | Menus, dialogs, the active tab, buttons |

The page is lighter than the frame, in dark themes and light ones. Only tFiles is the other way round, as in the app it is named after. Tabs are 34 high with 7 points of frame under them. The step must be visible on a cheap screen.

## Colour

All colours are in `shared/themes.json`, 16 per theme. There are no colour literals in `ui.rs`.

- `text` is at least 7:1 on every surface. `muted`, `faint`, `accent` and syntax colours are at least 4.5:1. Tests check it.
- The accent marks one thing at a time: the caret, the current match, the unsaved dot, a pinned note, the chosen theme.
- A chosen accent also colours headings and the selection. `Theme::with_accent` shifts it until it is readable.
- Red and green appear only in a comparison, and never alone: each change also has an edge bar and a column.

## Type

Interface: Segoe UI Variable. Page: the chosen font, Cascadia Mono 14 to start with, line height 1.6.

## Size and shape

| | |
|---|---|
| Title bar | 48 |
| Tab, shelf row | 34 and 32 high, 7 corners. Tabs share one width, 124 at least. A 16-high line separates them, except beside the active tab and the one under the pointer |
| Icon button | 28, with a 16-point icon drawn at 1.4 |
| Dialog | 12 corners, 1-point border, 428 wide at most, 12 from the window's edge at least |
| Find, history | 12 in from the page's top and right edges |
| Shelf | 232 |

## Icon

`assets/tpad.svg`: a charcoal notepad with a ringed top and the lime "t" from tFiles. `assets/tpad-small.svg` has fewer, thicker
rings and flat colours for 32 and below. Change the SVGs, then run `python scripts/icon.py` to remake every size for both builds.

## Motion

The row of tabs moves on one curve, `glide()` in `ui.rs`: 200 ms, `1 - (1 - t)^2`, Chrome's own. Anything new in that row uses it too, or it drifts from the rest. Right-click menus fade in over 140 ms and don't scale or slide.

Under 200 ms, and it never delays a key. Hover fades in over about 0.12 s and out over 0.2 s: the fill, the border and the ink together. Rust sets the
timing once, on the root in `ui.rs`; Blood uses `fade_step` in `look.h`. Only things you can click react. Menu rows light at once, because you move
through them quickly. Tabs grow in and shrink out. Dialogs and menus slide a few points. All of it is
off when the system has animations turned off. Switching notes has no fade at all: it happens hundreds of times a day, and fading a
whole page redraws all of it.

The right-click menu's builder (`builder.rs`) works out every piece's place in one function, `lay`, and draws the menu as it would be after the drop. Pieces glide to their places; the one held follows the pointer.

## Dialogs

Settings dims the page. It is one panel of 900 by 600 at most: a rail of sections (208 wide, icons only when the window is narrow) beside a titled page of cards. A card is an icon, a name, one plain sentence and its control. Themes are shown as small windows wearing them, those for the current mode first. Find and compare don't, because you need to see the text. Esc closes all of them and
puts the caret back where it was.

## Words

Plain and short, sentence case. Name the action ("Close others"), not the mechanism. An error says what happened and what
to do. A tooltip gives the action and its shortcut.

## Don't

- Grey out a menu row. Leave it out.
- Ask before closing a note. It is already saved.
- Use colour as the only sign of a state.
- Add a toolbar.
