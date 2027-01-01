"""Makes blood/assets/icon.png, assets/tpad.ico, tpad-128.png and tpad-128.rgba (the About window's copy) from the two SVGs, with Edge as the renderer. Sizes up to 32 use tpad-small.svg."""
import io, os, struct, subprocess, tempfile
from PIL import Image
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
EDGE = next(p for v in ("ProgramFiles(x86)", "ProgramFiles") if os.path.exists(p := os.path.join(os.environ.get(v, ""), "Microsoft/Edge/Application/msedge.exe")))

def draw(svg):
    """The drawing at 1024, to scale down from."""
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as d:
        page, out = os.path.join(d, "i.html"), os.path.join(d, "i.png")
        with open(os.path.join(ROOT, svg)) as f: body = f.read().replace("<svg ", '<svg width="1024" height="1024" style="display:block" ', 1)
        with open(page, "w") as f: f.write(f"<body style='margin:0;background:transparent'>{body}</body>")
        subprocess.run([EDGE, "--headless", "--disable-gpu", "--force-device-scale-factor=1", "--hide-scrollbars", "--default-background-color=00000000", f"--user-data-dir={d}/p", "--window-size=1024,1024", f"--screenshot={out}", "file:///" + page.replace(os.sep, "/")], check=True, capture_output=True, timeout=40)
        im = Image.open(out).convert("RGBA"); im.load()
        return im

big, small = draw("tpad.svg"), draw("tpad-small.svg")
def at(n): return (small if n <= 32 else big).resize((n, n), Image.LANCZOS)
def data(n):
    b = io.BytesIO()
    if n == 256: at(n).save(b, "PNG"); return b.getvalue()
    at(n).save(b, "ICO", sizes=[(n, n)], bitmap_format="bmp")
    size, offset = struct.unpack("<II", b.getvalue()[14:22])
    return b.getvalue()[offset:offset + size]
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
parts = [data(n) for n in sizes]
at_byte, head = 6 + 16 * len(sizes), struct.pack("<HHH", 0, 1, len(sizes))
for n, p in zip(sizes, parts):
    head += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(p), at_byte)
    at_byte += len(p)
with open(os.path.join(ROOT, "tpad.ico"), "wb") as f: f.write(head + b"".join(parts))
at(128).save(os.path.join(ROOT, "tpad-128.png"), optimize=True)
big.save(os.path.join(ROOT, "..", "blood", "assets", "icon.png"), optimize=True)
with open(os.path.join(ROOT, "tpad-128.rgba"), "wb") as f: f.write(at(128).tobytes())
