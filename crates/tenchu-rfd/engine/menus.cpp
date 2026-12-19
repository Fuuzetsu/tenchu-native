// Bridge the shared movie targets, mission globals and item room.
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

#include "game_state.h"
#include "mission_preview.h"
#include "settings.h"
#include "stage_resources.h"

MissionSelection *openMissionSelection(unsigned *choice) {
    return (MissionSelection *)request(HostStartMissionMap, (unsigned)updateMissionSelection,
                                       (unsigned)choice, sizeof(MissionSelection));
}
void updateMissionSelection(void *task) {
    struct {
        MenuKeys pad;
        unsigned *flags;
        void *records;
        unsigned hero, mode;
        short *stage, *layout;
        MovieRect *rectangle;
    } input{keys(), &gameFlags, progress.missions[stageLayout], stageLayout, gameMode,
            &currentStage, &enemyLayout, &movieRect};
    unsigned movie = request(HostSelectMission, (unsigned)task, (unsigned)&input);
    inputCodes = input.pad.codes;
    if (movie & 1) closeMovie();
    if (movie & 2) {
        openMovie(mapPreviewMovies[movie >> 8], 1);
        setMovieRate(gameFlags & Timing50Hz ? 25 : 30);
        movieFullScreen = 0;
    }
    if (movie & 4) advanceMovie();
}

MissionPreview *openMissionPreview(unsigned *choice, int) {
    return (MissionPreview *)request(HostStartPreview, (unsigned)runMissionPreview,
                                     (unsigned)choice, sizeof(MissionPreview));
}
void runMissionPreview(void *task) {
    struct {
        unsigned *flags, mode, stage, hero, number, text, voice, japanese, pressed;
    } input{&gameFlags, gameMode, (unsigned)currentStage, stageLayout, (unsigned)missionNumber,
            textLanguage, voiceLanguage, releaseLanguage == Japanese, pressedButtons[0]};
    request(HostStepPreview, (unsigned)task, (unsigned)&input);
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
