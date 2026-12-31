/* Platform audio engine for std.audio.
 * Linux loads ALSA with dlopen. Windows uses WASAPI. macOS uses AudioQueue.
 * When no device is available, playback is a silent no-op and backend() is "none".
 */

#ifndef RG_HOST_AUDIO_C
#define RG_HOST_AUDIO_C

#include "host_audio.h"
#include "rg_mobile.h"

#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#if defined(_WIN32)
#define WIN32_LEAN_AND_MEAN
#define COBJMACROS
#include <windows.h>
#include <mmdeviceapi.h>
#include <audioclient.h>
/* uuid.lib on MSVC does not always export the WASAPI GUIDs. */
static const GUID rg_CLSID_MMDeviceEnumerator = {
        0xbcde0395, 0xe52f, 0x467c, {0x8e, 0x3d, 0xc4, 0x57, 0x92, 0x91, 0x69, 0x2e}};
static const GUID rg_IID_IMMDeviceEnumerator = {
        0xa95664d2, 0x9614, 0x4f35, {0xa7, 0x46, 0xde, 0x8d, 0xb6, 0x36, 0x17, 0xe6}};
static const GUID rg_IID_IAudioClient = {
        0x1cb9ad4c, 0xdbfa, 0x4c32, {0xb1, 0x78, 0xc2, 0xf5, 0x68, 0xa7, 0x03, 0xb2}};
static const GUID rg_IID_IAudioRenderClient = {
        0xf294acfc, 0x3146, 0x4483, {0xa7, 0xbf, 0xad, 0xdc, 0xa7, 0xc2, 0x60, 0xe2}};
#else
#include <dlfcn.h>
#include <pthread.h>
#include <unistd.h>
#endif

#if defined(__APPLE__) && !RG_MOBILE
#include <AudioToolbox/AudioToolbox.h>
#endif

#define RG_AUDIO_RATE 44100
#define RG_AUDIO_CH 2
#define RG_AUDIO_MAX_SOUNDS 256
#define RG_AUDIO_MAX_VOICES 32
#define RG_AUDIO_MAX_BYTES (16 * 1024 * 1024)
#define RG_AUDIO_MAX_TONE_MS 60000
#define RG_AUDIO_FRAMES 512

typedef struct {
    int used;
    int64_t id;
    int16_t *pcm;
    int frames;
    int sample_rate;
    int channels;
    int duration_ms;
} RgSound;

typedef struct {
    int used;
    int64_t id;
    int64_t sound;
    int pos;
    int done;
} RgVoice;

static RgSound g_sounds[RG_AUDIO_MAX_SOUNDS];
static RgVoice g_voices[RG_AUDIO_MAX_VOICES];
static int64_t g_next_sound = 1;
static int64_t g_next_voice = 1;
static double g_volume = 1.0;
static int g_started = 0;
static int g_run = 0;
static int g_device_ok = 0;
static char g_backend[16] = "none";

#if defined(_WIN32)
static CRITICAL_SECTION g_lock;
static HANDLE g_thread;
static int g_lock_ready = 0;
#else
static pthread_mutex_t g_lock = PTHREAD_MUTEX_INITIALIZER;
static pthread_t g_thread;
static int g_thread_live = 0;
#endif

static void rg_audio_lock(void) {
#if defined(_WIN32)
    if (!g_lock_ready) {
        InitializeCriticalSection(&g_lock);
        g_lock_ready = 1;
    }
    EnterCriticalSection(&g_lock);
#else
    pthread_mutex_lock(&g_lock);
#endif
}

static void rg_audio_unlock(void) {
#if defined(_WIN32)
    LeaveCriticalSection(&g_lock);
#else
    pthread_mutex_unlock(&g_lock);
#endif
}

static void rg_audio_sleep_ms(int ms) {
    if (ms < 1) {
        ms = 1;
    }
#if defined(_WIN32)
    Sleep((DWORD) ms);
#else
    usleep((useconds_t) ms * 1000);
#endif
}

static void rg_audio_err(char *err, size_t errn, const char *msg) {
    if (err == NULL || errn == 0) {
        return;
    }
    snprintf(err, errn, "%s", msg != NULL ? msg : "audio error");
}

static int rg_audio_forced_headless(void) {
    const char *e = getenv("RG_AUDIO_HEADLESS");
    if (e == NULL || e[0] == '\0' || strcmp(e, "0") == 0) {
        return 0;
    }
#if defined(_WIN32)
    if (_stricmp(e, "false") == 0) {
        return 0;
    }
#else
    if (strcmp(e, "false") == 0) {
        return 0;
    }
#endif
    return 1;
}

static uint16_t rg_u16le(const unsigned char *p) {
    return (uint16_t) (p[0] | (p[1] << 8));
}

static uint32_t rg_u32le(const unsigned char *p) {
    return (uint32_t) p[0] | ((uint32_t) p[1] << 8) | ((uint32_t) p[2] << 16) | ((uint32_t) p[3] << 24);
}

static int16_t rg_sat16(int v) {
    if (v > 32767) {
        return 32767;
    }
    if (v < -32768) {
        return -32768;
    }
    return (int16_t) v;
}

