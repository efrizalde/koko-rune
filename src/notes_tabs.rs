//! Notes title-bar tabs (v1 fcd3d08 `notes/tabs.ts` +
//! `notes/store.ts` closed-tab stack): one pinned
//! gallery tab (`active == None`) followed by unique
//! open note ids in strip order. Pure model; the dock
//! owns the editor that follows `active`, persistence
//! (`koko.notes.tabs`), and paint.

use std::collections::HashSet;

/// Closed tabs remembered for reopen (v1
/// `CLOSED_TABS_LIMIT`).
const CLOSED_LIMIT: usize = 30;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct NotesTabs {
    tabs: Vec<String>,
    active: Option<String>,
    /// `(id, strip index)` in close order; reopen pops
    /// the last (v1 `closedTabs`).
    closed: Vec<(String, usize)>,
}

impl NotesTabs {
    /// Open note ids in strip order (gallery is pinned
    /// before them and never listed).
    pub fn tabs(&self) -> &[String] {
        &self.tabs
    }

    /// Active note id; `None` is the pinned gallery.
    pub fn active(&self) -> Option<&str> {
        self.active.as_deref()
    }

    /// Open (or reselect) a note tab. True when the
    /// strip or active tab changed.
    pub fn open(&mut self, id: &str) -> bool {
        if id.is_empty() || self.active.as_deref() == Some(id) {
            return false;
        }
        if !self.tabs.iter().any(|tab| tab == id) {
            self.tabs.push(id.to_owned());
        }
        self.active = Some(id.to_owned());
        true
    }

    /// Select the gallery (`None`) or an open note.
    pub fn select(&mut self, id: Option<&str>) -> bool {
        match id {
            None => {
                let changed = self.active.is_some();
                self.active = None;
                changed
            }
            Some(id) if self.tabs.iter().any(|tab| tab == id) => {
                let changed = self.active.as_deref() != Some(id);
                self.active = Some(id.to_owned());
                changed
            }
            Some(_) => false,
        }
    }

    fn record_closed(&mut self, entries: &[(String, usize)]) {
        // v1 pushes a batch reversed so reopen restores
        // the leftmost closed tab first.
        for entry in entries.iter().rev() {
            self.closed.push(entry.clone());
        }
        while self.closed.len() > CLOSED_LIMIT {
            self.closed.remove(0);
        }
    }

    /// Close one note tab, remembering it for reopen.
    /// Closing the active tab activates its right
    /// neighbour, else its left, else the gallery.
    pub fn close(&mut self, id: &str) -> bool {
        let Some(at) = self.tabs.iter().position(|tab| tab == id) else {
            return false;
        };
        self.record_closed(&[(id.to_owned(), at)]);
        self.tabs.remove(at);
        if self.active.as_deref() == Some(id) {
            self.active = self
                .tabs
                .get(at)
                .or_else(|| at.checked_sub(1).and_then(|i| self.tabs.get(i)))
                .cloned();
        }
        true
    }

    /// Close the active note tab (mod+W); the pinned
    /// gallery never closes.
    pub fn close_active(&mut self) -> bool {
        match self.active.clone() {
            Some(id) => self.close(&id),
            None => false,
        }
    }

