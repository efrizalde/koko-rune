//! Message pin spoken results (v1 `a29d4c6`
//! `transcript/messagePinSpoken.ts`, PR #2099): what a
//! screen reader hears when a message is pinned or
//! unpinned. The pin glyph flips and a list row leaves,
//! so success was silent; failure keeps its problem
//! toast as the single spoken source. The message
//! preview never enters this model.
//!
//! Lines live in this shared store, keyed by machine,
//! thread, and message, not in one button. The same
//! thread can show in two panes, and the transcript
//! action and a pinned list can both be mounted. One
//! announcer claims each line, a claimant leaving
//! before delivery hands it to a remaining announcer,
//! and a delivered line never repeats on return. A
//! busy offer also claims the press itself, so a
//! second pane mirrors the busy state instead of
//! sending the same change again. Identical thread
//! and message ids on different machines stay
//! independent while announcers for both are mounted.
//! A confirmed move continues the thread under a new
//! id on the peer machine, so [`PinSpoken::rekey`]
//! moves pending lines to that identity and remembers
//! a bounded alias: a press settling after the move
//! still lands on the continued thread.
//!
//! Rune deviation: v1's module-global store is a
//! struct the app state owns (no globals); the
//! semantics, caps, and lines are 1:1. Wired today
//! for the unpin press in the Pal detail pinned list
//! (`pals_detail`); the transcript pin action and the
//! environment pinned list do not exist in Rune yet,
//! and no confirmed-move observer calls `rekey` yet.

use crate::settings::On;

/// Machine, thread, and message: ids are unique per
/// machine only (v1 `MessagePinIdentity`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PinIdentity {
    pub machine: String,
    pub thread: String,
    pub message: String,
}

impl PinIdentity {
    pub(crate) fn new(machine: &str, thread: &str, message: &str) -> Self {
        Self {
            machine: machine.to_owned(),
            thread: thread.to_owned(),
            message: message.to_owned(),
        }
    }

    fn thread_identity(&self) -> PinThreadIdentity {
        PinThreadIdentity {
            machine: self.machine.clone(),
            thread: self.thread.clone(),
        }
    }
}

/// The thread half of an identity, for confirmed-move
/// rekeying (v1 `MessagePinThreadIdentity`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PinThreadIdentity {
    pub machine: String,
    pub thread: String,
}

/// Busy line for a press (v1 `messagePinBusyLine`).
pub(crate) fn pin_busy_line(pinned: On) -> &'static str {
    if pinned == On::Yes {
        "Pinning message."
    } else {
        "Unpinning message."
    }
}

/// Result line for a landed press (v1
/// `messagePinResultLine`).
pub(crate) fn pin_result_line(pinned: On) -> &'static str {
    if pinned == On::Yes {
        "Message pinned."
    } else {
        "Message unpinned."
    }
}

/// Which phase a line is in (v1 `phase`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PinPhase {
    Busy,
    Result,
}

/// One spoken line (v1 `MessagePinSpokenEntry`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PinEntry {
    pub identity: PinIdentity,
    pub line: String,
    pub phase: PinPhase,
    pub pinned: On,
    pub owner: Option<String>,
    pub delivered: bool,
    pub attempt: u64,
}

/// Abandoned results cannot grow the store without
/// bound (v1 `MAX_ENTRIES`, entries and aliases).
const MAX_ENTRIES: usize = 32;

/// Claim outcome for a mounted announcer (v1
/// `MessagePinSpokenClaim`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PinClaim {
    Pending,
    Delivered,
    Other,
    None,
}

/// The shared store (v1 module state): entries in
/// insertion order (a rewrite moves its entry last,
/// as v1's `Map` delete+set does), announcer
/// registrations, and confirmed-move aliases, oldest
/// first and capped.
#[derive(Debug)]
pub(crate) struct PinSpoken {
    entries: Vec<PinEntry>,
    next_attempt: u64,
    registrations: Vec<(String, PinIdentity)>,
    aliases: Vec<(PinThreadIdentity, PinThreadIdentity)>,
}

