#pragma once

// Everything around the text, drawn like the Rust build: title bar with tabs, shelf, rounded page and status bar.
// The same rectangles drive painting, clicks and tooltips, and every movement is eased once per screen refresh.
enum { HitEditor=-1, HitNone, HitView, HitNew, HitHistory, HitSettings, HitMinimize, HitMaximize, HitClose, HitShelfNew,
       HitLanguage, HitEncoding, HitEol, HitZoom, HitCounts, HitCursor, HitTab=0x10000, HitTabClose=0x30000, HitOld=0x50000 };
enum { TabDirty=1, TabPinned=2, TabGhost=4, TabSaving=8 };
enum { BarHigh=48, FrameGap=8, StatusHigh=28, ShelfWide=232, TabMin=124, TabMax=184, CaptionWide=46 };
typedef struct { WCHAR title[128]; int flags; float grow; } TabFace;
typedef struct { TabFace face; int at; } Ghost;
typedef struct { int id; float v; } Fade;
typedef struct { int id; RECT r; WCHAR label[72]; } Spot;
typedef struct { unsigned id; WCHAR label[72]; } OldNote;

static TabFace *faces;
static struct {
    int shelf, numbers, live, hot, down, clicked, menu_tab, n_ghost, n_fade, n_spot, n_old, full;
    float shelf_at, tab_wide, scroll, scroll_to, list, list_to;
    double at;
    Ghost ghosts[6];
    Fade fades[16];
    Spot spots[12];
    OldNote old[30];
    WCHAR info[5][64], counts[96];
    HWND tips, rename;
    WINDOWPLACEMENT before;
} chrome;
static void dispatch_command(int cmd);
static void open_menu(int what, POINT at);
static int sheet_open;

static double now_ms(void) {
    static double per;
    LARGE_INTEGER t;
    if (!per) { QueryPerformanceFrequency(&t); per = 1000.0/t.QuadPart; }
    QueryPerformanceCounter(&t);
    return t.QuadPart*per;
}
static int chrome_top(void) { return px(BarHigh); }
static int chrome_bottom(void) { return px(StatusHigh); }
static RECT client(void) { RECT r; GetClientRect(frame,&r); return r; }
static int shelf_right(void) { return (int)(px(ShelfWide)*chrome.shelf_at+0.5f); }
static RECT page_card(void) {
    RECT r = client();
    return (RECT){max(px(FrameGap),shelf_right()),chrome_top(),r.right-px(FrameGap),r.bottom-chrome_bottom()};
}

// Movement. Each value closes most of the distance to its goal in about 120 ms.
static int ease(float *v, float to, double ms) {
    if (*v == to) return 0;
    *v += (to-*v)*(float)(1-exp(-ms/38.0));
    if (fabsf(*v-to) < 0.004f) *v = to;
    return 1;
}
static float fade_of(int id) {
    for (int i=0; i<chrome.n_fade; i++) if (chrome.fades[i].id == id) return chrome.fades[i].v;
    return 0;
}
static int tab_count_wide(void) { return max(1,count); }
static RECT tab_room(void) {
    RECT r = client();
    return (RECT){px(FrameGap+28+4),0,r.right-px(3*CaptionWide+2*32+28+12+40),chrome_top()};
}
static float tab_goal(void) {
    RECT room = tab_room();
    return max((float)px(TabMin),min((float)px(TabMax),floorf((room.right-room.left)/(float)tab_count_wide())));
}
static float tabs_length(void) {
    float n = 0;
    for (int i=0; i<count; i++) n += faces[i].grow;
    for (int i=0; i<chrome.n_ghost; i++) n += chrome.ghosts[i].face.grow;
    return n*chrome.tab_wide;
}
// How far the row can scroll once every movement has ended.
static float scroll_most(void) { RECT room = tab_room(); return max(0.0f,count*tab_goal()-(room.right-room.left)); }
static int active_tab(void) { return TabCtrl_GetCurSel(tabs); }
static void tabs_show(int i) {
    RECT room = tab_room();
    float left = i*tab_goal(), right = left+tab_goal(), wide = (float)(room.right-room.left);
    if (left < chrome.scroll_to) chrome.scroll_to = left;
    if (right > chrome.scroll_to+wide) chrome.scroll_to = right-wide;
    RECT r = client();
    float top = i*(float)px(34), high = (float)(r.bottom-chrome_bottom()-chrome_top()-px(40));
    if (top < chrome.list_to) chrome.list_to = top;
    if (top+px(34) > chrome.list_to+high) chrome.list_to = top+px(34)-high;
}

