#pragma once

struct Actor;
void exitEnemyAction(Actor *);
struct HealthList;
struct HealthFrame;

bool vibrationEnabled(int player);

struct NativeHealthQueue {
    HealthList *pending, *lists;
    HealthFrame *record, *playback;
    Actor **players, **actors;
    unsigned online, host;
    float *before, *after;
    unsigned short *status;
    NativeHealthQueue();
};

struct NativeGauge {
    unsigned values[15];
    NativeGauge();
};

struct DamageScene {
    NativeGauge gauge;
    Actor *players[2];
    float *before, *after;
    unsigned short *status;
    signed char *revive;
    struct ModelAttachment *cloth;
    int difficulty, alert;
    unsigned flags;
    DamageScene();
};

struct NativeItemFactory {
    unsigned values[12];
    NativeItemFactory();
};

enum Service {
#define SERVICE(name) Host##name,
#include "services.def"
#undef SERVICE
};

// The task list contains both table indices and Rust-owned tasks.
constexpr unsigned rustTask(Service service) { return 0x80000000u | unsigned(service); }

extern "C" unsigned request(Service, unsigned = 0, unsigned = 0, unsigned = 0, unsigned = 0);

[[noreturn]] inline void fail(const char *reason, unsigned detail = 0) {
    request(HostFailure, (unsigned)reason, detail);
    __builtin_trap();
}

extern "C" {
void *memcpy(void *dest, const void *src, unsigned bytes);
void *memset(void *dest, int value, unsigned bytes);
unsigned strlen(const char *text);
char *strcpy(char *dest, const char *src);
int _stricmp(const char *left, const char *right);
float sinf(float);
float cosf(float);
float atan2f(float, float);
float sqrtf(float);
int rand();
void srand(unsigned seed);
}
