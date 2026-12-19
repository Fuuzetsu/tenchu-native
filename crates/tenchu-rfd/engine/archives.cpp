#include "host.h"
#include "archive.h"
#include "legacy_files.h"
#include "texture_cache.h"

extern "C" Texture *uploadTexture(const void *, unsigned, unsigned);

unsigned textureId(Texture *);

ArchiveIndex stageArchive;
ArchiveIndex::ArchiveIndex() {}
ArchiveIndex::~ArchiveIndex() {}
TextureIndex::TextureIndex() {}
TextureIndex::~TextureIndex() {}
MediaArchive::MediaArchive() {}
MediaArchive::~MediaArchive() {}

unsigned char *unpackEntry(const unsigned char *archive, const ArchiveEntry *entry) {
    return (unsigned char *)::request(HostUnpackEntry, (unsigned)archive, (unsigned)entry);
}

int ArchiveIndex::loadIndex(const char *path, BlockPool *) {
    return ::request(HostOpenArchive, (unsigned)path);
}

int ArchiveIndex::pollRead(const char *name, void **output) {
    return ::request(HostReadStagePart, (unsigned)name, (unsigned)output);
}

int MediaArchive::open(const char *path) {
    return ::request(HostOpenArchive, (unsigned)path);
}

void *MediaArchive::readEntry(const char *name, unsigned *size) {
    return (void *)::request(HostReadModel, (unsigned)name, (unsigned)size);
}

Texture *TextureCache::lookup(const char *name) {
    int index = find(name);
    return index < 0 ? nullptr : slots[index].texture;
}

void DrawQueue::setTexture(int slot, Texture *texture, unsigned width, unsigned height) {
    ::request(HostPacketRegister, slot, textureId(texture), width, height);
}

void DrawQueue::removeTexture(int slot) { setTexture(slot, nullptr, 256, 256); }

TextureCache::TextureCache() {}
TextureCache::~TextureCache() {}
void TextureCache::open(void *graphicsDevice, const char *path) {
    device = graphicsDevice;
    ::request(HostOpenArchive, (unsigned)path);
}
int TextureCache::find(const char *name) { return ::request(HostFindTexture, (unsigned)name); }

namespace {
struct Binding {
    unsigned slot, id;
    const void *data;
    unsigned size, width, height;
};
}

void TextureCache::releaseGroup(const char *path) {
    Binding removed[512];
    unsigned count = ::request(HostReleaseTextures, (unsigned)path, (unsigned)removed);
    for (unsigned i = 0; i < count; ++i) {
        auto &entry = removed[i];
        auto &texture = slots[entry.slot].texture;
        drawQueue.removeTexture(entry.id);
        releaseGraphicsResource(texture);
        texture = nullptr;
    }
}

int TextureCache::loadGroup(const char *path, int mode) {
    Binding loaded[512];
    do {
        unsigned step = ::request(HostLoadTextures, (unsigned)path, mode == -1, (unsigned)loaded);
        if (step == 1) return 1;
        for (unsigned i = 0; i < (step >> 1); ++i) {
            auto &entry = loaded[i];
            auto &texture = slots[entry.slot].texture;
            if (entry.data)
                texture = uploadTexture(entry.data, entry.size, entry.slot + 1);
            drawQueue.setTexture(entry.id, texture, entry.width, entry.height);
        }
    } while (mode == -1);
    return 0;
}