// The tab, or ghost of a closed one, at each place of the row or the list.
typedef struct { const TabFace *face; int tab; RECT r; } Slot;
static int slot_next(Slot *s, int *i, int *g, float *at, int list) {
    RECT room = tab_room();
    const TabFace *f = NULL;
    for (;;) {
        if (*g < chrome.n_ghost && chrome.ghosts[*g].at <= *i) { f = &chrome.ghosts[(*g)++].face; s->tab = -1; }
        else if (*i < count) { f = &faces[*i]; s->tab = (*i)++; }
        else return 0;
        break;
    }
    float size = f->grow*(list ? px(34) : chrome.tab_wide);
    if (list) {
        int top = chrome_top()+px(40), y = top+(int)(*at-chrome.list);
        s->r = (RECT){px(8),y,px(ShelfWide-8),y+(int)(size+0.5f)};
    } else {
        int x = room.left+(int)(*at-chrome.scroll);
        s->r = (RECT){x,0,x+(int)(size+0.5f),chrome_top()};
    }
    *at += size;
    s->face = f;
    return 1;
}
static RECT tab_closer(RECT r, int list) {
    int right = list ? r.right-px(5) : r.right-px(6+5), y = list ? r.top+px(5) : (r.top+r.bottom)/2-px(11);
    return (RECT){right-px(22),y,right,y+px(22)};
}
static float list_length(void) {
    float n = 0;
    for (int i=0; i<count; i++) n += faces[i].grow;
    return n*px(34)+(chrome.n_old ? px(40)+chrome.n_old*px(30) : 0);
}
static RECT old_row(int i) {
    float n = 0;
    for (int k=0; k<count; k++) n += faces[k].grow;
    for (int k=0; k<chrome.n_ghost; k++) n += chrome.ghosts[k].face.grow;
    int y = chrome_top()+px(40)+(int)(n*px(34)-chrome.list)+px(36)+i*px(30);
    return (RECT){px(8),y,px(ShelfWide-8),y+px(30)};
}

static Spot *spot(int id) {
    for (int i=0; i<chrome.n_spot; i++) if (chrome.spots[i].id == id) return &chrome.spots[i];
    return NULL;
}
static void put_spot(int id, RECT r, const WCHAR *label) {
    if (chrome.n_spot == ARRAYSIZE(chrome.spots)) return;
    Spot *s = &chrome.spots[chrome.n_spot++];
    *s = (Spot){.id=id,.r=r};
    wcsncpy_s(s->label,ARRAYSIZE(s->label),label,_TRUNCATE);
}
static RECT square(int x, int size) { int y = (chrome_top()-px(size))/2; return (RECT){x,y,x+px(size),y+px(size)}; }
static void chrome_status(void) {
    while (chrome.n_spot && chrome.spots[chrome.n_spot-1].id >= HitLanguage) chrome.n_spot--;
    RECT r = client();
    int top = r.bottom-chrome_bottom(), x = px(20), right = r.right-px(20);
    WCHAR text[80];
    if (engine_status_cursors > 1) swprintf_s(text,80,L"%llu cursors",(unsigned long long)engine_status_cursors);
    else swprintf_s(text,80,L"Ln %llu, Col %llu",(unsigned long long)engine_status_line,(unsigned long long)engine_status_col);
    // Zoom, line endings, encoding and language, from the right.
    for (int i=2; i>=-1; i--) {
        const WCHAR *s = chrome.info[i < 0 ? 4 : i];
        int id = i < 0 ? HitLanguage : HitEncoding+i;
        if (!*s || (i == 2 && !wcscmp(s,L"100%"))) continue;
        int w = text_width(FontSmall,s);
        put_spot(id,(RECT){right-w,top,right,r.bottom},s);
        right -= w+px(16);
    }
    int w = text_width(FontSmall,text);
    put_spot(HitCursor,(RECT){x,top,x+w,r.bottom},text);
    x += w+px(16);
    w = min(text_width(FontSmall,chrome.counts),right-x);
    if (w > px(30)) put_spot(HitCounts,(RECT){x,top,x+w,r.bottom},chrome.counts);
}
static void chrome_place(void) {
    RECT r = client();
    chrome.n_spot = 0;
    put_spot(HitView,square(px(FrameGap),28),L"");
    for (int i=0; i<3; i++) put_spot(HitClose-i,(RECT){r.right-px((i+1)*CaptionWide),0,r.right-px(i*CaptionWide),chrome_top()},L"");
    int x = r.right-px(3*CaptionWide);
    put_spot(HitSettings,square(x-px(28),28),L"");
    put_spot(HitHistory,square(x-px(60),28),L"");
    RECT room = tab_room();
    if (!chrome.shelf) put_spot(HitNew,square((int)min(room.left+tabs_length()-chrome.scroll,(float)room.right)+px(4),28),L"");
    else put_spot(HitShelfNew,(RECT){px(ShelfWide-36),chrome_top()+px(6),px(ShelfWide-8),chrome_top()+px(34)},L"");
    chrome_status();
}
static int chrome_hit(POINT p) {
    for (int i=0; i<chrome.n_spot; i++) if (chrome.spots[i].id < HitCounts && PtInRect(&chrome.spots[i].r,p)) return chrome.spots[i].id;
    int i = 0, g = 0, list = chrome.shelf;
    float at = 0;
    Slot s;
    RECT r = client(), room = tab_room();
    if (list ? (p.x < px(ShelfWide) && p.y >= chrome_top()+px(40) && p.y < r.bottom-chrome_bottom()) : (p.x >= room.left && p.x < room.right && p.y < chrome_top()))
        while (slot_next(&s,&i,&g,&at,list)) if (s.tab >= 0 && PtInRect(&s.r,p)) {
            RECT x = tab_closer(s.r,list);
            return (s.face->flags&TabPinned) || !PtInRect(&x,p) ? HitTab+s.tab : HitTabClose+s.tab;
        }
    if (list && p.y >= chrome_top()+px(40) && p.y < r.bottom-chrome_bottom())
        for (int k=0; k<chrome.n_old; k++) { RECT o = old_row(k); if (PtInRect(&o,p)) return HitOld+k; }
    return 0;
}

