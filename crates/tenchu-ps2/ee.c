// PS2SDK owns the IOP modules and the only open disc handle. No background
// thread calls Rust, even while the IOP is playing a block of stereo samples.
#include <audsrv.h>
#include <dirent.h>
#include <dma.h>
#include <draw.h>
#include <errno.h>
#include <graph.h>
#include <gs_psm.h>
#include <iopcontrol.h>
#include <kernel.h>
#include <libpad.h>
#include <loadfile.h>
#include <sbv_patches.h>
#include <sifrpc.h>
#include <stdio.h>
#include <string.h>
#include <strings.h>
#include <timer.h>

#define IRX(name) extern unsigned char name[], name##_end[]
IRX(libsd);
IRX(audsrv);
IRX(usbd);
IRX(usbhdfsd);
#define START(name) start_module(name, name##_end)

static int start_module(void *module, void *end) {
    int status;
    int id = SifExecModuleBuffer(module, (char *)end - (char *)module, 0, NULL, &status);
    return id >= 0 && status == 0;
}

static FILE *disc;
static int host, benchmark, sequel;
static const char *track;

static FILE *open_data(const char *name, const char *mode) {
    char path[64];
    snprintf(path, sizeof(path), "%s%s", host ? "host:" : "mass:/tenchu/", name);
    return fopen(path, mode);
}

int ps2_open(int second) {
    sequel = second;
    track = sequel ? "tenchu2.bin" : "gaisen.bin";
    if (disc)
        fclose(disc);
    for (int i = 0; i < (host ? 1 : 300); ++i) {
        disc = open_data(track, "rb");
        if (disc)
            break;
        graph_wait_vsync();
    }
    if (!disc || fseek(disc, 0, SEEK_END))
        return -1;
    if (host && !benchmark) {
        FILE *marker = open_data("benchmark.txt", "rb");
        if (marker) {
            fclose(marker);
            benchmark = 1;
        }
    }
    return ftell(disc);
}

int ps2_read(unsigned offset, void *dst, unsigned size) {
    if (fseek(disc, offset, SEEK_SET))
        return -1;
    return fread(dst, 1, size, disc) == size ? 0 : -1;
}

static const char *checkpoint(int backup) {
    if (sequel)
        return backup ? "tenchu2.bak" : "tenchu2.sav";
    return backup ? "progress.bak" : "progress.sav";
}

// PCSX2 reports EIO for both a missing host file and a denied open.
// Only start fresh if we can list the disc directory and the save is absent.
static int missing_checkpoint(int backup) {
    if (errno == ENOENT)
        return 1;
    if (!host || errno != EIO)
        return 0;
    DIR *dir = opendir("host:");
    if (!dir)
        return 0;
    int found_disc = 0;
    struct dirent *entry;
    errno = 0;
    while ((entry = readdir(dir))) {
        if (!strcasecmp(entry->d_name, checkpoint(backup)))
            break;
        if (!strcasecmp(entry->d_name, track))
            found_disc = 1;
    }
    int missing = found_disc && !entry && !errno;
    return closedir(dir) == 0 && missing;
}

int ps2_load(int backup, void *dst, unsigned capacity) {
    FILE *file = open_data(checkpoint(backup), "rb");
    if (!file)
        return missing_checkpoint(backup) ? 0 : -1;
    int n = fread(dst, 1, capacity, file);
    if (!n || ferror(file))
        n = -1;
    fclose(file);
    return n;
}

int ps2_save(int backup, const void *src, unsigned size) {
    if (host) {
        FILE *old = open_data(checkpoint(backup), "rb");
        if (old ? fclose(old) != 0 : !missing_checkpoint(backup))
            return -1;
    }
    FILE *file = open_data(checkpoint(backup), "wb");
    if (!file)
        return -1;
    int written = fwrite(src, 1, size, file) == size;
    return fclose(file) == 0 && written ? 0 : -1;
}

