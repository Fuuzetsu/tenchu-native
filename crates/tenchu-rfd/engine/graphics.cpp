#include "host.h"
#include "draw_queue.h"
#include "model_mesh.h"
#include "model_motion.h"
#include "model_render.h"
#include "render.h"
#include "screen.h"
#include "screen_capture.h"

// In the portable renderer each vertex program has a stable pipeline key.
// Fixed-function formats are Xbox FVF numbers (all below 0x1000).
int Model::initShaders() {
    distantShader = 0x1000;
    actorShader = 0x1001;
    shadowShader = 0x1002;
    keyBlendShader = 0x1003;
    poseShader = 0x1004;
    camouflageShader = 0x1005;
    legacyShader = 0x1006;
    highlightShader = 0x1007;
    vertexColorShader = 0x1008;
    return 1;
}

namespace {
struct Resource {
    unsigned references, id, width, height, format, bytes;
};
Resource *allocate(unsigned bytes) {
    if (bytes > 64 * 1024 * 1024) fail("Oversized graphics resource", bytes);
    auto *r = (Resource *)new unsigned char[sizeof(Resource) + bytes];
    *r = {1, 0, 0, 0, 0, bytes};
    return r;
}
Resource back = {1, 0, 640, 480, LinearARGB, 0};
Resource depth = {1, 0, 640, 480, 0, 0};
unsigned serial;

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

// DrawQueue::flush submits each command's inline vertex array directly.
// Keep its original texture slot, independent of texture allocation order.
const DrawCommand *queued(const void *data) {
    unsigned offset = (unsigned)data - (unsigned)drawQueue.commands;
    if (offset >= sizeof(drawQueue.commands) || offset % sizeof(DrawCommand)) return nullptr;
    return &drawQueue.commands[offset / sizeof(DrawCommand)];
}

bool letterbox(const DrawCommand &command) {
    if (command.type != SolidQuad || command.texture != -1) return false;
    const auto *v = command.solid;
    if (!((v[0].y == 0 && v[2].y == 64) || (v[0].y == 384 && v[2].y == 480)))
        return false;
    for (unsigned i = 0; i < 4; ++i) {
        if (v[i].x != ((i & 1) ? 640 : 0) || v[i].y != v[i & 2].y ||
            v[i].z != 0xfffffc / 150994944.0f || v[i].color != 0xff000000)
            return false;
    }
    return true;
}

int record(unsigned type, unsigned count, const unsigned short *indices, unsigned base,
           const Stream *streams) {
    if (count && (device.render[ColorWriteEnable] || device.render[StencilEnable])) {
        const auto *command = queued(streams[0].data);
        struct Draw {
            unsigned type, count;
            const unsigned short *indices;
            unsigned base;
            Stream streams[3];
            int slot;
            unsigned bar;
        } draw = {type, count, indices, base, {streams[0], streams[1], streams[2]},
                  command ? command->texture : -2, command && letterbox(*command)};
        request(HostDraw, (unsigned)&device, (unsigned)&draw);
    }
    return 0;
}
int lock(void *buffer, unsigned start, unsigned size, void **out) {
    Resource *r = (Resource *)buffer;
    if (!r || start > r->bytes || size > r->bytes - start) fail("Invalid graphics buffer lock", start);
    *out = (unsigned char *)(r + 1) + start;
    return 0;
}
}

unsigned deviceAddress() { return (unsigned)&device; }
unsigned textureId(Texture *texture) { return texture ? ((Resource *)texture)->id : 0; }

static_assert(__builtin_offsetof(Model, paletteCount) == 0x32a);
static_assert(__builtin_offsetof(Model, palette) == 0x330);
void Model::uploadPalette() {
    request(HostPalette, (unsigned)this, deviceAddress(), (unsigned)&modelViewTransform);
}

