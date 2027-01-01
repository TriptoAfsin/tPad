#pragma once

// Right-click menus: native popups, drawn to match the rest. Windows still handles keys, submenus and screen readers.
typedef struct { WCHAR label[72], keys[24]; int id, icon, checked, sub; } MenuFace;
static struct { MenuFace faces[200]; int n; HBRUSH back; } menus;
static const WCHAR *const lang_names[] = {L"Plain text",L"Markdown",L"JSON",L"YAML",L"TOML",L"INI",L".env",L"XML",L"HTML",L"CSS",
    L"Shell",L"PowerShell",L"SQL",L"JavaScript",L"TypeScript",L"Python",L"Rust"};
static int text_state; // 1: something is selected, 2: the note isn't empty.

static int menu_icon(int id) {
    static const struct { int id, icon; } all[] = {
        {1,IcPlus},{2,IcFolder},{3,IcNote},{4,IcNote},{6,IcClose},{72,IcCut},{73,IcCopy},{74,IcPaste},{76,IcAll},{77,IcClock},{100,IcSearch},
        {153,IcSearch},{154,IcRename},{155,IcPin},{156,IcCopy},{158,IcNote},{159,IcCode},{186,IcJoin},{187,IcBraces},{160,IcBold},{161,IcItalic},{162,IcLink},
        {169,IcGhost},{170,IcCopy},{171,IcFolder},{172,IcOthers},{173,IcRight},{400,IcUpper},{401,IcLower},{402,IcCase},{403,IcCamel},{404,IcSnake},{405,IcKebab},
        {410,IcSort},{411,IcReverse},{412,IcDedupe},{413,IcBlank},{414,IcTrim},{415,IcJoin},{420,IcBraces},{421,IcMinify},{422,IcEncode},{423,IcDecode},
        {424,IcEncode},{425,IcDecode},{430,IcCode},{431,IcQuote},{432,IcCheck},{455,IcClose}};
    for (int i=0; i<ARRAYSIZE(all); i++) if (all[i].id == id) return all[i].icon;
    return -1;
}
static MenuFace *menu_face(const WCHAR *label, int id, int icon) {
    if (menus.n == ARRAYSIZE(menus.faces)) return NULL;
    MenuFace *f = &menus.faces[menus.n++];
    *f = (MenuFace){.id=id,.icon=icon};
    const WCHAR *tab = wcschr(label,L'\t');
    wcsncpy_s(f->label,ARRAYSIZE(f->label),label,tab ? (size_t)(tab-label) : _TRUNCATE);
    if (tab) wcsncpy_s(f->keys,ARRAYSIZE(f->keys),tab+1,_TRUNCATE);
    return f;
}
static void menu_row(HMENU m, int id, const WCHAR *label, int checked) {
    MenuFace *f = label ? menu_face(label,id,menu_icon(id)) : NULL;
    MENUITEMINFOW info = {.cbSize=sizeof info,.fMask=MIIM_FTYPE|MIIM_ID|MIIM_DATA|MIIM_STRING|MIIM_STATE,.wID=(UINT)id,.dwItemData=(ULONG_PTR)f,
        .fType=MFT_OWNERDRAW|(label ? 0 : MFT_SEPARATOR),.dwTypeData=f ? f->label : NULL,.fState=checked ? MFS_CHECKED : 0};
    if (f) f->checked = checked;
    InsertMenuItemW(m,GetMenuItemCount(m),TRUE,&info);
}
static HMENU menu_group(HMENU m, const WCHAR *label, int icon) {
    HMENU sub = CreatePopupMenu();
    MenuFace *f = menu_face(label,0,icon);
    if (f) f->sub = 1;
    MENUITEMINFOW info = {.cbSize=sizeof info,.fMask=MIIM_FTYPE|MIIM_SUBMENU|MIIM_DATA|MIIM_STRING,.fType=MFT_OWNERDRAW,.hSubMenu=sub,
        .dwItemData=(ULONG_PTR)f,.dwTypeData=f ? f->label : NULL};
    InsertMenuItemW(m,GetMenuItemCount(m),TRUE,&info);
    return sub;
}
static int menu_show(HMENU m, POINT at, UINT align) {
    colors();
    if (menus.back) DeleteObject(menus.back);
    menus.back = CreateSolidBrush(hue(skin.raised));
    MENUINFO info = {.cbSize=sizeof info,.fMask=MIM_BACKGROUND|MIM_APPLYTOSUBMENUS|MIM_STYLE,.dwStyle=MNS_NOCHECK,.hbrBack=menus.back};
    SetMenuInfo(m,&info);
    SetForegroundWindow(frame);
    int cmd = (int)TrackPopupMenu(m,TPM_RETURNCMD|TPM_RIGHTBUTTON|align,at.x,at.y,0,frame,NULL);
    DestroyMenu(m);
    menus.n = 0;
    PostMessageW(frame,WM_NULL,0,0);
    return cmd;
}
static int menu_message(HWND h, UINT msg, WPARAM wp, LPARAM lp, LRESULT *result) {
    (void)h;
    *result = TRUE;
    if (msg == WM_MEASUREITEM && ((MEASUREITEMSTRUCT*)lp)->CtlType == ODT_MENU) {
        MEASUREITEMSTRUCT *m = (MEASUREITEMSTRUCT*)lp;
        MenuFace *f = (MenuFace*)m->itemData;
        m->itemHeight = f ? px(30) : px(9);
        // Windows adds room for a check mark of its own.
        m->itemWidth = f ? max(px(232),px(40+36)+text_width(FontSmall,f->label)+(*f->keys ? text_width(FontSmall,f->keys) : 0)) : px(40);
        return 1;
    }
    if (msg == WM_DRAWITEM && ((DRAWITEMSTRUCT*)lp)->CtlType == ODT_MENU) {
        DRAWITEMSTRUCT *d = (DRAWITEMSTRUCT*)lp;
        MenuFace *f = (MenuFace*)d->itemData;
        Canvas cv;
        RECT r = d->rcItem;
        if (!canvas_open(&cv,d->hDC,r)) return 1;
        draw_box(&cv,r,0,hue(skin.raised),1);
        if (!f) draw_box(&cv,(RECT){r.left+px(8),(r.top+r.bottom)/2,r.right-px(8),(r.top+r.bottom)/2+max(1,px(1))},0,hue(skin.line),1);
        else {
            int hot = (d->itemState & ODS_SELECTED) != 0;
            COLORREF quiet = hue(skin.muted), ink = hue(skin.text);
            if (hot) { RECT b = r; InflateRect(&b,-px(4),-px(1)); draw_box(&cv,b,6,hue(skin.hover),1); }
            int y = (r.top+r.bottom)/2, icon = f->checked ? IcTick : f->icon;
            if (icon >= 0) draw_icon(&cv,icon,(float)(r.left+px(14)),y-8*unit(),16,f->checked ? hue(skin.accent) : hot ? ink : quiet);
            draw_text(&cv,FontSmall,(RECT){r.left+px(40),r.top,r.right-px(12),r.bottom},f->label,ink,DT_LEFT);
            if (*f->keys) draw_text(&cv,FontSmall,(RECT){r.left+px(40),r.top,r.right-px(14),r.bottom},f->keys,quiet,DT_RIGHT);
            if (f->sub) {
                // Our own arrow. Windows would draw a black one over it, so it is kept out below.
                HPEN pen = CreatePen(PS_SOLID,max(1,px(1)),quiet);
                HGDIOBJ old = SelectObject(cv.dc,pen);
                POINT a[] = {{r.right-px(18),y-px(4)},{r.right-px(14),y},{r.right-px(18),y+px(4)}};
                Polyline(cv.dc,a,3);
                SelectObject(cv.dc,old);
                DeleteObject(pen);
            }
        }
        canvas_close(&cv,d->hDC);
        if (f && f->sub) ExcludeClipRect(d->hDC,r.left,r.top,r.right,r.bottom);
        return 1;
    }
    if (msg == WM_MENUCHAR) {
        // A letter goes to the next row that starts with it.
        HMENU m = (HMENU)lp;
        int n = GetMenuItemCount(m), from = -1;
        for (int i=0; i<n; i++) if (GetMenuState(m,i,MF_BYPOSITION) & MF_HILITE) from = i;
        for (int k=1; k<=n; k++) {
            int i = (from+k)%n;
            MENUITEMINFOW info = {.cbSize=sizeof info,.fMask=MIIM_DATA|MIIM_FTYPE};
            if (!GetMenuItemInfoW(m,i,TRUE,&info) || !(info.fType&MFT_OWNERDRAW) || !info.dwItemData) continue;
            if (towupper(((MenuFace*)info.dwItemData)->label[0]) == towupper(LOWORD(wp))) { *result = MAKELRESULT(i,MNC_SELECT); return 1; }
        }
        return 0;
    }
    if (msg == WM_ENTERIDLE && wp == MSGF_MENU && look.attribute) {
        int round = 2;
        COLORREF edge = hue(skin.line);
        look.attribute((HWND)lp,33,&round,sizeof round);
        look.attribute((HWND)lp,34,&edge,sizeof edge);
    }
    return 0;
}

