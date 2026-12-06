//! Google Meet tiles as Hex's browser extension reads them from the page
//! (`extensions/meet-speakers`), for a browser whose web content macOS
//! Accessibility can't reach (Helium).
//!
//! The extension sends the call's tiles over Chromium native messaging to
//! `hex meet-bridge`, already shaped as Accessibility nodes, and the bridge
//! keeps the latest message in one file. The speaker reader takes that file
//! in place of an Accessibility look while it is fresh, and the Meet adapter
//! reads it as it reads any look. The file holds participants' names: it is
//! the user's own (0600) and the bridge removes it when the browser
//! disconnects.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use color_eyre::eyre::{Result, bail};

use crate::accessibility::tree::{Node, Snapshot};

/// The largest message Chromium sends a native host.
const MAX_MESSAGE: usize = 1024 * 1024;
/// How old the latest tiles may be and still stand for the call. The
/// extension sends at least once a second while a call page is open.
const FRESH: Duration = Duration::from_secs(3);

fn path() -> Option<PathBuf> {
    Some(
        crate::app_paths::support_dir()
            .ok()?
            .join("meet-tiles.json"),
    )
}

/// The tiles the extension sent last, as a look of one window, while they
/// are fresh.
pub(super) fn fresh() -> Option<Snapshot> {
    let path = path()?;
    if !is_fresh(std::fs::metadata(&path).ok()?.modified().ok()?) {
        return None;
    }
    snapshot(&std::fs::read(path).ok()?)
}

fn snapshot(message: &[u8]) -> Option<Snapshot> {
    let windows: Vec<Node> = serde_json::from_slice(message).ok()?;
    Some(Snapshot {
        windows,
        ..Default::default()
    })
}

/// `hex meet-bridge`: Chromium's native messaging host for the extension.
/// Reads length-prefixed messages from stdin until the browser disconnects,
/// keeping each well-formed one as the latest tiles.
pub fn run() -> Result<()> {
    let Some(path) = path() else {
        bail!("application data directory is unavailable");
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let partial = path.with_extension("json.partial");
    let mut stdin = std::io::stdin().lock();
    let result = loop {
        let mut length = [0_u8; 4];
        if stdin.read_exact(&mut length).is_err() {
            break Ok(());
        }
        let length = u32::from_ne_bytes(length) as usize;
        if length > MAX_MESSAGE {
            break Err(color_eyre::eyre::eyre!(
                "message of {length} bytes is too large"
            ));
        }
        let mut message = vec![0_u8; length];
        if let Err(error) = stdin.read_exact(&mut message) {
            break Err(error.into());
        }
        if snapshot(&message).is_none() {
            continue;
        }
        if let Err(error) =
            write_private(&partial, &message).and_then(|()| std::fs::rename(&partial, &path))
        {
            break Err(error.into());
        }
    };
    let _ = std::fs::remove_file(&path);
    result
}

fn write_private(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)
}

fn is_fresh(time: SystemTime) -> bool {
    time.elapsed().is_ok_and(|age| age <= FRESH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_of_nodes_is_a_look_of_its_windows() {
        let message = br#"[{"role":"AXWindow","children":[{"dom_classes":["dkjMxf","iPFm3e"],"children":[{"dom_classes":["XEazBc"],"children":[{"role":"AXStaticText","value":"Ana"}]}]}]}]"#;
        let look = snapshot(message).unwrap();
        assert_eq!(look.windows.len(), 1);
        assert_eq!(
            look.windows[0].children[0].dom_classes,
            ["dkjMxf", "iPFm3e"]
        );
        assert!(look.cut_short.is_empty());
    }

    #[test]
    fn anything_but_a_list_of_nodes_is_no_look() {
        for message in [&b""[..], b"{}", b"null", b"[1]", b"not json"] {
            assert!(snapshot(message).is_none(), "{message:?}");
        }
    }

    #[test]
    fn tiles_go_stale_after_a_few_seconds() {
        assert!(is_fresh(SystemTime::now()));
        assert!(!is_fresh(
            SystemTime::now() - FRESH - Duration::from_secs(1)
        ));
    }
}
