#pragma once

// The settings panel and the history, laid out like the Rust build: a card over a dimmed window.
// Painting also records where everything is (`spots`), so clicks, hover and the keyboard use what was drawn last.
enum { SheetHistory=1, SheetLook, SheetEditor, SheetNotes, SheetKeys, SheetAbout, SheetEnd };
enum { SClose=10, SSystem=20, SLight, SDark, STabs, SShelf, SAccent=30, SOther=42, SSkin=50, SFont=70, SLess, SMore, SZoom, SWrap, SNumbers, SSpeed,
       SFolder=80, SClear, SSource=90, SReport, SLicence, SPage=100, SFound=200, SRow=1000 };
typedef struct { int id; RECT r; } SheetSpot;
typedef struct { const WCHAR *title, *line, *when; int at, len; } SheetRow;
static struct {
    HWND win, dim, field;
    int hot, focus, n, n_rows, armed, high, loading, picked, n_fade;
    Fade fades[16];
    unsigned closed;
    float scroll, scroll_to, y;
    SheetSpot spots[320];
    SheetRow rows[200];
    WCHAR *text, query[128];
} sheet;
// What the notes' settings say, as Blood last sent it.
static struct { WCHAR light[40], dark[40], accent[16], font[LF_FACESIZE]; float size; int numbers, speed_up; } set = {L"Light",L"tFiles",L"",L"Cascadia Mono",14,0,1};
static const uint32_t accents[] = {0x3B82F6,0x14B8A6,0x22C55E,0xEAB308,0xF97316,0xEF4444,0xEC4899,0x8B5CF6};
static const struct { int page, icon; const WCHAR *name, *has[6]; } pages[] = {
    {SheetLook,IcSun,L"Appearance",{L"Mode",L"Tabs or shelf",L"Accent colour",L"Light theme",L"Dark theme"}},
    {SheetEditor,IcCase,L"Editor",{L"Font",L"Text size",L"Zoom",L"Word wrap",L"Line numbers",L"Scrolling"}},
    {SheetNotes,IcNote,L"Notes",{L"Saving",L"Notes folder",L"Closed notes",L"Private notes",L"Clear history"}},
    {SheetKeys,IcKeys,L"Shortcuts",{L"Keyboard shortcuts"}},
    {SheetAbout,IcInfo,L"About",{L"Version",L"Source code",L"Report a problem",L"Licence"}}};
static const WCHAR *const key_rows[] = {
    L"#Notes",L"New note\tCtrl+T",L"New note from selection\tCtrl+Shift+N",L"Close note\tCtrl+W",L"Reopen closed note\tCtrl+Shift+T",L"Next or previous note\tCtrl+Tab",
    L"Note 1 to 8, or the last\tCtrl+1",L"Rename\tF2",L"Pin or unpin\tCtrl+Shift+P",L"Duplicate note\tCtrl+Shift+D",L"Search every note\tCtrl+Shift+F",L"Open file\tCtrl+O",L"Save to file\tCtrl+S",L"Save as\tCtrl+Shift+S",
    L"#Editing",L"Undo\tCtrl+Z",L"Redo\tCtrl+Y",L"Find\tCtrl+F",L"Replace\tCtrl+H",L"Next match\tF3",L"Go to line\tCtrl+G",L"Select line\tCtrl+L",L"Duplicate line\tCtrl+D",L"Delete line\tCtrl+Shift+K",
    L"Move line\tAlt+Up",L"UPPERCASE\tCtrl+Shift+U",L"lowercase\tCtrl+U",L"Insert date and time\tF5",L"Search Google\tCtrl+E",L"Copy as code block\tCtrl+Shift+C",L"Format JSON\tCtrl+Shift+J",
    L"#Markdown",L"Bold\tCtrl+B",L"Italic\tCtrl+I",L"Link\tCtrl+K",L"Task on or off\tCtrl+Enter",
    L"#Window",L"Right-click menu\tShift+F10",L"Tabs or shelf\tCtrl+Shift+E",L"Settings\tCtrl+,",L"Every command\tCtrl+Shift+Space",L"Word wrap\tAlt+Z",L"Zoom in\tCtrl+=",L"Zoom out\tCtrl+-",L"Back to normal\tCtrl+0",L"Full screen\tF11",L"This list\tF1"};

static void sheet_refresh(void) { if (sheet.win) InvalidateRect(sheet.win,NULL,FALSE); }
static int skin_find(const WCHAR *name, int dark) {
    for (int i=0; i<SkinCount; i++) if (skins[i].dark == dark && !wcscmp(skins[i].name,name)) return i;
    return dark;
}
static uint32_t windows_accent(void) {
    DWORD c = 0xffd47800, size = sizeof c;
    RegGetValueW(HKEY_CURRENT_USER,L"Software\\Microsoft\\Windows\\DWM",L"AccentColor",RRF_RT_REG_DWORD,NULL,&c,&size);
    return (c&255)<<16 | (c&0xff00) | ((c>>16)&255);
}
static Skin skin_dressed(int i) {
    if (!*set.accent) return skins[i];
    return skin_with(skins[i],!wcscmp(set.accent,L"windows") ? windows_accent() : (uint32_t)wcstoul(set.accent+1,NULL,16));
}
// Hands the settings to Blood, which keeps them and sends them back through np_look.
static void set_send(void) {
    swprintf_s(chosen,ARRAYSIZE(chosen),L"%ls\n%ls\n%ls\n%ls\n%d\n%d\n%d",set.light,set.dark,set.accent,set.font,(int)set.size,set.numbers,set.speed_up);
    pending = 180;
}
static void np_folder(WCHAR *out) {
    wcscpy_s(out,MAX_PATH,pref_file);
    WCHAR *slash = wcsrchr(out,L'\\');
    if (slash) *slash = 0;
}

