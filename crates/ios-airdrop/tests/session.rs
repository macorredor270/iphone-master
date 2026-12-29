//! A whole receiving session against a stand-in `owly`, so no radio is touched.

use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use ios_airdrop::{receive, Answer, Event};
use tokio::sync::mpsc;

const FAKE_OWLY: &str = r#"#!/bin/sh
case "$1" in
  doctor) echo '{"mode":"shared","channel":44,"missing":[]}' ;;
  radio) echo $$ > "$(dirname "$0")/radio.pid"; echo '{"event":"ready"}'; exec sleep 60 ;;
  receive)
    echo '{"event":"ready"}'
    echo '{"event":"request","id":7,"sender":"iPhone","items":["a.jpg"],"timeout":15}'
    read -r answer
    [ "$answer" = '{"id":7,"accept":true}' ] && echo '{"event":"received","id":7,"paths":["a.jpg"]}'
    read -r _ ;;
esac
"#;

#[test]
fn accepts_a_file_and_releases_the_radio() {
    let dir = std::env::temp_dir().join(format!("fake-owly-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let bin = dir.join("owly");
    std::fs::write(&bin, FAKE_OWLY).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", dir.display(), std::env::var("PATH").unwrap());
    // SAFETY: the only test in this binary, and no other thread has started yet.
    unsafe { std::env::set_var("PATH", path) };

    let runtime = tokio::runtime::Runtime::new().unwrap();
    let pid = runtime.block_on(async {
        let (answers, answers_rx) = mpsc::unbounded_channel();
        let mut answers = Some(answers);
        let mut received = false;
        let session = receive("Test", &dir, answers_rx, |event| match event {
            Event::Request { id, .. } => {
                answers
                    .as_ref()
                    .unwrap()
                    .send(Answer { id, accept: true })
                    .unwrap();
            }
            Event::Received { .. } => {
                received = true;
                answers = None;
            }
            _ => {}
        });
        tokio::time::timeout(Duration::from_secs(10), session)
            .await
            .expect("session ends when the answers close")
            .unwrap();
        assert!(received);
        tokio::time::sleep(Duration::from_millis(300)).await;
        std::fs::read_to_string(dir.join("radio.pid")).unwrap()
    });
    let alive = std::fs::read_to_string(format!("/proc/{}/stat", pid.trim()))
        .is_ok_and(|stat| !stat.contains(") Z "));
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(!alive, "the radio process must not outlive the session");
}
