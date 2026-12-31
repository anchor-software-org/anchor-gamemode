#!/usr/bin/env bash
# Builds the files of a release into target/release-files:
#
#   scripts/build.sh v0.1.0-beta.1
#
# It builds in Anchor's Ubuntu 22.04 container, so the result doesn't depend on this computer or contain its paths.
set -euo pipefail
tag="${1:?give the release tag, such as v0.1.0-beta.1}"
root="$(cd "$(dirname "$0")/.." && pwd)"
anchor="$(cd "${ANCHOR_SOURCE:-$root/../anchor-gamemode-app}" && pwd)"
cache="${XDG_CACHE_HOME:-$HOME/.cache}/anchor/appimage-builder/x86_64"
image=anchor-appimage-builder:ubuntu-22.04-x86_64
out="$root/target/release-files"
mkdir -p "$cache"/{cargo,home} "$out"

docker build --quiet --tag "$image" "$anchor/scripts/appimage-builder" >/dev/null
docker run --rm --init --user "$(id -u):$(id -g)" \
    --env HOME=/cache/home --env CARGO_HOME=/cache/cargo --env CARGO_TARGET_DIR=/work/anchor-gamemode/target/ubuntu \
    --env RUSTFLAGS='-C link-arg=-Wl,-rpath,$ORIGIN/lib' \
    --volume "$root:/work/anchor-gamemode" --volume "$anchor:/work/anchor-gamemode-app:ro" \
    --volume "$cache:/cache" --workdir /work/anchor-gamemode \
    "$image" bash -euc '
        cargo build --release --locked --features ffmpeg-vendor
        # Without libdrm, every picture is copied through memory.
        find "$CARGO_TARGET_DIR/release/build" -path "*ffmpeg-sys-next*/out/*" -name config.h -exec grep -h "CONFIG_LIBDRM " {} + | sort -u | grep -x "#define CONFIG_LIBDRM 1"
        mkdir -p "$CARGO_TARGET_DIR/lib"
        cp -L "$(ldd "$CARGO_TARGET_DIR/release/anchor-gamemode" | awk "/libx264/ { print \$3 }")" "$CARGO_TARGET_DIR/lib/"
    '

stage="$root/target/stage/anchor-gamemode"
rm -rf "$stage"
mkdir -p "$stage/lib"
cp "$root/target/ubuntu/release/anchor-gamemode" "$root/LICENSE" \
    "$root"/packaging/{install.sh,uninstall.sh,anchor-gamemode.service} "$stage/"
cp "$root/packaging/anchor-gamemode" "$stage/launcher"
cp "$root"/target/ubuntu/lib/libx264.so.* "$stage/lib/"
tar -C "$root/target/stage" -czf "$out/anchor-gamemode-x86_64.tar.gz" anchor-gamemode
sed "s/@TAG@/$tag/" "$root/packaging/install-anchor.desktop" >"$out/install-anchor.desktop"
(cd "$out" && sha256sum anchor-gamemode-x86_64.tar.gz install-anchor.desktop >SHA256SUMS)
ls -lh "$out"