impl Default for PinSpoken {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            next_attempt: 1,
            registrations: Vec::new(),
            aliases: Vec::new(),
        }
    }
}

impl PinSpoken {
    fn resolve_thread(&self, identity: &PinThreadIdentity) -> PinThreadIdentity {
        let mut current = identity.clone();
        let mut seen: Vec<PinThreadIdentity> = Vec::new();
        while !seen.contains(&current)
            && let Some((_, to)) = self.aliases.iter().find(|(from, _)| *from == current)
        {
            seen.push(current.clone());
            current = to.clone();
        }
        current
    }

    fn resolve_identity(&self, identity: &PinIdentity) -> PinIdentity {
        let thread = self.resolve_thread(&identity.thread_identity());
        PinIdentity {
            machine: thread.machine,
            thread: thread.thread,
            message: identity.message.clone(),
        }
    }

    fn remember_alias(&mut self, from: PinThreadIdentity, to: PinThreadIdentity) {
        if from == to {
            return;
        }
        self.aliases.retain(|(held, _)| *held != from);
        self.aliases.push((from, to));
        while self.aliases.len() > MAX_ENTRIES {
            self.aliases.remove(0);
        }
    }

    fn set_entry(&mut self, entry: PinEntry) {
        self.entries.retain(|held| held.identity != entry.identity);
        self.entries.push(entry);
        while self.entries.len() > MAX_ENTRIES {
            let Some(at) = self
                .entries
                .iter()
                .position(|held| held.phase != PinPhase::Busy)
            else {
                break;
            };
            self.entries.remove(at);
        }
    }

    fn delete_entry(&mut self, identity: &PinIdentity) {
        self.entries.retain(|held| held.identity != *identity);
    }

    /// The entry for one identity, when held (v1
    /// `messagePinSpokenEntry`).
    pub(crate) fn entry(&self, identity: &PinIdentity) -> Option<&PinEntry> {
        self.entries.iter().find(|held| held.identity == *identity)
    }

    /// Claim the press and offer its busy line. Returns
    /// the attempt, or `None` when the same change is
    /// already in flight in another pane or list (v1
    /// `offerMessagePinBusy`).
    pub(crate) fn offer_busy(&mut self, raw: &PinIdentity, pinned: On) -> Option<u64> {
        let identity = self.resolve_identity(raw);
        if self
            .entry(&identity)
            .is_some_and(|held| held.phase == PinPhase::Busy)
        {
            return None;
        }
        let attempt = self.next_attempt;
        self.next_attempt += 1;
        self.set_entry(PinEntry {
            identity,
            line: pin_busy_line(pinned).to_owned(),
            phase: PinPhase::Busy,
            pinned,
            owner: None,
            delivered: false,
            attempt,
        });
        Some(attempt)
    }

    /// Offer the landed result. A stale settle cannot
    /// overwrite a newer press (v1
    /// `offerMessagePinResult`).
    pub(crate) fn offer_result(&mut self, raw: &PinIdentity, attempt: u64) -> bool {
        let identity = self.resolve_identity(raw);
        let Some(current) = self.entry(&identity).cloned() else {
            return false;
        };
        if current.phase != PinPhase::Busy || current.attempt != attempt {
            return false;
        }
        self.set_entry(PinEntry {
            line: pin_result_line(current.pinned).to_owned(),
            phase: PinPhase::Result,
            owner: None,
            delivered: false,
            ..current
        });
        true
    }

    /// The press failed: its toast speaks, so the busy
    /// line goes away (v1 `forgetMessagePinBusy`).
    pub(crate) fn forget_busy(&mut self, raw: &PinIdentity, attempt: u64) {
        let identity = self.resolve_identity(raw);
        if self
            .entry(&identity)
            .is_some_and(|held| held.phase == PinPhase::Busy && held.attempt == attempt)
        {
            self.delete_entry(&identity);
        }
    }

