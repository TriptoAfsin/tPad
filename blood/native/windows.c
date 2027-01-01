#define UNICODE
#define _UNICODE
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <commctrl.h>
#include <commdlg.h>
#include <shellapi.h>
#include <shlobj.h>
#include <richedit.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include <wchar.h>

static HWND frame, tabs, editor, *edits;
static HMENU menu_bar, format_menu;
static int count;

static HINSTANCE instance;
static HMODULE rich;
static HANDLE session_lock;
static HFONT ui_font;
static int hidden, engine_mode, pending, changed, suppress_change, dpi;
static int zoom = 100, flags, theme, theme_choice;
static HWND last_focus;
static wchar_t chosen[32768];
static HDROP drop;
static UINT drop_index;
static const WCHAR frame_class[] = L"tPadBlood.Frame";

#include "viewport.h"
#define NP_HAS_VIEWPORT_ENGINE 1
static NpViewport *engine_vp;
static uint64_t engine_status_line = 1, engine_status_col = 1, engine_status_cursors = 1;
uint64_t np_vp_active(void) { return (uint64_t)(uintptr_t)engine_vp; }

#include "workspace.h"
#include "search.h"

static const WCHAR *np_sheet_query(void);
uint32_t np_search_text(int which, WCHAR *buf, size_t cap) {
    const WCHAR *src = which == 2 ? np_sheet_query() : which == 1 ? search_replacement : search_query;
    size_t len = wcslen(src);
    if (!buf || !cap) return (uint32_t)len;
    size_t n = len < cap - 1 ? len : cap - 1;
    if (n) wmemcpy(buf, src, n);
    buf[n] = 0;
    return (uint32_t)n;
}

static uint64_t np_picked(int which);
uint64_t np_search_state(int which) {
    if (which == 1) return engine_goto_line;
    if (which >= 2) return np_picked(which);
    uint64_t bits = 0;
    if (search_options & FR_MATCHCASE) bits |= 1;
    if (search_options & FR_WHOLEWORD) bits |= 2;
    if (search_wrap) bits |= 4;
    if (engine_mode && search_regex) bits |= 8;
    return bits;
}

void np_search_status(const WCHAR *text, size_t len) {
    if (!search_window) return;
    WCHAR tmp[96];
    size_t n = len < ARRAYSIZE(tmp) - 1 ? len : ARRAYSIZE(tmp) - 1;
    if (n && text) wmemcpy(tmp, text, n);
    tmp[n] = 0;
    SetDlgItemTextW(search_window, FindStatus, tmp);
}

static void refresh_status(void);
static void layout(void);

void np_vp_status_cursor(uint64_t line1, uint64_t col1, uint64_t cursors) {
    uint64_t l = line1 > 0 ? line1 : 1;
    uint64_t c = col1 > 0 ? col1 : 1;
    uint64_t n = cursors > 0 ? cursors : 1;
    if (engine_status_line != l || engine_status_col != c || engine_status_cursors != n) {
        engine_status_line = l;
        engine_status_col = c;
        engine_status_cursors = n;
        if (frame) refresh_status();
    }
}

