#!/usr/bin/env bash
# Runs inside the recovery image: installs SteamOS on the VM's own disk with Valve's installer.
# Skips the Steam Deck BIOS and controller updates, and stays in the recovery image at the end.
set -euo pipefail
[[ "$(lsblk -dno MODEL /dev/nvme0n1)" == QEMU* ]] || { echo "not the test VM's disk"; exit 1; }
sed -e 's|^    biostool=/usr/bin/jupiter-biosupdate|    VENDORED_BIOS_UPDATE=; biostool=true|' \
    -e 's|^    controller_tool="/usr/bin/jupiter-controller-update"|    VENDORED_CONTROLLER_UPDATE=; controller_tool=true|' \
    -e 's|^prompt_reboot()|unused_prompt_reboot()|' \
    -e 's|^## Repair functions|prompt_reboot() { echo "INSTALLED: $1"; }|' ~/tools/repair_device.sh > ~/tools/install-in-vm.sh
chmod +x ~/tools/install-in-vm.sh
sudo systemd-run --wait --collect --unit=steamos-install --setenv=NOPROMPT=1 --setenv=HOME=/home/deck \
    -p StandardOutput=file:/run/install.log -p StandardError=file:/run/install.log "$HOME/tools/install-in-vm.sh" all ||
    { tail -c 1000 /run/install.log; exit 1; }
