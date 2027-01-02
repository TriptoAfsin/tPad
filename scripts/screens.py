"""Draws every screen of tPad to docs/screens, from made-up notes in a temporary folder.

    cd rune && cargo build --features snap
    python scripts/screens.py [path to tpad.exe]
"""
import json, os, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "rune", "target", "debug", "tpad.exe")
OUT = os.path.join(ROOT, "docs", "screens")
OPEN = [
    ("markdown", None, "# Release checklist\n\nShip the editor before the weekend. Keep the **first launch** fast.\n\n- [x] Themes read from one file\n- [ ] Test the tab row at 20 notes\n- [ ] Ask the team for feedback\n\n1. Build\n2. Measure\n\nমিটিং কাল সকাল ১০টায়, সবাইকে জানাতে হবে। ✅ 🎉\n\n> See https://example.com/notes for the details.\n"),
    ("json", "api config", '{\n  "name": "api",\n  "port": 8080,\n  "debug": false,\n  "hosts": ["a.local", "b.local"]\n}\n'),
    ("yaml", "deploy.yaml", "service: web\nregion: ap-southeast-1\nreplicas: 3\n# scale later\nenv:\n  - LOG=info\n"),
    (None, None, "Groceries\nrice, eggs, lentils\n"),
    ("sql", "active users", "SELECT id, name FROM users WHERE active = 1;\n"),
]
CLOSED = [
    ("env", None, "DATABASE_URL=postgres://u:p@h/db\nREGION=ap-southeast-1\n"),
    (None, None, "Call with the printer\nAsk about A3 and the region of delivery\n"),
    ("markdown", None, "# Trip ideas\n\n- Sylhet in winter\n- Cox's Bazar\n"),
    (None, None, "Standup\nFixed the save bug, next is search\n"),
    ("shell", None, "git log --oneline -20\n"),
]
# name, scene, size, mode, light theme, dark theme, accent
SHOTS = [
    ("tabs", None, "960x600", "Light", "Light", "Dark"), ("shelf", "shelf", "960x600", "Dark", "Light", "Charcoal"),
    ("menu", "menu", "960x600", "Dark", "Light", "Carbon"), ("tab-menu", "tab-menu", "960x600", "Light", "Paper", "Dark"),
    ("find", "find", "960x600", "Light", "Latte", "Dark"), ("history", "history", "960x600", "Dark", "Light", "Mocha"),
    ("settings", "settings", "960x700", "Dark", "Light", "tFiles"), ("settings-editor", "settings-editor", "960x700", "Dark", "Light", "Charcoal"), ("settings-notes", "settings-notes", "960x700", "Light", "Paper", "Dark"), ("settings-types", "settings-types", "960x700", "Dark", "Light", "tFiles"), ("shortcuts", "keys", "960x700", "Dark", "Light", "Dark"),
    ("split", "split", "960x600", "Dark", "Light", "Charcoal"), ("diff", "diff", "960x600", "Light", "Light", "Dark"), ("diff-dark", "diff", "960x600", "Dark", "Light", "Carbon"),
    ("about", "about", "960x600", "Dark", "Light", "tFiles"),
    ("accent", None, "960x600", "Dark", "Light", "Carbon", "#EC4899"),
    ("grey", "theme", "960x600", "Dark", "Light", "Grey"),
    ("notepad", None, "960x600", "Dark", "Light", "Notepad"), ("tfiles", "shelf", "960x600", "Dark", "Light", "tFiles"),
    ("compact", "compact", "960x600", "Dark", "Light", "tFiles"),
    ("menu-bar", "menu-bar", "960x600", "Dark", "Light", "tFiles"),
    ("numbers", "numbers", "960x600", "Dark", "Light", "Dark"),
    ("unsaved", "unsaved", "960x600", "Dark", "Light", "Charcoal"), ("go-to-line", "goto", "960x600", "Light", "Solarized Light", "Dark"),
    ("ask", "ask", "960x600", "Dark", "Light", "tFiles"), ("ask-note", "ask-note", "960x600", "Light", "Light", "Dark"), ("menu-rows", "menu-rows", "960x600", "Dark", "Light", "tFiles"), ("settings-menu", "settings-menu", "960x600", "Dark", "Light", "tFiles"),
    ("more", "more", "960x600", "Dark", "Light", "tFiles"),
    ("on-top", "on-top", "960x600", "Dark", "Light", "tFiles"), ("drag", "drag", "960x600", "Dark", "Light", "tFiles"), ("closed", "closed", "960x600", "Light", "Light", "Dark"),
    ("find-pattern", "pattern", "960x600", "Dark", "Light", "tFiles"), ("history-delete", "history-delete", "960x600", "Dark", "Light", "tFiles"),
    ("settings-window", "window", "960x600", "Dark", "Light", "tFiles"),
    ("empty", "empty", "960x600", "Dark", "Light", "Ink"), ("small", "find", "420x320", "Dark", "Light", "Mocha"),
]

def shot(s):
    name, scene, size, mode, light, dark, accent = (*s, "")[:7]
    with tempfile.TemporaryDirectory() as home:
        os.makedirs(home + "/notes")
        notes = []
        for i, (lang, title, text) in enumerate(OPEN + CLOSED, 1):
            with open(f"{home}/notes/{i}.txt", "w", encoding="utf8", newline="") as f: f.write(text)
            gone = i > len(OPEN)
            notes.append(dict(id=i, title=text.split("\n")[0].lstrip("# "), name=title, lang=lang, edited=1798800000 - i * 900, closed=1798810000 - i * 4000 if gone else None, pinned=i == 1, caret=0))
        with open(home + "/index.json", "w", encoding="utf8") as f:
            json.dump(dict(next=99, active=1, notes=notes, settings=dict(mode=mode, light=light, dark=dark, accent=accent)), f)
        out = os.path.join(OUT, name + ".png")
        if os.path.exists(out): os.remove(out)
        cmd = [EXE, "--snap", out, "--settle", "--size", size] + (["--scene", scene] if scene else [])
        r = subprocess.run(cmd, env={**os.environ, "TPAD_HOME": home}, capture_output=True, text=True, timeout=40)
        return name, os.path.exists(out), r.stderr[-200:] if r.returncode else ""

os.makedirs(OUT, exist_ok=True)
with ThreadPoolExecutor(6) as pool:
    bad = [r for r in pool.map(shot, SHOTS) if not r[1] or r[2]]
print("failed: " + str(bad) if bad else f"{len(SHOTS)} screens in {OUT}")
sys.exit(bool(bad))