static HMENU submenu(HMENU parent, const WCHAR *label) {
    HMENU menu = CreatePopupMenu();
    AppendMenuW(parent, MF_POPUP, (UINT_PTR)menu, label);
    return menu;
}
static void item(HMENU m, int id, const WCHAR *s) {
    AppendMenuW(m, s ? MF_STRING : MF_SEPARATOR, id, s);
}
#include "encodings.h"
#include "preferences.h"
int32_t np_prefs_highlight(void) {
    return prefs.highlight ? 1 : 0;
}
#include "chrome.h"
#include "palette.h"
#include "menu.h"
#include "sheet.h"
#include "bar.h"
// 2: the tab a menu or click was about. 3: the row picked in the history.
static const WCHAR *np_sheet_query(void) { return sheet.query; }
static uint64_t np_picked(int which) { return which == 4 ? bar.want : which == 2 ? (uint64_t)max(0,chrome.menu_tab) : (uint64_t)max(0,sheet.picked); }
// Every command. Shortcuts are read from these labels, and the command palette lists them.
static HMENU build_menu(void) {
    HMENU bar = CreatePopupMenu(), m = submenu(bar,L"&File"), t;
    item(m,1,L"&New note\tCtrl+T");
    item(m,2,L"&Open...\tCtrl+O");
    item(m,12,L"&Import NotepadGo session...");
    item(m,0,NULL);
    item(m,3,L"&Save to file\tCtrl+S");
    item(m,4,L"Save &as...\tCtrl+Shift+S");
    item(m,5,L"Save a&ll\tCtrl+Alt+S");
    item(m,0,NULL);
    item(m,154,L"Rena&me\tF2");
    item(m,155,L"&Pin or unpin\tCtrl+Shift+P");
    item(m,156,L"&Duplicate note\tCtrl+Shift+D");
    item(m,0,NULL);
    item(m,6,L"&Close note\tCtrl+W");
    item(m,7,L"&Reopen closed note\tCtrl+Shift+T");
    item(m,10,L"E&xit\tAlt+F4");
    m = submenu(bar,L"&Edit");
    item(m,70,L"&Undo\tCtrl+Z");
    item(m,71,L"&Redo\tCtrl+Y");
    item(m,0,NULL);
    item(m,72,L"Cu&t\tCtrl+X");
    item(m,73,L"&Copy\tCtrl+C");
    item(m,74,L"&Paste\tCtrl+V");
    item(m,75,L"&Delete\tDel");
    item(m,76,L"Select &all\tCtrl+A");
    item(m,109,L"Select next occurrence\tCtrl+Alt+D");
    item(m,112,L"Select all occurrences\tAlt+F3");
    item(m,113,L"Split selection into lines\tCtrl+Shift+L");
    item(m,114,L"Select line\tCtrl+L");
    item(m,115,L"Add caret above\tCtrl+Alt+Up");
    item(m,116,L"Add caret below\tCtrl+Alt+Down");
    item(m,0,NULL);
    item(m,168,L"Duplicate l&ine\tCtrl+D");
    item(m,167,L"D&elete line\tCtrl+Shift+K");
    item(m,140,L"Move line &up\tAlt+Up");
    item(m,141,L"Move line d&own\tAlt+Down");
    item(m,142,L"Duplicate line up\tShift+Alt+Up");
    item(m,143,L"Duplicate line down\tShift+Alt+Down");
    item(m,144,L"Word co&mpletion\tCtrl+Space");
    item(m,0,NULL);
    item(m,145,L"Toggle &fold\tCtrl+Shift+[");
    item(m,147,L"Fold a&ll\tCtrl+Alt+[");
    item(m,146,L"Unfold &all\tCtrl+Shift+]");
    item(m,0,NULL);
    item(m,77,L"Insert date and time\tF5");
    item(m,0,NULL);
    item(m,100,L"&Find...\tCtrl+F");
    item(m,101,L"&Replace...\tCtrl+H");
    item(m,102,L"Find &next\tF3");
    item(m,103,L"Find &previous\tShift+F3");
    item(m,104,L"&Go to line...\tCtrl+G");
    m = submenu(bar,L"&Tools");
    item(m,153,L"Search &Google\tCtrl+E");
    item(m,158,L"&New note from selection\tCtrl+Shift+N");
    item(m,159,L"Copy as code &block\tCtrl+Shift+C");
    t = submenu(m,L"Change &case");
    item(t,400,L"UPPERCASE\tCtrl+Shift+U");
    item(t,401,L"lowercase\tCtrl+U");
    item(t,402,L"Title Case");
    item(t,403,L"camelCase");
    item(t,404,L"snake_case");
    item(t,405,L"kebab-case");
    t = submenu(m,L"&Lines");
    item(t,410,L"Sort lines");
    item(t,411,L"Reverse lines");
    item(t,412,L"Remove duplicate lines");
    item(t,413,L"Remove blank lines");
    item(t,414,L"Trim line ends");
    item(t,415,L"Join lines into one");
    t = submenu(m,L"Con&vert");
    item(t,420,L"Format JSON\tCtrl+Shift+J");
    item(t,421,L"Minify JSON");
    item(t,422,L"Encode Base64");
    item(t,423,L"Decode Base64");
    item(t,424,L"Encode for URL");
    item(t,425,L"Decode from URL");
    t = submenu(m,L"&Markdown");
    item(t,160,L"Bold\tCtrl+B");
    item(t,161,L"Italic\tCtrl+I");
    item(t,162,L"Link\tCtrl+K");
    item(t,431,L"Quote");
    item(t,432,L"Checklist\tCtrl+Enter");
    m = submenu(bar,L"&View");
    item(m,148,L"Command &palette...\tCtrl+Shift+Space");
    item(m,149,L"&Quick switch note...\tCtrl+P");
    item(m,151,L"&History\tCtrl+Shift+F");
    item(m,130,L"&Settings\tCtrl+,");
    item(m,0,NULL);
    item(m,150,L"&Tabs or shelf\tCtrl+Shift+E");
    t = submenu(m,L"T&heme");
    item(t,36,L"System");
    item(t,20,L"Light");
    item(t,21,L"Dark");
    item(m,28,L"&Word wrap\tAlt+Z");
    item(m,29,L"Always on &top\tCtrl+Alt+T");
    item(m,157,L"&Full screen\tF11");
    item(m,0,NULL);
    item(m,30,L"Zoom &in\tCtrl++");
    item(m,31,L"Zoom &out\tCtrl+-");
    item(m,32,L"Reset zoom\tCtrl+0");
    item(m,0,NULL);
    item(m,8,L"Next note\tCtrl+Tab");
    item(m,9,L"Previous note\tCtrl+Shift+Tab");
    m = format_menu = submenu(m,L"File &format");
    t = submenu(m,L"Line endings");
    item(t,60,L"Windows (CRLF)");
    item(t,61,L"Unix (LF)");
    item(t,62,L"Classic Mac (CR)");
    t = submenu(m,L"Encoding");
    item(t,63,L"UTF-8");
    item(t,64,L"UTF-8 BOM");
    item(t,65,L"UTF-16 LE");
    item(t,66,L"UTF-16 BE");
    legacy_menus(m);
    m = submenu(bar,L"&Help");
    item(m,152,L"&Keyboard shortcuts\tF1");
    item(m,134,L"&About tPad");
    if (!engine_mode) for (int id=140; id<=147; id++) EnableMenuItem(bar,(UINT)id,MF_BYCOMMAND|MF_GRAYED);
    return bar;
}

static void refresh_status(void) {
    RECT r;
    GetClientRect(frame,&r);
    r.top = r.bottom - chrome_bottom();
    InvalidateRect(frame,&r,FALSE);
}

static void paint_frame(void) {
    PAINTSTRUCT ps;
    HDC target = BeginPaint(frame,&ps);
    Canvas cv;
    if (!IsRectEmpty(&ps.rcPaint) && canvas_open(&cv,target,ps.rcPaint)) { chrome_paint(&cv); canvas_close(&cv,target); }
    EndPaint(frame,&ps);
}
static void layout(void) {
    RECT card = page_card();
    if (editor) MoveWindow(editor,card.left+px(1),card.top+px(6),max(1,card.right-card.left-px(2+BarWide)),max(1,card.bottom-card.top-px(12)),TRUE);
    if (!hidden) bar_place(card);
    if (search_window) {
        // A small panel over the top right corner of the page.
        int w = min(px(470),card.right-card.left-px(24));
        POINT at = {card.right-px(12)-w,card.top+px(10)};
        ClientToScreen(frame,&at);
        MoveWindow(search_window,at.x,at.y,w,find_height(w),TRUE);
    }
    if (palette.win) palette_layout();
    sheet_place();
    chrome_place();
    InvalidateRect(frame,NULL,FALSE);
}