static void chrome_redraw(void) {
    if (!frame) return;
    RECT r = client(), top = {0,0,r.right,chrome_top()};
    InvalidateRect(frame,&top,FALSE);
    if (chrome.shelf_at > 0) { RECT side = {0,chrome_top(),shelf_right(),r.bottom-chrome_bottom()}; InvalidateRect(frame,&side,FALSE); }
}
// One step of every movement. Returns whether anything is still moving.
static int chrome_moving(void) {
    RECT r = client();
    if (chrome.shelf_at != (float)chrome.shelf || chrome.tab_wide != tab_goal() || chrome.n_ghost || chrome.scroll != chrome.scroll_to || chrome.list != chrome.list_to) return 1;
    for (int i=0; i<count; i++) if (faces[i].grow != 1) return 1;
    for (int i=0; i<chrome.n_fade; i++) if (chrome.fades[i].v != (float)(chrome.fades[i].id == chrome.hot)) return 1;
    (void)r;
    return 0;
}
static void chrome_step(void) {
    double now = now_ms(), ms = now-chrome.at;
    chrome.at = now;
    if (ms > 40 || ms <= 0) ms = 8;
    int side = ease(&chrome.shelf_at,(float)chrome.shelf,ms);
    ease(&chrome.tab_wide,tab_goal(),ms);
    for (int i=0; i<count; i++) ease(&faces[i].grow,1,ms);
    for (int i=chrome.n_ghost-1; i>=0; i--) {
        ease(&chrome.ghosts[i].face.grow,0,ms);
        if (chrome.ghosts[i].face.grow < 0.01f) memmove(chrome.ghosts+i,chrome.ghosts+i+1,(--chrome.n_ghost-i)*sizeof *chrome.ghosts);
    }
    RECT r = client();
    float most = scroll_most(), deep = max(0.0f,list_length()-(r.bottom-chrome_bottom()-chrome_top()-px(40)));
    chrome.scroll_to = max(0.0f,min(chrome.scroll_to,most));
    chrome.list_to = max(0.0f,min(chrome.list_to,deep));
    ease(&chrome.scroll,chrome.scroll_to,ms);
    ease(&chrome.list,chrome.list_to,ms);
    for (int i=chrome.n_fade-1; i>=0; i--) {
        ease(&chrome.fades[i].v,(float)(chrome.fades[i].id == chrome.hot),ms*1.3);
        if (chrome.fades[i].v == 0) chrome.fades[i] = chrome.fades[--chrome.n_fade];
    }
    if (side) layout();
    else chrome_place();
    chrome_redraw();
}
static void chrome_settle(void) {
    chrome.shelf_at = (float)chrome.shelf;
    chrome.tab_wide = tab_goal();
    for (int i=0; i<count; i++) faces[i].grow = 1;
}

