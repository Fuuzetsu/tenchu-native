{
  pkgs,
  src,
  version,
  revision,
  nixpkgsRevision,
  icons,
  notices,
}:
let
  sdk = pkgs.stdenvNoCC.mkDerivation {
    pname = "vitasdk-core";
    version = "2026.08.1";
    src = pkgs.fetchurl {
      url = "https://github.com/vitasdk/autobuilds/releases/download/sdk-snapshot-20260825.611.1/vitasdk-core-2026.08.1-1-x86_64-linux-gnu.pkg.tar.xz";
      hash = "sha256-24JK4e66XKYJkOwONFnoAGV/9VachSYzE1o1zYOJtps=";
    };
    sourceRoot = ".";
    nativeBuildInputs = [ pkgs.autoPatchelfHook ];
    dontStrip = true;
    installPhase = ''
      mkdir -p "$out"
      cp -a bin lib libexec arm-vita-eabi share "$out/"
    '';
  };
  # Corresponding revisions from the SDK's version_info.txt.
  pthread = pkgs.fetchurl {
    name = "pthread-embedded.tar.gz";
    url = "https://codeload.github.com/vitasdk/pthread-embedded/tar.gz/11d2e5722d98c86f33c908fc47b2cf6e55205db5";
    hash = "sha256-SpSumwPw3y6hjb1AmoPjBPEdudfR3AyzKYhkBUpKfps=";
  };
  newlibFile =
    file: hash:
    pkgs.fetchurl {
      url = "https://raw.githubusercontent.com/vitasdk/newlib/64aa7aa33d4f380451a1f100d19589226cdad334/${file}";
      inherit hash;
    };
  newlib = newlibFile "COPYING.NEWLIB" "sha256-YMAOzPjFusdYl+rZO5bAxzdls9L45BPpip2q9F7NskQ=";
  libgloss = newlibFile "COPYING.LIBGLOSS" "sha256-OYWcc7VpSSmYIkEybQUI+Gh3COTzwVtzOphZq2L5S7Y=";
  headers = pkgs.fetchurl {
    url = "https://raw.githubusercontent.com/vitasdk/vita-headers/ebc8f4f7ac8313fe4f74ca95724116b224bad184/LICENSE.md";
    hash = "sha256-V8+qKzRXfn0a/jFNymO/pOejMmCAtZ8h/RxQBIJowWA=";
  };
  # SFO has only two two-digit fields. The full version is in the launcher.
  appVersion = pkgs.lib.concatMapStringsSep "." (n: pkgs.lib.fixedWidthString 2 "0" n) (
    pkgs.lib.take 2 (pkgs.lib.splitVersion version)
  );
  target = "armv7-sony-vita-newlibeabihf";
  name = "tenchu-vita";
  info = pkgs.writeText "build-info.json" (
    builtins.toJSON {
      inherit version revision nixpkgsRevision;
      target = name;
    }
  );
  vendor = pkgs.rustPlatform.importCargoLock { lockFile = ../Cargo.lock; };
  std = pkgs.rustPlatform.rustLibSrc;
in
pkgs.runCommandCC "tenchu-vita-${version}"
  {
    nativeBuildInputs = [
      pkgs.cargo
      pkgs.rustc
      pkgs.clippy
      pkgs.zip
      sdk
    ];
    VITASDK = sdk;
    # The tier 3 Vita target needs build-std. Use the exact Nix Rust sources
    # and their vendored dependencies alongside the workspace's locked crates.
    RUSTC_BOOTSTRAP = "1";
    __CARGO_TESTS_ONLY_SRC_ROOT = std;
    CARGO_PROFILE_RELEASE_PANIC = "abort";
    CARGO_TARGET_ARMV7_SONY_VITA_NEWLIBEABIHF_RUSTFLAGS = "-C link-arg=-Wl,-u,sceUserMainThreadStackSize";
  }
  ''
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
    args=(--frozen --release -Zbuild-std=std,panic_abort --target ${target} -p tenchu-vita)
    cargo clippy "''${args[@]}" -- -D warnings
    cargo build "''${args[@]}"
    mkdir -p app/sce_sys app/assets app/licenses/hd-font app/licenses/japanese-font "$out"
    vita-elf-create -s target/${target}/release/tenchu-vita.elf game.velf
    vita-make-fself -s -c game.velf app/eboot.bin
    vita-mksfoex -s TITLE_ID=TNCH00001 -s APP_VER=${appVersion} "Tenchu Native" app/sce_sys/param.sfo
    cp -R ${icons}/vita/. app/sce_sys/
    chmod u+w app/sce_sys/livearea/contents
    cp ${./vita-livearea.xml} app/sce_sys/livearea/contents/template.xml
    cp ${info} app/assets/build-info.json
    cp ${../docs/vita.md} app/README.md
    cp LICENSE COPYING.md ${notices}/rust.html app/licenses/
    cp crates/tenchu-pc/data/hd-font/{OFL-1.1.txt,README.md} app/licenses/hd-font/
    cp crates/tenchu-assets/data/japanese-font/{OFL-1.1.txt,README.md} app/licenses/japanese-font/
    cp ${newlib} app/licenses/COPYING.NEWLIB
    cp ${libgloss} app/licenses/COPYING.LIBGLOSS
    cp ${headers} app/licenses/vita-headers.md
    cp ${pthread} app/licenses/pthread-embedded.tar.gz
    mkdir pthread app/licenses/pthread
    tar -xzf ${pthread} --strip-components=1 -C pthread
    cp pthread/{README.md,COPYING*} app/licenses/pthread/
    cd app
    find . -exec touch -h -d @315532800 {} +
    zip -Xqr "$out/${name}.vpk" .
    cd "$out"
    sha256sum ${name}.vpk > SHA256SUMS
  ''
