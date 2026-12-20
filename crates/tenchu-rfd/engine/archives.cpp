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

int ArchiveIndex::loadIndex(const char *path, BlockPool *) {
    return ::request(HostOpenArchive, (unsigned)path);
}

void DrawQueue::setTexture(int slot, Texture *texture, unsigned width, unsigned height) {
    ::request(HostPacketRegister, slot, textureId(texture), width, height);
}

TextureCache textureCache;
TextureCache::TextureCache() {}
TextureCache::~TextureCache() {}
void TextureCache::open(void *graphicsDevice, const char *path) {
    device = graphicsDevice;
    ::request(HostOpenArchive, (unsigned)path);
}
