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

export function advance(ctx, callback, operation, a, b) {
    const game = ctx.game;
    ctx.callback = callback;
    try {
        return game.invoke(operation, a, b);
    } finally {
        ctx.callback = null;
    }
}
