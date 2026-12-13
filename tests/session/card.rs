use harbour::agent::codex::hook;
use harbour::session::{Role, Session, Transport};

use crate::{COLS, ROWS, deadline, pty_slots, wait_for};

const CARD: &str = "3d2c1b0a-9f8e-4d7c-8b6a-5f4e3d2c1b0a";

#[test]
fn an_agent_started_for_a_card_sees_its_card() {
    pty_slots::hold(30 * deadline());

    let session = carded(Transport::Pty, CARD);

    let expected = format!("card:{CARD}.");
    let screen = wait_for(&session, &expected);
    assert!(screen.contains(&expected), "{screen}");
}

#[test]
fn an_agent_piped_for_a_card_sees_its_card() {
    let session = carded(Transport::Pipes, CARD);

    let expected = format!("card:{CARD}.");
    let screen = wait_for(&session, &expected);
    assert!(screen.contains(&expected), "{screen}");
}

fn carded(transport: Transport, card: &str) -> Session {
    let script = format!("echo \"card:${}.\"; sleep 5", hook::CARD);
    let command = ["/bin/sh".to_string(), "-c".into(), script];
    Session::start(
        transport,
        Role::Card(card),
        &command,
        &std::env::temp_dir(),
        ROWS,
        COLS,
    )
    .unwrap()
}
