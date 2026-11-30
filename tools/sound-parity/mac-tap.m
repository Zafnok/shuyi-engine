// macOS's recorder for the sound parity gates (ticket 3348): what the default output
// device plays, read through a Core Audio tap on it, as `parec` reads a null sink's
// monitor on Linux and `wasapi.py` an endpoint's loopback on Windows. Written from
// Apple's documentation of the tap and aggregate-device APIs (`AudioHardwareTapping.h`,
// `CATapDescription.h`, `AudioHardware.h`); nothing of it ships.
//
//   mac-tap devices            each device, a JSON object a line
//   mac-tap use NAME RATE      the device named NAME becomes the default output, at RATE
//   mac-tap record             the default output's stream, until SIGTERM
//   mac-tap input NAME         the input of the device named NAME, the same way
//
// A recording is 16-bit stereo at the device's own rate on stdout, as `parec` writes.
// Its first line on stderr says the rate, the channels and the device; after that a
// line says each time frames were lost (`"event":"lost"`): a jump in the input's
// sample time, the device's I/O overloaded, or the ring below full. It decides
// nothing, as `capture.py` doesn't.
//
//   xcrun clang -fobjc-arc -O2 -framework CoreAudio -framework Foundation -o mac-tap mac-tap.m

#import <CoreAudio/AudioHardwareTapping.h>
#import <CoreAudio/CATapDescription.h>
#import <CoreAudio/CoreAudio.h>
#import <Foundation/Foundation.h>
#include <errno.h>
#include <math.h>
#include <signal.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

// The ring between the device's I/O thread and the writer: about 3 seconds at 44,100 Hz.
#define RING_FRAMES (1u << 17)
// How many losses are kept to be said; more are counted, not placed.
#define EVENTS 256u

static int16_t ring[RING_FRAMES * 2];
// Frames the I/O thread has put in the ring, and the writer has taken out.
static _Atomic uint64_t put;
static _Atomic uint64_t taken;
// Each loss: the frame it was at, how many went (none known for an overload), and
// whether it is written yet: the I/O thread and the overload's listener both add them.
static struct {
    uint64_t at;
    uint64_t frames;
    int overload;
    _Atomic int ready;
} events[EVENTS];
static _Atomic uint32_t event_count;
static volatile sig_atomic_t stopping;
// The input channels ahead of the two recorded, and the I/O thread's next sample time.
static UInt32 skip;
static Float64 next_sample = -1;

static AudioObjectPropertyAddress address(AudioObjectPropertySelector selector, AudioObjectPropertyScope scope) {
    AudioObjectPropertyAddress a = {selector, scope, kAudioObjectPropertyElementMain};
    return a;
}

static void check(OSStatus status, const char *what) {
    if (status == noErr) {
        return;
    }
    UInt32 big = CFSwapInt32HostToBig((UInt32)status);
    char code[5] = {0};
    memcpy(code, &big, 4);
    for (int i = 0; i < 4; i++) {
        if (code[i] < 32 || code[i] > 126) {
            code[i] = '?';
        }
    }
    fprintf(stderr, "mac-tap: %s: %d ('%s')\n", what, (int)status, code);
    exit(1);
}

static NSString *string_of(AudioObjectID object, AudioObjectPropertySelector selector) {
    AudioObjectPropertyAddress a = address(selector, kAudioObjectPropertyScopeGlobal);
    CFStringRef value = NULL;
    UInt32 size = sizeof(value);
    if (AudioObjectGetPropertyData(object, &a, 0, NULL, &size, &value) != noErr || value == NULL) {
        return @"";
    }
    return CFBridgingRelease(value);
}

static AudioObjectID default_device(AudioObjectPropertySelector selector) {
    AudioObjectPropertyAddress a = address(selector, kAudioObjectPropertyScopeGlobal);
    AudioObjectID device = kAudioObjectUnknown;
    UInt32 size = sizeof(device);
    check(AudioObjectGetPropertyData(kAudioObjectSystemObject, &a, 0, NULL, &size, &device), "a default device");
    return device;
}

