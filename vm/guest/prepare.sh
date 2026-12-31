# Runs in the recovery system, after install.sh. Lets this PC in over SSH and gives Game Mode time to start. Everything
# goes in the deck user's home folder, which both copies of the system share.
set -eu
sudo umount /mnt/home 2>/dev/null || true
sudo mkdir -p /mnt/home; sudo mount /dev/nvme0n1p8 /mnt/home
# SteamOS makes the home folder on its first start, but only if there is none, so make it the same way.
sudo bash -c 'getent() { echo "deck:x:1000:1000::/mnt/home/deck:/bin/bash"; }; set -- 1000; . /usr/lib/steamos/steamos-create-homedir' >/dev/null
H=/mnt/home/deck; U=$H/.config/systemd/user; T=$H/.config/anchor-test
sudo -u deck mkdir -p $U/gamescope-session.service.d $U/default.target.wants $T
# A virtual machine starts Game Mode too slowly for SteamOS's limit of a few seconds.
printf '[Service]\nTimeoutStartSec=60\n' | sudo -u deck tee $U/gamescope-session.service.d/slow-vm.conf >/dev/null
[ -f $T/host-key ] || sudo -u deck ssh-keygen -q -t ed25519 -N "" -f $T/host-key
echo "$KEY" | sudo -u deck tee $T/authorized_keys >/dev/null
printf 'Port 2022\nHostKey /home/deck/.config/anchor-test/host-key\nAuthorizedKeysFile /home/deck/.config/anchor-test/authorized_keys\nPidFile none\nPasswordAuthentication no\nUsePAM no\nStrictModes no\nSubsystem sftp internal-sftp\n' \
    | sudo -u deck tee $T/sshd_config >/dev/null
printf '[Service]\nExecStart=/usr/bin/sshd -D -e -f /home/deck/.config/anchor-test/sshd_config\nRestart=always\nRestartSec=2\n' \
    | sudo -u deck tee $U/test-ssh.service >/dev/null
sudo -u deck ln -sf ../test-ssh.service $U/default.target.wants/test-ssh.service
sudo umount /mnt/home; sync
