/* macOS AppKit window backend for std.ui.
 * Drawing stays in the software framebuffer. This file opens NSWindows,
 * blits that framebuffer, and turns AppKit events into the same mouse,
 * key, wheel, resize, and close records the Win32 and X11 hosts use.
 */

#import <AppKit/AppKit.h>
#import <CoreGraphics/CoreGraphics.h>
#import <Foundation/Foundation.h>
#import <pthread.h>

#include "host_cocoa.h"

#include <stdlib.h>
#include <string.h>
#include <strings.h>

enum { RG_COCOA_EVENT_MAX = 256 };

static RgCocoaEvent g_events[RG_COCOA_EVENT_MAX];
static int32_t g_event_n;
static int32_t g_app_ready;
static NSMutableDictionary *g_ids;
static NSMutableSet *g_owned;
static NSMenu *g_dock_menu;

@interface RGCocoaView : NSView
@property(nonatomic, assign) int64_t winId;
@property(nonatomic, assign) int32_t cursorKind;
@property(nonatomic, assign) int32_t fbW;
@property(nonatomic, assign) int32_t fbH;
@property(nonatomic, strong) NSMutableData *pixels;
@end

@interface RGCocoaWindow : NSWindow <NSWindowDelegate>
@property(nonatomic, assign) int64_t winId;
@end

static void rg_cocoa_push(RgCocoaEvent event) {
    if (g_event_n >= RG_COCOA_EVENT_MAX) {
        return;
    }
    g_events[g_event_n++] = event;
}

static int32_t rg_cocoa_on_main(void) {
    return pthread_main_np() != 0;
}

static NSString *rg_cocoa_ns(const char *s) {
    if (s == NULL) {
        s = "";
    }
    NSString *text = [NSString stringWithUTF8String:s];
    return text != nil ? text : @"";
}

static int64_t rg_cocoa_id_for(NSWindow *window) {
    if (window == nil || g_ids == nil) {
        return 0;
    }
    NSNumber *boxed = [g_ids objectForKey:[NSValue valueWithPointer:(__bridge const void *)window]];
    return boxed != nil ? boxed.longLongValue : 0;
}

static void rg_cocoa_bind(NSWindow *window, int64_t win_id) {
    if (g_ids == nil) {
        g_ids = [[NSMutableDictionary alloc] init];
    }
    [g_ids setObject:@(win_id) forKey:[NSValue valueWithPointer:(__bridge const void *)window]];
}

static void rg_cocoa_unbind(NSWindow *window) {
    if (window == nil || g_ids == nil) {
        return;
    }
    [g_ids removeObjectForKey:[NSValue valueWithPointer:(__bridge const void *)window]];
}

static void rg_cocoa_own(NSWindow *window) {
    if (g_owned == nil) {
        g_owned = [[NSMutableSet alloc] init];
    }
    NSValue *key = [NSValue valueWithPointer:(__bridge const void *)window];
    if (![g_owned containsObject:key]) {
        CFBridgingRetain(window);
        [g_owned addObject:key];
    }
}

static void rg_cocoa_disown(NSWindow *window) {
    if (window == nil || g_owned == nil) {
        return;
    }
    NSValue *key = [NSValue valueWithPointer:(__bridge const void *)window];
    if ([g_owned containsObject:key]) {
        [g_owned removeObject:key];
        CFBridgingRelease((__bridge CFTypeRef)window);
    }
}

static RGCocoaView *rg_cocoa_view(void *hwnd) {
    if (hwnd == NULL) {
        return nil;
    }
    NSWindow *window = (__bridge NSWindow *)hwnd;
    NSView *view = [window contentView];
    if (![view isKindOfClass:[RGCocoaView class]]) {
        return nil;
    }
    return (RGCocoaView *)view;
}

static void rg_cocoa_point(RGCocoaView *view, NSEvent *event, int32_t *x, int32_t *y) {
    NSPoint p = [view convertPoint:[event locationInWindow] fromView:nil];
    NSRect bounds = [view bounds];
    int32_t fb_w = view.fbW > 0 ? view.fbW : (int32_t)llround(bounds.size.width);
    int32_t fb_h = view.fbH > 0 ? view.fbH : (int32_t)llround(bounds.size.height);
    double sx = bounds.size.width > 0.0 ? (double)fb_w / bounds.size.width : 1.0;
    double sy = bounds.size.height > 0.0 ? (double)fb_h / bounds.size.height : 1.0;
    *x = (int32_t)llround(p.x * sx);
    *y = (int32_t)llround(p.y * sy);
}