static void apply_style(HWND edit, int change_font) {
    look_control(edit);
    Colors c = colors();
    CHARFORMAT2W f = { .cbSize=sizeof f, .dwMask=CFM_COLOR|CFM_FACE|CFM_SIZE,
                       .crTextColor=c.ink, .yHeight=prefs.points*20 };
    // Keep per-script fallback fonts when switching colors or wrap.
    if (!change_font) f.dwMask = CFM_COLOR;
    wcscpy_s(f.szFaceName,LF_FACESIZE,prefs.face);
    suppress_change++;
    if (editor == edit) SendMessageW(edit,WM_SETREDRAW,FALSE,0);
    SendMessageW(edit,EM_SETBKGNDCOLOR,0,c.page);
    SendMessageW(edit,EM_SETCHARFORMAT,SCF_ALL,(LPARAM)&f);
    SendMessageW(edit,EM_SETTARGETDEVICE,0,flags&1 ? 0 : 1);
    SendMessageW(edit,EM_SETMARGINS,EC_LEFTMARGIN|EC_RIGHTMARGIN,MAKELPARAM(px(16),px(12)));
    SendMessageW(edit,EM_SETZOOM,zoom,100);
    if (editor == edit) SendMessageW(edit,WM_SETREDRAW,TRUE,0);
    InvalidateRect(edit,NULL,TRUE);
    suppress_change--;
}
void np_style(uint64_t t, uint64_t z, uint64_t options) {
    int dark = t <= 1 ? (int)t : look_system_dark();
    int next = skin_find(dark ? set.dark : set.light,dark);
    Skin dressed = skin_dressed(next);
    int restyle = memcmp(&skin,&dressed,sizeof skin) || ((flags ^ options) & 1);
    theme = next;
    skin = dressed;
    skin_code = *set.accent ? 100+theme : theme;
    if (*set.accent) {
        static int turn;
        // A new number each time, so the text window notices another accent on the same theme.
        skin_code += 100*(turn = (turn+1)%50);
        np_vp_set_skin(&skin);
    }
    prefs.points = max(1,(int)(set.size*0.75f+0.5f));
    wcscpy_s(prefs.face,LF_FACESIZE,set.font);
    theme_choice = (int)min(t,7);
    zoom = z >= 50 && z <= 300 ? (int)z : 100;
    flags = (int)options;
    if (engine_mode && engine_vp) {
        np_vp_set_style(engine_vp, set.font, set.size*0.75f, (uint32_t)zoom, (uint32_t)dpi, skin_code, flags & 1);
    } else {
        for (int i=0; i<count; i++) {
            if (!edits[i]) continue;
            if (restyle) apply_style(edits[i],0);
            else SendMessageW(edits[i],EM_SETZOOM,zoom,100);
        }
    }
    SetWindowPos(frame,flags&2 ? HWND_TOPMOST : HWND_NOTOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE);
    HMENU m = menu_bar;
    int chosen_theme = theme_choice == 7 ? 36 : 20+theme_choice;
    for (int id=20; id<=21; id++) CheckMenuItem(m,id,MF_UNCHECKED);
    CheckMenuItem(m,36,MF_UNCHECKED);
    CheckMenuRadioItem(m,chosen_theme,chosen_theme,chosen_theme,MF_BYCOMMAND);
    if (restyle) {
        look_app(frame);
        if (chrome.tips) look_control(chrome.tips);
        if (search_window) RedrawWindow(search_window,NULL,NULL,RDW_INVALIDATE|RDW_ALLCHILDREN);
    }
    CheckMenuItem(m,28,flags&1 ? MF_CHECKED : MF_UNCHECKED);
    CheckMenuItem(m,29,flags&2 ? MF_CHECKED : MF_UNCHECKED);
    sheet_refresh();
    layout();
}

static uint64_t rich_revision, rich_painted_revision, rich_paint_count, rich_scroll_paints;
static LRESULT rich_painted_top;
static LRESULT CALLBACK child_proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp,
                                   UINT_PTR id, DWORD_PTR data) {
    if (hwnd == editor && msg == NP_OBSERVE_FRAME) {
        switch (wp) {
        case NP_EDIT_REVISION: return (LRESULT)rich_revision;
        case NP_PAINT_REVISION: return (LRESULT)rich_painted_revision;
        case NP_SCROLL_PAINT: return (LRESULT)rich_scroll_paints;
        case NP_PAINT_COUNT: return (LRESULT)rich_paint_count;
        }
        return 0;
    }
    if (hwnd != tabs && multi_message(hwnd,msg,wp,lp)) return 0;
    if (hwnd==editor && msg==WM_PAINT) {
        // The overlays below assume every pixel is freshly drawn text.
        if (find_active(hwnd)) InvalidateRect(hwnd,NULL,FALSE);
        LRESULT result=DefSubclassProc(hwnd,msg,wp,lp);
        syntax_paint(hwnd);
        find_paint(hwnd,colors());
        multi_paint(hwnd);
        LRESULT top = SendMessageW(hwnd,EM_GETFIRSTVISIBLELINE,0,0);
        if (top != rich_painted_top) ++rich_scroll_paints;
        rich_painted_top = top;
        rich_painted_revision = rich_revision;
        ++rich_paint_count;
        return result;
    }
    if (msg == WM_DROPFILES) return SendMessageW(frame,msg,wp,lp);
    if (msg == WM_MOUSEWHEEL && (GET_KEYSTATE_WPARAM(wp) & MK_CONTROL)) {
        pending = GET_WHEEL_DELTA_WPARAM(wp)>0 ? 30 : 31;
        return 0;
    }
    if (msg == WM_CONTEXTMENU) {
        POINT p = { (short)LOWORD(lp),(short)HIWORD(lp) };
        if (p.x == -1 && p.y == -1) {
            GetCaretPos(&p);
            ClientToScreen(hwnd,&p);
        }
        open_menu(HitEditor,p);
        return 0;
    }
    return DefSubclassProc(hwnd,msg,wp,lp);
}

