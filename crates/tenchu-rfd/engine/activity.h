#pragma once
#include "stage.h"

struct AreaActivity {
    AreaActivity();
    Vec4 player;
    int stage, active, flags, mask, loaded, present, suspended;
};
