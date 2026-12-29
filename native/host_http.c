#include "host_http.h"

#if !defined(_WIN32) && !defined(__APPLE__)
#ifndef _DEFAULT_SOURCE
#define _DEFAULT_SOURCE 1
#endif
#ifndef _POSIX_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#endif
#endif

#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define RG_HTTP_MAX_BODY (32u * 1024u * 1024u)
#define RG_HTTP_MAX_HEADERS 65536u
#define RG_HTTP_MAX_REDIRECTS 8

static char *rg_http_strdup(const char *s) {
    size_t n;
    char *out;
    if (s == NULL) {
        s = "";
    }
    n = strlen(s);
    out = (char *) malloc(n + 1);
    if (out == NULL) {
        return NULL;
    }
    memcpy(out, s, n + 1);
    return out;
}

static void rg_http_set_error(RGHttpResult *out, const char *msg) {
    if (out == NULL) {
        return;
    }
    free(out->headers);
    free(out->body);
    free(out->error);
    out->headers = NULL;
    out->body = NULL;
    out->body_len = 0;
    out->status = 0;
    out->error = rg_http_strdup(msg != NULL ? msg : "http: request failed");
}

#if defined(__APPLE__)

/* macOS uses host_http_mac.m */

#elif defined(_WIN32)

void rg_http_result_free(RGHttpResult *out) {
    if (out == NULL) {
        return;
    }
    free(out->headers);
    free(out->body);
    free(out->error);
    memset(out, 0, sizeof(*out));
}

#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <winhttp.h>

static wchar_t *rg_http_wide(const char *s) {
    int n;
    wchar_t *out;
    if (s == NULL) {
        s = "";
    }
    n = MultiByteToWideChar(CP_UTF8, 0, s, -1, NULL, 0);
    if (n <= 0) {
        return NULL;
    }
    out = (wchar_t *) malloc((size_t) n * sizeof(wchar_t));
    if (out == NULL) {
        return NULL;
    }
    if (MultiByteToWideChar(CP_UTF8, 0, s, -1, out, n) <= 0) {
        free(out);
        return NULL;
    }
    return out;
}

static char *rg_http_utf8(const wchar_t *s) {
    int n;
    char *out;
    if (s == NULL) {
        return rg_http_strdup("");
    }
    n = WideCharToMultiByte(CP_UTF8, 0, s, -1, NULL, 0, NULL, NULL);
    if (n <= 0) {
        return rg_http_strdup("");
    }
    out = (char *) malloc((size_t) n);
    if (out == NULL) {
        return NULL;
    }
    WideCharToMultiByte(CP_UTF8, 0, s, -1, out, n, NULL, NULL);
    return out;
}

static void rg_http_append(char **dst, size_t *n, size_t *cap, const char *s) {
    size_t add = strlen(s);
    if (*n + add + 1 > *cap) {
        size_t next = *cap < 64 ? 64 : *cap;
        char *grown;
        while (next < *n + add + 1) {
            next *= 2;
        }
        grown = (char *) realloc(*dst, next);
        if (grown == NULL) {
            return;
        }
        *dst = grown;
        *cap = next;
    }
    memcpy(*dst + *n, s, add);
    *n += add;
    (*dst)[*n] = '\0';
}

