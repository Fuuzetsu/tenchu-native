#include <stdbool.h>
#include <stdint.h>
#include <fcntl.h>
#include <string.h>
#include <unistd.h>
#include <orbis/AudioOut.h>
#include <orbis/Pad.h>
#include <orbis/UserService.h>
#include <orbis/VideoOut.h>
#include <orbis/libkernel.h>

#define ROOT "/data/tenchu/"
static int disc = -1;
static int video, pad, audio;
static void *buffers[2];

int64_t ps4_open(void) {
    if (disc >= 0)
        sceKernelClose(disc);
    disc = sceKernelOpen(ROOT "gaisen.bin", O_RDONLY, 0);
    return disc < 0 ? -1 : sceKernelLseek(disc, 0, SEEK_END);
}

bool ps4_read(uint64_t offset, uint8_t *dest, size_t size) {
    while (size) {
        size_t n = sceKernelPread(disc, dest, size, offset);
        if (!n || n > size)
            return false;
        offset += n;
        dest += n;
        size -= n;
    }
    return true;
}

static const char *checkpoint(bool backup) {
    return backup ? ROOT "progress.bak" : ROOT "progress.sav";
}

int ps4_load(bool backup, uint8_t *dest, size_t size) {
    int file = sceKernelOpen(checkpoint(backup), O_RDONLY, 0);
    if (file < 0)
        return file == (int)ORBIS_KERNEL_ERROR_ENOENT ? 0 : -1;
    size_t n = sceKernelRead(file, dest, size);
    sceKernelClose(file);
    return n && n <= size ? (int)n : -1;
}

bool ps4_save(bool backup, const uint8_t *src, size_t size) {
    int file = sceKernelOpen(checkpoint(backup), O_CREAT | O_TRUNC | O_WRONLY, 0644);
    if (file < 0)
        return false;
    bool ok = sceKernelWrite(file, src, size) == size && sceKernelFsync(file) == 0;
    return sceKernelClose(file) == 0 && ok;
}

uint32_t ps4_pad(void) {
    OrbisPadData state = {0};
    if (scePadReadState(pad, &state) < 0 || !state.connected)
        return 0x80800000;
    uint32_t buttons = state.buttons & 0xfffe;
    if (state.buttons & ORBIS_PAD_BUTTON_TOUCH_PAD)
        buttons |= 1;
    return buttons | ((uint32_t)state.leftStick.x << 16) | ((uint32_t)state.leftStick.y << 24);
}

bool ps4_output(const int16_t *samples) {
    return sceAudioOutOutput(audio, samples) >= 0;
}

enum { WIDTH = 1920, HEIGHT = 1080, ALIGNMENT = 0x200000, STRIDE = 0x800000 };

static bool start_video(void) {
    video = sceVideoOutOpen(ORBIS_VIDEO_USER_MAIN, ORBIS_VIDEO_OUT_BUS_MAIN, 0, NULL);
    if (video < 0)
        return false;
    off_t base;
    size_t size = 2 * STRIDE;
    if (sceKernelAllocateDirectMemory(0, sceKernelGetDirectMemorySize(), size, ALIGNMENT,
                                      ORBIS_KERNEL_WC_GARLIC, &base) < 0)
        return false;
    if (sceKernelMapDirectMemory(&buffers[0], size,
                                 ORBIS_KERNEL_PROT_CPU_RW | ORBIS_KERNEL_PROT_GPU_READ,
                                 0, base, ALIGNMENT) < 0)
        return false;
    buffers[1] = (uint8_t *)buffers[0] + STRIDE;
    memset(buffers[0], 0, size);
    OrbisVideoOutBufferAttribute attr;
    sceVideoOutSetBufferAttribute(&attr, ORBIS_VIDEO_OUT_PIXEL_FORMAT_A8B8G8R8_SRGB,
                                  ORBIS_VIDEO_OUT_TILING_MODE_LINEAR,
                                  ORBIS_VIDEO_OUT_ASPECT_RATIO_16_9, WIDTH, HEIGHT, WIDTH);
    return sceVideoOutRegisterBuffers(video, 0, buffers, 2, &attr) == 0;
}

void ps4_show(const uint32_t *pixels) {
    static int64_t last_flip;
    OrbisVideoOutFlipStatus status;
    // Wait for the last submission to replace the old scanout before reusing it.
    while (last_flip && sceVideoOutGetFlipStatus(video, &status) == 0 && status.flipArg != last_flip)
        sceKernelUsleep(500);
    int index = last_flip & 1;
    uint32_t *out = buffers[index];
    // A centred integer scale preserves the original 4:3 viewport.
    for (int y = 0; y < HEIGHT; ++y) {
        uint32_t *row = out + WIDTH * y + (WIDTH - 4 * 360) / 2;
        const uint32_t *src = pixels + (y / 4) * 360;
        for (int x = 0; x < 360; ++x) {
            uint32_t color = src[x] | 0xff000000;
            row[4*x] = row[4*x+1] = row[4*x+2] = row[4*x+3] = color;
        }
    }
    if (sceVideoOutSubmitFlip(video, index, ORBIS_VIDEO_OUT_FLIP_VSYNC, last_flip + 1) == 0)
        ++last_flip;
}

extern _Noreturn void tenchu_main(void);

int main(void) {
    int32_t user;
    if (sceUserServiceInitialize(NULL) < 0 || sceUserServiceGetInitialUser(&user) < 0)
        return 1;
    if (scePadInit() < 0 || sceAudioOutInit() < 0 || !start_video())
        return 1;
    pad = scePadOpen(user, ORBIS_PAD_PORT_TYPE_STANDARD, 0, NULL);
    audio = sceAudioOutOpen(ORBIS_USER_SERVICE_USER_ID_SYSTEM, ORBIS_AUDIO_OUT_PORT_TYPE_MAIN, 0,
                            256, 48000, ORBIS_AUDIO_OUT_PARAM_FORMAT_S16_STEREO);
    if (pad < 0 || audio < 0)
        return 1;
    tenchu_main();
}