enum { WIDTH = 360, HEIGHT = 270, PITCH = 512, LINES = 448 };
static qword_t packet[64] __attribute__((aligned(64)));
static unsigned scanout[LINES][PITCH] __attribute__((aligned(64)));
static int buffers[2], front;
static int streaming;

// Opt-in host diagnostics. No filesystem traffic while playing. The first
// audio tick starts the clock, and a menu ends the continuous interval.
struct Second {
    unsigned ticks, frames, gap_us, upload_bytes;
};
enum { LIMIT = 1200, LIMIT_US = LIMIT * 1000000 };
static struct Second seconds[LIMIT];
static unsigned long long start, last;
static unsigned elapsed;

static void measure(int frame) {
    unsigned long long now = GetTimerSystemTime();
    if (!start)
        start = last = now;
    unsigned long long us = (now - start) * 125 / 18432;
    if (us >= LIMIT_US) {
        elapsed = LIMIT_US - 1;
        return;
    }
    elapsed = us;
    struct Second *row = &seconds[elapsed / 1000000];
    if (frame) {
        unsigned gap = (now - last) * 125 / 18432;
        if (gap > row->gap_us)
            row->gap_us = gap;
        last = now;
        row->frames++;
    } else {
        row->ticks++;
    }
}

static void report(void) {
    if (!start)
        return;
    FILE *file = open_data("performance.csv", "wb");
    if (file) {
        fprintf(file, "second,duration_us,ticks,frames,max_gap_us,upload_bytes\n");
        for (unsigned i = 0; i <= elapsed / 1000000; i++) {
            const struct Second *row = &seconds[i];
            unsigned duration = elapsed - 1000000 * i;
            fprintf(file, "%u,%u,%u,%u,%u,%u\n", i, duration < 1000000 ? duration : 1000000,
                    row->ticks, row->frames, row->gap_us, row->upload_bytes);
        }
        fclose(file);
    }
    start = 0;
    elapsed = 0;
    memset(seconds, 0, sizeof(seconds));
}

static void start_video(void) {
    dma_channel_initialize(DMA_CHANNEL_GIF, NULL, 0);
    dma_channel_fast_waits(DMA_CHANNEL_GIF);
    for (int i = 0; i < 2; i++)
        buffers[i] = graph_vram_allocate(PITCH, LINES, GS_PSM_32, GRAPH_ALIGN_PAGE);
    graph_initialize(buffers[0], PITCH, LINES, GS_PSM_32, 0, 0);
}

void ps2_show(const unsigned *pixels) {
    // Menus don't produce ticks. The IOP would loop the last PCM buffer
    // until the next mission or resume, even after the mixer paused.
    if (streaming) {
        audsrv_stop_audio();
        streaming = 0;
    }
    report();
    for (int y = 0; y < LINES; y++)
        for (int x = 0; x < PITCH; ++x)
            scanout[y][x] = pixels[(y * HEIGHT / LINES) * WIDTH + x * WIDTH / PITCH];
    SyncDCache(scanout, scanout + LINES);
    front ^= 1;
    qword_t *q =
        draw_texture_transfer(packet, scanout, PITCH, LINES, GS_PSM_32, buffers[front], PITCH);
    q = draw_texture_flush(q);
    dma_channel_send_chain(DMA_CHANNEL_GIF, packet, q - packet, 0, 0);
    dma_wait_fast();
    graph_set_framebuffer_filtered(buffers[front], PITCH, GS_PSM_32, 0, 0);
}

void ps2_wait(void) {
    graph_wait_vsync();
    qword_t *q = draw_finish(packet);
    dma_channel_send_normal(DMA_CHANNEL_GIF, packet, q - packet, 0, 0);
    draw_wait_finish();
}

void ps2_time(unsigned long long *micros) {
    // EE bus clock runs at 147.456 MHz.
    *micros = GetTimerSystemTime() * 125 / 18432;
}

