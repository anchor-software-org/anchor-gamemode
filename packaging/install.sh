#!/usr/bin/env bash
# Installs Anchor from the folder this file is in, for this user only.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
folder="$HOME/.local/share/anchor-gamemode"
service=anchor-gamemode.service

if ! systemctl --user cat gamescope-session.service &>/dev/null; then
    echo "This version of Anchor is for SteamOS. Get the one for other systems at https://github.com/anchor-software-org/anchor" >&2
    exit 1
fi

systemctl --user stop "$service" 2>/dev/null || true
rm -rf "$folder"
mkdir -p "$folder/lib" ~/.local/bin ~/.config/systemd/user
install -m755 "$here/anchor-gamemode" "$folder/anchor-gamemode"
install -m644 "$here"/lib/* "$folder/lib/"
install -m644 "$here/uninstall.sh" "$here/LICENSE" "$folder/"
install -m755 "$here/launcher" ~/.local/bin/anchor-gamemode
install -m644 "$here/$service" ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --quiet "$service"
systemctl --user start "$service"
echo "Anchor is installed and running."
