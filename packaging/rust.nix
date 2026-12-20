{
  pkgs,
  crane,
  src,
  version,
  revision,
}:
let
  inherit (pkgs.buildPackages) writeText;
  rust = crane.mkLib pkgs;
  # A release bumps only the workspace packages. Keep that version out of
  # the dependency build, without changing the manifests used to ship.
  workspace = (builtins.fromTOML (builtins.readFile ../Cargo.toml)).workspace;
  names = map (
    member: (builtins.fromTOML (builtins.readFile (../. + "/${member}/Cargo.toml"))).package.name
  ) workspace.members;
  entry = v: name: "name = \"${name}\"\nversion = \"${v}\"";
  lock = builtins.replaceStrings (map (entry version) names) (map (entry "0.0.0") names) (
    builtins.readFile ../Cargo.lock
  );
  manifest =
    builtins.replaceStrings
      [ "[workspace.package]\nversion = \"${version}\"" ]
      [ "[workspace.package]\nversion = \"0.0.0\"" ]
      (builtins.readFile ../Cargo.toml);
  # Only stub our own workspace. The patched path crates must compile in full.
  crates = rust.mkDummySrc { src = ../crates; };
  dummySrc = pkgs.buildPackages.runCommand "source" { } ''
    mkdir -p "$out"
    cp -r ${crates} "$out/crates"
    cp -r ${../vendor} "$out/vendor"
    cp ${writeText "Cargo.toml" manifest} "$out/Cargo.toml"
    cp ${writeText "Cargo.lock" lock} "$out/Cargo.lock"
  '';
in
{
  pname,
  deps,
  build,
  ...
}:
let
  common = deps // {
    inherit pname;
    strictDeps = true;
    cargoVendorDir = pkgs.buildPackages.rustPlatform.importCargoLock { lockFileContents = lock; };
  };
  cargoArtifacts = rust.buildDepsOnly (
    common
    // {
      inherit dummySrc;
      version = "0";
      doCheck = false;
      buildPhaseCargoCommand = build.dependencyCommand or build.buildPhaseCargoCommand;
    }
  );
in
rust.mkCargoDerivation (
  common
  // removeAttrs build [ "dependencyCommand" ]
  // {
    inherit cargoArtifacts src version;
    doInstallCargoArtifacts = false;
    TENCHU_BUILD_REVISION = revision;
  }
)
