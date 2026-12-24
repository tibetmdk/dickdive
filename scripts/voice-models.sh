#!/usr/bin/env bash
# Downloads the speech models (575 MB) unless they are there already.
# Usage: voice-models.sh <folder>
set -euo pipefail

fetch() {
    local target="$1" address="$2" checksum="$3"
    if [[ -f $target ]] && sha256sum --status -c <<<"$checksum  $target"; then
        return
    fi
    echo "İndiriliyor: $(basename "$target")"
    curl -fL --retry 5 --progress-bar -o "$target.part" "$address"
    sha256sum --status -c <<<"$checksum  $target.part" || {
        echo "İndirilen dosya bozuk: $(basename "$target")" >&2
        return 1
    }
    mv "$target.part" "$target"
}

mkdir -p "$1"
fetch "$1/whisper.bin" \
    https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin \
    394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2
fetch "$1/voice-detector.bin" \
    https://huggingface.co/ggml-org/whisper-vad/resolve/main/ggml-silero-v6.2.0.bin \
    2aa269b785eeb53a82983a20501ddf7c1d9c48e33ab63a41391ac6c9f7fb6987