static void sheet_hover(int id) {
    if (id == sheet.hot) return;
    sheet.hot = id;
    fade_start(sheet.fades,&sheet.n_fade,ARRAYSIZE(sheet.fades),id);
    sheet_refresh();
}
static float sheet_warm(int id) { return fade_in(sheet.fades,sheet.n_fade,id); }
static COLORREF warm(uint32_t rest, uint32_t lit, float f) { return mix(hue(lit),hue(rest),(int)(f*100)); }
static int sheet_font(const WCHAR *s) { return text_width(FontSmall,s); }
static void sheet_spot(Canvas *cv, int id, RECT r) {
    RECT seen;
    if (sheet.n == ARRAYSIZE(sheet.spots) || !IntersectRect(&seen,&r,&cv->clip)) return;
    if (sheet.focus == id) { RECT o = r; InflateRect(&o,px(2),px(2)); draw_box(cv,o,9,hue(skin.accent),1); }
    sheet.spots[sheet.n++] = (SheetSpot){id,seen};
}
static int sheet_button(Canvas *cv, int id, RECT in, const WCHAR *label) {
    int w = sheet_font(label)+px(22), y = (in.top+in.bottom)/2;
    RECT r = {in.right-w,y-px(14),in.right,y+px(14)};
    sheet_spot(cv,id,r);
    float f = sheet_warm(id);
    draw_card(cv,r,7,warm(skin.raised,skin.hover,f),warm(skin.line,skin.faint,f));
    draw_text(cv,FontSmall,r,label,hue(skin.text),DT_CENTER);
    return r.left-px(8);
}
// The whole card turns the setting, so the switch is only a picture on it.
static void sheet_switch(Canvas *cv, RECT in, int on) {
    int y = (in.top+in.bottom)/2;
    RECT r = {in.right-px(36),y-px(10),in.right,y+px(10)};
    draw_box(cv,r,10,hue(on ? skin.accent : skin.faint),1);
    int x = on ? r.right-px(17) : r.left+px(3);
    draw_box(cv,(RECT){x,y-px(7),x+px(14),y+px(7)},7,hue(on ? skin.on_accent : skin.raised),1);
}
static void sheet_choice(Canvas *cv, RECT in, int id, const WCHAR *const *names, int n, int on) {
    int w[4], total = px(6), y = (in.top+in.bottom)/2;
    for (int i=0; i<n; i++) total += w[i] = sheet_font(names[i])+px(24);
    RECT box = {in.right-total,y-px(16),in.right,y+px(16)};
    draw_card(cv,box,9,hue(skin.panel),hue(skin.line));
    for (int i=0, x=box.left+px(3); i<n; x+=w[i++]) {
        RECT r = {x,box.top+px(3),x+w[i],box.bottom-px(3)};
        sheet_spot(cv,id+i,r);
        float f = i == on ? 0 : sheet_warm(id+i);
        if (i == on || f > 0) draw_box(cv,r,6,hue(i == on ? skin.raised : skin.hover),i == on ? 1 : f);
        draw_text(cv,FontSmall,r,names[i],i == on ? hue(skin.text) : warm(skin.muted,skin.text,f),DT_CENTER);
    }
}
static int sheet_take(int points) { int y = (int)sheet.y; sheet.y += px(points); return y; }
static void sheet_heading(Canvas *cv, int l, int r, const WCHAR *s) { int y = sheet_take(30); draw_text(cv,FontStrong,(RECT){l,y,r,y+px(20)},s,hue(skin.text),DT_LEFT); }
// An icon, a name and a sentence on a card. Returns the card, inset, for its control on the right.
static RECT sheet_card(Canvas *cv, int l, int r, int id, int icon, const WCHAR *name, const WCHAR *note, int keep) {
    int y = sheet_take(66);
    RECT box = {l,y,r,y+px(58)}, in = {l+px(16),y,r-px(16),y+px(58)};
    if (id) sheet_spot(cv,id,box);
    float f = id ? sheet_warm(id) : 0;
    draw_card(cv,box,12,warm(skin.panel,skin.hover,id >= SFound ? f : f*0.35f),warm(skin.line,skin.faint,f));
    draw_icon(cv,icon,(float)in.left,(box.top+box.bottom)/2.0f-8*unit(),16,hue(skin.muted));
    int x = in.left+px(30), right = in.right-px(keep);
    draw_text(cv,FontSmall,(RECT){x,y+px(10),right,y+px(29)},name,hue(skin.text),DT_LEFT);
    draw_text(cv,FontSmall,(RECT){x,y+px(28),right,y+px(48)},note,hue(skin.muted),DT_LEFT);
    return in;
}

