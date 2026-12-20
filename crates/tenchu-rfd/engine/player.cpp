#include "host.h"
#include "audio.h"
#include "game_state.h"
#include "save.h"
#include "screen.h"

int initMusic() { request(HostInitSongs); return 0; }
unsigned short volumeSetting(signed char percent) { return request(HostVolumeSetting, percent); }
