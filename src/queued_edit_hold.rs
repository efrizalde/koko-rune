//! The desktop's side of the daemon edit hold on a
//! queued follow-up (`queue.edit_lock`, v1
//! `composer/queuedEditHold.ts` at `4dcaca7`): while a
//! queued edit is open, the row must not dispatch,
//! even when the person switches threads and the
//! composer unmounts. The hold therefore lives here,
//! keyed by thread and row, not in the composer:
//! unmounting keeps it, and only the edit ending
//! (save, cancel, the row leaving or changing, the
//! thread archiving) releases it. The daemon lease is
//! 600 seconds; renewing every 120 seconds keeps a
//! long edit held, and a window that closes without
//! releasing still frees the queue when the lease
//! lapses.
//!
//! v1 injects promise calls and timers; Rune's calls
//! ride the features outbox and settle back through
//! `apply`, so this is the same state machine with
//! the clock and the effects made explicit: methods
//! return [`Action`]s for the caller to queue, and
//! settles come back through [`QueuedEditHolds::lock_settled`]
//! / [`QueuedEditHolds::unlock_settled`]. The rules
//! are v1's, case for case (see the tests, which
//! mirror `queuedEditHold.test.ts`).

/// Daemon feature naming the hold (v1
/// `QUEUE_EDIT_LOCK_FEATURE`).
pub const QUEUE_EDIT_LOCK_FEATURE: &str = "queue.edit_lock.v1";
/// Renew beat: re-lock a confirmed hold, or retry a
/// wanted one (v1 `renewMs` default).
pub const RENEW_MS: u64 = 120_000;
/// Retry beat after a failed lock or unlock (v1
/// `retryMs` default).
pub const RETRY_MS: u64 = 15_000;

/// A confirmed hold's receipt (v1 `QueueEditReceipt`):
/// the unlock resend is accepted only while device,
/// thread, session and queue version still match a
/// live holder, so a stale receipt cannot release
/// another device's edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    /// Owning thread.
    pub thread_id: String,
    /// Queued row id.
    pub id: String,
    /// This hold's session id.
    pub session_id: String,
    /// Queue version the daemon confirmed.
    pub queue_version: String,
}

/// One daemon call the caller must queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// `queue.edit_lock {thread_id, id, session_id}`.
    Lock {
        /// Owning thread.
        thread_id: String,
        /// Queued row id.
        id: String,
        /// This hold's session id.
        session_id: String,
    },
    /// `queue.edit_unlock` with the confirmed receipt.
    Unlock(Receipt),
}

#[derive(Debug, Clone)]
struct Hold {
    thread_id: String,
    id: String,
    session_id: String,
    receipt: Option<Receipt>,
    /// Fingerprint of the row when editing began; a
    /// change elsewhere ends the hold.
    fingerprint: Option<String>,
    attempt_in_flight: bool,
    next_renew_ms: u64,
    retry_at_ms: Option<u64>,
}

/// A hold released while its lock was still landing:
/// unlock after it settles, so the landing lock
/// cannot resurrect a released hold (v1 `release`).
#[derive(Debug, Clone)]
struct Settling {
    thread_id: String,
    id: String,
    session_id: String,
}

/// All queued-edit holds this window wants, plus the
/// unlocks that could not land yet (v1
/// `QueuedEditHolds` + `PendingQueueUnlocks`).
#[derive(Debug, Clone)]
pub struct QueuedEditHolds {
    holds: Vec<Hold>,
    settling: Vec<Settling>,
    /// Receipts whose unlock did not land, one per
    /// session; resent unlock-only, never the save
    /// and never a send.
    pending_unlocks: Vec<Receipt>,
    /// Sessions with an unlock call out right now;
    /// overlapping flushes never send one twice.
    unlocks_in_flight: Vec<String>,
    unlock_retry_at_ms: Option<u64>,
    renew_ms: u64,
    retry_ms: u64,
}

impl Default for QueuedEditHolds {
    fn default() -> Self {
        Self::new(RENEW_MS, RETRY_MS)
    }
}