void rg_http_exchange(
    const char *method,
    const char *url,
    const char *header_lines,
    const unsigned char *body,
    size_t body_len,
    int timeout_ms,
    RGHttpResult *out
) {
    URL_COMPONENTS parts;
    wchar_t *wurl = NULL;
    wchar_t *wmethod = NULL;
    wchar_t host[256];
    wchar_t path[2048];
    wchar_t extra[1024];
    wchar_t fullpath[3072];
    HINTERNET session = NULL;
    HINTERNET connect = NULL;
    HINTERNET request = NULL;
    DWORD flags = 0;
    DWORD status = 0;
    DWORD status_len = sizeof(status);
    DWORD avail = 0;
    char *header_buf = NULL;
    size_t header_n = 0;
    size_t header_cap = 0;
    unsigned char *body_buf = NULL;
    size_t body_n = 0;
    wchar_t *raw_headers = NULL;
    DWORD raw_len = 0;

    if (out == NULL) {
        return;
    }
    memset(out, 0, sizeof(*out));
    if (method == NULL || url == NULL) {
        rg_http_set_error(out, "http: invalid request");
        return;
    }
    if (timeout_ms <= 0) {
        timeout_ms = 30000;
    }
    wurl = rg_http_wide(url);
    wmethod = rg_http_wide(method);
    if (wurl == NULL || wmethod == NULL) {
        free(wurl);
        free(wmethod);
        rg_http_set_error(out, "http: invalid URL");
        return;
    }
    memset(&parts, 0, sizeof(parts));
    host[0] = L'\0';
    path[0] = L'\0';
    extra[0] = L'\0';
    parts.dwStructSize = sizeof(parts);
    parts.lpszHostName = host;
    parts.dwHostNameLength = 256;
    parts.lpszUrlPath = path;
    parts.dwUrlPathLength = 2048;
    parts.lpszExtraInfo = extra;
    parts.dwExtraInfoLength = 1024;
    parts.dwSchemeLength = (DWORD) -1;
    if (!WinHttpCrackUrl(wurl, 0, 0, &parts)) {
        free(wurl);
        free(wmethod);
        rg_http_set_error(out, "http: invalid URL");
        return;
    }
    session = WinHttpOpen(L"RoseGold", WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_NO_PROXY_NAME,
            WINHTTP_NO_PROXY_BYPASS, 0);
    if (session == NULL) {
        free(wurl);
        free(wmethod);
        rg_http_set_error(out, "http: WinHTTP open failed");
        return;
    }
    WinHttpSetTimeouts(session, timeout_ms, timeout_ms, timeout_ms, timeout_ms);
    connect = WinHttpConnect(session, host, parts.nPort, 0);
    if (connect == NULL) {
        WinHttpCloseHandle(session);
        free(wurl);
        free(wmethod);
        rg_http_set_error(out, "http: connect failed");
        return;
    }
    if (parts.nScheme == INTERNET_SCHEME_HTTPS) {
        flags |= WINHTTP_FLAG_SECURE;
    }
    _snwprintf(fullpath, 3072, L"%s%s", path, extra);
    fullpath[3071] = L'\0';
    request = WinHttpOpenRequest(connect, wmethod, fullpath, NULL, WINHTTP_NO_REFERER,
            WINHTTP_DEFAULT_ACCEPT_TYPES, flags);
    if (request == NULL) {
        WinHttpCloseHandle(connect);
        WinHttpCloseHandle(session);
        free(wurl);
        free(wmethod);
        rg_http_set_error(out, "http: request failed");
        return;
    }
    if (header_lines != NULL && header_lines[0] != '\0') {
        const char *line = header_lines;
        while (*line != '\0') {
            const char *nl = strchr(line, '\n');
            size_t len = nl != NULL ? (size_t) (nl - line) : strlen(line);
            if (len > 0) {
                char tmp[1024];
                wchar_t *wline;
                if (len >= sizeof(tmp)) {
                    len = sizeof(tmp) - 1;
                }
                memcpy(tmp, line, len);
                tmp[len] = '\0';
                wline = rg_http_wide(tmp);
                if (wline != NULL) {
                    WinHttpAddRequestHeaders(request, wline, (DWORD) -1, WINHTTP_ADDREQ_FLAG_ADD);
                    free(wline);
                }
            }
            if (nl == NULL) {
                break;
            }
            line = nl + 1;
        }
    }
    if (!WinHttpSendRequest(request, WINHTTP_NO_ADDITIONAL_HEADERS, 0,
                body_len > 0 ? (LPVOID) body : WINHTTP_NO_REQUEST_DATA, (DWORD) body_len,
                (DWORD) body_len, 0)
            || !WinHttpReceiveResponse(request, NULL)) {
        DWORD err = GetLastError();
        WinHttpCloseHandle(request);
        WinHttpCloseHandle(connect);
        WinHttpCloseHandle(session);
        free(wurl);
        free(wmethod);
        if (err == ERROR_WINHTTP_TIMEOUT) {
            rg_http_set_error(out, "http: timeout");
        } else if (err == ERROR_WINHTTP_SECURE_FAILURE || err == ERROR_WINHTTP_SECURE_CERT_DATE_INVALID
                || err == ERROR_WINHTTP_SECURE_CERT_CN_INVALID || err == ERROR_WINHTTP_SECURE_INVALID_CA
                || err == ERROR_WINHTTP_SECURE_CERT_REV_FAILED || err == ERROR_WINHTTP_SECURE_CHANNEL_ERROR
                || err == ERROR_WINHTTP_SECURE_INVALID_CERT || err == ERROR_WINHTTP_SECURE_CERT_REVOKED
                || err == ERROR_WINHTTP_SECURE_CERT_WRONG_USAGE) {
            rg_http_set_error(out, "http: TLS certificate verification failed");
        } else {
            rg_http_set_error(out, "http: request failed");
        }
        return;
    }
    WinHttpQueryHeaders(request, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            WINHTTP_HEADER_NAME_BY_INDEX, &status, &status_len, WINHTTP_NO_HEADER_INDEX);
    WinHttpQueryHeaders(request, WINHTTP_QUERY_RAW_HEADERS_CRLF, WINHTTP_HEADER_NAME_BY_INDEX,
            WINHTTP_NO_OUTPUT_BUFFER, &raw_len, WINHTTP_NO_HEADER_INDEX);
    if (GetLastError() == ERROR_INSUFFICIENT_BUFFER && raw_len > 0) {
        raw_headers = (wchar_t *) malloc(raw_len);
        if (raw_headers != NULL
                && WinHttpQueryHeaders(request, WINHTTP_QUERY_RAW_HEADERS_CRLF,
                        WINHTTP_HEADER_NAME_BY_INDEX, raw_headers, &raw_len, WINHTTP_NO_HEADER_INDEX)) {
            char *utf8 = rg_http_utf8(raw_headers);
            if (utf8 != NULL) {
                char *p = utf8;
                char *line = p;
                int first = 1;
                while (*p != '\0') {
                    if (*p == '\r' || *p == '\n') {
                        *p = '\0';
                        if (!first && line[0] != '\0') {
                            char *colon = strchr(line, ':');
                            if (colon != NULL) {
                                char *name = line;
                                char *value = colon + 1;
                                *colon = '\0';
                                while (*value == ' ') {
                                    value++;
                                }
                                for (char *c = name; *c != '\0'; c++) {
                                    if (*c >= 'A' && *c <= 'Z') {
                                        *c = (char) (*c - 'A' + 'a');
                                    }
                                }
                                rg_http_append(&header_buf, &header_n, &header_cap, name);
                                rg_http_append(&header_buf, &header_n, &header_cap, ": ");
                                rg_http_append(&header_buf, &header_n, &header_cap, value);
                                rg_http_append(&header_buf, &header_n, &header_cap, "\n");
                            }
                        }
                        first = 0;
                        while (p[1] == '\r' || p[1] == '\n') {
                            p++;
                        }
                        line = p + 1;
                    }
                    p++;
                }
                free(utf8);
            }
        }
        free(raw_headers);
    }
    for (;;) {
        DWORD got = 0;
        if (!WinHttpQueryDataAvailable(request, &avail)) {
            break;
        }
        if (avail == 0) {
            break;
        }
        if (body_n + avail > RG_HTTP_MAX_BODY) {
            free(body_buf);
            free(header_buf);
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            free(wurl);
            free(wmethod);
            rg_http_set_error(out, "http: response too large");
            return;
        }
        body_buf = (unsigned char *) realloc(body_buf, body_n + avail);
        if (body_buf == NULL) {
            free(header_buf);
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            free(wurl);
            free(wmethod);
            rg_http_set_error(out, "http: out of memory");
            return;
        }
        if (!WinHttpReadData(request, body_buf + body_n, avail, &got)) {
            break;
        }
        body_n += got;
        if (got == 0) {
            break;
        }
    }
    WinHttpCloseHandle(request);
    WinHttpCloseHandle(connect);
    WinHttpCloseHandle(session);
    free(wurl);
    free(wmethod);
    out->status = (int) status;
    out->headers = header_buf != NULL ? header_buf : rg_http_strdup("");
    out->body = body_buf != NULL ? body_buf : (unsigned char *) malloc(1);
    out->body_len = body_n;
}

#else

void rg_http_result_free(RGHttpResult *out) {
    if (out == NULL) {
        return;
    }
    free(out->headers);
    free(out->body);
    free(out->error);
    memset(out, 0, sizeof(*out));
}

#ifndef _DEFAULT_SOURCE
#define _DEFAULT_SOURCE 1
#endif

#include <arpa/inet.h>
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <netdb.h>
#include <netinet/in.h>
#include <poll.h>
#include <sys/socket.h>
#include <sys/types.h>
#include <strings.h>
#include <unistd.h>

typedef struct RGHttpUrl {
    int https;
    char host[256];
    char path[2048];
    int port;
} RGHttpUrl;

