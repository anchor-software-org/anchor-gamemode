# SteamOS test VM

`./steamvm` runs SteamOS in QEMU, booting into its real Game Mode. It shares this PC's GPU; the desktop keeps its GPU
and monitor. The VM's window can be watched and clicked like any other.

```bash
steamvm start              # turn it on and wait for Game Mode
steamvm test               # check screen capture and input, as Anchor needs them
steamvm shot out.png       # save what Game Mode shows
steamvm click 900 600      # click
steamvm key down enter     # press keys
steamvm anchor             # install the last Anchor build, as a Steam Deck owner would
steamvm phone move 0.5 0.9 click wait 1   # act as a phone, and save what it sees in phone.png
steamvm push FILE          # copy a file in
steamvm run ./FILE         # run it as the deck user; without a command, opens a shell
steamvm log                # when something is wrong
steamvm reset              # go back to the saved state
steamvm save               # make the current state the saved one
steamvm install --yes      # install SteamOS again
steamvm stop
```

Clicks and keys go through Gamescope's libei socket and pictures come from its PipeWire stream, the same way Anchor
would do it.

## Working on it

The shared code is in the main Anchor repo, expected in `../anchor-gamemode-app`; set `ANCHOR_SOURCE` to use another checkout
for the build container and the stand-in phone.

```bash
scripts/build.sh test && steamvm anchor         # build and install
cargo build --example phone                     # in anchor-core, once
steamvm phone text 'hello' key 40 wait 1        # keys are USB HID numbers; 40 is Enter
```

The stand-in phone pairs by itself the first time. It reaches the VM on UDP port 5127 of this PC.

## Use a real phone or tablet

```sh
cargo build --example announce                  # in anchor-desktop, once
anchor quit                                     # the phone app always uses port 5027, so this PC's Anchor must be closed
steamvm share                                   # until Ctrl+C; anyone on the network can ask to pair meanwhile
steamvm run .local/bin/anchor-gamemode pair approve      # after picking "steamdeck" in the app
```

## Good to know

- The deck user can use `sudo` without a password. Its password is `anchor-test`. SSH only listens on this PC.
- `vm/disk` holds everything the VM needs and must stay on an NVMe drive. On the hard drive, Steam took minutes to start.
- The recovery image in `vm/disk` is Valve's 3.8.14, changed to let `vm/disk/ssh-key` in. To make it again from Valve's
  download: convert it to qcow2, boot it, add the key to `~/.ssh/authorized_keys` and run
  `sudo systemctl enable --now sshd`.
- SteamOS has two system copies, A and B, and boots B. Changes to `/etc` only reach the copy that is running.
- The GPU has no video encoder and the VM is behind NAT, so encoding speed needs a real device, and phones only find it during `steamvm share`.