static void chrome_tip(int id) {
    static const struct { int id; const WCHAR *text; } tips[] = {
        {HitNew,L"New note (Ctrl+T)"},{HitShelfNew,L"New note (Ctrl+T)"},{HitHistory,L"History (Ctrl+Shift+F)"},{HitSettings,L"Themes and settings (Ctrl+,)"},
        {HitLanguage,L"Language"},{HitEncoding,L"Encoding"},{HitEol,L"Line endings"},{HitZoom,L"Zoom"}};
    const WCHAR *text = id == HitView ? (chrome.shelf ? L"Show tabs (Ctrl+Shift+E)" : L"Show shelf (Ctrl+Shift+E)") : NULL;
    for (int i=0; i<ARRAYSIZE(tips); i++) if (tips[i].id == id) text = tips[i].text;
    TTTOOLINFOW info = {.cbSize=TTTOOLINFOW_V1_SIZE,.uFlags=TTF_SUBCLASS,.hwnd=frame,.uId=1,.lpszText=(WCHAR*)(text ? text : L"")};
    Spot *s = spot(id);
    if (s && text) info.rect = s->r;
    if (!chrome.tips) {
        if (!text) return;
        chrome.tips = CreateWindowExW(WS_EX_TOPMOST,TOOLTIPS_CLASSW,NULL,WS_POPUP|TTS_NOPREFIX,0,0,0,0,frame,NULL,instance,NULL);
        if (!chrome.tips) return;
        look_control(chrome.tips);
        SendMessageW(chrome.tips,TTM_ADDTOOLW,0,(LPARAM)&info);
        return;
    }
    SendMessageW(chrome.tips,TTM_NEWTOOLRECTW,0,(LPARAM)&info);
    if (text) SendMessageW(chrome.tips,TTM_UPDATETIPTEXTW,0,(LPARAM)&info);
}
static void chrome_hover(int id) {
    if (id == chrome.hot) return;
    chrome.hot = id;
    if (id && !fade_of(id)) {
        if (chrome.n_fade == ARRAYSIZE(chrome.fades)) chrome.fades[0] = chrome.fades[--chrome.n_fade];
        chrome.fades[chrome.n_fade++] = (Fade){id,0.001f};
    }
    chrome_tip(id);
}