typedef struct RGHttpConn {
    int fd;
    void *ssl;
    void *ctx;
} RGHttpConn;

typedef const void *(*rg_tls_method_fn)(void);
typedef void *(*rg_ssl_ctx_new_fn)(const void *);
typedef int (*rg_ssl_ctx_set_default_verify_paths_fn)(void *);
typedef void (*rg_ssl_ctx_set_verify_fn)(void *, int, void *);
typedef void (*rg_ssl_ctx_free_fn)(void *);
typedef void *(*rg_ssl_new_fn)(void *);
typedef int (*rg_ssl_set_fd_fn)(void *, int);
typedef long (*rg_ssl_ctrl_fn)(void *, int, long, void *);
typedef int (*rg_ssl_set1_host_fn)(void *, const char *);
typedef int (*rg_ssl_set1_ipasc_fn)(void *, const char *);
typedef int (*rg_ssl_connect_fn)(void *);
typedef int (*rg_ssl_read_fn)(void *, void *, int);
typedef int (*rg_ssl_write_fn)(void *, const void *, int);
typedef long (*rg_ssl_get_verify_result_fn)(const void *);
typedef int (*rg_ssl_shutdown_fn)(void *);
typedef void (*rg_ssl_free_fn)(void *);
typedef int (*rg_ssl_get_error_fn)(const void *, int);

static void *g_libssl;
static void *g_libcrypto;
static rg_tls_method_fn p_TLS_client_method;
static rg_ssl_ctx_new_fn p_SSL_CTX_new;
static rg_ssl_ctx_set_default_verify_paths_fn p_SSL_CTX_set_default_verify_paths;
static rg_ssl_ctx_set_verify_fn p_SSL_CTX_set_verify;
static rg_ssl_ctx_free_fn p_SSL_CTX_free;
static rg_ssl_new_fn p_SSL_new;
static rg_ssl_set_fd_fn p_SSL_set_fd;
static rg_ssl_ctrl_fn p_SSL_ctrl;
static rg_ssl_set1_host_fn p_SSL_set1_host;
static rg_ssl_set1_ipasc_fn p_SSL_set1_ipasc;
static rg_ssl_connect_fn p_SSL_connect;
static rg_ssl_read_fn p_SSL_read;
static rg_ssl_write_fn p_SSL_write;
static rg_ssl_get_verify_result_fn p_SSL_get_verify_result;
static rg_ssl_shutdown_fn p_SSL_shutdown;
static rg_ssl_free_fn p_SSL_free;
static rg_ssl_get_error_fn p_SSL_get_error;

static int rg_http_load_tls(void) {
    if (p_SSL_connect != NULL) {
        return 1;
    }
    g_libssl = dlopen("libssl.so.3", RTLD_NOW);
    if (g_libssl == NULL) {
        g_libssl = dlopen("libssl.so.1.1", RTLD_NOW);
    }
    if (g_libssl == NULL) {
        g_libssl = dlopen("libssl.so", RTLD_NOW);
    }
    g_libcrypto = dlopen("libcrypto.so.3", RTLD_NOW);
    if (g_libcrypto == NULL) {
        g_libcrypto = dlopen("libcrypto.so.1.1", RTLD_NOW);
    }
    if (g_libssl == NULL) {
        return 0;
    }
    p_TLS_client_method = (rg_tls_method_fn) dlsym(g_libssl, "TLS_client_method");
    p_SSL_CTX_new = (rg_ssl_ctx_new_fn) dlsym(g_libssl, "SSL_CTX_new");
    p_SSL_CTX_set_default_verify_paths =
            (rg_ssl_ctx_set_default_verify_paths_fn) dlsym(g_libssl, "SSL_CTX_set_default_verify_paths");
    p_SSL_CTX_set_verify = (rg_ssl_ctx_set_verify_fn) dlsym(g_libssl, "SSL_CTX_set_verify");
    p_SSL_CTX_free = (rg_ssl_ctx_free_fn) dlsym(g_libssl, "SSL_CTX_free");
    p_SSL_new = (rg_ssl_new_fn) dlsym(g_libssl, "SSL_new");
    p_SSL_set_fd = (rg_ssl_set_fd_fn) dlsym(g_libssl, "SSL_set_fd");
    p_SSL_ctrl = (rg_ssl_ctrl_fn) dlsym(g_libssl, "SSL_ctrl");
    p_SSL_set1_host = (rg_ssl_set1_host_fn) dlsym(g_libssl, "SSL_set1_host");
    p_SSL_set1_ipasc = (rg_ssl_set1_ipasc_fn) dlsym(g_libssl, "SSL_set1_ipasc");
    p_SSL_connect = (rg_ssl_connect_fn) dlsym(g_libssl, "SSL_connect");
    p_SSL_read = (rg_ssl_read_fn) dlsym(g_libssl, "SSL_read");
    p_SSL_write = (rg_ssl_write_fn) dlsym(g_libssl, "SSL_write");
    p_SSL_get_verify_result = (rg_ssl_get_verify_result_fn) dlsym(g_libssl, "SSL_get_verify_result");
    p_SSL_shutdown = (rg_ssl_shutdown_fn) dlsym(g_libssl, "SSL_shutdown");
    p_SSL_free = (rg_ssl_free_fn) dlsym(g_libssl, "SSL_free");
    p_SSL_get_error = (rg_ssl_get_error_fn) dlsym(g_libssl, "SSL_get_error");
    return p_TLS_client_method && p_SSL_CTX_new && p_SSL_CTX_set_default_verify_paths && p_SSL_CTX_set_verify
            && p_SSL_CTX_free && p_SSL_new && p_SSL_set_fd && p_SSL_ctrl && p_SSL_set1_host && p_SSL_connect
            && p_SSL_read && p_SSL_write && p_SSL_get_verify_result && p_SSL_free;
}

