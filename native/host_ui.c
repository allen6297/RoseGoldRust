#include "rg_mobile.h"

static int32_t rg_ui_forced_headless(void) {
    const char *e = getenv("RG_UI_HEADLESS");
    if (e == NULL || e[0] == '\0' || strcmp(e, "0") == 0) {
        return 0;
    }
#if defined(_WIN32)
    if (_stricmp(e, "false") == 0) {
        return 0;
    }
#else
    if (strcmp(e, "false") == 0) {
        return 0;
    }
#endif
    return 1;
}

static char g_ui_backend_override[32];

static int32_t rg_ui_streq_ci(const char *a, const char *b) {
    if (a == NULL || b == NULL) {
        return 0;
    }
    while (*a != '\0' && *b != '\0') {
        char ca = *a;
        char cb = *b;
        if (ca >= 'A' && ca <= 'Z') {
            ca = (char) (ca - 'A' + 'a');
        }
        if (cb >= 'A' && cb <= 'Z') {
            cb = (char) (cb - 'A' + 'a');
        }
        if (ca != cb) {
            return 0;
        }
        a++;
        b++;
    }
    return *a == '\0' && *b == '\0';
}

static const char *rg_ui_normalize_backend(const char *name) {
    if (name == NULL || name[0] == '\0') {
        return "";
    }
    if (rg_ui_streq_ci(name, "headless") || rg_ui_streq_ci(name, "software") || rg_ui_streq_ci(name, "none")) {
        return "none";
    }
    if (rg_ui_streq_ci(name, "appkit") || rg_ui_streq_ci(name, "macos") || rg_ui_streq_ci(name, "cocoa")) {
        return "cocoa";
    }
    if (rg_ui_streq_ci(name, "windows") || rg_ui_streq_ci(name, "gdi") || rg_ui_streq_ci(name, "win32")) {
        return "win32";
    }
    if (rg_ui_streq_ci(name, "x11")) {
        return "x11";
    }
    if (rg_ui_streq_ci(name, "canvas") || rg_ui_streq_ci(name, "web")) {
        return "canvas";
    }
    return name;
}

static const char *rg_ui_requested_backend(void) {
    const char *env;
    if (g_ui_backend_override[0] != '\0') {
        return g_ui_backend_override;
    }
    env = getenv("RG_UI_BACKEND");
    if (env != NULL && env[0] != '\0') {
        return rg_ui_normalize_backend(env);
    }
#if defined(_WIN32)
    return "win32";
#elif defined(__APPLE__)
    return "cocoa";
#else
    return "x11";
#endif
}

static const char *rg_ui_platform_backend(void) {
#if RG_MOBILE
    return "none";
#elif defined(_WIN32)
    return "win32";
#elif defined(__APPLE__)
    return "cocoa";
#else
    return "x11";
#endif
}

static int32_t rg_ui_backend_allows_native(void) {
    const char *req;
    if (rg_ui_forced_headless()) {
        return 0;
    }
    req = rg_ui_requested_backend();
    if (strcmp(req, "none") == 0 || strcmp(req, "canvas") == 0) {
        return 0;
    }
    return strcmp(req, rg_ui_platform_backend()) == 0;
}

static uint32_t rg_ui_pack(int64_t color) {
    uint32_t r = (uint32_t) ((color >> 16) & 255);
    uint32_t g = (uint32_t) ((color >> 8) & 255);
    uint32_t b = (uint32_t) (color & 255);
    return b | (g << 8) | (r << 16);
}

static void rg_ui_ensure_fb(RGWin *win) {
    int32_t w;
    int32_t h;
    uint32_t fill;
    size_t n;
    if (win == NULL) {
        return;
    }
    w = win->w > 0 ? win->w : 1;
    h = win->h > 0 ? win->h : 1;
    if (w > RG_UI_MAX) {
        w = RG_UI_MAX;
    }
    if (h > RG_UI_MAX) {
        h = RG_UI_MAX;
    }
    if (win->fb != NULL && win->fb_w == w && win->fb_h == h) {
        return;
    }
    free(win->fb);
    n = (size_t) w * (size_t) h;
    win->fb = (uint32_t *) malloc(n * sizeof(uint32_t));
    if (win->fb == NULL) {
        rg_die("out of memory");
    }
    fill = rg_ui_pack(0xF2F2F2);
    {
        size_t i;
        for (i = 0; i < n; i++) {
            win->fb[i] = fill;
        }
    }
    win->fb_w = w;
    win->fb_h = h;
}

static void rg_ui_clip_box(RGWin *win, int32_t *x0, int32_t *y0, int32_t *x1, int32_t *y1) {
    if (*x0 < 0) {
        *x0 = 0;
    }
    if (*y0 < 0) {
        *y0 = 0;
    }
    if (*x1 > win->fb_w) {
        *x1 = win->fb_w;
    }
    if (*y1 > win->fb_h) {
        *y1 = win->fb_h;
    }
    if (win->nclips > 0) {
        RGClip c = win->clips[win->nclips - 1];
        if (*x0 < c.x0) {
            *x0 = c.x0;
        }
        if (*y0 < c.y0) {
            *y0 = c.y0;
        }
        if (*x1 > c.x1) {
            *x1 = c.x1;
        }
        if (*y1 > c.y1) {
            *y1 = c.y1;
        }
    }
}

static void rg_ui_clear(RGWin *win, int64_t color) {
    uint32_t p;
    size_t n;
    size_t i;
    rg_ui_ensure_fb(win);
    p = rg_ui_pack(color);
    n = (size_t) win->fb_w * (size_t) win->fb_h;
    for (i = 0; i < n; i++) {
        win->fb[i] = p;
    }
}

static void rg_ui_fill(RGWin *win, int32_t x, int32_t y, int32_t w, int32_t h, int64_t color) {
    int32_t x0;
    int32_t y0;
    int32_t x1;
    int32_t y1;
    int32_t row;
    uint32_t p;
    rg_ui_ensure_fb(win);
    if (w < 1 || h < 1) {
        return;
    }
    x0 = x;
    y0 = y;
    x1 = x + w;
    y1 = y + h;
    rg_ui_clip_box(win, &x0, &y0, &x1, &y1);
    if (x0 >= x1 || y0 >= y1) {
        return;
    }
    p = rg_ui_pack(color);
    for (row = y0; row < y1; row++) {
        int32_t col;
        uint32_t *dest = win->fb + (size_t) row * (size_t) win->fb_w + (size_t) x0;
        for (col = x0; col < x1; col++) {
            *dest++ = p;
        }
    }
}

static uint32_t rg_ui_blend(uint32_t dst, uint32_t src, int32_t cover) {
    int32_t a = cover < 0 ? 0 : cover > 255 ? 255 : cover;
    int32_t na = 255 - a;
    int32_t db = (int32_t) (dst & 255);
    int32_t dg = (int32_t) ((dst >> 8) & 255);
    int32_t dr = (int32_t) ((dst >> 16) & 255);
    int32_t sb = (int32_t) (src & 255);
    int32_t sg = (int32_t) ((src >> 8) & 255);
    int32_t sr = (int32_t) ((src >> 16) & 255);
    return (uint32_t) ((sb * a + db * na) / 255)
            | ((uint32_t) ((sg * a + dg * na) / 255) << 8)
            | ((uint32_t) ((sr * a + dr * na) / 255) << 16);
}

static void rg_ui_plot(RGWin *win, int32_t x, int32_t y, uint32_t p) {
    if (x < 0 || y < 0 || x >= win->fb_w || y >= win->fb_h) {
        return;
    }
    if (win->nclips > 0) {
        RGClip c = win->clips[win->nclips - 1];
        if (x < c.x0 || y < c.y0 || x >= c.x1 || y >= c.y1) {
            return;
        }
    }
    win->fb[(size_t) y * (size_t) win->fb_w + (size_t) x] = p;
}

static void rg_ui_line(RGWin *win, int32_t x0, int32_t y0, int32_t x1, int32_t y1, int64_t color) {
    int32_t dx = x1 > x0 ? x1 - x0 : x0 - x1;
    int32_t sx = x0 < x1 ? 1 : -1;
    int32_t dy = y1 > y0 ? y0 - y1 : y1 - y0;
    int32_t sy = y0 < y1 ? 1 : -1;
    int32_t err = dx + dy;
    uint32_t p;
    rg_ui_ensure_fb(win);
    p = rg_ui_pack(color);
    for (;;) {
        rg_ui_plot(win, x0, y0, p);
        if (x0 == x1 && y0 == y1) {
            break;
        }
        {
            int32_t e2 = err * 2;
            if (e2 >= dy) {
                err += dy;
                x0 += sx;
            }
            if (e2 <= dx) {
                err += dx;
                y0 += sy;
            }
        }
    }
}

static void rg_ui_stroke_rect(RGWin *win, int32_t x, int32_t y, int32_t w, int32_t h, int64_t color) {
    if (w < 1 || h < 1) {
        return;
    }
    rg_ui_fill(win, x, y, w, 1, color);
    rg_ui_fill(win, x, y + h - 1, w, 1, color);
    rg_ui_fill(win, x, y, 1, h, color);
    rg_ui_fill(win, x + w - 1, y, 1, h, color);
}

static float rg_ui_sd_round(float px, float py, float hw, float hh, float r) {
    float ax = fabsf(px) - hw + r;
    float ay = fabsf(py) - hh + r;
    float qx = ax > 0 ? ax : 0;
    float qy = ay > 0 ? ay : 0;
    float mx = ax > ay ? ax : ay;
    float inside = mx < 0 ? mx : 0;
    return sqrtf(qx * qx + qy * qy) + inside - r;
}

static void rg_ui_round(RGWin *win, int32_t x, int32_t y, int32_t w, int32_t h, int32_t radius, int64_t color,
        int32_t fill) {
    int32_t x0;
    int32_t y0;
    int32_t x1;
    int32_t y1;
    int32_t row;
    uint32_t p;
    float hw;
    float hh;
    float r;
    float cx;
    float cy;
    rg_ui_ensure_fb(win);
    if (w < 1 || h < 1) {
        return;
    }
    if (radius < 0) {
        radius = 0;
    }
    if (radius * 2 > w) {
        radius = w / 2;
    }
    if (radius * 2 > h) {
        radius = h / 2;
    }
    if (radius <= 0) {
        if (fill) {
            rg_ui_fill(win, x, y, w, h, color);
        } else {
            rg_ui_stroke_rect(win, x, y, w, h, color);
        }
        return;
    }
    x0 = x;
    y0 = y;
    x1 = x + w;
    y1 = y + h;
    rg_ui_clip_box(win, &x0, &y0, &x1, &y1);
    if (x0 >= x1 || y0 >= y1) {
        return;
    }
    p = rg_ui_pack(color);
    hw = (float) w * 0.5f;
    hh = (float) h * 0.5f;
    r = (float) radius;
    cx = (float) x + hw;
    cy = (float) y + hh;
    for (row = y0; row < y1; row++) {
        int32_t col;
        for (col = x0; col < x1; col++) {
            float d = rg_ui_sd_round((float) col + 0.5f - cx, (float) row + 0.5f - cy, hw, hh, r);
            float cover = fill ? 0.5f - d : 1.0f - fabsf(d);
            int32_t a;
            if (cover <= 0) {
                continue;
            }
            if (cover >= 1) {
                win->fb[(size_t) row * (size_t) win->fb_w + (size_t) col] = p;
                continue;
            }
            a = (int32_t) (cover * 255.0f + 0.5f);
            if (a > 0) {
                uint32_t *slot = &win->fb[(size_t) row * (size_t) win->fb_w + (size_t) col];
                *slot = rg_ui_blend(*slot, p, a);
            }
        }
    }
}

static void rg_ui_blit_rgb(RGWin *win, int32_t x, int32_t y, int32_t iw, int32_t ih, RGArray *px) {
    int32_t row;
    rg_ui_ensure_fb(win);
    if (px == NULL || iw < 1 || ih < 1) {
        return;
    }
    for (row = 0; row < ih; row++) {
        int32_t col;
        for (col = 0; col < iw; col++) {
            int32_t i = row * iw + col;
            int64_t color;
            if (i >= px->len || px->items[i].kind != RG_INT) {
                continue;
            }
            color = px->items[i].i;
            rg_ui_plot(win, x + col, y + row, rg_ui_pack(color));
        }
    }
}

#if defined(_WIN32)

#ifndef DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
#define DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 ((HANDLE) (intptr_t) -4)
#endif

static int32_t g_ui_dpi;
static HFONT g_ui_font;
static int32_t g_ui_font_h;

static void rg_ui_enable_dpi(void) {
    static int32_t done;
    HMODULE user32;
    typedef BOOL (WINAPI *CtxFn)(HANDLE);
    typedef HRESULT (WINAPI *ShcoreFn)(int);
    CtxFn ctx;
    if (done) {
        return;
    }
    done = 1;
    user32 = GetModuleHandleW(L"user32.dll");
    ctx = user32 == NULL ? NULL : (CtxFn) GetProcAddress(user32, "SetProcessDpiAwarenessContext");
    if (ctx != NULL && ctx(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)) {
        return;
    }
    {
        HMODULE shcore = LoadLibraryW(L"shcore.dll");
        if (shcore != NULL) {
            ShcoreFn aware = (ShcoreFn) GetProcAddress(shcore, "SetProcessDpiAwareness");
            if (aware != NULL) {
                aware(2);
            }
        }
    }
    SetProcessDPIAware();
}

static int32_t rg_ui_system_dpi(void) {
    typedef UINT (WINAPI *SysFn)(void);
    HMODULE user32 = GetModuleHandleW(L"user32.dll");
    SysFn sys = user32 == NULL ? NULL : (SysFn) GetProcAddress(user32, "GetDpiForSystem");
    if (sys != NULL) {
        UINT d = sys();
        if (d > 0) {
            return (int32_t) d;
        }
    }
    {
        HDC hdc = GetDC(NULL);
        int32_t dpi = 96;
        if (hdc != NULL) {
            dpi = GetDeviceCaps(hdc, LOGPIXELSX);
            ReleaseDC(NULL, hdc);
        }
        return dpi > 0 ? dpi : 96;
    }
}