// Painting
static int tab_separated(int i) {
    int a = active_tab(), h = chrome.hot >= HitTabClose && chrome.hot < HitOld ? chrome.hot-HitTabClose : chrome.hot >= HitTab && chrome.hot < HitTabClose ? chrome.hot-HitTab : -1;
    return i != a && i+1 != a && i != h && i+1 != h;
}
static void paint_button(Canvas *cv, int id, int icon, int on) {
    Spot *s = spot(id);
    if (!s) return;
    float f = fade_of(id);
    if (on) draw_box(cv,s->r,7,hue(skin.raised),1);
    if (f > 0) draw_box(cv,s->r,7,hue(skin.hover),f);
    draw_icon_in(cv,icon,s->r,16,mix(hue(skin.text),hue(skin.muted),(int)(100*max(f,(float)on))));
}
static void paint_tab(Canvas *cv, const Slot *s, int list) {
    int active = s->tab >= 0 && s->tab == active_tab();
    float near2 = s->tab < 0 ? 0 : max(fade_of(HitTab+s->tab),fade_of(HitTabClose+s->tab)), seen = s->face->grow;
    RECT full = s->r, face = full, clip = cv->clip, own;
    COLORREF under = hue(skin.panel);
    if (list) face.bottom = face.top+px(32);
    else { face.right = face.left+(int)chrome.tab_wide-px(6); face.top = (chrome_top()-px(34))/2; face.bottom = face.top+px(34); }
    if (!IntersectRect(&own,&full,&clip)) return;
    canvas_clip(cv,&own);
    if (active) { draw_box(cv,face,7,hue(skin.line),seen); RECT in = face; InflateRect(&in,-max(1,px(1)),-max(1,px(1))); draw_box(cv,in,6,hue(skin.raised),seen); under = hue(skin.raised); }
    else if (near2 > 0) { draw_box(cv,face,7,hue(skin.hover),near2*seen); under = mix(hue(skin.hover),under,(int)(near2*100)); }
    int x = face.left+px(list ? 10 : 12), right = face.right-px(5), part = (int)(seen*100);
    int flags = s->face->flags;
    if (flags&(TabPinned|TabGhost)) {
        draw_icon(cv,flags&TabGhost ? IcGhost : IcPin,(float)x,(face.top+face.bottom)/2.0f-px(7),14,mix(hue(skin.accent),under,part));
        x += px(20);
    }
    if (!(flags&TabPinned)) {
        RECT c = tab_closer(full.right-full.left < (list ? 1 : px(40)) ? face : (RECT){full.left,full.top,list ? full.right : full.left+(int)chrome.tab_wide,full.bottom},list);
        float f = s->tab < 0 ? 0 : fade_of(HitTabClose+s->tab);
        if (f > 0) draw_box(cv,c,6,mix(hue(skin.text),under,14),f);
        draw_icon_in(cv,IcClose,c,14,mix(hue(skin.muted),under,(int)(part*(active ? 1 : 0.55f+0.45f*near2))));
        right = c.left-px(4);
    }
    if (flags&(TabDirty|TabSaving)) {
        int y = (face.top+face.bottom)/2, d = px(7);
        draw_box(cv,(RECT){right-d-px(2),y-d/2,right-px(2),y-d/2+d},4,hue(skin.accent),seen);
        right -= d+px(6);
    }
    COLORREF ink = active ? hue(skin.text) : mix(hue(skin.text),hue(skin.muted),(int)(near2*100));
    draw_text(cv,FontSmall,(RECT){x,face.top,right,face.bottom},s->face->title,mix(ink,under,part),DT_LEFT);
    if (!list && s->tab >= 0 && tab_separated(s->tab))
        draw_box(cv,(RECT){face.right+px(3),chrome_top()/2-px(8),face.right+px(3)+max(1,px(1)),chrome_top()/2+px(8)},0.5f,hue(skin.muted),0.45f*seen);
    canvas_clip(cv,&clip);
}
static void paint_slots(Canvas *cv, int list) {
    Slot s;
    int i = 0, g = 0;
    float at = 0;
    while (slot_next(&s,&i,&g,&at,list)) paint_tab(cv,&s,list);
}
static void paint_bar(Canvas *cv) {
    RECT r = client(), room = tab_room();
    paint_button(cv,HitView,chrome.shelf ? IcTabs : IcShelf,0);
    if (chrome.shelf) {
        int a = active_tab();
        if (a >= 0 && a < count) draw_text(cv,FontSmall,(RECT){px(48),0,r.right-px(3*CaptionWide+80),chrome_top()},faces[a].title,hue(skin.text),DT_LEFT);
    } else {
        canvas_clip(cv,&room);
        paint_slots(cv,0);
        // Tabs fade out under the edges when there are more of them.
        for (int i=0; i<px(18); i++) {
            float a = 1-i/(float)px(18);
            if (chrome.scroll > 1) draw_box(cv,(RECT){room.left+i,0,room.left+i+1,chrome_top()},0,hue(skin.panel),a);
            if (chrome.scroll < scroll_most()-1) draw_box(cv,(RECT){room.right-i-1,0,room.right-i,chrome_top()},0,hue(skin.panel),a);
        }
        canvas_clip(cv,NULL);
        paint_button(cv,HitNew,IcPlus,0);
    }
    paint_button(cv,HitHistory,IcHistory,sheet_open == 1);
    paint_button(cv,HitSettings,IcSettings,sheet_open > 1);
    for (int id=HitMinimize; id<=HitClose; id++) {
        Spot *s = spot(id);
        if (!s) continue;
        float f = fade_of(id);
        if (f > 0) draw_box(cv,s->r,0,id == HitClose ? RGB(0xc4,0x2b,0x1c) : hue(skin.hover),chrome.down == id ? 0.8f : f);
        draw_icon_in(cv,id == HitMinimize ? IcMinimize : id == HitClose ? IcQuit : IsZoomed(frame) ? IcRestore : IcMaximize,s->r,id == HitClose ? 15 : 14,
            id == HitClose && f > 0.5f ? RGB(255,255,255) : hue(skin.text));
    }
}
static void paint_shelf(Canvas *cv) {
    RECT r = client(), side = {0,chrome_top(),shelf_right(),r.bottom-chrome_bottom()};
    canvas_clip(cv,&side);
    draw_text(cv,FontSmall,(RECT){px(18),side.top,px(ShelfWide-40),side.top+px(40)},L"Notes",hue(skin.muted),DT_LEFT);
    paint_button(cv,HitShelfNew,IcPlus,0);
    side.top += px(40);
    canvas_clip(cv,&side);
    paint_slots(cv,1);
    for (int i=0; i<chrome.n_old; i++) {
        RECT o = old_row(i);
        if (!i) draw_text(cv,FontSmall,(RECT){px(18),o.top-px(28),o.right,o.top-px(4)},L"Recently closed",hue(skin.muted),DT_LEFT);
        float f = fade_of(HitOld+i);
        if (f > 0) draw_box(cv,o,7,hue(skin.hover),f);
        draw_text(cv,FontSmall,(RECT){px(18),o.top,o.right-px(10),o.bottom},chrome.old[i].label,mix(hue(skin.text),hue(skin.faint),(int)(f*100)),DT_LEFT);
    }
    canvas_clip(cv,NULL);
}
static void chrome_paint(Canvas *cv) {
    RECT r = client();
    colors();
    draw_box(cv,cv->clip,0,hue(skin.panel),1);
    draw_card(cv,page_card(),10,hue(skin.bg),hue(skin.line));
    paint_bar(cv);
    if (chrome.shelf_at > 0.01f) paint_shelf(cv);
    for (int i=0; i<chrome.n_spot; i++) {
        Spot *s = &chrome.spots[i];
        if (s->id < HitLanguage || s->id > HitCursor) continue;
        draw_text(cv,FontSmall,s->r,s->label,mix(hue(skin.text),hue(skin.muted),(int)(100*fade_of(s->id))),DT_LEFT);
    }
    (void)r;
}

