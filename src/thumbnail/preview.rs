use std::io::{IsTerminal, Write};
use std::path::PathBuf;

use crate::error::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalGraphicsProtocol {
    Kitty,
    ITerm2,
}

/// Detects if the current terminal supports inline graphics protocols.
pub fn detect_terminal_graphics() -> Option<TerminalGraphicsProtocol> {
    detect_terminal_graphics_from(std::io::stdout().is_terminal(), |k| std::env::var(k).ok())
}

pub(crate) fn detect_terminal_graphics_from<F>(
    is_tty: bool,
    get_env: F,
) -> Option<TerminalGraphicsProtocol>
where
    F: Fn(&str) -> Option<String>,
{
    if !is_tty {
        return None;
    }

    // Check Kitty / Ghostty
    if get_env("KITTY_WINDOW_ID").is_some()
        || get_env("GHOSTTY_RESOURCES_DIR").is_some()
        || get_env("TERM")
            .map(|t| t.contains("kitty") || t.contains("ghostty"))
            .unwrap_or(false)
        || get_env("TERM_PROGRAM")
            .map(|p| p == "ghostty" || p == "kitty")
            .unwrap_or(false)
    {
        return Some(TerminalGraphicsProtocol::Kitty);
    }

    // Check iTerm2 / WezTerm / VS Code integrated terminal
    if get_env("TERM_PROGRAM")
        .map(|p| p == "iTerm.app" || p == "WezTerm" || p == "vscode")
        .unwrap_or(false)
        || get_env("LC_TERMINAL")
            .map(|p| p == "iTerm2")
            .unwrap_or(false)
    {
        return Some(TerminalGraphicsProtocol::ITerm2);
    }

    None
}

