//! Grapheme-safe text truncation (v1 `koko-client`
//! `text.ts`, fcd3d08): a cut never lands inside a
//! grapheme cluster — flags, ZWJ emoji, keycaps, and
//! combining sequences stay whole. Segmentation is
//! UAX #29 via `rune_unicode`, the same tables the find
//! matcher uses.

/// Byte end of the cluster starting at `start`.
fn cluster_end(text: &str, start: usize) -> usize {
    rune_unicode::ceil_grapheme_boundary(text, start + 1)
}

/// The first `limit` grapheme clusters of `text`, or all
/// of it when shorter (v1 `graphemePrefix`).
pub fn grapheme_prefix(text: &str, limit: usize) -> &str {
    let mut end = 0;
    for _ in 0..limit {
        if end >= text.len() {
            break;
        }
        end = cluster_end(text, end);
    }
    &text[..end]
}

/// Whether `text` holds more than `limit` grapheme
/// clusters (v1 `exceedsGraphemes`).
pub fn exceeds_graphemes(text: &str, limit: usize) -> bool {
    grapheme_prefix(text, limit).len() < text.len()
}

/// `text` cut to at most `limit` UTF-16 units without
/// splitting a grapheme cluster (v1
/// `graphemePrefixWithinUnits`): for caps stated in
/// units, where a plain slice could leave half a joined
/// emoji behind.
pub fn grapheme_prefix_within_units(text: &str, limit: usize) -> &str {
    let mut units = 0;
    let mut end = 0;
    while end < text.len() {
        let next = cluster_end(text, end);
        let width: usize = text[end..next].chars().map(char::len_utf16).sum();
        if units + width > limit {
            break;
        }
        units += width;
        end = next;
    }
    &text[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_and_exceeds_count_clusters_not_code_points() {
        let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}\u{1F466}";
        assert_eq!(
            grapheme_prefix(&format!("a{family}b"), 2),
            format!("a{family}")
        );
        assert!(exceeds_graphemes(&format!("a{family}b"), 2));
        assert!(!exceeds_graphemes(&"\u{1F1EF}\u{1F1F5}".repeat(20), 60));
        assert_eq!(grapheme_prefix("cafe\u{301}", 4), "cafe\u{301}");
    }

    #[test]
    fn within_units_drops_a_character_at_the_cut_whole() {
        // v1 steer preview (limit 72, room 71) and Pal
        // relay preview (limit 140, room 139): a rocket,
        // a flag, and a combining sequence at the cut go
        // whole or not at all, never half a glyph.
        for room in [71, 139] {
            let x = "x".repeat(room - 1);
            assert_eq!(
                grapheme_prefix_within_units(&format!("{x}\u{1F680} launch it"), room),
                x
            );
            let x = "x".repeat(room - 2);
            assert_eq!(
                grapheme_prefix_within_units(&format!("{x}\u{1F1EE}\u{1F1E9} launch it"), room),
                x
            );
            let x = "x".repeat(room - 1);
            assert_eq!(
                grapheme_prefix_within_units(&format!("{x}e\u{301} launch it"), room),
                x
            );
        }
        assert_eq!(grapheme_prefix_within_units("short", 71), "short");
    }
}