static int rg_audio_parse_wav(const unsigned char *bytes, size_t n, int16_t **out_pcm, int *out_frames,
        int *out_rate, int *out_ch, char *err, size_t errn) {
    size_t off;
    int fmt = 0;
    int ch = 0;
    int rate = 0;
    int bits = 0;
    const unsigned char *data = NULL;
    uint32_t data_n = 0;
    int frames;
    int i;
    int16_t *pcm;
    if (bytes == NULL || n < 44) {
        rg_audio_err(err, errn, "invalid WAV");
        return 0;
    }
    if (memcmp(bytes, "RIFF", 4) != 0 || memcmp(bytes + 8, "WAVE", 4) != 0) {
        rg_audio_err(err, errn, "invalid WAV");
        return 0;
    }
    off = 12;
    while (off + 8 <= n) {
        uint32_t sz = rg_u32le(bytes + off + 4);
        const unsigned char *chunk = bytes + off + 8;
        if (off + 8 + sz > n) {
            break;
        }
        if (memcmp(bytes + off, "fmt ", 4) == 0 && sz >= 16) {
            fmt = rg_u16le(chunk);
            ch = rg_u16le(chunk + 2);
            rate = (int) rg_u32le(chunk + 4);
            bits = rg_u16le(chunk + 14);
        } else if (memcmp(bytes + off, "data", 4) == 0) {
            data = chunk;
            data_n = sz;
        }
        off += 8 + sz + (sz & 1);
    }
    if (fmt != 1 || (ch != 1 && ch != 2) || rate < 8000 || rate > 192000 || (bits != 8 && bits != 16)
            || data == NULL || data_n == 0) {
        rg_audio_err(err, errn, "invalid WAV");
        return 0;
    }
    frames = (int) (data_n / (uint32_t) (ch * (bits / 8)));
    if (frames <= 0) {
        rg_audio_err(err, errn, "invalid WAV");
        return 0;
    }
    pcm = (int16_t *) malloc((size_t) frames * (size_t) RG_AUDIO_CH * sizeof(int16_t));
    if (pcm == NULL) {
        rg_audio_err(err, errn, "out of memory");
        return 0;
    }
    for (i = 0; i < frames; i++) {
        int16_t left;
        int16_t right;
        if (bits == 8) {
            left = (int16_t) (((int) data[i * ch] - 128) << 8);
            right = ch == 2 ? (int16_t) (((int) data[i * ch + 1] - 128) << 8) : left;
        } else {
            const unsigned char *s = data + (size_t) i * (size_t) ch * 2;
            left = (int16_t) rg_u16le(s);
            right = ch == 2 ? (int16_t) rg_u16le(s + 2) : left;
        }
        pcm[i * 2] = left;
        pcm[i * 2 + 1] = right;
    }
    if (rate != RG_AUDIO_RATE) {
        int out_frames_n = (int) ((int64_t) frames * RG_AUDIO_RATE / rate);
        int16_t *resampled;
        int f;
        if (out_frames_n < 1) {
            out_frames_n = 1;
        }
        resampled = (int16_t *) malloc((size_t) out_frames_n * (size_t) RG_AUDIO_CH * sizeof(int16_t));
        if (resampled == NULL) {
            free(pcm);
            rg_audio_err(err, errn, "out of memory");
            return 0;
        }
        for (f = 0; f < out_frames_n; f++) {
            double src = (double) f * (double) rate / (double) RG_AUDIO_RATE;
            int i0 = (int) src;
            int i1 = i0 + 1;
            double t = src - (double) i0;
            if (i0 >= frames) {
                i0 = frames - 1;
            }
            if (i1 >= frames) {
                i1 = frames - 1;
            }
            resampled[f * 2] = rg_sat16((int) (pcm[i0 * 2] + (pcm[i1 * 2] - pcm[i0 * 2]) * t));
            resampled[f * 2 + 1] =
                    rg_sat16((int) (pcm[i0 * 2 + 1] + (pcm[i1 * 2 + 1] - pcm[i0 * 2 + 1]) * t));
        }
        free(pcm);
        pcm = resampled;
        frames = out_frames_n;
    }
    *out_pcm = pcm;
    *out_frames = frames;
    *out_rate = rate;
    *out_ch = ch;
    return 1;
}

static RgSound *rg_audio_find_sound(int64_t id) {
    int i;
    for (i = 0; i < RG_AUDIO_MAX_SOUNDS; i++) {
        if (g_sounds[i].used && g_sounds[i].id == id) {
            return &g_sounds[i];
        }
    }
    return NULL;
}

static RgVoice *rg_audio_find_voice(int64_t id) {
    int i;
    for (i = 0; i < RG_AUDIO_MAX_VOICES; i++) {
        if (g_voices[i].used && g_voices[i].id == id) {
            return &g_voices[i];
        }
    }
    return NULL;
}

static void rg_audio_mix(int16_t *out, int frames) {
    int i;
    int v;
    memset(out, 0, (size_t) frames * (size_t) RG_AUDIO_CH * sizeof(int16_t));
    rg_audio_lock();
    for (v = 0; v < RG_AUDIO_MAX_VOICES; v++) {
        RgVoice *voice = &g_voices[v];
        RgSound *sound;
        if (!voice->used || voice->done) {
            continue;
        }
        sound = rg_audio_find_sound(voice->sound);
        if (sound == NULL) {
            voice->done = 1;
            continue;
        }
        for (i = 0; i < frames; i++) {
            int left;
            int right;
            if (voice->pos >= sound->frames) {
                voice->done = 1;
                break;
            }
            left = out[i * 2] + (int) (sound->pcm[voice->pos * 2] * g_volume);
            right = out[i * 2 + 1] + (int) (sound->pcm[voice->pos * 2 + 1] * g_volume);
            out[i * 2] = rg_sat16(left);
            out[i * 2 + 1] = rg_sat16(right);
            voice->pos++;
        }
        if (voice->pos >= sound->frames) {
            voice->done = 1;
        }
    }
    rg_audio_unlock();
}

