use clap::ValueEnum;
use std::path::Path;
use terminal_size::{Height, Width, terminal_size};

const FALLBACK_WIDTH: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum HyperlinkArg {
    Auto,
    File,
    Vscode,
    Cursor,
    Antigravity,
    AntigravityIde,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HyperlinkFormat {
    File,
    Vscode,
    Cursor,
    Antigravity,
    AntigravityIde,
    None,
}

pub fn resolve_hyperlink_format(arg: HyperlinkArg) -> HyperlinkFormat {
    match arg {
        HyperlinkArg::Auto => detect_hyperlink_format(),
        HyperlinkArg::File => HyperlinkFormat::File,
        HyperlinkArg::Vscode => HyperlinkFormat::Vscode,
        HyperlinkArg::Cursor => HyperlinkFormat::Cursor,
        HyperlinkArg::Antigravity => HyperlinkFormat::Antigravity,
        HyperlinkArg::AntigravityIde => HyperlinkFormat::AntigravityIde,
        HyperlinkArg::None => HyperlinkFormat::None,
    }
}

fn detect_hyperlink_format() -> HyperlinkFormat {
    detect_hyperlink_format_from_env(|key| std::env::var(key).ok())
}

fn detect_hyperlink_format_from_env<F>(get_env: F) -> HyperlinkFormat
where
    F: Fn(&str) -> Option<String>,
{
    let non_empty = |key: &str| get_env(key).filter(|v| !v.is_empty());

    // Forks set TERM_PROGRAM=vscode, so check IDE-specific markers first.
    if non_empty("CURSOR_TRACE_ID").is_some() || non_empty("CURSOR_AGENT").is_some() {
        return HyperlinkFormat::Cursor;
    }

    if let Some(bundle_id) = non_empty("__CFBundleIdentifier") {
        let lower = bundle_id.to_ascii_lowercase();
        if lower.starts_with("com.google.antigravity-ide") {
            return HyperlinkFormat::AntigravityIde;
        }
        if lower.starts_with("com.google.antigravity") {
            return HyperlinkFormat::Antigravity;
        }
    }

    if let Some(term_program) = non_empty("TERM_PROGRAM") {
        if term_program.eq_ignore_ascii_case("cursor") {
            return HyperlinkFormat::Cursor;
        }
        if term_program.eq_ignore_ascii_case("antigravity-ide") {
            return HyperlinkFormat::AntigravityIde;
        }
        if term_program.eq_ignore_ascii_case("antigravity") {
            return HyperlinkFormat::Antigravity;
        }
    }

    for var in [
        "VSCODE_GIT_ASKPASS_MAIN",
        "VSCODE_GIT_ASKPASS_NODE",
        "GIT_ASKPASS",
        "VSCODE_IPC_HOOK",
        "VSCODE_IPC_HOOK_CLI",
    ] {
        if let Some(val) = non_empty(var) {
            let lower = val.to_ascii_lowercase();
            if lower.contains("cursor") {
                return HyperlinkFormat::Cursor;
            }
            if lower.contains("antigravity-ide") || lower.contains("antigravity ide") {
                return HyperlinkFormat::AntigravityIde;
            }
            if lower.contains("antigravity") {
                return HyperlinkFormat::Antigravity;
            }
        }
    }

    if let Some(alias) = non_empty("ANTIGRAVITY_CLI_ALIAS") {
        if alias.to_ascii_lowercase().contains("ide") {
            return HyperlinkFormat::AntigravityIde;
        }
        return HyperlinkFormat::Antigravity;
    }

    if let Some(term_program) = non_empty("TERM_PROGRAM")
        && term_program.eq_ignore_ascii_case("vscode")
    {
        return HyperlinkFormat::Vscode;
    }

    if non_empty("VSCODE_GIT_IPC_HANDLE").is_some() || non_empty("VSCODE_IPC_HOOK_CLI").is_some() {
        return HyperlinkFormat::Vscode;
    }

    HyperlinkFormat::File
}

pub fn format_hyperlink_uri(
    format: HyperlinkFormat,
    path: &Path,
    line_number: usize,
) -> Option<String> {
    if format == HyperlinkFormat::None {
        return None;
    }

    let encoded_path = encode_uri_path(path);
    Some(match format {
        HyperlinkFormat::File => format!("file://{}", encoded_path),
        HyperlinkFormat::Vscode => format!("vscode://file{}:{}", encoded_path, line_number),
        HyperlinkFormat::Cursor => format!("cursor://file{}:{}", encoded_path, line_number),
        HyperlinkFormat::Antigravity => {
            format!("antigravity://file{}:{}", encoded_path, line_number)
        }
        HyperlinkFormat::AntigravityIde => {
            format!("antigravity-ide://file{}:{}", encoded_path, line_number)
        }
        HyperlinkFormat::None => unreachable!(),
    })
}

fn encode_uri_path(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let normalized = raw.strip_prefix(r"\\?\").unwrap_or(&raw).replace('\\', "/");
    let with_leading_slash = if normalized.starts_with('/') {
        normalized
    } else {
        format!("/{}", normalized)
    };

    let bytes = with_leading_slash.as_bytes();
    let has_windows_drive =
        bytes.len() >= 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':';

    let mut encoded = String::with_capacity(with_leading_slash.len());
    for (i, &byte) in bytes.iter().enumerate() {
        let is_drive_colon = has_windows_drive && i == 2;
        if byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/')
            || is_drive_colon
        {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{:02X}", byte));
        }
    }
    encoded
}

// Falls back to 200 if the terminal width is not available, e.g. in piped output.
pub fn get_terminal_width() -> usize {
    get_terminal_width_internal(terminal_size())
}

fn get_terminal_width_internal(size: Option<(Width, Height)>) -> usize {
    size.map(|(w, _)| w.0 as usize).unwrap_or(FALLBACK_WIDTH)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_get_terminal_width_with_value() {
        let mock_size = Some((Width(120), Height(40)));
        assert_eq!(get_terminal_width_internal(mock_size), 120);
    }
    #[test]
    fn test_get_terminal_width_fallback() {
        assert_eq!(get_terminal_width_internal(None), FALLBACK_WIDTH);
    }

    #[test]
    fn test_detect_cursor_over_vscode_term_program() {
        let format = detect_hyperlink_format_from_env(|k| match k {
            "TERM_PROGRAM" => Some("vscode".to_string()),
            "CURSOR_TRACE_ID" => Some("abc123".to_string()),
            _ => None,
        });
        assert_eq!(format, HyperlinkFormat::Cursor);
    }

    #[test]
    fn test_detect_cursor_via_askpass_path() {
        let format = detect_hyperlink_format_from_env(|k| match k {
            "TERM_PROGRAM" => Some("vscode".to_string()),
            "VSCODE_GIT_ASKPASS_MAIN" => {
                Some("/Applications/Cursor.app/Contents/Resources/askpass.sh".to_string())
            }
            _ => None,
        });
        assert_eq!(format, HyperlinkFormat::Cursor);
    }

    #[test]
    fn test_detect_antigravity_via_markers() {
        let by_alias = detect_hyperlink_format_from_env(|k| match k {
            "TERM_PROGRAM" => Some("vscode".to_string()),
            "ANTIGRAVITY_CLI_ALIAS" => Some("agy".to_string()),
            _ => None,
        });
        assert_eq!(by_alias, HyperlinkFormat::Antigravity);

        let by_bundle = detect_hyperlink_format_from_env(|k| match k {
            "TERM_PROGRAM" => Some("vscode".to_string()),
            "__CFBundleIdentifier" => Some("com.google.antigravity".to_string()),
            _ => None,
        });
        assert_eq!(by_bundle, HyperlinkFormat::Antigravity);

        let by_askpass = detect_hyperlink_format_from_env(|k| match k {
            "TERM_PROGRAM" => Some("vscode".to_string()),
            "VSCODE_GIT_ASKPASS_NODE" => {
                Some("/Applications/Antigravity.app/Contents/MacOS/Antigravity".to_string())
            }
            _ => None,
        });
        assert_eq!(by_askpass, HyperlinkFormat::Antigravity);
    }

    #[test]
    fn test_detect_antigravity_ide_via_markers() {
        let by_bundle = detect_hyperlink_format_from_env(|k| match k {
            "TERM_PROGRAM" => Some("vscode".to_string()),
            "__CFBundleIdentifier" => Some("com.google.antigravity-ide".to_string()),
            "ANTIGRAVITY_CLI_ALIAS" => Some("agy".to_string()),
            _ => None,
        });
        assert_eq!(by_bundle, HyperlinkFormat::AntigravityIde);

        let by_askpass = detect_hyperlink_format_from_env(|k| match k {
            "TERM_PROGRAM" => Some("vscode".to_string()),
            "VSCODE_GIT_ASKPASS_MAIN" => {
                Some("/Applications/Antigravity IDE.app/Contents/Resources/askpass.sh".to_string())
            }
            _ => None,
        });
        assert_eq!(by_askpass, HyperlinkFormat::AntigravityIde);
    }

    #[test]
    fn test_detect_vscode() {
        let format = detect_hyperlink_format_from_env(|k| match k {
            "TERM_PROGRAM" => Some("vscode".to_string()),
            _ => None,
        });
        assert_eq!(format, HyperlinkFormat::Vscode);
    }

    #[test]
    fn test_detect_fallback_to_file() {
        let format = detect_hyperlink_format_from_env(|k| match k {
            "TERM_PROGRAM" => Some("ghostty".to_string()),
            _ => None,
        });
        assert_eq!(format, HyperlinkFormat::File);
    }

    #[test]
    fn test_format_hyperlink_uri_schemes_and_encoding() {
        let path = Path::new("/Users/alex/my project/[id]/test.dart");
        assert_eq!(
            format_hyperlink_uri(HyperlinkFormat::File, path, 42),
            Some("file:///Users/alex/my%20project/%5Bid%5D/test.dart".to_string())
        );
        assert_eq!(
            format_hyperlink_uri(HyperlinkFormat::Vscode, path, 42),
            Some("vscode://file/Users/alex/my%20project/%5Bid%5D/test.dart:42".to_string())
        );
        assert_eq!(
            format_hyperlink_uri(HyperlinkFormat::Cursor, path, 42),
            Some("cursor://file/Users/alex/my%20project/%5Bid%5D/test.dart:42".to_string())
        );
        assert_eq!(
            format_hyperlink_uri(HyperlinkFormat::Antigravity, path, 42),
            Some("antigravity://file/Users/alex/my%20project/%5Bid%5D/test.dart:42".to_string())
        );
        assert_eq!(
            format_hyperlink_uri(HyperlinkFormat::AntigravityIde, path, 42),
            Some(
                "antigravity-ide://file/Users/alex/my%20project/%5Bid%5D/test.dart:42".to_string()
            )
        );
        assert_eq!(format_hyperlink_uri(HyperlinkFormat::None, path, 42), None);
    }

    #[test]
    fn test_format_hyperlink_uri_windows_path() {
        let path = Path::new(r"\\?\C:\Users\alex\my file.rs");
        assert_eq!(
            format_hyperlink_uri(HyperlinkFormat::Vscode, path, 7),
            Some("vscode://file/C:/Users/alex/my%20file.rs:7".to_string())
        );
        assert_eq!(
            format_hyperlink_uri(HyperlinkFormat::File, path, 7),
            Some("file:///C:/Users/alex/my%20file.rs".to_string())
        );
    }
}