static int rg_http_parse_url(const char *url, RGHttpUrl *out) {
    const char *p;
    const char *host;
    const char *slash;
    const char *colon;
    size_t host_len;
    if (url == NULL || out == NULL) {
        return 0;
    }
    for (p = url; *p != '\0'; p++) {
        unsigned char ch = (unsigned char) *p;
        if (ch <= 0x20 || ch == 0x7f) {
            return 0;
        }
    }
    memset(out, 0, sizeof(*out));
    if (strncmp(url, "https://", 8) == 0) {
        out->https = 1;
        p = url + 8;
        out->port = 443;
    } else if (strncmp(url, "http://", 7) == 0) {
        out->https = 0;
        p = url + 7;
        out->port = 80;
    } else {
        return 0;
    }
    host = p;
    slash = strchr(p, '/');
    if (slash == NULL) {
        host_len = strlen(p);
        strcpy(out->path, "/");
    } else {
        host_len = (size_t) (slash - p);
        if (strlen(slash) >= sizeof(out->path)) {
            return 0;
        }
        strcpy(out->path, slash);
    }
    if (host_len == 0 || host_len >= sizeof(out->host)) {
        return 0;
    }
    memcpy(out->host, host, host_len);
    out->host[host_len] = '\0';
    {
        char *at = strrchr(out->host, '@');
        if (at != NULL) {
            memmove(out->host, at + 1, strlen(at + 1) + 1);
        }
    }
    if (out->host[0] == '[') {
        char *end = strchr(out->host, ']');
        if (end == NULL) {
            return 0;
        }
        if (end[1] == ':') {
            out->port = atoi(end + 2);
        }
        *end = '\0';
        memmove(out->host, out->host + 1, strlen(out->host + 1) + 1);
    } else {
        colon = strrchr(out->host, ':');
        if (colon != NULL && strchr(out->host, ':') == colon) {
            out->port = atoi(colon + 1);
            out->host[colon - out->host] = '\0';
        }
    }
    return out->host[0] != '\0' && out->port > 0 && out->port <= 65535;
}

static int rg_http_wait(int fd, int events, int timeout_ms) {
    struct pollfd pfd;
    int rc;
    pfd.fd = fd;
    pfd.events = (short) events;
    pfd.revents = 0;
    do {
        rc = poll(&pfd, 1, timeout_ms);
    } while (rc < 0 && errno == EINTR);
    return rc;
}

static int rg_http_connect(const RGHttpUrl *url, int timeout_ms, RGHttpConn *conn, char *err, size_t err_n) {
    struct addrinfo hints;
    struct addrinfo *res = NULL;
    struct addrinfo *it;
    char port[16];
    int fd = -1;
    memset(conn, 0, sizeof(*conn));
    conn->fd = -1;
    memset(&hints, 0, sizeof(hints));
    hints.ai_socktype = SOCK_STREAM;
    hints.ai_family = AF_UNSPEC;
    snprintf(port, sizeof(port), "%d", url->port);
    if (getaddrinfo(url->host, port, &hints, &res) != 0) {
        snprintf(err, err_n, "http: could not resolve host");
        return 0;
    }
    for (it = res; it != NULL; it = it->ai_next) {
        int flags;
        fd = socket(it->ai_family, it->ai_socktype, it->ai_protocol);
        if (fd < 0) {
            continue;
        }
        flags = fcntl(fd, F_GETFL, 0);
        if (flags >= 0) {
            fcntl(fd, F_SETFL, flags | O_NONBLOCK);
        }
        if (connect(fd, it->ai_addr, it->ai_addrlen) == 0) {
            break;
        }
        if (errno == EINPROGRESS) {
            if (rg_http_wait(fd, POLLOUT, timeout_ms) > 0) {
                int soerr = 0;
                socklen_t slen = sizeof(soerr);
                getsockopt(fd, SOL_SOCKET, SO_ERROR, &soerr, &slen);
                if (soerr == 0) {
                    break;
                }
            }
        }
        close(fd);
        fd = -1;
    }
    freeaddrinfo(res);
    if (fd < 0) {
        snprintf(err, err_n, "http: connect failed");
        return 0;
    }
    conn->fd = fd;
    if (!url->https) {
        return 1;
    }
    if (!rg_http_load_tls()) {
        close(fd);
        conn->fd = -1;
        snprintf(err, err_n, "http: TLS library not found");
        return 0;
    }
    conn->ctx = p_SSL_CTX_new(p_TLS_client_method());
    if (conn->ctx == NULL) {
        close(fd);
        conn->fd = -1;
        snprintf(err, err_n, "http: TLS setup failed");
        return 0;
    }
    if (p_SSL_CTX_set_default_verify_paths(conn->ctx) != 1) {
        p_SSL_CTX_free(conn->ctx);
        close(fd);
        conn->fd = -1;
        conn->ctx = NULL;
        snprintf(err, err_n, "http: TLS trust store not available");
        return 0;
    }
    p_SSL_CTX_set_verify(conn->ctx, 1, NULL); /* SSL_VERIFY_PEER */
    conn->ssl = p_SSL_new(conn->ctx);
    if (conn->ssl == NULL) {
        p_SSL_CTX_free(conn->ctx);
        close(fd);
        conn->fd = -1;
        conn->ctx = NULL;
        snprintf(err, err_n, "http: TLS setup failed");
        return 0;
    }
    if (p_SSL_set_fd(conn->ssl, fd) != 1) {
        snprintf(err, err_n, "http: TLS setup failed");
        goto tls_fail;
    }
    /* SSL_CTRL_SET_TLSEXT_HOSTNAME = 55, TLSEXT_NAMETYPE_host_name = 0 */
    if (p_SSL_ctrl(conn->ssl, 55, 0, (void *) url->host) != 1) {
        snprintf(err, err_n, "http: TLS setup failed");
        goto tls_fail;
    }
    {
        unsigned char ipbuf[16];
        int is_ip = inet_pton(AF_INET, url->host, ipbuf) == 1 || inet_pton(AF_INET6, url->host, ipbuf) == 1;
        if (is_ip) {
            if (p_SSL_set1_ipasc == NULL || p_SSL_set1_ipasc(conn->ssl, url->host) != 1) {
                snprintf(err, err_n, "http: TLS hostname verification setup failed");
                goto tls_fail;
            }
        } else if (p_SSL_set1_host(conn->ssl, url->host) != 1) {
            snprintf(err, err_n, "http: TLS hostname verification setup failed");
            goto tls_fail;
        }
    }
    for (;;) {
        int rc = p_SSL_connect(conn->ssl);
        if (rc == 1) {
            break;
        }
        {
            int why = p_SSL_get_error != NULL ? p_SSL_get_error(conn->ssl, rc) : 0;
            if (why == 2) { /* WANT_READ */
                if (rg_http_wait(fd, POLLIN, timeout_ms) <= 0) {
                    snprintf(err, err_n, "http: timeout");
                    goto tls_fail;
                }
            } else if (why == 3) { /* WANT_WRITE */
                if (rg_http_wait(fd, POLLOUT, timeout_ms) <= 0) {
                    snprintf(err, err_n, "http: timeout");
                    goto tls_fail;
                }
            } else {
                if (p_SSL_get_verify_result(conn->ssl) != 0) {
                    snprintf(err, err_n, "http: TLS certificate verification failed");
                } else {
                    snprintf(err, err_n, "http: TLS handshake failed");
                }
                goto tls_fail;
            }
        }
    }
    if (p_SSL_get_verify_result(conn->ssl) != 0) {
        snprintf(err, err_n, "http: TLS certificate verification failed");
        goto tls_fail;
    }
    return 1;
tls_fail:
    if (conn->ssl != NULL) {
        p_SSL_free(conn->ssl);
        conn->ssl = NULL;
    }
    if (conn->ctx != NULL) {
        p_SSL_CTX_free(conn->ctx);
        conn->ctx = NULL;
    }
    close(fd);
    conn->fd = -1;
    return 0;
}

