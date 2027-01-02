/* Shared std.ui platform services for LLVM-native builds.
 * Included from host_ui.c after the window backend section. */

static const char *rg_plat_appearance(void);

#define RG_APPEAR_MAX 16
static RGValue g_appear_handlers[RG_APPEAR_MAX];
static int32_t g_appear_n;
static char g_appear_last[16];

static void rg_plat_on_appearance(RGValue *handler) {
    if (handler == NULL || handler->kind != RG_FN || g_appear_n >= RG_APPEAR_MAX) {
        return;
    }
    if (g_appear_last[0] == '\0') {
        strncpy(g_appear_last, rg_plat_appearance(), sizeof(g_appear_last) - 1);
    }
    rg_copy(&g_appear_handlers[g_appear_n], handler);
    g_appear_n++;
}

static void rg_plat_poll_appearance(void) {
    const char *next = rg_plat_appearance();
    int32_t i;
    if (g_appear_last[0] == '\0') {
        strncpy(g_appear_last, next, sizeof(g_appear_last) - 1);
        return;
    }
    if (strcmp(g_appear_last, next) == 0) {
        return;
    }
    strncpy(g_appear_last, next, sizeof(g_appear_last) - 1);
    for (i = 0; i < g_appear_n; i++) {
        RGValue out;
        RGValue *base = (RGValue *) calloc(2, sizeof(RGValue));
        if (base == NULL) {
            rg_die("out of memory");
        }
        memset(&out, 0, sizeof(out));
        rg_copy(&base[0], &g_appear_handlers[i]);
        rg_set_string(&base[1], next);
        rg_call_val(&out, base, 2);
        rg_drop(&base[0]);
        rg_drop(&base[1]);
        rg_drop(&out);
        free(base);
    }
}

static int32_t rg_plat_headless(void) {
    return rg_ui_forced_headless();
}

static int32_t rg_plat_run(const char *cmd, char *out, size_t cap) {
    char quiet[1200];
    FILE *pipe;
#ifdef _WIN32
    snprintf(quiet, sizeof(quiet), "%s 2>nul", cmd);
    pipe = _popen(quiet, "r");
#else
    snprintf(quiet, sizeof(quiet), "%s 2>/dev/null", cmd);
    pipe = popen(quiet, "r");
#endif
    size_t n = 0;
    int status;
    if (pipe == NULL) {
        return 0;
    }
    if (out != NULL && cap > 0) {
        n = fread(out, 1, cap - 1, pipe);
        out[n] = '\0';
        while (n > 0 && (out[n - 1] == '\n' || out[n - 1] == '\r')) {
            out[--n] = '\0';
        }
    }
#ifdef _WIN32
    status = _pclose(pipe);
#else
    status = pclose(pipe);
#endif
    return status == 0;
}

static const char *rg_plat_appearance(void) {
    const char *forced = getenv("RG_UI_APPEARANCE");
    if (forced != NULL && forced[0] != '\0') {
        return strcmp(forced, "dark") == 0 ? "dark" : "light";
    }
#if defined(_WIN32)
    {
        char buf[256];
        if (rg_plat_run("reg query HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize /v AppsUseLightTheme", buf, sizeof(buf))
                && strstr(buf, "0x0") != NULL) {
            return "dark";
        }
    }
#elif defined(__APPLE__) && !RG_MOBILE
    {
        char buf[64];
        if (rg_plat_run("defaults read -g AppleInterfaceStyle", buf, sizeof(buf))
                && strcmp(buf, "Dark") == 0) {
            return "dark";
        }
    }
#elif !RG_MOBILE
    {
        char buf[128];
        if (rg_plat_run("gsettings get org.gnome.desktop.interface color-scheme", buf, sizeof(buf))
                && strstr(buf, "dark") != NULL) {
            return "dark";
        }
    }
#endif
    return "light";
}

static int32_t rg_plat_dialog_supported(void) {
    const char *forced = getenv("RG_UI_DIALOG_PATH");
    if (forced != NULL && forced[0] != '\0') {
        return 1;
    }
    if (rg_plat_headless()) {
        return 0;
    }
#if defined(_WIN32) || (defined(__APPLE__) && !RG_MOBILE)
    return 1;
#elif !RG_MOBILE
    return rg_plat_run("zenity --version", NULL, 0) || rg_plat_run("kdialog --version", NULL, 0);
#else
    return 0;
#endif
}

