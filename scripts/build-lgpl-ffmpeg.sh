#!/usr/bin/env bash
# Builds a slim, self-contained universal (arm64 + x86_64) LGPL-2.1+ FFmpeg
# binary for live audio remuxing (DTS/TrueHD/EAC3/AAC -> AC-3/AAC) with
# video passthrough (-c:v copy) and zero external Homebrew dylibs.
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FFMPEG_VERSION="${FFMPEG_VERSION:-7.1.1}"
WORK_DIR="${FFMPEG_BUILD_DIR:-/tmp/ffmpeg-lgpl-build}"
OUT_BIN="${1:-${REPO_DIR}/target/ffmpeg-lgpl/ffmpeg}"
BUILD_UNIVERSAL="${BUILD_UNIVERSAL:-1}"

if [[ -x "${OUT_BIN}" ]]; then
    echo "Using existing slim LGPL FFmpeg at ${OUT_BIN}"
    exit 0
fi

if [[ -x "${WORK_DIR}/out/ffmpeg" ]]; then
    mkdir -p "$(dirname "${OUT_BIN}")"
    cp "${WORK_DIR}/out/ffmpeg" "${OUT_BIN}"
    chmod +x "${OUT_BIN}"
    echo "Copied cached slim LGPL FFmpeg to ${OUT_BIN}"
    exit 0
fi

mkdir -p "${WORK_DIR}"
TARBALL="${WORK_DIR}/ffmpeg-${FFMPEG_VERSION}.tar.xz"
SRC_DIR="${WORK_DIR}/ffmpeg-${FFMPEG_VERSION}"

if [[ ! -f "${TARBALL}" ]]; then
    curl -fSL -o "${TARBALL}" "https://ffmpeg.org/releases/ffmpeg-${FFMPEG_VERSION}.tar.xz"
fi
if [[ ! -d "${SRC_DIR}" ]]; then
    tar -xf "${TARBALL}" -C "${WORK_DIR}"
fi

COMMON_FLAGS=(
    --disable-gpl
    --disable-nonfree
    --disable-everything
    --enable-ffmpeg
    --enable-pthreads
    --disable-debug
    --disable-doc
    --disable-htmlpages
    --disable-manpages
    --disable-podpages
    --disable-txtpages
    --disable-network
    --disable-autodetect
    --enable-protocol=file,pipe
    --enable-demuxer=matroska,mov,mpegts,avi
    --enable-muxer=matroska,mpegts
    --enable-bsf=hevc_mp4toannexb,h264_mp4toannexb,aac_adtstoasc,pgs_frame_merge,vp9_superframe
    --enable-parser=aac,ac3,dca,hevc,h264,mlp,mpegaudio,flac,opus,vorbis
    --enable-decoder=dca,truehd,mlp,eac3,ac3,aac,mp3,flac,opus,vorbis,pcm_s16le,pcm_s24le,pcm_s32le,pcm_f32le
    --enable-encoder=ac3,aac
    --enable-filter=aresample
    --enable-swresample
)

build_arch() {
    local arch="$1"
    shift
    local build_dir="${WORK_DIR}/build-${arch}"
    local prefix="${WORK_DIR}/out/${arch}"
    rm -rf "${build_dir}" "${prefix}"
    mkdir -p "${build_dir}"
    (
        cd "${build_dir}"
        "${SRC_DIR}/configure" \
            --prefix="${prefix}" \
            --arch="${arch}" \
            --cc="clang -arch ${arch}" \
            --cxx="clang++ -arch ${arch}" \
            "$@" \
            "${COMMON_FLAGS[@]}"
        make -j"$(sysctl -n hw.ncpu)"
        make install
    )
}

build_arch arm64
mkdir -p "$(dirname "${OUT_BIN}")" "${WORK_DIR}/out"

if [[ "${BUILD_UNIVERSAL}" == "1" ]]; then
    build_arch x86_64 --enable-cross-compile --target-os=darwin --disable-x86asm
    lipo -create \
        "${WORK_DIR}/out/arm64/bin/ffmpeg" \
        "${WORK_DIR}/out/x86_64/bin/ffmpeg" \
        -output "${WORK_DIR}/out/ffmpeg"
else
    cp "${WORK_DIR}/out/arm64/bin/ffmpeg" "${WORK_DIR}/out/ffmpeg"
fi

cp "${WORK_DIR}/out/ffmpeg" "${OUT_BIN}"
chmod +x "${OUT_BIN}"
echo "Built slim LGPL FFmpeg at ${OUT_BIN}"
