export async function instantiate(bytes) {
    const ctx = {};
    const env = {
        request: (...args) => ctx.callback(...args),
        sinf: Math.sin, cosf: Math.cos, atanf: Math.atan, acosf: Math.acos,
        atan2f: Math.atan2,
    };
    const { instance } = await WebAssembly.instantiate(bytes, { env });
    ctx.game = instance.exports;
    return ctx;
}

export function memory(ctx) {
    return new Uint8Array(ctx.game.memory.buffer);
}

export function advance(ctx, callback, operation) {
    const game = ctx.game;
    ctx.callback = callback;
    try {
        switch (operation) {
            case 0: game.boot(); break;
            case 1: game.tick(); break;
            case 2: game.edit(); break;
        }
    } finally {
        ctx.callback = null;
    }
}
