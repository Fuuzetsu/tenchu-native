{ pkgs }:
let
  rev = "f01592ee288a91eee4c86583eef0025142dd3818";
  src = pkgs.fetchzip {
    url = "https://codeload.github.com/Fuuzetsu/tenchu-3-decomp/tar.gz/${rev}";
    extension = "tar.gz";
    hash = "sha256-+UaWh0IHfQuSO2IVObgN20ZOm3l9Vd9UvnuUfTWi0FA=";
  };
in
pkgs.runCommand "tenchu-rfd-shaders-${builtins.substring 0 8 rev}"
  {
    nativeBuildInputs = [ pkgs.python3 ];
  }
  ''
    mkdir -p "$out"
    PYTHONPATH=${src}/tools python3 ${./rfd-shaders.py} ${src}/src/model/shaders >"$out/shaders.wgsl"
  ''
