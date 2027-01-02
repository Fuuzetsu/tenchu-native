# Build the pipe-only FFmpeg helper with the same NDK as the game. Android
# installs lib*.so under nativeLibraryDir when extractNativeLibs is enabled.
{
  pkgs,
  cross,
  architecture,
}:
let
  inherit (pkgs.ffmpeg) version src;
  sourceArchive = pkgs.runCommand "ffmpeg-${version}.tar.xz" { } ''
    tar -C ${src} -cf - . | xz -1 -T2 > "$out"
  '';
in
cross.stdenv.mkDerivation {
  pname = "tenchu-android-media";
  inherit version src;
  nativeBuildInputs = [ pkgs.stdenv.cc ];
  enableParallelBuilding = true;
  dontStrip = true;
  configurePhase = ''
    runHook preConfigure
    ./configure --enable-cross-compile --target-os=android --arch=${architecture} \
      --host-cc=${pkgs.stdenv.cc}/bin/cc --cc="$CC" --ar="$AR" --ranlib="$RANLIB" --nm="$NM" \
      --disable-stripping --disable-debug --disable-doc --disable-x86asm \
      --enable-pic --extra-cflags=-fPIE --extra-ldflags="-pie -Wl,-z,max-page-size=16384 -s" \
      --disable-autodetect --disable-network --disable-programs --disable-everything \
      --enable-ffmpeg --enable-protocol=pipe \
      --enable-demuxer=mpegps,h264,oma,wav,mp3,ogg,flac \
      --enable-decoder=h264,atrac3,atrac3p,mp3float,vorbis,flac,pcm_u8,pcm_s16le,pcm_s24le,pcm_s32le,pcm_f32le \
      --enable-parser=h264,mpegaudio,vorbis,flac \
      --enable-filter=scale,format,aformat,aresample,trim,atrim,null,anull \
      --enable-encoder=rawvideo,pcm_f32le --enable-muxer=rawvideo,pcm_f32le || { tail -50 ffbuild/config.log; exit 1; }
    for name in ATRAC3P_DECODER H264_DEMUXER MPEGPS_DEMUXER PCM_F32LE_MUXER; do
      grep -q "^#define CONFIG_$name 1" config_components.h || exit 1
    done
    runHook postConfigure
  '';
  installPhase = ''
    install -Dm755 ffmpeg "$out/bin/libtenchu_media.so"
    mkdir -p "$out/notices"
    cp COPYING.LGPLv2.1 LICENSE.md "$out/notices/"
    cp ${sourceArchive} "$out/notices/ffmpeg-${version}.tar.xz"
    cp ${./android-media.nix} "$out/notices/android-media.nix"
  '';
}
