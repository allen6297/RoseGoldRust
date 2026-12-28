/* Standalone checks for the RoseGold Godot debugger stack. */
#include "rosegold_debug.h"

#include <stdio.h>
#include <stdlib.h>

static int g_fails;

static void expect(int cond, const char *msg) {
    if (!cond) {
        fprintf(stderr, "FAIL: %s\n", msg);
        g_fails++;
    }
}

int main(void) {
    RgDbgStack stack;
    const RgDbgFrame *top;
    const RgDbgFrame *outer;
    int i;

    rg_dbg_clear(&stack);
    expect(stack.n == 0, "clear empties the stack");
    expect(rg_dbg_top(&stack) == NULL, "empty stack has no top");
    expect(rg_dbg_push(&stack, "res://player.rg", "_ready", 4, (void *) 1), "push ready");
    expect(rg_dbg_push(&stack, "res://player.rg", "_process", 8, (void *) 2), "push process");
    expect(stack.n == 2, "two frames");
    top = rg_dbg_top(&stack);
    expect(top != NULL && strcmp(top->func, "_process") == 0 && top->line == 8, "top is process");
    outer = rg_dbg_level(&stack, 1);
    expect(outer != NULL && strcmp(outer->func, "_ready") == 0, "level 1 is ready");
    expect(rg_dbg_level(&stack, 2) == NULL, "missing level");
    rg_dbg_set_error(&stack, "integer overflow");
    expect(strcmp(stack.error, "integer overflow") == 0, "stores error");
    rg_dbg_pop(&stack);
    expect(stack.n == 1 && strcmp(rg_dbg_top(&stack)->func, "_ready") == 0, "pop restores ready");
    expect(rg_dbg_same_source("res://player.rg", "/tmp/demo/player.rg"), "basename match");
    expect(!rg_dbg_same_source("res://player.rg", "res://face.rg"), "different scripts");
    for (i = 0; i < RG_DBG_MAX + 4; i++) {
        rg_dbg_push(&stack, "res://x.rg", "fn", i + 1, NULL);
    }
    expect(stack.n == RG_DBG_MAX, "caps at max depth");
    rg_dbg_clear_error(&stack);
    expect(stack.error[0] == 0, "clears error");
    if (g_fails != 0) {
        fprintf(stderr, "%d debugger stack checks failed\n", g_fails);
        return 1;
    }
    puts("rosegold_debug_test ok");
    return 0;
}
