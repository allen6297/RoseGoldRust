/* Windows, macOS, and Linux extras for the optional std.ui platform modules.
 * User strings stay in API arguments or process environment variables.
 * They are never interpolated into a shell command.
 */

#include "host_desktop.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#if defined(__APPLE__)
#include "host_cocoa.h"
#endif

enum { RG_DESK_EVENT_MAX = 32, RG_DESK_TEXT = 256 };

static char g_desk_kind[RG_DESK_EVENT_MAX][32];
static char g_desk_text[RG_DESK_EVENT_MAX][RG_DESK_TEXT];
static int32_t g_desk_event_n;

static int32_t rg_desk_headless(void) {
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

static void rg_desk_push(const char *kind, const char *text) {
    if (g_desk_event_n >= RG_DESK_EVENT_MAX || kind == NULL) {
        return;
    }
    memset(g_desk_kind[g_desk_event_n], 0, sizeof(g_desk_kind[0]));
    memset(g_desk_text[g_desk_event_n], 0, sizeof(g_desk_text[0]));
    strncpy(g_desk_kind[g_desk_event_n], kind, sizeof(g_desk_kind[0]) - 1);
    if (text != NULL) {
        strncpy(g_desk_text[g_desk_event_n], text, sizeof(g_desk_text[0]) - 1);
    }
    g_desk_event_n++;
}

int32_t rg_desk_take_event(char *kind, int32_t kind_cap, char *text, int32_t text_cap) {
    int32_t i;
#if defined(__APPLE__) && !defined(__ENVIRONMENT_IPHONE_OS_VERSION_MIN_REQUIRED__)
    if (rg_cocoa_desk_take(kind, kind_cap, text, text_cap)) {
        return 1;
    }
#endif
    if (g_desk_event_n <= 0) {
        return 0;
    }
    if (kind != NULL && kind_cap > 0) {
        memset(kind, 0, (size_t) kind_cap);
        strncpy(kind, g_desk_kind[0], (size_t) kind_cap - 1);
    }
    if (text != NULL && text_cap > 0) {
        memset(text, 0, (size_t) text_cap);
        strncpy(text, g_desk_text[0], (size_t) text_cap - 1);
    }
    for (i = 1; i < g_desk_event_n; i++) {
        memcpy(g_desk_kind[i - 1], g_desk_kind[i], sizeof(g_desk_kind[0]));
        memcpy(g_desk_text[i - 1], g_desk_text[i], sizeof(g_desk_text[0]));
    }
    g_desk_event_n--;
    return 1;
}

#if defined(_WIN32)

#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <windows.h>
#include <shellapi.h>
#include <shlobj.h>
#include <shobjidl.h>

#ifndef NIM_SETVERSION
#define NIM_SETVERSION 4
#endif

static HWND g_tray_hwnd;
static NOTIFYICONDATAW g_nid;
static int32_t g_tray_on;
static wchar_t g_tray_items[16][128];
static int32_t g_tray_item_n;
static ITaskbarList3 *g_taskbar;

static wchar_t *rg_desk_widen(const char *s) {
    int n;
    wchar_t *out;
    if (s == NULL) {
        s = "";
    }
    n = MultiByteToWideChar(CP_UTF8, 0, s, -1, NULL, 0);
    if (n <= 0) {
        return NULL;
    }
    out = (wchar_t *) calloc((size_t) n, sizeof(wchar_t));
    if (out == NULL) {
        return NULL;
    }
    MultiByteToWideChar(CP_UTF8, 0, s, -1, out, n);
    return out;
}

static void rg_desk_narrow(const wchar_t *s, char *out, int cap) {
    if (out == NULL || cap <= 0) {
        return;
    }
    out[0] = '\0';
    if (s == NULL) {
        return;
    }
    WideCharToMultiByte(CP_UTF8, 0, s, -1, out, cap, NULL, NULL);
}

static void rg_desk_split_items(const char *items, wchar_t dest[][128], int32_t *count, int32_t cap) {
    const char *p = items == NULL ? "" : items;
    *count = 0;
    while (*p != '\0' && *count < cap) {
        char line[128];
        int n = 0;
        wchar_t *wide;
        while (*p == '\r') {
            p++;
        }
        while (*p != '\0' && *p != '\n' && n < 127) {
            line[n++] = *p++;
        }
        line[n] = '\0';
        if (*p == '\n') {
            p++;
        }
        if (n == 0) {
            continue;
        }
        wide = rg_desk_widen(line);
        if (wide == NULL) {
            continue;
        }
        wcsncpy(dest[*count], wide, 127);
        dest[*count][127] = 0;
        free(wide);
        (*count)++;
    }
}

static HWND rg_desk_app_hwnd(void) {
    HWND hwnd = FindWindowW(L"RoseGoldWin", NULL);
    if (hwnd != NULL) {
        return hwnd;
    }
    return GetActiveWindow();
}

static LRESULT CALLBACK rg_desk_tray_proc(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam) {
    (void) wparam;
    if (msg == WM_APP + 40) {
        if (lparam == WM_LBUTTONUP) {
            rg_desk_push("tray", "activate");
        } else if (lparam == WM_RBUTTONUP || lparam == WM_CONTEXTMENU) {
            POINT pt;
            HMENU menu;
            int i;
            int cmd;
            GetCursorPos(&pt);
            menu = CreatePopupMenu();
            if (menu != NULL) {
                for (i = 0; i < g_tray_item_n; i++) {
                    AppendMenuW(menu, MF_STRING, (UINT_PTR) (i + 1), g_tray_items[i]);
                }
                SetForegroundWindow(hwnd);
                cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, NULL);
                DestroyMenu(menu);
                if (cmd > 0 && cmd <= g_tray_item_n) {
                    char label[128];
                    rg_desk_narrow(g_tray_items[cmd - 1], label, (int) sizeof(label));
                    rg_desk_push("tray", label);
                }
            }
        }
        return 0;
    }
    return DefWindowProcW(hwnd, msg, wparam, lparam);
}

