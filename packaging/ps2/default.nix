{
  pkgs,
  src,
  version,
  revision,
  nixpkgsRevision,
  notices,
}:
let
  sdk = pkgs.stdenvNoCC.mkDerivation {
    pname = "ps2dev";
    version = "2.0.0";
    src = pkgs.fetchurl {
      url = "https://github.com/ps2dev/ps2dev/releases/download/v2.0.0/ps2dev-ubuntu-latest.tar.gz";
      sha256 = "c8e5dedccf62084d476894e88cd0451b57f1ed288e741eb3c1263010aaffc028";
    };
    nativeBuildInputs = [ pkgs.autoPatchelfHook ];
    buildInputs = with pkgs; [
      gmp
      mpfr
      libmpc
      zlib
      stdenv.cc.cc.lib
      libxcrypt
      ncurses
    ];
    dontStrip = true;
    installPhase = "mkdir -p $out; cp -a ee ps2sdk gsKit share $out/";
  };
  notice =
    file: sha256:
    pkgs.fetchurl {
      url = "https://raw.githubusercontent.com/ps2dev/newlib/e5ad2eca1e2209e4501dadc0aa355ccf0fb49327/${file}";
      inherit sha256;
    };
  newlib = notice "COPYING.NEWLIB" "f3afe48e4bc6ed8466a42e9dacb6be1d8f9cbf5aac15cb8e474a5ccde8b40ef6";
  libgloss = notice "COPYING.LIBGLOSS" "4ef33c7bdd57f5fa8fbe3bdc0200245ab91c564c2ef530d95bbe7fd4070757cd";
  vendor = pkgs.rustPlatform.importCargoLock { lockFile = ../../Cargo.lock; };
  std = pkgs.rustPlatform.rustLibSrc;
  # Use std's existing single-threaded fallback implementations. File I/O,
  # time and all peripherals are supplied separately by PS2SDK.
  sources = pkgs.runCommand "ps2-rust-src" { } ''
    mkdir "$out"
    for path in ${std}/*; do
      if [[ $(basename "$path") != std ]]; then ln -s "$path" "$out/"; fi
    done
    cp -R ${std}/std "$out/std"
    chmod -R u+w "$out/std"
    cd "$out/std/src/sys"
    for module in alloc thread_local random io/error; do
      substituteInPlace "$module/mod.rs" --replace-fail 'target_os = "vexos"' 'target_os = "none"'
    done
    # Reuse std's single-threaded, fixed-region dlmalloc backend.
    substituteInPlace ../../Cargo.toml --replace-fail ', target_os = "vexos", all' ', target_os = "none", all'
  '';
  name = "tenchu-ps2";
  info = pkgs.writeText "build-info.json" (
    builtins.toJSON {
      inherit version revision nixpkgsRevision;
      target = name;
    }
  );
  target = "mipsel-sony-ps2";
in
pkgs.runCommandCC "tenchu-ps2-${version}"
  {
    nativeBuildInputs = with pkgs; [
      cargo
      rustc
      clippy
      zip
      python3
    ];
    PS2SDK = "${sdk}/ps2sdk";
    RUSTC_BOOTSTRAP = "1";
    RUSTC_BOOTSTRAP_SYNTHETIC_TARGET = "1";
    __CARGO_TESTS_ONLY_SRC_ROOT = sources;
    CARGO_PROFILE_RELEASE_PANIC = "abort";
    CARGO_PROFILE_RELEASE_LTO = "fat";
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS = "1";
    # There is one EE thread. The R5900 has no LL/SC instructions.
    CARGO_TARGET_MIPSEL_SONY_PS2_RUSTFLAGS = "-Cpasses=lower-atomic";
  }
  ''
    export PATH="${sdk}/ee/bin:$PATH"
    export CARGO_HOME="$PWD/.cargo"
    mkdir -p "$CARGO_HOME" deps
    for crate in ${vendor}/*-* ${std}/vendor/*; do
      if [[ -d "$crate" && ! -e deps/$(basename "$crate") ]]; then ln -s "$crate" deps/; fi
    done
    cat > "$CARGO_HOME/config.toml" <<CFG
    [source.crates-io]
    replace-with = "vendored"
    [source.vendored]
    directory = "$PWD/deps"
    CFG
    cp -R ${src}/. .
    args=(--frozen --release -Zbuild-std=std,panic_abort -Zjson-target-spec --target ${./.}/${target}.json -p tenchu-ps2)
    cargo clippy "''${args[@]}" -- -D warnings
    cargo build "''${args[@]}"
    mkdir -p tenchu/licenses/{hd-font,japanese-font} "$out"
    bash ${./.}/link.sh target/${target}/release/libtenchu_ps2.a crates/tenchu-ps2/ee.c tenchu/tenchu.elf
    mips64r5900el-ps2-elf-strip -s tenchu/tenchu.elf
    cp ${info} tenchu/build-info.json
    cp ${../../docs/ps2.md} tenchu/README.md
    cp LICENSE COPYING.md ${notices}/rust.html tenchu/licenses/
    cp ${std}/vendor/dlmalloc-*/LICENSE-MIT tenchu/licenses/dlmalloc-MIT
    cp "$PS2SDK/LICENSE" tenchu/licenses/PS2SDK
    cp "$PS2SDK/AUTHORS2004.md" tenchu/licenses/
    cp ${newlib} tenchu/licenses/COPYING.NEWLIB
    cp ${libgloss} tenchu/licenses/COPYING.LIBGLOSS
    cp crates/tenchu-pc/data/hd-font/{OFL-1.1.txt,README.md} tenchu/licenses/hd-font/
    cp crates/tenchu-assets/data/japanese-font/{OFL-1.1.txt,README.md} tenchu/licenses/japanese-font/
    find tenchu -exec touch -h -d @315532800 {} +
    find tenchu -type f | LC_ALL=C sort | zip -Xq "$out/${name}.zip" -@
    cd "$out"
    sha256sum ${name}.zip > SHA256SUMS
  ''