static void chrome_size(HWND h, RECT *r, LONG top) {
    // Keep the resize borders Windows reserved and take back its caption.
    r->top = top;
    if (!IsZoomed(h)) return;
    r->top += GetSystemMetrics(SM_CYSIZEFRAME)+GetSystemMetrics(SM_CXPADDEDBORDER);
    APPBARDATA bar = {.cbSize=sizeof bar};
    if (!(SHAppBarMessage(ABM_GETSTATE,&bar) & ABS_AUTOHIDE)) return;
    // A window over every pixel of the screen would keep a hidden taskbar from returning.
    MONITORINFO monitor = {.cbSize=sizeof monitor};
    GetMonitorInfoW(MonitorFromRect(r,MONITOR_DEFAULTTONEAREST),&monitor);
    for (UINT edge=ABE_LEFT; edge<=ABE_BOTTOM; edge++) {
        bar.uEdge = edge;
        bar.rc = monitor.rcMonitor;
        if (!SHAppBarMessage(ABM_GETAUTOHIDEBAREX,&bar)) continue;
        if (edge == ABE_LEFT) r->left += 2;
        else if (edge == ABE_TOP) r->top += 2;
        else if (edge == ABE_RIGHT) r->right -= 2;
        else r->bottom -= 2;
    }
}
static void chrome_full(void) {
    DWORD style = GetWindowLongW(frame,GWL_STYLE);
    chrome.full = !chrome.full;
    if (chrome.full) {
        MONITORINFO m = {.cbSize=sizeof m};
        chrome.before.length = sizeof chrome.before;
        GetWindowPlacement(frame,&chrome.before);
        GetMonitorInfoW(MonitorFromWindow(frame,MONITOR_DEFAULTTONEAREST),&m);
        SetWindowLongW(frame,GWL_STYLE,style&~WS_OVERLAPPEDWINDOW);
        SetWindowPos(frame,HWND_TOP,m.rcMonitor.left,m.rcMonitor.top,m.rcMonitor.right-m.rcMonitor.left,m.rcMonitor.bottom-m.rcMonitor.top,SWP_FRAMECHANGED);
    } else {
        SetWindowLongW(frame,GWL_STYLE,style|WS_OVERLAPPEDWINDOW);
        SetWindowPlacement(frame,&chrome.before);
        SetWindowPos(frame,NULL,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOZORDER|SWP_FRAMECHANGED);
    }
}
static int chrome_button(WPARAM hit) { return hit == HTMINBUTTON ? HitMinimize : hit == HTMAXBUTTON ? HitMaximize : hit == HTCLOSE ? HitClose : 0; }
static void chrome_click(int id, POINT p) {
    if (id >= HitOld) pending = 600+id-HitOld;
    else if (id >= HitTabClose) { chrome.menu_tab = id-HitTabClose; pending = 455; }
    else if (id >= HitTab) { if (id-HitTab != active_tab()) pending = 1000+id-HitTab; else if (editor) SetFocus(editor); }
    else if (id == HitView) dispatch_command(150);
    else if (id == HitNew || id == HitShelfNew) dispatch_command(1);
    else if (id == HitHistory) dispatch_command(151);
    else if (id == HitSettings) dispatch_command(130);
    else if (id >= HitLanguage && id <= HitZoom) open_menu(id,p);
}

