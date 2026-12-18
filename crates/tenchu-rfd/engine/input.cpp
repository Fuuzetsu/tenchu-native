// Publish Rust input frames for the remaining Xbox tasks. The pause menu
// can clear the stick history and inject Start before code recognition.
#include "host.h"
#include "input.h"
#include "save.h"
#include "hit_action.h"
#include "screen.h"

struct InputFrame {
    unsigned held, pressed, released, recent, repeat;
    unsigned directions, directionPressed, directionRecent, menu;
    StickAxes axes;
    float heading;
    short speed, rightMoved;
};
static_assert(sizeof(InputFrame) == 48);

int initInput() {
    confirmButton = ButtonA;
    cancelButton = ButtonB;
    repeatInterval[0] = repeatInterval[1] = 15;
    return 1;
}

int pollInput(int player) {
    bool present = padState(player, 0) != 0;
    InputFrame frame;
    int result = request(HostPollPad, player, present ? playerPort[player] : -1,
                         (unsigned)&frame, (unsigned)stickHistory[player]);
    if (result & 1) gameFlags |= 1u << player;
    if (!present) gameFlags &= ~(1u << player);
    if (result & 2) {
        unsigned char power[2] = {0, (unsigned char)(result >> 8)};
        setPadMotors(player, 0, power);
    }
    heldButtons[player] = frame.held;
    pressedButtons[player] = frame.pressed;
    releasedButtons[player] = frame.released;
    recentButtons[player] = frame.recent;
    repeatButtons[player] = frame.repeat;
    stickButtons[player] = frame.directions;
    stickPressed[player] = frame.directionPressed;
    recentStickButtons[player] = frame.directionRecent;
    sticks[player] = frame.axes;
    stickHeading[player] = frame.heading;
    stickSpeed[player] = frame.speed;
    rightStickMoved[player] = frame.rightMoved;
    menuButtons[player] = frame.menu;
    return present;
}

unsigned remapButtons(unsigned buttons, int player) {
    return request(HostRemapButtons, buttons, (unsigned)gameSave.data.controls[playerPort[player]]);
}

unsigned repeatKeys(int player) { return menuButtons[player]; }

void updateSharedInput() {
    InputFrame frame;
    request(HostPollShared, (unsigned)&frame);
    sharedButtons = frame.held;
    sharedPressed = frame.pressed;
    sharedStickButtons = frame.directions;
    sharedStickPressed = frame.directionPressed;
    sharedMenuButtons = frame.menu;
}

unsigned checkInputCodes() {
    unsigned keys[] = {heldButtons[0], pressedButtons[0], heldButtons[1],
                       pressedButtons[1], sharedButtons, sharedPressed};
    return request(HostInputCodes, gameMode, gameFlags, (unsigned)keys);
}

void forceVibration(int player, short, short large, int frames) {
    if ((unsigned)player < 2) request(HostVibrate, player, large, frames, (unsigned)Pulse::Options);
}

static bool vibrationEnabled(int player) {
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
