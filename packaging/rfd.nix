# Build the portable game code without any original Xbox binaries, SDK or data.
# Only the executable's platform boundaries need host implementations.
{ pkgs }:
let
  rev = "f01592ee288a91eee4c86583eef0025142dd3818";
  src = pkgs.fetchzip {
    url = "https://codeload.github.com/Fuuzetsu/tenchu-3-decomp/tar.gz/${rev}";
    extension = "tar.gz";
    hash = "sha256-+UaWh0IHfQuSO2IVObgN20ZOm3l9Vd9UvnuUfTWi0FA=";
  };
in
pkgs.runCommand "tenchu-rfd-source-${builtins.substring 0 8 rev}"
  {
    nativeBuildInputs = [ pkgs.python3 ];
  }
  ''
    mkdir -p "$out/bin" "$out/include" obj
    ln -s ${pkgs.llvmPackages.clang-unwrapped}/bin/clang++ "$out/bin/clang++"
    ln -s ${pkgs.lld}/bin/wasm-ld "$out/bin/wasm-ld"
    ln -s ${pkgs.wabt} "$out/wabt"
    cp -R ${src}/include/. "$out/include"
    cp -R ${src}/src .
    cp ${../crates/tenchu-rfd/engine/effects.def} "$out/include/effects.def"
    chmod u+w src/stage
    chmod -R u+w "$out/include"
    python3 ${./rfd.py} "$out"
    PYTHONPATH=${src}/tools python3 ${./rfd-shaders.py} src/model/shaders >"$out/shaders.wgsl"
  ''
