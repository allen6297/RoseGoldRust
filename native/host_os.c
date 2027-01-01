/* Host calls for __os and __sys. Included from runtime.c after the sandbox helpers. */

#include "rg_mobile.h"

#if defined(__APPLE__)
/* Declared here so sys/sysctl.h does not pull in token_t and clash with tomlc99. */
extern int sysctlbyname(const char *, void *, size_t *, void *, size_t);
#endif

#ifndef RG_VERSION
#define RG_VERSION "0.1.0"
#endif

static const char *rg_os_platform(void) {
#if defined(_WIN32)
    return "windows";
#elif RG_MOBILE
    return RG_MOBILE_OS;
#elif defined(__APPLE__)
    return "macos";
#elif defined(__linux__)
    return "linux";
#else
    return "unknown";
#endif
}

static const char *rg_os_arch(void) {
#if defined(_M_X64) || defined(__x86_64__)
    return "x86_64";
#elif defined(_M_ARM64) || defined(__aarch64__)
    return "aarch64";
#elif defined(_M_IX86) || defined(__i386__)
    return "x86";
#elif defined(__arm__) || defined(_M_ARM)
    return "arm";
#else
    return "unknown";
#endif
}

static void rg_os_need(int32_t argc, int32_t expect, const char *who) {
    if (argc != expect) {
        char msg[128];
        snprintf(msg, sizeof(msg), "%s takes %d argument%s", who, expect, expect == 1 ? "" : "s");
        rg_fail(msg);
    }
}

static void rg_os_throw(const char *msg) {
    rg_throw_str(msg);
}

static char *rg_os_slashes(const char *path) {
    char *out = rg_strdup(path != NULL ? path : "");
    char *p;
    for (p = out; *p != '\0'; p++) {
        if (*p == '\\') {
            *p = '/';
        }
    }
    return out;
}

