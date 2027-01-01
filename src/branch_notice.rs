//! The branch-resume notice (#199), ported from v1
//! `packages/koko-client/src/branchNotice.ts` +
//! `composer/BranchNotice.tsx` at `4dcaca7`: a settled
//! local thread records the branch its checkout was on
//! when it last ran (`Thread.branch`). When the checkout
//! has since switched branches, sending would silently
//! resume the thread on the new branch, so the composer
//! names both branches first. The notice is
//! informational only: it never blocks sending, and the
//! send itself records the current branch on the thread.
//!
//! The checkout's branch is read through `git.branches`,
//! cached briefly per project and refreshed when the
//! window becomes visible again (the usual way back from
//! switching branches in a terminal) and on a slow tick
//! while settled, never on a keystroke and never during
//! a running turn. [`Reads`] is that cache/refresh state
//! as pure data the poll drives; the read itself rides a
//! features call whose daemon arm applies the
//! negative-cache rule (a denied/gone checkout is
//! remembered for the miss window and shows no stale
//! branch, a transient failure keeps the last known one).

/// How long a project's read answers from cache (v1
/// `CACHE_MS`).
pub const CACHE_MS: u64 = 5_000;
/// The settled re-read tick (v1 `REFRESH_MS`).
pub const REFRESH_MS: u64 = 15_000;

/// The slice of a thread the notice reads (v1
/// `BranchNoticeThread`): status settled to idle/failed,
/// a recorded worktree, group members, the recorded
/// branch.
#[derive(Debug, Clone, Copy)]
pub struct Facts<'a> {
    /// Wire status is `idle` or `failed`.
    pub settled_status: bool,
    /// The thread runs in its own worktree.
    pub worktree: bool,
    /// The thread is a group (members non-empty).
    pub group: bool,
    /// Branch the thread last ran on (wire `branch`).
    pub branch: Option<&'a str>,
}

/// The mismatch to show (v1 `BranchMismatch`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
    /// The branch the thread last ran on.
    pub thread_branch: String,
    /// The branch the checkout is on now; sending
    /// resumes the thread here.
    pub current_branch: String,
}

/// Whether the thread could show the notice at all,
/// before reading the checkout's branch (v1
/// `branchNoticeEligible`).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn eligible(facts: &Facts<'_>, remote: bool) -> bool {
    if remote || !facts.settled_status {
        return false;
    }
    if facts.worktree || facts.group {
        return false;
    }
    facts.branch.is_some_and(|branch| !branch.trim().is_empty())
}

/// The mismatch to show, or `None` when there is
/// nothing to warn about: the thread is still running
/// (or archived), it runs in a worktree or a group
/// (those carry their own branch state), it belongs to
/// another machine, no branch was recorded for it, the
/// checkout's branch is unknown (detached or not a
/// repository), or both branches match (v1
/// `branchMismatch`).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn mismatch(facts: &Facts<'_>, current: Option<&str>, remote: bool) -> Option<Mismatch> {
    if !eligible(facts, remote) {
        return None;
    }
    let thread_branch = facts.branch?.trim();
    let current = current?.trim();
    if thread_branch.is_empty() || current.is_empty() || thread_branch == current {
        return None;
    }
    Some(Mismatch {
        thread_branch: thread_branch.to_owned(),
        current_branch: current.to_owned(),
    })
}

/// The notice line, naming both branches and what
/// sending does (v1 `branchNoticeText`); the tray's tip
/// and label. The painted line drops the leading
/// "This thread" (v1 `BranchNoticeView`).
pub fn text(mismatch: &Mismatch) -> String {
    format!(
        "This thread last ran on {} \u{2192} now on {}. Sending resumes it on {}.",
        mismatch.thread_branch, mismatch.current_branch, mismatch.current_branch
    )
}

/// The painted tray line (v1 `BranchNoticeView`).
pub fn line(mismatch: &Mismatch) -> String {
    format!(
        "Last ran on {} \u{2192} now on {}. Sending resumes it on {}.",
        mismatch.thread_branch, mismatch.current_branch, mismatch.current_branch
    )
}

/// What the poll is watching: the open thread's notice
/// identity (v1 effect deps: eligible, thread id,
/// recorded branch, project). A change re-reads
/// (non-forced); the tick and visibility refreshes ride
/// the same watch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Watch {
    /// Open thread id.
    pub thread_id: String,
    /// Recorded branch the notice compares against.
    pub branch: String,
    /// Own project whose checkout is read.
    pub project_id: String,
}

