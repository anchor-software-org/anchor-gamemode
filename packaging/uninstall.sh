#!/usr/bin/env bash
set -euo pipefail
service=anchor-gamemode.service
systemctl --user disable --now --quiet "$service" || true
rm -rf ~/.local/share/anchor-gamemode ~/.local/bin/anchor-gamemode ~/.config/systemd/user/"$service"
systemctl --user daemon-reload
echo "Removed Anchor. Your settings and paired devices are still in ~/.config/anchor."