// Frame messages for everything above.
static int chrome_message(HWND h, UINT msg, WPARAM wp, LPARAM lp, LRESULT *result) {
    *result = 0;
    if (msg == WM_NCCALCSIZE) {
        RECT *r = (RECT*)lp;
        LONG top = r->top;
        if (chrome.full) return 1;
        *result = DefWindowProcW(h,msg,wp,lp);
        chrome_size(h,r,top);
        return 1;
    }
    if (!frame || !menu_bar || !tabs) return 0;
    POINT p = {(short)LOWORD(lp),(short)HIWORD(lp)};
    switch (msg) {
    case WM_NCHITTEST: {
        *result = DefWindowProcW(h,msg,wp,lp);
        if (*result != HTCLIENT) return 1;
        RECT r = client();
        ScreenToClient(h,&p);
        if (p.y < px(5) && !IsZoomed(h) && !chrome.full) {
            *result = p.x < px(8) ? HTTOPLEFT : p.x >= r.right-px(8) ? HTTOPRIGHT : HTTOP;
            return 1;
        }
        int id = chrome_hit(p);
        *result = id == HitMinimize ? HTMINBUTTON : id == HitMaximize ? HTMAXBUTTON : id == HitClose ? HTCLOSE :
                  !id && p.y < chrome_top() ? HTCAPTION : HTCLIENT;
        return 1;
    }
    case WM_NCMOUSEMOVE: case WM_MOUSEMOVE: {
        if (msg == WM_NCMOUSEMOVE) ScreenToClient(h,&p);
        if (GetKeyState(VK_LBUTTON) >= 0) chrome.down = 0;
        TRACKMOUSEEVENT track = {sizeof track,TME_LEAVE|(msg==WM_NCMOUSEMOVE ? TME_NONCLIENT : 0),h,0};
        TrackMouseEvent(&track);
        chrome_hover(chrome_hit(p));
        return msg == WM_MOUSEMOVE || chrome_button(wp);
    }
    case WM_NCMOUSELEAVE: case WM_MOUSELEAVE: {
        // Crossing from a caption button into the client area reports a leave late.
        GetCursorPos(&p);
        HWND over = WindowFromPoint(p);
        ScreenToClient(h,&p);
        chrome_hover(over == h ? chrome_hit(p) : 0);
        return msg == WM_MOUSELEAVE;
    }
    case WM_NCLBUTTONDOWN: case WM_NCLBUTTONDBLCLK:
        if (!chrome_button(wp)) return 0;
        chrome.down = chrome_button(wp);
        chrome_redraw();
        return 1;
    case WM_NCLBUTTONUP: {
        int id = chrome_button(wp), pressed = chrome.down;
        if (!id) return 0;
        chrome.down = 0;
        chrome_redraw();
        if (id != pressed) return 1;
        if (id == HitClose) PostMessageW(h,WM_CLOSE,0,0);
        else PostMessageW(h,WM_SYSCOMMAND,id == HitMinimize ? SC_MINIMIZE : IsZoomed(h) ? SC_RESTORE : SC_MAXIMIZE,0);
        return 1;
    }
    case WM_LBUTTONDOWN: { int id = chrome_hit(p); if (id) chrome_click(id,p); return 1; }
    case WM_LBUTTONDBLCLK: {
        int id = chrome_hit(p);
        if (id >= HitTab && id < HitTabClose) { chrome.menu_tab = id-HitTab; dispatch_command(154); }
        else if (id) chrome_click(id,p);
        return 1;
    }
    case WM_MBUTTONDOWN: {
        int id = chrome_hit(p);
        if (id >= HitTabClose && id < HitOld) id -= HitTabClose-HitTab;
        if (id >= HitTab && id < HitTabClose) { chrome.menu_tab = id-HitTab; pending = 455; }
        return 1;
    }
    case WM_CONTEXTMENU: {
        POINT at = p;
        ScreenToClient(h,&p);
        int id = chrome_hit(p);
        if (id >= HitTabClose && id < HitOld) id -= HitTabClose-HitTab;
        if (id >= HitTab && id < HitTabClose) { chrome.menu_tab = id-HitTab; open_menu(HitTab,at); }
        else if ((HWND)wp == editor && editor) {
            if (lp == -1) {
                // From the keyboard: below the caret.
                NpCaretRect c = {0};
                at = (POINT){px(24),px(24)};
                if (engine_vp && np_vp_caret_rect(engine_vp,engine_status_line-1,(uint32_t)engine_status_col-1,&c) && c.valid)
                    at = (POINT){(int)(c.x_dip*unit()),(int)((c.y_dip+c.height_dip)*unit())};
                ClientToScreen(editor,&at);
            }
            open_menu(HitEditor,at);
        }
        return 1;
    }
    case WM_MOUSEWHEEL: {
        ScreenToClient(h,&p);
        float step = -(float)GET_WHEEL_DELTA_WPARAM(wp)/WHEEL_DELTA*px(90);
        if (p.y < chrome_top() && !chrome.shelf) chrome.scroll_to = max(0.0f,min(scroll_most(),chrome.scroll_to+step));
        else if (chrome.shelf && p.x < px(ShelfWide)) chrome.list_to += step;
        else return 0;
        return 1;
    }
    case WM_SYSCOMMAND:
        // Alt or F10 opens the whole menu.
        if ((wp&0xfff0) != SC_KEYMENU || lp == ' ') return 0;
        if (lp || !chrome.clicked) { POINT at = {px(FrameGap),chrome_top()}; ClientToScreen(h,&at); open_menu(0,at); }
        return 1;
    case WM_GETMINMAXINFO:
        ((MINMAXINFO*)lp)->ptMinTrackSize = (POINT){px(420),px(320)};
        return 1;
    }
    return 0;
}