static void sheet_themes(Canvas *cv, int l, int r, int dark) {
    sheet_heading(cv,l,r,dark ? L"Dark theme" : L"Light theme");
    int cols = max(1,(r-l+px(10))/px(170)), gap = px(10), w = (r-l-gap*(cols-1))/cols, high = px(126), at = 0;
    int top = (int)sheet.y;
    for (int k=-1; k<SkinCount; k++) {
        // The default dark theme leads its list.
        int lead = skin_find(L"tFiles",1), i = k < 0 ? lead : k;
        if (skins[i].dark != dark || k == lead) continue;
        int x = l+(at%cols)*(w+gap), y = top+(at/cols)*(high+gap), on = !wcscmp(skins[i].name,dark ? set.dark : set.light);
        at++;
        Skin s = skin_dressed(i);
        RECT box = {x,y,x+w,y+high};
        sheet.y = (float)(y+high+gap);
        if (y > cv->clip.bottom || y+high < cv->clip.top) continue;
        sheet_spot(cv,SSkin+i,box);
        float f = on ? 0 : sheet_warm(SSkin+i);
        draw_card(cv,box,12,warm(skin.raised,skin.hover,f),on ? hue(skin.accent) : warm(skin.line,skin.faint,f));
        if (on) { RECT b = box; InflateRect(&b,-max(1,px(1)),-max(1,px(1))); draw_card(cv,b,11,hue(skin.raised),hue(skin.accent)); }
        // A small window wearing the theme.
        RECT win = {x+px(7),y+px(7),x+w-px(7),y+px(92)}, page = {win.left+px(5),win.top+px(17),win.right-px(5),win.bottom-px(5)};
        draw_box(cv,win,7,hue(s.panel),1);
        draw_card(cv,page,5,hue(s.bg),hue(s.line));
#define BAR(x0,y0,len,c) draw_box(cv,(RECT){page.left+px(x0),win.top+px(y0),min(page.right-px(6),page.left+px((x0)+(len))),win.top+px((y0)+4)},2,hue(c),1)
        BAR(6,7,30,s.accent); BAR(41,7,20,s.muted); BAR(66,7,20,s.muted);
        BAR(9,27,50,s.head); BAR(9,38,26,s.key); BAR(39,38,56,s.text); BAR(9,49,70,s.text); BAR(83,49,24,s.str_); BAR(9,60,34,s.num); BAR(47,60,40,s.com);
#undef BAR
        draw_text(cv,FontSmall,(RECT){x+px(13),y+px(94),x+w-px(32),y+high-px(2)},skins[i].name,hue(skin.text),DT_LEFT);
        if (on) draw_icon(cv,IcTick,(float)(x+w-px(28)),(float)(y+px(101)),16,hue(skin.accent));
    }
    sheet.y += px(14);
}
static void sheet_look(Canvas *cv, int l, int r) {
    static const WCHAR *const modes[] = {L"System",L"Light",L"Dark"}, *const views[] = {L"Tabs",L"Shelf"};
    sheet_heading(cv,l,r,L"Layout");
    sheet_choice(cv,sheet_card(cv,l,r,0,IcSun,L"Mode",L"System follows Windows between your light and dark theme.",210),SSystem,modes,3,theme_choice == 0 ? 1 : theme_choice == 1 ? 2 : 0);
    sheet_choice(cv,sheet_card(cv,l,r,0,IcShelf,L"Open notes",L"Tabs along the top, or a list down the side.",140),STabs,views,2,chrome.shelf);
    sheet.y += px(14);
    sheet_heading(cv,l,r,L"Accent");
    int y = sheet_take(44), x = l, base = skin_find(skin.dark ? set.dark : set.light,skin.dark);
    for (int i=0; i<2+ARRAYSIZE(accents); i++, x+=px(30)) {
        WCHAR code[16] = L"";
        uint32_t c = skins[base].accent;
        if (i == 1) { wcscpy_s(code,16,L"windows"); c = skin_with(skins[base],windows_accent()).accent; }
        if (i > 1) { swprintf_s(code,16,L"#%06X",accents[i-2]); c = skin_with(skins[base],accents[i-2]).accent; }
        RECT dot = {x+px(3),y+px(5),x+px(23),y+px(25)};
        sheet_spot(cv,SAccent+i,(RECT){x,y+px(2),x+px(26),y+px(28)});
        if (!_wcsicmp(code,set.accent)) { RECT o = dot; InflateRect(&o,px(4),px(4)); draw_box(cv,o,14,hue(skin.text),1); InflateRect(&o,-px(2),-px(2)); draw_box(cv,o,12,hue(skin.raised),1); }
        else if (sheet_warm(SAccent+i) > 0) { RECT o = dot; InflateRect(&o,px(3),px(3)); draw_box(cv,o,13,hue(skin.hover),sheet_warm(SAccent+i)); }
        draw_box(cv,dot,10,hue(c),1);
    }
    int w = sheet_font(L"Other\x2026")+px(22);
    sheet_button(cv,SOther,(RECT){x,y,x+px(6)+w,y+px(30)},L"Other\x2026");
    sheet_themes(cv,l,r,skin.dark);
    sheet_themes(cv,l,r,!skin.dark);
}
static void sheet_editor(Canvas *cv, int l, int r) {
    WCHAR text[64];
    sheet_heading(cv,l,r,L"Font");
    RECT in = sheet_card(cv,l,r,0,IcCase,L"Typeface",L"Any font installed in Windows.",230);
    sheet_button(cv,SFont,in,set.font);
    in = sheet_card(cv,l,r,0,IcUpper,L"Text size",L"From 9 to 32.",150);
    swprintf_s(text,64,L"%d",(int)set.size);
    in.right = sheet_button(cv,SMore,in,L"+");
    draw_text(cv,FontSmall,(RECT){in.right-px(30),in.top,in.right,in.bottom},text,hue(skin.text),DT_CENTER);
    in.right -= px(38);
    sheet_button(cv,SLess,in,L"\x2212");
    in = sheet_card(cv,l,r,0,IcSearch,L"Zoom",L"Ctrl with + or -, or Ctrl and the mouse wheel.",150);
    swprintf_s(text,64,L"%d%%",zoom);
    in.right = sheet_button(cv,SZoom,in,L"Reset");
    draw_text(cv,FontSmall,(RECT){in.right-px(50),in.top,in.right,in.bottom},text,hue(skin.muted),DT_CENTER);
    sheet.y += px(14);
    sheet_heading(cv,l,r,L"Writing");
    sheet_switch(cv,sheet_card(cv,l,r,SWrap,IcJoin,L"Word wrap",L"Long lines continue on the next row.",50),flags&1);
    sheet_switch(cv,sheet_card(cv,l,r,SNumbers,IcSort,L"Line numbers",L"Shown beside each line.",50),set.numbers);
    sheet.y += px(14);
    sheet_heading(cv,l,r,L"Scrolling");
    sheet_switch(cv,sheet_card(cv,l,r,SSpeed,IcSpeed,L"Speed up on long scrolls",L"Keep the wheel turning and each notch goes further, up to four times.",50),set.speed_up);
    sheet_card(cv,l,r,0,IcMouse,L"Middle button",L"Click it and move the mouse to scroll, or hold it and drag. Any click stops.",0);
}
static void sheet_notes(Canvas *cv, int l, int r) {
    WCHAR text[80];
    sheet_heading(cv,l,r,L"Saving");
    sheet_card(cv,l,r,0,IcCheck,L"Saved as you type",L"A moment after you pause, on this computer only. You never have to press save.",0);
    sheet_button(cv,SFolder,sheet_card(cv,l,r,0,IcFolder,L"Notes folder",L"One plain text file for each note.",120),L"Open folder");
    sheet.y += px(14);
    sheet_heading(cv,l,r,L"History");
    if (!sheet.closed) wcscpy_s(text,80,L"There are no closed notes.");
    else if (sheet.closed == 1) wcscpy_s(text,80,L"1 closed note, kept until you clear it.");
    else swprintf_s(text,80,L"%u closed notes, kept until you clear them.",sheet.closed);
    RECT in = sheet_card(cv,l,r,0,IcHistory,L"Closed notes",text,150);
    if (sheet.closed) sheet_button(cv,SClear,in,sheet.armed ? L"Delete for good?" : L"Clear history");
    sheet_card(cv,l,r,0,IcGhost,L"Private notes",L"Right-click a note and choose \x201c" L"Don't remember this note\x201d. It is never written to disk.",0);
}
static void sheet_keys(Canvas *cv, int l, int r) {
    for (int i=0; i<ARRAYSIZE(key_rows); ) {
        int n = 1;
        sheet_heading(cv,l,r,key_rows[i]+1);
        while (i+n < ARRAYSIZE(key_rows) && *key_rows[i+n] != L'#') n++;
        int top = sheet_take((n-1)*36+8+22);
        draw_card(cv,(RECT){l,top,r,top+px((n-1)*36+8)},12,hue(skin.panel),hue(skin.line));
        for (int k=1; k<n; k++) {
            const WCHAR *row = key_rows[i+k], *tab = wcschr(row,L'\t');
            WCHAR part[64];
            int y = top+px(4+(k-1)*36), x = r-px(16), m = y+px(18);
            if (k > 1) draw_box(cv,(RECT){l+px(16),y,r-px(16),y+max(1,px(1))},0,hue(skin.line),1);
            wcsncpy_s(part,64,row,tab-row);
            draw_text(cv,FontSmall,(RECT){l+px(16),y,r-px(200),y+px(36)},part,hue(skin.text),DT_LEFT);
            // Key caps, from the last one back.
            const WCHAR *end = tab+1+wcslen(tab+1);
            while (end > tab+1) {
                const WCHAR *start = end-1;
                while (start > tab+1 && start[-1] != L'+') start--;
                wcsncpy_s(part,64,start,end-start);
                int w = max(px(20),sheet_font(part)+px(12));
                RECT cap = {x-w,m-px(10),x,m+px(10)};
                draw_card(cv,cap,5,hue(skin.raised),hue(skin.line));
                draw_text(cv,FontSmall,cap,part,hue(skin.muted),DT_CENTER);
                x -= w+px(3);
                end = start > tab+1 ? start-1 : tab+1;
            }
        }
        i += n;
    }
}
static void sheet_about(Canvas *cv, int l, int r) {
    int y = sheet_take(90);
    HICON icon = LoadImageW(instance,MAKEINTRESOURCEW(1),IMAGE_ICON,px(64),px(64),0);
    if (icon) { DrawIconEx(cv->dc,l,y,icon,px(64),px(64),0,NULL,DI_NORMAL); DestroyIcon(icon); }
    draw_text(cv,FontTitle,(RECT){l+px(82),y+px(8),r,y+px(38)},L"tPad",hue(skin.text),DT_LEFT);
    draw_text(cv,FontSmall,(RECT){l+px(82),y+px(38),r,y+px(58)},L"Version 0.1.0, Blood build",hue(skin.muted),DT_LEFT);
    y = sheet_take(66);
    draw_text(cv,FontStrong,(RECT){l,y,r,y+px(20)},L"Write it down. It's already saved.",hue(skin.text),DT_LEFT);
    draw_text(cv,FontSmall,(RECT){l,y+px(22),r,y+px(42)},L"A fast, light notepad for notes, code and quick thoughts.",hue(skin.muted),DT_LEFT);
    sheet_heading(cv,l,r,L"Links");
    sheet_button(cv,SSource,sheet_card(cv,l,r,0,IcCode,L"Source code",L"Built with Blood, on NotepadBlood by culuagrok.",80),L"Open");
    sheet_button(cv,SReport,sheet_card(cv,l,r,0,IcInfo,L"Report a problem",L"Opens the list of issues on GitHub.",80),L"Report");
    sheet_button(cv,SLicence,sheet_card(cv,l,r,0,IcBook,L"Licence",L"Free and open source, under the MIT licence.",80),L"Read");
}
// Calls for each setting that matches the search box: 0 draws them, otherwise returns the page of result `want`.
static int sheet_found(Canvas *cv, int l, int r, int want) {
    int n = 0;
    WCHAR q[128];
    wcscpy_s(q,128,sheet.query);
    _wcslwr_s(q,128);
    for (int p=0; p<ARRAYSIZE(pages); p++) for (int k=0; k<6 && pages[p].has[k]; k++) {
        WCHAR low[160];
        swprintf_s(low,160,L"%ls %ls",pages[p].has[k],pages[p].name);
        _wcslwr_s(low,160);
        if (!wcsstr(low,q)) continue;
        if (want && SFound+n == want) return pages[p].page;
        if (!want) sheet_card(cv,l,r,SFound+n,pages[p].icon,pages[p].has[k],pages[p].name,0);
        n++;
    }
    if (!want && !n) { int y = sheet_take(30); draw_text(cv,FontSmall,(RECT){l,y,r,y+px(20)},L"No setting matches that.",hue(skin.muted),DT_LEFT); }
    return 0;
}
static void sheet_history(Canvas *cv, int l, int r) {
    if (!sheet.n_rows) { int y = sheet_take(40); draw_text(cv,FontSmall,(RECT){l+px(10),y,r,y+px(24)},*sheet.query ? L"Nothing matches that." : L"Notes you close show up here.",hue(skin.muted),DT_LEFT); }
    for (int i=0; i<sheet.n_rows; i++) {
        SheetRow *s = &sheet.rows[i];
        int y = sheet_take(*s->line ? 52 : 34);
        RECT box = {l,y,r,y+px(*s->line ? 50 : 32)};
        if (box.top > cv->clip.bottom || box.bottom < cv->clip.top) continue;
        sheet_spot(cv,SRow+i,box);
        if (sheet.focus == SRow+i) draw_box(cv,box,7,hue(skin.raised),1);
        if (sheet_warm(SRow+i) > 0) draw_box(cv,box,7,hue(skin.hover),sheet_warm(SRow+i));
        int w = sheet_font(s->when);
        draw_text(cv,FontSmall,(RECT){l+px(10),y+px(6),r-px(18)-w,y+px(26)},s->title,hue(skin.text),DT_LEFT);
        draw_text(cv,FontSmall,(RECT){r-px(10)-w,y+px(6),r-px(10),y+px(26)},s->when,hue(skin.muted),DT_LEFT);
        if (!*s->line) continue;
        if (s->len) {
            WCHAR part[401];
            wcsncpy_s(part,401,s->line,min(400,s->at));
            int a = sheet_font(part);
            wcsncpy_s(part,401,s->line+s->at,min(400,s->len));
            int b = a+sheet_font(part);
            draw_box(cv,(RECT){l+px(10)+a,y+px(27),min(r-px(10),l+px(10)+b),y+px(44)},3,hue(skin.accent),0.3f);
        }
        draw_text(cv,FontSmall,(RECT){l+px(10),y+px(26),r-px(10),y+px(45)},s->line,hue(skin.muted),DT_LEFT);
    }
}