/// Base64 encodes binary data for terminal graphics transmission.
pub fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0];
        let b1 = if chunk.len() > 1 { chunk[1] } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] } else { 0 };

        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(b2 & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Emits Kitty graphics protocol escape sequences to stdout.
pub fn emit_kitty_graphics<W: Write>(writer: &mut W, png_b64: &str) -> std::io::Result<()> {
    const CHUNK_SIZE: usize = 4096;
    let bytes = png_b64.as_bytes();
    let chunks: Vec<&[u8]> = bytes.chunks(CHUNK_SIZE).collect();

    for (i, chunk) in chunks.iter().enumerate() {
        let is_last = i == chunks.len() - 1;
        let m = if is_last { 0 } else { 1 };
        let chunk_str = std::str::from_utf8(chunk).unwrap_or("");
        if i == 0 {
            write!(writer, "\x1b_Ga=T,f=100,m={};{}\x1b\\", m, chunk_str)?;
        } else {
            write!(writer, "\x1b_Gm={};{}\x1b\\", m, chunk_str)?;
        }
    }
    writeln!(writer)?;
    writer.flush()
}

/// Emits iTerm2 inline graphics protocol escape sequence to stdout.
pub fn emit_iterm2_graphics<W: Write>(writer: &mut W, png_b64: &str) -> std::io::Result<()> {
    write!(
        writer,
        "\x1b]1337;File=inline=1;width=auto;height=auto:{}\x07\n",
        png_b64
    )?;
    writer.flush()
}

/// Opens the image in the operating system's default image viewer.
pub fn open_in_desktop_viewer(png_data: &[u8]) -> Result<PathBuf> {
    let temp_dir = std::env::temp_dir();
    let temp_path = temp_dir.join(format!("stl23mf-preview-{}.png", std::process::id()));
    std::fs::write(&temp_path, png_data)?;
    println!(
        "Opening thumbnail preview in default viewer: {}",
        temp_path.display()
    );
    let _ = open::that(&temp_path);
    Ok(temp_path)
}

/// Displays the thumbnail: inline in the terminal if supported, otherwise via desktop viewer.
pub fn preview_thumbnail(png_data: &[u8]) -> Result<()> {
    let mut stdout = std::io::stdout();
    preview_thumbnail_with(png_data, detect_terminal_graphics(), &mut stdout, |data| {
        open_in_desktop_viewer(data).map(|_| ())
    })
}

pub(crate) fn preview_thumbnail_with<W, F>(
    png_data: &[u8],
    protocol: Option<TerminalGraphicsProtocol>,
    writer: &mut W,
    fallback: F,
) -> Result<()>
where
    W: Write,
    F: FnOnce(&[u8]) -> Result<()>,
{
    if let Some(proto) = protocol {
        let b64 = base64_encode(png_data);
        let ok = match proto {
            TerminalGraphicsProtocol::Kitty => emit_kitty_graphics(writer, &b64).is_ok(),
            TerminalGraphicsProtocol::ITerm2 => emit_iterm2_graphics(writer, &b64).is_ok(),
        };
        if ok {
            return Ok(());
        }
    }

    fallback(png_data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base64_encode() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn test_kitty_graphics_emission() {
        let mut output = Vec::new();
        let b64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
        emit_kitty_graphics(&mut output, b64).expect("Emit kitty");
        let s = String::from_utf8_lossy(&output);
        assert!(s.starts_with("\x1b_Ga=T,f=100,m=0;"));
        assert!(s.ends_with("\x1b\\\n"));
    }

    #[test]
    fn test_iterm2_graphics_emission() {
        let mut output = Vec::new();
        let b64 = "ABCDEF123456";
        emit_iterm2_graphics(&mut output, b64).expect("Emit iterm2");
        let s = String::from_utf8_lossy(&output);
        assert!(s.starts_with("\x1b]1337;File=inline=1;width=auto;height=auto:ABCDEF123456\x07"));
    }

    #[test]
    fn test_kitty_graphics_multi_chunk_emission() {
        let mut output = Vec::new();
        // > 2 * 4096 bytes -> 3 chunks (m=1, m=1, m=0)
        let big_b64 = "A".repeat(9000);
        emit_kitty_graphics(&mut output, &big_b64).expect("Emit multi-chunk kitty");
        let s = String::from_utf8(output).unwrap();
        assert!(s.starts_with("\x1b_Ga=T,f=100,m=1;"));
        assert!(s.contains("\x1b\\\x1b_Gm=1;"));
        assert!(s.contains("\x1b\\\x1b_Gm=0;"));
        assert!(s.ends_with("\x1b\\\n"));
    }

    #[test]
    fn test_detect_terminal_graphics_from_variants() {
        let env_map = |pairs: &[(&str, &str)]| {
            let map: std::collections::HashMap<String, String> = pairs
                .iter()
                .map(|&(k, v)| (k.to_string(), v.to_string()))
                .collect();
            move |k: &str| map.get(k).cloned()
        };

        // Non-TTY always returns None even with KITTY_WINDOW_ID
        assert_eq!(
            detect_terminal_graphics_from(false, env_map(&[("KITTY_WINDOW_ID", "1")])),
            None
        );

        // Kitty / Ghostty variants
        assert_eq!(
            detect_terminal_graphics_from(true, env_map(&[("KITTY_WINDOW_ID", "1")])),
            Some(TerminalGraphicsProtocol::Kitty)
        );
        assert_eq!(
            detect_terminal_graphics_from(true, env_map(&[("GHOSTTY_RESOURCES_DIR", "/tmp")])),
            Some(TerminalGraphicsProtocol::Kitty)
        );
        assert_eq!(
            detect_terminal_graphics_from(true, env_map(&[("TERM", "xterm-kitty")])),
            Some(TerminalGraphicsProtocol::Kitty)
        );
        assert_eq!(
            detect_terminal_graphics_from(true, env_map(&[("TERM_PROGRAM", "ghostty")])),
            Some(TerminalGraphicsProtocol::Kitty)
        );

        // iTerm2 / WezTerm / VS Code variants
        for prog in ["iTerm.app", "WezTerm", "vscode"] {
            assert_eq!(
                detect_terminal_graphics_from(true, env_map(&[("TERM_PROGRAM", prog)])),
                Some(TerminalGraphicsProtocol::ITerm2)
            );
        }
        assert_eq!(
            detect_terminal_graphics_from(true, env_map(&[("LC_TERMINAL", "iTerm2")])),
            Some(TerminalGraphicsProtocol::ITerm2)
        );

        // Unsupported TTY terminal
        assert_eq!(
            detect_terminal_graphics_from(true, env_map(&[("TERM", "xterm-256color")])),
            None
        );
    }

    #[test]
    fn test_preview_thumbnail_with_dispatch_and_fallback() {
        let png = b"\x89PNG\r\n\x1a\nDATA";

        let mut out_kitty = Vec::new();
        let mut fallback_called = false;
        preview_thumbnail_with(
            png,
            Some(TerminalGraphicsProtocol::Kitty),
            &mut out_kitty,
            |_| {
                fallback_called = true;
                Ok(())
            },
        )
        .unwrap();
        assert!(!fallback_called);
        assert!(String::from_utf8_lossy(&out_kitty).starts_with("\x1b_Ga=T"));

        let mut out_iterm = Vec::new();
        preview_thumbnail_with(
            png,
            Some(TerminalGraphicsProtocol::ITerm2),
            &mut out_iterm,
            |_| {
                fallback_called = true;
                Ok(())
            },
        )
        .unwrap();
        assert!(!fallback_called);
        assert!(String::from_utf8_lossy(&out_iterm).starts_with("\x1b]1337;"));

        let mut out_none = Vec::new();
        let mut received = Vec::new();
        preview_thumbnail_with(png, None, &mut out_none, |data| {
            received = data.to_vec();
            Ok(())
        })
        .unwrap();
        assert_eq!(received, png);
        assert!(out_none.is_empty());
    }
}