impl QueuedEditHolds {
    /// Holds renewing every `renew_ms`, retrying
    /// failed calls every `retry_ms` (v1 constructor).
    pub fn new(renew_ms: u64, retry_ms: u64) -> Self {
        Self {
            holds: Vec::new(),
            settling: Vec::new(),
            pending_unlocks: Vec::new(),
            unlocks_in_flight: Vec::new(),
            unlock_retry_at_ms: None,
            renew_ms,
            retry_ms,
        }
    }

    /// Whether a hold is wanted for this row.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "v1 model port; surface wiring owed")
    )]
    pub fn has(&self, thread_id: &str, id: &str) -> bool {
        self.holds
            .iter()
            .any(|hold| hold.thread_id == thread_id && hold.id == id)
    }

    /// Whether anything is held, settling or waiting
    /// to unlock; the poll keeps ticking while so.
    pub fn is_empty(&self) -> bool {
        self.holds.is_empty() && self.settling.is_empty() && self.pending_unlocks.is_empty()
    }

    /// Take (or keep) the hold for one row (v1
    /// `acquire`). `session_id` names a fresh hold
    /// only; re-acquiring keeps the session and
    /// renews at once, so returning to the thread
    /// after a long absence re-locks before the next
    /// renew beat. An attempt already landing is
    /// shared, never doubled. The caller learns the
    /// outcome from `lock_settled`: a fresh edit
    /// whose first lock fails must not open unheld
    /// (the caller releases, cancelling the retry),
    /// while a restored edit keeps wanting the hold
    /// and the retry takes it.
    pub fn acquire(
        &mut self,
        thread_id: &str,
        id: &str,
        fingerprint: Option<&str>,
        session_id: String,
        now_ms: u64,
    ) -> Vec<Action> {
        let index = match self
            .holds
            .iter()
            .position(|hold| hold.thread_id == thread_id && hold.id == id)
        {
            Some(index) => {
                if let Some(fingerprint) = fingerprint {
                    self.holds[index].fingerprint = Some(fingerprint.to_owned());
                }
                index
            }
            None => {
                self.holds.push(Hold {
                    thread_id: thread_id.to_owned(),
                    id: id.to_owned(),
                    session_id,
                    receipt: None,
                    fingerprint: fingerprint.map(str::to_owned),
                    attempt_in_flight: false,
                    next_renew_ms: now_ms.saturating_add(self.renew_ms),
                    retry_at_ms: None,
                });
                self.holds.len() - 1
            }
        };
        self.attempt(index)
    }

    fn attempt(&mut self, index: usize) -> Vec<Action> {
        let hold = &mut self.holds[index];
        if hold.attempt_in_flight {
            return Vec::new();
        }
        hold.attempt_in_flight = true;
        vec![Action::Lock {
            thread_id: hold.thread_id.clone(),
            id: hold.id.clone(),
            session_id: hold.session_id.clone(),
        }]
    }

    /// A lock call settled. `Ok` carries the daemon's
    /// `queue_version`. A failed attempt keeps the
    /// hold wanted and schedules the retry (v1
    /// `scheduleRetry`); only the caller giving up
    /// (`release`) cancels it, so no hold leaks and
    /// none is silently dropped.
    pub fn lock_settled(
        &mut self,
        thread_id: &str,
        id: &str,
        session_id: &str,
        result: Result<String, String>,
        now_ms: u64,
    ) -> Vec<Action> {
        if let Some(index) = self.settling.iter().position(|row| {
            row.thread_id == thread_id && row.id == id && row.session_id == session_id
        }) {
            self.settling.remove(index);
            return match result {
                Ok(queue_version) => self.unlock(Receipt {
                    thread_id: thread_id.to_owned(),
                    id: id.to_owned(),
                    session_id: session_id.to_owned(),
                    queue_version,
                }),
                Err(_) => Vec::new(),
            };
        }
        let Some(hold) = self.holds.iter_mut().find(|hold| {
            hold.thread_id == thread_id && hold.id == id && hold.session_id == session_id
        }) else {
            return Vec::new();
        };
        hold.attempt_in_flight = false;
        match result {
            Ok(queue_version) => {
                hold.receipt = Some(Receipt {
                    thread_id: thread_id.to_owned(),
                    id: id.to_owned(),
                    session_id: session_id.to_owned(),
                    queue_version,
                });
                hold.next_renew_ms = now_ms.saturating_add(self.renew_ms);
                hold.retry_at_ms = None;
            }
            Err(_) => {
                if hold.retry_at_ms.is_none() {
                    hold.retry_at_ms = Some(now_ms.saturating_add(self.retry_ms));
                }
            }
        }
        Vec::new()
    }

    /// End one hold (v1 `release`). An unlock that
    /// cannot land is resent unlock-only, like the
    /// phone's.
    pub fn release(&mut self, thread_id: &str, id: &str) -> Vec<Action> {
        let Some(index) = self
            .holds
            .iter()
            .position(|hold| hold.thread_id == thread_id && hold.id == id)
        else {
            return Vec::new();
        };
        let hold = self.holds.remove(index);
        if hold.attempt_in_flight {
            self.settling.push(Settling {
                thread_id: hold.thread_id,
                id: hold.id,
                session_id: hold.session_id,
            });
            Vec::new()
        } else if let Some(receipt) = hold.receipt {
            self.unlock(receipt)
        } else {
            Vec::new()
        }
    }

    /// Archiving a thread releases only its holds
    /// (v1 `releaseThread`).
    pub fn release_thread(&mut self, thread_id: &str) -> Vec<Action> {
        let ids: Vec<String> = self
            .holds
            .iter()
            .filter(|hold| hold.thread_id == thread_id)
            .map(|hold| hold.id.clone())
            .collect();
        ids.iter()
            .flat_map(|id| self.release(thread_id, id))
            .collect()
    }

    /// Release every hold (v1 `releaseAll`, the
    /// window closing on its way out; the daemon
    /// lease is the backstop).
    pub fn release_all(&mut self) -> Vec<Action> {
        let rows: Vec<(String, String)> = self
            .holds
            .iter()
            .map(|hold| (hold.thread_id.clone(), hold.id.clone()))
            .collect();
        rows.iter()
            .flat_map(|(thread_id, id)| self.release(thread_id, id))
            .collect()
    }

    /// Resend every pending unlock now instead of at
    /// its retry beat: the quit flush, where no beat
    /// is coming. One already in flight is not
    /// doubled.
    pub fn flush_pending_unlocks(&mut self) -> Vec<Action> {
        self.unlock_retry_at_ms = None;
        let due: Vec<Receipt> = self
            .pending_unlocks
            .iter()
            .filter(|receipt| !self.unlocks_in_flight.contains(&receipt.session_id))
            .cloned()
            .collect();
        due.into_iter()
            .flat_map(|receipt| self.unlock(receipt))
            .collect()
    }

    /// Nothing held, settling, pending or in flight:
    /// every unlock this window owed has landed or
    /// been answered. The quit grace waits for this.
    pub fn quiescent(&self) -> bool {
        self.is_empty() && self.unlocks_in_flight.is_empty()
    }

    /// The row changed: when it no longer matches the
    /// edit that began here, the hold ends and the
    /// edited text stays a draft (v1 `noteRowChanged`).
    pub fn note_row_changed(
        &mut self,
        thread_id: &str,
        id: &str,
        fingerprint: &str,
    ) -> Vec<Action> {
        let changed = self.holds.iter().any(|hold| {
            hold.thread_id == thread_id
                && hold.id == id
                && hold
                    .fingerprint
                    .as_deref()
                    .is_some_and(|began| began != fingerprint)
        });
        if changed {
            self.release(thread_id, id)
        } else {
            Vec::new()
        }
    }

    /// One clock beat: renew confirmed holds, retry
    /// wanted ones, resend pending unlocks (v1's
    /// renew interval + retry timers). A failed beat
    /// keeps the hold for the next; the release paths
    /// settle a row that is gone, never a silent drop
    /// of a wanted hold.
    pub fn tick(&mut self, now_ms: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        for index in 0..self.holds.len() {
            let hold = &self.holds[index];
            let due = !hold.attempt_in_flight
                && (hold.retry_at_ms.is_some_and(|at| at <= now_ms)
                    || hold.next_renew_ms <= now_ms);
            if due {
                self.holds[index].retry_at_ms = None;
                actions.extend(self.attempt(index));
            }
        }
        if self.unlock_retry_at_ms.is_some_and(|at| at <= now_ms) {
            self.unlock_retry_at_ms = None;
            let due: Vec<Receipt> = self
                .pending_unlocks
                .iter()
                .filter(|receipt| !self.unlocks_in_flight.contains(&receipt.session_id))
                .cloned()
                .collect();
            for receipt in due {
                actions.extend(self.unlock(receipt));
            }
        }
        actions
    }

    fn unlock(&mut self, receipt: Receipt) -> Vec<Action> {
        if self.unlocks_in_flight.contains(&receipt.session_id) {
            return Vec::new();
        }
        self.unlocks_in_flight.push(receipt.session_id.clone());
        vec![Action::Unlock(receipt)]
    }

    /// An unlock call settled. Any answer from the
    /// daemon settles the receipt, released or stale;
    /// only a failed call (the connection is still
    /// down) keeps it for the next resend (v1
    /// `PendingQueueUnlocks::flush`).
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1 model port; bool fields mirror v1"
    )]
    pub fn unlock_settled(&mut self, receipt: &Receipt, landed: bool, now_ms: u64) -> Vec<Action> {
        self.unlocks_in_flight
            .retain(|session| session != &receipt.session_id);
        if landed {
            self.pending_unlocks
                .retain(|row| row.session_id != receipt.session_id);
        } else {
            if !self
                .pending_unlocks
                .iter()
                .any(|row| row.session_id == receipt.session_id)
            {
                self.pending_unlocks.push(receipt.clone());
            }
            if self.unlock_retry_at_ms.is_none() {
                self.unlock_retry_at_ms = Some(now_ms.saturating_add(self.retry_ms));
            }
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{Action, QueuedEditHolds, Receipt};

    fn lock(thread_id: &str, id: &str, session_id: &str) -> Action {
        Action::Lock {
            thread_id: thread_id.to_owned(),
            id: id.to_owned(),
            session_id: session_id.to_owned(),
        }
    }

    fn unlock(thread_id: &str, id: &str, session_id: &str, queue_version: &str) -> Action {
        Action::Unlock(Receipt {
            thread_id: thread_id.to_owned(),
            id: id.to_owned(),
            session_id: session_id.to_owned(),
            queue_version: queue_version.to_owned(),
        })
    }

    fn confirm(holds: &mut QueuedEditHolds, thread_id: &str, id: &str, session_id: &str, now: u64) {
        let actions = holds.lock_settled(thread_id, id, session_id, Ok("v1".to_owned()), now);
        assert!(actions.is_empty());
    }

    #[test]
    fn acquiring_holds_the_row_and_releasing_unlocks_the_confirmed_receipt() {
        let mut holds = QueuedEditHolds::new(10_000, 5);
        let actions = holds.acquire("thread-1", "q1", Some("fp1"), "session-1".into(), 0);
        assert_eq!(actions, vec![lock("thread-1", "q1", "session-1")]);
        confirm(&mut holds, "thread-1", "q1", "session-1", 0);
        assert!(holds.has("thread-1", "q1"));
        // Returning to the same edit renews the same
        // session at once.
        let actions = holds.acquire("thread-1", "q1", Some("fp1"), "session-2".into(), 10);
        assert_eq!(actions, vec![lock("thread-1", "q1", "session-1")]);
        confirm(&mut holds, "thread-1", "q1", "session-1", 10);
        let actions = holds.release("thread-1", "q1");
        assert_eq!(actions, vec![unlock("thread-1", "q1", "session-1", "v1")]);
        assert!(!holds.has("thread-1", "q1"));
    }

    #[test]
    fn the_hold_renews_while_the_edit_stays_open_across_unmounts() {
        let mut holds = QueuedEditHolds::new(5, 5);
        holds.acquire("thread-1", "q1", None, "session-1".into(), 0);
        confirm(&mut holds, "thread-1", "q1", "session-1", 0);
        // No release on unmount: the renew beats keep
        // landing on the same session.
        assert!(holds.tick(4).is_empty());
        assert_eq!(holds.tick(5), vec![lock("thread-1", "q1", "session-1")]);
        confirm(&mut holds, "thread-1", "q1", "session-1", 5);
        assert_eq!(holds.tick(11), vec![lock("thread-1", "q1", "session-1")]);
        confirm(&mut holds, "thread-1", "q1", "session-1", 11);
        assert_eq!(
            holds.release_all(),
            vec![unlock("thread-1", "q1", "session-1", "v1")]
        );
    }

    #[test]
    fn a_failed_first_lock_then_a_wanted_hold_retries_until_it_lands() {
        let mut holds = QueuedEditHolds::new(10_000, 5);
        holds.acquire("thread-1", "q1", None, "session-1".into(), 0);
        holds.lock_settled("thread-1", "q1", "session-1", Err("offline".into()), 0);
        // A restored edit keeps wanting the hold; the
        // retry takes it.
        assert!(holds.has("thread-1", "q1"));
        assert!(holds.tick(4).is_empty());
        assert_eq!(holds.tick(5), vec![lock("thread-1", "q1", "session-1")]);
        confirm(&mut holds, "thread-1", "q1", "session-1", 5);
        assert_eq!(
            holds.release("thread-1", "q1"),
            vec![unlock("thread-1", "q1", "session-1", "v1")]
        );
    }

    #[test]
    fn giving_up_after_a_failed_lock_cancels_the_retry_so_no_hold_leaks() {
        let mut holds = QueuedEditHolds::new(10_000, 5);
        holds.acquire("thread-1", "q1", None, "session-1".into(), 0);
        holds.lock_settled("thread-1", "q1", "session-1", Err("offline".into()), 0);
        assert!(holds.release("thread-1", "q1").is_empty());
        assert!(holds.tick(15).is_empty());
        assert!(holds.is_empty());
    }

    #[test]
    fn releasing_while_the_lock_is_landing_unlocks_as_soon_as_it_confirms() {
        let mut holds = QueuedEditHolds::new(10_000, 5);
        holds.acquire("thread-1", "q1", None, "session-1".into(), 0);
        assert!(holds.release("thread-1", "q1").is_empty());
        let actions = holds.lock_settled("thread-1", "q1", "session-1", Ok("v9".to_owned()), 1);
        assert_eq!(actions, vec![unlock("thread-1", "q1", "session-1", "v9")]);
    }

    #[test]
    #[expect(clippy::panic, reason = "test asserts the queued unlock shape")]
    fn an_unlock_that_cannot_land_is_resent_unlock_only_until_the_daemon_answers() {
        let mut holds = QueuedEditHolds::new(10_000, 5);
        holds.acquire("thread-1", "q1", None, "session-1".into(), 0);
        confirm(&mut holds, "thread-1", "q1", "session-1", 0);
        let actions = holds.release("thread-1", "q1");
        assert_eq!(actions, vec![unlock("thread-1", "q1", "session-1", "v1")]);
        let Action::Unlock(receipt) = &actions[0] else {
            panic!("unlock action");
        };
        holds.unlock_settled(receipt, false, 0);
        assert!(holds.tick(4).is_empty());
        // The resend is the unlock alone, no re-lock.
        assert_eq!(
            holds.tick(5),
            vec![unlock("thread-1", "q1", "session-1", "v1")]
        );
        holds.unlock_settled(receipt, true, 5);
        assert!(holds.tick(20).is_empty());
        assert!(holds.is_empty());
    }

    #[test]
    fn a_row_changed_elsewhere_ends_the_hold_the_same_row_does_not() {
        let mut holds = QueuedEditHolds::new(10_000, 5);
        holds.acquire("thread-1", "q1", Some("fp1"), "session-1".into(), 0);
        confirm(&mut holds, "thread-1", "q1", "session-1", 0);
        assert!(holds.note_row_changed("thread-1", "q1", "fp1").is_empty());
        assert!(holds.has("thread-1", "q1"));
        assert_eq!(
            holds.note_row_changed("thread-1", "q1", "fp2"),
            vec![unlock("thread-1", "q1", "session-1", "v1")]
        );
        assert!(!holds.has("thread-1", "q1"));
    }

    #[test]
    fn archiving_a_thread_releases_only_its_holds() {
        let mut holds = QueuedEditHolds::new(10_000, 5);
        holds.acquire("thread-1", "q1", None, "session-1".into(), 0);
        holds.acquire("thread-2", "q2", None, "session-2".into(), 0);
        confirm(&mut holds, "thread-1", "q1", "session-1", 0);
        confirm(&mut holds, "thread-2", "q2", "session-2", 0);
        assert_eq!(
            holds.release_thread("thread-1"),
            vec![unlock("thread-1", "q1", "session-1", "v1")]
        );
        assert!(!holds.has("thread-1", "q1"));
        assert!(holds.has("thread-2", "q2"));
        assert_eq!(
            holds.release_all(),
            vec![unlock("thread-2", "q2", "session-2", "v1")]
        );
    }

    #[test]
    fn quit_flush_releases_every_hold_and_resends_pending_unlocks() {
        // Window closing (v1 `beforeExit` ->
        // `releaseAll`): confirmed holds unlock at
        // once, a lock still landing unlocks when it
        // confirms, and an unlock that failed earlier
        // is resent now instead of at its retry beat.
        // Quiescent only once every unlock is answered.
        let mut holds = QueuedEditHolds::new(10_000, 5_000);
        holds.acquire("thread-1", "q1", None, "session-1".into(), 0);
        confirm(&mut holds, "thread-1", "q1", "session-1", 0);
        holds.acquire("thread-2", "q2", None, "session-2".into(), 0);
        holds.acquire("thread-3", "q3", None, "session-3".into(), 0);
        confirm(&mut holds, "thread-3", "q3", "session-3", 0);
        let actions = holds.release("thread-3", "q3");
        let Action::Unlock(receipt3) = &actions[0] else {
            panic!("unlock action");
        };
        let receipt3 = receipt3.clone();
        holds.unlock_settled(&receipt3, false, 0);
        assert!(!holds.quiescent());
        // The quit flush: q1 unlocks, q2 is settling,
        // q3's pending unlock resends without waiting
        // for the 5s retry beat.
        assert_eq!(
            holds.release_all(),
            vec![unlock("thread-1", "q1", "session-1", "v1")]
        );
        assert_eq!(
            holds.flush_pending_unlocks(),
            vec![unlock("thread-3", "q3", "session-3", "v1")]
        );
        assert!(holds.flush_pending_unlocks().is_empty(), "not doubled");
        assert!(!holds.quiescent(), "settling + in flight");
        // q2's lock confirms during the grace: its
        // unlock goes out, then answers clear the rest.
        assert_eq!(
            holds.lock_settled("thread-2", "q2", "session-2", Ok("v2".into()), 1),
            vec![unlock("thread-2", "q2", "session-2", "v2")]
        );
        for (thread, id, session, version) in [
            ("thread-1", "q1", "session-1", "v1"),
            ("thread-2", "q2", "session-2", "v2"),
            ("thread-3", "q3", "session-3", "v1"),
        ] {
            let Action::Unlock(receipt) = unlock(thread, id, session, version) else {
                panic!("unlock action");
            };
            holds.unlock_settled(&receipt, true, 2);
        }
        assert!(holds.quiescent());
    }
}
