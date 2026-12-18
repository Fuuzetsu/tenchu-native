#include "host.h"
#include "draw_queue.h"
#include "effect_queue.h"
#include "screen_capture.h"

unsigned deviceAddress();
unsigned textureId(Texture *);

void drawEffects(int view) {
    if (readyEffects[view] <= 0) return;
    struct {
        unsigned device;
        EffectWord *words;
        unsigned *offsets;
        int count;
        Texture **textures;
        unsigned capture;
        const ApiMatrix *projection, *ortho;
    } pass{deviceAddress(), EFFECT_WORDS(view), EFFECT_OFFSETS(view), readyEffects[view],
           drawQueue.textures, textureId(captureTexture),
           view ? &secondProjection : &firstProjection, view ? &secondOrtho : &firstOrtho};
    request(HostDrawEffects, (unsigned)&pass);
}