static const char *rg_cocoa_mods(NSEvent *event) {
    NSEventModifierFlags flags = [event modifierFlags];
    int shift = (flags & NSEventModifierFlagShift) != 0;
    int ctrl = (flags & (NSEventModifierFlagControl | NSEventModifierFlagCommand)) != 0;
    if (shift && ctrl) {
        return "ctrl+shift";
    }
    if (shift) {
        return "shift";
    }
    if (ctrl) {
        return "ctrl";
    }
    return "";
}

static int32_t rg_cocoa_special(unsigned short key, NSEvent *event, int32_t *code, const char **text) {
    int shift = ([event modifierFlags] & NSEventModifierFlagShift) != 0;
    int ctrl = ([event modifierFlags] & (NSEventModifierFlagControl | NSEventModifierFlagCommand)) != 0;
    const char *mods = rg_cocoa_mods(event);
    switch (key) {
        case 0x30: /* Tab */
            *code = 9;
            *text = shift ? "shift" : "";
            return 1;
        case 0x33: /* Backspace */
            *code = 8;
            *text = "";
            return 1;
        case 0x24: /* Return */
        case 0x4C: /* keypad Enter */
            *code = 13;
            *text = "";
            return 1;
        case 0x35: /* Escape */
            *code = 27;
            *text = mods;
            return 1;
        case 0x73: /* Home */
            *code = 36;
            *text = mods;
            return 1;
        case 0x7B: /* Left */
            *code = 37;
            *text = mods;
            return 1;
        case 0x7E: /* Up */
            *code = 38;
            *text = mods;
            return 1;
        case 0x7C: /* Right */
            *code = 39;
            *text = mods;
            return 1;
        case 0x7D: /* Down */
            *code = 40;
            *text = mods;
            return 1;
        case 0x74: /* Page Up */
            *code = 33;
            *text = mods;
            return 1;
        case 0x79: /* Page Down */
            *code = 34;
            *text = mods;
            return 1;
        case 0x77: /* End */
            *code = 35;
            *text = mods;
            return 1;
        case 0x75: /* Forward delete */
            *code = 46;
            *text = mods;
            return 1;
        default:
            break;
    }
    if (ctrl) {
        NSString *chars = [event charactersIgnoringModifiers];
        unichar ch = chars.length > 0 ? [chars characterAtIndex:0] : 0;
        if (ch >= 'a' && ch <= 'z') {
            ch = (unichar)(ch - 'a' + 'A');
        }
        if (ch >= 'A' && ch <= 'Z') {
            *code = (int32_t)ch;
            *text = shift ? "ctrl+shift" : "ctrl";
            return 1;
        }
    }
    return 0;
}

static void rg_cocoa_feed_key(int64_t win_id, NSEvent *event) {
    if (win_id == 0) {
        return;
    }
    int32_t code = 0;
    const char *text = "";
    if (rg_cocoa_special([event keyCode], event, &code, &text)) {
        RgCocoaEvent ev;
        memset(&ev, 0, sizeof(ev));
        ev.kind = RG_COCOA_KEY;
        ev.id = win_id;
        ev.code = code;
        strncpy(ev.text, text, sizeof(ev.text) - 1);
        rg_cocoa_push(ev);
        return;
    }
    NSString *chars = [event characters];
    if (chars.length == 0) {
        return;
    }
    unichar ch = [chars characterAtIndex:0];
    if (ch == 9) {
        return;
    }
    RgCocoaEvent ev;
    memset(&ev, 0, sizeof(ev));
    ev.kind = RG_COCOA_KEY;
    ev.id = win_id;
    if (ch == 8 || ch == 13) {
        ev.code = (int32_t)ch;
        rg_cocoa_push(ev);
        return;
    }
    if (ch < 32 || ch == 127) {
        return;
    }
    NSString *one = [chars substringToIndex:1];
    const char *utf8 = [one UTF8String];
    ev.code = (int32_t)ch;
    if (utf8 != NULL) {
        strncpy(ev.text, utf8, sizeof(ev.text) - 1);
    }
    rg_cocoa_push(ev);
}