void initializeDevice() {
    device.viewport = {0, 0, 640, 480, 0, 1};
    device.render[DepthWriteEnable] = 1;
    device.render[DepthFunction] = CompareLessEqual;
    device.render[ColorWriteEnable] = WriteAllColors;
    device.render[BlendOperation] = Add;
    device.render[CullMode] = CullCounterClockwise;
    for (auto &s : device.stage) {
        s[AddressU] = s[AddressV] = Wrap;
        s[ColorOp] = s[AlphaOp] = DisableStage;
    }
    device.stage[0][AlphaOp] = SelectArg1;
    device.stage[0][AlphaArg1] = UseTexture;
    for (auto &m : device.transforms)
        for (int i = 0; i < 4; ++i) m.elements[i][i] = 1;
}

unsigned GraphicsBuffer::Release() { return releaseGraphicsResource(this); }

extern "C" {
int SetRenderState(RenderState state, unsigned value) {
    if ((unsigned)state >= 168) fail("Invalid render state", state);
    device.render[state] = value;
    return 0;
}
int GetRenderState(RenderState state, unsigned *value) {
    if ((unsigned)state >= 168) fail("Invalid render state", state);
    *value = device.render[state];
    return 0;
}
int SetStageState(unsigned slot, StageState state, unsigned value) {
    if (slot >= 4 || (unsigned)state >= 32) fail("Invalid texture state", state);
    device.stage[slot][state] = value;
    return 0;
}
int GetStageState(unsigned slot, StageState state, unsigned *value) {
    if (slot >= 4 || (unsigned)state >= 32) fail("Invalid texture state", state);
    *value = device.stage[slot][state];
    return 0;
}
int SetTransform(TransformSlot slot, const Matrix4 *matrix) {
    if ((unsigned)slot >= 7) fail("Invalid transform slot", slot);
    device.transforms[slot] = *matrix;
    return 0;
}
int GetTransform(TransformSlot slot, Matrix4 *matrix) {
    if ((unsigned)slot >= 7) fail("Invalid transform slot", slot);
    *matrix = device.transforms[slot];
    return 0;
}
int SetViewport(const Viewport *view) { device.viewport = *view; return 0; }
int SetPixelShader(unsigned shader) { device.pixelShader = shader; return 0; }
int SetVertexShader(unsigned shader) { device.shader = shader; return 0; }
int SetVertexShaderConstant(int first, const void *src, unsigned count) {
    if ((unsigned)first > 256 || count > 256u - first) fail("Invalid shader constant", first);
    memcpy(&device.constants[first], src, count * sizeof(Vec4));
    return 0;
}
int SetTexture(unsigned slot, Texture *texture) {
    if (slot >= 4) fail("Invalid texture slot", slot);
    device.texture[slot] = textureId(texture);
    return 0;
}
int CreateVertexBuffer(unsigned bytes, unsigned, unsigned, int, GraphicsBuffer **out) {
    *out = (GraphicsBuffer *)allocate(bytes);
    return 0;
}
int CreateIndexBuffer(unsigned bytes, unsigned, unsigned, int, void **out) {
    *out = allocate(bytes);
    return 0;
}
int LockVertexBuffer(GraphicsBuffer *buffer, unsigned start, unsigned size, void **out, unsigned) {
    return lock(buffer, start, size, out);
}
int LockIndexBuffer(void *buffer, unsigned start, unsigned size, void **out, unsigned) {
    return lock(buffer, start, size, out);
}
int UnlockBuffer(void *) { return 0; }
int SetStreamSource(unsigned stream, void *buffer, unsigned stride) {
    if (stream >= 3) fail("Invalid vertex stream", stream);
    device.streams[stream] = {buffer ? (Resource *)buffer + 1 : nullptr, stride};
    return 0;
}
int SetIndices(void *buffer, unsigned base) {
    device.indices = buffer ? (const unsigned short *)((Resource *)buffer + 1) : nullptr;
    device.base = base;
    return 0;
}
int DrawPrimitiveUP(unsigned type, unsigned count, const void *data, unsigned stride) {
    Stream streams[3] = {{data,stride}};
    return record(type, count, nullptr, 0, streams);
}
int DrawIndexedPrimitiveUP(unsigned type, unsigned, unsigned, unsigned count, const void *indices,
                           unsigned format, const void *vertices, unsigned stride) {
    if (format != Index16) fail("Unknown index type", format);
    Stream streams[3] = {{vertices,stride}};
    return record(type, count, (const unsigned short *)indices, 0, streams);
}
int DrawIndexedPrimitive(unsigned type, unsigned, unsigned, unsigned start, unsigned count) {
    return record(type, count, device.indices + start, device.base, device.streams);
}
int CreateTexture(unsigned w, unsigned h, unsigned, unsigned, unsigned format, unsigned, Texture **out) {
    auto *r = allocate(0);
    *r = {1, ++serial, w, h, format, 0};
    request(HostTexture, (unsigned)r);
    *out = (Texture *)r;
    return 0;
}
Texture *uploadTexture(const void *src, unsigned bytes, unsigned cacheIndex) {
    auto *r = allocate(0);
    r->id = ++serial;
    request(HostTexture, (unsigned)r, (unsigned)src, bytes, cacheIndex);
    return (Texture *)r;
}
int D3DXCreateTextureFromFileInMemoryEx(void *, const void *src, unsigned bytes, unsigned,
                                       unsigned, unsigned, unsigned, int, int, unsigned,
                                       unsigned, unsigned, void *, void *, Texture **out) {
    *out = uploadTexture(src, bytes, 0);
    return 0;
}
unsigned releaseGraphicsResource(void *resource) {
    if (!resource) return 0;
    auto *r = (Resource *)resource;
    if (--r->references) return r->references;
    if (r->id) request(HostRelease, r->id);
    delete[] (unsigned char *)r;
    return 0;
}
int GetLevelDesc(Texture *texture, unsigned, SurfaceDescription *desc) {
    auto *r = (Resource *)texture;
    if (!r) return -1;
    *desc = {r->format, 0, 0, r->bytes, 0, r->width, r->height};
    return 0;
}
int GetSurfaceLevel(Texture *texture, unsigned, Surface **out) {
    if (!texture) return -1;
    ++((Resource *)texture)->references;
    *out = (Surface *)texture;
    return 0;
}
int GetDepthStencilSurface(Surface **out) { return GetSurfaceLevel((Texture *)&depth, 0, out); }
int GetBackBuffer(unsigned, unsigned, Surface **out) { return GetSurfaceLevel((Texture *)&back, 0, out); }
int CopyRects(Surface *src, const void *, unsigned, Surface *dest, const void *) {
    return request(HostCopyTarget, ((Resource *)src)->id, ((Resource *)dest)->id);
}
int SetRenderTarget(Surface *target, Surface *) {
    device.target = target ? ((Resource *)target)->id : 0;
    return 0;
}
int Clear(unsigned, const void *, unsigned flags, unsigned color, float z, unsigned) {
    return request(HostClearTarget, device.target, flags, color, __builtin_bit_cast(unsigned, z));
}
void SetGammaRamp(unsigned, const GammaRamp *ramp) { request(HostGamma, (unsigned)ramp); }

// The host does not block on a visibility readback. Draw conservatively.
int BeginVisibilityTest() { return 0; }
int EndVisibilityTest(unsigned) { return 0; }
int GetVisibilityTestResult(unsigned, unsigned *samples, void *) { *samples = 1; return 0; }
int Present(void *, void *, void *, void *) { return 0; }
int SetBufferScale(float width, float height) {
    if (captureTexture)
        request(HostBufferScale, ((Resource *)captureTexture)->id,
                __builtin_bit_cast(unsigned, width), __builtin_bit_cast(unsigned, height));
    return 0;
}
void SetFlickerFilter(unsigned) {}
void SetSoftDisplayFilter(int) {}
void configureD3dx(unsigned) {}
void initMaterial(void *, float, float, float, float) {}
void initDeviceLight(void *, unsigned, float, float, float) {}
int SetMaterial(const void *) { return 0; }
int SetLight(unsigned, const void *) { return 0; }
int LightEnable(unsigned, int) { return 0; }
void GlobalMemoryStatus(void *) {}
}