    /// Claim the current line for a mounted announcer.
    /// Idempotent for the owner (v1
    /// `claimMessagePinSpoken`).
    pub(crate) fn claim(&mut self, identity: &PinIdentity, instance: &str) -> PinClaim {
        let Some(entry) = self.entry(identity).cloned() else {
            return PinClaim::None;
        };
        if entry.delivered {
            return PinClaim::Delivered;
        }
        match entry.owner.as_deref() {
            Some(owner) if owner == instance => PinClaim::Pending,
            Some(_) => PinClaim::Other,
            None => {
                self.set_entry(PinEntry {
                    owner: Some(instance.to_owned()),
                    ..entry
                });
                PinClaim::Pending
            }
        }
    }

    /// Mark the line delivered. Only the owner of that
    /// attempt can (v1 `deliverMessagePinSpoken`).
    pub(crate) fn deliver(&mut self, identity: &PinIdentity, attempt: u64, instance: &str) -> bool {
        let Some(entry) = self.entry(identity).cloned() else {
            return false;
        };
        if entry.owner.as_deref() != Some(instance) || entry.attempt != attempt || entry.delivered {
            return false;
        }
        self.set_entry(PinEntry {
            delivered: true,
            ..entry
        });
        true
    }

    /// The claiming announcer left: a remaining one may
    /// take an undelivered line (v1
    /// `releaseMessagePinSpoken`).
    pub(crate) fn release(&mut self, identity: &PinIdentity, instance: &str) {
        if let Some(entry) = self.entry(identity).cloned()
            && entry.owner.as_deref() == Some(instance)
            && !entry.delivered
        {
            self.set_entry(PinEntry {
                owner: None,
                ..entry
            });
        }
    }

    /// A delivered result has spoken once. Clearing it
    /// after a short hold (or when its announcer
    /// leaves) keeps a later re-pin from inheriting a
    /// stale busy state in a list row (v1
    /// `forgetDeliveredMessagePinResult`).
    pub(crate) fn forget_delivered_result(
        &mut self,
        identity: &PinIdentity,
        attempt: u64,
        instance: &str,
    ) {
        if self.entry(identity).is_some_and(|held| {
            held.phase == PinPhase::Result
                && held.delivered
                && held.attempt == attempt
                && held.owner.as_deref() == Some(instance)
        }) {
            self.delete_entry(identity);
        }
    }

    /// A confirmed move: pending lines for the departed
    /// thread follow it to the continued thread on the
    /// peer machine, under its new id, for the same
    /// message. The alias is remembered even when
    /// nothing is pending, so a press settling later
    /// under the departed identity still lands on the
    /// continued entry. A delivered result already
    /// spoke once and never repeats there; a newer
    /// entry already on the continued identity wins
    /// over the moved one (v1 `rekeyMessagePinSpoken`).
    pub(crate) fn rekey(&mut self, from: &PinThreadIdentity, to: &PinThreadIdentity) {
        let source = self.resolve_thread(from);
        let target = self.resolve_thread(to);
        // A replayed confirmed move only refreshes the
        // alias. The entry already lives on the
        // continued identity, and moving it again would
        // reset its claim owner mid-delivery.
        if source == target {
            self.remember_alias(from.clone(), target);
            return;
        }
        self.remember_alias(from.clone(), target.clone());
        if source != *from {
            self.remember_alias(source.clone(), target.clone());
        }
        let sources = [from.clone(), source];
        let mut next: Vec<PinEntry> = Vec::new();
        let mut changed = false;
        for entry in &self.entries {
            if !sources.contains(&entry.identity.thread_identity()) {
                next.push(entry.clone());
                continue;
            }
            changed = true;
            if entry.phase == PinPhase::Result && entry.delivered {
                continue;
            }
            let moved = PinIdentity {
                machine: target.machine.clone(),
                thread: target.thread.clone(),
                message: entry.identity.message.clone(),
            };
            if next.iter().any(|held| held.identity == moved)
                || self.entries.iter().any(|held| {
                    held.identity == moved && !sources.contains(&held.identity.thread_identity())
                })
            {
                continue;
            }
            next.push(PinEntry {
                identity: moved,
                owner: None,
                ..entry.clone()
            });
        }
        if changed {
            self.entries = next;
        }
    }

