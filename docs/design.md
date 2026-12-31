# Anchor Game Mode host — initial design

These are the original design notes, kept for background. The result differs: it runs Anchor's own startup code without a
window, as a user service, and asks about pairing with a KDE dialog in Desktop Mode. See the [README](../README.md).

## Goal

Run Anchor as a host on SteamOS Gaming Mode without requiring the full GPUI desktop application or Decky Loader. Keep Anchor's existing phone app, pairing/security model, and `anchor/2` network protocol. Add a small Linux host process that composes `anchor-core` with Gamescope-specific capture and input adapters.

Decky may later provide an optional controller-friendly Quick Access Menu (QAM) panel. It is not a runtime dependency.

## Installation UX requirement

The SteamOS install must feel simple to a normal Deck owner:

- one obvious download/action from Desktop Mode, then return to Gaming Mode;
- no terminal commands, root password, manual systemd setup, or editing SteamOS system files;
- Decky is optional, not a prerequisite;
- installation sets up the user-level host service and a way to open settings/pairing approval;
- updates and uninstall are equally straightforward and leave user pairing data alone unless the user explicitly removes it.

Implementation mechanism (user installer, Flatpak, bundled app, or optional Decky package) is still open; validate it against SteamOS's read-only/atomic updates before choosing.

## Runtime shape

```text
Android Anchor
    │  existing Anchor protocol: QUIC / TLS 1.3, UDP 5027
    ▼
anchor-gamemode-host (ordinary Linux process, running as the deck user)
    ├─ anchor-core: identity, pairing, trusted peers, capabilities, protocol
    ├─ discovery: existing _anchor._udp mDNS advertisement
    ├─ capture adapter: Gamescope video source → existing screen stream/encoder
    ├─ input adapter: Anchor remote-input events → Gamescope EIS/libei
    └─ local control socket: status + pairing approval for a UI
            ▲
            └─ optional Decky QAM panel or small controller-friendly UI

Gamescope → DRM/KMS → Deck display / external display
```

Game Mode is a Linux session, not a sandbox that prevents user processes from running. The host can run beside Steam and the game. It must, however, discover and be allowed to connect to the active Gamescope/PipeWire/EIS endpoints; a background process should not assume it inherited the right graphical-session environment.

## Reuse from the existing Anchor repository

The protocol and core service should not be reimplemented. Relevant existing code:

- `../anchor/anchor-core`: `AnchorCore`, protocol-facing capability state, peer/session handles.
- `../anchor/anchor-desktop/src/main.rs`: current endpoint identity/configuration, core startup, discovery, and platform-worker wiring.
- `../anchor/anchor-desktop/src/platform/capabilities.rs`: capability selection and factories to extend or extract.
- `../anchor/anchor-desktop/src/platform/display_stream.rs`: screen stream lifecycle, encoding, and transmission.
- `../anchor/anchor-desktop/src/platform/input.rs`: consumption of typed `RemoteInputEvent`s.
- `../anchor/anchor-sdk/rust`: Anchor protocol/QUIC implementation.

The first implementation should reuse these pieces where practical, rather than fork protocol logic. If the desktop workers are too tied to GPUI/settings, extract the reusable host runtime into a small shared module or crate instead of copying it.

## Process and installation

- Build a small `anchor-gamemode-host` binary. It starts the Anchor host service without opening a desktop window.
- Install the binary and a user service under the user's home directory; do not modify `/usr` or require root for normal operation.
- Prefer `systemd --user` for supervision/restarts. Start it at user-session startup and let the host detect/retry platform adapters, or add a Gaming-Mode-only activation once the SteamOS session target is verified on real hardware.
- Keep an explicit single-instance rule so Desktop Mode and Game Mode cannot accidentally start two servers on UDP 5027 or race on the same identity/trust files.
- Preserve the existing identity and trusted-peer data if this host is intended to be the same Anchor desktop across modes. Confirm the storage/migration policy before implementation.

## Platform adapters

### Capture

Add a Gamescope capture implementation behind the existing capture-factory boundary. Its job is to obtain frames from the Gamescope/PipeWire source and hand frames to Anchor's existing screen-stream worker. Do not invent a new video wire format for the phone.

Initial scope: mirror the current Gamescope output. Do not attempt to create a virtual monitor. Report screen capability unavailable when the source cannot be opened, is busy, or has an unsupported format.

### Input

Add an input backend that consumes the existing `RemoteInputEvent` variants and sends supported pointer/keyboard events through Gamescope's EIS/libei endpoint. Advertise only event types the adapter actually supports. Handle disconnect/reconnect and release held buttons/keys on failure.