@implementation RGCocoaView

- (BOOL)isFlipped {
    return YES;
}

- (BOOL)acceptsFirstResponder {
    return YES;
}

- (BOOL)acceptsFirstMouse:(NSEvent *)event {
    (void)event;
    return YES;
}

- (void)drawRect:(NSRect)dirty {
    (void)dirty;
    if (self.pixels == nil || self.fbW < 1 || self.fbH < 1) {
        [[NSColor colorWithCalibratedRed:0.949 green:0.949 blue:0.949 alpha:1.0] setFill];
        NSRectFill([self bounds]);
        return;
    }
    CGColorSpaceRef space = CGColorSpaceCreateDeviceRGB();
    CGDataProviderRef provider = CGDataProviderCreateWithCFData((__bridge CFDataRef)self.pixels);
    CGImageRef image = CGImageCreate((size_t)self.fbW, (size_t)self.fbH, 8, 32, (size_t)self.fbW * 4, space,
            kCGBitmapByteOrder32Little | kCGImageAlphaNoneSkipFirst, provider, NULL, false, kCGRenderingIntentDefault);
    if (image != NULL) {
        CGContextRef ctx = [[NSGraphicsContext currentContext] CGContext];
        CGContextSaveGState(ctx);
        /* The view is flipped so mouse y matches Win32/X11. CGImage still
         * draws from the lower-left, so flip the bitmap back into place. */
        CGContextTranslateCTM(ctx, 0.0, [self bounds].size.height);
        CGContextScaleCTM(ctx, 1.0, -1.0);
        CGContextDrawImage(ctx, CGRectMake(0.0, 0.0, [self bounds].size.width, [self bounds].size.height), image);
        CGContextRestoreGState(ctx);
        CGImageRelease(image);
    }
    CGDataProviderRelease(provider);
    CGColorSpaceRelease(space);
}

- (void)resetCursorRects {
    NSCursor *cursor = [NSCursor arrowCursor];
    if (self.cursorKind == 1) {
        cursor = [NSCursor pointingHandCursor];
    } else if (self.cursorKind == 2) {
        cursor = [NSCursor IBeamCursor];
    }
    [self addCursorRect:[self bounds] cursor:cursor];
}

- (void)mouseMoved:(NSEvent *)event {
    int32_t x = 0;
    int32_t y = 0;
    rg_cocoa_point(self, event, &x, &y);
    RgCocoaEvent ev;
    memset(&ev, 0, sizeof(ev));
    ev.kind = RG_COCOA_MOUSE;
    ev.id = self.winId;
    ev.x = x;
    ev.y = y;
    ev.a = RG_COCOA_MOVE;
    rg_cocoa_push(ev);
}

- (void)mouseDragged:(NSEvent *)event {
    [self mouseMoved:event];
}

- (void)mouseDown:(NSEvent *)event {
    int32_t x = 0;
    int32_t y = 0;
    rg_cocoa_point(self, event, &x, &y);
    RgCocoaEvent ev;
    memset(&ev, 0, sizeof(ev));
    ev.kind = RG_COCOA_MOUSE;
    ev.id = self.winId;
    ev.x = x;
    ev.y = y;
    ev.a = RG_COCOA_LEFT_DOWN;
    rg_cocoa_push(ev);
}

- (void)mouseUp:(NSEvent *)event {
    int32_t x = 0;
    int32_t y = 0;
    rg_cocoa_point(self, event, &x, &y);
    RgCocoaEvent ev;
    memset(&ev, 0, sizeof(ev));
    ev.kind = RG_COCOA_MOUSE;
    ev.id = self.winId;
    ev.x = x;
    ev.y = y;
    ev.a = RG_COCOA_LEFT_UP;
    rg_cocoa_push(ev);
}