    fn migrate_to(&mut self, identity: &PinIdentity) {
        // A departed identity never steals its line
        // back from the continued one.
        if self.resolve_identity(identity) != *identity {
            return;
        }
        if self.entry(identity).is_some() {
            return;
        }
        let Some(old) = self
            .entries
            .iter()
            .find(|entry| {
                entry.identity.thread == identity.thread
                    && entry.identity.message == identity.message
                    && entry.identity.machine != identity.machine
                    && !self
                        .registrations
                        .iter()
                        .any(|(_, registered)| *registered == entry.identity)
            })
            .cloned()
        else {
            return;
        };
        self.delete_entry(&old.identity);
        // A delivered result already spoke once; only a
        // busy press or an undelivered line needs to
        // follow the thread.
        if !(old.phase == PinPhase::Result && old.delivered) {
            self.entries.push(PinEntry {
                identity: identity.clone(),
                owner: None,
                ..old
            });
        }
    }

    /// A mounted announcer for one identity (v1
    /// `registerMessagePinAnnouncer`); pair with
    /// [`PinSpoken::unregister_announcer`] on unmount.
    pub(crate) fn register_announcer(&mut self, instance: &str, identity: &PinIdentity) {
        self.registrations.retain(|(held, _)| held != instance);
        self.registrations
            .push((instance.to_owned(), identity.clone()));
        self.migrate_to(identity);
    }

    /// The announcer left: the last one under the old
    /// machine leaving hands its line to a remaining
    /// announcer for the same thread and message on
    /// the new machine (v1's unregister closure).
    pub(crate) fn unregister_announcer(&mut self, instance: &str, identity: &PinIdentity) {
        let Some(at) = self
            .registrations
            .iter()
            .position(|(held, registered)| held == instance && registered == identity)
        else {
            return;
        };
        self.registrations.remove(at);
        let remaining: Vec<PinIdentity> = self
            .registrations
            .iter()
            .map(|(_, registered)| registered.clone())
            .filter(|registered| {
                registered.thread == identity.thread && registered.message == identity.message
            })
            .collect();
        for registered in &remaining {
            self.migrate_to(registered);
        }
    }