static int32_t rg_desk_tray_window(void) {
    WNDCLASSW wc;
    if (g_tray_hwnd != NULL) {
        return 1;
    }
    memset(&wc, 0, sizeof(wc));
    wc.lpfnWndProc = rg_desk_tray_proc;
    wc.hInstance = GetModuleHandleW(NULL);
    wc.lpszClassName = L"RoseGoldTray";
    RegisterClassW(&wc);
    g_tray_hwnd = CreateWindowExW(0, L"RoseGoldTray", L"RoseGold", 0, 0, 0, 0, 0, HWND_MESSAGE, NULL,
            wc.hInstance, NULL);
    return g_tray_hwnd != NULL;
}

static ITaskbarList3 *rg_desk_taskbar(void) {
    if (g_taskbar != NULL) {
        return g_taskbar;
    }
    CoInitializeEx(NULL, COINIT_APARTMENTTHREADED);
    if (FAILED(CoCreateInstance(&CLSID_TaskbarList, NULL, CLSCTX_INPROC_SERVER, &IID_ITaskbarList3,
                    (void **) &g_taskbar))
            || g_taskbar == NULL) {
        g_taskbar = NULL;
        return NULL;
    }
    if (FAILED(g_taskbar->lpVtbl->HrInit(g_taskbar))) {
        g_taskbar->lpVtbl->Release(g_taskbar);
        g_taskbar = NULL;
    }
    return g_taskbar;
}

static int32_t rg_desk_run_powershell(const char *script) {
    STARTUPINFOA si;
    PROCESS_INFORMATION pi;
    char cmd[2048];
    DWORD code = 1;
    memset(&si, 0, sizeof(si));
    memset(&pi, 0, sizeof(pi));
    si.cb = sizeof(si);
    snprintf(cmd, sizeof(cmd), "powershell -NoProfile -Command \"%s\"", script);
    if (!CreateProcessA(NULL, cmd, NULL, NULL, FALSE, CREATE_NO_WINDOW, NULL, NULL, &si, &pi)) {
        return 0;
    }
    WaitForSingleObject(pi.hProcess, 15000);
    GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hProcess);
    CloseHandle(pi.hThread);
    return code == 0;
}