    /// Close every note tab except `keep` (gallery
    /// keep closes all), remembering each for reopen.
    pub fn close_others(&mut self, keep: Option<&str>) -> bool {
        if let Some(keep) = keep
            && !self.tabs.iter().any(|tab| tab == keep)
        {
            return false;
        }
        let entries: Vec<(String, usize)> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(_, id)| Some(id.as_str()) != keep)
            .map(|(index, id)| (id.clone(), index))
            .collect();
        if entries.is_empty() && self.active.as_deref() == keep {
            return false;
        }
        self.record_closed(&entries);
        self.tabs = keep.map_or_else(Vec::new, |id| vec![id.to_owned()]);
        self.active = keep.map(str::to_owned);
        true
    }

    /// Close the note tabs right of `id`.
    pub fn close_right(&mut self, id: &str) -> bool {
        let Some(at) = self.tabs.iter().position(|tab| tab == id) else {
            return false;
        };
        if at + 1 == self.tabs.len() {
            return false;
        }
        let entries: Vec<(String, usize)> = self.tabs[at + 1..]
            .iter()
            .enumerate()
            .map(|(offset, tab)| (tab.clone(), at + 1 + offset))
            .collect();
        self.record_closed(&entries);
        self.tabs.truncate(at + 1);
        if let Some(active) = &self.active
            && !self.tabs.contains(active)
        {
            self.active = Some(id.to_owned());
        }
        true
    }

    /// Close every note tab; the gallery activates.
    pub fn close_all(&mut self) -> bool {
        self.close_others(None)
    }

    /// Reopen the most recently closed tab at its old
    /// index (mod+Shift+T), skipping entries whose
    /// note is gone/deleted or already open (v1
    /// `reopenNoteTab`).
    pub fn reopen(&mut self, valid: &HashSet<String>) -> bool {
        while let Some((id, index)) = self.closed.pop() {
            if !valid.contains(&id) || self.tabs.contains(&id) {
                continue;
            }
            let at = index.min(self.tabs.len());
            self.tabs.insert(at, id.clone());
            self.active = Some(id);
            return true;
        }
        false
    }

    /// Cycle gallery + note tabs (Ctrl+Tab /
    /// Ctrl+Shift+Tab), wrapping both ways.
    pub fn cycle(&mut self, delta: i32) -> bool {
        if self.tabs.is_empty() {
            return false;
        }
        let order_len = self.tabs.len() + 1;
        let at = self.active.as_ref().map_or(0, |active| {
            self.tabs
                .iter()
                .position(|tab| tab == active)
                .map_or(0, |i| i + 1)
        });
        let next = (isize::try_from(at).unwrap_or(0) + isize::try_from(delta).unwrap_or(0))
            .rem_euclid(isize::try_from(order_len).unwrap_or(1)) as usize;
        self.active = next.checked_sub(1).map(|i| self.tabs[i].clone());
        true
    }

    /// mod+1..9: 1 is the pinned gallery, 2..8 the
    /// note tabs in order, 9 the last note tab (v1
    /// `numberNoteTab`). Consumed only on a change.
    pub fn number(&mut self, n: u32) -> bool {
        match n {
            1 => self.select(None),
            9 => match self.tabs.last().cloned() {
                Some(id) => self.select(Some(&id)),
                None => false,
            },
            2..=8 => match self.tabs.get((n - 2) as usize).cloned() {
                Some(id) => self.select(Some(&id)),
                None => false,
            },
            _ => false,
        }
    }

    /// Drop tabs whose note no longer exists (v1
    /// `reconcileNoteTabs`/`pruneNoteTabs`); a pruned
    /// active tab hands over to the tab that took its
    /// place, else its left neighbour, else gallery.
    pub fn prune(&mut self, valid: &HashSet<String>) -> bool {
        let before = (self.tabs.clone(), self.active.clone());
        let old_index = self
            .active
            .as_ref()
            .and_then(|active| self.tabs.iter().position(|tab| tab == active));
        self.tabs.retain(|tab| valid.contains(tab));
        if let Some(active) = &self.active
            && !self.tabs.contains(active)
        {
            let remaining_before = old_index.map_or(0, |at| {
                before.0[..at]
                    .iter()
                    .filter(|tab| valid.contains(*tab))
                    .count()
            });
            self.active = self
                .tabs
                .get(remaining_before)
                .or_else(|| {
                    remaining_before
                        .checked_sub(1)
                        .and_then(|i| self.tabs.get(i))
                })
                .cloned();
        }
        before != (self.tabs.clone(), self.active.clone())
    }

    /// Stored form (v1 `koko.notes.tabs`).
    pub fn to_stored(&self) -> serde_json::Value {
        serde_json::json!({ "tabs": self.tabs, "active": self.active })
    }

    /// Read the stored form, migrating the legacy
    /// last-open id when no tab state was saved (v1
    /// `readNotesTabs`). Duplicates/empties drop; an
    /// active id outside the strip reads as gallery.
    pub fn read(raw: Option<&serde_json::Value>, legacy_last_open: Option<&str>) -> Self {
        if let Some(tabs) = raw
            .and_then(serde_json::Value::as_object)
            .and_then(|obj| obj.get("tabs"))
            .and_then(serde_json::Value::as_array)
        {
            let mut seen = HashSet::new();
            let tabs: Vec<String> = tabs
                .iter()
                .filter_map(serde_json::Value::as_str)
                .filter(|id| !id.is_empty() && seen.insert((*id).to_owned()))
                .map(str::to_owned)
                .collect();
            let active = raw
                .and_then(|value| value.get("active"))
                .and_then(serde_json::Value::as_str)
                .filter(|id| tabs.iter().any(|tab| tab == id))
                .map(str::to_owned);
            return Self {
                tabs,
                active,
                closed: Vec::new(),
            };
        }
        match legacy_last_open.filter(|id| !id.is_empty()) {
            Some(id) => Self {
                tabs: vec![id.to_owned()],
                active: Some(id.to_owned()),
                closed: Vec::new(),
            },
            None => Self::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_all(ids: &[&str]) -> NotesTabs {
        let mut tabs = NotesTabs::default();
        for id in ids {
            assert!(tabs.open(id));
        }
        tabs
    }

    fn valid(ids: &[&str]) -> HashSet<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn gallery_pinned_open_unique_and_number() {
        let mut tabs = open_all(&["a", "b", "c"]);
        assert_eq!(tabs.tabs(), ["a", "b", "c"]);
        assert_eq!(tabs.active(), Some("c"));
        assert!(!tabs.open("c"), "reselect active is no change");
        assert!(tabs.open("a"), "open existing reselects, no dup");
        assert_eq!(tabs.tabs(), ["a", "b", "c"]);
        assert!(tabs.number(1), "mod+1 is the pinned gallery");
        assert_eq!(tabs.active(), None);
        assert!(!tabs.number(1), "already gallery: not consumed");
        assert!(tabs.number(3));
        assert_eq!(tabs.active(), Some("b"));
        assert!(tabs.number(9), "mod+9 is the last note tab");
        assert_eq!(tabs.active(), Some("c"));
        assert!(!tabs.number(8), "past the strip: not consumed");
        assert!(!tabs.number(0));
    }

    #[test]
    fn close_neighbour_cycle_and_reopen_at_index() {
        let mut tabs = open_all(&["a", "b", "c"]);
        assert!(tabs.select(Some("b")));
        assert!(tabs.close_active(), "mod+W closes b");
        assert_eq!(tabs.tabs(), ["a", "c"]);
        assert_eq!(tabs.active(), Some("c"), "right neighbour takes over");
        assert!(tabs.reopen(&valid(&["a", "b", "c"])));
        assert_eq!(tabs.tabs(), ["a", "b", "c"], "reopened at old index");
        assert_eq!(tabs.active(), Some("b"));
        // Cycle wraps through the gallery both ways.
        assert!(tabs.cycle(1));
        assert_eq!(tabs.active(), Some("c"));
        assert!(tabs.cycle(1));
        assert_eq!(tabs.active(), None, "wraps to gallery");
        assert!(tabs.cycle(-1));
        assert_eq!(tabs.active(), Some("c"), "and back");
        // Gallery never closes.
        assert!(tabs.select(None));
        assert!(!tabs.close_active());
        assert_eq!(tabs.tabs(), ["a", "b", "c"]);
    }

    #[test]
    fn close_batches_reopen_leftmost_first_and_cap() {
        let mut tabs = open_all(&["a", "b", "c", "d"]);
        assert!(tabs.close_right("b"));
        assert_eq!(tabs.tabs(), ["a", "b"]);
        assert_eq!(tabs.active(), Some("b"), "active was closed: anchor");
        assert!(tabs.reopen(&valid(&["a", "b", "c", "d"])));
        assert_eq!(tabs.tabs(), ["a", "b", "c"], "leftmost of batch first");
        assert!(tabs.close_others(Some("c")));
        assert_eq!(tabs.tabs(), ["c"]);
        assert!(tabs.close_all());
        assert!(tabs.tabs().is_empty() && tabs.active().is_none());
        // Reopen skips deleted/already-open entries.
        let mut tabs = open_all(&["a", "b"]);
        assert!(tabs.close("b"));
        assert!(!tabs.reopen(&valid(&["a"])), "deleted note stays closed");
        // Stack caps at 30.
        let mut tabs = NotesTabs::default();
        for i in 0..40 {
            let id = format!("n{i}");
            tabs.open(&id);
            tabs.close(&id);
        }
        assert_eq!(tabs.closed.len(), CLOSED_LIMIT);
    }

    #[test]
    fn prune_and_stored_round_trip_with_legacy() {
        let mut tabs = open_all(&["a", "b", "c"]);
        assert!(tabs.select(Some("b")));
        assert!(tabs.prune(&valid(&["a", "c"])));
        assert_eq!(tabs.tabs(), ["a", "c"]);
        assert_eq!(tabs.active(), Some("c"), "tab taking its place");
        assert!(!tabs.prune(&valid(&["a", "c"])), "stable prune");
        let stored = tabs.to_stored();
        assert_eq!(NotesTabs::read(Some(&stored), None), tabs);
        // Junk stored state sanitizes; legacy migrates.
        let junk = serde_json::json!({ "tabs": ["a", "", "a", 3], "active": "gone" });
        let read = NotesTabs::read(Some(&junk), Some("legacy"));
        assert_eq!(read.tabs(), ["a"]);
        assert_eq!(read.active(), None);
        let migrated = NotesTabs::read(None, Some("legacy"));
        assert_eq!(migrated.tabs(), ["legacy"]);
        assert_eq!(migrated.active(), Some("legacy"));
        assert_eq!(NotesTabs::read(None, None), NotesTabs::default());
    }
}