static int32_t rg_ui_hwnd_dpi(HWND hwnd) {
    typedef UINT (WINAPI *WinFn)(HWND);
    HMODULE user32 = GetModuleHandleW(L"user32.dll");
    WinFn fn = user32 == NULL ? NULL : (WinFn) GetProcAddress(user32, "GetDpiForWindow");
    if (fn != NULL && hwnd != NULL) {
        UINT d = fn(hwnd);
        if (d > 0) {
            return (int32_t) d;
        }
    }
    return rg_ui_system_dpi();
}

static int32_t rg_ui_scale(int32_t px, int32_t dpi) {
    if (dpi <= 0 || dpi == 96) {
        return px;
    }
    return (int32_t) (((int64_t) px * dpi + 48) / 96);
}

static void rg_ui_drop_font(void) {
    if (g_ui_font != NULL && g_ui_font != GetStockObject(DEFAULT_GUI_FONT)) {
        DeleteObject(g_ui_font);
    }
    g_ui_font = NULL;
    g_ui_font_h = 0;
}

static void rg_ui_set_dpi(int32_t dpi) {
    if (dpi < 96) {
        dpi = 96;
    }
    if (g_ui_dpi == dpi && g_ui_font != NULL) {
        return;
    }
    g_ui_dpi = dpi;
    rg_ui_drop_font();
}

static HFONT rg_ui_font(void) {
    int32_t dpi = g_ui_dpi > 0 ? g_ui_dpi : rg_ui_system_dpi();
    LOGFONTW lf;
    if (g_ui_font != NULL) {
        return g_ui_font;
    }
    memset(&lf, 0, sizeof(lf));
    lf.lfHeight = -MulDiv(12, dpi, 72);
    lf.lfWeight = FW_NORMAL;
    lf.lfCharSet = DEFAULT_CHARSET;
    lf.lfQuality = ANTIALIASED_QUALITY;
    lf.lfOutPrecision = OUT_TT_PRECIS;
    lf.lfClipPrecision = CLIP_DEFAULT_PRECIS;
    lf.lfPitchAndFamily = DEFAULT_PITCH | FF_DONTCARE;
    memcpy(lf.lfFaceName, L"Segoe UI", sizeof(L"Segoe UI"));
    g_ui_font = CreateFontIndirectW(&lf);
    if (g_ui_font == NULL) {
        memcpy(lf.lfFaceName, L"Segoe UI Variable", sizeof(L"Segoe UI Variable"));
        g_ui_font = CreateFontIndirectW(&lf);
    }
    if (g_ui_font == NULL) {
        g_ui_font = (HFONT) GetStockObject(DEFAULT_GUI_FONT);
    }
    return g_ui_font;
}

static void rg_ui_font_metrics(int32_t *height, HDC hdc) {
    TEXTMETRICW tm;
    HFONT old = (HFONT) SelectObject(hdc, rg_ui_font());
    GetTextMetricsW(hdc, &tm);
    SelectObject(hdc, old);
    if (height != NULL) {
        *height = tm.tmHeight > 0 ? (int32_t) tm.tmHeight : rg_ui_scale(16, g_ui_dpi > 0 ? g_ui_dpi : 96);
    }
}

static int32_t rg_ui_font_height(void) {
    HDC hdc;
    if (g_ui_font_h > 0) {
        return g_ui_font_h;
    }
    hdc = GetDC(NULL);
    if (hdc == NULL) {
        return rg_ui_scale(16, g_ui_dpi > 0 ? g_ui_dpi : 96);
    }
    rg_ui_font_metrics(&g_ui_font_h, hdc);
    ReleaseDC(NULL, hdc);
    if (g_ui_font_h < 1) {
        g_ui_font_h = rg_ui_scale(16, g_ui_dpi > 0 ? g_ui_dpi : 96);
    }
    return g_ui_font_h;
}

static wchar_t *rg_ui_widen(const char *s) {
    int n;
    wchar_t *w;
    if (s == NULL) {
        s = "";
    }
    n = MultiByteToWideChar(CP_UTF8, 0, s, -1, NULL, 0);
    if (n < 1) {
        w = (wchar_t *) malloc(sizeof(wchar_t));
        if (w == NULL) {
            rg_die("out of memory");
        }
        w[0] = 0;
        return w;
    }
    w = (wchar_t *) malloc((size_t) n * sizeof(wchar_t));
    if (w == NULL) {
        rg_die("out of memory");
    }
    MultiByteToWideChar(CP_UTF8, 0, s, -1, w, n);
    return w;
}

static int32_t rg_ui_text_width(const char *s) {
    HDC hdc;
    SIZE sz;
    wchar_t *w;
    HFONT old;
    if (s == NULL || s[0] == '\0') {
        return 0;
    }
    hdc = GetDC(NULL);
    if (hdc == NULL) {
        return (int32_t) strlen(s) * 8;
    }
    w = rg_ui_widen(s);
    old = (HFONT) SelectObject(hdc, rg_ui_font());
    if (GetTextExtentPoint32W(hdc, w, (int) wcslen(w), &sz)) {
        SelectObject(hdc, old);
        ReleaseDC(NULL, hdc);
        free(w);
        return sz.cx;
    }
    SelectObject(hdc, old);
    ReleaseDC(NULL, hdc);
    free(w);
    return (int32_t) strlen(s) * 8;
}

static void rg_ui_text(RGWin *win, int32_t x, int32_t y, const char *s, int64_t color) {
    BITMAPINFO bmi;
    void *bits = NULL;
    HDC hdc;
    HDC mem;
    HBITMAP dib;
    HBITMAP old_bmp;
    HFONT old_font;
    wchar_t *w;
    uint32_t *src;
    uint32_t *dst;
    int32_t row;
    COLORREF rgb;
    rg_ui_ensure_fb(win);
    if (s == NULL || s[0] == '\0' || win->fb_w < 1 || win->fb_h < 1) {
        return;
    }
    memset(&bmi, 0, sizeof(bmi));
    bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    bmi.bmiHeader.biWidth = win->fb_w;
    bmi.bmiHeader.biHeight = -win->fb_h;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;
    hdc = GetDC(NULL);
    if (hdc == NULL) {
        return;
    }
    mem = CreateCompatibleDC(hdc);
    dib = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &bits, NULL, 0);
    if (mem == NULL || dib == NULL || bits == NULL) {
        if (dib != NULL) {
            DeleteObject(dib);
        }
        if (mem != NULL) {
            DeleteDC(mem);
        }
        ReleaseDC(NULL, hdc);
        return;
    }
    memcpy(bits, win->fb, (size_t) win->fb_w * (size_t) win->fb_h * sizeof(uint32_t));
    old_bmp = (HBITMAP) SelectObject(mem, dib);
    old_font = (HFONT) SelectObject(mem, rg_ui_font());
    SetBkMode(mem, TRANSPARENT);
    SetTextAlign(mem, TA_LEFT | TA_TOP);
    rgb = RGB((int) ((color >> 16) & 255), (int) ((color >> 8) & 255), (int) (color & 255));
    SetTextColor(mem, rgb);
    if (win->nclips > 0) {
        RGClip c = win->clips[win->nclips - 1];
        IntersectClipRect(mem, c.x0, c.y0, c.x1, c.y1);
    }
    w = rg_ui_widen(s);
    TextOutW(mem, x, y, w, (int) wcslen(w));
    free(w);
    SelectObject(mem, old_font);
    SelectObject(mem, old_bmp);
    src = (uint32_t *) bits;
    dst = win->fb;
    for (row = 0; row < win->fb_h; row++) {
        memcpy(dst + (size_t) row * (size_t) win->fb_w, src + (size_t) row * (size_t) win->fb_w,
                (size_t) win->fb_w * sizeof(uint32_t));
    }
    DeleteObject(dib);
    DeleteDC(mem);
    ReleaseDC(NULL, hdc);
}

static RGWin *rg_ui_from_hwnd(HWND hwnd) {
    if (hwnd == NULL) {
        return NULL;
    }
    return (RGWin *) GetWindowLongPtrW(hwnd, GWLP_USERDATA);
}

static void rg_ui_feed_key(RGWin *win, int32_t code, const char *text) {
    if (win == NULL) {
        return;
    }
    win->key_code = code;
    free(win->key_text);
    win->key_text = rg_strdup(text == NULL ? "" : text);
    win->keyp = 1;
    win->needs_frame = 1;
}

static void rg_ui_present(RGWin *win) {
    PAINTSTRUCT ps;
    HDC hdc;
    BITMAPINFO bmi;
    if (win == NULL || win->hwnd == NULL) {
        return;
    }
    rg_ui_ensure_fb(win);
    hdc = BeginPaint(win->hwnd, &ps);
    if (hdc == NULL) {
        hdc = GetDC(win->hwnd);
        if (hdc == NULL) {
            return;
        }
        memset(&bmi, 0, sizeof(bmi));
        bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
        bmi.bmiHeader.biWidth = win->fb_w;
        bmi.bmiHeader.biHeight = -win->fb_h;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;
        SetDIBitsToDevice(hdc, 0, 0, (UINT) win->fb_w, (UINT) win->fb_h, 0, 0, 0, (UINT) win->fb_h, win->fb, &bmi,
                DIB_RGB_COLORS);
        ReleaseDC(win->hwnd, hdc);
        return;
    }
    memset(&bmi, 0, sizeof(bmi));
    bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    bmi.bmiHeader.biWidth = win->fb_w;
    bmi.bmiHeader.biHeight = -win->fb_h;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;
    SetDIBitsToDevice(hdc, 0, 0, (UINT) win->fb_w, (UINT) win->fb_h, 0, 0, 0, (UINT) win->fb_h, win->fb, &bmi,
            DIB_RGB_COLORS);
    EndPaint(win->hwnd, &ps);
}

static LPCSTR rg_ui_cursor(int32_t kind) {
    if (kind == 1) {
        return IDC_HAND;
    }
    if (kind == 2) {
        return IDC_IBEAM;
    }
    return IDC_ARROW;
}

static LRESULT CALLBACK rg_ui_wndproc(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam) {
    RGWin *win = rg_ui_from_hwnd(hwnd);
    switch (msg) {
        case WM_NCCREATE: {
            CREATESTRUCTW *cs = (CREATESTRUCTW *) lparam;
            typedef BOOL (WINAPI *NcFn)(HWND);
            HMODULE user32 = GetModuleHandleW(L"user32.dll");
            NcFn enable = user32 == NULL ? NULL : (NcFn) GetProcAddress(user32, "EnableNonClientDpiScaling");
            if (enable != NULL) {
                enable(hwnd);
            }
            if (cs != NULL) {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, (LONG_PTR) cs->lpCreateParams);
            }
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        case WM_CLOSE:
            if (win != NULL) {
                win->alive = 0;
            }
            DestroyWindow(hwnd);
            return 0;
        case WM_DESTROY:
            if (win != NULL) {
                win->hwnd = NULL;
                win->alive = 0;
            }
            return 0;
        case WM_PAINT:
            if (win != NULL) {
                rg_ui_present(win);
                return 0;
            }
            break;
        case WM_DPICHANGED:
            if (win != NULL) {
                RECT *nr = (RECT *) lparam;
                int32_t dpi = (int32_t) HIWORD(wparam);
                rg_ui_set_dpi(dpi);
                win->dpi = dpi;
                if (nr != NULL) {
                    SetWindowPos(hwnd, NULL, nr->left, nr->top, nr->right - nr->left, nr->bottom - nr->top,
                            SWP_NOZORDER | SWP_NOACTIVATE);
                }
            }
            return 0;
        case WM_SIZE:
            if (win != NULL && wparam != SIZE_MINIMIZED) {
                int32_t w = LOWORD(lparam);
                int32_t h = HIWORD(lparam);
                if (w > 0 && h > 0 && w <= RG_UI_MAX && h <= RG_UI_MAX) {
                    win->w = w;
                    win->h = h;
                    rg_ui_ensure_fb(win);
                }
            }
            return 0;
        case WM_MOUSEMOVE:
            if (win != NULL) {
                win->mx = GET_X_LPARAM(lparam);
                win->my = GET_Y_LPARAM(lparam);
            }
            return 0;
        case WM_LBUTTONDOWN:
            if (win != NULL) {
                win->mx = GET_X_LPARAM(lparam);
                win->my = GET_Y_LPARAM(lparam);
                win->down = 1;
                SetCapture(hwnd);
            }
            return 0;
        case WM_LBUTTONUP:
            if (win != NULL) {
                win->mx = GET_X_LPARAM(lparam);
                win->my = GET_Y_LPARAM(lparam);
                win->down = 0;
                win->click = 1;
                win->needs_frame = 1;
                ReleaseCapture();
            }
            return 0;
        case WM_RBUTTONUP:
            if (win != NULL) {
                win->mx = GET_X_LPARAM(lparam);
                win->my = GET_Y_LPARAM(lparam);
                win->rclick = 1;
                win->needs_frame = 1;
            }
            return 0;
        case WM_MOUSEWHEEL:
            if (win != NULL) {
                int32_t delta = GET_WHEEL_DELTA_WPARAM(wparam);
                int32_t px;
                win->wheel_acc += delta;
                px = win->wheel_acc * 48 / 120;
                if (px != 0) {
                    win->wheel_acc -= px * 120 / 48;
                    if (!win->scrollp) {
                        win->sdx = 0;
                        win->sdy = 0;
                    }
                    win->sdy += -px;
                    win->scrollp = 1;
                }
            }
            return 0;
        case WM_SETCURSOR:
            if (win != NULL && LOWORD(lparam) == HTCLIENT) {
                SetCursor(LoadCursorA(NULL, rg_ui_cursor(win->cursor)));
                return TRUE;
            }
            break;
        case WM_KEYDOWN:
            if (win != NULL) {
                int32_t vk = (int32_t) wparam;
                int32_t shift = (GetKeyState(VK_SHIFT) & 0x8000) != 0;
                int32_t ctrl = (GetKeyState(VK_CONTROL) & 0x8000) != 0;
                const char *mod = shift && ctrl ? "ctrl+shift" : shift ? "shift" : ctrl ? "ctrl" : "";
                if (vk == VK_TAB) {
                    rg_ui_feed_key(win, vk, shift ? "shift" : "");
                    return 0;
                }
                if (vk == VK_LEFT || vk == VK_RIGHT || vk == VK_HOME || vk == VK_END || vk == VK_DELETE
                        || vk == VK_UP || vk == VK_DOWN || vk == VK_PRIOR || vk == VK_NEXT || vk == VK_ESCAPE) {
                    rg_ui_feed_key(win, vk, mod);
                    return 0;
                }
                if (ctrl && vk >= 'A' && vk <= 'Z') {
                    rg_ui_feed_key(win, vk, shift ? "ctrl+shift" : "ctrl");
                    return 0;
                }
            }
            break;
        case WM_CHAR:
            if (win != NULL) {
                wchar_t ch = (wchar_t) wparam;
                if (ch == 9) {
                    return 0;
                }
                if (ch == 8 || ch == 13) {
                    char buf[2] = { (char) ch, 0 };
                    rg_ui_feed_key(win, (int32_t) ch, buf);
                } else if (ch >= 32 && ch != 127) {
                    char utf8[8];
                    int n = WideCharToMultiByte(CP_UTF8, 0, &ch, 1, utf8, (int) sizeof(utf8) - 1, NULL, NULL);
                    if (n > 0) {
                        utf8[n] = 0;
                        rg_ui_feed_key(win, (int32_t) ch, utf8);
                    }
                }
                return 0;
            }
            break;
        default:
            break;
    }
    return DefWindowProcW(hwnd, msg, wparam, lparam);
}

