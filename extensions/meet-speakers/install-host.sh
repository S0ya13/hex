#!/bin/sh
# Registers `hex meet-bridge` as the native messaging host of the Hex Meet
# speakers extension in every installed Chromium browser (macOS).
set -eu
hex=${HEX_BINARY:-/Applications/Hex.app/Contents/MacOS/hex}
extension_id=noeamajbnanpamemehenkdmaigdomicm
support="$HOME/Library/Application Support"
host="$support/hex/meet-bridge"

mkdir -p "$support/hex"
printf '#!/bin/sh\nexec "%s" meet-bridge\n' "$hex" > "$host"
chmod 755 "$host"

for browser in net.imput.helium Google/Chrome BraveSoftware/Brave-Browser Microsoft\ Edge Arc/User\ Data Vivaldi; do
  [ -d "$support/$browser" ] || continue
  mkdir -p "$support/$browser/NativeMessagingHosts"
  cat > "$support/$browser/NativeMessagingHosts/anomaly.hex.meet.json" <<JSON
{
  "name": "anomaly.hex.meet",
  "description": "Hex Google Meet speakers",
  "path": "$host",
  "type": "stdio",
  "allowed_origins": ["chrome-extension://$extension_id/"]
}
JSON
  echo "Registered for $browser"
done
