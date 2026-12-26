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
  target = "x86_64-sony-ps4";
  rust = import ../console-rust.nix {
    inherit pkgs src target;
    spec = ../x86_64-sony.json;
    crate = "tenchu-ps4";
  };
  archive =
    pkgs.runCommandCC "tenchu-ps4-engine-${version}"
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
        cp target/${target}/release/libtenchu_ps4.a "$out"
      '';
  toolchain = pkgs.fetchurl {
    url = "https://github.com/OpenOrbis/OpenOrbis-PS4-Toolchain/releases/download/v0.5.4/toolchain-llvm-18.tar.gz";
    hash = "sha256-PHzVu1k8p0+hwT/Vnzk43A/AeYUWf3J1BjAZ5jq+RSY=";
  };
  musl = pkgs.fetchurl {
    url = "https://raw.githubusercontent.com/OpenOrbis/musl/2b0bb8ce2fa64ac255cb656785729d159a5f074c/COPYRIGHT";
    sha256 = "afe1df384787fce3577f3356b8b0d417381483f7c704eacb63f8050349fac77a";
  };
  info = pkgs.writeText "build-info.json" (
    builtins.toJSON {
      inherit version revision nixpkgsRevision;
      target = "tenchu-ps4";
    }
  );
in
pkgs.runCommand "tenchu-ps4-${version}"
  {
    nativeBuildInputs = with pkgs; [
      zip
      liborbispkg-pkgtool
    ];
    CLANG = "${pkgs.llvmPackages_18.clang-unwrapped}/bin/clang";
    LLD = "${pkgs.llvmPackages_18.lld}/bin/ld.lld";
    ARCHIVE = archive;
    VERSION = version;
    ICON = "${icons}/ps4.png";
  }
  ''
    cp -R ${src}/. .
    tar -xzf ${toolchain}
    export OO_PS4_TOOLCHAIN="$PWD/OpenOrbis/PS4Toolchain"
    bash ${./package.sh}
    mkdir -p tenchu/licenses/{hd-font,japanese-font} "$out"
    cp ${info} tenchu/build-info.json
    cp ${../../docs/ps4.md} tenchu/README.md
    cp LICENSE COPYING.md ${notices}/rust.html tenchu/licenses/
    cp ${musl} tenchu/licenses/musl-COPYRIGHT
    cp ${rust.std}/vendor/dlmalloc-*/LICENSE-MIT tenchu/licenses/dlmalloc-MIT
    cp crates/tenchu-pc/data/hd-font/{OFL-1.1.txt,README.md} tenchu/licenses/hd-font/
    cp crates/tenchu-assets/data/japanese-font/{OFL-1.1.txt,README.md} tenchu/licenses/japanese-font/
    find tenchu -exec touch -h -d @315532800 {} +
    find tenchu -type f | LC_ALL=C sort | zip -Xq "$out/tenchu-ps4.zip" -@
    cd "$out"
    sha256sum tenchu-ps4.zip > SHA256SUMS
  ''
