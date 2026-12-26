// Load the packaged PS5 object through the frontend's own loader on the build
// host. Exercise the callback lifecycle even with no retail data in the build.
#ifdef NDEBUG
#error The PS5 core probe requires assertions
#endif
#include <algorithm>
#include <cassert>
#include <cstdio>
#include <cstring>
#include <dlfcn.h>
#include <libretro.h>

extern "C" void *ps5_core_dlopen(const char *, int);
extern "C" void *ps5_core_dlsym(void *, const char *);
extern "C" int ps5_core_dlclose(void *);
extern "C" char *ps5_core_dlerror();
extern "C" unsigned ps5_core_threads_live() { return 0; }
extern "C" void *ps5_core_import(const char *name) {
    // Keep the import set within bindings used by the shipped PS5 cores.
    for (const char *symbol : {"memcmp", "memcpy", "memmove", "memset"})
        if (!std::strcmp(name, symbol))
            return dlsym(RTLD_DEFAULT, name);
    return nullptr;
}

static unsigned videos, batches, opens, closes, reads;
static retro_vfs_interface vfs;
static retro_vfs_file_handle *open_file(const char *path, unsigned mode, unsigned) {
    assert(mode == RETRO_VFS_FILE_ACCESS_READ);
    ++opens;
    return reinterpret_cast<retro_vfs_file_handle *>(std::fopen(path, "rb"));
}

static FILE *file(retro_vfs_file_handle *f) { return reinterpret_cast<FILE *>(f); }

static bool environment(unsigned cmd, void *data) {
    if (cmd == RETRO_ENVIRONMENT_SET_PIXEL_FORMAT)
        return *static_cast<retro_pixel_format *>(data) == RETRO_PIXEL_FORMAT_XRGB8888;
    if (cmd != RETRO_ENVIRONMENT_GET_VFS_INTERFACE)
        return false;
    auto info = static_cast<retro_vfs_interface_info *>(data);
    if (info->required_interface_version != 1)
        return false;
    vfs.open = open_file;
    vfs.close = [](auto f) { ++closes; return std::fclose(file(f)); };
    vfs.size = [](auto f) -> int64_t {
        std::fseek(file(f), 0, SEEK_END);
        return std::ftell(file(f));
    };
    vfs.seek = [](auto f, int64_t offset, int origin) -> int64_t {
        assert(origin == RETRO_VFS_SEEK_POSITION_START);
        return std::fseek(file(f), offset, SEEK_SET);
    };
    vfs.read = [](auto f, void *out, uint64_t n) -> int64_t {
        ++reads;
        return std::fread(out, 1, std::min<uint64_t>(4096, n), file(f));
    };
    info->iface = &vfs;
    return true;
}

static void video(const void *pixels, unsigned w, unsigned h, size_t pitch) {
    assert(pixels && w == 360 && h == 270 && pitch == w * 4);
    auto p = static_cast<const uint32_t *>(pixels);
    assert(std::any_of(p, p + w * h, [p](uint32_t v) { return v != p[0]; }));
    ++videos;
}

static size_t audio(const int16_t *pcm, size_t frames) {
    assert(frames == 1600);
    assert(std::all_of(pcm, pcm + frames * 2, [](int16_t v) { return v == 0; }));
    ++batches;
    return frames;
}

int main(int argc, char **argv) {
    assert(argc == 3);
    auto core = ps5_core_dlopen(argv[1], 0);
    if (!core) {
        std::fprintf(stderr, "%s\n", ps5_core_dlerror());
        return 1;
    }
#define API(name) reinterpret_cast<decltype(&retro_##name)>(ps5_core_dlsym(core, "retro_" #name))
    assert(API(api_version)() == RETRO_API_VERSION);
    retro_system_info info{};
    API(get_system_info)(&info);
    assert(info.need_fullpath && !std::strcmp(info.valid_extensions, "gaisen"));
    API(set_environment)(environment);
    API(set_video_refresh)(video);
    API(set_audio_sample_batch)(audio);
    API(set_input_poll)([] {});
    API(set_input_state)([](unsigned, unsigned, unsigned, unsigned) -> int16_t { return 0; });
    API(init)();
    retro_game_info game{.path = argv[2]};
    for (unsigned i = 0; i < 2; ++i) {
        assert(API(load_game)(&game));
        auto ram = static_cast<uint8_t *>(API(get_memory_data)(RETRO_MEMORY_SAVE_RAM));
        assert(ram && API(get_memory_size)(RETRO_MEMORY_SAVE_RAM) > 32);
        API(run)();
        // Damaged progress must survive a reset so the player can recover it.
        ram[0] ^= 1;
        auto first = ram[0];
        API(reset)();
        API(run)();
        assert(ram == API(get_memory_data)(RETRO_MEMORY_SAVE_RAM) && ram[0] == first);
        API(unload_game)();
        assert(!API(get_memory_data)(RETRO_MEMORY_SAVE_RAM));
    }
    assert(opens == 2 && closes == 2 && reads > 4 && videos == 4 && batches == 4);
    API(deinit)();
    return ps5_core_dlclose(core);
}
