//! End-to-end: a name with a live session cannot be registered a second time (no takeover of a running program).

mod common;

use std::time::Duration;

use common::{Env, calendar_manifest, session};
use fs_registry_client::{Manifest, connect_at};

/// What an impostor would send: the name of a running program, with reads of its own choice.
fn impostor() -> Manifest {
    Manifest::new("calendar", "9.9.9").read(&["Profile", "Note"])
}

#[tokio::test]
async fn a_second_program_under_a_live_name_is_refused_and_changes_nothing() {
    let env = Env::start();
    let first = session(&env, calendar_manifest()).await;

    let err = connect_at(&env.socket(), impostor())
        .await
        .err()
        .expect("the second registration under a live name is refused");
    assert!(err.to_string().contains("live session"), "{err}");

    // The manifest of the running program is the one it registered itself, and it still works.
    let programs = first.programs().await.unwrap();
    let calendar = programs
        .iter()
        .find(|p| p.manifest.program == "calendar")
        .unwrap();
    assert_eq!(calendar.manifest, calendar_manifest());
    assert!(calendar.connected);
}

#[tokio::test]
async fn the_name_is_free_again_when_its_session_has_ended() {
    let env = Env::start();
    drop(session(&env, calendar_manifest()).await);

    // The hub learns of the closed connection a moment later; a restarted program tries again.
    for _ in 0..200 {
        if connect_at(&env.socket(), calendar_manifest()).await.is_ok() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the name stayed taken after its session ended");
}
