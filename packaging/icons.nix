{ pkgs }:
pkgs.runCommand "tenchu-icons"
  { nativeBuildInputs = [ (pkgs.python3.withPackages (p: [ p.pillow ])) ]; }
  ''
    python3 ${./icons.py} ${../crates/tenchu-pc/data/icon/cut-seal.png} "$out"
  ''
