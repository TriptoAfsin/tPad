"""Builds the Blood version, then adds its icon and manifest, which the Blood compiler leaves out.

    python scripts/blood.py [out.exe]        (blood and LLVM on PATH; default blood/build/tpad-blood.exe)
"""
import ctypes, os, struct, subprocess, sys, time
from ctypes import wintypes as w
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "blood", "build", "tpad-blood.exe"))
ICON, GROUP, MANIFEST, ENGLISH = 3, 14, 24, 0x409

def read(*path):
    with open(os.path.join(ROOT, *path), "rb") as f: return f.read()

def resources():
    """(type, id, bytes): each picture, the list of them, and the manifest."""
    ico = read("assets", "tpad.ico")
    n = struct.unpack_from("<H", ico, 4)[0]
    out, group = [], ico[:6]
    for i in range(1, n + 1):
        entry = ico[6 + 16 * (i - 1):6 + 16 * i]
        size, at = struct.unpack_from("<II", entry, 8)
        out.append((ICON, i, ico[at:at + size]))
        group += entry[:12] + struct.pack("<H", i)
    return out + [(GROUP, 1, group), (MANIFEST, 1, read("blood", "assets", "app.manifest"))]

def stamp(exe):
    k = ctypes.WinDLL("kernel32", use_last_error=True)
    k.BeginUpdateResourceW.restype = w.HANDLE
    k.BeginUpdateResourceW.argtypes = [w.LPCWSTR, w.BOOL]
    k.UpdateResourceW.argtypes = [w.HANDLE, ctypes.c_void_p, ctypes.c_void_p, w.WORD, ctypes.c_char_p, w.DWORD]
    k.EndUpdateResourceW.argtypes = [w.HANDLE, w.BOOL]
    def ok(done):
        if not done: raise ctypes.WinError(ctypes.get_last_error())
        return done
    h = ok(k.BeginUpdateResourceW(exe, False))
    for kind, name, data in resources(): ok(k.UpdateResourceW(h, kind, name, ENGLISH, data, len(data)))
    ok(k.EndUpdateResourceW(h, False))

if __name__ == "__main__":
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    subprocess.run(["blood", "build", "notepad.main", "--release", "-o", OUT], cwd=os.path.join(ROOT, "blood"), check=True)
    for left in range(4, -1, -1):
        try: stamp(OUT); break
        except OSError:  # a virus scanner can hold a new program for a moment
            if not left: raise
            time.sleep(0.5)
    print("icon and manifest added:", OUT)