static LRESULT text_length(HWND hwnd) {
    GETTEXTLENGTHEX spec = { GTL_PRECISE|GTL_NUMCHARS,1200 };
    return SendMessageW(hwnd,EM_GETTEXTLENGTHEX,(WPARAM)&spec,0);
}

// WM_SETTEXT can spend quadratic time assigning fonts in a large document
// with alternating scripts. Let RichEdit consume bounded UTF-16 chunks
// instead. EM_STREAMIN calls us synchronously while Blood owns the buffer.
typedef struct {
    const WCHAR *next;
    size_t left;
} TextSource;

static DWORD CALLBACK read_text(DWORD_PTR cookie, BYTE *out, LONG capacity, LONG *written) {
    TextSource *src = (TextSource *)cookie;
    *written = 0;
    if (!src->left) return 0;
    if (capacity < (LONG)sizeof(WCHAR)) return ERROR_INSUFFICIENT_BUFFER;
    size_t n = min(src->left, (size_t)capacity / sizeof(WCHAR));
    if (n < src->left && IS_HIGH_SURROGATE(src->next[n-1])) n--;
    if (!n) return ERROR_INSUFFICIENT_BUFFER;
    *written = (LONG)(n * sizeof(WCHAR));
    memcpy(out, src->next, *written);
    src->next += n;
    src->left -= n;
    return 0;
}

