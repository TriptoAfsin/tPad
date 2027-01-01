#pragma once

// The page's scroll bar: a thin thumb at the right edge that widens under the pointer.
// It counts in lines. Dragging it sends command 183, and Blood asks np_picked(4) for the line, in thousandths.
enum { BarWide = 12 };
static struct { HWND win; double top, all, rows; uint64_t want; int hot, held, grab, tracked; float wide; } bar;

static RECT bar_thumb(void) {
    RECT r;
    GetClientRect(bar.win,&r);
    double most = max(0.0,bar.all-1);
    if (most <= 0 || bar.all <= bar.rows) return (RECT){0};
    int track = r.bottom-px(4), high = max(px(32),(int)(track*bar.rows/(bar.all+bar.rows)));
    int y = px(2)+(int)((track-high)*min(1.0,bar.top/most)), wide = px(4)+(int)((px(8)-px(4))*bar.wide+0.5f);
    return (RECT){r.right-px(2)-wide,y,r.right-px(2),y+high};
}
// The thumb widens and brightens under the pointer, and thins again after it.
static int bar_moving(void) { return bar.win && bar.wide != (float)(bar.hot || bar.held); }
static void bar_step(double ms) { if (bar_moving()) { ease(&bar.wide,(float)(bar.hot || bar.held),ms*(bar.hot ? 1.3 : 0.8)); InvalidateRect(bar.win,NULL,FALSE); } }
static void bar_drag(int y) {
    RECT r, t = bar_thumb();
    GetClientRect(bar.win,&r);
    int room = r.bottom-px(4)-(t.bottom-t.top);
    if (room <= 0) return;
    double part = min(1.0,max(0.0,(double)(y-bar.grab-px(2))/room));
    bar.want = (uint64_t)(part*max(0.0,bar.all-1)*1000);
    pending = 183;
}
static LRESULT CALLBACK bar_proc(HWND h, UINT msg, WPARAM wp, LPARAM lp) {
    int y = (short)HIWORD(lp);
    switch (msg) {
    case WM_ERASEBKGND: return 1;
    case WM_PAINT: {
        PAINTSTRUCT ps;
        HDC dc = BeginPaint(h,&ps);
        Canvas cv;
        RECT r;
        GetClientRect(h,&r);
        if (!IsRectEmpty(&r) && canvas_open(&cv,dc,r)) {
            RECT t = bar_thumb();
            FillRect(cv.dc,&r,(HBRUSH)look_brush(cv.dc,hue(skin.text),hue(skin.bg)));
            GdiFlush();
            if (!IsRectEmpty(&t)) draw_box(&cv,t,(t.right-t.left)/2.0f,hue(skin.muted),bar.held ? 0.8f : 0.35f+0.25f*bar.wide);
            canvas_close(&cv,dc);
        }
        EndPaint(h,&ps);
        return 0;
    }
    case WM_LBUTTONDOWN: {
        RECT t = bar_thumb();
        if (IsRectEmpty(&t)) return 0;
        bar.grab = y >= t.top && y < t.bottom ? y-t.top : (t.bottom-t.top)/2;
        bar.held = 1;
        SetCapture(h);
        bar_drag(y);
        InvalidateRect(h,NULL,FALSE);
        return 0;
    }
    case WM_MOUSEMOVE:
        if (bar.held) bar_drag(y);
        if (!bar.hot) {
            bar.hot = 1;
            TRACKMOUSEEVENT track = {.cbSize=sizeof track,.dwFlags=TME_LEAVE,.hwndTrack=h};
            TrackMouseEvent(&track);
            InvalidateRect(h,NULL,FALSE);
        }
        return 0;
    case WM_LBUTTONUP: if (bar.held) ReleaseCapture(); return 0;
    case WM_CAPTURECHANGED: bar.held = 0; InvalidateRect(h,NULL,FALSE); return 0;
    case WM_MOUSELEAVE: bar.hot = 0; InvalidateRect(h,NULL,FALSE); return 0;
    case WM_MOUSEWHEEL: return editor ? SendMessageW(editor,msg,wp,lp) : 0;
    }
    return DefWindowProcW(h,msg,wp,lp);
}
static void bar_place(RECT card) {
    if (!bar.win) {
        WNDCLASSW cls = {.lpfnWndProc=bar_proc,.hInstance=instance,.lpszClassName=L"tPadBlood.Scroll",.hCursor=LoadCursorW(NULL,IDC_ARROW)};
        RegisterClassW(&cls);
        bar.win = CreateWindowExW(0,cls.lpszClassName,L"Scroll bar",WS_CHILD|WS_VISIBLE|WS_CLIPSIBLINGS,0,0,1,1,frame,NULL,instance,NULL);
    }
    MoveWindow(bar.win,card.right-px(1+BarWide),card.top+px(8),px(BarWide),max(1,card.bottom-card.top-px(16)),TRUE);
}
// Where the page is: its top line in thousandths, and how many lines there are.
void np_page_at(uint64_t top, uint64_t lines) {
    RECT r = {0};
    if (editor) GetClientRect(editor,&r);
    double rows = r.bottom/max(1.0,(double)np_vp_line_px(engine_vp));
    if (!bar.win || (bar.top == top/1000.0 && bar.all == (double)lines && bar.rows == rows)) return;
    RECT old = bar_thumb();
    bar.top = top/1000.0;
    bar.all = (double)lines;
    bar.rows = rows;
    RECT now = bar_thumb(), both;
    // Painted only when the thumb moves by a pixel, and right away: a paint left for later costs the next step its refresh.
    if (EqualRect(&old,&now)) return;
    UnionRect(&both,&old,&now);
    InvalidateRect(bar.win,&both,FALSE);
    UpdateWindow(bar.win);
}
