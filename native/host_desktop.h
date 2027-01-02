/* Desktop and web-unrelated host extras for std.ui platform modules. */

#ifndef RG_HOST_DESKTOP_H
#define RG_HOST_DESKTOP_H

#include <stdint.h>

int32_t rg_desk_supports(const char *feature);
int32_t rg_desk_tray(const char *tooltip);
int32_t rg_desk_tray_menu(const char *items);
void rg_desk_tray_clear(void);
int32_t rg_desk_taskbar_progress(int32_t percent);
int32_t rg_desk_taskbar_state(const char *state);
int32_t rg_desk_taskbar_badge(const char *text);
int32_t rg_desk_toast(const char *title, const char *body, const char *actions);
int32_t rg_desk_jump_list(const char *items);
int32_t rg_desk_notify(const char *title, const char *body);
int32_t rg_desk_menu_bar(const char *title);
int32_t rg_desk_menu_item(const char *label);
void rg_desk_menu_clear(void);
int32_t rg_desk_dock_badge(const char *text);
int32_t rg_desk_dock_menu(const char *items);
int32_t rg_desk_titlebar(int32_t on);
int32_t rg_desk_vibrancy(int32_t on);
int32_t rg_desk_take_event(char *kind, int32_t kind_cap, char *text, int32_t text_cap);
void rg_desk_pump(void);

#endif