static void rg_http_close(RGHttpConn *conn) {
    if (conn->ssl != NULL) {
        if (p_SSL_shutdown != NULL) {
            p_SSL_shutdown(conn->ssl);
        }
        p_SSL_free(conn->ssl);
        conn->ssl = NULL;
    }
    if (conn->ctx != NULL) {
        p_SSL_CTX_free(conn->ctx);
        conn->ctx = NULL;
    }
    if (conn->fd >= 0) {
        close(conn->fd);
        conn->fd = -1;
    }
}

static int rg_http_write_all(RGHttpConn *conn, const unsigned char *data, size_t n, int timeout_ms) {
    size_t off = 0;
    while (off < n) {
        int wrote;
        if (conn->ssl != NULL) {
            wrote = p_SSL_write(conn->ssl, data + off, (int) (n - off));
            if (wrote <= 0) {
                int why = p_SSL_get_error != NULL ? p_SSL_get_error(conn->ssl, wrote) : 0;
                if (why == 2) {
                    if (rg_http_wait(conn->fd, POLLIN, timeout_ms) <= 0) {
                        return 0;
                    }
                    continue;
                }
                if (why == 3) {
                    if (rg_http_wait(conn->fd, POLLOUT, timeout_ms) <= 0) {
                        return 0;
                    }
                    continue;
                }
                return 0;
            }
        } else {
            if (rg_http_wait(conn->fd, POLLOUT, timeout_ms) <= 0) {
                return 0;
            }
            wrote = (int) send(conn->fd, data + off, n - off, 0);
            if (wrote < 0) {
                if (errno == EINTR || errno == EAGAIN || errno == EWOULDBLOCK) {
                    continue;
                }
                return 0;
            }
        }
        off += (size_t) wrote;
    }
    return 1;
}

static int rg_http_read_some(RGHttpConn *conn, unsigned char *buf, size_t cap, int timeout_ms) {
    if (conn->ssl != NULL) {
        for (;;) {
            int got = p_SSL_read(conn->ssl, buf, (int) cap);
            if (got > 0) {
                return got;
            }
            {
                int why = p_SSL_get_error != NULL ? p_SSL_get_error(conn->ssl, got) : 0;
                if (why == 2) {
                    if (rg_http_wait(conn->fd, POLLIN, timeout_ms) <= 0) {
                        return -1;
                    }
                    continue;
                }
                if (why == 3) {
                    if (rg_http_wait(conn->fd, POLLOUT, timeout_ms) <= 0) {
                        return -1;
                    }
                    continue;
                }
                return 0;
            }
        }
    }
    for (;;) {
        ssize_t got;
        if (rg_http_wait(conn->fd, POLLIN, timeout_ms) <= 0) {
            return -1;
        }
        got = recv(conn->fd, buf, cap, 0);
        if (got < 0) {
            if (errno == EINTR || errno == EAGAIN || errno == EWOULDBLOCK) {
                continue;
            }
            return -1;
        }
        return (int) got;
    }
}

static int rg_http_buf_add(
        unsigned char **raw,
        size_t *raw_n,
        size_t *raw_cap,
        const unsigned char *data,
        size_t n,
        size_t limit,
        char *err,
        size_t err_n
) {
    unsigned char *grown;
    size_t next;
    if (*raw_n + n > limit) {
        snprintf(err, err_n, "http: response too large");
        return 0;
    }
    if (*raw_n + n + 1 > *raw_cap) {
        next = *raw_cap < 4096 ? 4096 : *raw_cap;
        while (next < *raw_n + n + 1) {
            next *= 2;
        }
        grown = (unsigned char *) realloc(*raw, next);
        if (grown == NULL) {
            snprintf(err, err_n, "http: out of memory");
            return 0;
        }
        *raw = grown;
        *raw_cap = next;
    }
    memcpy(*raw + *raw_n, data, n);
    *raw_n += n;
    (*raw)[*raw_n] = '\0';
    return 1;
}

static int rg_http_read_more(
        RGHttpConn *conn,
        int timeout_ms,
        unsigned char **raw,
        size_t *raw_n,
        size_t *raw_cap,
        size_t limit,
        char *err,
        size_t err_n
) {
    unsigned char tmp[4096];
    int got = rg_http_read_some(conn, tmp, sizeof(tmp), timeout_ms);
    if (got < 0) {
        snprintf(err, err_n, "http: timeout");
        return -1;
    }
    if (got == 0) {
        return 0;
    }
    if (!rg_http_buf_add(raw, raw_n, raw_cap, tmp, (size_t) got, limit, err, err_n)) {
        return -1;
    }
    return 1;
}

static size_t rg_http_header_end(const unsigned char *raw, size_t raw_n) {
    size_t i;
    if (raw == NULL) {
        return 0;
    }
    for (i = 0; i + 3 < raw_n; i++) {
        if (raw[i] == '\r' && raw[i + 1] == '\n' && raw[i + 2] == '\r' && raw[i + 3] == '\n') {
            return i + 4;
        }
    }
    return 0;
}