- (void)rightMouseUp:(NSEvent *)event {
    int32_t x = 0;
    int32_t y = 0;
    rg_cocoa_point(self, event, &x, &y);
    RgCocoaEvent ev;
    memset(&ev, 0, sizeof(ev));
    ev.kind = RG_COCOA_MOUSE;
    ev.id = self.winId;
    ev.x = x;
    ev.y = y;
    ev.a = RG_COCOA_RIGHT_UP;
    rg_cocoa_push(ev);
}

- (void)scrollWheel:(NSEvent *)event {
    int32_t x = 0;
    int32_t y = 0;
    rg_cocoa_point(self, event, &x, &y);
    CGFloat dy = [event scrollingDeltaY];
    int32_t delta = 0;
    if ([event hasPreciseScrollingDeltas]) {
        delta = (int32_t)llround(dy * 12.0);
    } else if (dy > 0.0) {
        delta = 120;
    } else if (dy < 0.0) {
        delta = -120;
    }
    if (delta == 0) {
        return;
    }
    RgCocoaEvent ev;
    memset(&ev, 0, sizeof(ev));
    ev.kind = RG_COCOA_WHEEL;
    ev.id = self.winId;
    ev.x = x;
    ev.y = y;
    ev.a = delta;
    rg_cocoa_push(ev);
}

- (void)keyDown:(NSEvent *)event {
    rg_cocoa_feed_key(self.winId, event);
}

@end

@implementation RGCocoaWindow

- (BOOL)canBecomeKeyWindow {
    return YES;
}

- (BOOL)canBecomeMainWindow {
    return YES;
}

- (void)windowDidResize:(NSNotification *)notification {
    (void)notification;
    NSRect content = [self contentRectForFrameRect:[self frame]];
    RgCocoaEvent ev;
    memset(&ev, 0, sizeof(ev));
    ev.kind = RG_COCOA_RESIZE;
    ev.id = self.winId;
    ev.a = (int32_t)llround(content.size.width);
    ev.b = (int32_t)llround(content.size.height);
    if (ev.a > 0 && ev.b > 0) {
        rg_cocoa_push(ev);
    }
}

- (BOOL)windowShouldClose:(NSWindow *)sender {
    (void)sender;
    RgCocoaEvent ev;
    memset(&ev, 0, sizeof(ev));
    ev.kind = RG_COCOA_CLOSE;
    ev.id = self.winId;
    rg_cocoa_push(ev);
    return YES;
}

- (void)windowWillClose:(NSNotification *)notification {
    (void)notification;
    rg_cocoa_unbind(self);
    rg_cocoa_disown(self);
}

@end

@interface RGCocoaAppDelegate : NSObject <NSApplicationDelegate>
@end

@implementation RGCocoaAppDelegate

- (BOOL)applicationShouldTerminateAfterLastWindowClosed:(NSApplication *)sender {
    (void)sender;
    return NO;
}

- (NSMenu *)applicationDockMenu:(NSApplication *)sender {
    (void) sender;
    return g_dock_menu;
}

@end

static int32_t rg_cocoa_boot(void) {
    if (g_app_ready) {
        return 1;
    }
    if (!rg_cocoa_on_main()) {
        return 0;
    }
    CFDictionaryRef session = CGSessionCopyCurrentDictionary();
    if (session == NULL) {
        return 0;
    }
    CFRelease(session);
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        RGCocoaAppDelegate *delegate = [[RGCocoaAppDelegate alloc] init];
        [NSApp setDelegate:delegate];
        [NSApp finishLaunching];
        [[NSNotificationCenter defaultCenter] addObserverForName:NSWindowDidBecomeKeyNotification
                                                          object:nil
                                                           queue:nil
                                                      usingBlock:^(NSNotification *note) {
                                                          NSWindow *window = note.object;
                                                          if ([window.contentView isKindOfClass:[RGCocoaView class]]) {
                                                              [window makeFirstResponder:window.contentView];
                                                          }
                                                      }];
    }
    g_app_ready = 1;
    return 1;
}

int rg_cocoa_available(void) {
    const char *headless = getenv("RG_UI_HEADLESS");
    if (headless != NULL && headless[0] != '\0' && strcmp(headless, "0") != 0 && strcasecmp(headless, "false") != 0) {
        return 0;
    }
    if (!rg_cocoa_on_main()) {
        return 0;
    }
    CFDictionaryRef session = CGSessionCopyCurrentDictionary();
    if (session == NULL) {
        return 0;
    }
    CFRelease(session);
    return 1;
}