static int load_text(HWND edit, const WCHAR *text, size_t units) {
    if (!units) return 1;
    TextSource source = {text, units};
    EDITSTREAM stream = {.dwCookie=(DWORD_PTR)&source, .pfnCallback=read_text};
    // Suppress font-run detection only for large ASCII inputs. Other
    // scripts and emoji need RichEdit's fallback fonts even on first paint.
    int ascii = units >= 65536;
    for (size_t i=0; ascii && i<units; ++i) if (text[i]>127) ascii=0;
    LRESULT lang = ascii ? SendMessageW(edit,EM_GETLANGOPTIONS,0,0) : 0;
    if (ascii) SendMessageW(edit,EM_SETLANGOPTIONS,0,lang & ~IMF_AUTOFONT);
    SendMessageW(edit, EM_STREAMIN, SF_TEXT|SF_UNICODE, (LPARAM)&stream);
    if (ascii) SendMessageW(edit,EM_SETLANGOPTIONS,0,lang);
    return !stream.dwError && !source.left && text_length(edit) == (LRESULT)units;
}
// Restored background tabs have a label but no RichEdit until selected.
int np_reserve(void) {
    if (count>=64000) return 0;
    HWND *grown=realloc(edits,(count+1)*sizeof *edits);
    if (!grown) return 0;
    edits=grown;
    TabFace *wider = realloc(faces,(count+1)*sizeof *faces);
    if (!wider) return 0;
    faces = wider;
    // Tabs that were open last time are simply there. New ones grow in.
    faces[count] = (TabFace){.title=L"New note",.grow=!hidden && IsWindowVisible(frame) ? 0.02f : 1};
    TCITEMW ti={.mask=TCIF_TEXT,.pszText=L"Untitled"};
    if (TabCtrl_InsertItem(tabs,count,&ti)<0) return 0;
    edits[count++]=NULL;
    return 1;
}
int np_ready(uint64_t index) {
    if (engine_mode) return index<(uint64_t)count;
    return index<(uint64_t)count && edits[index]!=NULL;
}
int np_load(uint64_t index,const WCHAR *text,size_t len) {
    if (engine_mode) {
        if (index>=(uint64_t)count) return 0;
        edits[index] = editor;
        return 1;
    }
    if (index>=(uint64_t)count || edits[index] || !len || len>INT_MAX) return 0;
    HWND h = CreateWindowExW(WS_EX_ACCEPTFILES,MSFTEDIT_CLASS,L"",
        WS_CHILD|WS_VSCROLL|WS_HSCROLL|ES_MULTILINE|ES_AUTOVSCROLL|ES_AUTOHSCROLL|ES_NOHIDESEL|ES_WANTRETURN,
        0,0,0,0,frame,NULL,instance,NULL);
    if (!h) return 0;
    SendMessageW(h,EM_SETTEXTMODE,TM_PLAINTEXT|TM_MULTILEVELUNDO|TM_MULTICODEPAGE,0);
    SendMessageW(h,EM_EXLIMITTEXT,0,INT_MAX-1);
    apply_style(h,1);
    if (!load_text(h,text,len-1)) {
        DestroyWindow(h);
        return 0;
    }
    SendMessageW(h,EM_EMPTYUNDOBUFFER,0,0);
    SendMessageW(h,EM_SETEVENTMASK,0,ENM_CHANGE|ENM_SELCHANGE);
    SetWindowSubclass(h,child_proc,1,0);
    edits[index]=h;
    return 1;
}
int np_add(const WCHAR *text,size_t len) {
    if (!np_reserve()) return 0;
    if (np_load(count-1,text,len)) return 1;
    TabCtrl_DeleteItem(tabs,--count);
    return 0;
}
void np_select(uint64_t index) {
    if (!np_ready(index)) return;
    if (engine_mode) {
        TabCtrl_SetCurSel(tabs,(int)index);
        tabs_show((int)index);
        layout();
        if (editor) ShowWindow(editor,SW_SHOW);
        if (!hidden && editor && !sheet.win && !chrome.rename && !find_focus()) SetFocus(editor);
        return;
    }
    if (editor && editor != edits[index]) ShowWindow(editor,SW_HIDE);
    if (editor != edits[index]) multi_clear();
    editor = edits[index];
    TabCtrl_SetCurSel(tabs,(int)index);
    layout();
    ShowWindow(editor,SW_SHOW);
    if (!hidden && !find_focus()) SetFocus(editor);
    if (search_window && find.edit != editor) {
        // Matches and notes all belonged to the previous tab.
        find.note = 0;
        find.origin = 0;
        InvalidateRect(search_window,NULL,FALSE);
        find_update();
    }
}
void np_remove(uint64_t index) {
    if (index >= (uint64_t)count) return;
    if (!engine_mode) {
        if (editor == edits[index]) { multi_clear(); editor = NULL; }
        if (edits[index]) DestroyWindow(edits[index]);
    }
    TabCtrl_DeleteItem(tabs,(int)index);
    count--;
    if (!hidden && chrome.n_ghost < ARRAYSIZE(chrome.ghosts)) chrome.ghosts[chrome.n_ghost++] = (Ghost){faces[index],(int)index};
    memmove(faces+index,faces+index+1,(count-index)*sizeof *faces);
    memmove(edits+index,edits+index+1,(count-index)*sizeof *edits);
    tab_path_remove((int)index, count);
}
void np_tab_path(uint64_t index, const WCHAR *path, size_t len) {
    (void)len;
    tab_path_set((int)index, path);
}
// What a tab shows: its title, and TabDirty, TabPinned and TabGhost.
void np_face(uint64_t index, uint64_t bits) {
    if (index < (uint64_t)count && faces[index].flags != (int)bits) { faces[index].flags = (int)bits; chrome_redraw(); }
}
void np_label(uint64_t index, const WCHAR *caption, size_t len, const WCHAR *info, size_t n) {
    if (index >= (uint64_t)count || !len || !n) return;
    if (wcsncmp(faces[index].title,caption,ARRAYSIZE(faces[index].title)-1)) {
        TCITEMW ti = { .mask=TCIF_TEXT, .pszText=(WCHAR*)caption };
        TabCtrl_SetItem(tabs,(int)index,&ti);
        wcsncpy_s(faces[index].title,ARRAYSIZE(faces[index].title),caption,_TRUNCATE);
        chrome_redraw();
    }
    if (engine_mode) {
        if ((int)index != TabCtrl_GetCurSel(tabs)) return;
    } else if (!editor || edits[index] != editor) return;
    WCHAR title[512];
    _snwprintf_s(title,ARRAYSIZE(title),_TRUNCATE,L"%ls - tPad",caption);
    SetWindowTextW(frame,title);
    // Encoding, line ending, zoom, counts and language, separated by tabs. Empty ones aren't shown.
    for (int i=0; i<ARRAYSIZE(chrome.info); i++) {
        size_t part = wcscspn(info,L"\t");
        wcsncpy_s(chrome.info[i],ARRAYSIZE(chrome.info[i]),info,min(part,ARRAYSIZE(chrome.info[i])-1));
        info += part+(info[part] != 0);
    }
    if (*chrome.info[3]) wcscpy_s(chrome.counts,ARRAYSIZE(chrome.counts),chrome.info[3]);
    chrome_status();
    refresh_status();
}
// The settings: light theme, dark theme, accent and font, one a line. Bits: 1 shelf, 2 line numbers.
void np_look(const WCHAR *names, size_t len, float size, uint64_t bits) {
    (void)len;
    struct { WCHAR *to; int most; } part[] = {{set.light,ARRAYSIZE(set.light)},{set.dark,ARRAYSIZE(set.dark)},{set.accent,ARRAYSIZE(set.accent)},{set.font,LF_FACESIZE}};
    for (int i=0; i<ARRAYSIZE(part); i++) {
        size_t n = wcscspn(names,L"\n");
        wcsncpy_s(part[i].to,part[i].most,names,min(n,(size_t)part[i].most-1));
        names += n+(names[n] != 0);
    }
    set.size = size >= 9 && size <= 32 ? size : 14;
    set.numbers = (bits&2) != 0;
    set.speed_up = (bits&4) != 0;
    if (engine_vp) np_vp_set_speed_up(engine_vp,set.speed_up);
    chrome.shelf = (int)(bits&1);
    if (hidden || !IsWindowVisible(frame)) { chrome_settle(); chrome.scroll = chrome.scroll_to; }
    sheet_refresh();
    if (bar.win) InvalidateRect(bar.win,NULL,FALSE);
}
// The names of the notes closed last, one a line, and how many closed notes there are.
void np_closed(uint64_t total, const WCHAR *names, size_t len) {
    (void)len;
    sheet.closed = (unsigned)total;
    chrome.n_old = 0;
    while (*names && chrome.n_old < ARRAYSIZE(chrome.old)) {
        size_t n = wcscspn(names,L"\n");
        wcsncpy_s(chrome.old[chrome.n_old++].label,72,names,min(n,(size_t)71));
        names += n+(names[n] != 0);
    }
    sheet_refresh();
    chrome_redraw();
}
void np_text_state(uint64_t bits) { text_state = (int)bits; }
// Opens a web search or shows a file. Nothing else can be started from here.
void np_visit(const WCHAR *what, size_t len) {
    (void)len;
    if (hidden) return;
    if (!wcsncmp(what,L"https://www.google.com/search?q=",32)) { ShellExecuteW(frame,L"open",what,NULL,NULL,SW_SHOWNORMAL); return; }
    PIDLIST_ABSOLUTE item = ILCreateFromPathW(what);
    if (item) { SHOpenFolderAndSelectItems(item,0,NULL,0); ILFree(item); }
}

