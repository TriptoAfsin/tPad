#pragma once
#include <math.h>

// A small painter: smooth rounded boxes and icons, straight into a 32-bit picture, with GDI text on top.
typedef struct { HDC dc; HBITMAP bmp; uint32_t *bits; int w, h, x0, y0, saved; RECT clip; } Canvas;
static float unit(void) { return dpi/96.0f; }

static int canvas_open(Canvas *cv, HDC target, RECT b) {
    *cv = (Canvas){.w=max(1,b.right-b.left),.h=max(1,b.bottom-b.top),.x0=b.left,.y0=b.top,.clip=b};
    BITMAPINFO info = {.bmiHeader={.biSize=sizeof info.bmiHeader,.biWidth=cv->w,.biHeight=-cv->h,.biPlanes=1,.biBitCount=32}};
    cv->dc = CreateCompatibleDC(target);
    cv->bmp = CreateDIBSection(cv->dc,&info,DIB_RGB_COLORS,(void**)&cv->bits,NULL,0);
    if (!cv->dc || !cv->bmp) { if (cv->dc) DeleteDC(cv->dc); return 0; }
    cv->saved = SaveDC(cv->dc);
    SelectObject(cv->dc,cv->bmp);
    SetViewportOrgEx(cv->dc,-b.left,-b.top,NULL);
    SetBkMode(cv->dc,TRANSPARENT);
    return 1;
}
static void canvas_close(Canvas *cv, HDC target) {
    if (target) BitBlt(target,cv->x0,cv->y0,cv->w,cv->h,cv->dc,cv->x0,cv->y0,SRCCOPY);
    RestoreDC(cv->dc,cv->saved);
    DeleteObject(cv->bmp);
    DeleteDC(cv->dc);
}
static void canvas_clip(Canvas *cv, const RECT *r) {
    RECT all = {cv->x0,cv->y0,cv->x0+cv->w,cv->y0+cv->h};
    cv->clip = all;
    if (r) IntersectRect(&cv->clip,&all,r);
    HRGN region = CreateRectRgn(cv->clip.left-cv->x0,cv->clip.top-cv->y0,cv->clip.right-cv->x0,cv->clip.bottom-cv->y0);
    SelectClipRgn(cv->dc,region);
    DeleteObject(region);
}
static void canvas_dot(uint32_t *p, COLORREF c, float a) {
    int k = (int)(a*256.0f+0.5f);
    if (k <= 0) return;
    if (k > 256) k = 256;
    uint32_t old = *p;
    int r = (old>>16)&255, g = (old>>8)&255, b = old&255;
    *p = (uint32_t)(r+((GetRValue(c)-r)*k>>8))<<16 | (uint32_t)(g+((GetGValue(c)-g)*k>>8))<<8 | (uint32_t)(b+((GetBValue(c)-b)*k>>8));
}
// A filled box with smooth round corners. Radius in points, edges in pixels.
static void draw_box(Canvas *cv, RECT r, float radius, COLORREF c, float alpha) {
    RECT b;
    if (!IntersectRect(&b,&r,&cv->clip)) return;
    GdiFlush();
    float rad = min(radius*unit(),min(r.right-r.left,r.bottom-r.top)/2.0f);
    for (int y=b.top; y<b.bottom; y++) {
        uint32_t *row = cv->bits+(size_t)(y-cv->y0)*cv->w-cv->x0;
        float cy = y+0.5f, dy = cy < r.top+rad ? r.top+rad-cy : cy > r.bottom-rad ? cy-(r.bottom-rad) : 0;
        int x = b.left;
        if (alpha >= 1 && dy <= 0) {
            uint32_t whole = (uint32_t)GetRValue(c)<<16 | (uint32_t)GetGValue(c)<<8 | GetBValue(c);
            for (; x<b.right; x++) row[x] = whole;
        }
        for (; x<b.right; x++) {
            float a = alpha;
            if (dy > 0) {
                float cx = x+0.5f, dx = cx < r.left+rad ? r.left+rad-cx : cx > r.right-rad ? cx-(r.right-rad) : 0;
                if (dx > 0) a *= max(0.0f,min(1.0f,rad+0.5f-sqrtf(dx*dx+dy*dy)));
            }
            canvas_dot(row+x,c,a);
        }
    }
}
static void draw_card(Canvas *cv, RECT r, float radius, COLORREF fill, COLORREF line) {
    int one = max(1,px(1));
    draw_box(cv,r,radius,line,1);
    InflateRect(&r,-one,-one);
    draw_box(cv,r,radius-1,fill,1);
}
// An icon with its 16-point box at x, y, drawn `size` points wide with 1.4-point round strokes.
static void draw_icon(Canvas *cv, int icon, float x, float y, float size, COLORREF c) {
    if (icon < 0 || icon >= IcCount) return;
    float k = size/16.0f*unit(), half = 0.7f*k;
    int n = (int)ceilf(size*unit())+2;
    static float far2[72*72];
    n = min(n,72);
    for (int i=0; i<n*n; i++) far2[i] = 1e9f;
    for (const int16_t *d=icon_data+icon_at[icon]; *d; d+=1+2**d) {
        for (int i=1; i<*d; i++) {
            float ax = d[2*i-1]*k/100+1, ay = d[2*i]*k/100+1, bx = d[2*i+1]*k/100+1, by = d[2*i+2]*k/100+1;
            float ux = bx-ax, uy = by-ay, len = ux*ux+uy*uy;
            int x0 = max(0,(int)(min(ax,bx)-half-1)), x1 = min(n-1,(int)(max(ax,bx)+half+1));
            int y0 = max(0,(int)(min(ay,by)-half-1)), y1 = min(n-1,(int)(max(ay,by)+half+1));
            for (int py=y0; py<=y1; py++) for (int qx=x0; qx<=x1; qx++) {
                float vx = qx+0.5f-ax, vy = py+0.5f-ay, t = len > 0 ? max(0.0f,min(1.0f,(vx*ux+vy*uy)/len)) : 0;
                vx -= t*ux; vy -= t*uy;
                float dd = vx*vx+vy*vy;
                if (dd < far2[py*n+qx]) far2[py*n+qx] = dd;
            }
        }
    }
    GdiFlush();
    int left = (int)floorf(x+0.5f)-1, top = (int)floorf(y+0.5f)-1;
    for (int py=0; py<n; py++) for (int qx=0; qx<n; qx++) {
        int sx = left+qx, sy = top+py;
        if (far2[py*n+qx] > 1e8f || sx < cv->clip.left || sx >= cv->clip.right || sy < cv->clip.top || sy >= cv->clip.bottom) continue;
        canvas_dot(cv->bits+(size_t)(sy-cv->y0)*cv->w+(sx-cv->x0),c,half+0.5f-sqrtf(far2[py*n+qx]));
    }
}
static void draw_icon_in(Canvas *cv, int icon, RECT r, float size, COLORREF c) {
    draw_icon(cv,icon,(r.left+r.right-size*unit())/2,(r.top+r.bottom-size*unit())/2,size,c);
}