static int rg_http_read_response(
        RGHttpConn *conn,
        int timeout_ms,
        int *status,
        char **headers,
        unsigned char **body,
        size_t *body_len,
        char *location,
        size_t location_n,
        char *err,
        size_t err_n
) {
    unsigned char tmp[4096];
    unsigned char *raw = NULL;
    size_t raw_n = 0;
    size_t raw_cap = 0;
    size_t header_end = 0;
    int got;
    char *header_text;
    char *line;
    char *save;
    long content_length = -1;
    int chunked = 0;
    location[0] = '\0';
    while (header_end == 0) {
        got = rg_http_read_more(conn, timeout_ms, &raw, &raw_n, &raw_cap, RG_HTTP_MAX_HEADERS, err, err_n);
        if (got < 0) {
            free(raw);
            return 0;
        }
        if (got == 0) {
            break;
        }
        header_end = rg_http_header_end(raw, raw_n);
    }
    if (raw == NULL || header_end == 0) {
        free(raw);
        snprintf(err, err_n, "http: invalid response");
        return 0;
    }
    header_text = (char *) malloc(header_end + 1);
    if (header_text == NULL) {
        free(raw);
        snprintf(err, err_n, "http: out of memory");
        return 0;
    }
    memcpy(header_text, raw, header_end);
    header_text[header_end] = '\0';
    line = strtok_r(header_text, "\r\n", &save);
    if (line == NULL || strncmp(line, "HTTP/", 5) != 0) {
        free(header_text);
        free(raw);
        snprintf(err, err_n, "http: invalid response");
        return 0;
    }
    {
        char *sp = strchr(line, ' ');
        *status = sp != NULL ? atoi(sp + 1) : 0;
    }
    *headers = (char *) malloc(1);
    if (*headers == NULL) {
        free(header_text);
        free(raw);
        snprintf(err, err_n, "http: out of memory");
        return 0;
    }
    (*headers)[0] = '\0';
    {
        size_t hn = 0;
        size_t hcap = 1;
        while ((line = strtok_r(NULL, "\r\n", &save)) != NULL) {
            char *colon = strchr(line, ':');
            char *name;
            char *value;
            if (colon == NULL) {
                continue;
            }
            *colon = '\0';
            name = line;
            value = colon + 1;
            while (*value == ' ') {
                value++;
            }
            for (char *c = name; *c != '\0'; c++) {
                if (*c >= 'A' && *c <= 'Z') {
                    *c = (char) (*c - 'A' + 'a');
                }
            }
            if (strcmp(name, "content-length") == 0) {
                content_length = atol(value);
                if (content_length < 0 || (unsigned long) content_length > RG_HTTP_MAX_BODY) {
                    free(*headers);
                    *headers = NULL;
                    free(header_text);
                    free(raw);
                    snprintf(err, err_n, "http: response too large");
                    return 0;
                }
            } else if (strcmp(name, "transfer-encoding") == 0 && strstr(value, "chunked") != NULL) {
                chunked = 1;
            } else if (strcmp(name, "location") == 0) {
                snprintf(location, location_n, "%s", value);
            }
            /* rebuild header map text */
            {
                size_t add = strlen(name) + strlen(value) + 4;
                if (hn + add + 1 > hcap) {
                    size_t next = hcap < 64 ? 64 : hcap;
                    char *grown;
                    while (next < hn + add + 1) {
                        next *= 2;
                    }
                    grown = (char *) realloc(*headers, next);
                    if (grown == NULL) {
                        free(*headers);
                        *headers = NULL;
                        free(header_text);
                        free(raw);
                        snprintf(err, err_n, "http: out of memory");
                        return 0;
                    }
                    *headers = grown;
                    hcap = next;
                }
                hn += (size_t) snprintf(*headers + hn, hcap - hn, "%s: %s\n", name, value);
            }
        }
    }
    free(header_text);
    if (chunked) {
        unsigned char *decoded = NULL;
        size_t decoded_n = 0;
        size_t pos = header_end;
        for (;;) {
            size_t line_start = pos;
            size_t chunk = 0;
            while (pos + 1 < raw_n && !(raw[pos] == '\r' && raw[pos + 1] == '\n')) {
                pos++;
            }
            if (pos + 1 >= raw_n) {
                /* need more data */
                got = rg_http_read_some(conn, tmp, sizeof(tmp), timeout_ms);
                if (got <= 0) {
                    free(decoded);
                    free(*headers);
                    *headers = NULL;
                    free(raw);
                    snprintf(err, err_n, got < 0 ? "http: timeout" : "http: invalid chunked body");
                    return 0;
                }
                if (raw_n + (size_t) got + 1 > raw_cap) {
                    size_t next = raw_cap * 2;
                    unsigned char *grown = (unsigned char *) realloc(raw, next);
                    if (grown == NULL) {
                        free(decoded);
                        free(*headers);
                        *headers = NULL;
                        free(raw);
                        snprintf(err, err_n, "http: out of memory");
                        return 0;
                    }
                    raw = grown;
                    raw_cap = next;
                }
                memcpy(raw + raw_n, tmp, (size_t) got);
                raw_n += (size_t) got;
                continue;
            }
            if (pos - line_start > 16) {
                free(decoded);
                free(*headers);
                *headers = NULL;
                free(raw);
                snprintf(err, err_n, "http: invalid chunked body");
                return 0;
            }
            {
                char sizebuf[32];
                size_t slen = pos - line_start;
                memcpy(sizebuf, raw + line_start, slen);
                sizebuf[slen] = '\0';
                chunk = (size_t) strtoul(sizebuf, NULL, 16);
            }
            pos += 2;
            if (chunk == 0) {
                break;
            }
            if (chunk > RG_HTTP_MAX_BODY || decoded_n + chunk > RG_HTTP_MAX_BODY) {
                free(decoded);
                free(*headers);
                *headers = NULL;
                free(raw);
                snprintf(err, err_n, "http: response too large");
                return 0;
            }
            while (raw_n < pos + chunk + 2) {
                got = rg_http_read_some(conn, tmp, sizeof(tmp), timeout_ms);
                if (got <= 0) {
                    free(decoded);
                    free(*headers);
                    *headers = NULL;
                    free(raw);
                    snprintf(err, err_n, got < 0 ? "http: timeout" : "http: invalid chunked body");
                    return 0;
                }
                if (raw_n + (size_t) got > RG_HTTP_MAX_BODY + header_end + 65536) {
                    free(decoded);
                    free(*headers);
                    *headers = NULL;
                    free(raw);
                    snprintf(err, err_n, "http: response too large");
                    return 0;
                }
                if (raw_n + (size_t) got + 1 > raw_cap) {
                    size_t next = raw_cap * 2;
                    unsigned char *grown = (unsigned char *) realloc(raw, next);
                    if (grown == NULL) {
                        free(decoded);
                        free(*headers);
                        *headers = NULL;
                        free(raw);
                        snprintf(err, err_n, "http: out of memory");
                        return 0;
                    }
                    raw = grown;
                    raw_cap = next;
                }
                memcpy(raw + raw_n, tmp, (size_t) got);
                raw_n += (size_t) got;
            }
            if (decoded_n + chunk > RG_HTTP_MAX_BODY) {
                free(decoded);
                free(*headers);
                *headers = NULL;
                free(raw);
                snprintf(err, err_n, "http: response too large");
                return 0;
            }
            decoded = (unsigned char *) realloc(decoded, decoded_n + chunk);
            if (decoded == NULL) {
                free(*headers);
                *headers = NULL;
                free(raw);
                snprintf(err, err_n, "http: out of memory");
                return 0;
            }
            memcpy(decoded + decoded_n, raw + pos, chunk);
            decoded_n += chunk;
            pos += chunk + 2;
        }
        *body = decoded != NULL ? decoded : (unsigned char *) malloc(1);
        *body_len = decoded_n;
        free(raw);
        return 1;
    }
    if (content_length >= 0) {
        while (raw_n < header_end + (size_t) content_length) {
            got = rg_http_read_some(conn, tmp, sizeof(tmp), timeout_ms);
            if (got < 0) {
                free(*headers);
                *headers = NULL;
                free(raw);
                snprintf(err, err_n, "http: timeout");
                return 0;
            }
            if (got == 0) {
                break;
            }
            if (raw_n + (size_t) got > header_end + RG_HTTP_MAX_BODY) {
                free(*headers);
                *headers = NULL;
                free(raw);
                snprintf(err, err_n, "http: response too large");
                return 0;
            }
            if (raw_n + (size_t) got + 1 > raw_cap) {
                size_t next = raw_cap * 2;
                unsigned char *grown = (unsigned char *) realloc(raw, next);
                if (grown == NULL) {
                    free(*headers);
                    *headers = NULL;
                    free(raw);
                    snprintf(err, err_n, "http: out of memory");
                    return 0;
                }
                raw = grown;
                raw_cap = next;
            }
            memcpy(raw + raw_n, tmp, (size_t) got);
            raw_n += (size_t) got;
        }
        if (raw_n < header_end) {
            free(*headers);
            *headers = NULL;
            free(raw);
            snprintf(err, err_n, "http: invalid response");
            return 0;
        }
        *body_len = raw_n - header_end;
        if (content_length >= 0 && *body_len > (size_t) content_length) {
            *body_len = (size_t) content_length;
        }
    } else {
        while ((got = rg_http_read_some(conn, tmp, sizeof(tmp), timeout_ms)) > 0) {
            if (raw_n + (size_t) got > RG_HTTP_MAX_BODY + header_end) {
                free(*headers);
                *headers = NULL;
                free(raw);
                snprintf(err, err_n, "http: response too large");
                return 0;
            }
            if (raw_n + (size_t) got + 1 > raw_cap) {
                size_t next = raw_cap * 2;
                unsigned char *grown = (unsigned char *) realloc(raw, next);
                if (grown == NULL) {
                    free(*headers);
                    *headers = NULL;
                    free(raw);
                    snprintf(err, err_n, "http: out of memory");
                    return 0;
                }
                raw = grown;
                raw_cap = next;
            }
            memcpy(raw + raw_n, tmp, (size_t) got);
            raw_n += (size_t) got;
        }
        *body_len = raw_n > header_end ? raw_n - header_end : 0;
    }
    *body = (unsigned char *) malloc(*body_len > 0 ? *body_len : 1);
    if (*body == NULL) {
        free(*headers);
        *headers = NULL;
        free(raw);
        snprintf(err, err_n, "http: out of memory");
        return 0;
    }
    if (*body_len > 0) {
        memcpy(*body, raw + header_end, *body_len);
    }
    free(raw);
    return 1;
}