static Float64 rate_of(AudioObjectID device) {
    AudioObjectPropertyAddress a = address(kAudioDevicePropertyNominalSampleRate, kAudioObjectPropertyScopeGlobal);
    Float64 rate = 0;
    UInt32 size = sizeof(rate);
    AudioObjectGetPropertyData(device, &a, 0, NULL, &size, &rate);
    return rate;
}

static NSArray *rates_of(AudioObjectID device) {
    AudioObjectPropertyAddress a = address(kAudioDevicePropertyAvailableNominalSampleRates, kAudioObjectPropertyScopeGlobal);
    UInt32 size = 0;
    NSMutableArray *out = [NSMutableArray array];
    if (AudioObjectGetPropertyDataSize(device, &a, 0, NULL, &size) != noErr || size == 0) {
        return out;
    }
    AudioValueRange *ranges = malloc(size);
    if (AudioObjectGetPropertyData(device, &a, 0, NULL, &size, ranges) == noErr) {
        for (UInt32 i = 0; i < size / sizeof(AudioValueRange); i++) {
            [out addObject:@[ @(ranges[i].mMinimum), @(ranges[i].mMaximum) ]];
        }
    }
    free(ranges);
    return out;
}

// A device's channels in one direction, and how its buffers hold them.
static UInt32 channels_of(AudioObjectID device, AudioObjectPropertyScope scope, NSMutableArray *buffers) {
    AudioObjectPropertyAddress a = address(kAudioDevicePropertyStreamConfiguration, scope);
    UInt32 size = 0;
    if (AudioObjectGetPropertyDataSize(device, &a, 0, NULL, &size) != noErr || size == 0) {
        return 0;
    }
    AudioBufferList *list = malloc(size);
    UInt32 channels = 0;
    if (AudioObjectGetPropertyData(device, &a, 0, NULL, &size, list) == noErr) {
        for (UInt32 i = 0; i < list->mNumberBuffers; i++) {
            channels += list->mBuffers[i].mNumberChannels;
            [buffers addObject:@(list->mBuffers[i].mNumberChannels)];
        }
    }
    free(list);
    return channels;
}

static NSArray<NSNumber *> *all_devices(void) {
    AudioObjectPropertyAddress a = address(kAudioHardwarePropertyDevices, kAudioObjectPropertyScopeGlobal);
    UInt32 size = 0;
    check(AudioObjectGetPropertyDataSize(kAudioObjectSystemObject, &a, 0, NULL, &size), "the devices' count");
    AudioObjectID *ids = malloc(size > 0 ? size : 1);
    check(AudioObjectGetPropertyData(kAudioObjectSystemObject, &a, 0, NULL, &size, ids), "the devices");
    NSMutableArray *out = [NSMutableArray array];
    for (UInt32 i = 0; i < size / sizeof(AudioObjectID); i++) {
        [out addObject:@(ids[i])];
    }
    free(ids);
    return out;
}

static NSDictionary *describe(AudioObjectID device) {
    NSMutableArray *ins = [NSMutableArray array];
    NSMutableArray *outs = [NSMutableArray array];
    UInt32 inputs = channels_of(device, kAudioObjectPropertyScopeInput, ins);
    UInt32 outputs = channels_of(device, kAudioObjectPropertyScopeOutput, outs);
    return @{
        @"id" : @(device),
        @"uid" : string_of(device, kAudioDevicePropertyDeviceUID),
        @"name" : string_of(device, kAudioObjectPropertyName),
        @"rate" : @(rate_of(device)),
        @"rates" : rates_of(device),
        @"inputs" : @(inputs),
        @"input_buffers" : ins,
        @"outputs" : @(outputs),
        @"output_buffers" : outs,
        @"default_output" : @(device == default_device(kAudioHardwarePropertyDefaultOutputDevice)),
        @"default_system_output" : @(device == default_device(kAudioHardwarePropertyDefaultSystemOutputDevice)),
        @"default_input" : @(device == default_device(kAudioHardwarePropertyDefaultInputDevice)),
    };
}

