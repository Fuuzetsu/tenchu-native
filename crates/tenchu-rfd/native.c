#include "game.h"
#include "wasm-rt-exceptions.h"
#include "wasm-rt-impl.h"
#include <math.h>
#include <stdlib.h>
#include <string.h>

typedef uint64_t (*request_fn)(void *, uint8_t *, uint32_t, uint32_t, uint32_t, uint32_t, uint32_t, uint32_t);

struct w2c_env {
    w2c_rfd game;
    request_fn request;
    void *context;
};

uint32_t w2c_env_request(struct w2c_env *env, uint32_t op, uint32_t a, uint32_t b, uint32_t c, uint32_t d) {
    wasm_rt_memory_t *memory = w2c_rfd_memory(&env->game);
    uint64_t result = env->request(env->context, memory->data, memory->size, op, a, b, c, d);
    // Unwind only C frames. The Rust callback is always finished before a trap.
    if (result > UINT32_MAX) wasm_rt_trap(WASM_RT_TRAP_UNREACHABLE);
    return (uint32_t)result;
}

#define MATH(name) float w2c_env_##name(struct w2c_env *env, float x) { return name(x); }
MATH(sinf)
MATH(cosf)
MATH(atanf)
MATH(acosf)
float w2c_env_atan2f(struct w2c_env *env, float y, float x) { return atan2f(y, x); }

struct w2c_env *rfd_new(request_fn request) {
    wasm_rt_init();
    struct w2c_env *env = calloc(1, sizeof(*env));
    if (!env) return NULL;
    env->request = request;
    wasm2c_rfd_instantiate(&env->game, env);
    return env;
}

void rfd_free(struct w2c_env *env) {
    wasm2c_rfd_free(&env->game);
    free(env);
}

const char *rfd_run(struct w2c_env *env, void *context, const uint32_t *pads,
                    uint32_t edit, void *state, uint32_t size) {
    env->context = context;
    wasm_rt_trap_t trap = wasm_rt_impl_try();
    if (trap) {
        env->context = NULL;
        return wasm_rt_strerror(trap);
    }
    if (edit) {
        w2c_rfd_edit(&env->game);
    } else if (pads) {
        for (int i = 0; i < 4; ++i)
            w2c_rfd_pad(&env->game, i, pads[3*i], pads[3*i+1], pads[3*i+2]);
        w2c_rfd_tick(&env->game);
    } else {
        w2c_rfd_boot(&env->game);
    }
    uint32_t offset = w2c_rfd_inspect(&env->game);
    wasm_rt_memory_t *memory = w2c_rfd_memory(&env->game);
    if ((uint64_t)offset + size > memory->size) wasm_rt_trap(WASM_RT_TRAP_OOB);
    memcpy(state, memory->data + offset, size);
    env->context = NULL;
    return NULL;
}

uint8_t *rfd_memory(struct w2c_env *env, uint32_t *size) {
    wasm_rt_memory_t *memory = w2c_rfd_memory(&env->game);
    *size = memory->size;
    return memory->data;
}