static void sheet_paint(Canvas *cv) {
    RECT all;
    GetClientRect(sheet.win,&all);
    sheet.n = 0;
    int history = sheet_open == SheetHistory, slim = all.right < px(560), rail = history ? 0 : px(slim ? 52 : 208), head = history ? px(50) : px(56);
    int searching = !history && *sheet.query;
    draw_box(cv,all,0,hue(skin.raised),1);
    if (rail) {
        draw_box(cv,(RECT){0,0,rail,all.bottom},0,hue(skin.panel),1);
        draw_box(cv,(RECT){rail-max(1,px(1)),0,rail,all.bottom},0,hue(skin.line),1);
        int y = slim ? px(8) : px(92);
        if (!slim) {
            draw_text(cv,FontStrong,(RECT){px(20),px(14),rail,px(40)},L"Settings",hue(skin.text),DT_LEFT);
            draw_card(cv,(RECT){px(10),px(48),rail-px(10),px(80)},8,hue(skin.bg),hue(skin.line));
        }
        for (int i=0; i<ARRAYSIZE(pages); i++, y+=px(36)) {
            RECT r = {px(slim ? 8 : 10),y,rail-px(slim ? 8 : 10),y+px(34)};
            int id = SPage+pages[i].page, on = pages[i].page == sheet_open && !searching;
            sheet_spot(cv,id,r);
            if (on) draw_card(cv,r,8,hue(skin.raised),hue(skin.line));
            float f = on ? 0 : sheet_warm(id);
            if (f > 0) draw_box(cv,r,8,hue(skin.hover),f);
            draw_icon(cv,pages[i].icon,(float)(r.left+px(10)),(r.top+r.bottom)/2.0f-8*unit(),16,on ? hue(skin.accent) : warm(skin.muted,skin.text,f));
            if (!slim) draw_text(cv,FontSmall,(RECT){r.left+px(36),r.top,r.right,r.bottom},pages[i].name,on ? hue(skin.text) : warm(skin.muted,skin.text,f),DT_LEFT);
        }
        const WCHAR *name = L"Search";
        for (int i=0; i<ARRAYSIZE(pages); i++) if (!searching && pages[i].page == sheet_open) name = pages[i].name;
        draw_text(cv,FontStrong,(RECT){rail+px(24),0,all.right-px(50),head},name,hue(skin.text),DT_LEFT);
        draw_box(cv,(RECT){rail,head-max(1,px(1)),all.right,head},0,hue(skin.line),1);
        RECT x = {all.right-px(42),px(14),all.right-px(14),px(42)};
        sheet_spot(cv,SClose,x);
        float f = sheet_warm(SClose);
        if (f > 0) draw_box(cv,x,7,hue(skin.hover),f);
        draw_icon_in(cv,IcClose,x,16,warm(skin.muted,skin.text,f));
    } else draw_card(cv,(RECT){px(10),px(10),all.right-px(10),px(42)},8,hue(skin.bg),hue(skin.line));
    int foot = history && sheet.closed ? px(44) : 0;
    if (foot) {
        RECT f = {px(10),all.bottom-foot,px(10)+px(200),all.bottom};
        draw_box(cv,(RECT){0,f.top,all.right,f.top+max(1,px(1))},0,hue(skin.line),1);
        WCHAR text[64] = L"Clear history";
        if (sheet.armed) swprintf_s(text,64,L"Delete %u closed note%ls for good?",sheet.closed,sheet.closed == 1 ? L"" : L"s");
        f.right = px(10)+sheet_font(text)+px(22);
        sheet_button(cv,SClear,f,text);
    }
    RECT body = {rail,head,all.right,all.bottom-foot};
    canvas_clip(cv,&body);
    int l = body.left+px(history ? 8 : 24), r = body.right-px(history ? 8 : 24), top = head+px(history ? 2 : 22);
    sheet.y = top-sheet.scroll;
    if (history) sheet_history(cv,l,r);
    else if (searching) sheet_found(cv,l,r,0);
    else if (sheet_open == SheetLook) sheet_look(cv,l,r);
    else if (sheet_open == SheetEditor) sheet_editor(cv,l,r);
    else if (sheet_open == SheetNotes) sheet_notes(cv,l,r);
    else if (sheet_open == SheetKeys) sheet_keys(cv,l,r);
    else sheet_about(cv,l,r);
    int whole = (int)(sheet.y+sheet.scroll)-top+px(history ? 8 : 30), seen = body.bottom-body.top;
    sheet.high = max(0,whole-seen);
    if (sheet.high) {
        int bar = max(px(28),seen*seen/whole), y = body.top+(int)((seen-bar)*(sheet.scroll/sheet.high));
        draw_box(cv,(RECT){all.right-px(7),y+px(2),all.right-px(3),y+bar-px(2)},2,hue(skin.faint),0.6f);
    }
    canvas_clip(cv,NULL);
}

