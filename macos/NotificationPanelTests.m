// Exercise real AppKit controls against synthetic System Settings geometry.
// Never open System Settings, request permission or send a notification in CI.
#import "NotificationPanel.m"
#include <assert.h>

int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        [NSApp finishLaunching];

        NSRect screen = NSMakeRect(-1440, -180, 1440, 900);
        NSRect settings = NSMakeRect(-1270, 100, 720, 600);
        NSRect below = guideFrame(settings, screen);
        assert(NSContainsRect(screen, below));
        assert(NSMaxY(below) < NSMinY(settings));
        settings.origin.y = NSMinY(screen);
        NSRect inside = guideFrame(settings, screen);
        assert(NSContainsRect(settings, inside));
        settings.origin.x = -470;
        assert(NSContainsRect(screen, guideFrame(settings, screen)));

        NSRect frame = NSScreen.mainScreen.visibleFrame;
        NSRect target = NSMakeRect(NSMinX(frame) + 10, NSMinY(frame) + 10, 620, 480);
        for (int back = 0; back <= 1; ++back) {
            void *handle = NimbraGuideCreate("Back to Nimbra", "Close notification guide");
            assert(handle != NULL);
            NimbraNotificationPanel *panel = (__bridge NimbraNotificationPanel *)handle;
            assert(panel.styleMask & NSWindowStyleMaskNonactivatingPanel);
            assert(!panel.hidesOnDeactivate);
            assert([panel follow:target title:@"Turn on Allow Notifications"
                         detail:@"Notifications → Nimbra"] == GuideVisible);
            assert(panel.visible && ![panel isKeyWindow]);
            assert(panel.instruction.fittingSize.width <= NSWidth(panel.instruction.frame));
            assert(!NSIntersectsRect(panel.instruction.frame, panel.dismiss.frame));
            assert([panel follow:NSZeroRect title:@"" detail:@""] == GuideHidden);
            assert(!panel.visible);
            [panel follow:target title:@"Choose Banners or Alerts" detail:@"Notifications → Nimbra"];
            assert([panel.instruction.stringValue isEqualToString:@"Choose Banners or Alerts"]);
            [(back ? panel.back : panel.dismiss) performClick:nil];
            assert(!panel.visible);
            assert([panel follow:target title:@"" detail:@""] == (back ? GuideBack : GuideClosed));
            NimbraGuideDestroy(handle);
        }
        puts("Notification panel placement, activation, guidance and dismissal passed");
    }
}
