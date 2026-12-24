// Thin shell around the Rust side (src/mobile.rs): screen, touches and keyboard.
#define GLES_SILENCE_DEPRECATION
#import <AVFoundation/AVFoundation.h>
#import <GLKit/GLKit.h>
#import <OpenGLES/ES3/gl.h>
#import <UIKit/UIKit.h>
#include <stdbool.h>
#if TARGET_OS_SIMULATOR
#import <notify.h>
#endif

void fg_init(const char *home);
void fg_start(void);
void fg_resize(float w, float h, float scale, float left, float top, float right, float bottom);
void fg_touch(int phase, uint64_t id, float x, float y);
void fg_text(const char *s);
void fg_key(int k);
int fg_fps(void);
void fg_pause(void);
bool fg_frame(void);
bool fg_clip(char *to, size_t room);
void fg_given(bool ok);

@interface Screen : GLKView <UIKeyInput>
@property(nonatomic) BOOL typing;
@property(nonatomic) CGFloat keyboard;
@end
@implementation Screen
- (UITextAutocorrectionType)autocorrectionType { return UITextAutocorrectionTypeNo; }
- (UITextAutocapitalizationType)autocapitalizationType { return UITextAutocapitalizationTypeWords; }
- (UITextSpellCheckingType)spellCheckingType { return UITextSpellCheckingTypeNo; }
- (UITextSmartQuotesType)smartQuotesType { return UITextSmartQuotesTypeNo; }
- (UITextSmartDashesType)smartDashesType { return UITextSmartDashesTypeNo; }
- (UIKeyboardAppearance)keyboardAppearance { return UIKeyboardAppearanceDark; }
- (UIReturnKeyType)returnKeyType { return UIReturnKeyDone; }
- (BOOL)canBecomeFirstResponder { return self.typing; }
- (BOOL)hasText { return YES; }
- (void)insertText:(NSString *)s { if ([s isEqualToString:@"\n"]) fg_key(1); else fg_text(s.UTF8String); }
- (void)deleteBackward { fg_key(0); }
- (void)send:(NSSet<UITouch *> *)l phase:(int)p {
    CGFloat s = self.contentScaleFactor;
    for (UITouch *t in l) { CGPoint q = [t locationInView:self]; fg_touch(p, (uint64_t)(uintptr_t)t, q.x * s, q.y * s); }
   
}
- (void)touchesBegan:(NSSet *)l withEvent:(UIEvent *)e { [self send:l phase:0]; }
- (void)touchesMoved:(NSSet *)l withEvent:(UIEvent *)e { [self send:l phase:1]; }
- (void)touchesEnded:(NSSet *)l withEvent:(UIEvent *)e { [self send:l phase:2]; }
- (void)touchesCancelled:(NSSet *)l withEvent:(UIEvent *)e { [self send:l phase:3]; }
@end

