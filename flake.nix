{
  description = "Tenchu Native: Rust ports of Tenchu 1, Tenchu 2, Return from Darkness and Kurenai";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/9ff9f00c0c1a903d1d938a0dd31b8eacf8d00adc";

  inputs.crane.url = "github:ipetkov/crane/d34be037e76a38deabf3b0e5605781e667f806f0";

  outputs =
    {
      self,
      nixpkgs,
      crane,
    }:
    let
      version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;
      revision = self.rev or self.dirtyRev or "unknown";
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      eachSystem = f: nixpkgs.lib.genAttrs systems (system: f (import nixpkgs { inherit system; }));
      runtimeLibraries =
        pkgs:
        pkgs.lib.optionals pkgs.stdenv.isLinux (
          with pkgs;
          [
            vulkan-loader
            libGL
            libxkbcommon
            wayland
            libX11
            libXcursor
            libXi
            libXrandr
            dbus
          ]
        );
      source =
        lib:
        lib.fileset.toSource {
          root = ./.;
          fileset = lib.fileset.unions [
            ./Cargo.toml
            ./Cargo.lock
            ./recomplauncher.json
            ./crates
            ./vendor
            ./artwork/release.json
            ./artwork/tenchu2/release.json
            ./artwork/rfd/release.json
            ./artwork/kurenai/release.json
            ./artwork/taizen/release.json
            ./docs/kurenai-artwork.md
            ./COPYING.md
            ./LICENSE
          ];
        };
      distribution =
        pkgs:
        import ./packaging/dependencies.nix {
          inherit pkgs;
          nixpkgsSource = nixpkgs;
          cargoDeps = pkgs.rustPlatform.importCargoLock { lockFile = ./Cargo.lock; };
          source = source pkgs.lib;
        };
      sdl = pkgs: import ./packaging/sdl.nix { inherit pkgs; };
      icons = pkgs: import ./packaging/icons.nix { inherit pkgs; };
      rust =
        pkgs:
        import ./packaging/rust.nix {
          inherit
            pkgs
            crane
            version
            revision
            ;
          src = source pkgs.lib;
        };
      desktopInputs = pkgs: {
        nativeBuildInputs = [
          pkgs.buildPackages.pkg-config
        ]
        ++ pkgs.lib.optionals (!pkgs.stdenv.hostPlatform.isWindows) [ pkgs.makeWrapper ];
        buildInputs = [
          (sdl pkgs)
        ]
        ++ pkgs.lib.optionals pkgs.stdenv.isLinux [
          pkgs.alsa-lib
          pkgs.udev
        ];
      };
      wasmInputs = pkgs: {
        nativeBuildInputs = [ pkgs.lld ];
        CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER = "${pkgs.lld}/bin/wasm-ld";
      };
      native = pkgs: (desktop pkgs).game;
      desktop =
        pkgs:
        let
          windows = pkgs.stdenv.hostPlatform.isWindows;
          target = pkgs.stdenv.hostPlatform.rust.rustcTarget;
          suffix = pkgs.stdenv.hostPlatform.extensions.executable;
          command = "cargo build --offline --frozen --release --workspace --target ${target}";
          testFlags = "--offline --frozen --profile ci --workspace --target ${target}";
          build =
            options:
            rust pkgs {
              pname = "tenchu-native";
              deps = desktopInputs pkgs;
              build = { TENCHU_ICON_DIR = icons pkgs.buildPackages; } // options;
            };
        in
        {
          tests = build {
            pname = "tenchu-tests";
            dependencyCommand = "cargo build ${testFlags} --tests --bins";
            # Avoid compiling the desktop library and its test harness concurrently.
            buildPhaseCargoCommand = "cargo test ${testFlags} --jobs 1";
          };
          game = build {
            WINDRES = pkgs.lib.optionalString windows "${pkgs.stdenv.cc.bintools}/bin/${pkgs.stdenv.cc.targetPrefix}windres";
            buildPhaseCargoCommand = command;
            installPhaseCommand = ''
              mkdir -p "$out/bin"
              cp target/${target}/release/{tenchu-native,tenchu-pc}${suffix} "$out/bin/"
            '';
            postInstall =
              pkgs.lib.optionalString pkgs.stdenv.hostPlatform.isWindows ''
                cp ${(sdl pkgs).out}/bin/SDL3.dll "$out/bin/"
              ''
              + ''
                mkdir -p "$out/share/doc/tenchu-native"
                cp -R ${(distribution pkgs.buildPackages).notices}/. "$out/share/doc/tenchu-native/"
                cp COPYING.md LICENSE "$out/share/doc/tenchu-native/"
                mkdir -p "$out/share/doc/tenchu-native/mdec"
                cp crates/tenchu-assets/data/mdec/{LICENSE-MIT,README.md} "$out/share/doc/tenchu-native/mdec/"
                mkdir -p "$out/share/doc/tenchu-native/japanese-font"
                cp crates/tenchu-assets/data/japanese-font/{OFL-1.1.txt,README.md} \
                  "$out/share/doc/tenchu-native/japanese-font/"
                mkdir -p "$out/share/doc/tenchu-native/image-compat"
                cp crates/tenchu-pc/data/image-compat/{LICENSE,README.md} "$out/share/doc/tenchu-native/image-compat/"
                mkdir -p "$out/share/doc/tenchu-native/hd-font"
                cp crates/tenchu-pc/data/hd-font/{OFL-1.1.txt,README.md} \
                  "$out/share/doc/tenchu-native/hd-font/"
              '';
            postFixup = pkgs.lib.optionalString (!pkgs.stdenv.hostPlatform.isWindows) ''
              for program in tenchu-native tenchu-pc; do
                wrapProgram "$out/bin/$program" \
                  --set-default TENCHU_FFMPEG "${pkgs.ffmpeg}/bin/ffmpeg" \
                  ${pkgs.lib.optionalString pkgs.stdenv.isLinux ''--prefix LD_LIBRARY_PATH : "${pkgs.lib.makeLibraryPath (runtimeLibraries pkgs)}:/run/opengl-driver/lib" --prefix PATH : "${pkgs.zenity}/bin"''}
              done
            '';
            meta.mainProgram = "tenchu-native";
            meta.license = pkgs.lib.licenses.mit;
          };
        };
      web =
        pkgs:
        assert pkgs.wasm-bindgen-cli.version == "0.2.121";
        rust pkgs {
          pname = "tenchu-native-web";
          deps = wasmInputs pkgs;
          build = {
            nativeBuildInputs = (wasmInputs pkgs).nativeBuildInputs ++ [ pkgs.wasm-bindgen-cli ];
            buildPhaseCargoCommand = ''
              cargo rustc --offline --frozen --release --target wasm32-unknown-unknown -p tenchu-pc --lib --crate-type cdylib
            '';
            doCheck = false;
            installPhaseCommand = ''
              mkdir -p "$out/pkg"
              wasm-bindgen --target web --out-dir "$out/pkg" target/wasm32-unknown-unknown/release/tenchu_pc.wasm
              cp crates/tenchu-pc/web/{index.html,app.js,style.css} "$out/"
              cp ${icons pkgs}/web/* "$out/"
              cp -R ${(distribution pkgs).notices} "$out/licenses"
              chmod u+w "$out/licenses"
              cp COPYING.md LICENSE "$out/licenses/"
              mkdir -p "$out/licenses/mdec"
              cp crates/tenchu-assets/data/mdec/{LICENSE-MIT,README.md} "$out/licenses/mdec/"
              mkdir -p "$out/licenses/japanese-font"
              cp crates/tenchu-assets/data/japanese-font/{OFL-1.1.txt,README.md} "$out/licenses/japanese-font/"
              mkdir -p "$out/licenses/image-compat"
              cp crates/tenchu-pc/data/image-compat/{LICENSE,README.md} "$out/licenses/image-compat/"
              mkdir -p "$out/licenses/hd-font"
              cp crates/tenchu-pc/data/hd-font/{OFL-1.1.txt,README.md} "$out/licenses/hd-font/"
            '';
            meta.license = pkgs.lib.licenses.mit;
          };
        };
    in
    {
      packages = eachSystem (
        pkgs:
        let
          ps2Build =
            tenchu2:
            import ./packaging/ps2 {
              inherit
                pkgs
                version
                revision
                tenchu2
                ;
              src = source pkgs.lib;
              nixpkgsRevision = nixpkgs.rev;
              notices = (distribution pkgs).notices;
            };
          windows =
            if pkgs.stdenv.hostPlatform.system == "x86_64-linux" then native pkgs.pkgsCross.mingwW64 else null;
        in
        {
          default = native pkgs;
          web = web pkgs;
          dependency-notices = (distribution pkgs).notices;
          icons = icons pkgs;
        }
        // pkgs.lib.optionalAttrs (windows != null) {
          inherit windows;
          ps2 = ps2Build false;
          ps2-tenchu2 = ps2Build true;
          ps4 = import ./packaging/ps4 {
            inherit pkgs version revision;
            src = source pkgs.lib;
            icons = icons pkgs;
            nixpkgsRevision = nixpkgs.rev;
            notices = (distribution pkgs).notices;
          };
          ps5 = import ./packaging/ps5 {
            inherit pkgs version revision;
            src = source pkgs.lib;
            nixpkgsRevision = nixpkgs.rev;
            notices = (distribution pkgs).notices;
          };
          vita = import ./packaging/vita.nix {
            inherit pkgs version revision;
            src = source pkgs.lib;
            nixpkgsRevision = nixpkgs.rev;
            icons = icons pkgs;
            notices = (distribution pkgs).notices;
          };
        }
        // import ./packaging/artifacts.nix {
          inherit
            pkgs
            windows
            revision
            version
            ;
          native = native pkgs;
          web = web pkgs;
          dependencies = distribution pkgs;
          portSource = self;
          runtimeLibraries = runtimeLibraries pkgs;
          nixpkgsRevision = nixpkgs.rev;
        }
      );
      apps = eachSystem (pkgs: {
        default = {
          type = "app";
          meta.description = "Tenchu Native";
          program = "${native pkgs}/bin/tenchu-native";
        };
      });
      devShells = eachSystem (
        pkgs:
        {
          default = pkgs.mkShell {
            TENCHU_DEV_SHELL = "1";
            TENCHU_ICON_DIR = icons pkgs;
            PLAYWRIGHT_MODULE = "${pkgs.playwright-driver}/index.mjs";
            BROWSER_EXECUTABLE = pkgs.lib.optionalString pkgs.stdenv.isLinux "${pkgs.chromium}/bin/chromium";
            PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD = "1";
            TENCHU_FFMPEG = "${pkgs.ffmpeg}/bin/ffmpeg";
            LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (runtimeLibraries pkgs) + ":/run/opengl-driver/lib";
            packages =
              with pkgs;
              [
                cargo
                git
                gh
                rustc
                rustfmt
                clippy
                rust-analyzer
                gcc
                lld
                nixfmt
                pkg-config
                ffmpeg
                gnutar
                zstd
                wasm-bindgen-cli
                nodejs
                (python3.withPackages (p: [
                  p.pillow
                  p.fonttools
                ]))
                playwright-driver
                geckodriver
              ]
              ++ pkgs.lib.optionals pkgs.stdenv.isLinux [ pkgs.zenity ];
            buildInputs = [
              (sdl pkgs)
            ]
            ++ pkgs.lib.optionals pkgs.stdenv.isLinux [
              pkgs.alsa-lib
              pkgs.udev
            ];
            CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER = "${pkgs.lld}/bin/wasm-ld";
          };
        }
        // pkgs.lib.optionalAttrs (pkgs.stdenv.hostPlatform.system == "x86_64-linux") {
          android = import ./packaging/android.nix {
            inherit nixpkgs;
            system = pkgs.stdenv.hostPlatform.system;
          };
          android-emulator = import ./packaging/android.nix {
            inherit nixpkgs;
            system = pkgs.stdenv.hostPlatform.system;
            architecture = "x86_64";
          };
          windows =
            let
              cross = pkgs.pkgsCross.mingwW64;
              cc = "${cross.stdenv.cc}/bin/x86_64-w64-mingw32-cc";
              windowsSdl = sdl cross;
            in
            pkgs.mkShell {
              TENCHU_DEV_SHELL = "1";
              TENCHU_ICON_DIR = icons pkgs;
              WINDRES = "${cross.stdenv.cc.bintools}/bin/x86_64-w64-mingw32-windres";
              packages = [
                pkgs.cargo
                pkgs.clippy
                pkgs.pkg-config
                cross.stdenv.cc
                cross.stdenv.cc.bintools
                pkgs.wineWow64Packages.stable
              ];
              buildInputs = [ windowsSdl ];
              WINEPATH = "Z:${windowsSdl.out}/bin";
              PKG_CONFIG_ALLOW_CROSS = "1";
              CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-L native=${cross.windows.pthreads}/lib";
              RUSTC = "${cross.buildPackages.rustc}/bin/rustc";
              RUSTDOC = "${cross.buildPackages.rustc}/bin/rustdoc";
              SYSROOT = "${cross.buildPackages.rustc-unwrapped}";
              CARGO_BUILD_TARGET = "x86_64-pc-windows-gnu";
              CC_x86_64_pc_windows_gnu = cc;
              AR_x86_64_pc_windows_gnu = "${cross.stdenv.cc.bintools}/bin/x86_64-w64-mingw32-ar";
              CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = cc;
              CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER = "${pkgs.wineWow64Packages.stable}/bin/wine";
              LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (runtimeLibraries pkgs) + ":/run/opengl-driver/lib";
            };
        }
      );
      checks = eachSystem (
        pkgs:
        {
          native = native pkgs;
          tests = (desktop pkgs).tests;
          browser = web pkgs;
          ci =
            let
              launcherSchema = pkgs.fetchurl {
                url = "https://raw.githubusercontent.com/elripalda/RecompLauncher/09429a970a28b227b0f29d3efe984c018dc254e1/docs/recomplauncher.schema.json";
                hash = "sha256-Mzg8vwjh5Jia37cFdEFbeERpFeFZKhXb9RmEFCW/qm4=";
              };
            in
            pkgs.runCommand "tenchu-ci-check"
              {
                nativeBuildInputs = [
                  pkgs.actionlint
                  pkgs.shellcheck
                  (pkgs.python3.withPackages (p: [ p.jsonschema ]))
                  pkgs.git
                  pkgs.cargo
                  pkgs.rustc
                ];
              }
              ''
                actionlint ${./.github/workflows/build.yml} ${./.github/workflows/cache-gc.yml}
                shellcheck ${./packaging/tenchu-linux.sh}
                shellcheck ${./packaging/publish.sh}
                shellcheck ${./packaging/ps2/link.sh}
                shellcheck ${./packaging/ps4/package.sh}
                shellcheck ${./release.sh}
                shellcheck ${./tools/build-android.sh}
                python3 - <<'PY'
                import json, jsonschema
                with open("${./recomplauncher.json}") as profile, open("${launcherSchema}") as schema:
                    jsonschema.validate(json.load(profile), json.load(schema))
                PY
                cp -R ${./packaging} packaging
                python3 -m unittest discover -s packaging -p 'test_*.py'
                shellcheck ${./tools/package-artwork.sh}
                python3 packaging/check-artwork.py --metadata-only ${./artwork}
                python3 packaging/check-artwork.py --metadata-only ${./artwork/tenchu2}
                python3 packaging/check-artwork.py --metadata-only ${./artwork/rfd}
                python3 packaging/check-artwork.py --metadata-only ${./artwork/kurenai}
                python3 packaging/check-artwork.py --metadata-only ${./artwork/taizen}
                touch "$out"
              '';
          clippy = rust pkgs {
            pname = "tenchu-clippy";
            deps = desktopInputs pkgs;
            build = {
              nativeBuildInputs = (desktopInputs pkgs).nativeBuildInputs ++ [ pkgs.clippy ];
              TENCHU_ICON_DIR = icons pkgs.buildPackages;
              dependencyCommand = "cargo check --offline --frozen --workspace --all-targets";
              buildPhaseCargoCommand = "cargo clippy --offline --frozen --workspace --all-targets -- -D warnings";
            };
          };
          wasm = rust pkgs {
            pname = "tenchu-portable-core";
            deps = wasmInputs pkgs;
            build = {
              buildPhaseCargoCommand = ''
                cargo build --frozen --offline --release --target wasm32-unknown-unknown \
                  -p tenchu-assets -p tenchu-audio -p tenchu-core -p tenchu-rfd -p tenchu-kurenai -p tenchu-taizen --lib
              '';
              doCheck = false;
              installPhaseCommand = ''
                mkdir -p "$out/lib"
                cp target/wasm32-unknown-unknown/release/libtenchu_*.rlib "$out/lib/"
              '';
            };
          };
          formatting =
            pkgs.runCommand "tenchu-format"
              {
                nativeBuildInputs = [
                  pkgs.cargo
                  pkgs.rustfmt
                ];
              }
              ''
                cd ${source pkgs.lib}
                cargo fmt --all -- --check
                touch "$out"
              '';
        }
        // pkgs.lib.optionalAttrs (pkgs.stdenv.hostPlatform.system == "x86_64-linux") {
          inherit (self.packages.x86_64-linux)
            windows
            vita
            ps2
            ps4
            ps5
            ;
        }
      );
      formatter = eachSystem (pkgs: pkgs.nixfmt);
    };
}