#if !defined(_WIN32) && !defined(__APPLE__) && !defined(__ANDROID__)
typedef struct _snd_pcm snd_pcm_t;
typedef long snd_pcm_sframes_t;
typedef unsigned long snd_pcm_uframes_t;
static void *g_alsa;
static snd_pcm_t *g_pcm;
static int (*p_snd_pcm_open)(snd_pcm_t **, const char *, int, int);
static int (*p_snd_pcm_close)(snd_pcm_t *);
static int (*p_snd_pcm_set_params)(snd_pcm_t *, int, int, unsigned int, unsigned int, int, unsigned int);
static snd_pcm_sframes_t (*p_snd_pcm_writei)(snd_pcm_t *, const void *, snd_pcm_uframes_t);
static int (*p_snd_pcm_recover)(snd_pcm_t *, int, int);
static int (*p_snd_pcm_drop)(snd_pcm_t *);
static int (*p_snd_pcm_nonblock)(snd_pcm_t *, int);
static void (*p_snd_lib_error_set_handler)(void *);

static void rg_audio_alsa_quiet(const char *file, int line, const char *fn, int err, const char *fmt, ...) {
    (void) file;
    (void) line;
    (void) fn;
    (void) err;
    (void) fmt;
}

static int rg_audio_alsa_open(void) {
    g_alsa = dlopen("libasound.so.2", RTLD_NOW);
    if (g_alsa == NULL) {
        return 0;
    }
    p_snd_lib_error_set_handler = (void (*)(void *)) dlsym(g_alsa, "snd_lib_error_set_handler");
    if (p_snd_lib_error_set_handler != NULL) {
        p_snd_lib_error_set_handler((void *) rg_audio_alsa_quiet);
    }
    p_snd_pcm_open = (int (*)(snd_pcm_t **, const char *, int, int)) dlsym(g_alsa, "snd_pcm_open");
    p_snd_pcm_close = (int (*)(snd_pcm_t *)) dlsym(g_alsa, "snd_pcm_close");
    p_snd_pcm_set_params = (int (*)(snd_pcm_t *, int, int, unsigned int, unsigned int, int, unsigned int))
            dlsym(g_alsa, "snd_pcm_set_params");
    p_snd_pcm_writei =
            (snd_pcm_sframes_t (*)(snd_pcm_t *, const void *, snd_pcm_uframes_t)) dlsym(g_alsa, "snd_pcm_writei");
    p_snd_pcm_recover = (int (*)(snd_pcm_t *, int, int)) dlsym(g_alsa, "snd_pcm_recover");
    p_snd_pcm_drop = (int (*)(snd_pcm_t *)) dlsym(g_alsa, "snd_pcm_drop");
    p_snd_pcm_nonblock = (int (*)(snd_pcm_t *, int)) dlsym(g_alsa, "snd_pcm_nonblock");
    if (p_snd_pcm_open == NULL || p_snd_pcm_close == NULL || p_snd_pcm_set_params == NULL
            || p_snd_pcm_writei == NULL) {
        return 0;
    }
    if (p_snd_pcm_open(&g_pcm, "default", 0, 0) < 0) {
        g_pcm = NULL;
        return 0;
    }
    /* format S16_LE = 2, access RW_INTERLEAVED = 3 */
    if (p_snd_pcm_set_params(g_pcm, 2, 3, RG_AUDIO_CH, RG_AUDIO_RATE, 1, 50000) < 0) {
        p_snd_pcm_close(g_pcm);
        g_pcm = NULL;
        return 0;
    }
    /* A device that stops consuming must not freeze the mixer clock. */
    if (p_snd_pcm_nonblock != NULL) {
        p_snd_pcm_nonblock(g_pcm, 1);
    }
    return 1;
}

static void rg_audio_alsa_write(const int16_t *buf, int frames) {
    snd_pcm_sframes_t wrote;
    if (g_pcm == NULL || p_snd_pcm_writei == NULL) {
        return;
    }
    wrote = p_snd_pcm_writei(g_pcm, buf, (snd_pcm_uframes_t) frames);
    /* -EAGAIN: the device is not taking frames right now. Keep the clock moving. */
    if (wrote < 0 && wrote != -11 && p_snd_pcm_recover != NULL) {
        p_snd_pcm_recover(g_pcm, (int) wrote, 1);
    }
}

#endif

#if defined(_WIN32)
static IAudioClient *g_client;
static IAudioRenderClient *g_render;
static UINT32 g_buf_frames;
static int g_wasapi_float;
static int g_wasapi_ch;
static int g_wasapi_rate;

