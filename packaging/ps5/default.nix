{
  pkgs,
  src,
  version,
  revision,
  nixpkgsRevision,
  notices,
}:
let
  target = "x86_64-sony-ps5";
  rust = import ../console-rust.nix {
    inherit pkgs src target;
    spec = ./. + "/${target}.json";
    crate = "tenchu-ps5";
  };
  archive =
    pkgs.runCommandCC "tenchu-ps5-engine-${version}"
      {
        env = rust.env;
        nativeBuildInputs = with pkgs; [
          cargo
          rustc
          clippy
        ];
      }
      ''
        ${rust.build}
        cp target/${target}/release/libtenchu_ps5.a "$out"
      '';
  # PS5 RetroArch v4.7.0-beta-4 and the libretro header it builds against.
  frontend =
    file: sha256:
    pkgs.fetchurl {
      url = "https://raw.githubusercontent.com/mihawk-99/PS5_RetroArch/01abc2b5e5606a8e3b12e032f10427b32547d426/${file}";
      inherit sha256;
    };
  script = frontend "tooling/native/ps5-core.ld" "5ffe0f0e99e23de5245afb46fa6dfda6dd860b53d942a5fe2f06eaf9e520df42";
  loader = frontend "src/core_loader_ps5.cpp" "4596e38678101e367a2cda79deabc1563a11d518489d50ce819a52730a5758fc";
  checker = frontend "tools/check-core.py" "1f21a1da33ed2df6387a9dde7e6ae3093d4b01295632238958dce5a07b32924c";
  header = pkgs.fetchurl {
    url = "https://raw.githubusercontent.com/libretro/RetroArch/69a4f0ea1e8aaf442ae4858f2e7f2b31a1776576/libretro-common/include/libretro.h";
    sha256 = "bd3398d29c3763d18617087020ff56b5450a48a63123403a4b674f8e79947acb";
  };
  # Only import declarations are used to link. No runtime or system modules.
  stub =
    name: sha256:
    pkgs.fetchurl {
      url = "https://raw.githubusercontent.com/ps5-payload-dev/sdk/dfcd88c5b30c6afd60a8ee771e46fef23e6a6aa0/sce_stubs/${name}.c";
      inherit sha256;
    };
  kernel = stub "libkernel_web" "7251d1bab1967fd9ae2a75327272e39fb393f87e445b9e75f5e1efba7f022a5a";
  libc = stub "libSceLibcInternal" "cf805febc6475dd4862e41796525ace27377ef1f05de3116dbdd8c4a892265e9";
  info = pkgs.writeText "build-info.json" (
    builtins.toJSON {
      inherit version revision nixpkgsRevision;
      target = "tenchu-ps5";
    }
  );
in
pkgs.runCommandCC "tenchu-ps5-${version}"
  {
    nativeBuildInputs = with pkgs; [
      zip
      python3
      llvmPackages.llvm
    ];
  }
  ''
    cp -R ${src}/. .
    mkdir -p cores info tenchu/licenses/{hd-font,japanese-font} "$out"
    cp ${header} libretro.h
    cp ${kernel} libkernel_web.c
    cp ${libc} libSceLibcInternal.c
    cc=${pkgs.llvmPackages.clang-unwrapped}/bin/clang
    args=(-target x86_64-sie-ps5 -ffreestanding -fPIC -fno-stack-protector -O2 -I.)
    for lib in libkernel_web libSceLibcInternal; do
      "$cc" "''${args[@]}" -c "$lib.c" -o "$lib.o"
      ld -shared -soname "$lib.sprx" -o "$lib.so" "$lib.o"
    done
    "$cc" "''${args[@]}" -Wall -Werror -DTENCHU_VERSION='"${version}"' \
      -c crates/tenchu-ps5/retro.c -o retro.o

    # Reserve the fixed dlmalloc region in zero-filled memory, outside the file.
    # The loader also validates the address of the end marker itself.
    sed '/\.bss :/s/\*(COMMON)/& . = ALIGN(16); __heap_start = .; . += 128M; __heap_end = .; . += 16;/' \
      ${script} >core.ld
    echo '{ global: retro_*; local: *; };' >exports
    core=cores/tenchu_libretro.so
    ${pkgs.llvmPackages.lld}/bin/ld.lld -m elf_x86_64_fbsd -z max-page-size=16384 \
      -shared -T core.ld --version-script=exports --strip-all --gc-sections --no-undefined \
      -o "$core" retro.o ${archive} libkernel_web.so libSceLibcInternal.so
    python3 ${checker} "$core" --report abi.json
    cat abi.json
    c++ -std=c++20 -O2 -I. ${loader} ${./probe.cpp} -ldl -pthread -o probe
    truncate -s 1048576 invalid.gaisen
    ./probe "$core" invalid.gaisen
    substitute ${./tenchu_libretro.info} info/tenchu_libretro.info --replace-fail '@version@' '${version}'
    cp ${info} tenchu/build-info.json
    cp ${../../docs/ps5.md} tenchu/README.md
    cp LICENSE COPYING.md ${notices}/rust.html tenchu/licenses/
    cp ${rust.std}/vendor/dlmalloc-*/LICENSE-MIT tenchu/licenses/dlmalloc-MIT
    sed -n '1,/^ \*\//p' libretro.h >tenchu/licenses/libretro-MIT
    cp crates/tenchu-pc/data/hd-font/{OFL-1.1.txt,README.md} tenchu/licenses/hd-font/
    cp crates/tenchu-assets/data/japanese-font/{OFL-1.1.txt,README.md} tenchu/licenses/japanese-font/
    find cores info tenchu -exec touch -h -d @315532800 {} +
    find cores info tenchu -type f | LC_ALL=C sort | zip -Xq "$out/tenchu-ps5.zip" -@
    cd "$out"
    sha256sum tenchu-ps5.zip > SHA256SUMS
  ''
