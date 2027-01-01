"""Makes the file type icons (assets/types, types-48.rgba), blood/assets/icon.png, assets/tpad.ico, tpad-128.png and tpad-128.rgba (the About window's copy) from the two SVGs, with Edge as the renderer. Sizes up to 32 use tpad-small.svg."""
import io, os, struct, subprocess, tempfile
from concurrent.futures import ThreadPoolExecutor
from PIL import Image
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
EDGE = next(p for v in ("ProgramFiles(x86)", "ProgramFiles") if os.path.exists(p := os.path.join(os.environ.get(v, ""), "Microsoft/Edge/Application/msedge.exe")))

def draw(svg, body=None):
    """The drawing at 1024, to scale down from."""
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as d:
        page, out = os.path.join(d, "i.html"), os.path.join(d, "i.png")
        if body is None:
            with open(os.path.join(ROOT, svg)) as f: body = f.read()
        body = body.replace("<svg ", '<svg width="1024" height="1024" style="display:block" ', 1)
        with open(page, "w") as f: f.write(f"<body style='margin:0;background:transparent'>{body}</body>")
        subprocess.run([EDGE, "--headless", "--disable-gpu", "--force-device-scale-factor=1", "--hide-scrollbars", "--default-background-color=00000000", f"--user-data-dir={d}/p", "--window-size=1024,1024", f"--screenshot={out}", "file:///" + page.replace(os.sep, "/")], check=True, capture_output=True, timeout=40)
        im = Image.open(out).convert("RGBA"); im.load()
        return im

def data(im, n):
    b = io.BytesIO()
    if n == 256: im.save(b, "PNG", optimize=True); return b.getvalue()
    im.save(b, "ICO", sizes=[(n, n)], bitmap_format="bmp")
    size, offset = struct.unpack("<II", b.getvalue()[14:22])
    return b.getvalue()[offset:offset + size]
def ico(path, at, sizes):
    parts = [data(at(n), n) for n in sizes]
    at_byte, head = 6 + 16 * len(sizes), struct.pack("<HHH", 0, 1, len(sizes))
    for n, p in zip(sizes, parts):
        head += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(p), at_byte)
        at_byte += len(p)
    with open(path, "wb") as f: f.write(head + b"".join(parts))

# File types, in the order of KINDS in rune/src/assoc.rs: name, label, colour, and what is on the page.
LINES = '<path d="M20 27h24M20 34h18" stroke="#9AA0AA" stroke-width="3" stroke-linecap="round"/>'
KINDS = [("text", "TXT", "#5B6472", LINES), ("markdown", "MD", "#2563EB", '<path d="M21 35V23l6 7 6-7v12M41 23v11M37 31l4 4 4-4" fill="none" stroke="#2563EB" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>'),
    ("json", "JSON", "#B45309", '<path d="M28 20c-5 0-3 7-6 9 3 2 1 9 6 9M36 20c5 0 3 7 6 9-3 2-1 9-6 9" fill="none" stroke="#B45309" stroke-width="3" stroke-linecap="round"/>'),
    ("config", "CFG", "#7C3AED", '<path d="M19 25h26M19 34h26" stroke="#B9A3E8" stroke-width="3" stroke-linecap="round"/><circle cx="27" cy="25" r="4" fill="#7C3AED"/><circle cx="38" cy="34" r="4" fill="#7C3AED"/>'),
    ("log", "LOG", "#0F766E", '<path d="M20 22h3M20 29h3M20 36h3" stroke="#0F766E" stroke-width="3" stroke-linecap="round"/><path d="M28 22h10M28 29h16M28 36h12" stroke="#9AA0AA" stroke-width="3" stroke-linecap="round"/>'),
    ("table", "CSV", "#15803D", '<path d="M19 21h26v17H19zM19 29.500h26M32 21v17" fill="none" stroke="#15803D" stroke-width="2.600" stroke-linejoin="round"/>'),
    ("code", "CODE", "#BE185D", '<path d="M26 22l-7 7 7 7M38 22l7 7-7 7" fill="none" stroke="#BE185D" stroke-width="3.200" stroke-linecap="round" stroke-linejoin="round"/>')]
