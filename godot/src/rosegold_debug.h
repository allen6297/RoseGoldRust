/*
 * RoseGold Godot debugger stack. Kept separate from the GDExtension host so
 * the call-stack rules can be tested without Godot.
 */
#ifndef ROSEGOLD_DEBUG_H
#define ROSEGOLD_DEBUG_H

#include <stdio.h>
#include <string.h>

enum { RG_DBG_MAX = 64 };

typedef struct RgDbgFrame {
    char file[512];
    char func[96];
    int line;
    void *run;
} RgDbgFrame;

typedef struct RgDbgStack {
    RgDbgFrame frames[RG_DBG_MAX];
    int n;
    char error[512];
    int step;
} RgDbgStack;

static inline void rg_dbg_copy(char *dst, int cap, const char *src) {
    int i;
    if (dst == NULL || cap <= 0) {
        return;
    }
    if (src == NULL) {
        dst[0] = 0;
        return;
    }
    for (i = 0; i + 1 < cap && src[i] != 0; i++) {
        dst[i] = src[i];
    }
    dst[i] = 0;
}

static inline void rg_dbg_clear(RgDbgStack *stack) {
    if (stack == NULL) {
        return;
    }
    memset(stack, 0, sizeof(*stack));
}

static inline int rg_dbg_push(RgDbgStack *stack, const char *file, const char *func, int line, void *run) {
    RgDbgFrame *frame;
    if (stack == NULL || stack->n >= RG_DBG_MAX) {
        return 0;
    }
    frame = &stack->frames[stack->n];
    memset(frame, 0, sizeof(*frame));
    rg_dbg_copy(frame->file, (int) sizeof(frame->file), file);
    rg_dbg_copy(frame->func, (int) sizeof(frame->func), func);
    frame->line = line > 0 ? line : 1;
    frame->run = run;
    stack->n++;
    return 1;
}

static inline void rg_dbg_pop(RgDbgStack *stack) {
    if (stack == NULL || stack->n <= 0) {
        return;
    }
    stack->n--;
    memset(&stack->frames[stack->n], 0, sizeof(stack->frames[stack->n]));
}

/* Godot stack level 0 is the innermost frame. */
static inline const RgDbgFrame *rg_dbg_level(const RgDbgStack *stack, int level) {
    int index;
    if (stack == NULL || level < 0 || level >= stack->n) {
        return NULL;
    }
    index = stack->n - 1 - level;
    return &stack->frames[index];
}

static inline const RgDbgFrame *rg_dbg_top(const RgDbgStack *stack) {
    return rg_dbg_level(stack, 0);
}

static inline void rg_dbg_set_error(RgDbgStack *stack, const char *msg) {
    if (stack == NULL) {
        return;
    }
    rg_dbg_copy(stack->error, (int) sizeof(stack->error), msg != NULL ? msg : "");
}

static inline void rg_dbg_clear_error(RgDbgStack *stack) {
    if (stack == NULL) {
        return;
    }
    stack->error[0] = 0;
}

static inline int rg_dbg_same_source(const char *a, const char *b) {
    const char *as;
    const char *bs;
    if (a == NULL || b == NULL || a[0] == 0 || b[0] == 0) {
        return 0;
    }
    if (strcmp(a, b) == 0) {
        return 1;
    }
    as = strrchr(a, '/');
    if (as == NULL) {
        as = strrchr(a, '\\');
    }
    bs = strrchr(b, '/');
    if (bs == NULL) {
        bs = strrchr(b, '\\');
    }
    as = as != NULL ? as + 1 : a;
    bs = bs != NULL ? bs + 1 : b;
    return strcmp(as, bs) == 0;
}

#endif
