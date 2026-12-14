// A nonactivating guide owned by the Notifications page. All calls are on the
// main thread. The OS controls the permission switch and the native prompt.
#import <Cocoa/Cocoa.h>
#import <QuartzCore/QuartzCore.h>

typedef NS_ENUM(int, GuideState) { GuideHidden, GuideVisible, GuideBack, GuideClosed };

// Match the running app by bundle ID, then its frontmost regular window by PID.
// Only window metadata is needed. No screenshots, window titles or AX access.
static NSRect settingsFrame(void) {
    NSRunningApplication *app = NSWorkspace.sharedWorkspace.frontmostApplication;
    if (![app.bundleIdentifier isEqualToString:@"com.apple.systempreferences"])
        return NSZeroRect;
    NSArray *windows = CFBridgingRelease(CGWindowListCopyWindowInfo(
        kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements, kCGNullWindowID));
    for (NSDictionary *info in windows) {
        if ([info[(__bridge NSString *)kCGWindowOwnerPID] intValue] != app.processIdentifier ||
            [info[(__bridge NSString *)kCGWindowLayer] intValue] != 0)
            continue;
        CGRect rect;
        NSDictionary *bounds = info[(__bridge NSString *)kCGWindowBounds];
        if (!bounds || !CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)bounds, &rect)
            || rect.size.width < 460 || rect.size.height < 330)
            continue;
        // Core Graphics starts at the primary screen's top left. AppKit starts
        // at its bottom left, also when a second display has negative origins.
        rect.origin.y = NSMaxY(NSScreen.screens.firstObject.frame) - NSMaxY(rect);
        return rect;
    }
    return NSZeroRect;
}

// Prefer just outside the settings window. When there is no space below,
// sit low in its content area, away from the Allow Notifications switch.
static NSRect guideFrame(NSRect settings, NSRect screen) {
    const CGFloat width = 412, height = 108, inset = 12;
    CGFloat x = NSMidX(settings) + MIN(105, (NSWidth(settings) - width) / 2 - inset) - width / 2;
    CGFloat y = NSMinY(settings) - height - inset;
    if (y < NSMinY(screen) + inset) y = NSMinY(settings) + inset;
    x = MAX(NSMinX(screen) + inset, MIN(x, NSMaxX(screen) - width - inset));
    y = MAX(NSMinY(screen) + inset, MIN(y, NSMaxY(screen) - height - inset));
    return NSMakeRect(round(x), round(y), width, height);
}

@interface NimbraNotificationPanel : NSPanel
@property(nonatomic, strong) NSTextField *instruction;
@property(nonatomic, strong) NSTextField *detail;
@property(nonatomic, strong) NSButton *back;
@property(nonatomic, strong) NSButton *dismiss;
@property(nonatomic) GuideState outcome;
@end

@implementation NimbraNotificationPanel