static int rg_http_req_add(char *buf, size_t cap, int *n, const char *fmt, ...) {
    va_list ap;
    int wrote;
    if (buf == NULL || n == NULL || *n < 0 || (size_t) *n >= cap) {
        return 0;
    }
    va_start(ap, fmt);
    wrote = vsnprintf(buf + *n, cap - (size_t) *n, fmt, ap);
    va_end(ap);
    if (wrote < 0 || (size_t) wrote >= cap - (size_t) *n) {
        return 0;
    }
    *n += wrote;
    return 1;
}

static int rg_http_header_forbidden(const char *line) {
    const char *colon;
    size_t nlen;
    if (line == NULL) {
        return 1;
    }
    if (strchr(line, '\r') != NULL) {
        return 1;
    }
    colon = strchr(line, ':');
    if (colon == NULL || colon == line) {
        return 1;
    }
    nlen = (size_t) (colon - line);
    return nlen == 0;
}

static int rg_http_header_is_cred(const char *line) {
    const char *colon = strchr(line, ':');
    size_t nlen;
    char name[64];
    size_t i;
    if (colon == NULL) {
        return 0;
    }
    nlen = (size_t) (colon - line);
    if (nlen >= sizeof(name)) {
        nlen = sizeof(name) - 1;
    }
    for (i = 0; i < nlen; i++) {
        char c = line[i];
        if (c >= 'A' && c <= 'Z') {
            c = (char) (c - 'A' + 'a');
        }
        name[i] = c;
    }
    name[nlen] = '\0';
    return strcmp(name, "authorization") == 0 || strcmp(name, "cookie") == 0
            || strcmp(name, "proxy-authorization") == 0;
}

static char *rg_http_strip_creds(const char *header_lines) {
    char *out;
    size_t n = 0;
    size_t cap = 64;
    const char *line;
    if (header_lines == NULL) {
        return rg_http_strdup("");
    }
    out = (char *) malloc(cap);
    if (out == NULL) {
        return NULL;
    }
    out[0] = '\0';
    line = header_lines;
    while (*line != '\0') {
        const char *nl = strchr(line, '\n');
        size_t len = nl != NULL ? (size_t) (nl - line) : strlen(line);
        if (len > 0) {
            char tmp[1024];
            if (len >= sizeof(tmp)) {
                len = sizeof(tmp) - 1;
            }
            memcpy(tmp, line, len);
            tmp[len] = '\0';
            if (!rg_http_header_is_cred(tmp)) {
                size_t need = n + len + 2;
                if (need > cap) {
                    char *grown;
                    while (cap < need) {
                        cap *= 2;
                    }
                    grown = (char *) realloc(out, cap);
                    if (grown == NULL) {
                        free(out);
                        return NULL;
                    }
                    out = grown;
                }
                memcpy(out + n, tmp, len);
                n += len;
                out[n++] = '\n';
                out[n] = '\0';
            }
        }
        if (nl == NULL) {
            break;
        }
        line = nl + 1;
    }
    return out;
}

static int rg_http_same_origin(const char *a, const char *b) {
    RGHttpUrl left;
    RGHttpUrl right;
    if (!rg_http_parse_url(a, &left) || !rg_http_parse_url(b, &right)) {
        return 0;
    }
    return left.https == right.https && left.port == right.port && strcasecmp(left.host, right.host) == 0;
}