enum { FontSmall, FontStrong, FontTitle, FontCount };
static HFONT draw_fonts[FontCount];
static HFONT draw_font(int f) {
    if (!draw_fonts[f]) {
        static const struct { int size, weight; } spec[FontCount] = {{13,400},{13,600},{22,600}};
        LOGFONTW font = {.lfHeight=-px(spec[f].size),.lfWeight=spec[f].weight,.lfCharSet=DEFAULT_CHARSET,.lfQuality=CLEARTYPE_QUALITY};
        wcscpy_s(font.lfFaceName,LF_FACESIZE,L"Segoe UI Variable Text");
        draw_fonts[f] = CreateFontIndirectW(&font);
        WCHAR got[LF_FACESIZE] = L"";
        HDC dc = GetDC(NULL);
        HGDIOBJ old = SelectObject(dc,draw_fonts[f]);
        GetTextFaceW(dc,LF_FACESIZE,got);
        SelectObject(dc,old);
        ReleaseDC(NULL,dc);
        if (_wcsicmp(got,font.lfFaceName)) {
            DeleteObject(draw_fonts[f]);
            wcscpy_s(font.lfFaceName,LF_FACESIZE,L"Segoe UI");
            draw_fonts[f] = CreateFontIndirectW(&font);
        }
    }
    return draw_fonts[f];
}
static void draw_text(Canvas *cv, int font, RECT r, const WCHAR *s, COLORREF c, UINT format) {
    SelectObject(cv->dc,draw_font(font));
    SetTextColor(cv->dc,c);
    DrawTextW(cv->dc,s,-1,&r,format|DT_SINGLELINE|DT_VCENTER|DT_NOPREFIX|DT_END_ELLIPSIS);
}
static int text_width(int font, const WCHAR *s) {
    HDC dc = GetDC(NULL);
    HGDIOBJ old = SelectObject(dc,draw_font(font));
    SIZE size = {0};
    GetTextExtentPoint32W(dc,s,(int)wcslen(s),&size);
    SelectObject(dc,old);
    ReleaseDC(NULL,dc);
    return size.cx;
}
static void draw_finish(void) { for (int i=0; i<FontCount; i++) if (draw_fonts[i]) { DeleteObject(draw_fonts[i]); draw_fonts[i] = NULL; } }