static void say(FILE *to, NSDictionary *object) {
    NSData *json = [NSJSONSerialization dataWithJSONObject:object options:NSJSONWritingSortedKeys error:nil];
    fprintf(to, "%.*s\n", (int)json.length, (const char *)json.bytes);
    fflush(to);
}

// The device named `name` with channels in `scope`: a system may give one name to a
// device's input and output halves.
static AudioObjectID named(const char *name, AudioObjectPropertyScope scope) {
    NSString *wanted = [NSString stringWithUTF8String:name];
    for (NSNumber *device in all_devices()) {
        NSMutableArray *buffers = [NSMutableArray array];
        if ([string_of(device.unsignedIntValue, kAudioObjectPropertyName) isEqualToString:wanted] &&
            channels_of(device.unsignedIntValue, scope, buffers) > 0) {
            return device.unsignedIntValue;
        }
    }
    fprintf(stderr, "mac-tap: no device named %s has %s\n", name, scope == kAudioObjectPropertyScopeInput ? "inputs" : "outputs");
    exit(1);
}

// Scratch: each stage's time, with MAC_TAP_TRACE set.
static void trace(const char *stage) {
    static double begun = 0;
    struct timespec now;
    clock_gettime(CLOCK_MONOTONIC, &now);
    double ms = now.tv_sec * 1000.0 + now.tv_nsec / 1e6;
    if (begun == 0) {
        begun = ms;
    }
    if (getenv("MAC_TAP_TRACE") != NULL) {
        fprintf(stderr, "{\"trace\":\"%s\",\"ms\":%.1f}\n", stage, ms - begun);
        fflush(stderr);
    }
}

static void set_device(AudioObjectPropertySelector selector, AudioObjectID device, const char *what) {
    AudioObjectPropertyAddress a = address(selector, kAudioObjectPropertyScopeGlobal);
    check(AudioObjectSetPropertyData(kAudioObjectSystemObject, &a, 0, NULL, sizeof(device), &device), what);
}

static int use(const char *name, Float64 rate) {
    AudioObjectID device = named(name, kAudioObjectPropertyScopeOutput);
    if (rate_of(device) != rate) {
        AudioObjectPropertyAddress a = address(kAudioDevicePropertyNominalSampleRate, kAudioObjectPropertyScopeGlobal);
        check(AudioObjectSetPropertyData(device, &a, 0, NULL, sizeof(rate), &rate), "the device's rate");
    }
    set_device(kAudioHardwarePropertyDefaultOutputDevice, device, "the default output");
    set_device(kAudioHardwarePropertyDefaultSystemOutputDevice, device, "the system's output");
    // The rate and the default change on the server's time: wait for both.
    for (int i = 0; i < 500; i++) {
        if (rate_of(device) == rate && default_device(kAudioHardwarePropertyDefaultOutputDevice) == device) {
            say(stdout, describe(device));
            return 0;
        }
        usleep(10000);
    }
    fprintf(stderr, "mac-tap: %s runs at %.0f Hz, not %.0f, or isn't the default output\n", name, rate_of(device), rate);
    return 1;
}

static void lose(uint64_t at, uint64_t frames, int overload) {
    uint32_t n = atomic_fetch_add_explicit(&event_count, 1, memory_order_acq_rel);
    if (n < EVENTS) {
        events[n].at = at;
        events[n].frames = frames;
        events[n].overload = overload;
        atomic_store_explicit(&events[n].ready, 1, memory_order_release);
    }
}

static int16_t sample(float value) {
    float scaled = value * 32768.0f;
    if (scaled >= 32767.0f) {
        return 32767;
    }
    if (scaled <= -32768.0f) {
        return -32768;
    }
    return (int16_t)lrintf(scaled);
}

