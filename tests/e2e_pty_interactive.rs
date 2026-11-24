mod common;

use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use tempfile::tempdir;

fn run_in_pty(args: &[&str], prompts_and_replies: &[(&str, &str)]) -> (u32, String) {
    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(PtySize {
            rows: 24,
            cols: 120,
            pixel_width: 0,
            pixel_height: 0,
        })
        .expect("open PTY");

    let mut cmd = CommandBuilder::new(env!("CARGO_BIN_EXE_stl23mf"));
    for arg in args {
        cmd.arg(arg);
    }

    let mut child = pair.slave.spawn_command(cmd).expect("spawn stl23mf in PTY");
    // Drop slave in parent immediately so master reader observes EOF on child exit
    drop(pair.slave);

    let mut reader = pair.master.try_clone_reader().expect("clone PTY reader");
    let mut writer = pair.master.take_writer().expect("take PTY writer");

    let buffer = Arc::new(Mutex::new(String::new()));
    let reader_buf = Arc::clone(&buffer);
    let reader_handle = std::thread::spawn(move || {
        let mut chunk = [0u8; 1024];
        loop {
            match reader.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    let text = String::from_utf8_lossy(&chunk[..n]);
                    if let Ok(mut guard) = reader_buf.lock() {
                        guard.push_str(&text);
                    }
                }
                Err(_) => break,
            }
        }
    });

    let deadline = Instant::now() + Duration::from_secs(15);
    let mut step_idx = 0usize;
    let mut search_from = 0usize;

    loop {
        if Instant::now() > deadline {
            let _ = child.kill();
            let snapshot = buffer.lock().map(|g| g.clone()).unwrap_or_default();
            panic!(
                "PTY test timed out at step {} ({:?}). Output so far:\n{}",
                step_idx,
                prompts_and_replies.get(step_idx),
                snapshot
            );
        }

        if step_idx < prompts_and_replies.len() {
            let (expected_prompt, reply) = prompts_and_replies[step_idx];
            let matched = {
                let guard = buffer.lock().unwrap();
                if guard[search_from..].contains(expected_prompt) {
                    Some(guard.len())
                } else {
                    None
                }
            };
            if let Some(new_len) = matched {
                writer
                    .write_all(reply.as_bytes())
                    .expect("write reply to PTY");
                writer.flush().expect("flush PTY writer");
                search_from = new_len;
                step_idx += 1;
            }
        }

        if let Some(status) = child.try_wait().expect("poll child status") {
            let _ = reader_handle.join();
            let full_output = buffer.lock().unwrap().clone();
            return (status.exit_code(), full_output);
        }

        std::thread::sleep(Duration::from_millis(15));
    }
}

#[test]
fn pty_interactive_escalation_accepted_and_decline_thumbnail() {
    let dir = tempdir().unwrap();
    let stl_path = dir.path().join("island.stl");
    let out_path = dir.path().join("island.3mf");
    common::write_cube_with_island_stl(&stl_path);

    let (code, output) = run_in_pty(
        &[stl_path.to_str().unwrap(), "-o", out_path.to_str().unwrap()],
        &[
            ("Escalate repair level to 'medium'? [y/N]:", "y\n"),
            ("Generate 3MF preview thumbnail? [Y/n]:", "n\n"),
        ],
    );

    assert_eq!(code, 0, "PTY output:\n{}", output);
    assert!(output.contains("Status: Manifold"));
    let (mesh, thumb, health) = common::read_3mf_with_thumb_and_health(&out_path);
    assert!(health.is_watertight);
    assert_eq!(mesh.triangle_count(), 12);
    assert!(thumb.is_none());
}

#[test]
fn pty_interactive_escalation_declined_and_default_thumbnail() {
    let dir = tempdir().unwrap();
    let stl_path = dir.path().join("fin.stl");
    let out_path = dir.path().join("fin.3mf");
    common::write_cube_with_fin_stl(&stl_path);

    let (code, output) = run_in_pty(
        &[stl_path.to_str().unwrap(), "-o", out_path.to_str().unwrap()],
        &[
            ("Escalate repair level to 'medium'? [y/N]:", "n\n"),
            ("Generate 3MF preview thumbnail? [Y/n]:", "\n"),
        ],
    );

    assert_eq!(code, 0, "PTY output:\n{}", output);
    assert!(output.contains("Status: Non-manifold"));
    let (mesh, thumb, health) = common::read_3mf_with_thumb_and_health(&out_path);
    assert!(!health.is_watertight);
    assert_eq!(mesh.triangle_count(), 13);
    assert!(thumb.unwrap().starts_with(b"\x89PNG\r\n\x1a\n"));
}

#[test]
fn pty_interactive_3mf_thumbnail_preserve_and_regenerate() {
    let dir = tempdir().unwrap();
    let in_3mf = dir.path().join("cube_thumb.3mf");
    let out_keep = dir.path().join("cube_keep.3mf");
    let out_regen = dir.path().join("cube_regen.3mf");
    let custom_thumb = b"CUSTOM_PAYLOAD_PTY";

    common::write_3mf_with_thumbnail(
        &in_3mf,
        &common::make_cube_mesh([0.0, 0.0, 0.0], 10.0),
        Some(custom_thumb),
    );

    // Run 1: press Enter (default N) -> preserves existing thumbnail
    let (code1, out1) = run_in_pty(
        &[in_3mf.to_str().unwrap(), "-o", out_keep.to_str().unwrap()],
        &[("Regenerate new isometric thumbnail? [y/N]:", "\n")],
    );
    assert_eq!(code1, 0, "PTY output:\n{}", out1);
    let (_, kept, _) = common::read_3mf_with_thumb_and_health(&out_keep);
    assert_eq!(kept.as_deref(), Some(custom_thumb.as_slice()));

    // Run 2: type "y" -> regenerates isometric PNG thumbnail
    let (code2, out2) = run_in_pty(
        &[in_3mf.to_str().unwrap(), "-o", out_regen.to_str().unwrap()],
        &[("Regenerate new isometric thumbnail? [y/N]:", "y\n")],
    );
    assert_eq!(code2, 0, "PTY output:\n{}", out2);
    let (_, regen, _) = common::read_3mf_with_thumb_and_health(&out_regen);
    let regen_bytes = regen.unwrap();
    assert_ne!(regen_bytes.as_slice(), custom_thumb.as_slice());
    assert!(regen_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
}

#[test]
fn pty_progress_bar_renders_in_real_tty() {
    let dir = tempdir().unwrap();
    let stl_path = dir.path().join("cube_prog.stl");
    let out_path = dir.path().join("cube_prog.3mf");
    common::write_cube_stl(&stl_path);

    let (code, output) = run_in_pty(
        &[
            stl_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
            "--progress",
            "--non-interactive",
        ],
        &[],
    );

    assert_eq!(code, 0, "PTY output:\n{}", output);
    assert!(output.contains("Operation completed successfully."));
    common::assert_watertight_3mf(&out_path);
}
