#!/usr/bin/env bash
set -euo pipefail
# Inputs are an o32 static library, the PS2SDK platform source and the output ELF.
lib=$(realpath "$1")
src=$(realpath "$2")
output=$(realpath -m "$3")
here=$(dirname "$(realpath "$0")")
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
cd "$temp"
ee=mips64r5900el-ps2-elf

# Avoid letting o32 compiler-builtins satisfy the SDK's n32 helper calls.
$ee-nm --defined-only "$lib" | awk '$3 ~ /^__[a-z]/ {print $3, "rust" $3}' | sort -u > symbols
cat "$here/bridge.S" > call.S
for name in $($ee-nm -u "$lib" | awk '$1=="U" && $2 !~ /^_/{print $2}' | sort -u); do
    wide=0
    case "$name" in
        ceil|cos|exp2|fmod|pow|round|sin|sqrt|trunc) wide=1 ;;
        ps2_*|memalign|free|malloc|realloc|memcmp|memset|memcpy|memmove|bcmp|strlen|ceilf|cosf|floorf|roundf|sinf|sqrtf|truncf) ;;
        *) echo "Review unhandled o32 import $name" >&2; exit 1 ;;
    esac
    echo "$name ee_$name" >>symbols
    echo "shim $name,$wide" >>call.S
done
$ee-objcopy --redefine-syms=symbols "$lib" rust.a
$ee-ar x rust.a
python3 "$here/port.py" ./*.o

# Reserve a private arena for Rust, outside the SDK heap. The SDK linker
# places the end of .bss below its own heap and the 1.5 MiB thread stack.
cat > modules.S <<'ASM'
.section .bss.rust_heap,"aw",@nobits
.balign 64
.globl __heap_start, __heap_end
__heap_start:
.space 19*1024*1024
__heap_end:
.section .rodata
ASM
for name in usbd usbhdfsd libsd audsrv; do
    cat >> modules.S <<ASM
.balign 64
.globl $name,${name}_end
$name:
.incbin "$PS2SDK/iop/irx/$name.irx"
${name}_end:
.balign 64
ASM
done
$ee-gcc -G0 -D_EE -O2 -Wall -Werror -ffunction-sections -fdata-sections \
    -I"$PS2SDK/ee/include" -I"$PS2SDK/common/include" -L"$PS2SDK/ee/lib" \
    -T"$PS2SDK/ee/startup/linkfile" -Wl,-zmax-page-size=128,--no-warn-mismatch,--gc-sections,--defsym=_stack_size=1572864 \
    "$src" call.S modules.S ./*.o -ldraw -lgraph -ldma -lpad -laudsrv -lpatches -lm -lc -o "$output"
$ee-size "$output"