/// One project's cached read (v1 module `cache` +
/// `inflight`).
#[derive(Debug, Clone)]
struct Entry {
    branch: Option<String>,
    at_ms: u64,
    inflight: bool,
}

/// Per-project read cache plus the watch's refresh
/// clocks (v1 `BranchNotice` effect: read on mount /
/// identity change, forced on becoming visible, forced
/// on the 15s tick while visible).
#[derive(Debug, Default)]
pub struct Reads {
    entries: Vec<(String, Entry)>,
    watch: Option<Watch>,
    next_tick_ms: u64,
    was_visible: bool,
}

impl Reads {
    /// The last read branch for a project, when known.
    pub fn current(&self, project_id: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(kept, _)| kept == project_id)
            .and_then(|(_, entry)| entry.branch.as_deref())
    }

    /// One poll beat. `watch` is `Some` only while the
    /// open thread is eligible (settled, local,
    /// non-free-chat, recorded branch, composer up);
    /// returns the project to read now, if any. The
    /// caller sends exactly one read for it and settles
    /// through [`Reads::settle`] /
    /// [`Reads::settle_keep`].
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn poll(&mut self, watch: Option<Watch>, visible: bool, now_ms: u64) -> Option<String> {
        let became_visible = visible && !self.was_visible;
        self.was_visible = visible;
        let Some(watch) = watch else {
            // Effect cleanup: the next eligible beat is a
            // fresh mount and re-reads (cache-gated).
            self.watch = None;
            return None;
        };
        let changed = self.watch.as_ref() != Some(&watch);
        if changed {
            self.watch = Some(watch.clone());
            self.next_tick_ms = now_ms.saturating_add(REFRESH_MS);
            return self.read(&watch.project_id, false, now_ms);
        }
        if became_visible {
            return self.read(&watch.project_id, true, now_ms);
        }
        if now_ms >= self.next_tick_ms {
            // The interval keeps its cadence whether or
            // not this beat could read (v1 setInterval +
            // visibility check inside).
            let beats = (now_ms - self.next_tick_ms) / REFRESH_MS + 1;
            self.next_tick_ms = self
                .next_tick_ms
                .saturating_add(beats.saturating_mul(REFRESH_MS));
            if visible {
                return self.read(&watch.project_id, true, now_ms);
            }
        }
        None
    }

    /// v1 `readCurrentBranch`'s cache gate: a fresh
    /// non-forced hit answers without a read, and one
    /// read in flight per project absorbs the rest.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    fn read(&mut self, project_id: &str, force: bool, now_ms: u64) -> Option<String> {
        if let Some((_, entry)) = self.entries.iter_mut().find(|(kept, _)| kept == project_id) {
            if entry.inflight {
                return None;
            }
            if !force && now_ms.saturating_sub(entry.at_ms) < CACHE_MS {
                return None;
            }
            entry.inflight = true;
        } else {
            self.entries.push((
                project_id.to_owned(),
                Entry {
                    branch: None,
                    at_ms: now_ms,
                    inflight: true,
                },
            ));
        }
        Some(project_id.to_owned())
    }

    /// A read landed: cache its branch (or `None` for
    /// detached / not a repository / a remembered miss),
    /// stamped now (v1's final cache write).
    pub fn settle(&mut self, project_id: &str, branch: Option<String>, now_ms: u64) {
        self.store(project_id, branch, now_ms);
    }

    /// A transient failure: the last known branch stays,
    /// re-stamped now (v1 returns the cached hit and
    /// caches it again).
    pub fn settle_keep(&mut self, project_id: &str, now_ms: u64) {
        let kept = self.current(project_id).map(str::to_owned);
        self.store(project_id, kept, now_ms);
    }

    fn store(&mut self, project_id: &str, branch: Option<String>, now_ms: u64) {
        if let Some((_, entry)) = self.entries.iter_mut().find(|(kept, _)| kept == project_id) {
            entry.branch = branch;
            entry.at_ms = now_ms;
            entry.inflight = false;
        } else {
            self.entries.push((
                project_id.to_owned(),
                Entry {
                    branch,
                    at_ms: now_ms,
                    inflight: false,
                },
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settled() -> Facts<'static> {
        Facts {
            settled_status: true,
            worktree: false,
            group: false,
            branch: Some("feat/reading-position"),
        }
    }

    // v1 branchNotice.test.ts, case for case.
    #[test]
    fn a_settled_local_thread_on_another_branch_shows_the_mismatch() {
        let shown = mismatch(&settled(), Some("main"), false).expect("mismatch");
        assert_eq!(
            shown,
            Mismatch {
                thread_branch: "feat/reading-position".to_owned(),
                current_branch: "main".to_owned(),
            }
        );
        assert_eq!(
            text(&shown),
            "This thread last ran on feat/reading-position \u{2192} now on main. \
             Sending resumes it on main."
        );
        assert_eq!(
            line(&shown),
            "Last ran on feat/reading-position \u{2192} now on main. \
             Sending resumes it on main."
        );
    }

    #[test]
    fn matching_worktree_remote_and_unrecorded_show_nothing() {
        assert_eq!(
            mismatch(&settled(), Some("feat/reading-position"), false),
            None
        );
        let worktree = Facts {
            worktree: true,
            ..settled()
        };
        assert_eq!(mismatch(&worktree, Some("main"), false), None);
        assert_eq!(mismatch(&settled(), Some("main"), true), None);
        // Running / awaiting-approval / archived all read
        // as not-settled here; group and unrecorded too.
        for facts in [
            Facts {
                settled_status: false,
                ..settled()
            },
            Facts {
                group: true,
                ..settled()
            },
            Facts {
                branch: None,
                ..settled()
            },
            Facts {
                branch: Some("  "),
                ..settled()
            },
        ] {
            assert_eq!(mismatch(&facts, Some("main"), false), None);
            assert!(!eligible(&facts, false));
        }
        assert_eq!(mismatch(&settled(), None, false), None);
        assert_eq!(mismatch(&settled(), Some(" "), false), None);
        assert!(eligible(&settled(), false));
    }

    fn watch() -> Watch {
        Watch {
            thread_id: "t1".to_owned(),
            branch: "feat/a".to_owned(),
            project_id: "p1".to_owned(),
        }
    }

    #[test]
    fn reads_cache_tick_and_visibility_match_v1() {
        let mut reads = Reads::default();
        // Mount reads once; in flight absorbs repeats.
        assert_eq!(
            reads.poll(Some(watch()), true, 1_000).as_deref(),
            Some("p1")
        );
        assert_eq!(reads.poll(Some(watch()), true, 1_100), None);
        reads.settle("p1", Some("main".to_owned()), 1_200);
        assert_eq!(reads.current("p1"), Some("main"));
        // No tick before 15s; the tick forces a re-read
        // past the 5s cache.
        assert_eq!(reads.poll(Some(watch()), true, 15_999), None);
        assert_eq!(
            reads.poll(Some(watch()), true, 16_000).as_deref(),
            Some("p1")
        );
        // A transient failure keeps the branch and
        // re-stamps the cache.
        reads.settle_keep("p1", 16_100);
        assert_eq!(reads.current("p1"), Some("main"));
        // Identity change inside the cache window reads
        // nothing; past it, it reads again.
        let other = Watch {
            thread_id: "t2".to_owned(),
            ..watch()
        };
        assert_eq!(reads.poll(Some(other.clone()), true, 17_000), None);
        let third = Watch {
            thread_id: "t3".to_owned(),
            ..watch()
        };
        assert_eq!(
            reads.poll(Some(third.clone()), true, 22_000).as_deref(),
            Some("p1")
        );
        reads.settle("p1", None, 22_100);
        assert_eq!(reads.current("p1"), None);
        // Hidden tick beats pass without reading; the
        // return to visible forces one at once.
        assert_eq!(reads.poll(Some(third.clone()), false, 40_000), None);
        assert_eq!(reads.poll(Some(third), true, 40_100).as_deref(), Some("p1"));
        // Losing eligibility stops the watch; regaining
        // it re-reads subject to the cache.
        reads.settle("p1", Some("dev".to_owned()), 40_200);
        assert_eq!(reads.poll(None, true, 40_300), None);
        assert_eq!(reads.poll(Some(watch()), true, 41_000), None);
        assert_eq!(reads.poll(Some(other), true, 46_000).as_deref(), Some("p1"));
    }
}
