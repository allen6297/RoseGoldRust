#ifndef RG_HOST_HTTP_H
#define RG_HOST_HTTP_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct RGHttpResult {
    int status;
    char *headers;
    unsigned char *body;
    size_t body_len;
    char *error;
} RGHttpResult;

/* header_lines is "Name: Value\n" entries. timeout_ms must be > 0.
   On failure, error is set and status is 0. Caller frees with rg_http_result_free. */
void rg_http_exchange(
    const char *method,
    const char *url,
    const char *header_lines,
    const unsigned char *body,
    size_t body_len,
    int timeout_ms,
    RGHttpResult *out
);

void rg_http_result_free(RGHttpResult *out);

#ifdef __cplusplus
}
#endif

#endif