static int rg_audio_wasapi_open(void) {
    HRESULT hr;
    IMMDeviceEnumerator *enumer = NULL;
    IMMDevice *device = NULL;
    WAVEFORMATEX *mix = NULL;
    WAVEFORMATEX want;
    hr = CoInitializeEx(NULL, COINIT_MULTITHREADED);
    if (FAILED(hr) && hr != RPC_E_CHANGED_MODE) {
        return 0;
    }
    hr = CoCreateInstance(&rg_CLSID_MMDeviceEnumerator, NULL, CLSCTX_ALL, &rg_IID_IMMDeviceEnumerator,
            (void **) &enumer);
    if (FAILED(hr) || enumer == NULL) {
        return 0;
    }
    hr = IMMDeviceEnumerator_GetDefaultAudioEndpoint(enumer, eRender, eConsole, &device);
    IMMDeviceEnumerator_Release(enumer);
    if (FAILED(hr) || device == NULL) {
        return 0;
    }
    hr = IMMDevice_Activate(device, &rg_IID_IAudioClient, CLSCTX_ALL, NULL, (void **) &g_client);
    IMMDevice_Release(device);
    if (FAILED(hr) || g_client == NULL) {
        return 0;
    }
    memset(&want, 0, sizeof(want));
    want.wFormatTag = WAVE_FORMAT_PCM;
    want.nChannels = RG_AUDIO_CH;
    want.nSamplesPerSec = RG_AUDIO_RATE;
    want.wBitsPerSample = 16;
    want.nBlockAlign = (WORD) (want.nChannels * want.wBitsPerSample / 8);
    want.nAvgBytesPerSec = want.nSamplesPerSec * want.nBlockAlign;
    hr = IAudioClient_Initialize(g_client, AUDCLNT_SHAREMODE_SHARED, 0, 10000000, 0, &want, NULL);
    if (FAILED(hr)) {
        hr = IAudioClient_GetMixFormat(g_client, &mix);
        if (FAILED(hr) || mix == NULL) {
            IAudioClient_Release(g_client);
            g_client = NULL;
            return 0;
        }
        hr = IAudioClient_Initialize(g_client, AUDCLNT_SHAREMODE_SHARED, 0, 10000000, 0, mix, NULL);
        if (FAILED(hr)) {
            CoTaskMemFree(mix);
            IAudioClient_Release(g_client);
            g_client = NULL;
            return 0;
        }
        g_wasapi_float = mix->wFormatTag == WAVE_FORMAT_IEEE_FLOAT || mix->wBitsPerSample == 32;
        g_wasapi_ch = mix->nChannels;
        g_wasapi_rate = (int) mix->nSamplesPerSec;
        CoTaskMemFree(mix);
    } else {
        g_wasapi_float = 0;
        g_wasapi_ch = RG_AUDIO_CH;
        g_wasapi_rate = RG_AUDIO_RATE;
    }
    hr = IAudioClient_GetBufferSize(g_client, &g_buf_frames);
    if (FAILED(hr)) {
        IAudioClient_Release(g_client);
        g_client = NULL;
        return 0;
    }
    hr = IAudioClient_GetService(g_client, &rg_IID_IAudioRenderClient, (void **) &g_render);
    if (FAILED(hr) || g_render == NULL) {
        IAudioClient_Release(g_client);
        g_client = NULL;
        return 0;
    }
    hr = IAudioClient_Start(g_client);
    if (FAILED(hr)) {
        IAudioRenderClient_Release(g_render);
        IAudioClient_Release(g_client);
        g_render = NULL;
        g_client = NULL;
        return 0;
    }
    return 1;
}

static void rg_audio_wasapi_write(const int16_t *buf, int frames) {
    UINT32 padding = 0;
    UINT32 avail;
    BYTE *dest = NULL;
    int i;
    int ch;
    if (g_client == NULL || g_render == NULL) {
        return;
    }
    if (FAILED(IAudioClient_GetCurrentPadding(g_client, &padding))) {
        return;
    }
    avail = g_buf_frames > padding ? g_buf_frames - padding : 0;
    if (avail == 0) {
        return;
    }
    if ((UINT32) frames > avail) {
        frames = (int) avail;
    }
    if (FAILED(IAudioRenderClient_GetBuffer(g_render, (UINT32) frames, &dest)) || dest == NULL) {
        return;
    }
    ch = g_wasapi_ch > 0 ? g_wasapi_ch : 2;
    if (g_wasapi_float) {
        float *out = (float *) dest;
        for (i = 0; i < frames; i++) {
            int c;
            float left = buf[i * 2] / 32768.0f;
            float right = buf[i * 2 + 1] / 32768.0f;
            for (c = 0; c < ch; c++) {
                out[i * ch + c] = (c == 0) ? left : (c == 1 ? right : 0.0f);
            }
        }
    } else {
        int16_t *out = (int16_t *) dest;
        for (i = 0; i < frames; i++) {
            int c;
            for (c = 0; c < ch; c++) {
                out[i * ch + c] = (c == 0) ? buf[i * 2] : (c == 1 ? buf[i * 2 + 1] : 0);
            }
        }
    }
    IAudioRenderClient_ReleaseBuffer(g_render, (UINT32) frames, 0);
}

static void rg_audio_wasapi_close(void) {
    if (g_client != NULL) {
        IAudioClient_Stop(g_client);
    }
    if (g_render != NULL) {
        IAudioRenderClient_Release(g_render);
        g_render = NULL;
    }
    if (g_client != NULL) {
        IAudioClient_Release(g_client);
        g_client = NULL;
    }
}
#endif

#if defined(__APPLE__) && !RG_MOBILE
#define RG_AQ_RING 8
static AudioQueueRef g_queue;
static int g_aq_live;
static int16_t g_aq_ring[RG_AQ_RING][RG_AUDIO_FRAMES * RG_AUDIO_CH];
static int g_aq_ring_r;
static int g_aq_ring_n;
static pthread_mutex_t g_aq_ring_lock = PTHREAD_MUTEX_INITIALIZER;
static int g_aq_open_result;
static int g_aq_open_done;
static int g_aq_abandoned;

static void rg_audio_aq_push(const int16_t *mix) {
    pthread_mutex_lock(&g_aq_ring_lock);
    if (g_aq_ring_n == RG_AQ_RING) {
        g_aq_ring_r = (g_aq_ring_r + 1) % RG_AQ_RING;
        g_aq_ring_n--;
    }
    memcpy(g_aq_ring[(g_aq_ring_r + g_aq_ring_n) % RG_AQ_RING], mix,
            (size_t) RG_AUDIO_FRAMES * (size_t) RG_AUDIO_CH * sizeof(int16_t));
    g_aq_ring_n++;
    pthread_mutex_unlock(&g_aq_ring_lock);
}

static void rg_audio_aq_cb(void *user, AudioQueueRef queue, AudioQueueBufferRef buf) {
    int frames;
    int bytes;
    (void) user;
    frames = (int) (buf->mAudioDataBytesCapacity / (RG_AUDIO_CH * sizeof(int16_t)));
    bytes = frames * RG_AUDIO_CH * (int) sizeof(int16_t);
    memset(buf->mAudioData, 0, (size_t) bytes);
    pthread_mutex_lock(&g_aq_ring_lock);
    if (g_aq_ring_n > 0) {
        int copy = frames < RG_AUDIO_FRAMES ? frames : RG_AUDIO_FRAMES;
        memcpy(buf->mAudioData, g_aq_ring[g_aq_ring_r],
                (size_t) copy * (size_t) RG_AUDIO_CH * sizeof(int16_t));
        g_aq_ring_r = (g_aq_ring_r + 1) % RG_AQ_RING;
        g_aq_ring_n--;
    }
    pthread_mutex_unlock(&g_aq_ring_lock);
    buf->mAudioDataByteSize = (UInt32) bytes;
    AudioQueueEnqueueBuffer(queue, buf, 0, NULL);
}

