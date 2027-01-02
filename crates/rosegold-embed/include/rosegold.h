/* RoseGold embeddable runtime. Stable C ABI for Swift, Kotlin/JNI, and C hosts.
 *
 * All strings are UTF-8 and NUL-terminated. Pointers returned by
 * rosegold_last_error / rosegold_last_output / rosegold_platform /
 * rosegold_version stay valid until the next call on the same thread.
 *
 * Link a host app against the static library (preferred on iOS) or load the
 * shared library. On iOS also link libc++, libiconv, and Foundation. On
 * Android link libdl, libm, and libc.
 */

#ifndef ROSEGOLD_H
#define ROSEGOLD_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Called with each print chunk as the program runs. `user` is the pointer
 * passed to rosegold_set_output_callback. Pass NULL to clear the callback. */
typedef void (*rosegold_output_fn)(const char *text, void *user);

void rosegold_set_output_callback(rosegold_output_fn cb, void *user);

/* Mount an extra UTF-8 source file into the embedded filesystem.
 * `path` is an absolute virtual path such as "/app/lib.rg". */
void rosegold_add_file(const char *path, const char *source);

/* Drop host-added files. The embedded standard library stays available. */
void rosegold_reset(void);

/* Run `source` as `filename` (used in diagnostics). Returns 0 on success. */
int32_t rosegold_run_source(const char *source, const char *filename);

/* Read `path` from the host filesystem and run it. Sibling .rg files in the
 * same directory are mounted so simple multi-file programs can import them.
 * Returns 0 on success. */
int32_t rosegold_run_file(const char *path);

const char *rosegold_last_error(void);
const char *rosegold_last_output(void);
int32_t rosegold_last_exit_code(void);

/* "windows", "macos", "linux", "ios", "android", or "web". */
const char *rosegold_platform(void);

const char *rosegold_version(void);

/* Native UI host. The iOS and Android templates register these before
 * rosegold_run_source. Widget kinds match the web panel: label, button,
 * textfield, checkbox, slider, image, canvas, column, row, stack, end. */
typedef void (*rosegold_ui_open_fn)(int64_t id, const char *title, int32_t w, int32_t h, void *user);
typedef void (*rosegold_ui_close_fn)(int64_t id, void *user);
typedef void (*rosegold_ui_begin_fn)(int64_t id, void *user);
typedef void (*rosegold_ui_widget_fn)(int64_t id, const char *kind, int32_t x, int32_t y, int32_t w, int32_t h, const char *text, int32_t value, void *user);
typedef void (*rosegold_ui_end_fn)(int64_t id, void *user);

void rosegold_ui_set_host(
    rosegold_ui_open_fn open,
    rosegold_ui_close_fn close,
    rosegold_ui_begin_fn begin,
    rosegold_ui_widget_fn widget,
    rosegold_ui_end_fn end,
    void *user);

/* kind: 1 pointer move, 2 down, 3 up, 5 key, 8 close. */
void rosegold_ui_event(int32_t kind, int64_t id, int32_t a, int32_t b, const char *text);

/* Returns 1 while a native window stays open. */
int32_t rosegold_ui_tick(void);
int32_t rosegold_ui_alive(void);

typedef const char *(*rosegold_ui_clip_get_fn)(void *user);
typedef void (*rosegold_ui_clip_set_fn)(const char *text, void *user);
typedef void (*rosegold_ui_notify_fn)(const char *title, const char *body, void *user);
/* Returns 1 when the host appearance is dark. */
typedef int32_t (*rosegold_ui_appearance_fn)(void *user);

void rosegold_ui_set_platform(
    rosegold_ui_clip_get_fn clip_get,
    rosegold_ui_clip_set_fn clip_set,
    rosegold_ui_notify_fn notify,
    rosegold_ui_appearance_fn appearance,
    void *user);

typedef void (*rosegold_ui_mobile_text_fn)(const char *text, void *user);
typedef const char *(*rosegold_ui_mobile_str_fn)(const char *name, void *user);
typedef int32_t (*rosegold_ui_mobile_int_fn)(const char *edge, void *user);

void rosegold_ui_set_mobile(
    rosegold_ui_mobile_text_fn haptic,
    rosegold_ui_mobile_text_fn share,
    rosegold_ui_mobile_int_fn safe_area,
    rosegold_ui_mobile_str_fn permission,
    rosegold_ui_mobile_str_fn request_permission,
    void *user);

/* Queue a lifecycle event: "background" or "foreground". */
void rosegold_ui_lifecycle(const char *state);

/* Deliver the Android back button. Returns 1 when a handler consumes it. */
int32_t rosegold_ui_back(void);

#ifdef __cplusplus
}
#endif

#endif