void *rg_cocoa_open(int64_t id, const char *title, int32_t w, int32_t h, int32_t visible) {
    if (!rg_cocoa_available() || !rg_cocoa_boot()) {
        return NULL;
    }
    if (w < 1) {
        w = 1;
    }
    if (h < 1) {
        h = 1;
    }
    __block void *hwnd = NULL;
    @autoreleasepool {
        NSRect rect = NSMakeRect(0.0, 0.0, (CGFloat)w, (CGFloat)h);
        NSUInteger style = NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskMiniaturizable
                | NSWindowStyleMaskResizable;
        RGCocoaWindow *window = [[RGCocoaWindow alloc] initWithContentRect:rect
                                                                styleMask:style
                                                                  backing:NSBackingStoreBuffered
                                                                    defer:NO];
        if (window == nil) {
            return NULL;
        }
        window.winId = id;
        window.delegate = window;
        window.releasedWhenClosed = NO;
        window.acceptsMouseMovedEvents = YES;
        [window setTitle:rg_cocoa_ns(title)];
        RGCocoaView *view = [[RGCocoaView alloc] initWithFrame:rect];
        view.winId = id;
        view.fbW = w;
        view.fbH = h;
        [window setContentView:view];
        [window setContentSize:NSMakeSize((CGFloat)w, (CGFloat)h)];
        [window makeFirstResponder:view];
        NSTrackingArea *track = [[NSTrackingArea alloc]
                initWithRect:NSZeroRect
                     options:NSTrackingMouseMoved | NSTrackingActiveInKeyWindow | NSTrackingInVisibleRect
                       owner:view
                    userInfo:nil];
        [view addTrackingArea:track];
        rg_cocoa_bind(window, id);
        rg_cocoa_own(window);
        [window center];
        if (visible) {
            [window makeKeyAndOrderFront:nil];
            [NSApp activateIgnoringOtherApps:YES];
        }
        hwnd = (__bridge void *)window;
    }
    return hwnd;
}

void rg_cocoa_destroy(void *hwnd) {
    if (hwnd == NULL || !rg_cocoa_on_main()) {
        return;
    }
    @autoreleasepool {
        NSWindow *window = (__bridge NSWindow *)hwnd;
        rg_cocoa_unbind(window);
        [window close];
        rg_cocoa_disown(window);
    }
}

void rg_cocoa_show(void *hwnd, int32_t visible) {
    if (hwnd == NULL || !rg_cocoa_on_main()) {
        return;
    }
    @autoreleasepool {
        NSWindow *window = (__bridge NSWindow *)hwnd;
        if (visible) {
            [window makeKeyAndOrderFront:nil];
            [NSApp activateIgnoringOtherApps:YES];
        } else {
            [window orderOut:nil];
        }
    }
}

void rg_cocoa_set_title(void *hwnd, const char *title) {
    if (hwnd == NULL || !rg_cocoa_on_main()) {
        return;
    }
    @autoreleasepool {
        NSWindow *window = (__bridge NSWindow *)hwnd;
        [window setTitle:rg_cocoa_ns(title)];
    }
}

void rg_cocoa_set_client_size(void *hwnd, int32_t w, int32_t h) {
    if (hwnd == NULL || !rg_cocoa_on_main()) {
        return;
    }
    if (w < 1) {
        w = 1;
    }
    if (h < 1) {
        h = 1;
    }
    @autoreleasepool {
        NSWindow *window = (__bridge NSWindow *)hwnd;
        [window setContentSize:NSMakeSize((CGFloat)w, (CGFloat)h)];
    }
}

void rg_cocoa_present(void *hwnd, const uint32_t *fb, int32_t w, int32_t h) {
    RGCocoaView *view = rg_cocoa_view(hwnd);
    if (view == nil || fb == NULL || w < 1 || h < 1 || !rg_cocoa_on_main()) {
        return;
    }
    @autoreleasepool {
        NSUInteger bytes = (NSUInteger)w * (NSUInteger)h * 4u;
        view.pixels = [NSMutableData dataWithBytes:fb length:bytes];
        view.fbW = w;
        view.fbH = h;
        [view setNeedsDisplay:YES];
        [view displayIfNeeded];
    }
}