@interface Main : UIViewController <GLKViewDelegate>
@property(nonatomic, strong) Screen *screen;
@property(nonatomic, strong) CADisplayLink *link;
@property(nonatomic) int fps;
@end
@implementation Main
- (void)loadView {
    EAGLContext *c = [[EAGLContext alloc] initWithAPI:kEAGLRenderingAPIOpenGLES3];
    self.screen = [[Screen alloc] initWithFrame:UIScreen.mainScreen.bounds context:c];
    self.screen.multipleTouchEnabled = YES;
    self.screen.delegate = self;
    self.screen.enableSetNeedsDisplay = NO;
    self.screen.backgroundColor = UIColor.blackColor;
    self.view = self.screen;
    [EAGLContext setCurrentContext:c];
    [self.screen bindDrawable];
    fg_start();
}
- (void)viewDidLoad {
    [super viewDidLoad];
    self.link = [CADisplayLink displayLinkWithTarget:self selector:@selector(tick)];
    [self.link addToRunLoop:NSRunLoop.mainRunLoop forMode:NSRunLoopCommonModes];
    NSNotificationCenter *n = NSNotificationCenter.defaultCenter;
    [n addObserver:self selector:@selector(keyboard:) name:UIKeyboardWillChangeFrameNotification object:nil];
    // Drawing in the background ends the app, so stop before it leaves the screen.
    [n addObserver:self selector:@selector(leave) name:UIApplicationWillResignActiveNotification object:nil];
    [n addObserver:self selector:@selector(gone) name:UIApplicationDidEnterBackgroundNotification object:nil];
    [n addObserver:self selector:@selector(back) name:UIApplicationDidBecomeActiveNotification object:nil];
}
- (void)leave { self.link.paused = YES; [EAGLContext setCurrentContext:self.screen.context]; fg_pause(); glFinish(); }
// The last moment drawing is allowed, so give the picture's memory back and finish.
- (void)gone { [EAGLContext setCurrentContext:self.screen.context]; [self.screen deleteDrawable]; glFinish(); }
- (void)back {
    if (UIApplication.sharedApplication.applicationState == UIApplicationStateBackground) return;
    [AVAudioSession.sharedInstance setActive:YES error:nil];
    // The system may have taken the picture's memory while the app was away, so ask for it anew.
    [EAGLContext setCurrentContext:self.screen.context];
    [self.screen deleteDrawable];
    if (!self.screen.isFirstResponder) self.screen.keyboard = 0;
    self.link.paused = NO;
    [self size];
}
- (void)viewDidAppear:(BOOL)a { [super viewDidAppear:a]; [self back]; }
- (void)keyboard:(NSNotification *)n {
    CGRect k = [n.userInfo[UIKeyboardFrameEndUserInfoKey] CGRectValue];
    // Leaving the app reports an empty keyboard at the top left. Taken at its word, that covers the whole screen.
    BOOL ours = self.screen.isFirstResponder && self.view.window && !CGRectIsEmpty(k);
    k = ours ? CGRectIntersection(self.view.bounds, [self.view convertRect:k fromView:nil]) : CGRectNull;
    self.screen.keyboard = CGRectIsEmpty(k) ? 0 : CGRectGetMaxY(self.view.bounds) - CGRectGetMinY(k);
    [self size];
}
- (void)viewDidLayoutSubviews { [super viewDidLayoutSubviews]; [self size]; }
- (void)viewSafeAreaInsetsDidChange { [super viewSafeAreaInsetsDidChange]; [self size]; }
- (void)size {
    CGFloat s = self.screen.contentScaleFactor;
    CGSize z = self.view.bounds.size;
    UIEdgeInsets e = self.view.safeAreaInsets;
    if (z.width < 50 || z.height < 50) return;
    fg_resize(z.width * s, z.height * s, s, e.left * s, e.top * s, e.right * s, MAX(e.bottom, self.screen.keyboard) * s);
}
- (void)tick { if (self.view.window && UIApplication.sharedApplication.applicationState != UIApplicationStateBackground) [self.screen display]; }
- (void)glkView:(GLKView *)v drawInRect:(CGRect)r {
    BOOL want = fg_frame();
    // A saved replay goes to the photo library. The phone asks him the first time.
    char clip[1024];
    if (fg_clip(clip, sizeof clip)) {
        NSString *path = [NSString stringWithUTF8String:clip];
        if (UIVideoAtPathIsCompatibleWithSavedPhotosAlbum(path)) dispatch_async(dispatch_get_main_queue(), ^{ UISaveVideoAtPathToSavedPhotosAlbum(path, self, @selector(video:done:info:), NULL); });
        else fg_given(false);
    }
    int n = fg_fps();
    if (n != self.fps) {
        self.fps = n;
        if (@available(iOS 15.0, *)) self.link.preferredFrameRateRange = CAFrameRateRangeMake(n > 60 ? 60 : n, n, n);
        else self.link.preferredFramesPerSecond = n;
    }
    if (want != self.screen.typing) {
        self.screen.typing = want;
        dispatch_async(dispatch_get_main_queue(), ^{ if (want) [self.screen becomeFirstResponder]; else [self.screen resignFirstResponder]; });
    }
}
- (void)video:(NSString *)path done:(NSError *)e info:(void *)i { fg_given(e == nil); if (!e) [NSFileManager.defaultManager removeItemAtPath:path error:nil]; }
- (BOOL)prefersStatusBarHidden { return YES; }
- (BOOL)prefersHomeIndicatorAutoHidden { return NO; }
- (UIRectEdge)preferredScreenEdgesDeferringSystemGestures { return UIRectEdgeAll; }
@end

@interface AppDelegate : UIResponder <UIApplicationDelegate>
@property(nonatomic, strong) UIWindow *window;
@end
@implementation AppDelegate
- (BOOL)application:(UIApplication *)a didFinishLaunchingWithOptions:(NSDictionary *)o {
    // Mixes with other music and follows the mute switch.
    [AVAudioSession.sharedInstance setCategory:AVAudioSessionCategoryAmbient error:nil];
    [AVAudioSession.sharedInstance setActive:YES error:nil];
    fg_init(NSHomeDirectory().UTF8String);
    a.idleTimerDisabled = YES;
    self.window = [[UIWindow alloc] initWithFrame:UIScreen.mainScreen.bounds];
    self.window.rootViewController = [Main new];
    [self.window makeKeyAndVisible];
#if TARGET_OS_SIMULATOR
    // The build test can't touch the screen, so it asks for things by name.
    Main *m = (Main *)self.window.rootViewController;
    int t;
    void (^tap)(float, float) = ^(float x, float y) {
        fg_touch(0, 7, x, y);
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, NSEC_PER_SEC), dispatch_get_main_queue(), ^{ fg_touch(2, 7, x, y); });
    };
    // Play Now, then the first play.
    notify_register_dispatch("app.fourthgoal.try.play", &t, dispatch_get_main_queue(), ^(int _) {
        CGSize z = m.view.bounds.size; UIEdgeInsets e = m.view.safeAreaInsets; CGFloat k = m.view.contentScaleFactor, h = z.height - e.top - e.bottom, u = MIN(h / 720, (z.width - e.left - e.right) / 1200);
        tap((e.left + 200 * u) * k, (e.top + 262 * u) * k);
    });
    notify_register_dispatch("app.fourthgoal.try.snap", &t, dispatch_get_main_queue(), ^(int _) {
        CGSize z = m.view.bounds.size; UIEdgeInsets e = m.view.safeAreaInsets; CGFloat k = m.view.contentScaleFactor, h = z.height - e.top - e.bottom, w = z.width - e.left - e.right, u = MIN(h / 720, w / 1200);
        tap((e.left + w / 2 - 300 * u) * k, (z.height - e.bottom - 160 * u) * k);
    });
#endif
    return YES;
}
@end

int main(int argc, char *argv[]) { @autoreleasepool { return UIApplicationMain(argc, argv, nil, NSStringFromClass(AppDelegate.class)); } }
