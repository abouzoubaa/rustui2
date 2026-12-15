// Observe the actual renderer layers. Do not replace GPUI's delegate or set any flags.
#import <AppKit/AppKit.h>
#import <QuartzCore/CAMetalLayer.h>

static void require(BOOL condition, NSString *message) {
    if (!condition) {
        fprintf(stderr, "FAIL: %s\n", message.UTF8String);
        exit(2);
    }
}

static NSView *onlyChild(NSView *parent, NSString *name) {
    NSView *match = nil;
    for (NSView *view in parent.subviews) {
        if ([view isKindOfClass:NSClassFromString(name)]) {
            require(!match, [@"ambiguous " stringByAppendingString:name]);
            match = view;
        }
    }
    require(match != nil, [@"missing " stringByAppendingString:name]);
    return match;
}

static void readFlags(NSWindow *window, const char *step) {
    NSView *view = onlyChild(window.contentView, @"GPUIView");
    CAMetalLayer *base = (CAMetalLayer *)view.layer;
    require([base isKindOfClass:CAMetalLayer.class] && base.device, @"missing base Metal layer");
    NSMutableArray<CAMetalLayer *> *overlays = [NSMutableArray array];
    for (NSView *child in view.subviews) {
        if (![child isKindOfClass:NSClassFromString(@"GPUIOverlayView")]) continue;
        CAMetalLayer *layer = (CAMetalLayer *)child.layer;
        require([layer isKindOfClass:CAMetalLayer.class] && layer.device && layer != base
                && ![overlays containsObject:layer], @"missing or duplicate overlay Metal layer");
        [overlays addObject:layer];
    }
    require(overlays.count == 2, @"expected default and additional GPUI overlays");
    printf("%s %d %d %d %d\n", step, !!(window.styleMask & NSWindowStyleMaskFullScreen),
           base.displaySyncEnabled, overlays[0].displaySyncEnabled, overlays[1].displaySyncEnabled);
    fflush(stdout);
}

void check_display_sync(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        NSWindow *window = nil;
        for (NSWindow *candidate in NSApp.windows) {
            if ([candidate isKindOfClass:NSClassFromString(@"GPUIWindow")]) {
                require(!window, @"multiple GPUI windows");
                window = candidate;
            }
        }
        require(window.visible && window.screen, @"missing visible GPUI window");
        readFlags(window, "windowed");
        NSArray *names = @[NSWindowWillEnterFullScreenNotification, NSWindowDidEnterFullScreenNotification,
                           NSWindowWillExitFullScreenNotification, NSWindowDidExitFullScreenNotification];
        __block NSUInteger next = 0;
        for (NSNotificationName name in names) {
            [NSNotificationCenter.defaultCenter addObserverForName:name object:window queue:nil
                usingBlock:^(NSNotification *note) {
                    NSUInteger index = [names indexOfObject:note.name];
                    require(index == next, @"out-of-order fullscreen notification");
                    ++next;
                    // Read after the delegate has processed this notification. Reject a
                    // coalesced observation rather than attributing it to the wrong step.
                    dispatch_async(dispatch_get_main_queue(), ^{
                        require(next == index + 1, @"missed fullscreen boundary");
                        const char *steps[] = {"will-enter", "did-enter", "will-exit", "did-exit"};
                        readFlags(window, steps[index]);
                        if (index == 1) {
                            [window toggleFullScreen:nil];
                        } else if (index == 3) {
                            dispatch_async(dispatch_get_main_queue(), ^{
                                readFlags(window, "restored");
                                exit(0);
                            });
                        }
                    });
                }];
        }
        [window toggleFullScreen:nil];
    });
}
