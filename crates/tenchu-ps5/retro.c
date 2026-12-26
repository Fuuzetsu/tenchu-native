// The PS5 frontend owns the clock, VFS, controller and save RAM lifecycle.
#include <libretro.h>

enum { WIDTH = 360, HEIGHT = 270, RATE = 48000, FPS = 30, FRAMES = RATE / FPS };

// Rust emits bcmp for slice equality. Use the same binding as ordered comparisons.
extern int memcmp(const void *, const void *, size_t);
int bcmp(const void *a, const void *b, size_t size) { return memcmp(a, b, size); }

struct Core;
extern struct Core *tenchu_load(uint64_t length, uint8_t **ram, size_t *size);
extern const uint32_t *tenchu_run(struct Core *, uint16_t buttons, int16_t x, int16_t y,
                                  bool reset, int16_t *pcm);
extern void tenchu_unload(struct Core *);

static retro_environment_t environment;
static retro_video_refresh_t video;
static retro_audio_sample_batch_t batch;
static retro_audio_sample_t sample;
static retro_input_poll_t poll;
static retro_input_state_t input;
static const struct retro_vfs_interface *vfs;
static struct retro_vfs_file_handle *disc;
static struct Core *core;
static uint8_t *save;
static size_t save_size;
static bool reset;

void retro_set_environment(retro_environment_t cb) { environment = cb; }
void retro_set_video_refresh(retro_video_refresh_t cb) { video = cb; }
void retro_set_audio_sample_batch(retro_audio_sample_batch_t cb) { batch = cb; }
void retro_set_audio_sample(retro_audio_sample_t cb) { sample = cb; }
void retro_set_input_poll(retro_input_poll_t cb) { poll = cb; }
void retro_set_input_state(retro_input_state_t cb) { input = cb; }
unsigned retro_api_version(void) { return RETRO_API_VERSION; }
void retro_init(void) {}
void retro_deinit(void) { retro_unload_game(); }

void retro_get_system_info(struct retro_system_info *info) {
    *info = (struct retro_system_info){
        .library_name = "Tenchu Native",
        .library_version = TENCHU_VERSION,
        .valid_extensions = "gaisen",
        .need_fullpath = true,
        .block_extract = true,
    };
}

void retro_get_system_av_info(struct retro_system_av_info *info) {
    *info = (struct retro_system_av_info){
        .geometry = {WIDTH, HEIGHT, WIDTH, HEIGHT, 4.0f / 3.0f},
        .timing = {FPS, RATE},
    };
}

bool ps5_read(uint64_t offset, uint8_t *data, size_t size) {
    // RetroArch 1.22.2 passes through fseek's zero on buffered files.
    int64_t result = vfs->seek(disc, offset, RETRO_VFS_SEEK_POSITION_START);
    if (result != 0 && result != (int64_t)offset)
        return false;
    while (size) {
        int64_t n = vfs->read(disc, data, size);
        if (n <= 0 || (uint64_t)n > size)
            return false;
        data += n;
        size -= n;
    }
    return true;
}

bool retro_load_game(const struct retro_game_info *game) {
    struct retro_vfs_interface_info io = {.required_interface_version = 1};
    enum retro_pixel_format format = RETRO_PIXEL_FORMAT_XRGB8888;
    if (core || !game || !game->path || !environment ||
        !environment(RETRO_ENVIRONMENT_SET_PIXEL_FORMAT, &format) ||
        !environment(RETRO_ENVIRONMENT_GET_VFS_INTERFACE, &io) || !io.iface)
        return false;
    vfs = io.iface;
    disc = vfs->open(game->path, RETRO_VFS_FILE_ACCESS_READ, RETRO_VFS_FILE_ACCESS_HINT_NONE);
    if (!disc)
        return false;
    int64_t length = vfs->size(disc);
    if (length <= 0) {
        retro_unload_game();
        return false;
    }
    core = tenchu_load(length, &save, &save_size);
    reset = true;
    return true;
}

void retro_unload_game(void) {
    if (disc)
        vfs->close(disc);
    disc = NULL;
    tenchu_unload(core);
    core = NULL;
    save = NULL;
    save_size = 0;
}

void retro_run(void) {
    static uint32_t pixels[WIDTH * HEIGHT];
    static int16_t pcm[FRAMES * 2];
    if (!core)
        return;
    poll();
    uint16_t held = 0;
    for (unsigned i = 0; i <= RETRO_DEVICE_ID_JOYPAD_R2; ++i)
        if (input(0, RETRO_DEVICE_JOYPAD, 0, i))
            held |= 1u << i;
    int16_t x = input(0, RETRO_DEVICE_ANALOG, RETRO_DEVICE_INDEX_ANALOG_LEFT, RETRO_DEVICE_ID_ANALOG_X);
    int16_t y = input(0, RETRO_DEVICE_ANALOG, RETRO_DEVICE_INDEX_ANALOG_LEFT, RETRO_DEVICE_ID_ANALOG_Y);
    const uint32_t *rgba = tenchu_run(core, held, x, y, reset, pcm);
    reset = false;
    for (unsigned i = 0; i < WIDTH * HEIGHT; ++i) {
        uint32_t p = rgba[i];
        pixels[i] = ((p & 255) << 16) | (p & 0xff00) | ((p >> 16) & 255);
    }
    video(pixels, WIDTH, HEIGHT, WIDTH * sizeof(*pixels));
    if (batch)
        batch(pcm, FRAMES);
    else if (sample)
        for (unsigned i = 0; i < FRAMES; ++i)
            sample(pcm[i * 2], pcm[i * 2 + 1]);
}

void retro_reset(void) { reset = true; }
unsigned retro_get_region(void) { return RETRO_REGION_NTSC; }
void *retro_get_memory_data(unsigned id) { return id == RETRO_MEMORY_SAVE_RAM ? save : NULL; }
size_t retro_get_memory_size(unsigned id) { return id == RETRO_MEMORY_SAVE_RAM ? save_size : 0; }
void retro_set_controller_port_device(unsigned port, unsigned device) {}
bool retro_load_game_special(unsigned type, const struct retro_game_info *games, size_t count) { return false; }
size_t retro_serialize_size(void) { return 0; }
bool retro_serialize(void *data, size_t size) { return false; }
bool retro_unserialize(const void *data, size_t size) { return false; }
void retro_cheat_reset(void) {}
void retro_cheat_set(unsigned index, bool enabled, const char *code) {}