def page(label, colour, what, tiny):
    words = f'<text x="32" y="53.500" text-anchor="middle" font-family="Segoe UI" font-weight="700" font-size="{10.5 if len(label) < 4 else 9.5}" letter-spacing=".4" fill="#fff">{label}</text>'
    if tiny: what = f'<g transform="translate(-8.500 -4) scale(1.28)">{what}</g>'
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M14 3h25l14 14v40a4 4 0 0 1-4 4H14a4 4 0 0 1-4-4V7a4 4 0 0 1 4-4z" fill="#fff" stroke="#8A919D" stroke-width="{3 if tiny else 1.6}"/>
      <path d="M39 3v10a4 4 0 0 0 4 4h10z" fill="#D5D9DF" stroke="#8A919D" stroke-width="{2 if tiny else 1.6}" stroke-linejoin="round"/>{what}
      {'<path d="M10 51h43v6a4 4 0 0 1-4 4H14a4 4 0 0 1-4-4z" fill="' + colour + '"/>' if tiny else '<path d="M5 43.500h53v11a3 3 0 0 1-3 3H8a3 3 0 0 1-3-3z" fill="' + colour + '"/>' + words}</svg>'''
with ThreadPoolExecutor(4) as pool:
    own = [pool.submit(draw, n) for n in ("tpad.svg", "tpad-small.svg")]
    drawn = [[pool.submit(draw, "", page(*k[1:], tiny)) for tiny in (False, True)] for k in KINDS]
    big, small = (f.result() for f in own)
    drawn = [[f.result() for f in d] for d in drawn]
def sized(large, little): return lambda n: (little if n <= 32 else large).resize((n, n), Image.LANCZOS)
at = sized(big, small)
ico(os.path.join(ROOT, "tpad.ico"), at, [16, 20, 24, 32, 40, 48, 64, 128, 256])
os.makedirs(os.path.join(ROOT, "types"), exist_ok=True)
for k, d in zip(KINDS, drawn): ico(os.path.join(ROOT, "types", k[0] + ".ico"), sized(*d), [16, 20, 24, 32, 48, 256])
with open(os.path.join(ROOT, "types-48.rgba"), "wb") as f: f.write(b"".join(sized(*d)(48).tobytes() for d in drawn))
sheet = Image.new("RGBA", (7 * 140, 190), "#2b2d31")
for i, d in enumerate(drawn):
    x = 0
    for n in (96,): sheet.alpha_composite(sized(*d)(n), (i * 140 + 22, 14))
    for n in (16, 24, 32): sheet.alpha_composite(sized(*d)(n), (i * 140 + 22 + x, 130)); x += n + 8
sheet.save(os.path.join(ROOT, "types", "sheet.png"), optimize=True)
at(128).save(os.path.join(ROOT, "tpad-128.png"), optimize=True)
big.save(os.path.join(ROOT, "..", "blood", "assets", "icon.png"), optimize=True)
with open(os.path.join(ROOT, "tpad-128.rgba"), "wb") as f: f.write(at(128).tobytes())
# For `rune bundle`: PNGs for Linux, and the Mac's icon, which leaves a margin round the drawing as Apple's own do.
OUT = os.path.join(ROOT, "..", "rune", "icons")
os.makedirs(OUT, exist_ok=True)
for n in (16, 32, 48, 64, 128, 256, 512): at(n).save(os.path.join(OUT, f"tpad-{n}.png"), optimize=True)
mac = Image.new("RGBA", (1024, 1024)); mac.alpha_composite(big.resize((860, 860), Image.LANCZOS), (82, 82))
mac.save(os.path.join(OUT, "tpad.icns"))
