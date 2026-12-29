//! Attachment file names in narrow captions (v1
//! `composer/attachmentName.ts` at `fcd3d08`): the stem
//! takes the ellipsis and a short trailing extension
//! stays whole, so two same-prefix files of different
//! kinds never read alike. Only a short extension
//! splits off: dotfiles, trailing dots, dots in folder
//! names, and long dotted suffixes keep truncating as
//! one name.

/// A name split into the part that may truncate and
/// the extension kept whole (empty when none splits).
#[must_use]
pub fn split_attachment_name(name: &str) -> (&str, &str) {
    let separator = name.rfind(['/', '\\']).map_or(0, |at| at + 1);
    let Some(dot) = name.rfind('.') else {
        return (name, "");
    };
    // The dot must sit inside the last path segment,
    // with a stem before it: a dotfile's leading dot
    // names the file, it does not start an extension.
    if dot < separator + 1 {
        return (name, "");
    }
    let extension = &name[dot..];
    if extension.len() > 11
        || !extension[1..].chars().all(|ch| ch.is_ascii_alphanumeric())
        || extension.len() == 1
    {
        return (name, "");
    }
    (&name[..dot], extension)
}

/// Rough glyph widths in em for the UI font. The
/// estimate only decides how much stem to keep; it
/// errs wide so the fitted name stays inside its box
/// and the label's own truncation never has to cut
/// the extension (v1 `glyphEm`).
fn glyph_em(ch: char) -> f64 {
    if "iljtf.,:;|'! ".contains(ch) {
        0.32
    } else if "mwMW".contains(ch) {
        0.88
    } else if ch == '-' {
        0.36
    } else if ch == '\u{2026}' {
        0.9
    } else if ch.is_ascii_uppercase() || ch.is_ascii_digit() {
        0.62
    } else {
        0.54
    }
}

fn estimate_width(text: &str, size: f64) -> f64 {
    text.chars().map(glyph_em).sum::<f64>() * size * 1.08
}

/// The name fitted to a fixed width as one string:
/// stem, ellipsis, and the whole extension adjacent,
/// so the caption centers as a single unit instead
/// of a flex row leaving slack between the ellipsis
/// and the extension. Names without a short
/// extension return unchanged and truncate as before
/// (v1 `fitAttachmentName`).
#[must_use]
pub fn fit_attachment_name(name: &str, max_width: f64, size: f64) -> String {
    let (stem, extension) = split_attachment_name(name);
    if extension.is_empty() || estimate_width(name, size) <= max_width {
        return name.to_owned();
    }
    let mut kept = String::new();
    for ch in stem.chars() {
        let candidate = format!("{kept}{ch}\u{2026}{extension}");
        if estimate_width(&candidate, size) > max_width {
            break;
        }
        kept.push(ch);
    }
    if kept.is_empty() {
        kept = stem.chars().take(1).collect();
    }
    format!("{kept}\u{2026}{extension}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_matches_v1() {
        assert_eq!(
            split_attachment_name("quarterly-report-final.pdf"),
            ("quarterly-report-final", ".pdf")
        );
        assert_eq!(
            split_attachment_name("archive.tar.gz"),
            ("archive.tar", ".gz")
        );
        assert_eq!(split_attachment_name("photo.JPEG"), ("photo", ".JPEG"));
        for name in [
            "README",
            ".gitignore",
            "notes.",
            "report.verylongextension",
            "two words.txt ",
            "a.b/c",
            "folder.name/file",
        ] {
            assert_eq!(split_attachment_name(name), (name, ""), "{name}");
        }
        assert_eq!(
            split_attachment_name("docs.v1/report.pdf"),
            ("docs.v1/report", ".pdf")
        );
        assert_eq!(
            split_attachment_name("docs\\report.pdf"),
            ("docs\\report", ".pdf")
        );
    }

    #[test]
    fn fit_matches_v1() {
        // The square caption fits as one unit with the
        // extension adjacent.
        assert_eq!(
            fit_attachment_name("quarterly-report-final.pdf", 44.0, 10.0),
            "qu\u{2026}.pdf"
        );
        assert_eq!(
            fit_attachment_name("quarterly-report-final.docx", 44.0, 10.0),
            "q\u{2026}.docx"
        );
        assert_eq!(fit_attachment_name("notes.txt", 44.0, 10.0), "notes.txt");
        // The sent file chip keeps more stem and the
        // whole extension.
        let fitted = fit_attachment_name("quarterly-report-final-approved-v2.pdf", 202.0, 13.0);
        assert!(fitted.ends_with("\u{2026}.pdf"), "{fitted}");
        assert!(fitted.len() > 15);
        assert!(fitted.len() < "quarterly-report-final-approved-v2.pdf".len());
        // Names without a short extension return
        // unchanged.
        assert_eq!(fit_attachment_name(".gitignore", 44.0, 10.0), ".gitignore");
        assert_eq!(fit_attachment_name("README", 44.0, 10.0), "README");
    }
}
