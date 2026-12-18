// Title artwork, music and model tasks still live in the original renderer.
#include "host.h"
#include "audio.h"
#include "character.h"
#include "input.h"
#include "inventory.h"
#include "item_selection.h"
#include "mission_selection.h"
#include "movie.h"
#include "save.h"
#include "screen.h"
#include "stage_props.h"
#include "title.h"
#include "enemy_data.h"

struct MenuKeys {
    unsigned codes;
    unsigned short directions, pressed, confirm, cancel;
};
static MenuKeys keys() {
    return {inputCodes, (unsigned short)menuButtons[0], (unsigned short)pressedButtons[0],
            (unsigned short)confirmButton, (unsigned short)cancelButton};
}

void nativeSelectMission(MissionSelection *current) {
    MenuKeys pad = keys();
    unsigned result = request(HostSelectMission, (unsigned)&pad, (unsigned)&current->mission,
                              (unsigned)&progress.missions[stageLayout], stageLayout);
    inputCodes = pad.codes;
    if (result & 256) {
        playChannelEffect(38, 1, 0x3fff, 0x3fff);
        closeMovie();
        openMovie(mapPreviewMovies[missionStage(stageLayout, current->mission)], 1);
        setMovieRate(gameFlags & Timing50Hz ? 25 : 30);
        movieFullScreen = 0;
    }
    if (unsigned char choice = result) {
        playChannelEffect(choice == 1 ? 39 : 52, 1, 0x3fff, 0x3fff);
        if (choice == 1) {
            currentStage = missionStage(stageLayout, current->mission);
            enemyLayout = current->layout;
        }
        current->result = choice;
        ++current->phase;
    }
}

struct Room {
    int funds;
    short remaining, time;
    signed char cursor, message;
    short padding;
    union {
        MenuKeys keys;
        void *saved;
    };
};
static_assert(sizeof(Room) == 24);

static unsigned room(ItemSelection *current, Service service) {
    Room state = {current->funds, current->remaining, current->messageTime, current->cursor,
                  current->message};
    if (service == HostOpenItems)
        state.saved = &progress.inventory[stageLayout];
    else
        state.keys = keys();
    unsigned effects = request(service, (unsigned)&loadouts[0], (unsigned)&inventoryStorage.players[0],
                               (unsigned)&state, stageLayout);
    current->funds = state.funds;
    current->remaining = state.remaining;
    current->messageTime = state.time;
    current->cursor = state.cursor;
    current->message = state.message;
    if (service == HostSelectItems) inputCodes = state.keys.codes;
    return effects;
}
void nativeOpenItems(ItemSelection *current) { room(current, HostOpenItems); }
void nativeSelectItems(ItemSelection *current) {
    unsigned effects = room(current, HostSelectItems);
    for (int i = effects & 255; i; --i) playChannelEffect(22, 1, 0x3fff, 0x3fff);
    if (unsigned char sound = effects >> 8) playChannelEffect(sound, 2, 0x3fff, 0x3fff);
    if (unsigned char sound = effects >> 16) playChannelEffect(sound, 2, 0x3fff, 0x3fff);
    if (unsigned char sound = effects >> 24) {
        playChannelEffect(sound, 3, 0x3fff, 0x3fff);
        current->update = leaveItemRoom;
    }
}
