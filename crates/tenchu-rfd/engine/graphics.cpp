#include "host.h"
#include "draw_queue.h"
#include "model_mesh.h"
#include "model_motion.h"
#include "model_render.h"
#include "render.h"
#include "screen.h"
#include "screen_capture.h"

// Pipeline keys are assigned directly in the Rust model passes.

namespace {
struct Resource {
    unsigned references, id, width, height, format, bytes;
};
struct Stream {
    const void *data;
    unsigned stride;
};

struct Device {
    unsigned render[168], stage[4][32];
    Matrix4 transforms[7];
    Vec4 constants[256];
    Viewport viewport;
    unsigned target, texture[4], shader, pixelShader;
    Stream streams[3];
    const unsigned short *indices;
    unsigned base;
};
Device device;

}

unsigned deviceAddress() { return (unsigned)&device; }
unsigned textureId(Texture *texture) { return texture ? ((Resource *)texture)->id : 0; }

extern "C" {
int CreateTexture(unsigned w, unsigned h, unsigned, unsigned, unsigned format, unsigned, Texture **out) {
    *out = (Texture *)request(HostCreateTexture, w, h, format);
    return 0;
}
Texture *uploadTexture(const void *src, unsigned bytes) {
    return (Texture *)request(HostTexture, (unsigned)src, bytes);
}
int D3DXCreateTextureFromFileInMemoryEx(void *, const void *src, unsigned bytes, unsigned,
                                       unsigned, unsigned, unsigned, int, int, unsigned,
                                       unsigned, unsigned, void *, void *, Texture **out) {
    *out = uploadTexture(src, bytes);
    return 0;
}
unsigned releaseGraphicsResource(void *resource) {
    return request(HostRelease, (unsigned)resource);
}
int Clear(unsigned, const void *, unsigned flags, unsigned color, float z, unsigned) {
    return request(HostClearTarget, device.target, flags, color, __builtin_bit_cast(unsigned, z));
}
}