// On the device's I/O thread: the two channels after `skip`, into the ring.
static void take(const AudioBufferList *input, const AudioTimeStamp *when) {
    const float *data[2] = {NULL, NULL};
    UInt32 stride[2] = {0, 0};
    UInt32 frames = 0;
    UInt32 channel = 0;
    for (UInt32 b = 0; b < input->mNumberBuffers; b++) {
        const AudioBuffer *buffer = &input->mBuffers[b];
        for (UInt32 c = 0; c < buffer->mNumberChannels; c++, channel++) {
            if (channel >= skip && channel < skip + 2 && buffer->mData != NULL) {
                data[channel - skip] = (const float *)buffer->mData + c;
                stride[channel - skip] = buffer->mNumberChannels;
                frames = buffer->mDataByteSize / (UInt32)sizeof(float) / buffer->mNumberChannels;
            }
        }
    }
    if (data[0] == NULL || data[1] == NULL) {
        return;
    }
    uint64_t at = atomic_load_explicit(&put, memory_order_relaxed);
    if ((when->mFlags & kAudioTimeStampSampleTimeValid) != 0) {
        if (next_sample >= 0 && when->mSampleTime > next_sample + 0.5) {
            lose(at, (uint64_t)(when->mSampleTime - next_sample + 0.5), 0);
        }
        next_sample = when->mSampleTime + frames;
    }
    for (UInt32 f = 0; f < frames; f++) {
        if (at - atomic_load_explicit(&taken, memory_order_acquire) >= RING_FRAMES) {
            lose(at, frames - f, 0);
            break;
        }
        uint64_t slot = at % RING_FRAMES;
        ring[slot * 2] = sample(data[0][f * stride[0]]);
        ring[slot * 2 + 1] = sample(data[1][f * stride[1]]);
        at++;
    }
    atomic_store_explicit(&put, at, memory_order_release);
}

static void stop(int signal) {
    (void)signal;
    stopping = 1;
}

// Writes what the ring holds to stdout, and says each new loss: -1 once the reader
// has gone.
static int drain(uint32_t *said) {
    uint64_t end = atomic_load_explicit(&put, memory_order_acquire);
    uint64_t from = atomic_load_explicit(&taken, memory_order_relaxed);
    while (from < end) {
        uint64_t slot = from % RING_FRAMES;
        uint64_t run = end - from;
        if (run > RING_FRAMES - slot) {
            run = RING_FRAMES - slot;
        }
        const char *bytes = (const char *)&ring[slot * 2];
        size_t left = (size_t)run * 4;
        while (left > 0) {
            ssize_t wrote = write(STDOUT_FILENO, bytes, left);
            if (wrote < 0 && errno == EINTR) {
                continue;
            }
            if (wrote < 0) {
                return -1;
            }
            bytes += wrote;
            left -= (size_t)wrote;
        }
        from += run;
        atomic_store_explicit(&taken, from, memory_order_release);
    }
    uint32_t count = atomic_load_explicit(&event_count, memory_order_acquire);
    while (*said < count) {
        uint32_t n = *said;
        if (n < EVENTS && !atomic_load_explicit(&events[n].ready, memory_order_acquire)) {
            break;
        }
        if (n < EVENTS) {
            say(stderr, @{
                @"event" : @"lost",
                @"at" : @(events[n].at),
                @"frames" : @(events[n].frames),
                @"overload" : @(events[n].overload != 0),
            });
        } else if (n == EVENTS) {
            say(stderr, @{@"event" : @"lost", @"at" : @(end), @"frames" : @0, @"more" : @(count - EVENTS)});
        }
        (*said)++;
    }
    return 0;
}