static void menu_languages(HMENU m) {
    for (int i=0; i<ARRAYSIZE(lang_names); i++) menu_row(m,500+i,lang_names[i],!wcscmp(chrome.info[4],lang_names[i]));
}
static HMENU menu_editor(void) {
    HMENU m = CreatePopupMenu(), s;
    int some = text_state&1, any = text_state&2, flags = count ? faces[active_tab()].flags : 0;
    if (some) { menu_row(m,72,L"Cut\tCtrl+X",0); menu_row(m,73,L"Copy\tCtrl+C",0); }
    menu_row(m,74,L"Paste\tCtrl+V",0);
    if (any) menu_row(m,76,L"Select all\tCtrl+A",0);
    menu_row(m,0,NULL,0);
    if (some) {
        menu_row(m,153,L"Search Google\tCtrl+E",0);
        menu_row(m,158,L"New note from selection\tCtrl+Shift+N",0);
        s = menu_group(m,L"Copy as",IcCopy);
        menu_row(s,159,L"Code block\tCtrl+Shift+C",0); menu_row(s,186,L"One line",0); menu_row(s,187,L"JSON string",0);
        s = menu_group(m,L"Change case",IcCase);
        menu_row(s,400,L"UPPERCASE\tCtrl+Shift+U",0); menu_row(s,401,L"lowercase\tCtrl+U",0); menu_row(s,402,L"Title Case",0);
        menu_row(s,403,L"camelCase",0); menu_row(s,404,L"snake_case",0); menu_row(s,405,L"kebab-case",0);
    }
    if (any) {
        s = menu_group(m,L"Lines",IcLines);
        menu_row(s,410,L"Sort",0); menu_row(s,411,L"Reverse",0); menu_row(s,412,L"Remove duplicates",0);
        menu_row(s,413,L"Remove blank lines",0); menu_row(s,414,L"Trim line ends",0); menu_row(s,415,L"Join into one",0);
        s = menu_group(m,L"Convert",IcConvert);
        menu_row(s,420,L"Format JSON\tCtrl+Shift+J",0); menu_row(s,421,L"Minify JSON",0); menu_row(s,422,L"Encode Base64",0);
        menu_row(s,423,L"Decode Base64",0); menu_row(s,424,L"Encode for URL",0); menu_row(s,425,L"Decode from URL",0);
    }
    if (some) {
        s = menu_group(m,L"Markdown",IcMarkdown);
        menu_row(s,160,L"Bold\tCtrl+B",0); menu_row(s,161,L"Italic\tCtrl+I",0); menu_row(s,430,L"Code",0); menu_row(s,162,L"Link\tCtrl+K",0);
        menu_row(s,431,L"Quote",0); menu_row(s,432,L"Checklist\tCtrl+Enter",0);
        return m;
    }
    menu_row(m,77,L"Insert date and time\tF5",0);
    menu_languages(menu_group(m,L"Language",IcCode));
    menu_row(m,0,NULL,0);
    menu_row(m,155,flags&TabPinned ? L"Unpin note\tCtrl+Shift+P" : L"Pin note\tCtrl+Shift+P",0);
    if (!*chrome.info[1]) menu_row(m,169,flags&TabGhost ? L"Remember this note" : L"Don't remember this note",0);
    return m;
}
static HMENU menu_tab(int i) {
    HMENU m = CreatePopupMenu();
    menu_row(m,154,L"Rename\tF2",0);
    menu_row(m,155,faces[i].flags&TabPinned ? L"Unpin\tCtrl+Shift+P" : L"Pin\tCtrl+Shift+P",0);
    menu_row(m,156,L"Duplicate\tCtrl+Shift+D",0);
    if (i < tab_paths_cap && tab_paths[i]) { menu_row(m,0,NULL,0); menu_row(m,170,L"Copy path",0); menu_row(m,171,L"Show in Explorer",0); }
    else menu_row(m,169,faces[i].flags&TabGhost ? L"Remember this note" : L"Don't remember this note",0);
    menu_row(m,0,NULL,0);
    menu_row(m,455,L"Close\tCtrl+W",0);
    if (count > 1) menu_row(m,172,L"Close others",0);
    if (i+1 < count) menu_row(m,173,chrome.shelf ? L"Close those below" : L"Close to the right",0);
    return m;
}
static void open_menu(int what, POINT at) {
    if (hidden) return;
    if (!what) { TrackPopupMenu(menu_bar,TPM_RIGHTBUTTON,at.x,at.y,0,frame,NULL); return; }
    HMENU m = NULL;
    UINT align = 0;
    if (what == HitTab) m = menu_tab(chrome.menu_tab);
    else if (what == HitEditor) { m = menu_editor(); chrome.menu_tab = active_tab(); }
    else {
        Spot *s = spot(what);
        if (!s) return;
        at = (POINT){s->r.right,s->r.top};
        ClientToScreen(frame,&at);
        align = TPM_RIGHTALIGN|TPM_BOTTOMALIGN;
        m = CreatePopupMenu();
        if (what == HitLanguage) menu_languages(m);
        else if (what == HitEol) { menu_row(m,60,L"Windows (CRLF)",!wcscmp(chrome.info[1],L"CRLF")); menu_row(m,61,L"Unix (LF)",!wcscmp(chrome.info[1],L"LF")); menu_row(m,62,L"Classic Mac (CR)",!wcscmp(chrome.info[1],L"CR")); }
        else if (what == HitEncoding) {
            static const WCHAR *const names[] = {L"UTF-8",L"UTF-8 BOM",L"UTF-16 LE",L"UTF-16 BE"};
            for (int i=0; i<4; i++) menu_row(m,63+i,names[i],!wcscmp(chrome.info[0],names[i]));
        } else { menu_row(m,30,L"Zoom in\tCtrl++",0); menu_row(m,31,L"Zoom out\tCtrl+-",0); menu_row(m,32,L"Back to normal\tCtrl+0",0); }
    }
    int cmd = menu_show(m,at,align);
    if (!cmd) return;
    if (cmd == 154) rename_open(chrome.menu_tab);
    else if (cmd == 155 || cmd == 156 || cmd == 455 || (cmd >= 169 && cmd <= 173)) pending = cmd;
    else dispatch_command(cmd);
}
