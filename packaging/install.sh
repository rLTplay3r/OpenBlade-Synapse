#!/usr/bin/env bash
# Add OpenBlade-Synapse to the application menu (no root needed).
# Run it from the extracted OpenBlade-Synapse folder; the program stays where it is.
set -euo pipefail
DIR="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
APPS="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
mkdir -p "$APPS"
cat > "$APPS/openblade-synapse.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=OpenBlade-Synapse
Comment=Razer mouse settings
Exec="$DIR/OpenBlade-Synapse"
Icon=$DIR/assets/icon.png
Terminal=false
Categories=Settings;HardwareSettings;
StartupWMClass=openblade-synapse
DESKTOP
update-desktop-database "$APPS" 2>/dev/null || true
echo "OpenBlade-Synapse added to the application menu."

# friendly checks
RULE=/etc/udev/rules.d/70-openblade-synapse.rules
if [ ! -f "$RULE" ]; then
  echo "! Mouse access is not set up yet. Run once (then replug the mouse):"
  echo "  sudo cp \"$DIR/devices/70-openblade-synapse.rules\" $RULE && sudo udevadm control --reload && sudo udevadm trigger"
fi
