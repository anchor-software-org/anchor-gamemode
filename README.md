# Anchor for Steam Deck

Connect your Android phone or tablet to your Steam Deck, right in Gaming Mode.

This is the Steam Deck version of [Anchor](https://github.com/anchor-software-org/anchor). It uses the same phone app.

> **Beta.** It has only been tested in a SteamOS virtual machine, not on a real Steam Deck. Please
> [tell us](https://github.com/anchor-software-org/anchor-gamemode/issues) how it goes.

## What you can do

| Feature | What it does |
| --- | --- |
| **Stream the screen** | See Gaming Mode on your phone or tablet. |
| **Control the Deck** | Use your phone as a touchscreen, touchpad and keyboard. |
| **Get notifications** | See the Deck's notifications on your phone. |
| **Share the clipboard and files** | Copy text or send files in either direction. |
| **Play sound on your phone** | Listen to the Deck through your phone, and control what's playing. |
| **Run commands** | Start your saved commands from your phone. |

Your devices connect directly to each other, and the connection is encrypted. There is no account, and you don't need
Decky Loader.

## Install

You need a phone or tablet with Android 11 or newer, on the same network as the Deck.

> **You need Anchor 2.4.0 or newer on your phone.** Older versions show the wrong number when pairing. If F-Droid doesn't
> have 2.4.0 yet, wait for it before you pair.

1. Install Anchor on your phone from [F-Droid](https://f-droid.org/packages/com.anchor.software/).
2. On the Deck, press the **Steam** button, then choose **Power** > **Switch to Desktop**.
3. Download **Install Anchor** from the [releases page](https://github.com/anchor-software-org/anchor-gamemode/releases) and double-click it. If SteamOS asks, press **Continue**.

   <img src="docs/images/install.png" alt="SteamOS asks before it starts Install Anchor" width="600">

4. Open Anchor on your phone and tap your Deck.
5. Anchor asks on the Deck whether to pair. If both screens show the same number, press **They match** on your phone and **Approve** on the Deck.

   <img src="docs/images/pair.png" alt="The Deck shows the pairing number, with Approve and Reject" width="600">

6. Double-click **Return to Gaming Mode**.

You only pair once. After that, your phone connects whenever the Deck is on.

It installs into your home folder. It doesn't change SteamOS or need an admin password.

**Update:** download the newer **Install Anchor** and run it.

**Remove:** in Desktop Mode, open Konsole and run `~/.local/bin/anchor-gamemode uninstall`. Your paired devices are kept.

## Known limits

- To pair another phone, switch to Desktop Mode again.
- In Desktop Mode, the screen can't be streamed.
- Don't use it together with the normal Anchor for Linux on the same Deck. Only one of them can run.
- Notifications from your phone don't show up in Gaming Mode yet.
- Streaming during a game, sleep and wake, the microphone and the camera haven't been tested.

## How it works

Anchor runs in the background as a normal user service.

```text
Phone  <-- encrypted connection -->  Anchor on the Deck
                                       |-- screen: Gamescope's PipeWire video
                                       |-- input:  Gamescope's input socket
                                       `-- sound, clipboard, files, notifications
```

The connection, pairing and streaming code comes from the main Anchor repo. This repo holds what is specific to SteamOS:
the background service, the installer and the test machine.

## Develop

`steamvm` runs the real SteamOS and its Gaming Mode in a virtual machine, so you don't need a Deck to work on this.

```bash
./steamvm start    # turn it on
scripts/build.sh test   # build it, in a container
./steamvm anchor   # install your build
./steamvm test     # check screen capture and input
./steamvm share    # let a real phone on your network connect
```

It needs Anchor's `feat/gamemode-2.4` branch next to this repo:

```bash
git clone --branch feat/gamemode-2.4 https://github.com/anchor-software-org/anchor ../anchor-gamemode-app
```

See [the test machine](vm/README.md) for setup, and [the design notes](docs/design.md) for background.

## License

[GPL-3.0](LICENSE), like Anchor.
