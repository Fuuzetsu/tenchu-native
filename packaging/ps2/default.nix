{
  pkgs,
  src,
  version,
  revision,
  nixpkgsRevision,
  notices,
  tenchu2 ? false,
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
  rust = import ../console-rust.nix {
    inherit pkgs src target;
    spec = ./. + "/${target}.json";
    crate = "tenchu-ps2";
    features = pkgs.lib.optional tenchu2 "tenchu2";
  };
  name = if tenchu2 then "tenchu2-ps2" else "tenchu-ps2";
  elf = if tenchu2 then "tenchu2.elf" else "tenchu.elf";
  info = pkgs.writeText "build-info.json" (
    builtins.toJSON {
      inherit version revision nixpkgsRevision;
      target = name;
    }
  );
  target = "mipsel-sony-ps2";
in
pkgs.runCommandCC "${name}-${version}"
  {
    env = rust.env;
    nativeBuildInputs = with pkgs; [
      cargo
      rustc
      clippy
      zip
      python3
    ];
    PS2SDK = "${sdk}/ps2sdk";
    # There is one EE thread. The R5900 has no LL/SC instructions.
    CARGO_TARGET_MIPSEL_SONY_PS2_RUSTFLAGS = "-Cpasses=lower-atomic";
  }
  ''
    export PATH="${sdk}/ee/bin:$PATH"
    ${rust.build}
    mkdir -p tenchu/licenses/{hd-font,japanese-font} "$out"
    bash ${./.}/link.sh target/${target}/release/libtenchu_ps2.a crates/tenchu-ps2/ee.c tenchu/${elf}
    mips64r5900el-ps2-elf-strip -s tenchu/${elf}
    cp ${info} tenchu/build-info.json
    cp ${../../docs/ps2.md} tenchu/README.md
    cp LICENSE COPYING.md ${notices}/rust.html tenchu/licenses/
    cp ${rust.std}/vendor/dlmalloc-*/LICENSE-MIT tenchu/licenses/dlmalloc-MIT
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