static int rg_audio_aq_open(void) {
    AudioStreamBasicDescription desc;
    int i;
    memset(&desc, 0, sizeof(desc));
    desc.mSampleRate = RG_AUDIO_RATE;
    desc.mFormatID = kAudioFormatLinearPCM;
    desc.mFormatFlags = kLinearPCMFormatFlagIsSignedInteger | kLinearPCMFormatFlagIsPacked;
    desc.mBytesPerPacket = RG_AUDIO_CH * 2;
    desc.mFramesPerPacket = 1;
    desc.mBytesPerFrame = RG_AUDIO_CH * 2;
    desc.mChannelsPerFrame = RG_AUDIO_CH;
    desc.mBitsPerChannel = 16;
    if (AudioQueueNewOutput(&desc, rg_audio_aq_cb, NULL, NULL, NULL, 0, &g_queue) != 0) {
        g_queue = NULL;
        return 0;
    }
    for (i = 0; i < 3; i++) {
        AudioQueueBufferRef buf = NULL;
        if (AudioQueueAllocateBuffer(g_queue, RG_AUDIO_FRAMES * RG_AUDIO_CH * 2, &buf) != 0) {
            AudioQueueDispose(g_queue, true);
            g_queue = NULL;
            return 0;
        }
        rg_audio_aq_cb(NULL, g_queue, buf);
    }
    if (AudioQueueStart(g_queue, NULL) != 0) {
        AudioQueueDispose(g_queue, true);
        g_queue = NULL;
        return 0;
    }
    g_aq_live = 1;
    return 1;
}

static void rg_audio_aq_close(void) {
    if (g_queue != NULL) {
        AudioQueueStop(g_queue, true);
        AudioQueueDispose(g_queue, true);
        g_queue = NULL;
    }
    g_aq_live = 0;
    pthread_mutex_lock(&g_aq_ring_lock);
    g_aq_ring_r = 0;
    g_aq_ring_n = 0;
    pthread_mutex_unlock(&g_aq_ring_lock);
}

static void *rg_audio_aq_open_worker(void *arg) {
    int ok;
    (void) arg;
    ok = rg_audio_aq_open();
    rg_audio_lock();
    if (g_aq_abandoned) {
        rg_audio_unlock();
        if (ok) {
            rg_audio_aq_close();
        }
        return NULL;
    }
    g_aq_open_result = ok;
    g_aq_open_done = 1;
    rg_audio_unlock();
    return NULL;
}

/* Core Audio can block on a machine with no usable output. Fall back instead of hanging. */
static int rg_audio_aq_open_timed(void) {
    pthread_t th;
    int waited = 0;
    g_aq_open_result = 0;
    g_aq_open_done = 0;
    g_aq_abandoned = 0;
    if (pthread_create(&th, NULL, rg_audio_aq_open_worker, NULL) != 0) {
        return 0;
    }
    pthread_detach(th);
    while (waited < 2000) {
        int done;
        rg_audio_lock();
        done = g_aq_open_done;
        rg_audio_unlock();
        if (done) {
            return g_aq_open_result;
        }
        rg_audio_sleep_ms(20);
        waited += 20;
    }
    rg_audio_lock();
    if (g_aq_open_done) {
        int ok = g_aq_open_result;
        rg_audio_unlock();
        return ok;
    }
    g_aq_abandoned = 1;
    rg_audio_unlock();
    return 0;
}
#endif

static int rg_audio_open_device(void) {
    if (rg_audio_forced_headless()) {
        return 0;
    }
#if defined(_WIN32)
    if (rg_audio_wasapi_open()) {
        snprintf(g_backend, sizeof(g_backend), "wasapi");
        return 1;
    }
    return 0;
#elif defined(__APPLE__) && !RG_MOBILE
    if (rg_audio_aq_open_timed()) {
        snprintf(g_backend, sizeof(g_backend), "coreaudio");
        return 1;
    }
    return 0;
#elif RG_MOBILE
    return 0;
#else
    if (rg_audio_alsa_open()) {
        snprintf(g_backend, sizeof(g_backend), "alsa");
        return 1;
    }
    return 0;
#endif
}

#if defined(_WIN32)
static DWORD WINAPI rg_audio_thread(LPVOID arg) {
    int16_t mix[RG_AUDIO_FRAMES * RG_AUDIO_CH];
    (void) arg;
    while (g_run) {
        rg_audio_mix(mix, RG_AUDIO_FRAMES);
        if (g_device_ok) {
            rg_audio_wasapi_write(mix, RG_AUDIO_FRAMES);
            rg_audio_sleep_ms(5);
        } else {
            rg_audio_sleep_ms((RG_AUDIO_FRAMES * 1000) / RG_AUDIO_RATE);
        }
    }
    return 0;
}
#else
static void *rg_audio_thread(void *arg) {
    int16_t mix[RG_AUDIO_FRAMES * RG_AUDIO_CH];
    (void) arg;
#if defined(__APPLE__) && !RG_MOBILE
    /* The mixer thread is the clock. AudioQueue only copies frames that are ready,
     * so a device that never drains cannot leave wait() blocked. */
    while (g_run) {
        rg_audio_mix(mix, RG_AUDIO_FRAMES);
        if (g_device_ok) {
            rg_audio_aq_push(mix);
        }
        rg_audio_sleep_ms((RG_AUDIO_FRAMES * 1000) / RG_AUDIO_RATE);
    }
#elif RG_MOBILE
    while (g_run) {
        rg_audio_mix(mix, RG_AUDIO_FRAMES);
        rg_audio_sleep_ms((RG_AUDIO_FRAMES * 1000) / RG_AUDIO_RATE);
    }
#else
    while (g_run) {
        rg_audio_mix(mix, RG_AUDIO_FRAMES);
        if (g_device_ok) {
            rg_audio_alsa_write(mix, RG_AUDIO_FRAMES);
        } else {
            rg_audio_sleep_ms((RG_AUDIO_FRAMES * 1000) / RG_AUDIO_RATE);
        }
    }
#endif
    return NULL;
}
#endif