### Other desktop features

Start with the capabilities that can be supported safely in Gaming Mode. Clipboard, camera, media, Bluetooth audio, notification, and SMS integrations are independent and can be added later; they should not block an initial screen/input host. Any capability that is not backed by a working implementation must not be advertised.

## Local UI/control and pairing

A background host still needs user-visible pairing approval. Add a narrow local control API, preferably a Unix socket under the user's runtime directory with same-UID peer checking. It should expose only what the UI needs, initially:

- host status and capability readiness;
- pending pairing request details;
- explicit approve/reject actions;
- start/stop only if service management is not handled by systemd.

Never auto-approve pairing. The UI can be an optional Decky panel; a standalone controller-friendly setup screen or command-line approval flow can serve users without Decky. Keep this local control channel separate from the Anchor network protocol.

## MVP milestones

1. **Headless protocol host:** start `anchor-core`, persist identity/trusted peers, advertise/discover on LAN, and pair with the existing Android app. No capture/input yet.
2. **Gamescope input:** connect to EIS/libei and verify touch, keyboard, buttons, scrolling, and cleanup after disconnect.
3. **Gamescope screen stream:** consume the video source, convert to Anchor's existing frame/encoder path, and verify latency, output sizing, overlays, and contention with Steam recording/Remote Play.
4. **User interaction:** pairing approval and status through a local control API; optional Decky QAM UI.
5. **Session lifecycle:** test boot, suspend/resume, Game Mode ↔ Desktop Mode switching, service restart, and SteamOS update behavior on hardware.

## Open questions / risks

- Exact discovery and permissions for the active Gamescope PipeWire source and EIS socket on current SteamOS builds.
- Whether Gamescope permits another capture consumer while Steam recording/Remote Play is using the source; how to present a useful busy state.
- Whether capture contains the complete composited output (Steam UI/overlays) or only a game plane, and whether composition must be requested.
- Coordinate mapping, screen rotation, output size changes, and relative-vs-absolute input semantics.
- The right SteamOS user-service activation point; avoid depending on an undocumented target until checked against a Deck/Steam Machine.
- Pairing UI for users without Decky and same-device identity behavior when Desktop Mode Anchor is also installed.

## Non-goals for the first version

- Changes to Anchor's protobuf schemas, QUIC/TLS security, or Android app.
- Making Decky mandatory.
- Virtual-display creation.
- Replacing SteamOS/Gamescope components or requiring root/system-image changes.
- Claiming full SteamOS support based only on nested Gamescope tests; final capture/input validation needs a real Gaming Mode session.

## Test VM (working since 2026-12-30)

SteamOS 3.8.14 runs in QEMU and boots into its real Game Mode session, sharing this PC's RX 6500 XT without passthrough.
`./steamvm start` turns it on; see [`vm/README.md`](../vm/README.md). It lives on the main NVMe drive,
as Steam takes minutes to start from a hard drive.

### Proven in the VM, as the normal `deck` user, without Decky or changes to SteamOS

- **Capture:** Gamescope offers a PipeWire video source named `gamescope`, in NV12 and BGRx at the full output size, with
  and without DMA-BUF. Frames arrive only when the picture changes.
- **Input:** `$XDG_RUNTIME_DIR/gamescope-0-ei` accepts a libei sender directly, with no portal prompt. It offers absolute
  and relative pointer, buttons, scroll and keyboard, but no touch. A click and arrow keys worked in Steam's setup.
- **Starting:** a `systemd --user` service in `~/.config/systemd/user` starts at boot, next to Game Mode.
- `libei.so.1` and `libpipewire-0.3.so.0` come with SteamOS, with glibc 2.41.

### Not proven

- Microphone, camera and texts from the real Android app. The other features work with it on a tablet.
- Approving a phone without a terminal, and installing by double-clicking.
- Hardware video encoding: the RX 6500 XT has no encoder, so this needs a Steam Deck.
- Finding the phone on the network: the VM is behind NAT, which mDNS doesn't cross.
- Capture while Steam records or streams, capture during games, suspend, and switching to Desktop Mode and back.

### References

- [Valve Gamescope source and docs](https://github.com/ValveSoftware/gamescope)
- [SteamOS-Headless project](https://github.com/dlommm/steamos-headless)
- [Nested Steam Game Mode launcher](https://github.com/xXJSONDeruloXx/nested-gamemode)
- [Valve SteamOS recovery/download and support](https://help.steampowered.com/en/faqs/view/65B4-2AA3-5F37-4227)