static ATOM rg_ui_register(void) {
    static ATOM atom;
    WNDCLASSW wc;
    if (atom != 0) {
        return atom;
    }
    rg_ui_enable_dpi();
    memset(&wc, 0, sizeof(wc));
    wc.style = CS_HREDRAW | CS_VREDRAW | CS_OWNDC;
    wc.lpfnWndProc = rg_ui_wndproc;
    wc.hInstance = GetModuleHandleW(NULL);
    wc.hCursor = LoadCursorA(NULL, IDC_ARROW);
    wc.hbrBackground = (HBRUSH) (COLOR_WINDOW + 1);
    wc.lpszClassName = L"RoseGoldWin";
    atom = RegisterClassW(&wc);
    return atom;
}

static void rg_ui_destroy_hwnd(RGWin *win) {
    if (win != NULL && win->hwnd != NULL) {
        HWND hwnd = win->hwnd;
        win->hwnd = NULL;
        DestroyWindow(hwnd);
    }
}

static void rg_ui_create_hwnd(RGWin *win) {
    RECT rc;
    RECT client;
    DWORD style = WS_OVERLAPPEDWINDOW;
    wchar_t *title;
    int32_t cw;
    int32_t ch;
    int32_t dpi;
    if (win == NULL || win->hwnd != NULL || !rg_ui_backend_allows_native()) {
        return;
    }
    if (rg_ui_register() == 0) {
        return;
    }
    dpi = rg_ui_system_dpi();
    rg_ui_set_dpi(dpi);
    if (win->dpi <= 0) {
        win->w = rg_ui_scale(win->w, dpi);
        win->h = rg_ui_scale(win->h, dpi);
    }
    win->dpi = dpi;
    rg_ui_ensure_fb(win);
    rc.left = 0;
    rc.top = 0;
    rc.right = win->w;
    rc.bottom = win->h;
    AdjustWindowRect(&rc, style, FALSE);
    cw = rc.right - rc.left;
    ch = rc.bottom - rc.top;
    title = rg_ui_widen(win->title != NULL ? win->title : "RoseGold");
    win->hwnd = CreateWindowExW(0, L"RoseGoldWin", title, style, CW_USEDEFAULT, CW_USEDEFAULT, cw, ch, NULL, NULL,
            GetModuleHandleW(NULL), win);
    free(title);
    if (win->hwnd == NULL) {
        return;
    }
    dpi = rg_ui_hwnd_dpi(win->hwnd);
    rg_ui_set_dpi(dpi);
    win->dpi = dpi;
    if (GetClientRect(win->hwnd, &client)) {
        int32_t nw = client.right - client.left;
        int32_t nh = client.bottom - client.top;
        if (nw > 0 && nh > 0) {
            win->w = nw;
            win->h = nh;
            rg_ui_ensure_fb(win);
        }
    }
    ShowWindow(win->hwnd, win->mapped ? SW_SHOW : SW_HIDE);
    UpdateWindow(win->hwnd);
}

static int32_t rg_ui_any_hwnd(void) {
    RGWin *win;
    for (win = g_wins; win != NULL; win = win->next) {
        if (win->alive && win->hwnd != NULL) {
            return 1;
        }
    }
    return 0;
}

