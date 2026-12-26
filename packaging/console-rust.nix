# The single-threaded consoles provide their own device and file APIs.
{
  pkgs,
  src,
  target,
  spec,
  crate,
  features ? [ ],
}:
let
  vendor = pkgs.rustPlatform.importCargoLock { lockFile = ../Cargo.lock; };
  std = pkgs.rustPlatform.rustLibSrc;
  # Use std's existing single-threaded fallback implementations. File I/O,
  # time and all peripherals are supplied separately by the console backend.
  sources = pkgs.runCommand "console-rust-src" { } ''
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
in
{
  inherit std;
  env = {
    RUSTC_BOOTSTRAP = "1";
    RUSTC_BOOTSTRAP_SYNTHETIC_TARGET = "1";
    __CARGO_TESTS_ONLY_SRC_ROOT = sources;
    CARGO_PROFILE_RELEASE_PANIC = "abort";
    CARGO_PROFILE_RELEASE_LTO = "fat";
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS = "1";
  };
  build = ''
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
    cp ${spec} ${target}.json
    args=(--frozen --release -Zbuild-std=std,panic_abort -Zjson-target-spec --target "$PWD/${target}.json" -p ${crate})
    ${pkgs.lib.optionalString (
      features != [ ]
    ) "args+=(--features ${pkgs.lib.concatStringsSep "," features})"}
    cargo clippy "''${args[@]}" -- -D warnings
    cargo build "''${args[@]}"
  '';
}