static void rg_http_resolve_redirect(const char *current, const char *location, char *out, size_t n) {
    if (strncmp(location, "http://", 7) == 0 || strncmp(location, "https://", 8) == 0) {
        snprintf(out, n, "%s", location);
        return;
    }
    {
        RGHttpUrl parsed;
        if (!rg_http_parse_url(current, &parsed)) {
            snprintf(out, n, "%s", location);
            return;
        }
        if (location[0] == '/') {
            snprintf(out, n, "%s://%s:%d%s", parsed.https ? "https" : "http", parsed.host, parsed.port, location);
        } else {
            snprintf(out, n, "%s://%s:%d/%s", parsed.https ? "https" : "http", parsed.host, parsed.port, location);
        }
    }
}

void rg_http_exchange(
    const char *method,
    const char *url,
    const char *header_lines,
    const unsigned char *body,
    size_t body_len,
    int timeout_ms,
    RGHttpResult *out
) {
    char current[4096];
    char verb[32];
    char *owned_headers = NULL;
    const char *send_headers = header_lines;
    int redirects = 0;
    if (out == NULL) {
        return;
    }
    memset(out, 0, sizeof(*out));
    if (method == NULL || url == NULL) {
        rg_http_set_error(out, "http: invalid request");
        return;
    }
    if (timeout_ms <= 0) {
        timeout_ms = 30000;
    }
    snprintf(current, sizeof(current), "%s", url);
    snprintf(verb, sizeof(verb), "%s", method);
    for (;;) {
        RGHttpUrl parsed;
        RGHttpConn conn;
        char err[256];
        char req_head[8192];
        int status = 0;
        char *headers = NULL;
        unsigned char *resp_body = NULL;
        size_t resp_len = 0;
        char location[2048];
        int n;
        if (!rg_http_parse_url(current, &parsed)) {
            free(owned_headers);
            rg_http_set_error(out, "http: invalid URL");
            return;
        }
        if (!rg_http_connect(&parsed, timeout_ms, &conn, err, sizeof(err))) {
            free(owned_headers);
            rg_http_set_error(out, err);
            return;
        }
        {
            char host_header[320];
            int default_port = parsed.https ? 443 : 80;
            if (strchr(parsed.host, ':') != NULL) {
                if (parsed.port != default_port) {
                    snprintf(host_header, sizeof(host_header), "[%s]:%d", parsed.host, parsed.port);
                } else {
                    snprintf(host_header, sizeof(host_header), "[%s]", parsed.host);
                }
            } else if (parsed.port != default_port) {
                snprintf(host_header, sizeof(host_header), "%s:%d", parsed.host, parsed.port);
            } else {
                snprintf(host_header, sizeof(host_header), "%s", parsed.host);
            }
            n = 0;
            if (!rg_http_req_add(req_head, sizeof(req_head), &n,
                        "%s %s HTTP/1.1\r\nHost: %s\r\nConnection: close\r\n", verb, parsed.path, host_header)) {
                rg_http_close(&conn);
                free(owned_headers);
                rg_http_set_error(out, "http: request headers too large");
                return;
            }
        }
        if (send_headers != NULL) {
            const char *line = send_headers;
            while (*line != '\0') {
                const char *nl = strchr(line, '\n');
                size_t len = nl != NULL ? (size_t) (nl - line) : strlen(line);
                if (len > 0) {
                    char one[1024];
                    if (len >= sizeof(one)) {
                        rg_http_close(&conn);
                        free(owned_headers);
                        rg_http_set_error(out, "http: request headers too large");
                        return;
                    }
                    memcpy(one, line, len);
                    one[len] = '\0';
                    if (rg_http_header_forbidden(one)
                            || !rg_http_req_add(req_head, sizeof(req_head), &n, "%s\r\n", one)) {
                        rg_http_close(&conn);
                        free(owned_headers);
                        rg_http_set_error(out, rg_http_header_forbidden(one) ? "http: invalid header"
                                : "http: request headers too large");
                        return;
                    }
                }
                if (nl == NULL) {
                    break;
                }
                line = nl + 1;
            }
        }
        if (body_len > 0
                && !rg_http_req_add(req_head, sizeof(req_head), &n, "Content-Length: %zu\r\n", body_len)) {
            rg_http_close(&conn);
            free(owned_headers);
            rg_http_set_error(out, "http: request headers too large");
            return;
        }
        if (!rg_http_req_add(req_head, sizeof(req_head), &n, "\r\n")) {
            rg_http_close(&conn);
            free(owned_headers);
            rg_http_set_error(out, "http: request headers too large");
            return;
        }
        if (!rg_http_write_all(&conn, (unsigned char *) req_head, (size_t) n, timeout_ms)
                || (body_len > 0 && !rg_http_write_all(&conn, body, body_len, timeout_ms))) {
            rg_http_close(&conn);
            free(owned_headers);
            rg_http_set_error(out, "http: write failed");
            return;
        }
        if (!rg_http_read_response(&conn, timeout_ms, &status, &headers, &resp_body, &resp_len, location,
                    sizeof(location), err, sizeof(err))) {
            rg_http_close(&conn);
            free(owned_headers);
            rg_http_set_error(out, err);
            return;
        }
        rg_http_close(&conn);
        if ((status == 301 || status == 302 || status == 303 || status == 307 || status == 308)
                && location[0] != '\0' && redirects < RG_HTTP_MAX_REDIRECTS) {
            char next[4096];
            rg_http_resolve_redirect(current, location, next, sizeof(next));
            if (strncmp(next, "http://", 7) != 0 && strncmp(next, "https://", 8) != 0) {
                free(headers);
                free(resp_body);
                free(owned_headers);
                rg_http_set_error(out, "http: invalid redirect");
                return;
            }
            if (strncmp(current, "https://", 8) == 0 && strncmp(next, "http://", 7) == 0) {
                free(headers);
                free(resp_body);
                free(owned_headers);
                rg_http_set_error(out, "http: refused HTTPS redirect to HTTP");
                return;
            }
            if (!rg_http_same_origin(current, next)) {
                char *stripped = rg_http_strip_creds(send_headers);
                free(owned_headers);
                owned_headers = stripped;
                send_headers = owned_headers;
            }
            snprintf(current, sizeof(current), "%s", next);
            if (status == 303) {
                snprintf(verb, sizeof(verb), "GET");
                body = NULL;
                body_len = 0;
            }
            free(headers);
            free(resp_body);
            redirects++;
            continue;
        }
        free(owned_headers);
        out->status = status;
        out->headers = headers;
        out->body = resp_body;
        out->body_len = resp_len;
        return;
    }
}

#endif
