#include "host.h"
#include "input.h"
#include "save.h"
#include "hit_action.h"
#include "screen.h"

unsigned remapButtons(unsigned buttons, int player) {
    return request(HostRemapButtons, buttons, (unsigned)gameSave.data.controls[playerPort[player]]);
}

void forceVibration(int player, short, short large, int frames) {
    if ((unsigned)player < 2) request(HostVibrate, player, large, frames, (unsigned)Pulse::Options);
}

bool vibrationEnabled(int player) {
    return (unsigned)player < 2 && (unsigned)playerPort[player] < 4 &&
        gameSave.data.vibration[playerPort[player]];
}

void vibrateAttacker(CollisionBody *source) {
    request(HostHitVibration, (unsigned)source, (unsigned)playerActors,
            vibrationEnabled(0), (gameFlags & SplitScreen) && vibrationEnabled(1));
}

void vibrate(Pulse source, int player, short, short large, int frames) {
    if (vibrationEnabled(player))
        request(HostVibrate, player, large, frames, (unsigned)source);
}

void stopVibration(int player) {
    if ((unsigned)player >= 2) return;
    request(HostStopVibration, player);
    leftMotor[player] = rightMotor[player] = 0;
}