static unsigned char pad[256] __attribute__((aligned(64)));
static int pad_ready;
unsigned ps2_pad(void) {
    static int requested;
    unsigned word = 0x80800000;
    if (!pad_ready)
        return word;
    int state = padGetState(0, 0);
    if (state == PAD_STATE_DISCONN)
        requested = 0;
    if (state != PAD_STATE_STABLE && state != PAD_STATE_FINDCTP1)
        return word;
    struct padButtonStatus data;
    if (!padRead(0, 0, &data))
        return word;
    if (data.mode >> 4 == PAD_TYPE_DUALSHOCK || data.mode >> 4 == PAD_TYPE_ANALOG) {
        word = (unsigned)data.ljoy_h << 16 | (unsigned)data.ljoy_v << 24;
    } else if (!requested) {
        requested = 1;
        padSetMainMode(0, 0, PAD_MMODE_DUALSHOCK, PAD_MMODE_UNLOCK);
    }
    return word | (unsigned short)~data.btns;
}

static int sound;
static void start_sound(void) {
    struct audsrv_fmt_t format = {.bits = 16, .freq = 48000, .channels = 2};
    if (START(libsd) && START(audsrv) && audsrv_init() == 0 && audsrv_set_format(&format) == 0) {
        audsrv_set_volume(MAX_VOLUME);
        sound = 1;
    }
}

void ps2_audio(const void *data, unsigned bytes) {
    if (benchmark)
        measure(0);
    if (!sound)
        return;
    // audsrv resumes on submission and limits the write to available space.
    audsrv_play_audio(data, bytes);
    streaming = 1;
}

extern void tenchu_main(void) __attribute__((noreturn));

int main(int argc, char **argv) {
    sceSifInitRpc(0);
    host = argc > 0 && (strncmp(argv[0], "host:", 5) == 0 || strncmp(argv[0], "host0:", 6) == 0);
    if (!host) {
        while (!SifIopReset(NULL, 0)) {
        }
        while (!SifIopSync()) {
        }
        sceSifInitRpc(0);
    }
    // The ROM loader may need buffer support for the sound modules too.
    sbv_patch_enable_lmb();
    if (!host) {
        START(usbd);
        START(usbhdfsd);
    }
    start_video();
    SifLoadModule("rom0:SIO2MAN", 0, NULL);
    SifLoadModule("rom0:PADMAN", 0, NULL);
    pad_ready = padInit(0) > 0 && padPortOpen(0, 0, pad) > 0;
    start_sound();
    tenchu_main();
}

// Addresses in GS registers are in units of 256 bytes (textures) or 8 KiB
// (framebuffers). PS2SDK's graph and transfer functions take 32-bit words.
unsigned ps2_back(void) { return buffers[front ^ 1] >> 11; }

void ps2_packet(void *commands, unsigned count) {
    dma_channel_send_normal(DMA_CHANNEL_GIF, commands, count, 0, 0);
    dma_wait_fast();
}

void ps2_upload(void *data, unsigned block, unsigned size, unsigned format) {
    unsigned bytes = size * size * (format == GS_PSM_8 ? 1 : format == GS_PSM_16 ? 2 : 4);
    if (start && elapsed < LIMIT_US - 1)
        seconds[elapsed / 1000000].upload_bytes += bytes;
    SyncDCache(data, (char *)data + bytes);
    qword_t *q =
        draw_texture_transfer(packet, data, size, size, format, block * 64, size < 64 ? 64 : size);
    q = draw_texture_flush(q);
    dma_channel_send_chain(DMA_CHANNEL_GIF, packet, q - packet, 0, 0);
    dma_wait_fast();
}

void ps2_present(void) {
    draw_wait_finish();
    front ^= 1;
    graph_set_framebuffer_filtered(buffers[front], PITCH, GS_PSM_32, 0, 0);
    if (benchmark)
        measure(1);
}