static int32_t rg_plat_notify_supported(void) {
    if (rg_plat_headless()) {
        return 0;
    }
#if defined(_WIN32) || (defined(__APPLE__) && !RG_MOBILE)
    return 1;
#elif !RG_MOBILE
    return rg_plat_run("notify-send --version", NULL, 0);
#else
    return 0;
#endif
}

static void rg_plat_throw(const char *message) {
    RGValue err;
    memset(&err, 0, sizeof(err));
    rg_set_string(&err, message);
    rg_throw(&err);
}

static void rg_plat_dialog(RGValue *dest, const char *title, const char *suggested, int32_t save) {
    const char *forced = getenv("RG_UI_DIALOG_PATH");
    char cmd[1024];
    char out[1024];
    (void) suggested;
    if (forced != NULL && forced[0] != '\0') {
        rg_set_string(dest, forced);
        return;
    }
    if (!rg_plat_dialog_supported()
            || (forced == NULL && strcmp(rg_ui_active_backend()->name, "none") == 0
                    && (getenv("RG_UI_DIALOG_PATH") == NULL || getenv("RG_UI_DIALOG_PATH")[0] == '\0'))) {
        rg_plat_throw("file dialogs are not available");
        return;
    }
#if defined(__APPLE__) && !RG_MOBILE
    if (save) {
        snprintf(cmd, sizeof(cmd),
                "osascript -e 'POSIX path of (choose file name with prompt \"%s\" default name \"%s\")'",
                title, suggested == NULL ? "" : suggested);
    } else {
        snprintf(cmd, sizeof(cmd), "osascript -e 'POSIX path of (choose file with prompt \"%s\")'", title);
    }
    if (!rg_plat_run(cmd, out, sizeof(out))) {
        rg_set_string(dest, "");
        return;
    }
    rg_set_string(dest, out);
#elif !defined(_WIN32) && !RG_MOBILE
    if (rg_plat_run("zenity --version", NULL, 0)) {
        if (save) {
            snprintf(cmd, sizeof(cmd), "zenity --file-selection --save --title \"%s\" --filename \"%s\"",
                    title, suggested == NULL ? "" : suggested);
        } else {
            snprintf(cmd, sizeof(cmd), "zenity --file-selection --title \"%s\"", title);
        }
    } else {
        snprintf(cmd, sizeof(cmd), "kdialog --getopenfilename . \"%s\"", title);
    }
    if (!rg_plat_run(cmd, out, sizeof(out))) {
        rg_set_string(dest, "");
        return;
    }
    rg_set_string(dest, out);
#else
    snprintf(cmd, sizeof(cmd),
            "powershell -NoProfile -Command \"Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.%s; $d.Title = '%s'; if ($d.ShowDialog() -eq 'OK') { $d.FileName }\"",
            save ? "SaveFileDialog" : "OpenFileDialog", title);
    if (!rg_plat_run(cmd, out, sizeof(out))) {
        rg_set_string(dest, "");
        return;
    }
    rg_set_string(dest, out);
#endif
}

static void rg_plat_notify(const char *title, const char *body) {
    char cmd[1024];
    if (!rg_plat_notify_supported() || strcmp(rg_ui_active_backend()->name, "none") == 0) {
        rg_plat_throw("notifications are not available");
        return;
    }
#if defined(__APPLE__) && !RG_MOBILE
    snprintf(cmd, sizeof(cmd), "osascript -e 'display notification \"%s\" with title \"%s\"'", body, title);
#elif defined(_WIN32)
    snprintf(cmd, sizeof(cmd),
            "powershell -NoProfile -Command \"[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null\"");
    (void) body;
#else
    snprintf(cmd, sizeof(cmd), "notify-send \"%s\" \"%s\"", title, body);
#endif
    if (!rg_plat_run(cmd, NULL, 0)) {
        rg_plat_throw("notifications are not available");
    }
}