    /// The line `instance`'s announcer shows for
    /// `identity`: empty until this announcer owns the
    /// current line, and empty in every other pane or
    /// list showing the same message (v1
    /// `useMessagePinSpoken`'s label, minus its 50ms
    /// fill / 600ms clear timers — Rune has no timer
    /// seam in render, so the label follows the entry
    /// directly and only changes when the line does).
    pub(crate) fn spoken_for(&self, identity: &PinIdentity, instance: &str) -> &str {
        match self.entry(identity) {
            Some(entry) if entry.owner.as_deref() == Some(instance) => &entry.line,
            _ => "",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(machine: &str, thread: &str, message: &str) -> PinIdentity {
        PinIdentity::new(machine, thread, message)
    }

    fn thread(machine: &str, thread: &str) -> PinThreadIdentity {
        PinThreadIdentity {
            machine: machine.to_owned(),
            thread: thread.to_owned(),
        }
    }

    // v1 messagePinSpoken.test.ts, case for case.
    #[test]
    fn lines_name_the_press_and_result() {
        assert_eq!(pin_busy_line(On::Yes), "Pinning message.");
        assert_eq!(pin_busy_line(On::No), "Unpinning message.");
        assert_eq!(pin_result_line(On::Yes), "Message pinned.");
        assert_eq!(pin_result_line(On::No), "Message unpinned.");
    }

    #[test]
    fn one_announcer_claims_handover_and_delivered_never_repeats() {
        let mut store = PinSpoken::default();
        let pin = identity("local", "thread-a", "message-a");
        let attempt = store.offer_busy(&pin, On::Yes).unwrap();
        assert_eq!(store.claim(&pin, "transcript"), PinClaim::Pending);
        assert_eq!(store.claim(&pin, "list"), PinClaim::Other);
        store.release(&pin, "transcript");
        assert_eq!(store.claim(&pin, "list"), PinClaim::Pending);
        assert!(!store.deliver(&pin, attempt, "transcript"));
        assert!(store.deliver(&pin, attempt, "list"));
        store.release(&pin, "list");
        assert_eq!(store.claim(&pin, "transcript"), PinClaim::Delivered);

        assert!(store.offer_result(&pin, attempt));
        assert_eq!(store.entry(&pin).unwrap().line, "Message pinned.");
        assert_eq!(store.claim(&pin, "transcript"), PinClaim::Pending);
        let result_attempt = store.entry(&pin).unwrap().attempt;
        assert!(store.deliver(&pin, result_attempt, "transcript"));
        store.forget_delivered_result(&pin, result_attempt, "transcript");
        assert_eq!(store.claim(&pin, "list"), PinClaim::None);
    }

    #[test]
    fn a_press_claims_the_change_until_it_settles() {
        let mut store = PinSpoken::default();
        let pin = identity("local", "thread-a", "message-a");
        let attempt = store.offer_busy(&pin, On::No).unwrap();
        assert_eq!(store.offer_busy(&pin, On::No), None);
        assert_eq!(store.offer_busy(&pin, On::Yes), None);
        // A different message is its own press.
        assert!(
            store
                .offer_busy(&identity("local", "thread-a", "message-b"), true)
                .is_some()
        );
        // Failure releases the press for retry; its
        // toast speaks instead.
        store.forget_busy(&pin, attempt);
        assert!(store.offer_busy(&pin, On::No).is_some());
    }

    #[test]
    fn a_stale_settle_cannot_overwrite_a_newer_press() {
        let mut store = PinSpoken::default();
        let pin = identity("local", "thread-a", "message-a");
        let first = store.offer_busy(&pin, On::Yes).unwrap();
        store.forget_busy(&pin, first);
        let second = store.offer_busy(&pin, On::Yes).unwrap();
        assert!(!store.offer_result(&pin, first));
        assert_eq!(store.entry(&pin).unwrap().phase, PinPhase::Busy);
        assert!(store.offer_result(&pin, second));
    }

    #[test]
    fn identical_ids_on_different_machines_stay_independent() {
        let mut store = PinSpoken::default();
        let here = identity("local", "thread-a", "message-a");
        let away = identity("away", "thread-a", "message-a");
        store.register_announcer("here", &here);
        store.register_announcer("away", &away);
        let here_attempt = store.offer_busy(&here, On::Yes).unwrap();
        let away_attempt = store.offer_busy(&away, On::No).unwrap();
        assert!(store.offer_result(&here, here_attempt));
        assert_eq!(store.entry(&here).unwrap().line, "Message pinned.");
        assert_eq!(store.entry(&away).unwrap().line, "Unpinning message.");
        assert!(store.offer_result(&away, away_attempt));
        assert_eq!(store.entry(&away).unwrap().line, "Message unpinned.");
        store.unregister_announcer("here", &here);
        store.unregister_announcer("away", &away);
    }

    #[test]
    fn a_pending_line_follows_a_move_once_no_announcer_remains() {
        let mut store = PinSpoken::default();
        let old = identity("old-machine", "thread-a", "message-a");
        let new = identity("new-machine", "thread-a", "message-a");
        store.register_announcer("old-pane", &old);
        let attempt = store.offer_busy(&old, On::Yes).unwrap();
        assert!(store.offer_result(&old, attempt));
        // The new pane opens beside the old one: it
        // must not steal the line.
        store.register_announcer("new-pane", &new);
        assert!(store.entry(&old).is_some());
        assert!(store.entry(&new).is_none());
        // The old pane leaves: the remaining announcer
        // inherits the result.
        store.unregister_announcer("old-pane", &old);
        assert!(store.entry(&old).is_none());
        assert_eq!(store.entry(&new).unwrap().line, "Message pinned.");
        assert_eq!(store.claim(&new, "new-pane"), PinClaim::Pending);
        store.unregister_announcer("new-pane", &new);
    }

    #[test]
    fn a_confirmed_move_rekeys_a_pending_line() {
        let mut store = PinSpoken::default();
        let departed = identity("machine-1", "thread-1", "message-a");
        let continued = identity("machine-2", "thread-2", "message-a");
        store.register_announcer("old-pane", &departed);
        let attempt = store.offer_busy(&departed, On::Yes).unwrap();
        assert!(store.offer_result(&departed, attempt));
        store.rekey(
            &thread("machine-1", "thread-1"),
            &thread("machine-2", "thread-2"),
        );
        assert!(store.entry(&departed).is_none());
        assert_eq!(store.entry(&continued).unwrap().line, "Message pinned.");
        store.unregister_announcer("old-pane", &departed);
        store.register_announcer("new-pane", &continued);
        assert_eq!(store.claim(&continued, "new-pane"), PinClaim::Pending);
        assert!(store.deliver(&continued, attempt, "new-pane"));
        assert_eq!(store.claim(&continued, "another-pane"), PinClaim::Delivered);
    }

    #[test]
    fn replaying_the_confirmed_move_keeps_the_claim_owner() {
        let mut store = PinSpoken::default();
        let departed = identity("machine-1", "thread-1", "message-a");
        let continued = identity("machine-2", "thread-2", "message-a");
        let attempt = store.offer_busy(&departed, On::Yes).unwrap();
        assert!(store.offer_result(&departed, attempt));
        store.rekey(
            &thread("machine-1", "thread-1"),
            &thread("machine-2", "thread-2"),
        );
        assert_eq!(store.claim(&continued, "new-pane"), PinClaim::Pending);
        // The confirmed-move observer replays on later
        // list changes.
        store.rekey(
            &thread("machine-1", "thread-1"),
            &thread("machine-2", "thread-2"),
        );
        assert_eq!(store.claim(&continued, "another-pane"), PinClaim::Other);
        assert!(store.deliver(&continued, attempt, "new-pane"));
    }

    #[test]
    fn a_press_settling_after_the_move_lands_on_the_continued_thread() {
        let mut store = PinSpoken::default();
        let departed = identity("machine-1", "thread-1", "message-a");
        let continued = identity("machine-2", "thread-2", "message-a");
        let attempt = store.offer_busy(&departed, On::No).unwrap();
        store.rekey(
            &thread("machine-1", "thread-1"),
            &thread("machine-2", "thread-2"),
        );
        assert_eq!(store.entry(&continued).unwrap().line, "Unpinning message.");
        assert!(store.offer_result(&departed, attempt));
        assert_eq!(store.entry(&continued).unwrap().line, "Message unpinned.");
        // A second move chains: settling under the
        // first identity still lands.
        let third = identity("machine-3", "thread-3", "message-a");
        store.rekey(
            &thread("machine-2", "thread-2"),
            &thread("machine-3", "thread-3"),
        );
        assert_eq!(store.entry(&third).unwrap().line, "Message unpinned.");
        assert_eq!(store.claim(&third, "third-pane"), PinClaim::Pending);
    }

    #[test]
    fn a_failed_press_after_the_move_forgets_the_continued_busy_entry() {
        let mut store = PinSpoken::default();
        let departed = identity("machine-1", "thread-1", "message-a");
        let continued = identity("machine-2", "thread-2", "message-a");
        let attempt = store.offer_busy(&departed, On::Yes).unwrap();
        store.rekey(
            &thread("machine-1", "thread-1"),
            &thread("machine-2", "thread-2"),
        );
        store.forget_busy(&departed, attempt);
        assert!(store.entry(&continued).is_none());
    }

    #[test]
    fn rekeying_leaves_an_identical_thread_id_on_the_peer_independent() {
        let mut store = PinSpoken::default();
        let here = identity("machine-1", "thread-1", "message-a");
        let identical = identity("machine-2", "thread-1", "message-a");
        let continued = identity("machine-2", "thread-2", "message-a");
        store.register_announcer("here", &here);
        store.register_announcer("identical", &identical);
        let here_attempt = store.offer_busy(&here, On::Yes).unwrap();
        let identical_attempt = store.offer_busy(&identical, On::No).unwrap();
        store.rekey(
            &thread("machine-1", "thread-1"),
            &thread("machine-2", "thread-2"),
        );
        assert_eq!(store.entry(&identical).unwrap().line, "Unpinning message.");
        assert_eq!(store.entry(&continued).unwrap().line, "Pinning message.");
        assert!(store.offer_result(&identical, identical_attempt));
        assert!(store.offer_result(&here, here_attempt));
        assert_eq!(store.entry(&identical).unwrap().line, "Message unpinned.");
        assert_eq!(store.entry(&continued).unwrap().line, "Message pinned.");
        store.unregister_announcer("here", &here);
        store.unregister_announcer("identical", &identical);
    }

    #[test]
    fn a_delivered_result_never_repeats_on_the_continued_thread() {
        let mut store = PinSpoken::default();
        let departed = identity("machine-1", "thread-1", "message-a");
        let continued = identity("machine-2", "thread-2", "message-a");
        let attempt = store.offer_busy(&departed, On::Yes).unwrap();
        assert!(store.offer_result(&departed, attempt));
        assert_eq!(store.claim(&departed, "old-pane"), PinClaim::Pending);
        assert!(store.deliver(&departed, attempt, "old-pane"));
        store.rekey(
            &thread("machine-1", "thread-1"),
            &thread("machine-2", "thread-2"),
        );
        assert!(store.entry(&continued).is_none());
    }

    #[test]
    fn move_aliases_are_bounded_oldest_evicted_first() {
        let mut store = PinSpoken::default();
        for n in 0..33 {
            store.rekey(
                &thread("machine-1", &format!("thread-{n}")),
                &thread("machine-2", &format!("continued-{n}")),
            );
        }
        // The newest alias still routes a press to the
        // continued thread.
        assert!(
            store
                .offer_busy(&identity("machine-1", "thread-32", "message-a"), true)
                .is_some()
        );
        assert!(
            store
                .entry(&identity("machine-2", "continued-32", "message-a"))
                .is_some()
        );
        // The oldest was evicted, so its press stays
        // under the departed identity.
        assert!(
            store
                .offer_busy(&identity("machine-1", "thread-0", "message-a"), true)
                .is_some()
        );
        assert!(
            store
                .entry(&identity("machine-1", "thread-0", "message-a"))
                .is_some()
        );
        assert!(
            store
                .entry(&identity("machine-2", "continued-0", "message-a"))
                .is_none()
        );
    }

    #[test]
    fn a_result_settling_while_away_waits_for_a_returning_announcer() {
        let mut store = PinSpoken::default();
        let pin = identity("local", "thread-a", "message-a");
        let attempt = store.offer_busy(&pin, On::No).unwrap();
        assert!(store.offer_result(&pin, attempt));
        store.register_announcer("returning-list", &pin);
        assert_eq!(store.claim(&pin, "returning-list"), PinClaim::Pending);
        store.unregister_announcer("returning-list", &pin);
    }
}