static void rg_os_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    if (strcmp(name, "platform") == 0) {
        rg_os_need(argc, 0, "__os.platform");
        rg_set_string(dest, rg_os_platform());
        return;
    }
    if (strcmp(name, "arch") == 0) {
        rg_os_need(argc, 0, "__os.arch");
        rg_set_string(dest, rg_os_arch());
        return;
    }
    if (strcmp(name, "family") == 0) {
        rg_os_need(argc, 0, "__os.family");
#if defined(_WIN32)
        rg_set_string(dest, "windows");
#else
        rg_set_string(dest, "unix");
#endif
        return;
    }
    if (strcmp(name, "line_sep") == 0) {
        rg_os_need(argc, 0, "__os.line_sep");
#if defined(_WIN32)
        rg_set_string(dest, "\r\n");
#else
        rg_set_string(dest, "\n");
#endif
        return;
    }
    if (strcmp(name, "path_sep") == 0) {
        rg_os_need(argc, 0, "__os.path_sep");
#if defined(_WIN32)
        rg_set_string(dest, "\\");
#else
        rg_set_string(dest, "/");
#endif
        return;
    }
    if (strcmp(name, "exe_suffix") == 0) {
        rg_os_need(argc, 0, "__os.exe_suffix");
#if defined(_WIN32)
        rg_set_string(dest, ".exe");
#else
        rg_set_string(dest, "");
#endif
        return;
    }
    if (strcmp(name, "hostname") == 0) {
        char buf[256];
        rg_os_need(argc, 0, "__os.hostname");
        buf[0] = '\0';
#if defined(_WIN32)
        {
            DWORD n = (DWORD) sizeof(buf);
            if (!GetComputerNameA(buf, &n)) {
                buf[0] = '\0';
            }
        }
#else
        if (gethostname(buf, sizeof(buf)) != 0) {
            buf[0] = '\0';
        }
        buf[sizeof(buf) - 1] = '\0';
#endif
        rg_set_string(dest, buf);
        return;
    }
    if (strcmp(name, "username") == 0) {
        const char *user;
        rg_os_need(argc, 0, "__os.username");
        user = getenv("USER");
        if (user == NULL) {
            user = getenv("USERNAME");
        }
        if (user == NULL) {
            user = getenv("LOGNAME");
        }
        rg_set_string(dest, user != NULL ? user : "");
        return;
    }
    if (strcmp(name, "home_dir") == 0) {
        const char *home;
        char *norm;
        rg_os_need(argc, 0, "__os.home_dir");
        home = getenv("HOME");
        if (home == NULL) {
            home = getenv("USERPROFILE");
        }
        norm = rg_os_slashes(home != NULL ? home : "");
        rg_set_string_take(dest, norm);
        return;
    }
    if (strcmp(name, "temp_dir") == 0) {
        char *norm;
        rg_os_need(argc, 0, "__os.temp_dir");
#if defined(_WIN32)
        {
            char buf[MAX_PATH];
            DWORD n = GetTempPathA((DWORD) sizeof(buf), buf);
            if (n == 0 || n >= sizeof(buf)) {
                rg_set_string(dest, "");
                return;
            }
            norm = rg_os_slashes(buf);
        }
#else
        {
            const char *tmp = getenv("TMPDIR");
            norm = rg_os_slashes(tmp != NULL && tmp[0] != '\0' ? tmp : "/tmp");
        }
#endif
        rg_set_string_take(dest, norm);
        return;
    }
    if (strcmp(name, "cpu_count") == 0) {
        rg_os_need(argc, 0, "__os.cpu_count");
#if defined(_WIN32)
        {
            SYSTEM_INFO info;
            GetSystemInfo(&info);
            rg_set_int(dest, info.dwNumberOfProcessors > 0 ? (int64_t) info.dwNumberOfProcessors : 1);
        }
#elif defined(__APPLE__)
        {
            int n = 1;
            size_t len = sizeof(n);
            if (sysctlbyname("hw.logicalcpu", &n, &len, NULL, 0) != 0 || n < 1) {
                n = 1;
            }
            rg_set_int(dest, (int64_t) n);
        }
#else
        {
            long n = 1;
#ifdef _SC_NPROCESSORS_ONLN
            n = sysconf(_SC_NPROCESSORS_ONLN);
#endif
            rg_set_int(dest, n > 0 ? (int64_t) n : 1);
        }
#endif
        return;
    }
    if (strcmp(name, "pid") == 0) {
        rg_os_need(argc, 0, "__os.pid");
#if defined(_WIN32)
        rg_set_int(dest, (int64_t) GetCurrentProcessId());
#else
        rg_set_int(dest, (int64_t) getpid());
#endif
        return;
    }
    if (strcmp(name, "cwd") == 0) {
        char buf[RG_PATH_MAX];
        char *norm;
        rg_os_need(argc, 0, "__os.cwd");
        if (rg_cwd(buf, (int) sizeof(buf)) == NULL) {
            rg_os_throw("os.cwd failed");
            return;
        }
        norm = rg_os_slashes(buf);
        rg_set_string_take(dest, norm);
        return;
    }
    if (strcmp(name, "chdir") == 0) {
        const char *path;
        rg_os_need(argc, 1, "__os.chdir");
        /* Freeze the I/O sandbox at the directory from process start, matching the interpreter. */
        (void) rg_sandbox_root();
        path = rg_arg_str(args, 0, argc, "__os.chdir");
#if defined(_WIN32)
        if (_chdir(path) != 0) {
#else
        if (chdir(path) != 0) {
#endif
            rg_os_throw("os.chdir failed");
            return;
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "set_env") == 0) {
        const char *key;
        const char *value;
        rg_os_need(argc, 2, "__os.set_env");
        key = rg_arg_str(args, 0, argc, "__os.set_env");
        value = rg_arg_str(args, 1, argc, "__os.set_env");
        if (key[0] == '\0' || strchr(key, '=') != NULL) {
            rg_os_throw("os.set_env invalid name or value");
            return;
        }
#if defined(_WIN32)
        if (!SetEnvironmentVariableA(key, value)) {
            rg_os_throw("os.set_env failed");
            return;
        }
#else
        if (setenv(key, value, 1) != 0) {
            rg_os_throw("os.set_env failed");
            return;
        }
#endif
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "remove_env") == 0) {
        const char *key;
        rg_os_need(argc, 1, "__os.remove_env");
        key = rg_arg_str(args, 0, argc, "__os.remove_env");
        if (key[0] == '\0' || strchr(key, '=') != NULL) {
            rg_os_throw("os.remove_env invalid name");
            return;
        }
#if defined(_WIN32)
        SetEnvironmentVariableA(key, NULL);
#else
        unsetenv(key);
#endif
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "env") == 0) {
        RGMap *map = rg_alloc_map(8);
        rg_os_need(argc, 0, "__os.env");
#if defined(_WIN32)
        {
            LPCH block = GetEnvironmentStringsA();
            LPCH cur = block;
            if (block != NULL) {
                while (*cur != '\0') {
                    char *eq = strchr(cur, '=');
                    if (eq != NULL && eq != cur) {
                        RGValue val;
                        memset(&val, 0, sizeof(val));
                        *eq = '\0';
                        rg_set_string(&val, eq + 1);
                        rg_map_put(map, cur, &val);
                        rg_drop(&val);
                        *eq = '=';
                    }
                    cur += strlen(cur) + 1;
                }
                FreeEnvironmentStringsA(block);
            }
        }
#else
        {
            extern char **environ;
            char **cur = environ;
            if (cur != NULL) {
                for (; *cur != NULL; cur++) {
                    char *eq = strchr(*cur, '=');
                    if (eq != NULL && eq != *cur) {
                        RGValue val;
                        char *key = rg_strdup(*cur);
                        memset(&val, 0, sizeof(val));
                        key[eq - *cur] = '\0';
                        rg_set_string(&val, eq + 1);
                        rg_map_put(map, key, &val);
                        rg_drop(&val);
                        free(key);
                    }
                }
            }
        }
#endif
        rg_set_map(dest, map);
        return;
    }
    if (strcmp(name, "exit") == 0) {
        int64_t code;
        rg_os_need(argc, 1, "__os.exit");
        if (args == NULL || args[0].kind != RG_INT) {
            rg_fail("__os.exit code must be Int");
            return;
        }
        code = args[0].i;
        fflush(stdout);
        fflush(stderr);
        exit((int) code);
    }
    if (strcmp(name, "is_file") == 0 || strcmp(name, "is_dir") == 0 || strcmp(name, "mkdir") == 0
            || strcmp(name, "metadata") == 0) {
        const char *raw;
        char *path;
        rg_os_need(argc, 1, name);
        raw = rg_arg_str(args, 0, argc, name);
        path = rg_sandbox_path(raw);
        if (path == NULL) {
            return;
        }
        if (strcmp(name, "is_file") == 0 || strcmp(name, "is_dir") == 0) {
            int yes = 0;
#if defined(_WIN32)
            DWORD attr = GetFileAttributesA(path);
            if (attr != INVALID_FILE_ATTRIBUTES) {
                yes = strcmp(name, "is_dir") == 0
                    ? (attr & FILE_ATTRIBUTE_DIRECTORY) != 0
                    : (attr & FILE_ATTRIBUTE_DIRECTORY) == 0;
            }
#else
            struct stat st;
            if (stat(path, &st) == 0) {
                yes = strcmp(name, "is_dir") == 0 ? S_ISDIR(st.st_mode) : S_ISREG(st.st_mode);
            }
#endif
            rg_set_bool(dest, yes);
        } else if (strcmp(name, "mkdir") == 0) {
            if (rg_mkdir_one(path) != 0) {
                free(path);
                rg_os_throw("os.mkdir failed");
                return;
            }
            rg_set_void(dest);
        } else {
            RGMap *map = rg_alloc_map(4);
            RGValue size;
            RGValue modified;
            int64_t bytes = 0;
            int64_t ms = 0;
            memset(&size, 0, sizeof(size));
            memset(&modified, 0, sizeof(modified));
#if defined(_WIN32)
            {
                WIN32_FILE_ATTRIBUTE_DATA data;
                if (!GetFileAttributesExA(path, GetFileExInfoStandard, &data)) {
                    free(path);
                    rg_os_throw("os.metadata failed");
                    return;
                }
                bytes = ((int64_t) data.nFileSizeHigh << 32) | (int64_t) data.nFileSizeLow;
                {
                    ULARGE_INTEGER stamp;
                    stamp.LowPart = data.ftLastWriteTime.dwLowDateTime;
                    stamp.HighPart = data.ftLastWriteTime.dwHighDateTime;
                    ms = (int64_t) ((stamp.QuadPart - 116444736000000000ULL) / 10000ULL);
                }
            }
#else
            {
                struct stat st;
                if (stat(path, &st) != 0) {
                    free(path);
                    rg_os_throw("os.metadata failed");
                    return;
                }
                bytes = (int64_t) st.st_size;
                ms = (int64_t) st.st_mtime * 1000;
            }
#endif
            rg_set_int(&size, bytes);
            rg_set_int(&modified, ms);
            rg_map_put(map, "size", &size);
            rg_map_put(map, "modified_ms", &modified);
            rg_set_map(dest, map);
        }
        free(path);
        return;
    }
    rg_fail("unknown function __os");
}

static void rg_sys_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    (void) args;
    if (argc != 0) {
        char msg[128];
        snprintf(msg, sizeof(msg), "__sys.%s takes 0 arguments", name);
        rg_fail(msg);
        return;
    }
    if (strcmp(name, "version") == 0) {
        rg_set_string(dest, RG_VERSION);
        return;
    }
    if (strcmp(name, "backend") == 0) {
        rg_set_string(dest, "llvm");
        return;
    }
    if (strcmp(name, "flush") == 0 || strcmp(name, "flush_err") == 0) {
        fflush(stdout);
        fflush(stderr);
        rg_set_void(dest);
        return;
    }
    rg_fail("unknown function __sys");
}