static void rg_audio_ensure(void) {
    if (g_started) {
        return;
    }
    g_started = 1;
    snprintf(g_backend, sizeof(g_backend), "none");
    g_device_ok = rg_audio_open_device();
    g_run = 1;
#if defined(_WIN32)
    g_thread = CreateThread(NULL, 0, rg_audio_thread, NULL, 0, NULL);
#else
    if (pthread_create(&g_thread, NULL, rg_audio_thread, NULL) == 0) {
        g_thread_live = 1;
    }
#endif
}

const char *rg_audio_backend(void) {
    rg_audio_ensure();
    return g_backend;
}

static int64_t rg_audio_store(int16_t *pcm, int frames, int rate, int ch, char *err, size_t errn) {
    int i;
    rg_audio_lock();
    for (i = 0; i < RG_AUDIO_MAX_SOUNDS; i++) {
        if (!g_sounds[i].used) {
            g_sounds[i].used = 1;
            g_sounds[i].id = g_next_sound++;
            g_sounds[i].pcm = pcm;
            g_sounds[i].frames = frames;
            g_sounds[i].sample_rate = rate;
            g_sounds[i].channels = ch;
            g_sounds[i].duration_ms = frames * 1000 / RG_AUDIO_RATE;
            rg_audio_unlock();
            return g_sounds[i].id;
        }
    }
    rg_audio_unlock();
    free(pcm);
    rg_audio_err(err, errn, "too many sounds");
    return 0;
}

int64_t rg_audio_load_bytes(const unsigned char *bytes, size_t n, char *err, size_t errn) {
    int16_t *pcm = NULL;
    int frames = 0;
    int rate = 0;
    int ch = 0;
    if (n > RG_AUDIO_MAX_BYTES) {
        rg_audio_err(err, errn, "WAV too large");
        return 0;
    }
    if (!rg_audio_parse_wav(bytes, n, &pcm, &frames, &rate, &ch, err, errn)) {
        return 0;
    }
    rg_audio_ensure();
    return rg_audio_store(pcm, frames, rate, ch, err, errn);
}

void rg_audio_unload(int64_t sound) {
    int i;
    rg_audio_lock();
    for (i = 0; i < RG_AUDIO_MAX_SOUNDS; i++) {
        if (g_sounds[i].used && g_sounds[i].id == sound) {
            free(g_sounds[i].pcm);
            memset(&g_sounds[i], 0, sizeof(g_sounds[i]));
            break;
        }
    }
    rg_audio_unlock();
}

int64_t rg_audio_play(int64_t sound, char *err, size_t errn) {
    int i;
#if RG_MOBILE
    (void) sound;
    rg_audio_err(err, errn, "std.audio is not available on " RG_MOBILE_OS);
    return 0;
#endif
    rg_audio_ensure();
    rg_audio_lock();
    if (rg_audio_find_sound(sound) == NULL) {
        rg_audio_unlock();
        rg_audio_err(err, errn, "unknown sound");
        return 0;
    }
    for (i = 0; i < RG_AUDIO_MAX_VOICES; i++) {
        if (!g_voices[i].used || g_voices[i].done) {
            g_voices[i].used = 1;
            g_voices[i].id = g_next_voice++;
            g_voices[i].sound = sound;
            g_voices[i].pos = 0;
            g_voices[i].done = 0;
            rg_audio_unlock();
            return g_voices[i].id;
        }
    }
    rg_audio_unlock();
    rg_audio_err(err, errn, "too many voices");
    return 0;
}

void rg_audio_stop(int64_t voice) {
    RgVoice *v;
    rg_audio_lock();
    v = rg_audio_find_voice(voice);
    if (v != NULL) {
        v->done = 1;
    }
    rg_audio_unlock();
}

void rg_audio_stop_all(void) {
    int i;
    rg_audio_lock();
    for (i = 0; i < RG_AUDIO_MAX_VOICES; i++) {
        if (g_voices[i].used) {
            g_voices[i].done = 1;
        }
    }
    rg_audio_unlock();
}

void rg_audio_set_volume(double volume) {
    if (volume < 0.0) {
        volume = 0.0;
    }
    if (volume > 1.0) {
        volume = 1.0;
    }
    rg_audio_lock();
    g_volume = volume;
    rg_audio_unlock();
}

double rg_audio_volume(void) {
    double v;
    rg_audio_lock();
    v = g_volume;
    rg_audio_unlock();
    return v;
}

static int rg_audio_thread_running(void) {
#if defined(_WIN32)
    return g_thread != NULL;
#else
    return g_thread_live;
#endif
}

void rg_audio_wait(int64_t voice) {
    for (;;) {
        int done = 1;
        rg_audio_lock();
        {
            RgVoice *v = rg_audio_find_voice(voice);
            if (v != NULL && !v->done) {
                done = 0;
            }
        }
        rg_audio_unlock();
        if (done) {
            return;
        }
        if (!rg_audio_thread_running()) {
            int16_t mix[RG_AUDIO_FRAMES * RG_AUDIO_CH];
            rg_audio_mix(mix, RG_AUDIO_FRAMES);
            rg_audio_sleep_ms((RG_AUDIO_FRAMES * 1000) / RG_AUDIO_RATE);
        } else {
            rg_audio_sleep_ms(5);
        }
    }
}

