//! Runs a file transfer window over the peer's open remote session, so the peer sees one connection.

use super::{Data, Interface};
use crate::ui_session_interface::{InvokeUiSession, Session};
use base::message_proto::*;
use hbb_common::{
    rendezvous_proto::ConnType,
    tokio::{
        self,
        sync::mpsc::UnboundedReceiver,
        time::{sleep, Duration, Instant},
    },
};
use std::{collections::HashSet, sync::atomic::Ordering};

/// Set in `PeerInfo::platform_additions` by a peer that serves files on a remote session.
pub const PLATFORM_ADDITION: &str = "file_transfer_in_session";

// Covers a remote session that is reconnecting at the same time as its file window.
const SESSION_WAIT: Duration = Duration::from_secs(10);

/// Returns `false` if the file window needs a connection of its own.
pub async fn run<T: InvokeUiSession>(
    files: &Session<T>,
    receiver: &mut UnboundedReceiver<Data>,
    round: u32,
) -> bool {
    let id = files.get_id();
    let deadline = Instant::now() + SESSION_WAIT;
    let (main, sender, pi) = loop {
        let Some(main) = files.remote_session(&id) else {
            return false;
        };
        let connected = main.connection_round_state.lock().unwrap().is_connected();
        let pi = main.lc.read().unwrap().peer_info.clone();
        let sender = main.sender.read().unwrap().clone();
        if let (true, Some(pi), Some(sender)) = (connected, pi, sender) {
            if !is_supported(&pi.platform_additions) {
                return false;
            }
            break (main, sender, pi);
        }
        if Instant::now() >= deadline {
            return false;
        }
        tokio::select! {
            data = receiver.recv() => if matches!(data, Some(Data::Close) | None) {
                return true;
            },
            _ = sleep(Duration::from_millis(200)) => {}
        }
    };

    {
        let mut state = files.connection_round_state.lock().unwrap();
        if state.is_round_gt(round) {
            return true;
        }
        state.set_connected();
    }
    main.set_file_window(Some(files.ui_handler.clone()));
    files.lc.write().unwrap().peer_info = Some(pi.clone());
    files.set_peer_info(&pi);
    files.close_success();
    files.on_connected(ConnType::FILE_TRANSFER);
    // A file connection is sent the home directory at login.
    sender.send(Data::Message(read_home_dir())).ok();
    if files.reconnect_count.load(Ordering::SeqCst) > 0 {
        files.load_last_jobs();
    }

    let mut jobs = HashSet::new();
    let session_ended = loop {
        tokio::select! {
            data = receiver.recv() => match data {
                Some(Data::Close) | None => break false,
                Some(data) => {
                    if let Data::SendFiles((id, ..)) | Data::AddJob((id, ..)) = &data {
                        jobs.insert(*id);
                    }
                    if is_file_request(&data) {
                        sender.send(data).ok();
                    }
                }
            },
            _ = sender.closed() => break true,
        }
    };
    if !session_ended {
        for id in jobs {
            sender.send(Data::CancelJob(id)).ok();
        }
    }
    // A newer round of this window may already be attached.
    if !files
        .connection_round_state
        .lock()
        .unwrap()
        .set_disconnected(round)
    {
        return true;
    }
    main.set_file_window(None);
    if session_ended {
        if files.remote_session(&id).is_none() {
            files.msgbox(
                "error",
                "Connection closed",
                "The remote session was closed.",
                "",
            );
        } else if !main
            .connection_round_state
            .lock()
            .unwrap()
            .is_disconnected()
        {
            // Reconnecting without an error. Otherwise this window was shown the session's error.
            files.msgbox("error", "Connection Error", "Reset by the peer", "");
        }
    }
    true
}

fn is_supported(platform_additions: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(platform_additions)
        .map_or(false, |v| v[PLATFORM_ADDITION] == true)
}

fn read_home_dir() -> Message {
    let mut action = FileAction::new();
    action.set_read_dir(ReadDir::new());
    let mut msg = Message::new();
    msg.set_file_action(action);
    msg
}

// Everything else a window can send is about the session itself, which is not this window's.
fn is_file_request(data: &Data) -> bool {
    match data {
        Data::SendFiles(_)
        | Data::AddJob(_)
        | Data::ResumeJob(_)
        | Data::CancelJob(_)
        | Data::SetConfirmOverrideFile(_)
        | Data::ConfirmDeleteFiles(_)
        | Data::SetNoConfirm(_)
        | Data::RemoveDirAll(_)
        | Data::RemoveDir(_)
        | Data::RemoveFile(_)
        | Data::CreateDir(_)
        | Data::RenameFile(_) => true,
        Data::Message(msg) => matches!(msg.union, Some(message::Union::FileAction(_))),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_peers_that_say_so_share_the_session() {
        assert!(is_supported(r#"{"file_transfer_in_session":true}"#));
        assert!(!is_supported(r#"{"file_transfer_in_session":false}"#));
        assert!(!is_supported(r#"{"is_installed":true}"#));
        assert!(!is_supported(""));
    }

    #[test]
    fn closing_the_file_window_never_reaches_the_session() {
        assert!(is_file_request(&Data::Message(read_home_dir())));
        assert!(is_file_request(&Data::CancelJob(1)));
        assert!(!is_file_request(&Data::Close));
        assert!(!is_file_request(&Data::Message(Message::new())));
    }
}