void rg_cocoa_set_cursor(void *hwnd, int32_t kind) {
    RGCocoaView *view = rg_cocoa_view(hwnd);
    if (view == nil || !rg_cocoa_on_main()) {
        return;
    }
    view.cursorKind = kind;
    [[view window] invalidateCursorRectsForView:view];
}

int32_t rg_cocoa_pump(RgCocoaEvent *out, int32_t cap) {
    if (!g_app_ready || !rg_cocoa_on_main()) {
        return 0;
    }
    @autoreleasepool {
        NSEvent *event = nil;
        while ((event = [NSApp nextEventMatchingMask:NSEventMaskAny
                                          untilDate:[NSDate distantPast]
                                             inMode:NSDefaultRunLoopMode
                                            dequeue:YES]) != nil) {
            [NSApp sendEvent:event];
        }
        [[NSRunLoop currentRunLoop] runMode:NSDefaultRunLoopMode beforeDate:[NSDate distantPast]];
    }
    int32_t n = g_event_n;
    if (out != NULL && cap > 0) {
        if (n > cap) {
            n = cap;
        }
        memcpy(out, g_events, (size_t)n * sizeof(RgCocoaEvent));
    }
    g_event_n = 0;
    return n;
}

void rg_cocoa_clipboard_set(const char *s) {
    if (!rg_cocoa_boot()) {
        return;
    }
    @autoreleasepool {
        NSPasteboard *board = [NSPasteboard generalPasteboard];
        [board clearContents];
        [board setString:rg_cocoa_ns(s) forType:NSPasteboardTypeString];
    }
}

static NSStatusItem *g_status_item;
static char g_desk_kind[16][32];
static char g_desk_text[16][128];
static int32_t g_desk_n;

static void rg_cocoa_desk_push(const char *kind, const char *text) {
    if (g_desk_n >= 16 || kind == NULL) {
        return;
    }
    memset(g_desk_kind[g_desk_n], 0, sizeof(g_desk_kind[0]));
    memset(g_desk_text[g_desk_n], 0, sizeof(g_desk_text[0]));
    strncpy(g_desk_kind[g_desk_n], kind, sizeof(g_desk_kind[0]) - 1);
    if (text != NULL) {
        strncpy(g_desk_text[g_desk_n], text, sizeof(g_desk_text[0]) - 1);
    }
    g_desk_n++;
}

@interface RGCocoaDeskTarget : NSObject
- (void)menuPicked:(id)sender;
- (void)dockPicked:(id)sender;
@end

@implementation RGCocoaDeskTarget
- (void)menuPicked:(id)sender {
    NSMenuItem *item = (NSMenuItem *) sender;
    const char *label = item.title.UTF8String;
    rg_cocoa_desk_push("menu", label == NULL ? "" : label);
}
- (void)dockPicked:(id)sender {
    NSMenuItem *item = (NSMenuItem *) sender;
    const char *label = item.title.UTF8String;
    rg_cocoa_desk_push("dock", label == NULL ? "" : label);
}
@end

static RGCocoaDeskTarget *rg_cocoa_desk_target(void) {
    static RGCocoaDeskTarget *target;
    if (target == nil) {
        target = [[RGCocoaDeskTarget alloc] init];
    }
    return target;
}

static NSWindow *rg_cocoa_front_window(void) {
    NSWindow *key = [NSApp keyWindow];
    if (key != nil) {
        return key;
    }
    for (NSWindow *window in [NSApp windows]) {
        if ([window isKindOfClass:[RGCocoaWindow class]]) {
            return window;
        }
    }
    return nil;
}

int rg_cocoa_menu_bar(const char *title) {
    if (!rg_cocoa_available() || !rg_cocoa_boot()) {
        return 0;
    }
    @autoreleasepool {
        if (g_status_item == nil) {
            g_status_item = [[NSStatusBar systemStatusBar] statusItemWithLength:NSVariableStatusItemLength];
        }
        g_status_item.button.title = rg_cocoa_ns(title);
        if (g_status_item.menu == nil) {
            g_status_item.menu = [[NSMenu alloc] initWithTitle:rg_cocoa_ns(title)];
        }
    }
    return g_status_item != nil;
}