uint64_t np_length(int mode) {
    if (mode == 2) return wcslen(chosen);
    LRESULT n = text_length(editor);
    return n > 0 ? n : 0;
}
uint64_t np_copy(int mode, WCHAR *buf, size_t capacity) {
    if (!capacity || capacity > MAXDWORD/sizeof *buf) return capacity;
    if (mode == 2) {
        if (wcslen(chosen) >= capacity || wcscpy_s(buf,capacity,chosen)) return capacity;
        return wcslen(buf);
    }
    GETTEXTEX spec = { (DWORD)(capacity*sizeof *buf),GT_DEFAULT,1200 };
    LRESULT n = SendMessageW(editor,EM_GETTEXTEX,(WPARAM)&spec,(LPARAM)buf);
    // Never let Blood treat a partial read as a complete document.
    return n == (LRESULT)(capacity-1) ? (uint64_t)n : capacity;
}
void np_insert(const WCHAR *text, size_t len) {
    if (len) SendMessageW(editor,EM_REPLACESEL,TRUE,(LPARAM)text);
}
void np_replace(const WCHAR *text, size_t len) {
    // Reloading an encoding replaces the buffer without editing the file.
    suppress_change++;
    SendMessageW(editor,EM_SETSEL,0,-1);
    np_insert(text,len);
    suppress_change--;
}
int np_dialog(int mode, const WCHAR *text, size_t len) {
    if (hidden || !len) return IDCANCEL;
    UINT type = mode == 0 ? MB_ICONERROR : MB_ICONQUESTION|(mode == 1 ? MB_YESNO|MB_DEFBUTTON2 : MB_YESNOCANCEL);
    return MessageBoxW(frame,text,L"tPad",type);
}
uint64_t np_fullpath(const WCHAR *text, size_t len, WCHAR *buf, size_t capacity) {
    if (!len || !capacity || capacity > MAXDWORD) return 0;
    DWORD n = GetFullPathNameW(text,(DWORD)capacity,buf,NULL);
    return n < capacity ? n : 0;
}
int np_choose(int save) {
    if (hidden) return 0;
    chosen[0] = 0;
    OPENFILENAMEW file = { .lStructSize=sizeof file, .hwndOwner=frame,
        .lpstrFilter=L"All files\0*.*\0Text documents\0*.txt\0",
        .lpstrFile=chosen, .nMaxFile=ARRAYSIZE(chosen),
        .Flags=OFN_EXPLORER|OFN_NOCHANGEDIR|OFN_PATHMUSTEXIST|OFN_HIDEREADONLY|
               (save ? OFN_OVERWRITEPROMPT : OFN_FILEMUSTEXIST) };
    return save ? GetSaveFileNameW(&file) : GetOpenFileNameW(&file);
}

static void dispatch_command(int cmd) {
    if (chrome.rename) SetFocus(editor);
    if (cmd==134) { sheet_toggle(SheetAbout); return; }
    if (cmd==130) { sheet_toggle(SheetLook); return; }
    if (cmd==151) { sheet_toggle(SheetHistory); return; }
    if (cmd==152) { sheet_toggle(SheetKeys); return; }
    if (cmd==154) { rename_open(chrome.menu_tab); return; }
    if (cmd==157) { chrome_full(); return; }
    if (cmd==148) { palette_open(PaletteCommands); return; }
    if (cmd==149) { palette_open(PaletteTabs); return; }
    if (engine_mode) {
        if (cmd == 100 || cmd == 101 || cmd == 104) { search_command(cmd); return; }
        pending = cmd == 10 ? 0 : cmd;
        return;
    }
    if (cmd >= 140 && cmd <= 147) return; // Blood-engine only commands remain disabled in RichEdit.
    if (cmd >= 100 && cmd <= 116) { search_command(cmd); return; }
    HWND target = find_focus() ? find_focus() : editor;
    if (cmd >= 70 && cmd <= 75) {
        static const UINT msgs[] = { EM_UNDO,EM_REDO,WM_CUT,WM_COPY,WM_PASTE,WM_CLEAR };
        SendMessageW(target,msgs[cmd-70],0,0);
    } else if (cmd == 76) SendMessageW(target,EM_SETSEL,0,-1);
    else if (cmd == 77) {
        WCHAR stamp[96];
        int n = GetTimeFormatW(LOCALE_USER_DEFAULT,TIME_NOSECONDS,NULL,NULL,stamp,48);
        if (n > 0) {
            stamp[n-1] = L' ';
            if (GetDateFormatW(LOCALE_USER_DEFAULT,DATE_SHORTDATE,NULL,NULL,stamp+n,48))
                np_insert(stamp,wcslen(stamp)+1);
        }
    } else pending = cmd == 10 ? 0 : cmd;
}
// Translate a key press into a command. Returns -1 for a shortcut that must do nothing.
static int shortcut_command(MSG *msg) {
    if (chrome.rename && msg->hwnd == chrome.rename) return 0;
    int cmd = preferences_shortcut(msg);
    int in_palette = palette.win && (msg->hwnd == palette.win || IsChild(palette.win,msg->hwnd));
    // The search and palette fields handle their own clipboard and undo keys.
    if (cmd>=70 && cmd<=76 && (in_palette || find_focus())) return 0;
    // Other shortcuts would change the document or tabs behind the palette. Only its own two still work.
    if (cmd && in_palette && cmd!=148 && cmd!=149) return -1;
    return cmd;
}
static LRESULT CALLBACK frame_proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    LRESULT result;
    if (menu_message(hwnd,msg,wp,lp,&result)) return result;
    if (chrome_message(hwnd,msg,wp,lp,&result)) return result;
    switch (msg) {
    case WM_SETTINGCHANGE:
        if (theme_choice==7 && lp && !wcscmp((const WCHAR*)lp,L"ImmersiveColorSet") && look_dark()!=look_system_dark()) {
            np_style(7,zoom,flags);
        }
        break;
    case WM_ACTIVATE:
        if (LOWORD(wp)==WA_INACTIVE) last_focus = find_focus();
        break;
    case WM_CLOSE: EndMenu(); pending=0; return 0;
    case WM_COPYDATA: return queue_file((COPYDATASTRUCT *)lp);
    case WM_COMMAND:
        if ((HWND)lp == editor && lp) {
            if (HIWORD(wp)==EN_CHANGE) find_changed();
            if (HIWORD(wp)==EN_CHANGE && !suppress_change) {
                ++rich_revision;
                syntax_changed(editor);
                changed=1;
            }
        } else if (!lp) { chrome.menu_tab = active_tab(); dispatch_command(LOWORD(wp)); }
        return 0;
    case WM_NOTIFY: {
        NMHDR *note = (NMHDR*)lp;
        if (note->hwndFrom == tabs && note->code == TCN_SELCHANGE)
            pending = 1000 + TabCtrl_GetCurSel(tabs);
        if (note->hwndFrom == editor && note->code == EN_SELCHANGE) { refresh_status(); find_show(); }
        return 0;
    }
    case WM_TIMER:
        if (wp==1 && pending<0) { KillTimer(hwnd,1); pending=91; }
        return 0;
    case WM_DROPFILES:
        if (drop) DragFinish(drop);
        drop=(HDROP)wp;
        drop_index=0;
        return 0;
    case WM_CTLCOLOREDIT: return look_brush((HDC)wp,hue(skin.text),hue(skin.raised));
    case WM_SIZE:
        if (!tabs || wp == SIZE_MINIMIZED) return 0;
        chrome.tab_wide = tab_goal();
        if (count) { tabs_show(active_tab()); chrome.scroll = chrome.scroll_to = max(0.0f,min(chrome.scroll_to,scroll_most())); }
        layout();
        return 0;
    case WM_MOVE: if (tabs && (search_window || sheet.win || palette.win)) layout(); return 0;
    case WM_SETFOCUS: if (last_focus && find_item(GetDlgCtrlID(last_focus))==last_focus) SetFocus(last_focus);
        else if (editor) SetFocus(editor);
        return 0;
    case WM_PAINT: paint_frame(); return 0;
    case WM_ERASEBKGND: return 1;
    }
    return DefWindowProcW(hwnd,msg,wp,lp);
}

