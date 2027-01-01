"""Makes the Microsoft Store package from a built tpad.exe. Needs Windows, its SDK and Pillow.

    python scripts/msix.py rune/target/release/tpad.exe x64 out

The Store signs packages itself, so this one isn't signed and can't be installed by double-clicking.
STORE_NAME, STORE_PUBLISHER and STORE_PUBLISHER_NAME come from Partner Center (see packaging/store/README.md).
"""
import glob, os, re, shutil, subprocess, sys
from xml.sax.saxutils import quoteattr as q, escape
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# Endings Windows keeps for itself. A package that asks for them is not given them.
RESERVED = {"js", "ps1", "bat", "ws", "vbe", "cab"}

def read(*p): return open(os.path.join(ROOT, *p), encoding="utf-8").read()
def version():
    """0.1.0 becomes 1.1.0.0: the Store wants a first number above 0 and a last one of 0."""
    a, b, c = re.search(r'^version = "(\d+)\.(\d+)\.(\d+)"', read("rune", "Cargo.toml"), re.M).groups()
    return f"{int(a) + 1}.{b}.{c}.0"
def kinds():
    found = re.findall(r'Kind \{ class: "tPad\.(\w+)", name: "([^"]+)", ends: &\[([^\]]*)\]', read("rune", "src", "assoc.rs"))
    assert len(found) == 7, found
    return [(c.lower(), name, [e for e in re.findall(r'"(\w+)"', ends) if e not in RESERVED]) for c, name, ends in found]
def tool(name):
    at = sorted(glob.glob(rf"{os.environ['ProgramFiles(x86)']}\Windows Kits\10\bin\10.*\x64\{name}.exe"))
    if not at: sys.exit(f"{name}.exe is missing: install the Windows SDK")
    return at[-1]
def run(*cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode: sys.exit(f"{os.path.basename(cmd[0])} failed:\n{r.stdout[-3000:]}{r.stderr[-1000:]}")

def pictures(to):
    big = Image.open(os.path.join(ROOT, "rune", "icons", "tpad-512.png")).convert("RGBA")
    def tile(name, w, h, share):
        for scale in (100, 200, 400):
            size = (round(w * scale / 100), round(h * scale / 100))
            n = round(min(size) * share)
            out = Image.new("RGBA", size)
            out.alpha_composite(big.resize((n, n), Image.LANCZOS), ((size[0] - n) // 2, (size[1] - n) // 2))
            out.save(os.path.join(to, f"{name}.scale-{scale}.png"), optimize=True)
    tile("Square150", 150, 150, 0.5); tile("Square44", 44, 44, 1); tile("Wide310", 310, 150, 0.5); tile("StoreLogo", 50, 50, 1)
    for n in (16, 24, 32, 48, 256):
        small = os.path.join(ROOT, "rune", "icons", f"tpad-{n}.png")
        p = Image.open(small).convert("RGBA") if os.path.exists(small) else big.resize((n, n), Image.LANCZOS)
        for form in ("", "_altform-unplated", "_altform-lightunplated"): p.save(os.path.join(to, f"Square44.targetsize-{n}{form}.png"), optimize=True)
    for name, _, _ in kinds():
        ico = Image.open(os.path.join(ROOT, "assets", "types", name + ".ico"))
        for n in (16, 24, 32, 48, 256):
            ico.size = (n, n)
            ico.convert("RGBA").save(os.path.join(to, f"{name}.targetsize-{n}.png"), optimize=True)

def manifest(arch):
    env = lambda k, d: os.environ.get(k) or d
    types = "".join(f'''
        <uap:Extension Category="windows.fileTypeAssociation"><uap:FileTypeAssociation Name="{c}">
          <uap:DisplayName>{escape(name)}</uap:DisplayName><uap:Logo>Assets\\{c}.png</uap:Logo>
          <uap:SupportedFileTypes>{"".join(f"<uap:FileType>.{e}</uap:FileType>" for e in ends)}</uap:SupportedFileTypes>
        </uap:FileTypeAssociation></uap:Extension>''' for c, name, ends in kinds())
    return f'''<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10" xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10" xmlns:uap5="http://schemas.microsoft.com/appx/manifest/uap/windows10/5" xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities" IgnorableNamespaces="uap uap5 rescap">
  <Identity Name={q(env("STORE_NAME", "tPad.Test"))} Publisher={q(env("STORE_PUBLISHER", "CN=tPad"))} Version="{version()}" ProcessorArchitecture="{arch}"/>
  <Properties><DisplayName>tPad</DisplayName><PublisherDisplayName>{escape(env("STORE_PUBLISHER_NAME", "tPad"))}</PublisherDisplayName><Logo>Assets\\StoreLogo.png</Logo></Properties>
  <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.17763.0" MaxVersionTested="10.0.26100.0"/></Dependencies>
  <Resources><Resource Language="en-us"/></Resources>
  <Applications>
    <Application Id="tPad" Executable="tpad.exe" EntryPoint="Windows.FullTrustApplication">
      <uap:VisualElements DisplayName="tPad" Description="A fast, light notepad for notes, code and quick thoughts" BackgroundColor="transparent" Square150x150Logo="Assets\\Square150.png" Square44x44Logo="Assets\\Square44.png">
        <uap:DefaultTile Wide310x150Logo="Assets\\Wide310.png"/>
      </uap:VisualElements>
      <Extensions>{types}
        <uap5:Extension Category="windows.appExecutionAlias"><uap5:AppExecutionAlias><uap5:ExecutionAlias Alias="tpad.exe"/></uap5:AppExecutionAlias></uap5:Extension>
      </Extensions>
    </Application>
  </Applications>
  <Capabilities><rescap:Capability Name="runFullTrust"/></Capabilities>
</Package>
'''

def main(exe, arch, out):
    assert arch in ("x64", "arm64"), arch
    layout = os.path.abspath(os.path.join(out, f"store-{arch}"))
    shutil.rmtree(layout, ignore_errors=True)
    os.makedirs(os.path.join(layout, "Assets"))
    shutil.copy(exe, os.path.join(layout, "tpad.exe"))
    shutil.copy(os.path.join(ROOT, "LICENSE"), os.path.join(layout, "LICENSE.txt"))
    pictures(os.path.join(layout, "Assets"))
    with open(os.path.join(layout, "AppxManifest.xml"), "w", encoding="utf-8") as f: f.write(manifest(arch))
    # The index of pictures by size, which lives beside them.
    conf = layout + ".priconfig.xml"
    run(tool("makepri"), "createconfig", "/cf", conf, "/dq", "en-US", "/o")
    run(tool("makepri"), "new", "/pr", layout, "/cf", conf, "/of", os.path.join(layout, "resources.pri"), "/o")
    os.remove(conf)
    package = os.path.join(out, f"tPad_{version()}_{arch}.msix")
    run(tool("makeappx"), "pack", "/d", layout, "/p", package, "/o")
    print(package, f"{os.path.getsize(package) / 1e6:.1f} MB")

if __name__ == "__main__": main(*sys.argv[1:4])