static void rg_ui_pump(void) {
    MSG msg;
    while (PeekMessageW(&msg, NULL, 0, 0, PM_REMOVE)) {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}

static void rg_ui_clipboard_set_os(const char *s) {
    wchar_t *w;
    size_t n;
    HGLOBAL mem;
    wchar_t *dest;
    w = rg_ui_widen(s);
    n = (wcslen(w) + 1) * sizeof(wchar_t);
    mem = GlobalAlloc(GMEM_MOVEABLE, n);
    if (mem == NULL) {
        free(w);
        return;
    }
    dest = (wchar_t *) GlobalLock(mem);
    if (dest == NULL) {
        GlobalFree(mem);
        free(w);
        return;
    }
    memcpy(dest, w, n);
    GlobalUnlock(mem);
    free(w);
    if (!OpenClipboard(NULL)) {
        GlobalFree(mem);
        return;
    }
    EmptyClipboard();
    SetClipboardData(CF_UNICODETEXT, mem);
    CloseClipboard();
}

#elif defined(__APPLE__) && !RG_MOBILE

#include "host_cocoa.h"

#define RG_UI_FONT_SCALE 2
#define RG_UI_FONT_CELL 16

static const uint8_t RG_UI_GLYPHS[95][8] = {
    {0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00},
    {0x18, 0x18, 0x18, 0x18, 0x18, 0x00, 0x18, 0x00},
    {0x6C, 0x6C, 0x6C, 0x00, 0x00, 0x00, 0x00, 0x00},
    {0x6C, 0x6C, 0xFE, 0x6C, 0xFE, 0x6C, 0x6C, 0x00},
    {0x18, 0x7E, 0xC0, 0x7C, 0x06, 0xFC, 0x18, 0x00},
    {0xC6, 0xCC, 0x18, 0x30, 0x66, 0xC6, 0x00, 0x00},
    {0x38, 0x6C, 0x38, 0x76, 0xDC, 0xCC, 0x76, 0x00},
    {0x18, 0x18, 0x30, 0x00, 0x00, 0x00, 0x00, 0x00},
    {0x0C, 0x18, 0x30, 0x30, 0x30, 0x18, 0x0C, 0x00},
    {0x30, 0x18, 0x0C, 0x0C, 0x0C, 0x18, 0x30, 0x00},
    {0x00, 0x66, 0x3C, 0xFF, 0x3C, 0x66, 0x00, 0x00},
    {0x00, 0x18, 0x18, 0x7E, 0x18, 0x18, 0x00, 0x00},
    {0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x18, 0x30},
    {0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x18, 0x00},
    {0x00, 0x00, 0x00, 0x7E, 0x00, 0x00, 0x00, 0x00},
    {0x06, 0x0C, 0x18, 0x30, 0x60, 0xC0, 0x00, 0x00},
    {0x7C, 0xC6, 0xCE, 0xD6, 0xE6, 0xC6, 0x7C, 0x00},
    {0x18, 0x38, 0x18, 0x18, 0x18, 0x18, 0x7E, 0x00},
    {0x7C, 0xC6, 0x06, 0x1C, 0x70, 0xC0, 0xFE, 0x00},
    {0x7C, 0xC6, 0x06, 0x3C, 0x06, 0xC6, 0x7C, 0x00},
    {0x1C, 0x3C, 0x6C, 0xCC, 0xFE, 0x0C, 0x0C, 0x00},
    {0xFE, 0xC0, 0xFC, 0x06, 0x06, 0xC6, 0x7C, 0x00},
    {0x3C, 0x60, 0xC0, 0xFC, 0xC6, 0xC6, 0x7C, 0x00},
    {0xFE, 0xC6, 0x0C, 0x18, 0x30, 0x30, 0x30, 0x00},
    {0x7C, 0xC6, 0xC6, 0x7C, 0xC6, 0xC6, 0x7C, 0x00},
    {0x7C, 0xC6, 0xC6, 0x7E, 0x06, 0x0C, 0x78, 0x00},
    {0x00, 0x18, 0x18, 0x00, 0x00, 0x18, 0x18, 0x00},
    {0x00, 0x18, 0x18, 0x00, 0x00, 0x18, 0x18, 0x30},
    {0x0C, 0x18, 0x30, 0x60, 0x30, 0x18, 0x0C, 0x00},
    {0x00, 0x00, 0x7E, 0x00, 0x7E, 0x00, 0x00, 0x00},
    {0x60, 0x30, 0x18, 0x0C, 0x18, 0x30, 0x60, 0x00},
    {0x7C, 0xC6, 0x06, 0x1C, 0x18, 0x00, 0x18, 0x00},
    {0x7C, 0xC6, 0xDE, 0xDE, 0xDE, 0xC0, 0x7C, 0x00},
    {0x38, 0x6C, 0xC6, 0xC6, 0xFE, 0xC6, 0xC6, 0x00},
    {0xFC, 0xC6, 0xC6, 0xFC, 0xC6, 0xC6, 0xFC, 0x00},
    {0x7C, 0xC6, 0xC0, 0xC0, 0xC0, 0xC6, 0x7C, 0x00},
    {0xF8, 0xCC, 0xC6, 0xC6, 0xC6, 0xCC, 0xF8, 0x00},
    {0xFE, 0xC0, 0xC0, 0xFC, 0xC0, 0xC0, 0xFE, 0x00},
    {0xFE, 0xC0, 0xC0, 0xFC, 0xC0, 0xC0, 0xC0, 0x00},
    {0x7C, 0xC6, 0xC0, 0xCE, 0xC6, 0xC6, 0x7C, 0x00},
    {0xC6, 0xC6, 0xC6, 0xFE, 0xC6, 0xC6, 0xC6, 0x00},
    {0x7E, 0x18, 0x18, 0x18, 0x18, 0x18, 0x7E, 0x00},
    {0x06, 0x06, 0x06, 0x06, 0xC6, 0xC6, 0x7C, 0x00},
    {0xC6, 0xCC, 0xD8, 0xF0, 0xD8, 0xCC, 0xC6, 0x00},
    {0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xFE, 0x00},
    {0xC6, 0xEE, 0xFE, 0xD6, 0xC6, 0xC6, 0xC6, 0x00},
    {0xC6, 0xE6, 0xF6, 0xDE, 0xCE, 0xC6, 0xC6, 0x00},
    {0x7C, 0xC6, 0xC6, 0xC6, 0xC6, 0xC6, 0x7C, 0x00},
    {0xFC, 0xC6, 0xC6, 0xFC, 0xC0, 0xC0, 0xC0, 0x00},
    {0x7C, 0xC6, 0xC6, 0xC6, 0xD6, 0xCC, 0x76, 0x00},
    {0xFC, 0xC6, 0xC6, 0xFC, 0xD8, 0xCC, 0xC6, 0x00},
    {0x7C, 0xC6, 0xC0, 0x7C, 0x06, 0xC6, 0x7C, 0x00},
    {0x7E, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x00},
    {0xC6, 0xC6, 0xC6, 0xC6, 0xC6, 0xC6, 0x7C, 0x00},
    {0xC6, 0xC6, 0xC6, 0xC6, 0xC6, 0x6C, 0x38, 0x00},
    {0xC6, 0xC6, 0xC6, 0xD6, 0xFE, 0xEE, 0xC6, 0x00},
    {0xC6, 0xC6, 0x6C, 0x38, 0x6C, 0xC6, 0xC6, 0x00},
    {0xC6, 0xC6, 0x6C, 0x38, 0x18, 0x18, 0x18, 0x00},
    {0xFE, 0x06, 0x0C, 0x18, 0x30, 0x60, 0xFE, 0x00},
    {0x3C, 0x30, 0x30, 0x30, 0x30, 0x30, 0x3C, 0x00},
    {0xC0, 0x60, 0x30, 0x18, 0x0C, 0x06, 0x00, 0x00},
    {0x3C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x3C, 0x00},
    {0x18, 0x3C, 0x66, 0x00, 0x00, 0x00, 0x00, 0x00},
    {0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF},
    {0x30, 0x18, 0x0C, 0x00, 0x00, 0x00, 0x00, 0x00},
    {0x00, 0x00, 0x7C, 0x06, 0x7E, 0xC6, 0x7E, 0x00},
    {0xC0, 0xC0, 0xFC, 0xC6, 0xC6, 0xC6, 0xFC, 0x00},
    {0x00, 0x00, 0x7C, 0xC6, 0xC0, 0xC6, 0x7C, 0x00},
    {0x06, 0x06, 0x7E, 0xC6, 0xC6, 0xC6, 0x7E, 0x00},
    {0x00, 0x00, 0x7C, 0xC6, 0xFE, 0xC0, 0x7C, 0x00},
    {0x1C, 0x30, 0x30, 0xFC, 0x30, 0x30, 0x30, 0x00},
    {0x00, 0x00, 0x7E, 0xC6, 0xC6, 0x7E, 0x06, 0x7C},
    {0xC0, 0xC0, 0xFC, 0xC6, 0xC6, 0xC6, 0xC6, 0x00},
    {0x18, 0x00, 0x38, 0x18, 0x18, 0x18, 0x3C, 0x00},
    {0x06, 0x00, 0x06, 0x06, 0x06, 0xC6, 0xC6, 0x7C},
    {0xC0, 0xC0, 0xCC, 0xD8, 0xF0, 0xD8, 0xCC, 0x00},
    {0x38, 0x18, 0x18, 0x18, 0x18, 0x18, 0x3C, 0x00},
    {0x00, 0x00, 0xCC, 0xFE, 0xD6, 0xC6, 0xC6, 0x00},
    {0x00, 0x00, 0xFC, 0xC6, 0xC6, 0xC6, 0xC6, 0x00},
    {0x00, 0x00, 0x7C, 0xC6, 0xC6, 0xC6, 0x7C, 0x00},
    {0x00, 0x00, 0xFC, 0xC6, 0xC6, 0xFC, 0xC0, 0xC0},
    {0x00, 0x00, 0x7E, 0xC6, 0xC6, 0x7E, 0x06, 0x06},
    {0x00, 0x00, 0xDC, 0xE6, 0xC0, 0xC0, 0xC0, 0x00},
    {0x00, 0x00, 0x7E, 0xC0, 0x7C, 0x06, 0xFC, 0x00},
    {0x30, 0x30, 0xFC, 0x30, 0x30, 0x30, 0x1C, 0x00},
    {0x00, 0x00, 0xC6, 0xC6, 0xC6, 0xC6, 0x7E, 0x00},
    {0x00, 0x00, 0xC6, 0xC6, 0xC6, 0x6C, 0x38, 0x00},
    {0x00, 0x00, 0xC6, 0xC6, 0xD6, 0xFE, 0x6C, 0x00},
    {0x00, 0x00, 0xC6, 0x6C, 0x38, 0x6C, 0xC6, 0x00},
    {0x00, 0x00, 0xC6, 0xC6, 0xC6, 0x7E, 0x06, 0x7C},
    {0x00, 0x00, 0xFE, 0x0C, 0x18, 0x30, 0xFE, 0x00},
    {0x0E, 0x18, 0x18, 0x70, 0x18, 0x18, 0x0E, 0x00},
    {0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x00},
    {0x70, 0x18, 0x18, 0x0E, 0x18, 0x18, 0x70, 0x00},
    {0x76, 0xDC, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00},
};

static const uint8_t *rg_ui_glyph(uint16_t unit) {
    uint16_t code = (unit >= 32 && unit <= 126) ? unit : (uint16_t) '?';
    return RG_UI_GLYPHS[code - 32];
}

static int32_t rg_ui_font_height(void) {
    return RG_UI_FONT_CELL;
}

static int32_t rg_ui_text_width(const char *s) {
    uint16_t *units;
    size_t n = 0;
    size_t i;
    int32_t max = 0;
    int32_t cur = 0;
    if (s == NULL || s[0] == '\0') {
        return 0;
    }
    units = rg_utf16_units(s, &n);
    for (i = 0; i < n; i++) {
        if (units[i] == 10) {
            if (cur > max) {
                max = cur;
            }
            cur = 0;
        } else {
            cur++;
        }
    }
    if (cur > max) {
        max = cur;
    }
    free(units);
    return max * RG_UI_FONT_CELL;
}

static void rg_ui_text(RGWin *win, int32_t x, int32_t y, const char *s, int64_t color) {
    uint16_t *units;
    size_t n = 0;
    size_t i;
    int32_t cx = x;
    int32_t cy = y;
    uint32_t p;
    rg_ui_ensure_fb(win);
    if (s == NULL || s[0] == '\0') {
        return;
    }
    units = rg_utf16_units(s, &n);
    p = rg_ui_pack(color);
    for (i = 0; i < n; i++) {
        const uint8_t *glyph;
        int32_t row;
        if (units[i] == 10) {
            cx = x;
            cy += RG_UI_FONT_CELL + RG_UI_FONT_SCALE;
            continue;
        }
        glyph = rg_ui_glyph(units[i]);
        for (row = 0; row < 8; row++) {
            uint8_t bits = glyph[row];
            int32_t col;
            for (col = 0; col < 8; col++) {
                if ((bits & 0x80) != 0) {
                    int32_t dy;
                    int32_t dx;
                    for (dy = 0; dy < RG_UI_FONT_SCALE; dy++) {
                        for (dx = 0; dx < RG_UI_FONT_SCALE; dx++) {
                            rg_ui_plot(win, cx + col * RG_UI_FONT_SCALE + dx,
                                    cy + row * RG_UI_FONT_SCALE + dy, p);
                        }
                    }
                }
                bits = (uint8_t) (bits << 1);
            }
        }
        cx += RG_UI_FONT_CELL;
    }
    free(units);
}

static void rg_ui_feed_key(RGWin *win, int32_t code, const char *text) {
    if (win == NULL) {
        return;
    }
    win->key_code = code;
    free(win->key_text);
    win->key_text = rg_strdup(text == NULL ? "" : text);
    win->keyp = 1;
    win->needs_frame = 1;
}

static RGWin *rg_ui_from_hwnd(void *hwnd) {
    RGWin *win;
    if (hwnd == NULL) {
        return NULL;
    }
    for (win = g_wins; win != NULL; win = win->next) {
        if (win->hwnd == hwnd) {
            return win;
        }
    }
    return NULL;
}

static void rg_ui_destroy_hwnd(RGWin *win) {
    if (win == NULL) {
        return;
    }
    if (win->hwnd != NULL) {
        rg_cocoa_destroy(win->hwnd);
        win->hwnd = NULL;
    }
}

static void rg_ui_create_hwnd(RGWin *win) {
    if (win == NULL || win->hwnd != NULL || !rg_ui_backend_allows_native()) {
        return;
    }
    win->hwnd = rg_cocoa_open(win->id, win->title != NULL ? win->title : "RoseGold", win->w, win->h,
            win->mapped);
}

static int32_t rg_ui_any_hwnd(void) {
    RGWin *win;
    for (win = g_wins; win != NULL; win = win->next) {
        if (win->alive && win->hwnd != NULL) {
            return 1;
        }
    }
    return 0;
}

static void rg_ui_present(RGWin *win) {
    if (win == NULL || win->hwnd == NULL) {
        return;
    }
    rg_ui_ensure_fb(win);
    rg_cocoa_present(win->hwnd, win->fb, win->fb_w, win->fb_h);
}

static void rg_ui_apply_cocoa(RgCocoaEvent *event) {
    RGWin *win;
    if (event == NULL) {
        return;
    }
    win = rg_ui_find(event->id);
    if (event->kind == RG_COCOA_CLOSE) {
        if (win != NULL) {
            win->alive = 0;
            win->hwnd = NULL;
        }
        return;
    }
    if (win == NULL) {
        return;
    }
    if (event->kind == RG_COCOA_RESIZE) {
        if (event->a > 0 && event->b > 0 && event->a <= RG_UI_MAX && event->b <= RG_UI_MAX) {
            win->w = event->a;
            win->h = event->b;
            rg_ui_ensure_fb(win);
        }
    } else if (event->kind == RG_COCOA_MOUSE) {
        win->mx = event->x;
        win->my = event->y;
        if (event->a == RG_COCOA_LEFT_DOWN) {
            win->down = 1;
        } else if (event->a == RG_COCOA_LEFT_UP) {
            win->down = 0;
            win->click = 1;
            win->needs_frame = 1;
        } else if (event->a == RG_COCOA_RIGHT_UP) {
            win->rclick = 1;
            win->needs_frame = 1;
        }
    } else if (event->kind == RG_COCOA_WHEEL) {
        int32_t px;
        win->mx = event->x;
        win->my = event->y;
        win->wheel_acc += event->a;
        px = win->wheel_acc * 48 / 120;
        if (px != 0) {
            win->wheel_acc -= px * 120 / 48;
            if (!win->scrollp) {
                win->sdx = 0;
                win->sdy = 0;
            }
            win->sdy += px;
            win->scrollp = 1;
        }
    } else if (event->kind == RG_COCOA_KEY) {
        rg_ui_feed_key(win, event->code, event->text);
    }
}

static void rg_ui_pump(void) {
    RgCocoaEvent events[64];
    int32_t n;
    int32_t i;
    n = rg_cocoa_pump(events, 64);
    for (i = 0; i < n; i++) {
        rg_ui_apply_cocoa(&events[i]);
    }
}

static void rg_ui_show_hwnd(RGWin *win, int32_t visible) {
    if (win == NULL) {
        return;
    }
    if (visible && win->hwnd == NULL) {
        rg_ui_create_hwnd(win);
        return;
    }
    if (win->hwnd == NULL) {
        return;
    }
    rg_cocoa_show(win->hwnd, visible);
}

static void rg_ui_set_title_hwnd(RGWin *win) {
    if (win == NULL || win->hwnd == NULL) {
        return;
    }
    rg_cocoa_set_title(win->hwnd, win->title != NULL ? win->title : "RoseGold");
}

static void rg_ui_resize_hwnd(RGWin *win) {
    if (win == NULL || win->hwnd == NULL) {
        return;
    }
    rg_cocoa_set_client_size(win->hwnd, win->w, win->h);
}

static void rg_ui_cursor_hwnd(RGWin *win) {
    if (win == NULL || win->hwnd == NULL) {
        return;
    }
    rg_cocoa_set_cursor(win->hwnd, win->cursor);
}

static void rg_ui_clipboard_set_os(const char *s) {
    rg_cocoa_clipboard_set(s);
}

#elif RG_MOBILE

#include "host_ui_mobile.inc"

#else

#include <dlfcn.h>

typedef void *RGDisplay;
typedef unsigned long RGXWindow;
typedef unsigned long RGAtom;

static void *g_x11;
static RGDisplay g_display;
static int32_t g_screen;
static RGXWindow g_root;
static RGAtom g_wm_delete;
static int32_t g_x11_ready;

static void *rg_x11_sym(const char *name) {
    return g_x11 == NULL ? NULL : dlsym(g_x11, name);
}

static int32_t rg_ui_x11_connect(void) {
    const char *display_name;
    RGDisplay (*open_display)(const char *);
    int32_t (*default_screen)(RGDisplay);
    RGXWindow (*root_window)(RGDisplay, int32_t);
    RGAtom (*intern)(RGDisplay, const char *, int32_t);
    int32_t (*set_error)(void *);
    if (g_x11_ready) {
        return g_display != NULL;
    }
    g_x11_ready = 1;
    display_name = getenv("DISPLAY");
    if (display_name == NULL || display_name[0] == '\0' || rg_ui_forced_headless()) {
        return 0;
    }
    g_x11 = dlopen("libX11.so.6", RTLD_LAZY);
    if (g_x11 == NULL) {
        g_x11 = dlopen("libX11.so", RTLD_LAZY);
    }
    if (g_x11 == NULL) {
        return 0;
    }
    set_error = (int32_t (*)(void *)) rg_x11_sym("XSetErrorHandler");
    if (set_error != NULL) {
        set_error(NULL);
    }
    open_display = (RGDisplay (*)(const char *)) rg_x11_sym("XOpenDisplay");
    default_screen = (int32_t (*)(RGDisplay)) rg_x11_sym("XDefaultScreen");
    root_window = (RGXWindow (*)(RGDisplay, int32_t)) rg_x11_sym("XRootWindow");
    intern = (RGAtom (*)(RGDisplay, const char *, int32_t)) rg_x11_sym("XInternAtom");
    if (open_display == NULL || default_screen == NULL || root_window == NULL || intern == NULL) {
        return 0;
    }
    g_display = open_display(NULL);
    if (g_display == NULL) {
        return 0;
    }
    g_screen = default_screen(g_display);
    g_root = root_window(g_display, g_screen);
    g_wm_delete = intern(g_display, "WM_DELETE_WINDOW", 0);
    return 1;
}

static RGWin *rg_ui_from_xwin(RGXWindow hwnd) {
    RGWin *win;
    for (win = g_wins; win != NULL; win = win->next) {
        if (win->hwnd == hwnd) {
            return win;
        }
    }
    return NULL;
}

#define RG_UI_FONT_SCALE 2
#define RG_UI_FONT_CELL 16

static const uint8_t RG_UI_GLYPHS[95][8] = {
    {0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00},
    {0x18, 0x18, 0x18, 0x18, 0x18, 0x00, 0x18, 0x00},
    {0x6C, 0x6C, 0x6C, 0x00, 0x00, 0x00, 0x00, 0x00},
    {0x6C, 0x6C, 0xFE, 0x6C, 0xFE, 0x6C, 0x6C, 0x00},
    {0x18, 0x7E, 0xC0, 0x7C, 0x06, 0xFC, 0x18, 0x00},
    {0xC6, 0xCC, 0x18, 0x30, 0x66, 0xC6, 0x00, 0x00},
    {0x38, 0x6C, 0x38, 0x76, 0xDC, 0xCC, 0x76, 0x00},
    {0x18, 0x18, 0x30, 0x00, 0x00, 0x00, 0x00, 0x00},
    {0x0C, 0x18, 0x30, 0x30, 0x30, 0x18, 0x0C, 0x00},
    {0x30, 0x18, 0x0C, 0x0C, 0x0C, 0x18, 0x30, 0x00},
    {0x00, 0x66, 0x3C, 0xFF, 0x3C, 0x66, 0x00, 0x00},
    {0x00, 0x18, 0x18, 0x7E, 0x18, 0x18, 0x00, 0x00},
    {0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x18, 0x30},
    {0x00, 0x00, 0x00, 0x7E, 0x00, 0x00, 0x00, 0x00},
    {0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x18, 0x00},
    {0x06, 0x0C, 0x18, 0x30, 0x60, 0xC0, 0x00, 0x00},
    {0x7C, 0xC6, 0xCE, 0xD6, 0xE6, 0xC6, 0x7C, 0x00},
    {0x18, 0x38, 0x18, 0x18, 0x18, 0x18, 0x7E, 0x00},
    {0x7C, 0xC6, 0x06, 0x1C, 0x70, 0xC0, 0xFE, 0x00},
    {0x7C, 0xC6, 0x06, 0x3C, 0x06, 0xC6, 0x7C, 0x00},
    {0x1C, 0x3C, 0x6C, 0xCC, 0xFE, 0x0C, 0x0C, 0x00},
    {0xFE, 0xC0, 0xFC, 0x06, 0x06, 0xC6, 0x7C, 0x00},
    {0x3C, 0x60, 0xC0, 0xFC, 0xC6, 0xC6, 0x7C, 0x00},
    {0xFE, 0xC6, 0x0C, 0x18, 0x30, 0x30, 0x30, 0x00},
    {0x7C, 0xC6, 0xC6, 0x7C, 0xC6, 0xC6, 0x7C, 0x00},
    {0x7C, 0xC6, 0xC6, 0x7E, 0x06, 0x0C, 0x78, 0x00},
    {0x00, 0x18, 0x18, 0x00, 0x00, 0x18, 0x18, 0x00},
    {0x00, 0x18, 0x18, 0x00, 0x00, 0x18, 0x18, 0x30},
    {0x0C, 0x18, 0x30, 0x60, 0x30, 0x18, 0x0C, 0x00},
    {0x00, 0x00, 0x7E, 0x00, 0x7E, 0x00, 0x00, 0x00},
    {0x60, 0x30, 0x18, 0x0C, 0x18, 0x30, 0x60, 0x00},
    {0x7C, 0xC6, 0x06, 0x1C, 0x18, 0x00, 0x18, 0x00},
    {0x7C, 0xC6, 0xDE, 0xDE, 0xDE, 0xC0, 0x7C, 0x00},
    {0x38, 0x6C, 0xC6, 0xC6, 0xFE, 0xC6, 0xC6, 0x00},
    {0xFC, 0xC6, 0xC6, 0xFC, 0xC6, 0xC6, 0xFC, 0x00},
    {0x7C, 0xC6, 0xC0, 0xC0, 0xC0, 0xC6, 0x7C, 0x00},
    {0xF8, 0xCC, 0xC6, 0xC6, 0xC6, 0xCC, 0xF8, 0x00},
    {0xFE, 0xC0, 0xC0, 0xFC, 0xC0, 0xC0, 0xFE, 0x00},
    {0xFE, 0xC0, 0xC0, 0xFC, 0xC0, 0xC0, 0xC0, 0x00},
    {0x7C, 0xC6, 0xC0, 0xCE, 0xC6, 0xC6, 0x7C, 0x00},
    {0xC6, 0xC6, 0xC6, 0xFE, 0xC6, 0xC6, 0xC6, 0x00},
    {0x7E, 0x18, 0x18, 0x18, 0x18, 0x18, 0x7E, 0x00},
    {0x06, 0x06, 0x06, 0x06, 0xC6, 0xC6, 0x7C, 0x00},
    {0xC6, 0xCC, 0xD8, 0xF0, 0xD8, 0xCC, 0xC6, 0x00},
    {0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xFE, 0x00},
    {0xC6, 0xEE, 0xFE, 0xD6, 0xC6, 0xC6, 0xC6, 0x00},
    {0xC6, 0xE6, 0xF6, 0xDE, 0xCE, 0xC6, 0xC6, 0x00},
    {0x7C, 0xC6, 0xC6, 0xC6, 0xC6, 0xC6, 0x7C, 0x00},
    {0xFC, 0xC6, 0xC6, 0xFC, 0xC0, 0xC0, 0xC0, 0x00},
    {0x7C, 0xC6, 0xC6, 0xC6, 0xD6, 0xCC, 0x76, 0x00},
    {0xFC, 0xC6, 0xC6, 0xFC, 0xD8, 0xCC, 0xC6, 0x00},
    {0x7C, 0xC6, 0xC0, 0x7C, 0x06, 0xC6, 0x7C, 0x00},
    {0x7E, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x00},
    {0xC6, 0xC6, 0xC6, 0xC6, 0xC6, 0xC6, 0x7C, 0x00},
    {0xC6, 0xC6, 0xC6, 0xC6, 0xC6, 0x6C, 0x38, 0x00},
    {0xC6, 0xC6, 0xC6, 0xD6, 0xFE, 0xEE, 0xC6, 0x00},
    {0xC6, 0xC6, 0x6C, 0x38, 0x6C, 0xC6, 0xC6, 0x00},
    {0xC6, 0xC6, 0x6C, 0x38, 0x18, 0x18, 0x18, 0x00},
    {0xFE, 0x06, 0x0C, 0x18, 0x30, 0x60, 0xFE, 0x00},
    {0x3C, 0x30, 0x30, 0x30, 0x30, 0x30, 0x3C, 0x00},
    {0xC0, 0x60, 0x30, 0x18, 0x0C, 0x06, 0x00, 0x00},
    {0x3C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x3C, 0x00},
    {0x18, 0x3C, 0x66, 0x00, 0x00, 0x00, 0x00, 0x00},
    {0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF},
    {0x30, 0x18, 0x0C, 0x00, 0x00, 0x00, 0x00, 0x00},
    {0x00, 0x00, 0x7C, 0x06, 0x7E, 0xC6, 0x7E, 0x00},
    {0xC0, 0xC0, 0xFC, 0xC6, 0xC6, 0xC6, 0xFC, 0x00},
    {0x00, 0x00, 0x7C, 0xC6, 0xC0, 0xC6, 0x7C, 0x00},
    {0x06, 0x06, 0x7E, 0xC6, 0xC6, 0xC6, 0x7E, 0x00},
    {0x00, 0x00, 0x7C, 0xC6, 0xFE, 0xC0, 0x7C, 0x00},
    {0x1C, 0x30, 0x30, 0xFC, 0x30, 0x30, 0x30, 0x00},
    {0x00, 0x00, 0x7E, 0xC6, 0xC6, 0x7E, 0x06, 0x7C},
    {0xC0, 0xC0, 0xFC, 0xC6, 0xC6, 0xC6, 0xC6, 0x00},
    {0x18, 0x00, 0x38, 0x18, 0x18, 0x18, 0x3C, 0x00},
    {0x06, 0x00, 0x06, 0x06, 0x06, 0xC6, 0xC6, 0x7C},
    {0xC0, 0xC0, 0xCC, 0xD8, 0xF0, 0xD8, 0xCC, 0x00},
    {0x38, 0x18, 0x18, 0x18, 0x18, 0x18, 0x3C, 0x00},
    {0x00, 0x00, 0xCC, 0xFE, 0xD6, 0xC6, 0xC6, 0x00},
    {0x00, 0x00, 0xFC, 0xC6, 0xC6, 0xC6, 0xC6, 0x00},
    {0x00, 0x00, 0x7C, 0xC6, 0xC6, 0xC6, 0x7C, 0x00},
    {0x00, 0x00, 0xFC, 0xC6, 0xC6, 0xFC, 0xC0, 0xC0},
    {0x00, 0x00, 0x7E, 0xC6, 0xC6, 0x7E, 0x06, 0x06},
    {0x00, 0x00, 0xDC, 0xE6, 0xC0, 0xC0, 0xC0, 0x00},
    {0x00, 0x00, 0x7E, 0xC0, 0x7C, 0x06, 0xFC, 0x00},
    {0x30, 0x30, 0xFC, 0x30, 0x30, 0x30, 0x1C, 0x00},
    {0x00, 0x00, 0xC6, 0xC6, 0xC6, 0xC6, 0x7E, 0x00},
    {0x00, 0x00, 0xC6, 0xC6, 0xC6, 0x6C, 0x38, 0x00},
    {0x00, 0x00, 0xC6, 0xC6, 0xD6, 0xFE, 0x6C, 0x00},
    {0x00, 0x00, 0xC6, 0x6C, 0x38, 0x6C, 0xC6, 0x00},
    {0x00, 0x00, 0xC6, 0xC6, 0xC6, 0x7E, 0x06, 0x7C},
    {0x00, 0x00, 0xFE, 0x0C, 0x18, 0x30, 0xFE, 0x00},
    {0x0E, 0x18, 0x18, 0x70, 0x18, 0x18, 0x0E, 0x00},
    {0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x00},
    {0x70, 0x18, 0x18, 0x0E, 0x18, 0x18, 0x70, 0x00},
    {0x76, 0xDC, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00},
};

static const uint8_t *rg_ui_glyph(uint16_t unit) {
    uint16_t code = (unit >= 32 && unit <= 126) ? unit : (uint16_t) '?';
    return RG_UI_GLYPHS[code - 32];
}

static int32_t rg_ui_font_height(void) {
    return RG_UI_FONT_CELL;
}

static int32_t rg_ui_text_width(const char *s) {
    uint16_t *units;
    size_t n = 0;
    size_t i;
    int32_t max = 0;
    int32_t cur = 0;
    if (s == NULL || s[0] == '\0') {
        return 0;
    }
    units = rg_utf16_units(s, &n);
    for (i = 0; i < n; i++) {
        if (units[i] == 10) {
            if (cur > max) {
                max = cur;
            }
            cur = 0;
        } else {
            cur++;
        }
    }
    if (cur > max) {
        max = cur;
    }
    free(units);
    return max * RG_UI_FONT_CELL;
}

static void rg_ui_text(RGWin *win, int32_t x, int32_t y, const char *s, int64_t color) {
    uint16_t *units;
    size_t n = 0;
    size_t i;
    int32_t cx = x;
    int32_t cy = y;
    uint32_t p;
    rg_ui_ensure_fb(win);
    if (s == NULL || s[0] == '\0') {
        return;
    }
    units = rg_utf16_units(s, &n);
    p = rg_ui_pack(color);
    for (i = 0; i < n; i++) {
        const uint8_t *glyph;
        int32_t row;
        if (units[i] == 10) {
            cx = x;
            cy += RG_UI_FONT_CELL + RG_UI_FONT_SCALE;
            continue;
        }
        glyph = rg_ui_glyph(units[i]);
        for (row = 0; row < 8; row++) {
            uint8_t bits = glyph[row];
            int32_t col;
            for (col = 0; col < 8; col++) {
                if ((bits & 0x80) != 0) {
                    int32_t dy;
                    int32_t dx;
                    for (dy = 0; dy < RG_UI_FONT_SCALE; dy++) {
                        for (dx = 0; dx < RG_UI_FONT_SCALE; dx++) {
                            rg_ui_plot(win, cx + col * RG_UI_FONT_SCALE + dx,
                                    cy + row * RG_UI_FONT_SCALE + dy, p);
                        }
                    }
                }
                bits = (uint8_t) (bits << 1);
            }
        }
        cx += RG_UI_FONT_CELL;
    }
    free(units);
}

static void rg_ui_feed_key(RGWin *win, int32_t code, const char *text) {
    if (win == NULL) {
        return;
    }
    win->key_code = code;
    free(win->key_text);
    win->key_text = rg_strdup(text == NULL ? "" : text);
    win->keyp = 1;
    win->needs_frame = 1;
}

static void rg_ui_destroy_hwnd(RGWin *win) {
    int32_t (*destroy)(RGDisplay, RGXWindow);
    int32_t (*flush)(RGDisplay);
    if (win == NULL || win->hwnd == 0 || g_display == NULL) {
        if (win != NULL) {
            win->hwnd = 0;
        }
        return;
    }
    destroy = (int32_t (*)(RGDisplay, RGXWindow)) rg_x11_sym("XDestroyWindow");
    flush = (int32_t (*)(RGDisplay)) rg_x11_sym("XFlush");
    if (destroy != NULL) {
        destroy(g_display, win->hwnd);
    }
    if (flush != NULL) {
        flush(g_display);
    }
    win->hwnd = 0;
}

static void rg_ui_create_hwnd(RGWin *win) {
    unsigned long (*black)(RGDisplay, int32_t);
    unsigned long (*white)(RGDisplay, int32_t);
    RGXWindow (*create)(RGDisplay, RGXWindow, int32_t, int32_t, uint32_t, uint32_t, uint32_t, unsigned long, unsigned long);
    int32_t (*select)(RGDisplay, RGXWindow, long);
    int32_t (*protocols)(RGDisplay, RGXWindow, RGAtom *, int32_t);
    int32_t (*store)(RGDisplay, RGXWindow, const char *);
    int32_t (*map)(RGDisplay, RGXWindow);
    int32_t (*flush)(RGDisplay);
    RGAtom atom;
    if (win == NULL || win->hwnd != 0 || !rg_ui_backend_allows_native()) {
        return;
    }
    if (!rg_ui_x11_connect()) {
        return;
    }
    black = (unsigned long (*)(RGDisplay, int32_t)) rg_x11_sym("XBlackPixel");
    white = (unsigned long (*)(RGDisplay, int32_t)) rg_x11_sym("XWhitePixel");
    create = (RGXWindow (*)(RGDisplay, RGXWindow, int32_t, int32_t, uint32_t, uint32_t, uint32_t, unsigned long, unsigned long)) rg_x11_sym("XCreateSimpleWindow");
    select = (int32_t (*)(RGDisplay, RGXWindow, long)) rg_x11_sym("XSelectInput");
    protocols = (int32_t (*)(RGDisplay, RGXWindow, RGAtom *, int32_t)) rg_x11_sym("XSetWMProtocols");
    store = (int32_t (*)(RGDisplay, RGXWindow, const char *)) rg_x11_sym("XStoreName");
    map = (int32_t (*)(RGDisplay, RGXWindow)) rg_x11_sym("XMapRaised");
    flush = (int32_t (*)(RGDisplay)) rg_x11_sym("XFlush");
    if (create == NULL || black == NULL || white == NULL) {
        return;
    }
    win->hwnd = create(g_display, g_root, 0, 0, (uint32_t) win->w, (uint32_t) win->h, 1,
            black(g_display, g_screen), white(g_display, g_screen));
    if (win->hwnd == 0) {
        return;
    }
    if (select != NULL) {
        select(g_display, win->hwnd, (1L << 0) | (1L << 2) | (1L << 3) | (1L << 6) | (1L << 15) | (1L << 17));
    }
    if (protocols != NULL) {
        atom = g_wm_delete;
        protocols(g_display, win->hwnd, &atom, 1);
    }
    if (store != NULL) {
        store(g_display, win->hwnd, win->title != NULL ? win->title : "RoseGold");
    }
    if (win->mapped && map != NULL) {
        map(g_display, win->hwnd);
    }
    if (flush != NULL) {
        flush(g_display);
    }
}

static int32_t rg_ui_any_hwnd(void) {
    RGWin *win;
    for (win = g_wins; win != NULL; win = win->next) {
        if (win->alive && win->hwnd != 0) {
            return 1;
        }
    }
    return 0;
}

static void rg_ui_present(RGWin *win) {
    void *(*default_visual)(RGDisplay, int32_t);
    int32_t (*default_depth)(RGDisplay, int32_t);
    void *(*create_image)(RGDisplay, void *, uint32_t, int32_t, int32_t, char *, uint32_t, uint32_t, int32_t, int32_t);
    void *(*default_gc)(RGDisplay, int32_t);
    int32_t (*put)(RGDisplay, RGXWindow, void *, void *, int32_t, int32_t, int32_t, int32_t, uint32_t, uint32_t);
    int32_t (*destroy_image)(void *);
    int32_t (*flush)(RGDisplay);
    void *image;
    char **data_slot;
    if (win == NULL || win->hwnd == 0 || g_display == NULL) {
        return;
    }
    rg_ui_ensure_fb(win);
    default_visual = (void *(*)(RGDisplay, int32_t)) rg_x11_sym("XDefaultVisual");
    default_depth = (int32_t (*)(RGDisplay, int32_t)) rg_x11_sym("XDefaultDepth");
    create_image = (void *(*)(RGDisplay, void *, uint32_t, int32_t, int32_t, char *, uint32_t, uint32_t, int32_t, int32_t)) rg_x11_sym("XCreateImage");
    default_gc = (void *(*)(RGDisplay, int32_t)) rg_x11_sym("XDefaultGC");
    put = (int32_t (*)(RGDisplay, RGXWindow, void *, void *, int32_t, int32_t, int32_t, int32_t, uint32_t, uint32_t)) rg_x11_sym("XPutImage");
    destroy_image = (int32_t (*)(void *)) rg_x11_sym("XDestroyImage");
    flush = (int32_t (*)(RGDisplay)) rg_x11_sym("XFlush");
    if (create_image == NULL || put == NULL || destroy_image == NULL || default_visual == NULL || default_depth == NULL || default_gc == NULL) {
        return;
    }
    image = create_image(g_display, default_visual(g_display, g_screen), (uint32_t) default_depth(g_display, g_screen),
            2, 0, NULL, (uint32_t) win->fb_w, (uint32_t) win->fb_h, 32, 0);
    if (image == NULL) {
        return;
    }
    data_slot = (char **) ((char *) image + 16);
    *data_slot = (char *) win->fb;
    put(g_display, win->hwnd, default_gc(g_display, g_screen), image, 0, 0, 0, 0, (uint32_t) win->fb_w, (uint32_t) win->fb_h);
    *data_slot = NULL;
    destroy_image(image);
    if (flush != NULL) {
        flush(g_display);
    }
}

static void rg_ui_pump(void) {
    typedef union {
        int32_t type;
        long pad[24];
    } RGXEvent;
    int32_t (*pending)(RGDisplay);
    int32_t (*next)(RGDisplay, RGXEvent *);
    int32_t (*lookup)(RGXEvent *, char *, int32_t, unsigned long *, void *);
    RGXEvent event;
    RGWin *win;
    if (g_display == NULL) {
        return;
    }
    pending = (int32_t (*)(RGDisplay)) rg_x11_sym("XPending");
    next = (int32_t (*)(RGDisplay, RGXEvent *)) rg_x11_sym("XNextEvent");
    lookup = (int32_t (*)(RGXEvent *, char *, int32_t, unsigned long *, void *)) rg_x11_sym("XLookupString");
    if (pending == NULL || next == NULL) {
        return;
    }
    while (pending(g_display) > 0) {
        unsigned long window;
        int32_t x;
        int32_t y;
        next(g_display, &event);
        window = event.type == 22 ? ((unsigned long *) &event)[5] : ((unsigned long *) &event)[4];
        win = rg_ui_from_xwin(window);
        if (event.type == 33) {
            long *data = (long *) ((char *) &event + 56);
            if (win != NULL && (RGAtom) data[0] == g_wm_delete) {
                win->alive = 0;
                rg_ui_destroy_hwnd(win);
            }
            continue;
        }
        if (win == NULL) {
            continue;
        }
        if (event.type == 22) {
            int32_t *wh = (int32_t *) ((char *) &event + 56);
            if (wh[0] > 0 && wh[1] > 0 && wh[0] <= RG_UI_MAX && wh[1] <= RG_UI_MAX) {
                win->w = wh[0];
                win->h = wh[1];
                rg_ui_ensure_fb(win);
            }
        } else if (event.type == 6) {
            int32_t *xy = (int32_t *) ((char *) &event + 64);
            win->mx = xy[0];
            win->my = xy[1];
        } else if (event.type == 4 || event.type == 5) {
            int32_t *xy = (int32_t *) ((char *) &event + 64);
            uint32_t *state_button = (uint32_t *) ((char *) &event + 80);
            x = xy[0];
            y = xy[1];
            win->mx = x;
            win->my = y;
            if (state_button[1] == 4 || state_button[1] == 5) {
                if (event.type == 4) {
                    int32_t delta = state_button[1] == 4 ? 120 : -120;
                    int32_t px;
                    win->wheel_acc += delta;
                    px = win->wheel_acc * 48 / 120;
                    if (px != 0) {
                        win->wheel_acc -= px * 120 / 48;
                        if (!win->scrollp) {
                            win->sdx = 0;
                            win->sdy = 0;
                        }
                        win->sdy += px;
                        win->scrollp = 1;
                    }
                }
            } else if (state_button[1] == 1 && event.type == 4) {
                win->down = 1;
            } else if (state_button[1] == 1 && event.type == 5) {
                win->down = 0;
                win->click = 1;
                win->needs_frame = 1;
            } else if (state_button[1] == 3 && event.type == 5) {
                win->rclick = 1;
                win->needs_frame = 1;
            }
        } else if (event.type == 2 && lookup != NULL) {
            char buf[32];
            unsigned long keysym = 0;
            int32_t n = lookup(&event, buf, (int32_t) sizeof(buf) - 1, &keysym, NULL);
            uint32_t state = ((uint32_t *) ((char *) &event + 80))[0];
            int32_t shift = (state & 1) != 0;
            int32_t ctrl = (state & 4) != 0;
            const char *mod = shift && ctrl ? "ctrl+shift" : shift ? "shift" : ctrl ? "ctrl" : "";
            if (keysym == 0xff09) {
                rg_ui_feed_key(win, 9, shift ? "shift" : "");
            } else if (keysym == 0xff08) {
                rg_ui_feed_key(win, 8, "");
            } else if (keysym == 0xff0d) {
                rg_ui_feed_key(win, 13, "");
            } else if (keysym == 0xff1b) {
                rg_ui_feed_key(win, 27, mod);
            } else if (keysym == 0xff50) {
                rg_ui_feed_key(win, 36, mod);
            } else if (keysym == 0xff51) {
                rg_ui_feed_key(win, 37, mod);
            } else if (keysym == 0xff52) {
                rg_ui_feed_key(win, 38, mod);
            } else if (keysym == 0xff53) {
                rg_ui_feed_key(win, 39, mod);
            } else if (keysym == 0xff54) {
                rg_ui_feed_key(win, 40, mod);
            } else if (keysym == 0xff55) {
                rg_ui_feed_key(win, 33, mod);
            } else if (keysym == 0xff56) {
                rg_ui_feed_key(win, 34, mod);
            } else if (keysym == 0xff57) {
                rg_ui_feed_key(win, 35, mod);
            } else if (keysym == 0xffff) {
                rg_ui_feed_key(win, 46, mod);
            } else if (ctrl && ((keysym >= 'a' && keysym <= 'z') || (keysym >= 'A' && keysym <= 'Z'))) {
                int32_t letter = (int32_t) keysym;
                if (letter >= 'a' && letter <= 'z') {
                    letter = letter - 'a' + 'A';
                }
                rg_ui_feed_key(win, letter, shift ? "ctrl+shift" : "ctrl");
            } else if (n > 0) {
                buf[n] = 0;
                rg_ui_feed_key(win, (unsigned char) buf[0], buf);
            }
        }
    }
}

static void rg_ui_show_hwnd(RGWin *win, int32_t visible) {
    int32_t (*map)(RGDisplay, RGXWindow);
    int32_t (*unmap)(RGDisplay, RGXWindow);
    int32_t (*flush)(RGDisplay);
    if (win == NULL) {
        return;
    }
    if (visible && win->hwnd == 0) {
        rg_ui_create_hwnd(win);
        return;
    }
    if (win->hwnd == 0 || g_display == NULL) {
        return;
    }
    map = (int32_t (*)(RGDisplay, RGXWindow)) rg_x11_sym("XMapRaised");
    unmap = (int32_t (*)(RGDisplay, RGXWindow)) rg_x11_sym("XUnmapWindow");
    flush = (int32_t (*)(RGDisplay)) rg_x11_sym("XFlush");
    if (visible && map != NULL) {
        map(g_display, win->hwnd);
    } else if (!visible && unmap != NULL) {
        unmap(g_display, win->hwnd);
    }
    if (flush != NULL) {
        flush(g_display);
    }
}

static void rg_ui_set_title_hwnd(RGWin *win) {
    int32_t (*store)(RGDisplay, RGXWindow, const char *);
    if (win == NULL || win->hwnd == 0 || g_display == NULL) {
        return;
    }
    store = (int32_t (*)(RGDisplay, RGXWindow, const char *)) rg_x11_sym("XStoreName");
    if (store != NULL) {
        store(g_display, win->hwnd, win->title != NULL ? win->title : "RoseGold");
    }
}

static void rg_ui_resize_hwnd(RGWin *win) {
    int32_t (*resize)(RGDisplay, RGXWindow, uint32_t, uint32_t);
    if (win == NULL || win->hwnd == 0 || g_display == NULL) {
        return;
    }
    resize = (int32_t (*)(RGDisplay, RGXWindow, uint32_t, uint32_t)) rg_x11_sym("XResizeWindow");
    if (resize != NULL) {
        resize(g_display, win->hwnd, (uint32_t) win->w, (uint32_t) win->h);
    }
}

static void rg_ui_cursor_hwnd(RGWin *win) {
    unsigned long (*create)(RGDisplay, uint32_t);
    int32_t (*define)(RGDisplay, RGXWindow, unsigned long);
    unsigned long cursor;
    uint32_t shape;
    if (win == NULL || win->hwnd == 0 || g_display == NULL) {
        return;
    }
    shape = win->cursor == 1 ? 60 : win->cursor == 2 ? 152 : 68;
    create = (unsigned long (*)(RGDisplay, uint32_t)) rg_x11_sym("XCreateFontCursor");
    define = (int32_t (*)(RGDisplay, RGXWindow, unsigned long)) rg_x11_sym("XDefineCursor");
    if (create == NULL || define == NULL) {
        return;
    }
    cursor = create(g_display, shape);
    if (cursor != 0) {
        define(g_display, win->hwnd, cursor);
    }
}

static void rg_ui_clipboard_set_os(const char *s) {
    (void) s;
}

#endif

/* Native window backends implement this table. Software drawing stays shared. */
typedef struct RgUiBackend {
    const char *name;
    int32_t (*available)(void);
    int32_t (*supports)(const char *feature);
    void (*create_hwnd)(RGWin *win);
    void (*destroy_hwnd)(RGWin *win);
    void (*present)(RGWin *win);
    void (*pump)(void);
} RgUiBackend;

static int32_t rg_plat_dialog_supported(void);
static int32_t rg_plat_notify_supported(void);
int32_t rg_desk_supports(const char *feature);

static int32_t rg_ui_software_supports(const char *feature) {
    if (feature == NULL) {
        return 0;
    }
    return strcmp(feature, "hidden") == 0 || strcmp(feature, "widgets") == 0
            || strcmp(feature, "canvas") == 0 || strcmp(feature, "images") == 0
            || strcmp(feature, "layout") == 0 || strcmp(feature, "clipboard") == 0
            || strcmp(feature, "events") == 0 || strcmp(feature, "keys") == 0
            || strcmp(feature, "mouse") == 0 || strcmp(feature, "resize") == 0
            || strcmp(feature, "close") == 0 || strcmp(feature, "list") == 0
            || strcmp(feature, "appearance") == 0;
}

static int32_t rg_ui_headless_available(void) {
    return 0;
}

static int32_t rg_ui_headless_supports(const char *feature) {
    if (feature != NULL && strcmp(feature, "file_dialog") == 0) {
        const char *forced = getenv("RG_UI_DIALOG_PATH");
        return forced != NULL && forced[0] != '\0';
    }
    if (feature != NULL && rg_desk_supports(feature)) {
        return 1;
    }
    return rg_ui_software_supports(feature);
}

static void rg_ui_headless_create(RGWin *win) {
    (void) win;
}

static void rg_ui_headless_destroy(RGWin *win) {
    if (win != NULL) {
        win->hwnd = 0;
    }
}

static void rg_ui_headless_present(RGWin *win) {
    (void) win;
}

static void rg_ui_headless_pump(void) {
}

static int32_t rg_ui_native_available(void) {
    if (!rg_ui_backend_allows_native()) {
        return 0;
    }
#if RG_MOBILE
    return 0;
#elif defined(__APPLE__)
    return rg_cocoa_available();
#elif defined(_WIN32)
    return 1;
#else
    {
        const char *display_name = getenv("DISPLAY");
        return display_name != NULL && display_name[0] != '\0';
    }
#endif
}

static int32_t rg_ui_native_supports(const char *feature) {
    if (rg_ui_software_supports(feature)) {
        return 1;
    }
    if (!rg_ui_native_available()) {
        return 0;
    }
    if (feature != NULL && strcmp(feature, "file_dialog") == 0) {
        return rg_plat_dialog_supported();
    }
    if (feature != NULL && strcmp(feature, "notify") == 0) {
        return rg_plat_notify_supported();
    }
    if (feature != NULL && rg_desk_supports(feature)) {
        return 1;
    }
    return feature != NULL
            && (strcmp(feature, "visible") == 0 || strcmp(feature, "windows") == 0
                    || strcmp(feature, "cursor") == 0);
}

static RgUiBackend rg_ui_headless_backend = {
    "none",
    rg_ui_headless_available,
    rg_ui_headless_supports,
    rg_ui_headless_create,
    rg_ui_headless_destroy,
    rg_ui_headless_present,
    rg_ui_headless_pump,
};

static RgUiBackend rg_ui_native_backend = {
#if RG_MOBILE
    "none",
#elif defined(_WIN32)
    "win32",
#elif defined(__APPLE__)
    "cocoa",
#else
    "x11",
#endif
    rg_ui_native_available,
    rg_ui_native_supports,
    rg_ui_create_hwnd,
    rg_ui_destroy_hwnd,
    rg_ui_present,
    rg_ui_pump,
};

static const RgUiBackend *rg_ui_active_backend(void) {
    if (!rg_ui_backend_allows_native()) {
        return &rg_ui_headless_backend;
    }
    return &rg_ui_native_backend;
}

#include "host_img.c"
#include "host_platform.c"
#include "host_desktop.c"

static RGValue g_desk_tray_fn;
static RGValue g_desk_toast_fn;
static RGValue g_desk_menu_fn;
static RGValue g_desk_dock_fn;
static int32_t g_desk_tray_set;
static int32_t g_desk_toast_set;
static int32_t g_desk_menu_set;
static int32_t g_desk_dock_set;

static void rg_desk_throw(const char *message) {
    RGValue err;
    memset(&err, 0, sizeof(err));
    rg_set_string(&err, message);
    rg_throw(&err);
}

static void rg_desk_call_handler(RGValue *handler, const char *text) {
    RGValue out;
    RGValue *base;
    if (handler == NULL || handler->kind != RG_FN) {
        return;
    }
    base = (RGValue *) calloc(2, sizeof(RGValue));
    if (base == NULL) {
        rg_die("out of memory");
    }
    memset(&out, 0, sizeof(out));
    rg_copy(&base[0], handler);
    rg_set_string(&base[1], text == NULL ? "" : text);
    rg_call_val(&out, base, 2);
    rg_drop(&base[0]);
    rg_drop(&base[1]);
    rg_drop(&out);
    free(base);
}

static void rg_desk_deliver(void) {
    char kind[32];
    char text[256];
    rg_desk_pump();
    while (rg_desk_take_event(kind, (int32_t) sizeof(kind), text, (int32_t) sizeof(text))) {
        if (strcmp(kind, "tray") == 0 && g_desk_tray_set) {
            rg_desk_call_handler(&g_desk_tray_fn, text);
        } else if (strcmp(kind, "toast") == 0 && g_desk_toast_set) {
            rg_desk_call_handler(&g_desk_toast_fn, text);
        } else if (strcmp(kind, "menu") == 0 && g_desk_menu_set) {
            rg_desk_call_handler(&g_desk_menu_fn, text);
        } else if (strcmp(kind, "dock") == 0 && g_desk_dock_set) {
            rg_desk_call_handler(&g_desk_dock_fn, text);
        }
    }
}

static int32_t rg_desk_ui_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    if (strcmp(name, "win_tray") == 0 || strcmp(name, "linux_tray") == 0) {
        if (!rg_desk_tray(rg_ui_str(args, 0, argc))) {
            rg_desk_throw("tray is not available");
        }
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "win_tray_menu") == 0 || strcmp(name, "linux_tray_menu") == 0) {
        if (!rg_desk_tray_menu(rg_ui_str(args, 0, argc))) {
            rg_desk_throw("tray is not available");
        }
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "win_tray_clear") == 0 || strcmp(name, "linux_tray_clear") == 0) {
        if (!rg_desk_supports("tray")) {
            rg_desk_throw("tray is not available");
        }
        rg_desk_tray_clear();
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "win_on_tray") == 0 || strcmp(name, "linux_on_tray") == 0) {
        if (!rg_desk_supports("tray") || argc < 1 || args[0].kind != RG_FN) {
            rg_desk_throw("tray is not available");
        }
        rg_copy(&g_desk_tray_fn, &args[0]);
        g_desk_tray_set = 1;
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "win_taskbar_progress") == 0) {
        if (!rg_desk_taskbar_progress((int32_t) rg_ui_int(args, 0, argc))) {
            rg_desk_throw("taskbar is not available");
        }
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "win_taskbar_state") == 0) {
        if (!rg_desk_taskbar_state(rg_ui_str(args, 0, argc))) {
            rg_desk_throw("taskbar is not available");
        }
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "win_taskbar_badge") == 0) {
        if (!rg_desk_taskbar_badge(rg_ui_str(args, 0, argc))) {
            rg_desk_throw("taskbar is not available");
        }
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "win_toast") == 0) {
        const char *actions = rg_ui_str(args, 2, argc);
        if (!rg_desk_toast(rg_ui_str(args, 0, argc), rg_ui_str(args, 1, argc), actions)) {
            rg_desk_throw(actions[0] == '\0' ? "notifications are not available" : "toast actions are not available");
        }
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "win_on_toast") == 0) {
        if (!rg_desk_supports("toast_action") || argc < 1 || args[0].kind != RG_FN) {
            rg_desk_throw("toast actions are not available");
        }
        rg_copy(&g_desk_toast_fn, &args[0]);
        g_desk_toast_set = 1;
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "win_jump_list") == 0) {
        if (!rg_desk_jump_list(rg_ui_str(args, 0, argc))) {
            rg_desk_throw("jump lists are not available");
        }
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "linux_notify") == 0) {
        if (!rg_desk_notify(rg_ui_str(args, 0, argc), rg_ui_str(args, 1, argc))) {
            rg_desk_throw("notifications are not available");
        }
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "mac_menu_bar") == 0) {
        if (!rg_desk_menu_bar(rg_ui_str(args, 0, argc))) {
            rg_desk_throw("menu bar is not available");
        }
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "mac_menu_item") == 0) {
        if (!rg_desk_menu_item(rg_ui_str(args, 0, argc))) {
            rg_desk_throw("menu bar is not available");
        }
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "mac_menu_clear") == 0) {
        if (!rg_desk_supports("menu_bar")) {
            rg_desk_throw("menu bar is not available");
        }
        rg_desk_menu_clear();
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "mac_on_menu") == 0) {
        if (!rg_desk_supports("menu_bar") || argc < 1 || args[0].kind != RG_FN) {
            rg_desk_throw("menu bar is not available");
        }
        rg_copy(&g_desk_menu_fn, &args[0]);
        g_desk_menu_set = 1;
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "mac_dock_badge") == 0) {
        if (!rg_desk_dock_badge(rg_ui_str(args, 0, argc))) {
            rg_desk_throw("dock is not available");
        }
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "mac_dock_menu") == 0) {
        if (!rg_desk_dock_menu(rg_ui_str(args, 0, argc))) {
            rg_desk_throw("dock is not available");
        }
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "mac_on_dock") == 0) {
        if (!rg_desk_supports("dock") || argc < 1 || args[0].kind != RG_FN) {
            rg_desk_throw("dock is not available");
        }
        rg_copy(&g_desk_dock_fn, &args[0]);
        g_desk_dock_set = 1;
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "mac_titlebar") == 0) {
        if (!rg_desk_titlebar(rg_ui_bool(args, 0, argc))) {
            rg_desk_throw("window styles are not available");
        }
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "mac_vibrancy") == 0) {
        if (!rg_desk_vibrancy(rg_ui_bool(args, 0, argc))) {
            rg_desk_throw("vibrancy is not available");
        }
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "web_path") == 0 || strcmp(name, "web_go") == 0 || strcmp(name, "web_on_route") == 0) {
        rg_desk_throw("web routing is not available");
        return 1;
    }
    if (strcmp(name, "web_storage_get") == 0 || strcmp(name, "web_storage_set") == 0
            || strcmp(name, "web_storage_remove") == 0) {
        rg_desk_throw("web storage is not available");
        return 1;
    }
    if (strcmp(name, "web_dom_create") == 0 || strcmp(name, "web_dom_text") == 0
            || strcmp(name, "web_dom_attr") == 0 || strcmp(name, "web_dom_remove") == 0) {
        rg_desk_throw("DOM escape is not available");
        return 1;
    }
    return 0;
}

