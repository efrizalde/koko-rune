//! Composer attachment helpers (v1 `composer/attached.ts`
//! at `4dcaca7`): which picked/dropped files are new,
//! the lossless-edit guard, and how the @ list titles
//! an attachment.

use std::path::{Component, Path, PathBuf};

/// The identity of an attached file (v1 `fileKey`):
/// its absolute path with `.`/`..` and doubled or
/// trailing separators resolved (a relative path is
/// read from the working directory, as the upload
/// reads it), and symlinks followed when it exists.
#[must_use]
pub fn file_key(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| {
        // `path::absolute` keeps `..` verbatim, so a
        // path that does not exist yet (a deleted or
        // not-yet-written file) resolves lexically:
        // `.` drops, `..` pops the previous segment,
        // never the root.
        let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        let mut resolved = PathBuf::new();
        for component in absolute.components() {
            match component {
                Component::CurDir => {}
                Component::ParentDir => {
                    if matches!(
                        resolved.components().next_back(),
                        Some(Component::Normal(_))
                    ) {
                        resolved.pop();
                    } else if !resolved.has_root() {
                        resolved.push(component);
                    }
                }
                other => resolved.push(other),
            }
        }
        resolved
    })
}

/// The files to add (v1 `newFiles`): paths not already
/// attached (or repeated in this very batch), and
/// those that were, each in its original spelling.
/// Compared by [`file_key`], so one file spelled
/// differently is attached once; two different files
/// that share a name are both attached.
#[must_use]
pub fn new_files<'a>(
    attached: impl IntoIterator<Item = Option<&'a Path>>,
    paths: &[PathBuf],
) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut seen: std::collections::HashSet<PathBuf> =
        attached.into_iter().flatten().map(file_key).collect();
    let (mut fresh, mut duplicates) = (Vec::new(), Vec::new());
    for path in paths {
        if seen.insert(file_key(path)) {
            fresh.push(path.clone());
        } else {
            duplicates.push(path.clone());
        }
    }
    (fresh, duplicates)
}

/// Duplicate-attach feedback (v1 `alreadyAttachedText`):
/// one file is named, several are counted.
#[must_use]
pub fn already_attached_text(names: &[String]) -> String {
    match names {
        [only] => format!("{only} is already attached."),
        many => format!("{} files are already attached.", many.len()),
    }
}

/// Only offer a lossless edit. A preview may end
/// mid-character, and a decoder normally strips a
/// leading BOM (v1 `editableAttachmentText`): the full
/// bytes must be present (`expected_size` 0 means the
/// size is unknown and unchecked), NUL bytes mean it
/// is not text, and the bytes must be valid UTF-8
/// with a leading BOM kept as U+FEFF.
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
    #[test]
    fn a_file_already_attached_or_repeated_in_the_batch_is_not_added_again() {
        // v1 attached.test.ts at 4dcaca7.
        let attached = Path::new("/a/one.png");
        let (fresh, duplicates) = new_files(
            [Some(attached)],
            &[
                PathBuf::from("/a/one.png"),
                PathBuf::from("/a/two.png"),
                PathBuf::from("/a/two.png"),
                PathBuf::from("/a/three.pdf"),
            ],
        );
        assert_eq!(
            fresh,
            [PathBuf::from("/a/two.png"), PathBuf::from("/a/three.pdf")]
        );
        assert_eq!(
            duplicates,
            [PathBuf::from("/a/one.png"), PathBuf::from("/a/two.png")]
        );
        assert_eq!(
            already_attached_text(&["one.png".to_owned()]),
            "one.png is already attached."
        );
        assert_eq!(
            already_attached_text(&["a".to_owned(), "b".to_owned()]),
            "2 files are already attached."
        );
    }

    #[test]
    fn one_file_spelled_differently_is_attached_once() {
        // v1 attached.test.ts at 4dcaca7: ./, doubled
        // and trailing separators, .., a symlink, and a
        // relative path read from the working directory.
        let dir = std::env::temp_dir().join(format!("koko-attached-{}", std::process::id()));
        let sub = dir.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("a.png"), b"a").unwrap();
        std::fs::write(sub.join("b.png"), b"b").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&sub, dir.join("link")).unwrap();
        let key = file_key(&sub.join("a.png"));
        assert_eq!(file_key(&sub.join("./a.png")), key);
        assert_eq!(file_key(&dir.join("sub/../sub/a.png")), key);
        #[cfg(unix)]
        assert_eq!(file_key(&dir.join("link/a.png")), key);
        let cwd = std::env::current_dir().unwrap();
        assert_eq!(
            file_key(Path::new("./x/../y.png")),
            file_key(&cwd.join("y.png"))
        );
        let attached = sub.join("a.png");
        #[cfg(unix)]
        {
            let (fresh, duplicates) = new_files(
                [Some(attached.as_path())],
                &[
                    dir.join("link/./a.png"),
                    sub.join("b.png"),
                    dir.join("link/b.png"),
                ],
            );
            assert_eq!(fresh, [sub.join("b.png")]);
            assert_eq!(
                duplicates,
                [dir.join("link/./a.png"), dir.join("link/b.png")]
            );
        }
        // Two different files that share a name are
        // both attached.
        let (fresh, _) = new_files([Some(attached.as_path())], &[dir.join("a.png")]);
        assert_eq!(fresh, [dir.join("a.png")]);
        drop(std::fs::remove_dir_all(&dir));
    }
}