// Rename in place, over the tab.
static LRESULT CALLBACK rename_proc(HWND h, UINT msg, WPARAM wp, LPARAM lp, UINT_PTR id, DWORD_PTR data) {
    (void)data;
    if (msg == WM_KEYDOWN && (wp == VK_RETURN || wp == VK_ESCAPE)) {
        if (wp == VK_ESCAPE) SetWindowTextW(h,L"\x1b");
        SetFocus(editor);
        return 0;
    }
    if (msg == WM_CHAR && (wp == '\r' || wp == 27)) return 0;
    if (msg == WM_KILLFOCUS && chrome.rename == h) {
        chrome.rename = NULL;
        GetWindowTextW(h,chosen,ARRAYSIZE(chosen));
        if (chosen[0] != 27) pending = 174;
        PostMessageW(h,WM_CLOSE,0,0);
    }
    if (msg == WM_NCDESTROY) RemoveWindowSubclass(h,rename_proc,id);
    return DefSubclassProc(h,msg,wp,lp);
}
static void rename_open(int tab) {
    Slot s;
    int i = 0, g = 0, list = chrome.shelf;
    float at = 0;
    if (tab < 0 || tab >= count || chrome.rename) return;
    tabs_show(tab);
    chrome.scroll = chrome.scroll_to;
    chrome.list = chrome.list_to;
    while (slot_next(&s,&i,&g,&at,list)) if (s.tab == tab) break;
    int high = px(20), y = list ? s.r.top+px(6) : (chrome_top()-high)/2, x = s.r.left+px(faces[tab].flags&(TabPinned|TabGhost) ? 30 : 10);
    chrome.menu_tab = tab;
    chrome.rename = CreateWindowExW(0,L"EDIT",faces[tab].title,WS_CHILD|WS_VISIBLE|ES_AUTOHSCROLL,x,y,s.r.right-x-px(list ? 32 : 38),high,frame,NULL,instance,NULL);
    if (!chrome.rename) return;
    SendMessageW(chrome.rename,WM_SETFONT,(WPARAM)draw_font(FontSmall),FALSE);
    SetWindowSubclass(chrome.rename,rename_proc,1,0);
    SendMessageW(chrome.rename,EM_SETSEL,wcslen(faces[tab].title),0);
    SetFocus(chrome.rename);
}