static int32_t g_ui_in_frame;

static void rg_ui_run_frames(void) {
    RGWin *win;
    if (g_ui_in_frame) {
        return;
    }
    g_ui_in_frame = 1;
    for (win = g_wins; win != NULL; win = win->next) {
        RGValue out;
        RGValue *base;
        if (!win->alive || !win->needs_frame || !win->has_frame || win->frame_fn.kind != RG_FN) {
            continue;
        }
        win->needs_frame = 0;
        memset(&out, 0, sizeof(out));
        base = (RGValue *) calloc(1, sizeof(RGValue));
        if (base == NULL) {
            rg_die("out of memory");
        }
        rg_copy(&base[0], &win->frame_fn);
        rg_call_val(&out, base, 1);
        rg_drop(&base[0]);
        rg_drop(&out);
        free(base);
    }
    rg_plat_poll_appearance();
    rg_desk_deliver();
    g_ui_in_frame = 0;
}

static void rg_ui_kill_all(void) {
    RGWin *win;
    for (win = g_wins; win != NULL; win = win->next) {
        win->alive = 0;
        win->has_frame = 0;
        rg_drop(&win->frame_fn);
        rg_ui_destroy_hwnd(win);
    }
}

static void rg_ui_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    RGWin *win;
    if (dest == NULL) {
        return;
    }
    if (name == NULL) {
        name = "";
    }
    if (strcmp(name, "backend") == 0) {
        const RgUiBackend *backend = rg_ui_active_backend();
        if (backend->available()) {
            rg_set_string(dest, backend->name);
        } else {
            rg_set_string(dest, "none");
        }
        return;
    }
    if (strcmp(name, "supports") == 0) {
        const char *feature = rg_ui_str(args, 0, argc);
        rg_set_bool(dest, rg_ui_active_backend()->supports(feature));
        return;
    }
    if (strcmp(name, "use") == 0) {
        const char *want = rg_ui_normalize_backend(rg_ui_str(args, 0, argc));
        RGValue err;
        RGWin *alive;
        memset(&err, 0, sizeof(err));
        for (alive = g_wins; alive != NULL; alive = alive->next) {
            if (alive->alive) {
                rg_set_string(&err, "close windows before changing ui backend");
                rg_throw(&err);
                return;
            }
        }
        if (want[0] == '\0'
                || !(strcmp(want, "none") == 0 || strcmp(want, "win32") == 0 || strcmp(want, "x11") == 0
                        || strcmp(want, "cocoa") == 0 || strcmp(want, "canvas") == 0
                        || strcmp(want, "gpui") == 0)) {
            rg_set_string(&err, "unknown ui backend");
            rg_throw(&err);
            return;
        }
        if (strcmp(want, "gpui") == 0) {
            rg_set_string(&err, "ui backend gpui is not available; build rg with --features ui-gpui");
            rg_throw(&err);
            return;
        }
        if (strcmp(want, "none") != 0 && strcmp(want, rg_ui_platform_backend()) != 0) {
            rg_set_string(&err, "ui backend is not available");
            rg_throw(&err);
            return;
        }
        memset(g_ui_backend_override, 0, sizeof(g_ui_backend_override));
        strncpy(g_ui_backend_override, want, sizeof(g_ui_backend_override) - 1);
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "platform") == 0) {
#if RG_MOBILE
        rg_set_string(dest, RG_MOBILE_OS);
#elif defined(_WIN32)
        rg_set_string(dest, "windows");
#elif defined(__APPLE__)
        rg_set_string(dest, "macos");
#else
        rg_set_string(dest, "linux");
#endif
        return;
    }
    if (strcmp(name, "count") == 0) {
        int64_t n = 0;
        for (win = g_wins; win != NULL; win = win->next) {
            if (win->alive) {
                n++;
            }
        }
        rg_set_int(dest, n);
        return;
    }
    if (strcmp(name, "font_height") == 0) {
        rg_set_int(dest, rg_ui_font_height());
        return;
    }
    if (strcmp(name, "clipboard_get") == 0) {
        rg_set_string(dest, g_clip != NULL ? g_clip : "");
        return;
    }
    if (strcmp(name, "appearance") == 0) {
        rg_set_string(dest, rg_plat_appearance());
        return;
    }
    if (strcmp(name, "open_file") == 0) {
        rg_plat_dialog(dest, rg_ui_str(args, 0, argc), "", 0);
        return;
    }
    if (strcmp(name, "save_file") == 0) {
        rg_plat_dialog(dest, rg_ui_str(args, 0, argc), rg_ui_str(args, 1, argc), 1);
        return;
    }
    if (strcmp(name, "notify") == 0) {
        rg_plat_notify(rg_ui_str(args, 0, argc), rg_ui_str(args, 1, argc));
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "on_appearance") == 0) {
        if (argc > 0) {
            rg_plat_on_appearance(&args[0]);
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "poll_appearance") == 0) {
        rg_plat_poll_appearance();
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "mobile_haptic") == 0 || strcmp(name, "mobile_share") == 0
            || strcmp(name, "mobile_safe") == 0 || strcmp(name, "mobile_permission") == 0
            || strcmp(name, "mobile_request_permission") == 0
            || strcmp(name, "mobile_on_lifecycle") == 0 || strcmp(name, "mobile_on_back") == 0) {
        RGValue err;
        const char *message = "mobile extras are not available";
        memset(&err, 0, sizeof(err));
        if (strcmp(name, "mobile_haptic") == 0) {
            message = "haptics are not available";
        } else if (strcmp(name, "mobile_share") == 0) {
            message = "share is not available";
        } else if (strcmp(name, "mobile_safe") == 0) {
            message = "safe area is not available";
        } else if (strcmp(name, "mobile_permission") == 0
                || strcmp(name, "mobile_request_permission") == 0) {
            message = "permissions are not available";
        } else if (strcmp(name, "mobile_on_lifecycle") == 0) {
            message = "lifecycle events are not available";
        } else if (strcmp(name, "mobile_on_back") == 0) {
            message = "back button is not available";
        }
        rg_set_string(&err, message);
        rg_throw(&err);
        return;
    }
    if (rg_desk_ui_call(dest, name, args, argc)) {
        return;
    }
    if (strcmp(name, "clipboard_set") == 0) {
        const char *s = rg_ui_str(args, 0, argc);
        g_clip = rg_strdup(s);
        rg_ui_clipboard_set_os(s);
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "text_width") == 0) {
        rg_set_int(dest, rg_ui_text_width(rg_ui_str(args, 0, argc)));
        return;
    }
    if (strcmp(name, "image_width") == 0) {
        RGImg *img = rg_ui_img(rg_ui_str(args, 0, argc));
        rg_set_int(dest, img == NULL ? 0 : img->w);
        return;
    }
    if (strcmp(name, "image_height") == 0) {
        RGImg *img = rg_ui_img(rg_ui_str(args, 0, argc));
        rg_set_int(dest, img == NULL ? 0 : img->h);
        return;
    }
    if (strcmp(name, "run") == 0) {
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "wait") == 0) {
        rg_ui_pump();
        if (rg_ui_forced_headless()) {
            rg_ui_kill_all();
        } else if (rg_ui_any_hwnd()) {
#if defined(_WIN32)
            MsgWaitForMultipleObjects(0, NULL, FALSE, 16, QS_ALLINPUT);
#endif
            rg_ui_pump();
        } else {
#if defined(_WIN32)
            Sleep(16);
#else
            rg_sleep_ms(16);
#endif
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "open") == 0) {
        const char *title;
        int64_t w;
        int64_t h;
        RGValue err;
        memset(&err, 0, sizeof(err));
        if (argc != 4) {
            rg_die("__ui.open takes 4 arguments");
        }
        title = rg_ui_str(args, 0, argc);
        w = rg_ui_int(args, 1, argc);
        h = rg_ui_int(args, 2, argc);
        if (w < 1 || h < 1 || w > RG_UI_MAX || h > RG_UI_MAX) {
            rg_set_string(&err, "window size must be between 1 and 16384");
            rg_throw(&err);
            return;
        }
        if (title[0] == '\0') {
            title = "RoseGold";
        }
        win = (RGWin *) calloc(1, sizeof(RGWin));
        if (win == NULL) {
            rg_die("out of memory");
        }
        win->id = g_next_win++;
        win->alive = 1;
        win->mapped = rg_ui_bool(args, 3, argc);
        win->w = (int32_t) w;
        win->h = (int32_t) h;
        win->title = rg_strdup(title);
        win->next = g_wins;
        g_wins = win;
        rg_ui_ensure_fb(win);
        if (win->mapped) {
            int32_t missing = 0;
            rg_ui_active_backend()->create_hwnd(win);
#if defined(_WIN32) || defined(__APPLE__)
            missing = win->hwnd == NULL;
#else
            missing = win->hwnd == 0;
#endif
            if (missing) {
                g_wins = win->next;
                free(win->title);
                free(win->fb);
                free(win);
                rg_set_string(&err, "cannot create window");
                rg_throw(&err);
                return;
            }
        }
        rg_set_int(dest, win->id);
        return;
    }
    if (strcmp(name, "next_frame") == 0) {
        RGFrameJob *job = (RGFrameJob *) malloc(sizeof(RGFrameJob));
        RGFuture *fut;
        if (job == NULL) {
            rg_die("out of memory");
        }
        fut = rg_new_future();
        job->win_id = rg_ui_int(args, 0, argc);
        job->fut = fut;
        rg_retain_future(fut);
        job->next = g_frames;
        g_frames = job;
        rg_put_future(dest, fut);
        return;
    }
    win = argc >= 1 && args != NULL && args[0].kind == RG_INT ? rg_ui_find(args[0].i) : NULL;
    if (strcmp(name, "close") == 0) {
        if (win != NULL) {
            win->alive = 0;
            win->has_frame = 0;
            rg_drop(&win->frame_fn);
            rg_ui_destroy_hwnd(win);
            rg_ui_pump();
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "alive") == 0) {
        rg_set_bool(dest, win != NULL);
        return;
    }
    if (strcmp(name, "mapped") == 0) {
        rg_set_bool(dest, win != NULL && win->mapped);
        return;
    }
    if (strcmp(name, "dom_begin") == 0 || strcmp(name, "dom_end") == 0 || strcmp(name, "dom_widget") == 0) {
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "poll") == 0) {
        rg_ui_pump();
        rg_ui_run_frames();
        win = argc >= 1 && args != NULL && args[0].kind == RG_INT ? rg_ui_find(args[0].i) : NULL;
        rg_set_bool(dest, win != NULL);
        return;
    }
    if (strcmp(name, "show") == 0) {
        if (win != NULL) {
            win->mapped = 1;
#if defined(_WIN32)
            if (win->hwnd == NULL) {
                rg_ui_create_hwnd(win);
            } else {
                ShowWindow(win->hwnd, SW_SHOW);
            }
#else
            rg_ui_show_hwnd(win, 1);
#endif
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "hide") == 0) {
        if (win != NULL) {
            win->mapped = 0;
#if defined(_WIN32)
            if (win->hwnd != NULL) {
                ShowWindow(win->hwnd, SW_HIDE);
            }
#else
            rg_ui_show_hwnd(win, 0);
#endif
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "title") == 0) {
        rg_set_string(dest, win != NULL && win->title != NULL ? win->title : "");
        return;
    }
    if (strcmp(name, "set_title") == 0) {
        if (win != NULL) {
            const char *title = rg_ui_str(args, 1, argc);
            free(win->title);
            win->title = rg_strdup(title[0] == '\0' ? "RoseGold" : title);
#if defined(_WIN32)
            if (win->hwnd != NULL) {
                wchar_t *w = rg_ui_widen(win->title);
                SetWindowTextW(win->hwnd, w);
                free(w);
            }
#else
            rg_ui_set_title_hwnd(win);
#endif
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "width") == 0) {
        rg_set_int(dest, win != NULL ? win->w : 0);
        return;
    }
    if (strcmp(name, "height") == 0) {
        rg_set_int(dest, win != NULL ? win->h : 0);
        return;
    }
    if (strcmp(name, "set_size") == 0) {
        int64_t w = rg_ui_int(args, 1, argc);
        int64_t h = rg_ui_int(args, 2, argc);
        if (w < 1 || h < 1 || w > RG_UI_MAX || h > RG_UI_MAX) {
            rg_die("window size must be between 1 and 16384");
        }
        if (win != NULL) {
            win->w = (int32_t) w;
            win->h = (int32_t) h;
            rg_ui_ensure_fb(win);
#if defined(_WIN32)
            if (win->hwnd != NULL) {
                RECT rc;
                DWORD style = (DWORD) GetWindowLongPtrW(win->hwnd, GWL_STYLE);
                rc.left = 0;
                rc.top = 0;
                rc.right = win->w;
                rc.bottom = win->h;
                AdjustWindowRect(&rc, style, FALSE);
                SetWindowPos(win->hwnd, NULL, 0, 0, rc.right - rc.left, rc.bottom - rc.top,
                        SWP_NOMOVE | SWP_NOZORDER);
            }
#else
            rg_ui_resize_hwnd(win);
#endif
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "mouse_x") == 0) {
        rg_set_int(dest, win != NULL ? win->mx : 0);
        return;
    }
    if (strcmp(name, "mouse_y") == 0) {
        rg_set_int(dest, win != NULL ? win->my : 0);
        return;
    }
    if (strcmp(name, "mouse_down") == 0) {
        rg_set_bool(dest, win != NULL && win->down);
        return;
    }
    if (strcmp(name, "take_click") == 0) {
        int32_t v = win != NULL && win->click;
        if (win != NULL) {
            win->click = 0;
        }
        rg_set_bool(dest, v);
        return;
    }
    if (strcmp(name, "take_right_click") == 0) {
        int32_t v = win != NULL && win->rclick;
        if (win != NULL) {
            win->rclick = 0;
        }
        rg_set_bool(dest, v);
        return;
    }
    if (strcmp(name, "feed_click") == 0) {
        if (win != NULL) {
            win->mx = (int32_t) rg_ui_int(args, 1, argc);
            win->my = (int32_t) rg_ui_int(args, 2, argc);
            win->click = 1;
            win->needs_frame = 1;
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "feed_right_click") == 0) {
        if (win != NULL) {
            win->mx = (int32_t) rg_ui_int(args, 1, argc);
            win->my = (int32_t) rg_ui_int(args, 2, argc);
            win->rclick = 1;
            win->needs_frame = 1;
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "feed_mouse") == 0) {
        if (win != NULL) {
            win->mx = (int32_t) rg_ui_int(args, 1, argc);
            win->my = (int32_t) rg_ui_int(args, 2, argc);
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "feed_down") == 0) {
        if (win != NULL) {
            win->down = rg_ui_bool(args, 1, argc);
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "take_key") == 0) {
        int32_t v = win != NULL && win->keyp;
        if (win != NULL) {
            win->keyp = 0;
        }
        rg_set_bool(dest, v);
        return;
    }
    if (strcmp(name, "key_code") == 0) {
        rg_set_int(dest, win != NULL ? win->key_code : 0);
        return;
    }
    if (strcmp(name, "key_text") == 0) {
        rg_set_string(dest, win != NULL && win->key_text != NULL ? win->key_text : "");
        return;
    }
    if (strcmp(name, "feed_key") == 0) {
        if (win != NULL) {
            win->key_code = (int32_t) rg_ui_int(args, 1, argc);
            free(win->key_text);
            win->key_text = rg_strdup(rg_ui_str(args, 2, argc));
            win->keyp = 1;
            win->needs_frame = 1;
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "take_scroll") == 0) {
        int32_t v = win != NULL && win->scrollp;
        if (win != NULL) {
            win->scrollp = 0;
        }
        rg_set_bool(dest, v);
        return;
    }
    if (strcmp(name, "scroll_dx") == 0) {
        rg_set_int(dest, win != NULL ? win->sdx : 0);
        return;
    }
    if (strcmp(name, "scroll_dy") == 0) {
        rg_set_int(dest, win != NULL ? win->sdy : 0);
        return;
    }
    if (strcmp(name, "feed_scroll") == 0) {
        if (win != NULL) {
            int32_t dx = (int32_t) rg_ui_int(args, 1, argc);
            int32_t dy = (int32_t) rg_ui_int(args, 2, argc);
            if (!win->scrollp) {
                win->sdx = 0;
                win->sdy = 0;
            }
            win->sdx += dx;
            win->sdy += dy;
            win->scrollp = 1;
            win->needs_frame = 1;
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "set_frame") == 0) {
        if (win != NULL) {
            if (argc < 2 || args[1].kind != RG_FN) {
                rg_fail("__ui.set_frame expects a function");
                rg_set_void(dest);
                return;
            }
            rg_copy(&win->frame_fn, &args[1]);
            win->has_frame = 1;
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "clear") == 0) {
        if (win != NULL) {
            rg_ui_clear(win, rg_ui_int(args, 1, argc));
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "fill") == 0) {
        if (win != NULL) {
            rg_ui_fill(win, (int32_t) rg_ui_int(args, 1, argc), (int32_t) rg_ui_int(args, 2, argc),
                    (int32_t) rg_ui_int(args, 3, argc), (int32_t) rg_ui_int(args, 4, argc), rg_ui_int(args, 5, argc));
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "line") == 0) {
        if (win != NULL) {
            rg_ui_line(win, (int32_t) rg_ui_int(args, 1, argc), (int32_t) rg_ui_int(args, 2, argc),
                    (int32_t) rg_ui_int(args, 3, argc), (int32_t) rg_ui_int(args, 4, argc), rg_ui_int(args, 5, argc));
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "stroke_rect") == 0) {
        if (win != NULL) {
            rg_ui_stroke_rect(win, (int32_t) rg_ui_int(args, 1, argc), (int32_t) rg_ui_int(args, 2, argc),
                    (int32_t) rg_ui_int(args, 3, argc), (int32_t) rg_ui_int(args, 4, argc), rg_ui_int(args, 5, argc));
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "fill_round") == 0) {
        if (win != NULL) {
            rg_ui_round(win, (int32_t) rg_ui_int(args, 1, argc), (int32_t) rg_ui_int(args, 2, argc),
                    (int32_t) rg_ui_int(args, 3, argc), (int32_t) rg_ui_int(args, 4, argc),
                    (int32_t) rg_ui_int(args, 5, argc), rg_ui_int(args, 6, argc), 1);
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "stroke_round") == 0) {
        if (win != NULL) {
            rg_ui_round(win, (int32_t) rg_ui_int(args, 1, argc), (int32_t) rg_ui_int(args, 2, argc),
                    (int32_t) rg_ui_int(args, 3, argc), (int32_t) rg_ui_int(args, 4, argc),
                    (int32_t) rg_ui_int(args, 5, argc), rg_ui_int(args, 6, argc), 0);
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "image_rgb") == 0) {
        if (win != NULL && argc >= 6) {
            rg_ui_blit_rgb(win, (int32_t) rg_ui_int(args, 1, argc), (int32_t) rg_ui_int(args, 2, argc),
                    (int32_t) rg_ui_int(args, 3, argc), (int32_t) rg_ui_int(args, 4, argc), rg_as_array(&args[5]));
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "image") == 0) {
        if (win != NULL) {
            rg_ui_blit_img(win, (int32_t) rg_ui_int(args, 1, argc), (int32_t) rg_ui_int(args, 2, argc),
                    rg_ui_img(rg_ui_str(args, 3, argc)));
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "clip_push") == 0) {
        if (win != NULL && win->nclips < RG_UI_CLIP_MAX) {
            RGClip c;
            c.x0 = (int32_t) rg_ui_int(args, 1, argc);
            c.y0 = (int32_t) rg_ui_int(args, 2, argc);
            c.x1 = c.x0 + (int32_t) rg_ui_int(args, 3, argc);
            c.y1 = c.y0 + (int32_t) rg_ui_int(args, 4, argc);
            if (win->nclips > 0) {
                RGClip p = win->clips[win->nclips - 1];
                if (c.x0 < p.x0) {
                    c.x0 = p.x0;
                }
                if (c.y0 < p.y0) {
                    c.y0 = p.y0;
                }
                if (c.x1 > p.x1) {
                    c.x1 = p.x1;
                }
                if (c.y1 > p.y1) {
                    c.y1 = p.y1;
                }
            }
            win->clips[win->nclips++] = c;
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "clip_pop") == 0) {
        if (win != NULL && win->nclips > 0) {
            win->nclips--;
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "text") == 0) {
        if (win != NULL) {
            rg_ui_text(win, (int32_t) rg_ui_int(args, 1, argc), (int32_t) rg_ui_int(args, 2, argc),
                    rg_ui_str(args, 3, argc), rg_ui_int(args, 4, argc));
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "present") == 0) {
        if (win != NULL) {
#if defined(_WIN32)
            if (win->hwnd != NULL) {
                InvalidateRect(win->hwnd, NULL, FALSE);
                UpdateWindow(win->hwnd);
            }
#else
            rg_ui_present(win);
#endif
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "cursor") == 0) {
        if (win != NULL) {
            int32_t kind = (int32_t) rg_ui_int(args, 1, argc);
            win->cursor = kind < 0 || kind > 2 ? 0 : kind;
#if !defined(_WIN32)
            rg_ui_cursor_hwnd(win);
#endif
        }
        rg_set_void(dest);
        return;
    }
    {
        char msg[128];
        snprintf(msg, sizeof(msg), "unknown function __ui.%s", name);
        rg_die(msg);
    }
}