// Records `device`'s input through `proc` until SIGTERM or until the reader goes.
static int run(AudioObjectID device, AudioDeviceIOProcID proc, NSDictionary *first) {
    signal(SIGTERM, stop);
    signal(SIGINT, stop);
    signal(SIGPIPE, SIG_IGN);
    say(stderr, first);
    AudioObjectPropertyAddress overload = address(kAudioDeviceProcessorOverload, kAudioObjectPropertyScopeGlobal);
    dispatch_queue_t queue = dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0);
    AudioObjectPropertyListenerBlock listener = ^(UInt32 count, const AudioObjectPropertyAddress *addresses) {
        (void)count;
        (void)addresses;
        lose(atomic_load_explicit(&put, memory_order_acquire), 0, 1);
    };
    check(AudioObjectAddPropertyListenerBlock(device, &overload, queue, listener), "the overload's listener");
    trace("starting");
    check(AudioDeviceStart(device, proc), "the recording's start");
    trace("started");
    uint32_t said = 0;
    while (!stopping && drain(&said) == 0) {
        usleep(5000);
    }
    AudioDeviceStop(device, proc);
    AudioObjectRemovePropertyListenerBlock(device, &overload, queue, listener);
    drain(&said);
    return 0;
}

static AudioDeviceIOProcID callback(AudioObjectID device) {
    AudioDeviceIOProcID proc = NULL;
    // No queue: the block runs on the device's own I/O thread.
    check(AudioDeviceCreateIOProcIDWithBlock(&proc, device, NULL,
              ^(const AudioTimeStamp *now, const AudioBufferList *input, const AudioTimeStamp *input_time,
                  AudioBufferList *output, const AudioTimeStamp *output_time) {
                  (void)now;
                  (void)output;
                  (void)output_time;
                  take(input, input_time);
              }),
        "the recording's callback");
    return proc;
}

static NSDictionary *format_of(const AudioStreamBasicDescription *format) {
    return @{
        @"rate" : @(format->mSampleRate),
        @"format_id" : @(format->mFormatID),
        @"flags" : @(format->mFormatFlags),
        @"bits" : @(format->mBitsPerChannel),
        @"channels" : @(format->mChannelsPerFrame),
        @"frame_bytes" : @(format->mBytesPerFrame),
    };
}

