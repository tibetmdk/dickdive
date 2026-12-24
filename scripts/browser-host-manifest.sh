#!/usr/bin/env bash
# Tells a Brave profile how to start the assistant's browser host.
# Usage: browser-host-manifest.sh <dickdive binary> <Brave data directory>
set -euo pipefail

binary=$(realpath "$1")
hosts="$2/NativeMessagingHosts"
name=io.github.tibetmdk.dickdive
extension_id=enkdjgopbjhfolnfgeflibmfmdbkfhap

mkdir -p "$hosts"

# Brave passes its own arguments, so a small launcher picks the subcommand.
cat > "$hosts/$name.sh" <<LAUNCHER
#!/bin/sh
exec "$binary" browser-host
LAUNCHER
chmod +x "$hosts/$name.sh"

cat > "$hosts/$name.json" <<MANIFEST
{
  "name": "$name",
  "description": "dickdive browser host",
  "path": "$hosts/$name.sh",
  "type": "stdio",
  "allowed_origins": ["chrome-extension://$extension_id/"]
}
MANIFEST