int32_t rg_audio_playing(int64_t voice) {
    int playing = 0;
    rg_audio_lock();
    {
        RgVoice *v = rg_audio_find_voice(voice);
        playing = v != NULL && !v->done;
    }
    rg_audio_unlock();
    return playing;
}

int64_t rg_audio_tone(double freq, int32_t duration_ms, const char *wave, char *err, size_t errn) {
    int frames;
#if RG_MOBILE
    (void) freq;
    (void) duration_ms;
    (void) wave;
    rg_audio_err(err, errn, "std.audio is not available on " RG_MOBILE_OS);
    return 0;
#endif
    int i;
    int16_t *pcm;
    int64_t sound;
    int64_t voice;
    const char *kind = wave != NULL && wave[0] != '\0' ? wave : "sine";
    if (freq <= 0.0 || freq > 20000.0) {
        rg_audio_err(err, errn, "invalid frequency");
        return 0;
    }
    if (duration_ms <= 0 || duration_ms > RG_AUDIO_MAX_TONE_MS) {
        rg_audio_err(err, errn, "invalid duration");
        return 0;
    }
    if (strcmp(kind, "sine") != 0 && strcmp(kind, "square") != 0 && strcmp(kind, "triangle") != 0
            && strcmp(kind, "saw") != 0) {
        rg_audio_err(err, errn, "unknown waveform");
        return 0;
    }
    frames = (int) ((int64_t) duration_ms * RG_AUDIO_RATE / 1000);
    if (frames < 1) {
        frames = 1;
    }
    pcm = (int16_t *) malloc((size_t) frames * (size_t) RG_AUDIO_CH * sizeof(int16_t));
    if (pcm == NULL) {
        rg_audio_err(err, errn, "out of memory");
        return 0;
    }
    for (i = 0; i < frames; i++) {
        double t = (double) i / (double) RG_AUDIO_RATE;
        double phase = fmod(freq * t, 1.0);
        double s;
        int16_t sample;
        if (strcmp(kind, "square") == 0) {
            s = phase < 0.5 ? 1.0 : -1.0;
        } else if (strcmp(kind, "triangle") == 0) {
            s = phase < 0.5 ? (phase * 4.0 - 1.0) : (3.0 - phase * 4.0);
        } else if (strcmp(kind, "saw") == 0) {
            s = phase * 2.0 - 1.0;
        } else {
            s = sin(2.0 * 3.141592653589793 * freq * t);
        }
        sample = rg_sat16((int) (s * 16000.0));
        pcm[i * 2] = sample;
        pcm[i * 2 + 1] = sample;
    }
    rg_audio_ensure();
    sound = rg_audio_store(pcm, frames, RG_AUDIO_RATE, 1, err, errn);
    if (sound == 0) {
        return 0;
    }
    voice = rg_audio_play(sound, err, errn);
    return voice;
}

int32_t rg_audio_duration_ms(int64_t sound) {
    int32_t ms = 0;
    rg_audio_lock();
    {
        RgSound *s = rg_audio_find_sound(sound);
        if (s != NULL) {
            ms = s->duration_ms;
        }
    }
    rg_audio_unlock();
    return ms;
}

int32_t rg_audio_sample_rate(int64_t sound) {
    int32_t rate = 0;
    rg_audio_lock();
    {
        RgSound *s = rg_audio_find_sound(sound);
        if (s != NULL) {
            rate = s->sample_rate;
        }
    }
    rg_audio_unlock();
    return rate;
}

int32_t rg_audio_channels(int64_t sound) {
    int32_t ch = 0;
    rg_audio_lock();
    {
        RgSound *s = rg_audio_find_sound(sound);
        if (s != NULL) {
            ch = s->channels;
        }
    }
    rg_audio_unlock();
    return ch;
}

#ifdef RG_AUDIO_RUNTIME
static int rg_audio_read_file(const char *path, unsigned char **out, size_t *n) {
    FILE *fp;
    long sz;
    unsigned char *buf;
    fp = fopen(path, "rb");
    if (fp == NULL) {
        return 0;
    }
    if (fseek(fp, 0, SEEK_END) != 0) {
        fclose(fp);
        return 0;
    }
    sz = ftell(fp);
    if (sz < 0 || sz > RG_AUDIO_MAX_BYTES) {
        fclose(fp);
        return 0;
    }
    if (fseek(fp, 0, SEEK_SET) != 0) {
        fclose(fp);
        return 0;
    }
    buf = (unsigned char *) malloc(sz > 0 ? (size_t) sz : 1);
    if (buf == NULL) {
        fclose(fp);
        rg_die("out of memory");
        return 0;
    }
    if (sz > 0 && fread(buf, 1, (size_t) sz, fp) != (size_t) sz) {
        free(buf);
        fclose(fp);
        return 0;
    }
    fclose(fp);
    *out = buf;
    *n = (size_t) sz;
    return 1;
}

static double rg_audio_arg_num(RGValue *args, int32_t i, int32_t argc, const char *what) {
    if (args == NULL || i < 0 || i >= argc || (args[i].kind != RG_INT && args[i].kind != RG_FLOAT)) {
        rg_fail(what);
        return 0;
    }
    return rg_f64(&args[i]);
}

static int64_t rg_audio_arg_int(RGValue *args, int32_t i, int32_t argc, const char *what) {
    if (args == NULL || i < 0 || i >= argc || args[i].kind != RG_INT) {
        rg_fail(what);
        return 0;
    }
    return args[i].i;
}