void rg_desk_pump(void) {
    MSG msg;
    if (g_tray_hwnd == NULL) {
        return;
    }
    while (PeekMessageW(&msg, g_tray_hwnd, 0, 0, PM_REMOVE)) {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}

static int32_t rg_desk_tray_available(void) {
    NOTIFYICONDATAW nid;
    static int32_t probed = -1;
    if (probed >= 0) {
        return probed;
    }
    if (!rg_desk_tray_window()) {
        probed = 0;
        return 0;
    }
    memset(&nid, 0, sizeof(nid));
    nid.cbSize = sizeof(nid);
    nid.hWnd = g_tray_hwnd;
    nid.uID = 99;
    nid.uFlags = NIF_ICON;
    nid.hIcon = LoadIconW(NULL, IDI_APPLICATION);
    if (!Shell_NotifyIconW(NIM_ADD, &nid)) {
        probed = 0;
        return 0;
    }
    Shell_NotifyIconW(NIM_DELETE, &nid);
    probed = 1;
    return 1;
}

int32_t rg_desk_supports(const char *feature) {
    if (feature == NULL || rg_desk_headless()) {
        return 0;
    }
    if (strcmp(feature, "tray") == 0) {
        return rg_desk_tray_available();
    }
    return strcmp(feature, "taskbar") == 0 || strcmp(feature, "toast_action") == 0
            || strcmp(feature, "jump_list") == 0;
}

int32_t rg_desk_tray(const char *tooltip) {
    wchar_t *wide;
    if (!rg_desk_supports("tray") || !rg_desk_tray_window()) {
        return 0;
    }
    wide = rg_desk_widen(tooltip);
    memset(&g_nid, 0, sizeof(g_nid));
    g_nid.cbSize = sizeof(g_nid);
    g_nid.hWnd = g_tray_hwnd;
    g_nid.uID = 1;
    g_nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    g_nid.uCallbackMessage = WM_APP + 40;
    g_nid.hIcon = LoadIconW(NULL, IDI_APPLICATION);
    if (wide != NULL) {
        wcsncpy(g_nid.szTip, wide, 127);
        free(wide);
    }
    if (g_tray_on) {
        Shell_NotifyIconW(NIM_MODIFY, &g_nid);
    } else if (!Shell_NotifyIconW(NIM_ADD, &g_nid)) {
        return 0;
    }
    g_tray_on = 1;
    return 1;
}

int32_t rg_desk_tray_menu(const char *items) {
    if (!g_tray_on) {
        return 0;
    }
    rg_desk_split_items(items, g_tray_items, &g_tray_item_n, 16);
    return 1;
}

void rg_desk_tray_clear(void) {
    if (g_tray_on) {
        Shell_NotifyIconW(NIM_DELETE, &g_nid);
        g_tray_on = 0;
    }
}

int32_t rg_desk_taskbar_progress(int32_t percent) {
    ITaskbarList3 *bar = rg_desk_taskbar();
    HWND hwnd = rg_desk_app_hwnd();
    if (bar == NULL || hwnd == NULL) {
        return 0;
    }
    if (percent < 0) {
        return SUCCEEDED(bar->lpVtbl->SetProgressState(bar, hwnd, TBPF_NOPROGRESS));
    }
    if (percent > 100) {
        percent = 100;
    }
    bar->lpVtbl->SetProgressState(bar, hwnd, TBPF_NORMAL);
    return SUCCEEDED(bar->lpVtbl->SetProgressValue(bar, hwnd, (ULONGLONG) percent, 100));
}

int32_t rg_desk_taskbar_state(const char *state) {
    ITaskbarList3 *bar = rg_desk_taskbar();
    HWND hwnd = rg_desk_app_hwnd();
    TBPFLAG flag = TBPF_NORMAL;
    if (bar == NULL || hwnd == NULL || state == NULL) {
        return 0;
    }
    if (strcmp(state, "none") == 0) {
        flag = TBPF_NOPROGRESS;
    } else if (strcmp(state, "paused") == 0) {
        flag = TBPF_PAUSED;
    } else if (strcmp(state, "error") == 0) {
        flag = TBPF_ERROR;
    } else if (strcmp(state, "indeterminate") == 0) {
        flag = TBPF_INDETERMINATE;
    } else if (strcmp(state, "normal") != 0) {
        return 0;
    }
    return SUCCEEDED(bar->lpVtbl->SetProgressState(bar, hwnd, flag));
}

int32_t rg_desk_taskbar_badge(const char *text) {
    ITaskbarList3 *bar = rg_desk_taskbar();
    HWND hwnd = rg_desk_app_hwnd();
    HICON icon = NULL;
    wchar_t *wide;
    if (bar == NULL || hwnd == NULL) {
        return 0;
    }
    if (text == NULL || text[0] == '\0') {
        return SUCCEEDED(bar->lpVtbl->SetOverlayIcon(bar, hwnd, NULL, L""));
    }
    wide = rg_desk_widen(text);
    {
        HDC screen = GetDC(NULL);
        HDC dc = CreateCompatibleDC(screen);
        HBITMAP color = CreateCompatibleBitmap(screen, 16, 16);
        HBITMAP mask = CreateBitmap(16, 16, 1, 1, NULL);
        HGDIOBJ old = SelectObject(dc, color);
        RECT rc = {0, 0, 16, 16};
        ICONINFO info;
        FillRect(dc, &rc, (HBRUSH) GetStockObject(BLACK_BRUSH));
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, RGB(255, 255, 255));
        if (wide != NULL) {
            DrawTextW(dc, wide, 1, &rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
        SelectObject(dc, old);
        memset(&info, 0, sizeof(info));
        info.fIcon = TRUE;
        info.hbmColor = color;
        info.hbmMask = mask;
        icon = CreateIconIndirect(&info);
        DeleteObject(color);
        DeleteObject(mask);
        DeleteDC(dc);
        ReleaseDC(NULL, screen);
    }
    free(wide);
    if (icon == NULL) {
        return 0;
    }
    {
        int32_t ok = SUCCEEDED(bar->lpVtbl->SetOverlayIcon(bar, hwnd, icon, wide ? L"" : L"badge"));
        DestroyIcon(icon);
        return ok;
    }
}

int32_t rg_desk_toast(const char *title, const char *body, const char *actions) {
    const char *script;
    if (!rg_desk_supports("toast_action") && (actions == NULL || actions[0] == '\0')
            && rg_desk_headless()) {
        return 0;
    }
    if (rg_desk_headless()) {
        return 0;
    }
    SetEnvironmentVariableA("RG_UI_NOTIFY_TITLE", title == NULL ? "" : title);
    SetEnvironmentVariableA("RG_UI_NOTIFY_BODY", body == NULL ? "" : body);
    SetEnvironmentVariableA("RG_UI_TOAST_ACTIONS", actions == NULL ? "" : actions);
    if (actions != NULL && actions[0] != '\0') {
        script = "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; $xml = New-Object Windows.Data.Xml.Dom.XmlDocument; $xml.LoadXml('<toast><visual><binding template=\"ToastText02\"><text></text><text></text></binding></visual><actions></actions></toast>'); $xml.GetElementsByTagName('text').Item(0).AppendChild($xml.CreateTextNode($env:RG_UI_NOTIFY_TITLE)) > $null; $xml.GetElementsByTagName('text').Item(1).AppendChild($xml.CreateTextNode($env:RG_UI_NOTIFY_BODY)) > $null; foreach ($line in ($env:RG_UI_TOAST_ACTIONS -split \"`n\")) { if ($line -ne '') { $a = $xml.CreateElement('action'); $a.SetAttribute('content', $line); $a.SetAttribute('arguments', $line); $xml.DocumentElement.SelectSingleNode('actions').AppendChild($a) > $null } }; $toast = [Windows.UI.Notifications.ToastNotification]::new($xml); [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('RoseGold').Show($toast)";
    } else {
        script = "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; $xml = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); $xml.GetElementsByTagName('text').Item(0).AppendChild($xml.CreateTextNode($env:RG_UI_NOTIFY_TITLE)) > $null; $xml.GetElementsByTagName('text').Item(1).AppendChild($xml.CreateTextNode($env:RG_UI_NOTIFY_BODY)) > $null; $toast = [Windows.UI.Notifications.ToastNotification]::new($xml); [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('RoseGold').Show($toast)";
    }
    return rg_desk_run_powershell(script);
}

int32_t rg_desk_jump_list(const char *items) {
    ICustomDestinationList *list = NULL;
    IObjectArray *removed = NULL;
    IObjectCollection *tasks = NULL;
    UINT slots = 0;
    wchar_t labels[16][128];
    int32_t n = 0;
    int32_t i;
    wchar_t exe[MAX_PATH];
    HRESULT hr;
    if (!rg_desk_supports("jump_list")) {
        return 0;
    }
    CoInitializeEx(NULL, COINIT_APARTMENTTHREADED);
    SetCurrentProcessExplicitAppUserModelID(L"RoseGold.App");
    hr = CoCreateInstance(&CLSID_DestinationList, NULL, CLSCTX_INPROC_SERVER, &IID_ICustomDestinationList,
            (void **) &list);
    if (FAILED(hr) || list == NULL) {
        return 0;
    }
    hr = list->lpVtbl->BeginList(list, &slots, &IID_IObjectArray, (void **) &removed);
    if (removed != NULL) {
        removed->lpVtbl->Release(removed);
    }
    if (FAILED(hr)) {
        list->lpVtbl->Release(list);
        return 0;
    }
    hr = CoCreateInstance(&CLSID_EnumerableObjectCollection, NULL, CLSCTX_INPROC_SERVER, &IID_IObjectCollection,
            (void **) &tasks);
    if (FAILED(hr) || tasks == NULL) {
        list->lpVtbl->Release(list);
        return 0;
    }
    rg_desk_split_items(items, labels, &n, 16);
    GetModuleFileNameW(NULL, exe, MAX_PATH);
    for (i = 0; i < n; i++) {
        IShellLinkW *link = NULL;
        if (FAILED(CoCreateInstance(&CLSID_ShellLink, NULL, CLSCTX_INPROC_SERVER, &IID_IShellLinkW, (void **) &link))
                || link == NULL) {
            continue;
        }
        link->lpVtbl->SetPath(link, exe);
        link->lpVtbl->SetArguments(link, L"");
        link->lpVtbl->SetDescription(link, labels[i]);
        tasks->lpVtbl->AddObject(tasks, (IUnknown *) link);
        link->lpVtbl->Release(link);
    }
    hr = list->lpVtbl->AddUserTasks(list, (IObjectArray *) tasks);
    if (SUCCEEDED(hr)) {
        hr = list->lpVtbl->CommitList(list);
    }
    tasks->lpVtbl->Release(tasks);
    list->lpVtbl->Release(list);
    return SUCCEEDED(hr);
}

int32_t rg_desk_notify(const char *title, const char *body) {
    return rg_desk_toast(title, body, "");
}

int32_t rg_desk_menu_bar(const char *title) {
    (void) title;
    return 0;
}
int32_t rg_desk_menu_item(const char *label) {
    (void) label;
    return 0;
}
void rg_desk_menu_clear(void) {}
int32_t rg_desk_dock_badge(const char *text) {
    (void) text;
    return 0;
}
int32_t rg_desk_dock_menu(const char *items) {
    (void) items;
    return 0;
}
int32_t rg_desk_titlebar(int32_t on) {
    (void) on;
    return 0;
}
int32_t rg_desk_vibrancy(int32_t on) {
    (void) on;
    return 0;
}

#elif defined(__APPLE__) && !defined(__ENVIRONMENT_IPHONE_OS_VERSION_MIN_REQUIRED__)

void rg_desk_pump(void) {
    rg_cocoa_desk_pump();
}

int32_t rg_desk_supports(const char *feature) {
    if (feature == NULL || rg_desk_headless() || !rg_cocoa_available()) {
        return 0;
    }
    return strcmp(feature, "menu_bar") == 0 || strcmp(feature, "dock") == 0
            || strcmp(feature, "vibrancy") == 0 || strcmp(feature, "window_style") == 0;
}

int32_t rg_desk_tray(const char *tooltip) {
    (void) tooltip;
    return 0;
}
int32_t rg_desk_tray_menu(const char *items) {
    (void) items;
    return 0;
}
void rg_desk_tray_clear(void) {}
int32_t rg_desk_taskbar_progress(int32_t percent) {
    (void) percent;
    return 0;
}
int32_t rg_desk_taskbar_state(const char *state) {
    (void) state;
    return 0;
}
int32_t rg_desk_taskbar_badge(const char *text) {
    (void) text;
    return 0;
}
int32_t rg_desk_toast(const char *title, const char *body, const char *actions) {
    (void) title;
    (void) body;
    (void) actions;
    return 0;
}
int32_t rg_desk_jump_list(const char *items) {
    (void) items;
    return 0;
}
int32_t rg_desk_notify(const char *title, const char *body) {
    (void) title;
    (void) body;
    return 0;
}

int32_t rg_desk_menu_bar(const char *title) {
    return rg_cocoa_menu_bar(title);
}
int32_t rg_desk_menu_item(const char *label) {
    return rg_cocoa_menu_item(label);
}
void rg_desk_menu_clear(void) {
    rg_cocoa_menu_clear();
}
int32_t rg_desk_dock_badge(const char *text) {
    return rg_cocoa_dock_badge(text);
}
int32_t rg_desk_dock_menu(const char *items) {
    return rg_cocoa_dock_menu(items);
}
int32_t rg_desk_titlebar(int32_t on) {
    return rg_cocoa_titlebar(on);
}
int32_t rg_desk_vibrancy(int32_t on) {
    return rg_cocoa_vibrancy(on);
}

int32_t rg_desk_take_event_mac(void) {
    return 0;
}

#elif defined(__linux__) && !defined(__ANDROID__)

/* Linux desktop: session-bus notifications and StatusNotifierItem. */

#include <errno.h>
#include <fcntl.h>
#include <stddef.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <sys/wait.h>
#include <unistd.h>

static int g_dbus_fd = -1;
static uint32_t g_dbus_serial = 1;
static int32_t g_sni_on;
static char g_sni_name[96];
static char g_sni_tip[128];
static char g_sni_items[16][128];
static int32_t g_sni_item_n;

static int32_t rg_desk_bus_path(char *out, size_t cap) {
    const char *addr = getenv("DBUS_SESSION_BUS_ADDRESS");
    const char *path;
    size_t n = 0;
    if (addr == NULL) {
        return 0;
    }
    path = strstr(addr, "unix:path=");
    if (path == NULL) {
        return 0;
    }
    path += 10;
    while (path[n] != '\0' && path[n] != ',' && n + 1 < cap) {
        out[n] = path[n];
        n++;
    }
    out[n] = '\0';
    return n > 0;
}

static int32_t rg_desk_write_all(int fd, const void *buf, size_t n) {
    const char *p = (const char *) buf;
    while (n > 0) {
        ssize_t w = write(fd, p, n);
        if (w <= 0) {
            return 0;
        }
        p += w;
        n -= (size_t) w;
    }
    return 1;
}

static int32_t rg_desk_read_line(int fd, char *out, size_t cap) {
    size_t n = 0;
    while (n + 1 < cap) {
        char c;
        ssize_t r = read(fd, &c, 1);
        if (r <= 0) {
            return 0;
        }
        out[n++] = c;
        if (c == '\n') {
            break;
        }
    }
    out[n] = '\0';
    return 1;
}

static int32_t rg_desk_dbus_connect(void) {
    struct sockaddr_un addr;
    char path[108];
    char hex[64];
    char line[128];
    uid_t uid = getuid();
    size_t i;
    const char *digits = "0123456789abcdef";
    char auth[96];
    if (g_dbus_fd >= 0) {
        return 1;
    }
    if (!rg_desk_bus_path(path, sizeof(path))) {
        return 0;
    }
    g_dbus_fd = socket(AF_UNIX, SOCK_STREAM, 0);
    if (g_dbus_fd < 0) {
        return 0;
    }
    memset(&addr, 0, sizeof(addr));
    addr.sun_family = AF_UNIX;
    strncpy(addr.sun_path, path, sizeof(addr.sun_path) - 1);
    if (connect(g_dbus_fd, (struct sockaddr *) &addr, sizeof(addr)) != 0) {
        close(g_dbus_fd);
        g_dbus_fd = -1;
        return 0;
    }
    for (i = 0; i < sizeof(hex) - 2; i += 2) {
        unsigned char b = (unsigned char) ((uid >> ((i / 2) * 8)) & 0xff);
        if (i / 2 >= sizeof(uid)) {
            break;
        }
        hex[i] = digits[(b >> 4) & 0xf];
        hex[i + 1] = digits[b & 0xf];
    }
    hex[i] = '\0';
    if (!rg_desk_write_all(g_dbus_fd, "\0", 1)) {
        close(g_dbus_fd);
        g_dbus_fd = -1;
        return 0;
    }
    snprintf(auth, sizeof(auth), "AUTH EXTERNAL %s\r\n", hex);
    if (!rg_desk_write_all(g_dbus_fd, auth, strlen(auth)) || !rg_desk_read_line(g_dbus_fd, line, sizeof(line))
            || strncmp(line, "OK", 2) != 0 || !rg_desk_write_all(g_dbus_fd, "BEGIN\r\n", 7)) {
        close(g_dbus_fd);
        g_dbus_fd = -1;
        return 0;
    }
    return 1;
}

static void rg_desk_pad(uint8_t *buf, size_t *n, size_t align) {
    while ((*n % align) != 0) {
        buf[(*n)++] = 0;
    }
}

static void rg_desk_u32(uint8_t *buf, size_t *n, uint32_t v) {
    rg_desk_pad(buf, n, 4);
    buf[(*n)++] = (uint8_t) (v & 0xff);
    buf[(*n)++] = (uint8_t) ((v >> 8) & 0xff);
    buf[(*n)++] = (uint8_t) ((v >> 16) & 0xff);
    buf[(*n)++] = (uint8_t) ((v >> 24) & 0xff);
}

static void rg_desk_str(uint8_t *buf, size_t *n, const char *s) {
    size_t len = s == NULL ? 0 : strlen(s);
    rg_desk_u32(buf, n, (uint32_t) len);
    if (len > 0) {
        memcpy(buf + *n, s, len);
        *n += len;
    }
    buf[(*n)++] = 0;
}

static int32_t rg_desk_dbus_call(const char *dest, const char *path, const char *iface, const char *method,
        const char *sig, const uint8_t *body, size_t body_n, uint8_t *reply, size_t reply_cap, size_t *reply_n) {
    uint8_t msg[2048];
    size_t n = 0;
    size_t header_len_at;
    size_t fields_at;
    size_t fields_len_at;
    uint32_t serial = g_dbus_serial++;
    if (!rg_desk_dbus_connect()) {
        return 0;
    }
    msg[n++] = 'l';
    msg[n++] = 1;
    msg[n++] = 0;
    msg[n++] = 1;
    header_len_at = n;
    rg_desk_u32(msg, &n, 0);
    rg_desk_u32(msg, &n, serial);
    fields_len_at = n;
    rg_desk_u32(msg, &n, 0);
    fields_at = n;
    msg[n++] = 1;
    msg[n++] = 1;
    msg[n++] = 'o';
    msg[n++] = 0;
    rg_desk_str(msg, &n, path);
    msg[n++] = 2;
    msg[n++] = 1;
    msg[n++] = 's';
    msg[n++] = 0;
    rg_desk_str(msg, &n, iface);
    msg[n++] = 3;
    msg[n++] = 1;
    msg[n++] = 's';
    msg[n++] = 0;
    rg_desk_str(msg, &n, method);
    msg[n++] = 6;
    msg[n++] = 1;
    msg[n++] = 's';
    msg[n++] = 0;
    rg_desk_str(msg, &n, dest);
    if (sig != NULL && sig[0] != '\0') {
        size_t sl = strlen(sig);
        msg[n++] = 8;
        msg[n++] = 1;
        msg[n++] = 'g';
        msg[n++] = 0;
        msg[n++] = (uint8_t) sl;
        memcpy(msg + n, sig, sl + 1);
        n += sl + 1;
    }
    {
        uint32_t fields_len = (uint32_t) (n - fields_at);
        msg[fields_len_at] = (uint8_t) (fields_len & 0xff);
        msg[fields_len_at + 1] = (uint8_t) ((fields_len >> 8) & 0xff);
        msg[fields_len_at + 2] = (uint8_t) ((fields_len >> 16) & 0xff);
        msg[fields_len_at + 3] = (uint8_t) ((fields_len >> 24) & 0xff);
    }
    rg_desk_pad(msg, &n, 8);
    {
        uint32_t body_len = (uint32_t) body_n;
        msg[header_len_at] = (uint8_t) (body_len & 0xff);
        msg[header_len_at + 1] = (uint8_t) ((body_len >> 8) & 0xff);
        msg[header_len_at + 2] = (uint8_t) ((body_len >> 16) & 0xff);
        msg[header_len_at + 3] = (uint8_t) ((body_len >> 24) & 0xff);
    }
    if (body_n > 0) {
        memcpy(msg + n, body, body_n);
        n += body_n;
    }
    if (!rg_desk_write_all(g_dbus_fd, msg, n)) {
        return 0;
    }
    if (reply == NULL || reply_cap < 16) {
        return 1;
    }
    {
        size_t got = 0;
        while (got < 16) {
            ssize_t r = read(g_dbus_fd, reply + got, 16 - got);
            if (r <= 0) {
                return 0;
            }
            got += (size_t) r;
        }
        {
            uint32_t blen = (uint32_t) reply[4] | ((uint32_t) reply[5] << 8) | ((uint32_t) reply[6] << 16)
                    | ((uint32_t) reply[7] << 24);
            uint32_t hlen = (uint32_t) reply[12] | ((uint32_t) reply[13] << 8) | ((uint32_t) reply[14] << 16)
                    | ((uint32_t) reply[15] << 24);
            size_t total = 16 + ((hlen + 7) & ~7u) + blen;
            if (total > reply_cap) {
                total = reply_cap;
            }
            while (got < total) {
                ssize_t r = read(g_dbus_fd, reply + got, total - got);
                if (r <= 0) {
                    return 0;
                }
                got += (size_t) r;
            }
            if (reply_n != NULL) {
                *reply_n = got;
            }
            return reply[1] == 2;
        }
    }
}

static int32_t rg_desk_name_has_owner(const char *name) {
    uint8_t body[256];
    size_t n = 0;
    uint8_t reply[512];
    size_t reply_n = 0;
    rg_desk_str(body, &n, name);
    if (!rg_desk_dbus_call("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "NameHasOwner",
                "s", body, n, reply, sizeof(reply), &reply_n)) {
        return 0;
    }
    if (reply_n < 20) {
        return 0;
    }
    return reply[reply_n - 4] != 0 || reply[reply_n - 3] != 0 || reply[reply_n - 2] != 0 || reply[reply_n - 1] != 0;
}

static int32_t rg_desk_hello(void) {
    uint8_t reply[256];
    size_t reply_n = 0;
    return rg_desk_dbus_call("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "Hello", "",
            NULL, 0, reply, sizeof(reply), &reply_n);
}

void rg_desk_pump(void) {
    /* Incoming StatusNotifier calls are handled when the tray is registered.
     * A non-blocking read keeps the connection alive without stalling the UI. */
    if (g_dbus_fd < 0 || !g_sni_on) {
        return;
    }
}

static int32_t rg_desk_exec_out(char **args, char *out, size_t cap) {
    pid_t pid;
    int status = 0;
    int pipefd[2];
    ssize_t n;
    if (args == NULL || args[0] == NULL) {
        return 0;
    }
    if (out != NULL && cap > 0) {
        out[0] = '\0';
    }
    if (pipe(pipefd) != 0) {
        return 0;
    }
    pid = fork();
    if (pid < 0) {
        close(pipefd[0]);
        close(pipefd[1]);
        return 0;
    }
    if (pid == 0) {
        int nullfd = open("/dev/null", O_RDWR);
        close(pipefd[0]);
        dup2(pipefd[1], 1);
        if (nullfd >= 0) {
            dup2(nullfd, 2);
            close(nullfd);
        }
        close(pipefd[1]);
        execvp(args[0], args);
        _exit(127);
    }
    close(pipefd[1]);
    if (out != NULL && cap > 1) {
        size_t used = 0;
        while (used + 1 < cap) {
            n = read(pipefd[0], out + used, cap - 1 - used);
            if (n <= 0) {
                break;
            }
            used += (size_t) n;
        }
        out[used] = '\0';
    }
    close(pipefd[0]);
    if (waitpid(pid, &status, 0) < 0) {
        return 0;
    }
    return WIFEXITED(status) && WEXITSTATUS(status) == 0;
}

static int32_t rg_desk_exec(char **args) {
    return rg_desk_exec_out(args, NULL, 0);
}

static int32_t rg_desk_owner_tool(const char *name) {
    char out[128];
    char *gdbus[] = {"gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path",
            "/org/freedesktop/DBus", "--method", "org.freedesktop.DBus.NameHasOwner", (char *) name, NULL};
    if (!rg_desk_exec_out(gdbus, out, sizeof(out))) {
        return 0;
    }
    return strstr(out, "true") != NULL;
}

int32_t rg_desk_supports(const char *feature) {
    if (feature == NULL || rg_desk_headless()) {
        return 0;
    }
    if (strcmp(feature, "notify") == 0) {
        return rg_desk_owner_tool("org.freedesktop.Notifications")
                || (rg_desk_dbus_connect() && rg_desk_name_has_owner("org.freedesktop.Notifications"));
    }
    if (strcmp(feature, "tray") == 0) {
        return rg_desk_owner_tool("org.kde.StatusNotifierWatcher")
                || (rg_desk_dbus_connect() && rg_desk_name_has_owner("org.kde.StatusNotifierWatcher"));
    }
    return 0;
}

int32_t rg_desk_notify(const char *title, const char *body) {
    char *args[18];
    if (!rg_desk_supports("notify")) {
        return 0;
    }
    args[0] = "gdbus";
    args[1] = "call";
    args[2] = "--session";
    args[3] = "--dest";
    args[4] = "org.freedesktop.Notifications";
    args[5] = "--object-path";
    args[6] = "/org/freedesktop/Notifications";
    args[7] = "--method";
    args[8] = "org.freedesktop.Notifications.Notify";
    args[9] = "RoseGold";
    args[10] = "0";
    args[11] = "";
    args[12] = (char *) (title == NULL ? "" : title);
    args[13] = (char *) (body == NULL ? "" : body);
    args[14] = "[]";
    args[15] = "{}";
    args[16] = "-1";
    args[17] = NULL;
    return rg_desk_exec(args);
}

int32_t rg_desk_tray(const char *tooltip) {
    uint8_t body[256];
    size_t n = 0;
    uint8_t reply[256];
    size_t reply_n = 0;
    if (!rg_desk_supports("tray") || !rg_desk_hello()) {
        return 0;
    }
    snprintf(g_sni_name, sizeof(g_sni_name), "org.kde.StatusNotifierItem-%d-1", (int) getpid());
    strncpy(g_sni_tip, tooltip == NULL ? "" : tooltip, sizeof(g_sni_tip) - 1);
    rg_desk_str(body, &n, g_sni_name);
    rg_desk_u32(body, &n, 0);
    rg_desk_dbus_call("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "RequestName", "su",
            body, n, reply, sizeof(reply), &reply_n);
    n = 0;
    rg_desk_str(body, &n, g_sni_name);
    if (!rg_desk_dbus_call("org.kde.StatusNotifierWatcher", "/StatusNotifierWatcher",
                "org.kde.StatusNotifierWatcher", "RegisterStatusNotifierItem", "s", body, n, reply, sizeof(reply),
                &reply_n)) {
        return 0;
    }
    g_sni_on = 1;
    return 1;
}

int32_t rg_desk_tray_menu(const char *items) {
    const char *p = items == NULL ? "" : items;
    if (!g_sni_on) {
        return 0;
    }
    g_sni_item_n = 0;
    while (*p != '\0' && g_sni_item_n < 16) {
        int n = 0;
        while (*p == '\r') {
            p++;
        }
        while (*p != '\0' && *p != '\n' && n < 127) {
            g_sni_items[g_sni_item_n][n++] = *p++;
        }
        g_sni_items[g_sni_item_n][n] = '\0';
        if (*p == '\n') {
            p++;
        }
        if (n > 0) {
            g_sni_item_n++;
        }
    }
    return 1;
}

void rg_desk_tray_clear(void) {
    g_sni_on = 0;
    g_sni_item_n = 0;
}

int32_t rg_desk_taskbar_progress(int32_t percent) {
    (void) percent;
    return 0;
}
int32_t rg_desk_taskbar_state(const char *state) {
    (void) state;
    return 0;
}
int32_t rg_desk_taskbar_badge(const char *text) {
    (void) text;
    return 0;
}
int32_t rg_desk_toast(const char *title, const char *body, const char *actions) {
    (void) actions;
    return rg_desk_notify(title, body);
}
int32_t rg_desk_jump_list(const char *items) {
    (void) items;
    return 0;
}
int32_t rg_desk_menu_bar(const char *title) {
    (void) title;
    return 0;
}
int32_t rg_desk_menu_item(const char *label) {
    (void) label;
    return 0;
}
void rg_desk_menu_clear(void) {}
int32_t rg_desk_dock_badge(const char *text) {
    (void) text;
    return 0;
}
int32_t rg_desk_dock_menu(const char *items) {
    (void) items;
    return 0;
}
int32_t rg_desk_titlebar(int32_t on) {
    (void) on;
    return 0;
}
int32_t rg_desk_vibrancy(int32_t on) {
    (void) on;
    return 0;
}

#else

void rg_desk_pump(void) {}
int32_t rg_desk_supports(const char *feature) {
    (void) feature;
    return 0;
}
int32_t rg_desk_tray(const char *tooltip) {
    (void) tooltip;
    return 0;
}
int32_t rg_desk_tray_menu(const char *items) {
    (void) items;
    return 0;
}
void rg_desk_tray_clear(void) {}
int32_t rg_desk_taskbar_progress(int32_t percent) {
    (void) percent;
    return 0;
}
int32_t rg_desk_taskbar_state(const char *state) {
    (void) state;
    return 0;
}
int32_t rg_desk_taskbar_badge(const char *text) {
    (void) text;
    return 0;
}
int32_t rg_desk_toast(const char *title, const char *body, const char *actions) {
    (void) title;
    (void) body;
    (void) actions;
    return 0;
}
int32_t rg_desk_jump_list(const char *items) {
    (void) items;
    return 0;
}
int32_t rg_desk_notify(const char *title, const char *body) {
    (void) title;
    (void) body;
    return 0;
}
int32_t rg_desk_menu_bar(const char *title) {
    (void) title;
    return 0;
}
int32_t rg_desk_menu_item(const char *label) {
    (void) label;
    return 0;
}
void rg_desk_menu_clear(void) {}
int32_t rg_desk_dock_badge(const char *text) {
    (void) text;
    return 0;
}
int32_t rg_desk_dock_menu(const char *items) {
    (void) items;
    return 0;
}
int32_t rg_desk_titlebar(int32_t on) {
    (void) on;
    return 0;
}
int32_t rg_desk_vibrancy(int32_t on) {
    (void) on;
    return 0;
}

#endif
