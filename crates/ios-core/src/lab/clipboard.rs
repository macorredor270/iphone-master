//! One clipboard for the phone and this computer (Wayland), for text and images.

use std::process::Stdio;

use idevice::core_device::{DataInclusionPolicy, PasteboardServiceClient, PasteboardSnapshot};
use idevice::ReadWrite;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;

use super::{done, failed, Emit, Input, Result, Tunnel};
use crate::IosError;

const BOARD: &str = "general";
/// Larger contents stay where they were copied.
const MAX: usize = 32 << 20;

/// What password managers add so that nothing keeps a copy.
const SECRET: &str = "x-kde-passwordManagerHint";

/// (UTI on the phone, MIME type here)
const IMAGES: [(&str, &str); 3] = [
    ("public.png", "image/png"),
    ("public.jpeg", "image/jpeg"),
    ("public.tiff", "image/tiff"),
];

type Pasteboard = PasteboardServiceClient<Box<dyn ReadWrite>>;

#[derive(Clone, Debug, PartialEq)]
enum Content {
    Text(String),
    Image(&'static str, Vec<u8>),
}

impl Content {
    fn from_phone(board: &PasteboardSnapshot) -> Option<Self> {
        if let Some((uti, bytes)) = board.image() {
            let (uti, _) = IMAGES.into_iter().find(|(u, _)| *u == uti)?;
            return Some(Self::Image(uti, bytes));
        }
        board.text().filter(|t| !t.is_empty()).map(Self::Text)
    }

    fn len(&self) -> usize {
        match self {
            Self::Text(text) => text.len(),
            Self::Image(_, bytes) => bytes.len(),
        }
    }

    fn report(&self, from: &str) -> Value {
        match self {
            Self::Text(text) => {
                json!({ "from": from, "text": text.chars().take(300).collect::<String>() })
            }
            Self::Image(_, bytes) => {
                json!({ "from": from, "text": format!("Imagen · {} KB", bytes.len() / 1024) })
            }
        }
    }
}

fn local(e: std::io::Error) -> IosError {
    IosError::Protocol(format!("Portapapeles de este equipo: {e}"))
}

async fn paste(args: &[&str]) -> Result<Vec<u8>> {
    let out = Command::new("wl-paste").args(args).output().await;
    Ok(out.map_err(local)?.stdout)
}

async fn read_here() -> Result<Option<Content>> {
    let types = String::from_utf8_lossy(&paste(&["--list-types"]).await?).into_owned();
    let has = |wanted: &str| types.lines().any(|t| t == wanted);
    if has(SECRET) {
        return Ok(None);
    }
    for (uti, mime) in IMAGES {
        if has(mime) {
            let bytes = paste(&["--no-newline", "--type", mime]).await?;
            return Ok(Some(Content::Image(uti, bytes)));
        }
    }
    if !types.lines().any(|t| t.starts_with("text/plain")) {
        return Ok(None);
    }
    let text = paste(&["--no-newline", "--type", "text"]).await?;
    Ok(String::from_utf8(text)
        .ok()
        .filter(|t| !t.is_empty())
        .map(Content::Text))
}

async fn write_here(content: &Content) -> Result<()> {
    let (mime, bytes) = match content {
        Content::Text(text) => ("text/plain;charset=utf-8", text.as_bytes()),
        Content::Image(uti, bytes) => {
            let mime = IMAGES.iter().find(|(u, _)| u == uti).map(|(_, m)| *m);
            (mime.unwrap_or("image/png"), bytes.as_slice())
        }
    };
    let mut child = Command::new("wl-copy")
        .args(["--type", mime])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(local)?;
    let mut stdin = child.stdin.take().expect("stdin is piped");
    stdin.write_all(bytes).await.map_err(local)?;
    drop(stdin);
    child.wait().await.map_err(local)?;
    Ok(())
}

/// Runs until `input` closes. Nothing is copied until something changes on either side.
pub async fn share(udid: &str, input: &mut Input, emit: Emit<'_>) -> Result<Value> {
    let failed = failed("Portapapeles del iPhone");
    let mut tunnel = Tunnel::open(udid).await?;
    let mut phone: Pasteboard = tunnel.connect().await?;
    let mut last = Content::from_phone(&phone.get(BOARD).await.map_err(&failed)?);

    // Pushes arrive on a connection of their own, so they never mix with replies.
    let mut pushes: Pasteboard = tunnel.connect().await?;
    pushes
        .set_change_notifications(true, BOARD, Some(DataInclusionPolicy::AllResolved))
        .await
        .map_err(&failed)?;
    let (push_tx, mut push_rx) = tokio::sync::mpsc::channel(8);
    let mut listener = tokio::task::JoinSet::new();
    listener.spawn(async move {
        loop {
            let push = pushes.recv_push().await;
            let ended = push.is_err();
            if push_tx.send(push).await.is_err() || ended {
                return;
            }
        }
    });

    let mut watcher = Command::new("wl-paste")
        .args(["--watch", "echo"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(local)?;
    let mut changes = BufReader::new(watcher.stdout.take().expect("stdout is piped")).lines();
    // The first line is what was already there, which must not replace the phone's.
    let mut here = read_here().await?;
    emit(json!({ "message": "Portapapeles compartido" }));

    loop {
        tokio::select! {
            order = input.recv() => if order.is_none() { return Ok(done()) },
            push = push_rx.recv() => {
                let push = push.ok_or(IosError::NoDevice)?.map_err(&failed)?;
                let Some(content) = Content::from_phone(&push) else { continue };
                if last.as_ref() == Some(&content) || content.len() > MAX {
                    continue;
                }
                write_here(&content).await?;
                emit(content.report("iPhone"));
                here = Some(content.clone());
                last = Some(content);
            }
            line = changes.next_line() => {
                if line.map_err(local)?.is_none() {
                    return Err(IosError::Protocol("wl-paste dejó de vigilar".into()));
                }
                let Some(content) = read_here().await? else { continue };
                if here.as_ref() == Some(&content) || content.len() > MAX {
                    continue;
                }
                match &content {
                    Content::Text(text) => phone.set_text(text, BOARD).await,
                    Content::Image(uti, bytes) => phone.set_image(bytes, uti, BOARD).await,
                }
                .map_err(&failed)?;
                emit(content.report("Este equipo"));
                last = Some(content.clone());
                here = Some(content);
            }
        }
    }
}
