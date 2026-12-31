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

#ifdef __cplusplus
}
#endif

#endif