// The default output's stream, through a tap on it of every process, inside a private
// aggregate device that the output clocks.
static int record(void) {
    trace("begin");
    AudioObjectID output = default_device(kAudioHardwarePropertyDefaultOutputDevice);
    NSString *uid = string_of(output, kAudioDevicePropertyDeviceUID);
    CATapDescription *description = getenv("MAC_TAP_GLOBAL") != NULL
        ? [[CATapDescription alloc] initStereoGlobalTapButExcludeProcesses:@[]]
        : [[CATapDescription alloc] initExcludingProcesses:@[] andDeviceUID:uid withStream:0];
    if (getenv("MAC_TAP_PROCESS") != NULL) {
        pid_t pid = (pid_t)atoi(getenv("MAC_TAP_PROCESS"));
        AudioObjectPropertyAddress translate = address(kAudioHardwarePropertyTranslatePIDToProcessObject, kAudioObjectPropertyScopeGlobal);
        AudioObjectID process = kAudioObjectUnknown;
        UInt32 process_size = sizeof(process);
        check(AudioObjectGetPropertyData(kAudioObjectSystemObject, &translate, sizeof(pid), &pid, &process_size, &process), "the process object");
        description = [[CATapDescription alloc] initStereoMixdownOfProcesses:@[ @(process) ]];
    }
    description.name = @"shuyi sound parity";
    description.privateTap = YES;
    description.muteBehavior = CATapUnmuted;
    AudioObjectID tap = kAudioObjectUnknown;
    trace("description");
    check(AudioHardwareCreateProcessTap(description, &tap), "the tap");
    trace("tap");
    AudioStreamBasicDescription format = {0};
    UInt32 size = sizeof(format);
    AudioObjectPropertyAddress a = address(kAudioTapPropertyFormat, kAudioObjectPropertyScopeGlobal);
    check(AudioObjectGetPropertyData(tap, &a, 0, NULL, &size, &format), "the tap's format");
    NSString *tap_uid = string_of(tap, kAudioTapPropertyUID);
    if (tap_uid.length == 0) {
        tap_uid = description.UUID.UUIDString;
    }
    trace("format");
    NSMutableDictionary *aggregate = [@{
        @kAudioAggregateDeviceUIDKey : [[NSUUID UUID] UUIDString],
        @kAudioAggregateDeviceNameKey : @"shuyi sound parity",
        @kAudioAggregateDeviceMainSubDeviceKey : uid,
        @kAudioAggregateDeviceIsPrivateKey : @YES,
        @kAudioAggregateDeviceIsStackedKey : @NO,
        @kAudioAggregateDeviceTapAutoStartKey : @YES,
        @kAudioAggregateDeviceSubDeviceListKey : @[ @{@kAudioSubDeviceUIDKey : uid} ],
        @kAudioAggregateDeviceTapListKey : @[ @{@kAudioSubTapUIDKey : tap_uid, @kAudioSubTapDriftCompensationKey : @(getenv("MAC_TAP_DRIFT") != NULL)} ],
    } mutableCopy];
    if (getenv("MAC_TAP_NOSUB") != NULL) {
        [aggregate removeObjectForKey:@kAudioAggregateDeviceMainSubDeviceKey];
        aggregate[@kAudioAggregateDeviceSubDeviceListKey] = @[];
    }
    AudioObjectID device = kAudioObjectUnknown;
    check(AudioHardwareCreateAggregateDevice((__bridge CFDictionaryRef)aggregate, &device), "the aggregate device");
    trace("aggregate");
    // The output's own inputs come first, then the tap's.
    NSMutableArray *own = [NSMutableArray array];
    skip = channels_of(output, kAudioObjectPropertyScopeInput, own);
    NSMutableArray *buffers = [NSMutableArray array];
    UInt32 channels = 0;
    for (int i = 0; i < 200; i++) {
        [buffers removeAllObjects];
        channels = channels_of(device, kAudioObjectPropertyScopeInput, buffers);
        if (channels >= skip + format.mChannelsPerFrame) {
            break;
        }
        usleep(10000);
    }
    trace("channels");
    if (channels == format.mChannelsPerFrame) {
        skip = 0;
    }
    int status = 1;
    BOOL floats = format.mFormatID == kAudioFormatLinearPCM && (format.mFormatFlags & kAudioFormatFlagIsFloat) != 0 &&
                  format.mBitsPerChannel == 32;
    if (!floats || format.mChannelsPerFrame != 2 || channels != skip + 2) {
        fprintf(stderr,
            "mac-tap: the tap gives %u channels of format %u (flags %u, %u bits), the aggregate %u inputs after %u: "
            "not stereo floats\n",
            (unsigned)format.mChannelsPerFrame, (unsigned)format.mFormatID, (unsigned)format.mFormatFlags,
            (unsigned)format.mBitsPerChannel, (unsigned)channels, (unsigned)skip);
    } else {
        AudioDeviceIOProcID proc = callback(device);
        status = run(device, proc, @{
            @"event" : @"recording",
            @"device" : string_of(output, kAudioObjectPropertyName),
            @"rate" : @(rate_of(device)),
            @"channels" : @2,
            @"tap" : format_of(&format),
            @"inputs" : buffers,
            @"skip" : @(skip),
        });
        AudioDeviceDestroyIOProcID(device, proc);
    }
    AudioHardwareDestroyAggregateDevice(device);
    AudioHardwareDestroyProcessTap(tap);
    return status;
}