static const char *rg_audio_arg_str(RGValue *args, int32_t i, int32_t argc, const char *what) {
    if (args == NULL || i < 0 || i >= argc || args[i].kind != RG_STRING) {
        rg_fail(what);
        return "";
    }
    return args[i].p != NULL ? args[i].p : "";
}

static void rg_audio_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    char err[128];
    err[0] = '\0';
    if (strcmp(name, "backend") == 0) {
        if (argc != 0) {
            rg_fail("__audio.backend takes 0 arguments");
            return;
        }
        rg_set_string(dest, rg_audio_backend());
        return;
    }
    if (strcmp(name, "load") == 0) {
        char *path;
        unsigned char *buf = NULL;
        size_t n = 0;
        int64_t id;
        if (argc != 1) {
            rg_fail("__audio.load takes 1 argument");
            return;
        }
        path = rg_sandbox_path(rg_audio_arg_str(args, 0, argc, "__audio.load expects String"));
        if (path == NULL) {
            rg_set_void(dest);
            return;
        }
        if (!rg_audio_read_file(path, &buf, &n)) {
            char msg[4200];
            snprintf(msg, sizeof(msg), "cannot read '%s'", path);
            free(path);
            rg_throw_str(msg);
            rg_set_void(dest);
            return;
        }
        free(path);
        id = rg_audio_load_bytes(buf, n, err, sizeof(err));
        free(buf);
        if (id == 0) {
            rg_throw_str(err[0] ? err : "invalid WAV");
            rg_set_void(dest);
            return;
        }
        rg_set_int(dest, id);
        return;
    }
    if (strcmp(name, "load_bytes") == 0) {
        unsigned char *buf = NULL;
        size_t n = 0;
        int64_t id;
        if (argc != 1) {
            rg_fail("__audio.load_bytes takes 1 argument");
            return;
        }
        if (!rg_bytes_from_array(&args[0], &buf, &n)) {
            rg_set_void(dest);
            return;
        }
        id = rg_audio_load_bytes(buf, n, err, sizeof(err));
        free(buf);
        if (id == 0) {
            rg_throw_str(err[0] ? err : "invalid WAV");
            rg_set_void(dest);
            return;
        }
        rg_set_int(dest, id);
        return;
    }
    if (strcmp(name, "play") == 0) {
        int64_t voice;
        if (argc != 1) {
            rg_fail("__audio.play takes 1 argument");
            return;
        }
        voice = rg_audio_play(rg_audio_arg_int(args, 0, argc, "__audio.play expects Int"), err, sizeof(err));
        if (voice == 0) {
            rg_throw_str(err[0] ? err : "unknown sound");
            rg_set_void(dest);
            return;
        }
        rg_set_int(dest, voice);
        return;
    }
    if (strcmp(name, "stop") == 0) {
        if (argc != 1) {
            rg_fail("__audio.stop takes 1 argument");
            return;
        }
        rg_audio_stop(rg_audio_arg_int(args, 0, argc, "__audio.stop expects Int"));
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "stop_all") == 0) {
        if (argc != 0) {
            rg_fail("__audio.stop_all takes 0 arguments");
            return;
        }
        rg_audio_stop_all();
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "set_volume") == 0) {
        if (argc != 1) {
            rg_fail("__audio.set_volume takes 1 argument");
            return;
        }
        rg_audio_set_volume(rg_audio_arg_num(args, 0, argc, "__audio.set_volume expects Float"));
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "volume") == 0) {
        if (argc != 0) {
            rg_fail("__audio.volume takes 0 arguments");
            return;
        }
        rg_set_float(dest, rg_audio_volume());
        return;
    }
    if (strcmp(name, "wait") == 0) {
        if (argc != 1) {
            rg_fail("__audio.wait takes 1 argument");
            return;
        }
        rg_audio_wait(rg_audio_arg_int(args, 0, argc, "__audio.wait expects Int"));
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "playing") == 0) {
        if (argc != 1) {
            rg_fail("__audio.playing takes 1 argument");
            return;
        }
        rg_set_bool(dest, rg_audio_playing(rg_audio_arg_int(args, 0, argc, "__audio.playing expects Int")));
        return;
    }
    if (strcmp(name, "tone") == 0) {
        int64_t voice;
        if (argc != 3) {
            rg_fail("__audio.tone takes 3 arguments");
            return;
        }
        voice = rg_audio_tone(rg_audio_arg_num(args, 0, argc, "__audio.tone expects Float"),
                (int32_t) rg_audio_arg_int(args, 1, argc, "__audio.tone expects Int"),
                rg_audio_arg_str(args, 2, argc, "__audio.tone expects String"), err, sizeof(err));
        if (voice == 0) {
            rg_throw_str(err[0] ? err : "invalid tone");
            rg_set_void(dest);
            return;
        }
        rg_set_int(dest, voice);
        return;
    }
    if (strcmp(name, "unload") == 0) {
        if (argc != 1) {
            rg_fail("__audio.unload takes 1 argument");
            return;
        }
        rg_audio_unload(rg_audio_arg_int(args, 0, argc, "__audio.unload expects Int"));
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "duration_ms") == 0 || strcmp(name, "sample_rate") == 0 || strcmp(name, "channels") == 0) {
        int64_t sound;
        if (argc != 1) {
            rg_fail("__audio metadata takes 1 argument");
            return;
        }
        sound = rg_audio_arg_int(args, 0, argc, "__audio metadata expects Int");
        if (strcmp(name, "duration_ms") == 0) {
            rg_set_int(dest, rg_audio_duration_ms(sound));
        } else if (strcmp(name, "sample_rate") == 0) {
            rg_set_int(dest, rg_audio_sample_rate(sound));
        } else {
            rg_set_int(dest, rg_audio_channels(sound));
        }
        return;
    }
    rg_fail("unknown function __audio");
}
#endif

#endif
