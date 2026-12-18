export async function instantiate(bytes) {
    const ctx = {};
    const env = {
        request: (...args) => ctx.callback(...args),
        sinf: Math.sin, cosf: Math.cos, atanf: Math.atan, acosf: Math.acos,
        atan2f: Math.atan2, exp2f: x => 2 ** x, log10f: Math.log10,
    };
    const { instance } = await WebAssembly.instantiate(bytes, { env });
    ctx.game = instance.exports;
    return ctx;
}

export function memory(ctx) {
    return new Uint8Array(ctx.game.memory.buffer);
}

export function advance(ctx, callback, pads, edit) {
    const game = ctx.game;
    ctx.callback = callback;
    try {
        if (edit) {
            game.edit();
        } else if (pads.length) {
            for (let i = 0; i < 4; i++)
                game.pad(i, pads[3*i], pads[3*i+1], pads[3*i+2]);
            game.tick();
        } else {
            game.boot();
        }
        return game.inspect();
    } finally {
        ctx.callback = null;
    }
}