// A device's own input: what a loopback device gives back of what it plays.
static int input(const char *name) {
    AudioObjectID device = named(name, kAudioObjectPropertyScopeInput);
    NSMutableArray *buffers = [NSMutableArray array];
    UInt32 channels = channels_of(device, kAudioObjectPropertyScopeInput, buffers);
    if (channels < 2) {
        fprintf(stderr, "mac-tap: %s has %u inputs\n", name, (unsigned)channels);
        return 1;
    }
    skip = 0;
    AudioDeviceIOProcID proc = callback(device);
    int status = run(device, proc, @{
        @"event" : @"recording",
        @"device" : string_of(device, kAudioObjectPropertyName),
        @"rate" : @(rate_of(device)),
        @"channels" : @2,
        @"inputs" : buffers,
        @"skip" : @0,
    });
    AudioDeviceDestroyIOProcID(device, proc);
    return status;
}

// Scratch: plays 16-bit stereo frames from a file straight into the default output's
// I/O, with nothing between them and the device.
static int16_t *playing;
static size_t playing_frames;
static _Atomic size_t played;

static int play(const char *path) {
    NSData *data = [NSData dataWithContentsOfFile:[NSString stringWithUTF8String:path]];
    if (data == nil) {
        fprintf(stderr, "mac-tap: can't read %s\n", path);
        return 1;
    }
    playing = (int16_t *)data.bytes;
    playing_frames = data.length / 4;
    AudioObjectID device = default_device(kAudioHardwarePropertyDefaultOutputDevice);
    AudioDeviceIOProcID proc = NULL;
    check(AudioDeviceCreateIOProcIDWithBlock(&proc, device, NULL,
              ^(const AudioTimeStamp *now, const AudioBufferList *input, const AudioTimeStamp *input_time,
                  AudioBufferList *output, const AudioTimeStamp *output_time) {
                  (void)now;
                  (void)input;
                  (void)input_time;
                  (void)output_time;
                  if (output->mNumberBuffers < 1) {
                      return;
                  }
                  AudioBuffer *buffer = &output->mBuffers[0];
                  UInt32 channels = buffer->mNumberChannels;
                  UInt32 frames = buffer->mDataByteSize / (UInt32)sizeof(float) / channels;
                  float *out = (float *)buffer->mData;
                  size_t at = atomic_load(&played);
                  for (UInt32 f = 0; f < frames; f++) {
                      for (UInt32 c = 0; c < channels; c++) {
                          out[f * channels + c] = at < playing_frames && c < 2 ? playing[at * 2 + c] / 32768.0f : 0.0f;
                      }
                      at++;
                  }
                  atomic_store(&played, at);
              }),
        "the player's callback");
    check(AudioDeviceStart(device, proc), "the player's start");
    while (atomic_load(&played) < playing_frames + 4410) {
        usleep(5000);
    }
    AudioDeviceStop(device, proc);
    AudioDeviceDestroyIOProcID(device, proc);
    return 0;
}

int main(int argc, const char **argv) {
    @autoreleasepool {
        // The server's notices on a thread of its own: this tool runs no run loop.
        CFRunLoopRef none = NULL;
        AudioObjectPropertyAddress a = address(kAudioHardwarePropertyRunLoop, kAudioObjectPropertyScopeGlobal);
        AudioObjectSetPropertyData(kAudioObjectSystemObject, &a, 0, NULL, sizeof(none), &none);
        if (argc == 2 && strcmp(argv[1], "devices") == 0) {
            for (NSNumber *device in all_devices()) {
                say(stdout, describe(device.unsignedIntValue));
            }
            return 0;
        }
        if (argc == 4 && strcmp(argv[1], "use") == 0) {
            return use(argv[2], atof(argv[3]));
        }
        if (argc == 2 && strcmp(argv[1], "record") == 0) {
            if (getenv("MAC_TAP_INPUT") != NULL) {
                return input(getenv("MAC_TAP_INPUT"));
            }
            return record();
        }
        if (argc == 3 && strcmp(argv[1], "play") == 0) {
            return play(argv[2]);
        }
        if (argc == 3 && strcmp(argv[1], "input") == 0) {
            return input(argv[2]);
        }
    }
    fprintf(stderr, "usage: mac-tap devices | use NAME RATE | record | input NAME\n");
    return 2;
}
