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

#ifndef _WIN32
#include <fcntl.h>
#include <sys/wait.h>
#include <unistd.h>
#endif

static void rg_plat_apple_escape(const char *in, char *out, size_t cap) {
    size_t n = 0;
    if (out == NULL || cap == 0) {
        return;
    }
    if (in == NULL) {
        out[0] = '\0';
        return;
    }
    while (*in != '\0' && n + 2 < cap) {
        if (*in == '\\' || *in == '"') {
            out[n++] = '\\';
        }
        if (*in == '\n' || *in == '\r') {
            out[n++] = ' ';
            in++;
            continue;
        }
        out[n++] = *in++;
    }
    out[n] = '\0';
}

static int32_t rg_plat_exec(char *const argv[], char *out, size_t cap) {
#ifdef _WIN32
    (void) argv;
    (void) out;
    (void) cap;
    return 0;
#else
    int fds[2];
    pid_t pid;
    size_t n = 0;
    int status = 0;
    if (argv == NULL || argv[0] == NULL || pipe(fds) != 0) {
        return 0;
    }
    pid = fork();
    if (pid < 0) {
        close(fds[0]);
        close(fds[1]);
        return 0;
    }
    if (pid == 0) {
        int quiet = open("/dev/null", O_WRONLY);
        dup2(fds[1], STDOUT_FILENO);
        if (quiet >= 0) {
            dup2(quiet, STDERR_FILENO);
            close(quiet);
        }
        close(fds[0]);
        close(fds[1]);
        execvp(argv[0], argv);
        _exit(127);
    }
    close(fds[1]);
    if (out != NULL && cap > 0) {
        ssize_t got;
        while (n + 1 < cap && (got = read(fds[0], out + n, cap - 1 - n)) > 0) {
            n += (size_t) got;
        }
        out[n] = '\0';
        while (n > 0 && (out[n - 1] == '\n' || out[n - 1] == '\r')) {
            out[--n] = '\0';
        }
    } else {
        char sink[256];
        while (read(fds[0], sink, sizeof(sink)) > 0) {
        }
    }
    close(fds[0]);
    if (waitpid(pid, &status, 0) < 0) {
        return 0;
    }
    return WIFEXITED(status) && WEXITSTATUS(status) == 0;
#endif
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
    {
        char safe_title[256];
        char safe_name[256];
        char script[768];
        char *args[4];
        rg_plat_apple_escape(title, safe_title, sizeof(safe_title));
        rg_plat_apple_escape(suggested == NULL ? "" : suggested, safe_name, sizeof(safe_name));
        if (save) {
            snprintf(script, sizeof(script),
                    "POSIX path of (choose file name with prompt \"%s\" default name \"%s\")",
                    safe_title, safe_name);
        } else {
            snprintf(script, sizeof(script), "POSIX path of (choose file with prompt \"%s\")", safe_title);
        }
        args[0] = "osascript";
        args[1] = "-e";
        args[2] = script;
        args[3] = NULL;
        if (!rg_plat_exec(args, out, sizeof(out))) {
            rg_set_string(dest, "");
            return;
        }
        rg_set_string(dest, out);
    }
#elif !defined(_WIN32) && !RG_MOBILE
    {
        char *zenity_open[] = {"zenity", "--file-selection", "--title", (char *) title, NULL};
        char *zenity_save[] = {"zenity", "--file-selection", "--save", "--title", (char *) title,
                "--filename", (char *) (suggested == NULL ? "" : suggested), NULL};
        char *kdialog_open[] = {"kdialog", "--getopenfilename", ".", (char *) title, NULL};
        char *kdialog_save[] = {"kdialog", "--getsavefilename", (char *) (suggested == NULL ? "" : suggested),
                (char *) title, NULL};
        char **args = NULL;
        if (rg_plat_run("zenity --version", NULL, 0)) {
            args = save ? zenity_save : zenity_open;
        } else {
            args = save ? kdialog_save : kdialog_open;
        }
        if (!rg_plat_exec(args, out, sizeof(out))) {
            rg_set_string(dest, "");
            return;
        }
        rg_set_string(dest, out);
    }
#elif defined(_WIN32)
    SetEnvironmentVariableA("RG_UI_DIALOG_TITLE", title == NULL ? "" : title);
    SetEnvironmentVariableA("RG_UI_DIALOG_NAME", suggested == NULL ? "" : suggested);
    if (save) {
        snprintf(cmd, sizeof(cmd),
                "powershell -NoProfile -Command \"Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.SaveFileDialog; $d.Title = $env:RG_UI_DIALOG_TITLE; $d.FileName = $env:RG_UI_DIALOG_NAME; if ($d.ShowDialog() -eq 'OK') { $d.FileName }\"");
    } else {
        snprintf(cmd, sizeof(cmd),
                "powershell -NoProfile -Command \"Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.OpenFileDialog; $d.Title = $env:RG_UI_DIALOG_TITLE; if ($d.ShowDialog() -eq 'OK') { $d.FileName }\"");
    }
    if (!rg_plat_run(cmd, out, sizeof(out))) {
        rg_set_string(dest, "");
        return;
    }
    rg_set_string(dest, out);
#else
    (void) title;
    (void) save;
    rg_set_string(dest, "");
#endif
    (void) cmd;
}

static void rg_plat_notify(const char *title, const char *body) {
    char cmd[1024];
    if (!rg_plat_notify_supported() || strcmp(rg_ui_active_backend()->name, "none") == 0) {
        rg_plat_throw("notifications are not available");
        return;
    }
#if defined(__APPLE__) && !RG_MOBILE
    {
        char safe_title[256];
        char safe_body[512];
        char script[900];
        char *args[4];
        rg_plat_apple_escape(title, safe_title, sizeof(safe_title));
        rg_plat_apple_escape(body, safe_body, sizeof(safe_body));
        snprintf(script, sizeof(script), "display notification \"%s\" with title \"%s\"", safe_body, safe_title);
        args[0] = "osascript";
        args[1] = "-e";
        args[2] = script;
        args[3] = NULL;
        if (!rg_plat_exec(args, NULL, 0)) {
            rg_plat_throw("notifications are not available");
        }
    }
#elif defined(_WIN32)
    SetEnvironmentVariableA("RG_UI_NOTIFY_TITLE", title == NULL ? "" : title);
    SetEnvironmentVariableA("RG_UI_NOTIFY_BODY", body == NULL ? "" : body);
    snprintf(cmd, sizeof(cmd),
            "powershell -NoProfile -Command \"[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; $xml = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); $xml.GetElementsByTagName('text').Item(0).AppendChild($xml.CreateTextNode($env:RG_UI_NOTIFY_TITLE)) > $null; $xml.GetElementsByTagName('text').Item(1).AppendChild($xml.CreateTextNode($env:RG_UI_NOTIFY_BODY)) > $null; $toast = [Windows.UI.Notifications.ToastNotification]::new($xml); [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('RoseGold').Show($toast)\"");
    if (!rg_plat_run(cmd, NULL, 0)) {
        rg_plat_throw("notifications are not available");
    }
#elif !RG_MOBILE
    {
        char *args[4];
        args[0] = "notify-send";
        args[1] = (char *) (title == NULL ? "" : title);
        args[2] = (char *) (body == NULL ? "" : body);
        args[3] = NULL;
        if (!rg_plat_exec(args, NULL, 0)) {
            rg_plat_throw("notifications are not available");
        }
    }
#else
    (void) title;
    (void) body;
    rg_plat_throw("notifications are not available");
#endif
    (void) cmd;
}
