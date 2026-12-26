#!/usr/bin/env bash
# Builds what is offered for download: the programs with everything they need, for
# computers without Rust. Dictation runs on the processor in it, because the part for
# graphics cards only works where Nvidia's libraries are.
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"/\1/p' core/Cargo.toml)
name=dickdive-$version
out=target/package
# For any processor of the last ten years, not only for this one.
export GGML_NATIVE=OFF CARGO_TARGET_DIR=$out/build
# Otherwise the programs tell the name of whoever built them.
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build" CXXFLAGS="-ffile-prefix-map=$HOME=/build"

nice cargo build --release --quiet -p dickdive
nice cargo build --release --quiet -p dickdive-voice --no-default-features

rm -rf "${out:?}/$name"
mkdir -p "$out/$name/bin"
cp "$out"/build/release/dickdive{,-voice} "$out/$name/bin/"
strip "$out/$name"/bin/*
if strings "$out/$name"/bin/* | grep -F "$HOME"; then
    echo "Programlarda ev klasörünün yolu kalmış." >&2
    exit 1
fi
cp -r browser-extension shell-extension setup desktop README.md "$out/$name/"
mkdir "$out/$name/scripts"
cp scripts/{install,uninstall,paths,browser-host-manifest,voice-models}.sh "$out/$name/scripts/"
ln -s scripts/install.sh "$out/$name/install.sh"

# The name stays the same, so that the address of the latest one does.
archive=dickdive-linux-x86_64.tar.gz
tar -C "$out" --owner=0 --group=0 -czf "$out/$archive" "$name"
(cd "$out" && sha256sum "$archive" >"$archive.sha256")
echo "$out/$archive ($(du -h "$out/$archive" | cut -f1))"
