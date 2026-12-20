#include "host.h"
#include "draw_queue.h"
#include "movie.h"
#include "packet_api.h"

unsigned deviceAddress();
unsigned textureId(Texture *);

DrawQueue drawQueue;
PacketCursor *packetCursor;

DrawQueue::DrawQueue() {}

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

#include "debug_text.h"
#include "settings.h"

unsigned short glyphWidth = 12, glyphHeight = 12;
int initText() {
    glyphWidth = glyphHeight = 12;
    return request(HostTextReset);
}
int resetText() { return initText(); }
static int print(Service command, const void *text, int x, int y, int size, unsigned color = 0) {
    struct { int x, y, size; unsigned color; } style{x, y, size, color};
    return request(command, (unsigned)text, (unsigned)&style, gameLanguage == Japanese);
}
int drawColoredText(int x, int y, const char *text, int size, unsigned color) {
    return print(HostColoredText, text, x, y, size, color);
}
