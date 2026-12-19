#include "host.h"
#include "archive.h"
#include "legacy_files.h"
#include "texture_cache.h"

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
    return (Texture *)::request(HostFindTexture, (unsigned)name);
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
void TextureCache::releaseGroup(const char *path) {
    ::request(HostReleaseTextures, (unsigned)path);
}
int TextureCache::loadGroup(const char *path, int mode) {
    return ::request(HostLoadTextures, (unsigned)path, mode == -1);
}
