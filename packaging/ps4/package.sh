#!/usr/bin/env bash
set -euo pipefail
SDK="${OO_PS4_TOOLCHAIN:?}"

id=TNCH00004
content=IV0000-${id}_00-TENCHUNATIVE0000
mkdir -p "$id/sce_sys"
cp "$ICON" "$id/sce_sys/icon0.png"
cd "$id"

clang_args=(--target=x86_64-pc-freebsd12-elf -O2 -fPIC -funwind-tables -isysroot "$SDK" -isystem "$SDK/include")
"$CLANG" "${clang_args[@]}" -Wall -Werror -c ../crates/tenchu-ps4/orbis.c -o orbis.o
# The Rust allocator uses a fixed region in the zero-filled load segment.
sed '/\*(\.bss \.bss\.\*)/a\        . = ALIGN(16); __heap_start = .; . += 128M; __heap_end = .;' "$SDK/link.x" >link.x
"$LLD" -m elf_x86_64 -pie -T link.x --eh-frame-hdr --gc-sections -L"$SDK/lib" \
    "$SDK/lib/crt1.o" orbis.o "$ARCHIVE" -lc -lkernel -lSceUserService -lScePad \
    -lSceVideoOut -lSceAudioOut -o tenchu.elf
"$SDK/bin/linux/create-fself" -in=tenchu.elf -out=tenchu.oelf --eboot eboot.bin --paid 0x3800000000000011

sfo=sce_sys/param.sfo
pkgtool sfo_new "$sfo"
entry() { pkgtool sfo_setentry "$sfo" "$1" --type "$2" --maxsize "$3" --value "$4"; }
IFS=. read -r major minor _ <<<"$VERSION"
printf -v app_version '%02d.%02d' "$major" "$minor"
entry APP_TYPE Integer 4 1
entry APP_VER Utf8 8 "$app_version"
entry ATTRIBUTE Integer 4 0
entry CATEGORY Utf8 4 gd
entry CONTENT_ID Utf8 48 "$content"
entry DOWNLOAD_DATA_SIZE Integer 4 0
entry SYSTEM_VER Integer 4 0
entry TITLE Utf8 128 "Tenchu Native"
entry TITLE_ID Utf8 12 "$id"
entry VERSION Utf8 8 "$app_version"

"$SDK/bin/linux/create-gp4" -out pkg.gp4 --content-id="$content" --files "eboot.bin sce_sys/param.sfo sce_sys/icon0.png"
sed -i 's|<volume_ts>.*</volume_ts>|<volume_ts>2020-01-01 00:00:00</volume_ts>|' pkg.gp4
pkgtool pkg_build pkg.gp4 .
pkgtool pkg_extract "$content.pkg" check
cmp eboot.bin check/uroot/eboot.bin
mkdir -p "../tenchu/$id"
mv "$content.pkg" ../tenchu/tenchu.pkg
mv eboot.bin sce_sys "../tenchu/$id/"