static void sheet_place(void) {
    if (!sheet.win) return;
    RECT r = client();
    POINT at = {0,0};
    ClientToScreen(frame,&at);
    int w = min(r.right*94/100,px(900)), h = min(r.bottom*9/10,px(600)), x = (r.right-w)/2, y = (r.bottom-h)/2;
    if (sheet_open == SheetHistory) { w = min(px(400),r.right-px(16)); h = min(px(560),r.bottom-chrome_top()-px(40)); x = r.right-w-px(12); y = chrome_top()+px(4); }
    SetWindowPos(sheet.dim,NULL,at.x,at.y,r.right,r.bottom,SWP_NOACTIVATE|SWP_NOZORDER);
    SetWindowPos(sheet.win,HWND_TOP,at.x+x,at.y+y,w,h,SWP_NOACTIVATE);
    int history = sheet_open == SheetHistory;
    SetWindowPos(sheet.field,NULL,px(20),history ? px(17) : px(55),history ? w-px(40) : px(168),px(20),SWP_NOZORDER|SWP_NOACTIVATE|(history || w >= px(560) ? SWP_SHOWWINDOW : SWP_HIDEWINDOW));
    sheet_refresh();
}
static void sheet_close(void) {
    HWND win = sheet.win, dim = sheet.dim;
    if (!win) return;
    sheet.win = sheet.dim = sheet.field = NULL;
    sheet_open = 0;
    free(sheet.text);
    sheet.text = NULL;
    sheet.n_rows = 0;
    SetForegroundWindow(frame);
    SetFocus(editor ? editor : frame);
    DestroyWindow(win);
    DestroyWindow(dim);
    chrome_redraw();
}
static int CALLBACK font_seen(const LOGFONTW *f, const TEXTMETRICW *m, DWORD kind, LPARAM lp) {
    struct { WCHAR (*names)[LF_FACESIZE]; int n; } *all = (void*)lp;
    (void)m; (void)kind;
    if (*f->lfFaceName == L'@' || f->lfCharSet == SYMBOL_CHARSET || all->n >= 190) return 1;
    for (int i=0; i<all->n; i++) if (!wcscmp(all->names[i],f->lfFaceName)) return 1;
    wcscpy_s(all->names[all->n++],LF_FACESIZE,f->lfFaceName);
    return 1;
}
static int font_order(const void *a, const void *b) { return _wcsicmp(a,b); }
static void sheet_fonts(POINT at) {
    struct { WCHAR (*names)[LF_FACESIZE]; int n; } all = {calloc(190,sizeof(WCHAR[LF_FACESIZE])),0};
    if (!all.names) return;
    HDC dc = GetDC(NULL);
    LOGFONTW any = {.lfCharSet=ANSI_CHARSET};
    EnumFontFamiliesExW(dc,&any,font_seen,(LPARAM)&all,0);
    ReleaseDC(NULL,dc);
    qsort(all.names,all.n,sizeof *all.names,font_order);
    HMENU m = CreatePopupMenu();
    for (int i=0; i<all.n; i++) menu_row(m,2000+i,all.names[i],!wcscmp(all.names[i],set.font));
    int cmd = menu_show(m,at,TPM_RIGHTALIGN);
    if (cmd >= 2000 && cmd < 2000+all.n) { wcscpy_s(set.font,LF_FACESIZE,all.names[cmd-2000]); set_send(); }
    free(all.names);
}
static void sheet_show(int page);
static void sheet_click(int id) {
    static const WCHAR *const links[] = {L"https://github.com/TriptoAfsin/tPad",L"https://github.com/TriptoAfsin/tPad/issues",L"https://github.com/TriptoAfsin/tPad/blob/main/LICENSE"};
    if (id != SClear) sheet.armed = 0;
    if (id == SClose) { sheet_close(); return; }
    if (id >= SRow) { sheet.picked = id-SRow; sheet_close(); pending = 182; return; }
    if (id >= SFound) { int page = sheet_found(NULL,0,0,id); if (page) sheet_show(page); return; }
    if (id >= SPage) { sheet_show(id-SPage); return; }
    if (id == SSystem) pending = 36;
    else if (id == SLight || id == SDark) pending = 20+id-SLight;
    else if (id == STabs || id == SShelf) { if (chrome.shelf != (id == SShelf)) pending = 150; }
    else if (id >= SAccent && id < SOther) {
        int i = id-SAccent;
        if (!i) *set.accent = 0;
        else if (i == 1) wcscpy_s(set.accent,ARRAYSIZE(set.accent),L"windows");
        else swprintf_s(set.accent,ARRAYSIZE(set.accent),L"#%06X",accents[i-2]);
        set_send();
    } else if (id == SOther) {
        static COLORREF own[16];
        CHOOSECOLORW pick = {.lStructSize=sizeof pick,.hwndOwner=sheet.win,.rgbResult=hue(skin.accent),.lpCustColors=own,.Flags=CC_FULLOPEN|CC_RGBINIT};
        if (ChooseColorW(&pick)) {
            swprintf_s(set.accent,ARRAYSIZE(set.accent),L"#%02X%02X%02X",GetRValue(pick.rgbResult),GetGValue(pick.rgbResult),GetBValue(pick.rgbResult));
            set_send();
        }
    } else if (id >= SSkin && id < SSkin+SkinCount) {
        const Skin *s = &skins[id-SSkin];
        wcscpy_s(s->dark ? set.dark : set.light,40,s->name);
        set_send();
    } else if (id == SFont) {
        for (int i=0; i<sheet.n; i++) if (sheet.spots[i].id == SFont) {
            POINT at = {sheet.spots[i].r.right,sheet.spots[i].r.bottom+px(4)};
            ClientToScreen(sheet.win,&at);
            sheet_fonts(at);
            break;
        }
    } else if (id == SLess || id == SMore) { set.size = max(9.0f,min(32.0f,set.size+(id == SMore ? 1 : -1))); set_send(); }
    else if (id == SZoom) pending = 32;
    else if (id == SWrap) pending = 28;
    else if (id == SNumbers) { set.numbers = !set.numbers; set_send(); }
    else if (id == SSpeed) { set.speed_up = !set.speed_up; set_send(); }
    else if (id == SFolder) { WCHAR dir[MAX_PATH]; np_folder(dir); ShellExecuteW(sheet.win,L"open",dir,NULL,NULL,SW_SHOWNORMAL); }
    else if (id == SClear) { if (sheet.armed) pending = 184; sheet.armed = !sheet.armed; }
    else if (id >= SSource && id <= SLicence) ShellExecuteW(sheet.win,L"open",links[id-SSource],NULL,NULL,SW_SHOWNORMAL);
    sheet_refresh();
}
static int sheet_hit(POINT p) {
    for (int i=sheet.n-1; i>=0; i--) if (PtInRect(&sheet.spots[i].r,p)) return sheet.spots[i].id;
    return 0;
}
static LRESULT CALLBACK sheet_proc(HWND h, UINT msg, WPARAM wp, LPARAM lp) {
    POINT p = {(short)LOWORD(lp),(short)HIWORD(lp)};
    if (h == sheet.dim) {
        if (msg == WM_LBUTTONDOWN) { sheet_close(); return 0; }
        if (msg == WM_MOUSEACTIVATE) return MA_NOACTIVATE;
        return DefWindowProcW(h,msg,wp,lp);
    }
    switch (msg) {
    case WM_ERASEBKGND: return 1;
    case WM_PAINT: {
        PAINTSTRUCT ps;
        HDC dc = BeginPaint(h,&ps);
        Canvas cv;
        RECT r;
        GetClientRect(h,&r);
        if (sheet.win == h && !IsRectEmpty(&r) && canvas_open(&cv,dc,r)) { sheet_paint(&cv); canvas_close(&cv,dc); }
        EndPaint(h,&ps);
        return 0;
    }
    case WM_CTLCOLOREDIT: return look_brush((HDC)wp,hue(skin.text),hue(skin.bg));
    case WM_COMMAND:
        if ((HWND)lp == sheet.field && HIWORD(wp) == EN_CHANGE && !sheet.loading) {
            GetWindowTextW(sheet.field,sheet.query,ARRAYSIZE(sheet.query));
            sheet.scroll = sheet.scroll_to = 0;
            sheet.focus = sheet.armed = 0;
            // Searching every note waits until typing pauses.
            if (sheet_open == SheetHistory) SetTimer(h,1,120,NULL);
            sheet_refresh();
        }
        return 0;
    case WM_TIMER: KillTimer(h,1); pending = 181; return 0;
    case WM_MOUSEMOVE: {
        TRACKMOUSEEVENT track = {sizeof track,TME_LEAVE,h,0};
        int id = sheet_hit(p);
        TrackMouseEvent(&track);
        sheet_hover(id);
        return 0;
    }
    case WM_MOUSELEAVE: sheet_hover(0); return 0;
    case WM_LBUTTONDOWN: { int id = sheet_hit(p); sheet.focus = 0; if (id) sheet_click(id); return 0; }
    case WM_MOUSEWHEEL: sheet.scroll_to = max(0.0f,min((float)sheet.high,sheet.scroll_to-(float)GET_WHEEL_DELTA_WPARAM(wp)/WHEEL_DELTA*px(90))); return 0;
    case WM_CLOSE: sheet_close(); return 0;
    }
    return DefWindowProcW(h,msg,wp,lp);
}
static void sheet_show(int page) {
    if (hidden) return;
    if (!sheet.win) {
        WNDCLASSW cls = {.lpfnWndProc=sheet_proc,.hInstance=instance,.lpszClassName=L"tPadBlood.Sheet",.hCursor=LoadCursorW(NULL,IDC_ARROW),.hbrBackground=GetStockObject(BLACK_BRUSH),.style=CS_DROPSHADOW};
        RegisterClassW(&cls);
        sheet.dim = CreateWindowExW(WS_EX_LAYERED|WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW,cls.lpszClassName,L"",WS_POPUP,0,0,1,1,frame,NULL,instance,NULL);
        sheet.win = CreateWindowExW(WS_EX_TOOLWINDOW,cls.lpszClassName,page == SheetHistory ? L"History" : L"Settings",WS_POPUP|WS_CLIPCHILDREN,0,0,1,1,sheet.dim ? sheet.dim : frame,NULL,instance,NULL);
        if (!sheet.win) { if (sheet.dim) DestroyWindow(sheet.dim); sheet.dim = NULL; return; }
        sheet.field = CreateWindowExW(0,L"EDIT",L"",WS_CHILD|ES_AUTOHSCROLL,0,0,0,0,sheet.win,NULL,instance,NULL);
        SendMessageW(sheet.field,WM_SETFONT,(WPARAM)draw_font(FontSmall),FALSE);
        SendMessageW(sheet.field,0x1501,TRUE,(LPARAM)(page == SheetHistory ? L"Search every note" : L"Search settings"));
        if (look.attribute) {
            int round = 2;
            COLORREF edge = hue(skin.line);
            look.attribute(sheet.win,33,&round,sizeof round);
            look.attribute(sheet.win,34,&edge,sizeof edge);
        }
        SetLayeredWindowAttributes(sheet.dim,0,page == SheetHistory ? 1 : 110,LWA_ALPHA);
    }
    sheet_open = page;
    sheet.scroll = sheet.scroll_to = 0;
    sheet.focus = sheet.armed = sheet.hot = sheet.n_fade = 0;
    *sheet.query = 0;
    sheet.loading = 1;
    SetWindowTextW(sheet.field,L"");
    sheet.loading = 0;
    sheet_place();
    ShowWindow(sheet.dim,SW_SHOWNOACTIVATE);
    ShowWindow(sheet.win,SW_SHOW);
    SetFocus(sheet.field);
    if (page == SheetHistory) pending = 181;
    chrome_redraw();
}
static void sheet_toggle(int page) { if (sheet_open == page || (page == SheetLook && sheet_open > SheetHistory)) sheet_close(); else { if ((sheet_open == SheetHistory) != (page == SheetHistory)) sheet_close(); sheet_show(page); } }
static int sheet_moving(void) { return sheet.win && (sheet.scroll != sheet.scroll_to || fade_moving(sheet.fades,sheet.n_fade,sheet.hot)); }
static void sheet_step(double ms) {
    if (sheet.win && fade_moving(sheet.fades,sheet.n_fade,sheet.hot)) { fade_step(sheet.fades,&sheet.n_fade,sheet.hot,ms); sheet_refresh(); }
    if (sheet.win && ease(&sheet.scroll,sheet.scroll_to,ms)) { if (fabsf(sheet.scroll-sheet.scroll_to) < 0.5f) sheet.scroll = sheet.scroll_to; sheet_refresh(); }
}
// Keys while the panel is open. Nothing reaches the note behind it.
static int sheet_translate(MSG *msg) {
    if (!sheet.win || (msg->hwnd != sheet.win && msg->hwnd != sheet.field)) return 0;
    if (msg->message == WM_KEYDOWN || msg->message == WM_SYSKEYDOWN) {
        int key = (int)msg->wParam, ctrl = GetKeyState(VK_CONTROL) < 0, shift = GetKeyState(VK_SHIFT) < 0;
        if (key == VK_ESCAPE || (ctrl && key == VK_OEM_COMMA) || (ctrl && shift && key == 'F')) { sheet_close(); return 1; }
        if (key == VK_TAB || (sheet_open == SheetHistory && (key == VK_DOWN || key == VK_UP))) {
            int at = -1, step = key == VK_UP || (key == VK_TAB && shift) ? -1 : 1;
            for (int i=0; i<sheet.n; i++) if (sheet.spots[i].id == sheet.focus) at = i;
            if (sheet.n) {
                at = at < 0 ? (step > 0 ? 0 : sheet.n-1) : at+step;
                sheet.focus = at < 0 || at >= sheet.n ? 0 : sheet.spots[at].id;
                // Bring a row at the edge fully into view, and with it the next one.
                if (sheet.focus) { RECT r, s = sheet.spots[at].r; GetClientRect(sheet.win,&r); if (s.bottom > r.bottom-px(60)) sheet.scroll_to = min((float)sheet.high,sheet.scroll_to+px(120)); else if (s.top < px(110) && step < 0) sheet.scroll_to = max(0.0f,sheet.scroll_to-px(120)); }
            }
            sheet_refresh();
            return 1;
        }
        if (key == VK_RETURN || (key == VK_SPACE && sheet.focus)) {
            int id = sheet.focus ? sheet.focus : sheet_open == SheetHistory && sheet.n_rows ? SRow : *sheet.query ? SFound : 0;
            if (id) sheet_click(id);
            return 1;
        }
        if (key == VK_NEXT || key == VK_PRIOR) { sheet.scroll_to = max(0.0f,min((float)sheet.high,sheet.scroll_to+(key == VK_NEXT ? px(400) : -px(400)))); return 1; }
        if (sheet.focus && !ctrl && key != VK_SHIFT) { sheet.focus = 0; sheet_refresh(); }
    }
    if (msg->message == WM_MOUSEWHEEL) msg->hwnd = sheet.win;
    TranslateMessage(msg);
    DispatchMessageW(msg);
    return 1;
}
// Rows of the history: title, line, when, where the match starts and how long it is, separated by tabs.
void np_history(const WCHAR *text, size_t len) {
    (void)len;
    if (sheet_open != SheetHistory) return;
    free(sheet.text);
    sheet.n_rows = 0;
    sheet.text = _wcsdup(text);
    for (WCHAR *s = sheet.text; s && *s && sheet.n_rows < ARRAYSIZE(sheet.rows); ) {
        WCHAR *part[5] = {0}, *end = wcschr(s,L'\n');
        if (end) *end = 0;
        for (int i=0; i<5 && s; i++) { part[i] = s; s = wcschr(s,L'\t'); if (s) *s++ = 0; }
        if (part[4]) {
            int size = (int)wcslen(part[1]), at = min(size,max(0,_wtoi(part[3])));
            sheet.rows[sheet.n_rows++] = (SheetRow){part[0],part[1],part[2],at,min(size-at,max(0,_wtoi(part[4])))};
        }
        s = end ? end+1 : NULL;
    }
    sheet_refresh();
}
