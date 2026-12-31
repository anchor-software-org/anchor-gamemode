//! Asks in Desktop Mode whether a device may pair, with KDE's own dialogs.

use std::{collections::VecDeque, process::Stdio};

use anchor_sdk::{IncomingPairingInfo, PeerEvent, PeersHandle};
use tokio::{
    process::Command,
    sync::broadcast::{Receiver, error::RecvError},
};

const DIALOG: &str = "kdialog";

pub async fn ask(peers: PeersHandle) {
    let events = peers.subscribe();
    ask_with(DIALOG, events, async |device, accept| {
        let name = &device.display_name;
        match peers.respond_to_pairing(device.pairing_id, accept).await {
            Ok(_) if accept => tell(&format!("Paired with {name}. You can go back to Gaming Mode.")),
            Ok(_) => {}
            Err(e) => eprintln!("[anchor] {name} is no longer waiting to pair: {e}"),
        }
    })
    .await;
}

/// Asks about one device at a time. `answer` is only called when the user chose a button.
async fn ask_with(
    dialog: &str,
    mut events: Receiver<PeerEvent>,
    mut answer: impl AsyncFnMut(&IncomingPairingInfo, bool),
) {
    let mut waiting = VecDeque::new();
    loop {
        let Some(device) = waiting.pop_front() else {
            if !follow(&mut events, &mut waiting).await {
                return;
            }
            continue;
        };
        let mut question = match question(dialog, &device).spawn() {
            Ok(question) => question,
            Err(e) => {
                eprintln!("[anchor] can't show the pairing question: {e}");
                continue;
            }
        };
        waiting.push_front(device);
        loop {
            let shown = waiting[0].pairing_id;
            tokio::select! {
                status = question.wait() => {
                    let device = waiting.pop_front().expect("the device asked about");
                    // Anything but a button, such as a crash, isn't an answer.
                    match status.ok().and_then(|s| s.code()) {
                        Some(0) => answer(&device, true).await,
                        Some(1) => answer(&device, false).await,
                        _ => eprintln!("[anchor] the pairing question for {} wasn't answered", device.display_name),
                    }
                    break;
                }
                open = follow(&mut events, &mut waiting) => {
                    if !open {
                        return;
                    }
                    // Dropping the question closes it.
                    if waiting.front().map(|d| d.pairing_id) != Some(shown) {
                        break;
                    }
                }
            }
        }
    }
}

/// Waits for an event and updates who is waiting. Returns false when Anchor is closing.
async fn follow(events: &mut Receiver<PeerEvent>, waiting: &mut VecDeque<IncomingPairingInfo>) -> bool {
    match events.recv().await {
        Ok(PeerEvent::PairingRequested(device)) => {
            // A device that asks again has a new number.
            waiting.retain(|w| w.peer_id != device.peer_id);
            waiting.push_back(device);
        }
        Ok(PeerEvent::PairingWithdrawn { pairing_id }) => waiting.retain(|w| w.pairing_id != pairing_id),
        Err(RecvError::Closed) => return false,
        _ => {}
    }
    true
}

fn question(dialog: &str, device: &IncomingPairingInfo) -> Command {
    let text = format!(
        "<h3>{} wants to pair</h3><h1>{}</h1>Approve only if the device shows this same number.",
        escape(&device.display_name),
        escape(&device.number),
    );
    let mut command = Command::new(dialog);
    command
        .args(["--title", "Anchor", "--yes-label", "Approve", "--no-label", "Reject", "--yesno", &text])
        .stdin(Stdio::null())
        .kill_on_drop(true);
    command
}

fn tell(text: &str) {
    let shown = Command::new(DIALOG)
        .args(["--title", "Anchor", "--passivepopup", &escape(text), "10"])
        .stdin(Stdio::null())
        .spawn();
    if let Err(e) = shown {
        eprintln!("[anchor] can't show \"{text}\": {e}");
    }
}

/// Names come from the other device, and dialogs treat text as HTML.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf, time::Duration};

    use anchor_sdk::PeerId;
    use tokio::{sync::broadcast, time::timeout};

    use super::*;

    fn request(pairing_id: u64, peer: u8) -> PeerEvent {
        PeerEvent::PairingRequested(IncomingPairingInfo {
            pairing_id,
            peer_id: PeerId([peer; 32]),
            display_name: format!("Phone <{peer}>"),
            device_kind: 0,
            certificate_fingerprint: [peer; 32],
            number: format!("{pairing_id:06}"),
            transcript_hash: [0; 32],
            remote_addr: None,
        })
    }

    /// A dialog that does what the file named after the number says.
    fn dialog(dir: &tempfile::TempDir) -> PathBuf {
        let path = dir.path().join("dialog");
        let script = "#!/bin/sh\ncd \"$(dirname \"$0\")\"\nfor last; do :; done\n\
            n=$(echo \"$last\" | grep -o '[0-9]\\{6\\}')\necho \"$last\" > \"shown$n\"\n\
            while [ ! -s \"answer$n\" ]; do sleep 0.02; done\nexit \"$(cat \"answer$n\")\"\n";
        fs::write(&path, script).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[tokio::test]
    async fn only_a_button_answers_a_waiting_device() {
        let dir = tempfile::tempdir().unwrap();
        let program = dialog(&dir);
        let (sender, rx) = broadcast::channel(16);
        let (answers_tx, mut answers) = tokio::sync::mpsc::unbounded_channel();
        let asking = ask_with(program.to_str().unwrap(), rx, async |d, accept| {
            answers_tx.send((d.pairing_id, accept)).unwrap();
        });
        let shown = async |id: u64| {
            let file = dir.path().join(format!("shown{id:06}"));
            timeout(Duration::from_secs(5), async {
                while fs::read_to_string(&file).unwrap_or_default().is_empty() {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            })
            .await
            .unwrap_or_else(|_| panic!("{id} was never shown"));
            fs::read_to_string(file).unwrap()
        };
        let press = |id: u64, code: &str| fs::write(dir.path().join(format!("answer{id:06}")), code).unwrap();

        let devices = async {
            let events = sender;
            events.send(request(1, 1)).unwrap();
            assert!(shown(1).await.contains("Phone &lt;1&gt;"));
            press(1, "0");
            assert_eq!(answers.recv().await, Some((1, true)));

            // The same device asks again, so the old number must go away unanswered.
            events.send(request(2, 1)).unwrap();
            shown(2).await;
            events.send(request(3, 1)).unwrap();
            shown(3).await;
            press(2, "0");

            // Another device waits its turn, and one that gives up is never asked about.
            events.send(request(4, 2)).unwrap();
            events.send(request(5, 3)).unwrap();
            events.send(PeerEvent::PairingWithdrawn { pairing_id: 4 }).unwrap();
            press(3, "1");
            assert_eq!(answers.recv().await, Some((3, false)));

            // A dialog that breaks answers nothing.
            shown(5).await;
            press(5, "134");
            events.send(request(6, 4)).unwrap();
            shown(6).await;
            press(6, "0");
            assert_eq!(answers.recv().await, Some((6, true)));
            assert!(!dir.path().join("shown000004").exists());

            drop(events);
        };
        timeout(Duration::from_secs(20), async { tokio::join!(asking, devices) }).await.unwrap();
    }
}
