#include "rosegold.h"

#include <stdio.h>
#include <string.h>

static char g_live[4096];

static void on_print(const char *text, void *user) {
    (void) user;
    if (text == NULL) {
        return;
    }
    strncat(g_live, text, sizeof(g_live) - strlen(g_live) - 1);
}

int main(void) {
    const char *src =
        "import ui;\n"
        "fn main(): Int {\n"
        "    print(\"embed-ok\");\n"
        "    print(ui.platform());\n"
        "    return 0;\n"
        "}\n";
    int32_t rc;
    g_live[0] = '\0';
    rosegold_set_output_callback(on_print, NULL);
    rc = rosegold_run_source(src, "smoke.rg");
    if (rc != 0) {
        fprintf(stderr, "run failed: %s\n", rosegold_last_error());
        return 1;
    }
    if (strstr(rosegold_last_output(), "embed-ok") == NULL) {
        fprintf(stderr, "missing output: %s\n", rosegold_last_output());
        return 1;
    }
    if (strstr(g_live, "embed-ok") == NULL) {
        fprintf(stderr, "callback missed output: %s\n", g_live);
        return 1;
    }
    printf("platform=%s version=%s\n", rosegold_platform(), rosegold_version());
    printf("%s", rosegold_last_output());
    return 0;
}
