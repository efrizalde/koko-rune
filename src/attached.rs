//! Composer attachment helpers (v1 `composer/attached.ts`
//! at `4dcaca7`): the lossless-edit guard and how the @
//! list titles an attachment.

/// Only offer a lossless edit. A preview may end
/// mid-character, and a decoder normally strips a
/// leading BOM (v1 `editableAttachmentText`): the full
/// bytes must be present (`expected_size` 0 means the
/// size is unknown and unchecked), NUL bytes mean it
/// is not text, and the bytes must be valid UTF-8
/// with a leading BOM kept as U+FEFF.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "ported guard; text-preview edit surface wires it")
)]
pub fn editable_attachment_text(bytes: &[u8], expected_size: u64) -> Result<String, String> {
    if expected_size != 0 && bytes.len() as u64 != expected_size {
        return Err("The full file could not be loaded. Try again.".to_owned());
    }
    if bytes.contains(&0) {
        return Err("This file doesn't look like text.".to_owned());
    }
    // `String::from_utf8` keeps a leading BOM as
    // U+FEFF, matching v1's `ignoreBOM: true`.
    String::from_utf8(bytes.to_vec()).map_err(|_| "Only UTF-8 text can be edited.".to_owned())
}

/// How the @ list titles an attachment (v1
/// `attachmentView`): a pasted image or text (its path
/// is a data URI) is "Pasted image N" / "Pasted text
/// N", numbered by its label (`image3`, `pasted2`),
/// because every paste would otherwise be called
/// `clipboard.png` / `pasted-text.txt`. An edited file
/// restored from draft bytes keeps its original name:
/// a data-URI text attachment whose label does not
/// start with `pasted` is a file, not a paste.
#[must_use]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "ported title rule; @ list surface wires it")
)]
pub fn attachment_view_title(label: &str, name: &str, media_type: &str, path: &str) -> String {
    let pasted = path.starts_with("data:");
    let kind = if media_type.starts_with("image/") {
        "image"
    } else if media_type.starts_with("audio/") {
        "audio"
    } else {
        "text"
    };
    let number = label.trim_start_matches(|ch: char| !ch.is_ascii_digit());
    let number = if number.is_empty() { label } else { number };
    if pasted && (kind != "text" || label.starts_with("pasted")) {
        format!("Pasted {kind} {number}")
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editing_an_attachment_requires_the_full_lossless_text() {
        // v1 attached.test.ts at 4dcaca7.
        let text = "\u{feff}hello\r\n\u{1f334}";
        let bytes = text.as_bytes();
        assert_eq!(
            editable_attachment_text(bytes, bytes.len() as u64).unwrap(),
            text
        );
        assert!(
            editable_attachment_text(&bytes[..5], bytes.len() as u64)
                .unwrap_err()
                .contains("full file")
        );
        assert!(
            editable_attachment_text(&bytes[..bytes.len() - 1], 0)
                .unwrap_err()
                .contains("UTF-8")
        );
        let mut binary = vec![65u8; 9000];
        binary[8999] = 0;
        assert!(
            editable_attachment_text(&binary, 9000)
                .unwrap_err()
                .contains("text")
        );
    }

    #[test]
    fn an_edited_file_keeps_its_original_name_from_draft_bytes() {
        // v1 attached.test.ts at 4dcaca7.
        assert_eq!(
            attachment_view_title(
                "file1",
                "report.md",
                "text/markdown",
                "data:text/markdown;base64,AAAA"
            ),
            "report.md"
        );
        // A real paste still titles by kind and number.
        assert_eq!(
            attachment_view_title(
                "pasted2",
                "pasted-text.txt",
                "text/plain",
                "data:text/plain;base64,AAAA"
            ),
            "Pasted text 2"
        );
        assert_eq!(
            attachment_view_title(
                "image3",
                "clipboard.png",
                "image/png",
                "data:image/png;base64,AAAA"
            ),
            "Pasted image 3"
        );
        // A stored file titles by name whatever its label.
        assert_eq!(
            attachment_view_title("file1", "report.md", "text/markdown", "asset:1"),
            "report.md"
        );
    }
}