- (instancetype)initWithBack:(NSString *)back close:(NSString *)close {
    self = [super initWithContentRect:NSMakeRect(0, 0, 412, 108)
                           styleMask:NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel
                             backing:NSBackingStoreBuffered defer:NO];
    if (!self) return nil;
    self.releasedWhenClosed = NO;
    self.hidesOnDeactivate = NO;
    self.becomesKeyOnlyIfNeeded = YES;
    self.level = NSFloatingWindowLevel;
    self.collectionBehavior = NSWindowCollectionBehaviorCanJoinAllSpaces |
        NSWindowCollectionBehaviorFullScreenAuxiliary | NSWindowCollectionBehaviorIgnoresCycle;
    self.opaque = NO;
    self.backgroundColor = NSColor.clearColor;
    self.hasShadow = YES;
    self.title = @"Nimbra";

    NSVisualEffectView *card = [[NSVisualEffectView alloc] initWithFrame:self.contentView.bounds];
    card.material = NSVisualEffectMaterialPopover;
    card.blendingMode = NSVisualEffectBlendingModeBehindWindow;
    card.state = NSVisualEffectStateActive;
    card.wantsLayer = YES;
    card.layer.cornerRadius = 18;
    card.layer.masksToBounds = YES;
    self.contentView = card;

    NSImageView *icon = [NSImageView imageViewWithImage:NSApp.applicationIconImage];
    icon.frame = NSMakeRect(16, 43, 48, 48);
    icon.imageScaling = NSImageScaleProportionallyUpOrDown;
    [card addSubview:icon];

    _instruction = [NSTextField labelWithString:@""];
    _instruction.font = [NSFont systemFontOfSize:15 weight:NSFontWeightSemibold];
    _instruction.frame = NSMakeRect(76, 67, 292, 23);
    _instruction.lineBreakMode = NSLineBreakByTruncatingTail;
    [card addSubview:_instruction];
    _detail = [NSTextField labelWithString:@""];
    _detail.font = [NSFont systemFontOfSize:13];
    _detail.textColor = NSColor.secondaryLabelColor;
    _detail.frame = NSMakeRect(76, 46, 318, 20);
    _detail.lineBreakMode = NSLineBreakByTruncatingTail;
    [card addSubview:_detail];

    _back = [NSButton buttonWithTitle:back target:self action:@selector(goBack:)];
    [_back sizeToFit];
    [_back setFrameOrigin:NSMakePoint(70, 9)];
    [card addSubview:_back];

    NSImage *cross = [NSImage imageWithSystemSymbolName:@"xmark.circle.fill" accessibilityDescription:close];
    _dismiss = [NSButton buttonWithImage:cross target:self action:@selector(dismissGuide:)];
    _dismiss.bordered = NO;
    _dismiss.contentTintColor = NSColor.secondaryLabelColor;
    _dismiss.frame = NSMakeRect(376, 72, 24, 24);
    _dismiss.toolTip = close;
    [_dismiss setAccessibilityLabel:close];
    [card addSubview:_dismiss];

    // Do not float over another app, even between position checks.
    [NSWorkspace.sharedWorkspace.notificationCenter addObserver:self
        selector:@selector(activationChanged:) name:NSWorkspaceDidActivateApplicationNotification object:nil];
    return self;
}

- (void)dealloc {
    [NSWorkspace.sharedWorkspace.notificationCenter removeObserver:self];
}

- (void)activationChanged:(NSNotification *)note {
    NSRunningApplication *app = note.userInfo[NSWorkspaceApplicationKey];
    if (![app.bundleIdentifier isEqualToString:@"com.apple.systempreferences"])
        [self orderOut:nil];
}

- (void)goBack:(id)sender {
    self.outcome = GuideBack;
    [self orderOut:nil];
}

- (void)dismissGuide:(id)sender {
    self.outcome = GuideClosed;
    [self orderOut:nil];
}

- (GuideState)follow:(NSRect)settings title:(NSString *)title detail:(NSString *)detail {
    if (self.outcome != GuideHidden) return self.outcome;
    if (NSIsEmptyRect(settings)) {
        if (self.visible) [self orderOut:nil];
        return GuideHidden;
    }
    NSScreen *screen = nil;
    CGFloat largest = 0;
    for (NSScreen *candidate in NSScreen.screens) {
        NSRect overlap = NSIntersectionRect(settings, candidate.visibleFrame);
        CGFloat area = NSWidth(overlap) * NSHeight(overlap);
        if (area > largest) {
            screen = candidate;
            largest = area;
        }
    }
    if (!screen) {
        [self orderOut:nil];
        return GuideHidden;
    }
    if (![self.instruction.stringValue isEqualToString:title]) {
        self.instruction.stringValue = title;
        self.instruction.toolTip = title;
    }
    if (![self.detail.stringValue isEqualToString:detail]) {
        self.detail.stringValue = detail;
        self.detail.toolTip = detail;
    }
    NSRect frame = guideFrame(settings, screen.visibleFrame);
    if (!NSEqualRects(self.frame, frame)) [self setFrame:frame display:YES];
    if (!self.visible) [self orderFrontRegardless];
    return GuideVisible;
}
@end

// Rust owns one retained reference for the lifetime of the foreground task.
void *NimbraGuideCreate(const char *back, const char *close) {
    return (__bridge_retained void *)[[NimbraNotificationPanel alloc]
        initWithBack:@(back) close:@(close)];
}

int NimbraGuideTrack(void *handle, const char *title, const char *detail) {
    @autoreleasepool {
        NimbraNotificationPanel *panel = (__bridge NimbraNotificationPanel *)handle;
        return [panel follow:settingsFrame() title:@(title) detail:@(detail)];
    }
}

void NimbraGuideDestroy(void *handle) {
    NimbraNotificationPanel *panel = (__bridge_transfer NimbraNotificationPanel *)handle;
    [panel orderOut:nil];
}
