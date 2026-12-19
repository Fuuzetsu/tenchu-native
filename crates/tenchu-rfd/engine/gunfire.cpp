#include "host.h"
#include "effects.h"
#include "gun_effect.h"
#include "stage.h"
#include "screen.h"

extern int effectViewIndex;

static const TaskCallback muzzle[] = {
    updateGunFlash, drawGunFlash, updateGunSmoke, drawGunSmoke,
    updateGunFireTrail, drawGunFireTrail, updateGunSmokeTrail, drawGunSmokeTrail,
    updateGunSparks, drawGunSparks,
};

void createGunFire(ModelLighting *model, Vec4 *direction) {
    request(HostGunFire, (unsigned)model, (unsigned)direction, (unsigned)muzzle, displayFlags);
}

void endGunTrails() { request(HostEndGunTrails); }

Task *createNakSpark(ModelLighting *model) {
    return (Task *)request(HostNakSpark, (unsigned)model, (unsigned)updateNakSpark);
}

void updateNakSpark(void *data) {
    request(HostStepNakSpark, (unsigned)data, (unsigned)muzzle, (gameFlags & Timing50Hz ? 1 : 0) | (stageSignals & EndStage ? 2 : 0), displayFlags);
}

void createJointMcGunEffect(ModelLighting *model, int joint, const Vec4 *vector, int option) {
    Vec4 shot[2];
    request(HostJointMcGun, (unsigned)model, joint, (unsigned)vector, (unsigned)shot);
    createMcGunEffect(&shot[0], &shot[1], option);
}

static void gunParticle(void *data, unsigned kind, bool update) {
    EffectFrame frame;
    if (request(HostGunParticle, (unsigned)data, kind, (unsigned)&frame,
                update ? 1 | (stageSignals & EndStage ? 2 : 0) : 0))
        effectViewIndex = frame.split;
}

void updateGunFlash(void *data) { gunParticle(data, 0, true); }
void drawGunFlash(void *data) { gunParticle(data, 0, false); }
void updateGunSmoke(void *data) { gunParticle(data, 1, true); }
void drawGunSmoke(void *data) { gunParticle(data, 1, false); }
void updateGunFireTrail(void *data) { gunParticle(data, 2, true); }
void drawGunFireTrail(void *data) { gunParticle(data, 2, false); }
void updateGunSmokeTrail(void *data) { gunParticle(data, 3, true); }
void drawGunSmokeTrail(void *data) { gunParticle(data, 3, false); }
void updateGunSparks(void *data) { gunParticle(data, 4, true); }
void drawGunSparks(void *data) { gunParticle(data, 4, false); }

void createGunHit(Vec4 *point) { createGunHit(point, false); }
void createGunHit(Vec4 *point, bool body) {
    static const TaskCallback callbacks[] = {
        updateGunHitSmoke, drawGunHitSmoke, updateGunHitSparks, drawGunHitSparks,
        updateGunHitFlash, drawGunHitFlash,
    };
    request(HostGunHit, (unsigned)point, (unsigned)callbacks, body);
}

static void hitParticle(void *data, unsigned kind, bool update) {
    EffectFrame frame;
    if (request(HostGunHitParticle, (unsigned)data, kind, (unsigned)&frame,
                update ? 1 | (stageSignals & EndStage ? 2 : 0) : 0))
        effectViewIndex = frame.split;
}
void updateGunHitSmoke(void *data) { hitParticle(data, 0, true); }
void drawGunHitSmoke(void *data) { hitParticle(data, 0, false); }
void updateGunHitSparks(void *data) { hitParticle(data, 1, true); }
void drawGunHitSparks(void *data) { hitParticle(data, 1, false); }
void updateGunHitFlash(void *data) { hitParticle(data, 2, true); }
void drawGunHitFlash(void *data) { hitParticle(data, 2, false); }
