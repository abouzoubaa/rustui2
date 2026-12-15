// Linked only into the two disposable measurement builds. All timestamps use
// Mach host time. The display observer reads the current frame, never its target.
#import <AppKit/AppKit.h>
#import <Metal/Metal.h>
#import <QuartzCore/QuartzCore.h>
#import <mach/mach_time.h>
#import <libproc.h>
#import <errno.h>
#import <pthread.h>

enum { capacity = 32768 };
typedef struct {
  uint64_t submit, drawableID;
  double presented, gpuStart, gpuEnd;
  bool syncAtSubmit, syncAtPresentation, delivered, completed;
} Frame;

static Frame frames[capacity];
static double refreshes[capacity];
static unsigned frameCount, refreshCount;
typedef struct {
  uint64_t before, after, instructions, cycles, energy;
  int error;
} Boundary;
static Boundary boundaries[2];

void rustui_probe_boundary(unsigned index) {
  if (index > 1) return;
  struct rusage_info_v6 usage = {0};
  Boundary *b = &boundaries[index];
  b->before = mach_absolute_time();
  b->error = proc_pid_rusage(getpid(), RUSAGE_INFO_V6, (rusage_info_t *)&usage) ? errno : 0;
  b->after = mach_absolute_time();
  b->instructions = usage.ri_instructions;
  b->cycles = usage.ri_cycles;
  b->energy = usage.ri_energy_nj;
}

static uint32_t screenID;
static NSInteger screenCount;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;

@interface RustUIRefreshProbe : NSObject
- (void)observe:(CADisplayLink *)sender;
@end

@implementation RustUIRefreshProbe
- (void)observe:(CADisplayLink *)sender {
  pthread_mutex_lock(&lock);
  unsigned i = refreshCount++;
  if (i < capacity) refreshes[i] = sender.timestamp;
  pthread_mutex_unlock(&lock);
}
@end

static void flushProbe(void) {
  const char *path = getenv("RUSTUI_RENDER_PROBE");
  FILE *out = path ? fopen(path, "wx") : NULL;
  if (!out) return;
  pthread_mutex_lock(&lock);
  fprintf(out, "display %u %ld %u %u\n", screenID, (long)screenCount, refreshCount, frameCount);
  mach_timebase_info_data_t tb;
  mach_timebase_info(&tb);
  fprintf(out, "timebase %u %u\n", tb.numer, tb.denom);
  for (unsigned i = 0; i < 2; ++i) {
    const Boundary *b = &boundaries[i];
    fprintf(out, "boundary %llu %llu %d %llu %llu %llu\n",
            b->before, b->after, b->error, b->instructions, b->cycles, b->energy);
  }
  for (unsigned i = 0; i < refreshCount && i < capacity; ++i)
    fprintf(out, "refresh %.9f\n", refreshes[i]);
  for (unsigned i = 0; i < frameCount && i < capacity; ++i) {
    const Frame *f = &frames[i];
    fprintf(out, "frame %llu %llu %d %d %d %.9f %d %.9f %.9f\n",
            f->submit, f->drawableID, f->syncAtSubmit, f->syncAtPresentation,
            f->delivered, f->presented, f->completed, f->gpuStart, f->gpuEnd);
  }
  pthread_mutex_unlock(&lock);
  fclose(out);
}

void rustui_observe_presentation(id<CAMetalDrawable> drawable, id<MTLCommandBuffer> buffer) {
  static dispatch_once_t once;
  dispatch_once(&once, ^{
    atexit(flushProbe);
    dispatch_async(dispatch_get_main_queue(), ^{
      NSScreen *screen = NSScreen.mainScreen;
      pthread_mutex_lock(&lock);
      screenCount = NSScreen.screens.count;
      screenID = [screen.deviceDescription[@"NSScreenNumber"] unsignedIntValue];
      pthread_mutex_unlock(&lock);
      static CADisplayLink *link;
      link = [screen displayLinkWithTarget:[RustUIRefreshProbe new] selector:@selector(observe:)];
      [link addToRunLoop:NSRunLoop.mainRunLoop forMode:NSRunLoopCommonModes];
    });
  });
  CAMetalLayer *layer = drawable.layer;
  pthread_mutex_lock(&lock);
  unsigned i = frameCount++;
  if (i < capacity)
    frames[i] = (Frame){.submit = mach_absolute_time(), .drawableID = drawable.drawableID,
                        .syncAtSubmit = layer.displaySyncEnabled};
  pthread_mutex_unlock(&lock);
  if (i >= capacity) return;
  [drawable addPresentedHandler:^(id<MTLDrawable> shown) {
    pthread_mutex_lock(&lock);
    frames[i].presented = shown.presentedTime;
    frames[i].syncAtPresentation = layer.displaySyncEnabled;
    frames[i].delivered = true;
    pthread_mutex_unlock(&lock);
  }];
  [buffer addCompletedHandler:^(id<MTLCommandBuffer> done) {
    pthread_mutex_lock(&lock);
    frames[i].gpuStart = done.GPUStartTime;
    frames[i].gpuEnd = done.GPUEndTime;
    frames[i].completed = true;
    pthread_mutex_unlock(&lock);
  }];
}