int rg_cocoa_menu_item(const char *label) {
    if (g_status_item == nil || g_status_item.menu == nil) {
        return 0;
    }
    @autoreleasepool {
        NSMenuItem *item = [[NSMenuItem alloc] initWithTitle:rg_cocoa_ns(label)
                                                      action:@selector(menuPicked:)
                                               keyEquivalent:@""];
        item.target = rg_cocoa_desk_target();
        [g_status_item.menu addItem:item];
    }
    return 1;
}

void rg_cocoa_menu_clear(void) {
    if (g_status_item != nil) {
        [[NSStatusBar systemStatusBar] removeStatusItem:g_status_item];
        g_status_item = nil;
    }
}

int rg_cocoa_dock_badge(const char *text) {
    if (!rg_cocoa_available() || !rg_cocoa_boot()) {
        return 0;
    }
    @autoreleasepool {
        NSString *label = rg_cocoa_ns(text);
        [NSApp dockTile].badgeLabel = (text == NULL || text[0] == '\0') ? nil : label;
        [[NSApp dockTile] display];
    }
    return 1;
}

int rg_cocoa_dock_menu(const char *items) {
    if (!rg_cocoa_available() || !rg_cocoa_boot()) {
        return 0;
    }
    @autoreleasepool {
        NSMenu *menu = [[NSMenu alloc] initWithTitle:@"Dock"];
        NSString *all = rg_cocoa_ns(items);
        for (NSString *line in [all componentsSeparatedByString:@"\n"]) {
            if (line.length == 0) {
                continue;
            }
            NSMenuItem *item = [[NSMenuItem alloc] initWithTitle:line
                                                          action:@selector(dockPicked:)
                                                   keyEquivalent:@""];
            item.target = rg_cocoa_desk_target();
            [menu addItem:item];
        }
        g_dock_menu = menu;
    }
    return 1;
}

int rg_cocoa_titlebar(int on) {
    NSWindow *window;
    if (!rg_cocoa_available() || !rg_cocoa_boot()) {
        return 0;
    }
    window = rg_cocoa_front_window();
    if (window == nil) {
        return 0;
    }
    if (on) {
        window.styleMask |= NSWindowStyleMaskFullSizeContentView;
        window.titlebarAppearsTransparent = YES;
        window.titleVisibility = NSWindowTitleHidden;
    } else {
        window.styleMask &= ~NSWindowStyleMaskFullSizeContentView;
        window.titlebarAppearsTransparent = NO;
        window.titleVisibility = NSWindowTitleVisible;
    }
    return 1;
}

int rg_cocoa_vibrancy(int on) {
    NSWindow *window;
    if (!rg_cocoa_available() || !rg_cocoa_boot()) {
        return 0;
    }
    window = rg_cocoa_front_window();
    if (window == nil || window.contentView == nil) {
        return 0;
    }
    @autoreleasepool {
        NSView *content = window.contentView;
        if (on) {
            NSVisualEffectView *effect = [[NSVisualEffectView alloc] initWithFrame:content.bounds];
            effect.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
            effect.blendingMode = NSVisualEffectBlendingModeBehindWindow;
            effect.state = NSVisualEffectStateActive;
            window.contentView = effect;
            content.frame = effect.bounds;
            [effect addSubview:content];
        } else if ([content isKindOfClass:[NSVisualEffectView class]] && content.subviews.count > 0) {
            NSView *inner = content.subviews[0];
            [inner removeFromSuperview];
            window.contentView = inner;
        }
    }
    return 1;
}

void rg_cocoa_desk_pump(void) {
}

int rg_cocoa_desk_take(char *kind, int kind_cap, char *text, int text_cap) {
    int32_t i;
    if (g_desk_n <= 0) {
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
    for (i = 1; i < g_desk_n; i++) {
        memcpy(g_desk_kind[i - 1], g_desk_kind[i], sizeof(g_desk_kind[0]));
        memcpy(g_desk_text[i - 1], g_desk_text[i], sizeof(g_desk_text[0]));
    }
    g_desk_n--;
    return 1;
}