void np_schedule(void) {
    if (!hidden && !SetTimer(frame,1,400,NULL)) pending=91;
}

int np_next(void) {
    if (!hidden && !IsWindowVisible(frame)) {
        ShowWindow(frame,SW_SHOW);
        SetFocus(editor);
    }
    MSG msg;
    for (;;) {
        if (engine_mode && engine_vp && np_vp_has_input(engine_vp)) return 95;
        int glide = engine_mode && engine_vp && np_vp_gliding(engine_vp);
        if (!glide && engine_mode && engine_vp && np_vp_take_sync(engine_vp)) return 96;
        if (changed) { changed=0; return 90; }
        if (pending >= 0) {
            int cmd = pending;
            pending = -1;
            return cmd;
        }
        if (dequeue_file()) return 11;
        if (drop) {
            if (drop_index < DragQueryFileW(drop,UINT_MAX,NULL,0)) {
                UINT n = DragQueryFileW(drop,drop_index,NULL,0);
                if (n && n < ARRAYSIZE(chosen) && DragQueryFileW(drop,drop_index,chosen,ARRAYSIZE(chosen)) == n) {
                    drop_index++;
                    return 11;
                }
                drop_index++;
                continue;
            }
            DragFinish(drop);
            drop = NULL;
        }
        if (hidden) return 0;
        if (glide || chrome_moving() || sheet_moving() || bar_moving() || find_moving()) {
            // Something moves: handle what is waiting, then draw one step for each refresh of the screen.
            if (!PeekMessageW(&msg,NULL,0,0,PM_REMOVE)) {
                if (!look.vsync || look.vsync() < 0) Sleep(8);
                double ms = now_ms()-chrome.at;
                if (ms > 40 || ms <= 0) ms = 8;
                sheet_step(ms);
                bar_step(ms);
                find_step(ms);
                if (chrome_moving()) chrome_step();
                chrome.at = now_ms();
                if (glide) { np_vp_take_sync(engine_vp); return 96; }
                continue;
            }
            if (msg.message == WM_QUIT) return 0;
        } else {
            if (GetMessageW(&msg,NULL,0,0)<=0) return 0;
            chrome.at = now_ms();
        }
        // Releasing Alt after an Alt+click must not open the menu.
        if (msg.message==WM_SYSKEYDOWN && msg.wParam==VK_MENU && !(msg.lParam&(1<<30))) chrome.clicked = 0;
        if (msg.message==WM_LBUTTONDOWN || msg.message==WM_MOUSEWHEEL) chrome.clicked = 1;
        if (sheet_translate(&msg)) continue;
        if (palette_translate(&msg)) continue;
        if (search_translate(&msg)) continue;
        int cmd = shortcut_command(&msg);
        if (cmd<0) continue;
        if (cmd) SendMessageW(frame,WM_COMMAND,cmd,0);
        else {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

void np_finish(void) {
    while (dequeue_file()) {}
    multi_clear();
    palette_close(0);
    sheet_close();
    tab_paths_free();
    if (search_window) DestroyWindow(search_window);
    if (drop) DragFinish(drop);
    drop = NULL;
    if (engine_vp) { np_vp_destroy(engine_vp); engine_vp = NULL; }
    engine_mode = 0;
    if (frame) DestroyWindow(frame);
    if (menu_bar && IsMenu(menu_bar)) DestroyMenu(menu_bar);
    menu_bar = NULL;
    frame = tabs = editor = bar.win = NULL;
    UnregisterClassW(frame_class,instance);
    free(edits);
    edits = NULL;
    free(faces);
    faces = NULL;
    count = 0;
    if (ui_font) DeleteObject(ui_font);
    ui_font = NULL;
    if (rich) FreeLibrary(rich);
    rich = NULL;
    look_finish();
    draw_finish();
    if (menus.back) DeleteObject(menus.back);
    menus.back = NULL;
    memset(&skin,0,sizeof skin);
    skin_code = 0;
    memset(&chrome,0,sizeof chrome);
    if (session_lock) CloseHandle(session_lock);
    session_lock = NULL;
}
int np_start(int hide) {
    engine_mode = (hide >= 2) ? 1 : 0;
    hidden = (hide & 1) ? 1 : 0;
    instance = GetModuleHandleW(NULL);
    if (!hidden) {
        session_lock = CreateMutexW(NULL,FALSE,session_name());
        if (!session_lock || GetLastError()==ERROR_ALREADY_EXISTS) {
            HWND previous = FindWindowW(frame_class,NULL);
            if (previous) {
                if (IsIconic(previous)) ShowWindow(previous,SW_RESTORE);
                SetForegroundWindow(previous);
                forward_files(previous);
            }
            if (session_lock) CloseHandle(session_lock);
            session_lock = NULL;
            return 0;
        }
        SetProcessDPIAware();
    }
    pending = -1;
    changed = theme = theme_choice = flags = 0;
    zoom = 100;
    HDC screen = GetDC(NULL);
    dpi = GetDeviceCaps(screen,LOGPIXELSX);
    ReleaseDC(NULL,screen);
    if (!engine_mode) {
        rich = LoadLibraryExW(L"msftedit.dll",NULL,LOAD_LIBRARY_SEARCH_SYSTEM32);
    }
    INITCOMMONCONTROLSEX controls = {sizeof controls,ICC_TAB_CLASSES|ICC_BAR_CLASSES};
    // Version 5 controls, without our manifest, do not know this class.
    InitCommonControlsEx(&(INITCOMMONCONTROLSEX){sizeof controls,ICC_STANDARD_CLASSES});
    if ((!engine_mode && !rich) || !InitCommonControlsEx(&controls)) goto fail;
    LARGE_INTEGER qpc_freq, qpc_win0, qpc_win1;
    QueryPerformanceFrequency(&qpc_freq);
    QueryPerformanceCounter(&qpc_win0);
    WNDCLASSW wc = { .style=CS_DBLCLKS, .lpfnWndProc=frame_proc, .hInstance=instance, .lpszClassName=frame_class,
        .hCursor=LoadCursorW(NULL,IDC_ARROW),
        .hIcon=LoadImageW(instance,MAKEINTRESOURCEW(1),IMAGE_ICON,0,0,LR_DEFAULTSIZE|LR_SHARED) };
    if (!wc.hIcon) wc.hIcon = LoadIconW(NULL,IDI_APPLICATION);
    if (!RegisterClassW(&wc)) goto fail;
    frame = CreateWindowExW(WS_EX_ACCEPTFILES,frame_class,L"tPad",
        WS_OVERLAPPEDWINDOW|WS_CLIPCHILDREN,CW_USEDEFAULT,CW_USEDEFAULT,
        min(px(1040),GetSystemMetrics(SM_CXSCREEN)*9/10),min(px(740),GetSystemMetrics(SM_CYSCREEN)*9/10),
        NULL,NULL,instance,NULL);
    if (!frame) goto fail;
    look_start();
    menu_bar = build_menu();
    preferences_init();
    // Windows reserved room for a caption before the frame could decline it.
    SetWindowPos(frame,NULL,0,0,0,0,SWP_NOZORDER|SWP_NOACTIVATE|SWP_NOSIZE|SWP_NOMOVE|SWP_FRAMECHANGED);
    // Never shown: it keeps the list of tabs, which chrome.h draws.
    tabs = CreateWindowExW(0,WC_TABCONTROLW,L"",WS_CHILD|TCS_FOCUSNEVER,0,0,0,0,frame,NULL,instance,NULL);
    if (!tabs) goto fail;
    SetWindowSubclass(tabs,child_proc,1,0);
    ui_font = CreateFontW(-px(14),0,0,0,FW_NORMAL,FALSE,FALSE,FALSE,DEFAULT_CHARSET,
        OUT_DEFAULT_PRECIS,CLIP_DEFAULT_PRECIS,CLEARTYPE_QUALITY,DEFAULT_PITCH,L"Segoe UI");
    SendMessageW(tabs,WM_SETFONT,(WPARAM)ui_font,FALSE);
    if (engine_mode) {
        engine_vp = np_vp_create(hidden ? 1 : 0);
        if (!engine_vp) goto fail;
        np_vp_set_hosted(engine_vp, 1);
        editor = np_vp_create_window(engine_vp, frame, 0, 0, 1, 1);
        if (!editor) goto fail;
        QueryPerformanceCounter(&qpc_win1);
        if (qpc_freq.QuadPart > 0) {
            uint64_t us = (uint64_t)(((qpc_win1.QuadPart - qpc_win0.QuadPart) * 1000000LL) / qpc_freq.QuadPart);
            np_vp_record_window_us(engine_vp, us);
        }
        np_vp_set_padding(engine_vp,20,6);
        np_vp_set_smooth(engine_vp,!hidden && look_moves());
        np_vp_set_speed_up(engine_vp,set.speed_up);
        np_vp_set_style(engine_vp, set.font, set.size*0.75f, (uint32_t)zoom, (uint32_t)dpi, theme, 1);
    }
    layout();
    return 1;
fail:
    if (!hidden) MessageBoxW(NULL,L"Could not initialize the Windows editor.",L"tPad",MB_ICONERROR);
    np_finish();
    return 0;
}
