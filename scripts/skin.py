"""Makes blood/native/skin_data.h from shared/themes.json and the icons in rune/src/icons.rs, so both builds share one look.

    python scripts/skin.py
"""
import json, math, os, re
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
COLOURS = ["bg", "panel", "raised", "hover", "line", "text", "muted", "faint", "accent", "on_accent", "sel", "key", "str", "num", "com", "head"]

def arc(x0, y0, rx, ry, large, sweep, x, y):
    """Points on an SVG arc (no rotation: the icons don't use it)."""
    if (x0, y0) == (x, y): return []
    dx, dy = (x0 - x) / 2, (y0 - y) / 2
    k = dx * dx / (rx * rx) + dy * dy / (ry * ry)
    if k > 1: rx, ry = rx * math.sqrt(k), ry * math.sqrt(k)
    n = rx * rx * ry * ry - rx * rx * dy * dy - ry * ry * dx * dx
    f = math.sqrt(max(0, n / (rx * rx * dy * dy + ry * ry * dx * dx))) * (-1 if large == sweep else 1)
    cx, cy = f * rx * dy / ry, -f * ry * dx / rx
    a = math.atan2((dy - cy) / ry, (dx - cx) / rx)
    b = math.atan2((-dy - cy) / ry, (-dx - cx) / rx) - a
    if sweep and b < 0: b += 2 * math.pi
    if not sweep and b > 0: b -= 2 * math.pi
    steps = max(2, math.ceil(abs(b) / 0.3))
    mx, my = (x0 + x) / 2, (y0 + y) / 2
    return [(mx + cx + rx * math.cos(a + b * i / steps), my + cy + ry * math.sin(a + b * i / steps)) for i in range(1, steps + 1)]

def lines(d):
    """An SVG path as polylines."""
    out, cur, at, start = [], [], (0, 0), (0, 0)
    tokens = re.findall(r"[A-Za-z]|-?\d*\.?\d+", d)
    i, cmd = 0, ""
    def take(n):
        nonlocal i
        v = [float(t) for t in tokens[i:i + n]]; i += n
        return v
    while i < len(tokens):
        if tokens[i].isalpha(): cmd = tokens[i]; i += 1
        if cmd == "M":
            if len(cur) > 1: out.append(cur)
            at = start = tuple(take(2)); cur = [at]; cmd = "L"; continue
        if cmd == "Z": cur.append(start); at = start; continue
        if cmd == "H": new = [(take(1)[0], at[1])]
        elif cmd == "V": new = [(at[0], take(1)[0])]
        elif cmd == "L": new = [tuple(take(2))]
        elif cmd == "A":
            rx, ry, _, large, sweep, x, y = take(7)
            new = arc(*at, rx, ry, bool(large), bool(sweep), x, y)
        elif cmd == "C":
            a, b, c, e, x, y = take(6); p = at
            new = [tuple((1 - t) ** 3 * p[k] + 3 * (1 - t) ** 2 * t * (a, b)[k] + 3 * (1 - t) * t * t * (c, e)[k] + t ** 3 * (x, y)[k] for k in (0, 1)) for t in (j / 8 for j in range(1, 9))]
        else: raise ValueError(cmd)
        cur += new; at = new[-1] if new else at
    if len(cur) > 1: out.append(cur)
    return out

with open(os.path.join(ROOT, "shared", "themes.json"), encoding="utf8") as f: themes = json.load(f)
# 0 is Light and 1 is Dark: the editor's own tests know them by number.
themes.sort(key=lambda t: {"Light": 0, "Dark": 1}.get(t["name"], 2))
with open(os.path.join(ROOT, "rune", "src", "icons.rs"), encoding="utf8") as f: icons = re.findall(r'^    ([A-Z]+) "[a-z]+" "([^"]+)"', f.read(), re.M)
# Caption buttons, which Windows draws for the Rust build.
icons += [("MINIMIZE", "M3 8H13"), ("MAXIMIZE", "M4.5 3H11.5A1.5 1.5 0 0 1 13 4.5V11.5A1.5 1.5 0 0 1 11.5 13H4.5A1.5 1.5 0 0 1 3 11.5V4.5A1.5 1.5 0 0 1 4.5 3Z"),
          ("RESTORE", "M4.2 5.5H9.3A1.2 1.2 0 0 1 10.5 6.7V11.8A1.2 1.2 0 0 1 9.3 13H4.2A1.2 1.2 0 0 1 3 11.8V6.7A1.2 1.2 0 0 1 4.2 5.5ZM5.5 3H11A2 2 0 0 1 13 5V10.5"), ("QUIT", "M3 3L13 13M13 3L3 13")]
o = ["// Made by scripts/skin.py from shared/themes.json and rune/src/icons.rs. Don't edit.", "#pragma once", "#include <stdint.h>",
     "typedef struct { const wchar_t *name; int dark; uint32_t " + ", ".join("str_" if c == "str" else c for c in COLOURS) + "; } Skin;",
     f"enum {{ SkinCount = {len(themes)} }};", "static const Skin skins[SkinCount] = {"]
o += ["    {L\"%s\",%d,%s}," % (t["name"], t["mode"] == "dark", ",".join("0x" + t[c][1:] for c in COLOURS)) for t in themes]
o += ["};", "#ifndef __cplusplus", "// Icons: 16-point box, points in hundredths. Each line starts with its number of points, and a 0 ends the icon."]
names, data, at = [], [], []
for name, d in icons:
    names.append("Ic" + name.capitalize()); at.append(len(data))
    for l in lines(d): data += [len(l)] + [round(v * 100) for p in l for v in p]
    data.append(0)
o += ["enum { " + ", ".join(names) + ", IcCount };", "static const uint16_t icon_at[IcCount] = {" + ",".join(map(str, at)) + "};", "static const int16_t icon_data[] = {" + ",".join(map(str, data)) + "};", "#endif", ""]
with open(os.path.join(ROOT, "blood", "native", "skin_data.h"), "w", encoding="utf8", newline="\n") as f: f.write("\n".join(o))
print(len(themes), "themes,", len(icons), "icons,", len(data), "numbers")
