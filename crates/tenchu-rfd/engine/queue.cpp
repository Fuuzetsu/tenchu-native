#include "host.h"
#include "draw_queue.h"
#include "movie.h"
#include "packet_api.h"

unsigned deviceAddress();
unsigned textureId(Texture *);

DrawQueue drawQueue;
PacketCursor *packetCursor;

DrawQueue::DrawQueue() {}
void DrawQueue::bindBase(int slot) { request(HostPacketBind, slot, deviceAddress(), 0); }
void DrawQueue::bindDetail(int slot) { request(HostPacketBind, slot, deviceAddress(), 1); }
void DrawQueue::selectTexture(int slot) { request(HostPacketSelect, slot); }
void DrawQueue::clearTexture() { request(HostPacketClear); }
void DrawQueue::setBlend(unsigned alpha) { request(HostPacketBlend, alpha); }
void DrawQueue::resetBlend() { setBlend(PacketTranslucent); }
void DrawQueue::beginFan() { request(HostPacketBeginFan); }
void DrawQueue::screenQuad(const ScreenPoint *p) { request(HostPacketScreen, (unsigned)p); }
void DrawQueue::screenSprite(const TexturedPoint *p) { request(HostPacketScreenSprite, (unsigned)p); }
void DrawQueue::unusedState(unsigned) {}
void DrawQueue::unusedPair(unsigned, unsigned) {}

#define PACKET_ENTRY(method, function, type, service) \
    void DrawQueue::method(const type *p) { request(service, (unsigned)p); } \
    PacketCursor *function(PacketCursor *cursor, const type *p) { drawQueue.method(p); return cursor; }
PACKET_ENTRY(texturedQuad, submitTexturedQuad, TexturedPacket, HostPacketTextured)
PACKET_ENTRY(shadedQuad, submitShadedQuad, TexturedPacket, HostPacketShaded)
PACKET_ENTRY(solidQuad, submitSolidQuad, SolidPacket, HostPacketSolid)
PACKET_ENTRY(sprite, submitSprite, SpritePacket, HostPacketSprite)
PACKET_ENTRY(rectangle, submitRectangle, RectPacket, HostPacketRect)
PACKET_ENTRY(fanPoint, submitFanPoint, FanPoint, HostPacketFan)
#undef PACKET_ENTRY

PacketCursor *beginPacketFan(PacketCursor *p, const FanPoint *) { drawQueue.beginFan(); return p; }
PacketCursor *setPacketBlend(PacketCursor *p, unsigned alpha) { drawQueue.setBlend(alpha); return p; }
PacketCursor *resetPacketBlend(PacketCursor *p) { drawQueue.resetBlend(); return p; }
PacketCursor *setPacketTexture(PacketCursor *p, int slot) { drawQueue.selectTexture(slot); return p; }
PacketCursor *clearPacketTexture(PacketCursor *p) { drawQueue.clearTexture(); return p; }
PacketCursor *packetState(PacketCursor *p, unsigned) { return p; }
PacketCursor *packetStatePair(PacketCursor *p, unsigned, unsigned) { return p; }
PacketCursor *passPacket(PacketCursor *p, unsigned) { return p; }
PacketCursor *passPacket(PacketCursor *p) { return p; }
PacketCursor *passPacketAlpha(PacketCursor *p, short) { return p; }

void queueMovie() {
    request(HostPacketMovie, movieFrameIndex, movieFullScreen);
}

void DrawQueue::flush() {
    struct {
        MovieRect bounds;
        unsigned width, height, texture;
    } picture{movieRect, movieInfo.width, movieInfo.height, textureId(movieTextures[movieTarget])};
    request(HostPacketFlush, deviceAddress(), (unsigned)&picture);
}

static_assert(sizeof(TexturedPacket) == 160 && __builtin_offsetof(TexturedPacket, uv) == 128);
static_assert(sizeof(SpritePacket) == 64 && sizeof(RectPacket) == 48);
static_assert(sizeof(SolidPacket) == 76 && sizeof(FanPoint) == 32);
static_assert(sizeof(ScreenPoint) == 16 && sizeof(TexturedPoint) == 24);
