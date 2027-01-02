/* C API for the macOS AppKit window backend. Implemented in host_cocoa.m. */

#ifndef RG_HOST_COCOA_H
#define RG_HOST_COCOA_H

#include <stdint.h>

enum {
    RG_COCOA_MOUSE = 1,
    RG_COCOA_KEY = 2,
    RG_COCOA_WHEEL = 3,
    RG_COCOA_RESIZE = 4,
    RG_COCOA_CLOSE = 5
};

enum {
    RG_COCOA_MOVE = 0,
    RG_COCOA_LEFT_DOWN = 1,
    RG_COCOA_LEFT_UP = 2,
    RG_COCOA_RIGHT_UP = 3
};

typedef struct RgCocoaEvent {
    int32_t kind;
    int64_t id;
    int32_t x;
    int32_t y;
    int32_t a;
    int32_t b;
    int32_t code;
    char text[64];
} RgCocoaEvent;

int rg_cocoa_available(void);
void *rg_cocoa_open(int64_t id, const char *title, int32_t w, int32_t h, int32_t visible);
void rg_cocoa_destroy(void *hwnd);
void rg_cocoa_show(void *hwnd, int32_t visible);
void rg_cocoa_set_title(void *hwnd, const char *title);
void rg_cocoa_set_client_size(void *hwnd, int32_t w, int32_t h);
void rg_cocoa_present(void *hwnd, const uint32_t *fb, int32_t w, int32_t h);
void rg_cocoa_set_cursor(void *hwnd, int32_t kind);
int32_t rg_cocoa_pump(RgCocoaEvent *out, int32_t cap);
void rg_cocoa_clipboard_set(const char *s);
int rg_cocoa_menu_bar(const char *title);
int rg_cocoa_menu_item(const char *label);
void rg_cocoa_menu_clear(void);
int rg_cocoa_dock_badge(const char *text);
int rg_cocoa_dock_menu(const char *items);
int rg_cocoa_titlebar(int on);
int rg_cocoa_vibrancy(int on);
void rg_cocoa_desk_pump(void);
int rg_cocoa_desk_take(char *kind, int kind_cap, char *text, int text_cap);

#endif
