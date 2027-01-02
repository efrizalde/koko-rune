//! Negative cache for permanently missing remote resources
//! (#479), ported from v1 `packages/koko-client/src/
//! negativeCache.ts` at `4dcaca7`: a deleted working
//! directory or pruned media file answers the same way on
//! every history render, window focus and reconnect until it
//! is restored, so a confirmed permanent miss is remembered
//! for one short bounded window instead of re-probed. Hits
//! never extend the window, so a restored resource is picked
//! up on the first access after it expires, and an explicit
//! user action (opening the file, pressing Retry) bypasses
//! it.
//!
//! Only confirmed permanent misses belong here: a directory
//! listing that answers not-found or permission-denied, and
//! a media fetch that answers 404/410 or 403. Transient
//! failures (timeouts, channel errors, a single missing file
//! inside a live directory, 401 while a token refreshes) are
//! never recorded and keep their normal retry behaviour;
//! callers only record the classes [`permanent_miss_kind`]
//! names, from directory-level and media-level probes.

/// How long a permanent miss is served from the cache: short
/// enough that a restored folder or file reappears promptly.
pub const NEGATIVE_CACHE_TTL_MS: u64 = 60_000;
/// The most misses remembered at once; the oldest go first.
pub const NEGATIVE_CACHE_MAX_ENTRIES: usize = 256;

/// A confirmed permanent-miss class (v1 `PermanentMissKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermanentMissKind {
    /// Gone: daemon problem `not_found`, HTTP 404/410.
    NotFound,
    /// Denied: daemon problem `permission`, HTTP 403.
    Permission,
}

impl PermanentMissKind {
    /// The wire/problem word for the class.
    #[expect(dead_code, reason = "v1 model port; surface wiring owed")]
    pub fn word(self) -> &'static str {
        match self {
            Self::NotFound => "not_found",
            Self::Permission => "permission",
        }
    }
}

/// One remembered miss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NegativeEntry {
    /// Which permanent-miss class was confirmed.
    pub kind: PermanentMissKind,
    /// When the window ends (ms epoch). A hit never moves
    /// this.
    pub expires_at_ms: u64,
}

/// A probe's account generation, captured before the request
/// so a late reply from a previous account cannot refill the
/// cache.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NegativeProbe {
    account: String,
    generation: u64,
}

/// The permanent-miss class of an HTTP status (404/410 gone,
/// 403 denied; 401 is a token still refreshing), or `None`
/// when it is transient and must keep retrying.
pub fn permanent_miss_kind_status(status: u16) -> Option<PermanentMissKind> {
    match status {
        404 | 410 => Some(PermanentMissKind::NotFound),
        403 => Some(PermanentMissKind::Permission),
        _ => None,
    }
}

/// The permanent-miss class of a daemon problem kind, or
/// `None` when it is transient (offline, internal, …) and
/// must keep retrying.
pub fn permanent_miss_kind_problem(kind: Option<&str>) -> Option<PermanentMissKind> {
    match kind {
        Some("not_found") => Some(PermanentMissKind::NotFound),
        Some("permission") => Some(PermanentMissKind::Permission),
        _ => None,
    }
}

/// A remote path in one spelling: forward slashes, no
/// duplicate or trailing separators, `.`/`..` folded
/// lexically. The prefix keeps its kind, so a network share,
/// a root-relative path and a drive-relative path never
/// share a key with the absolute paths they resemble: a miss
/// remembered for one must not answer for another.
pub fn normalize_remote_path(path: &str) -> String {
    let bytes = path.as_bytes();
    let drive = if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        path[..2].to_ascii_lowercase()
    } else {
        String::new()
    };
    let separator = |byte: u8| byte == b'\\' || byte == b'/';
    let unc = drive.is_empty() && bytes.len() >= 2 && separator(bytes[0]) && separator(bytes[1]);
    let drive_absolute = !drive.is_empty() && bytes.len() >= 3 && separator(bytes[2]);
    let absolute = unc || drive_absolute || path.starts_with('/') || path.starts_with('\\');
    let mut parts: Vec<&str> = Vec::new();
    // The share is the root of a network path, so `..` cannot
    // climb past server and share.
    let floor = if unc { 2 } else { 0 };
    for part in path[drive.len()..].split(['\\', '/']) {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            if parts.len() > floor && parts.last() != Some(&"..") {
                parts.pop();
            } else if !absolute {
                parts.push(part);
            }
            continue;
        }
        parts.push(part);
    }
    let joined = parts.join("/");
    if !drive.is_empty() {
        if drive_absolute {
            format!("{drive}/{joined}")
        } else {
            format!("{drive}{joined}")
        }
    } else if unc {
        format!("//{joined}")
    } else if absolute {
        format!("/{joined}")
    } else {
        joined
    }
}

/// The cache key of a directory probe, scoped to the account
/// (the cache itself), the device and the normalized path.
pub fn directory_miss_key(device: &str, path: &str) -> String {
    format!("dir:{device}:{}", normalize_remote_path(path))
}

/// The cache key of a media probe, scoped to the account
/// (the cache itself) and the device.
pub fn media_miss_key(device: &str, id: &str) -> String {
    format!("media:{device}:{id}")
}

/// The cache key of a thread's Git status probe (#479),
/// scoped to the device, the thread and the folder it reads.
pub fn git_status_miss_key(device: &str, thread_id: &str, root_id: Option<&str>) -> String {
    match root_id {
        Some(root_id) if !root_id.is_empty() => format!("git:{device}:{thread_id}:root:{root_id}"),
        _ => format!("git:{device}:{thread_id}"),
    }
}

/// The cache key of a project's branch read (#479), scoped
/// to the account (the cache itself) and the project.
pub fn branch_miss_key(project_id: &str) -> String {
    format!("branches:{project_id}")
}

/// One account's permanent misses. Switching accounts clears
/// every entry and bumps the generation, so a reply that was
/// already in flight for the old account cannot record into
/// the new account's cache.
pub struct NegativeCache {
    entries: Vec<(String, NegativeEntry)>,
    account: Option<String>,
    generation: u64,
    ttl_ms: u64,
    max_entries: usize,
    now_ms: Box<dyn Fn() -> u64 + Send>,
}

impl Default for NegativeCache {
    fn default() -> Self {
        Self::new()
    }
}

impl NegativeCache {
    /// The shared-cache shape: v1 TTL/bound, wall clock.
    pub fn new() -> Self {
        Self::with_clock(NEGATIVE_CACHE_TTL_MS, NEGATIVE_CACHE_MAX_ENTRIES, || {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |elapsed| {
                    u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
                })
        })
    }

    /// A cache with an injected clock (tests; v1 constructor
    /// injection).
    pub fn with_clock(
        ttl_ms: u64,
        max_entries: usize,
        now_ms: impl Fn() -> u64 + Send + 'static,
    ) -> Self {
        Self {
            entries: Vec::new(),
            account: None,
            generation: 0,
            ttl_ms,
            max_entries,
            now_ms: Box::new(now_ms),
        }
    }

    /// The current account, clearing everything when it
    /// changes. Returns the generation a probe must record
    /// under.
    fn scope(&mut self, account: &str) -> u64 {
        if self.account.as_deref() != Some(account) {
            self.account = Some(account.to_owned());
            self.entries.clear();
            self.generation += 1;
        }
        self.generation
    }

    /// Start a probe under `account`: capture this before the
    /// request and hand it back to [`Self::record`].
    pub fn begin(&mut self, account: &str) -> NegativeProbe {
        NegativeProbe {
            account: account.to_owned(),
            generation: self.scope(account),
        }
    }

    /// The remembered miss for `key`, or `None` to probe. An
    /// explicit user action bypasses the cache (and does not
    /// disturb the entry). A hit never extends the window; an
    /// expired entry is dropped so the first access after the
    /// window probes again.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1 model port; bool fields mirror v1"
    )]
    pub fn lookup(&mut self, account: &str, key: &str, explicit: bool) -> Option<NegativeEntry> {
        self.scope(account);
        if explicit {
            return None;
        }
        let at = self.entries.iter().position(|(kept, _)| kept == key)?;
        let entry = self.entries[at].1;
        if (self.now_ms)() >= entry.expires_at_ms {
            self.entries.remove(at);
            return None;
        }
        Some(entry)
    }

    /// Whether a probe still belongs to the current account,
    /// so its reply may change the cache.
    pub fn is_current(&self, probe: &NegativeProbe) -> bool {
        self.account.as_deref() == Some(probe.account.as_str())
            && probe.generation == self.generation
    }

    /// Remember a confirmed permanent miss. A probe from a
    /// previous account (its generation no longer current)
    /// records nothing and answers `false`. Re-recording a
    /// live entry keeps its original expiry: the window is
    /// never renewed.
    pub fn record(&mut self, probe: &NegativeProbe, key: &str, kind: PermanentMissKind) -> bool {
        if !self.is_current(probe) {
            return false;
        }
        if let Some((_, existing)) = self.entries.iter().find(|(kept, _)| kept == key)
            && (self.now_ms)() < existing.expires_at_ms
        {
            return true;
        }
        self.entries.retain(|(kept, _)| kept != key);
        while self.entries.len() >= self.max_entries {
            if self.entries.is_empty() {
                break;
            }
            self.entries.remove(0);
        }
        let expires_at_ms = (self.now_ms)() + self.ttl_ms;
        self.entries.push((
            key.to_owned(),
            NegativeEntry {
                kind,
                expires_at_ms,
            },
        ));
        true
    }

    /// The resource answered again (or an explicit action
    /// restored it): forget its miss at once.
    pub fn forget(&mut self, account: &str, key: &str) {
        self.scope(account);
        self.entries.retain(|(kept, _)| kept != key);
    }

    /// How many misses are remembered now (expired ones
    /// included until looked up).
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "v1 model port; surface wiring owed")
    )]
    pub fn size(&self) -> usize {
        self.entries.len()
    }
}

/// Git status reads that remember a deleted working folder
/// (#479). The daemon answers `missing: true` for a folder
/// that no longer exists; that answer is served again for
/// the cache's window instead of asking on every render,
/// focus and reconnect, and the first read after the window
/// asks again, so a restored folder reappears. A denied read
/// is the same permanent-miss class: its failure is
/// remembered for the same window and handed back without
/// asking, so focus, visibility and timers share one
/// deadline instead of each re-probing a read that cannot
/// succeed. Any other answer, and any transient failure, is
/// never remembered. An explicit action (Refresh) always
/// asks.
///
/// `T` is the parsed status; `missing` reads its `missing`
/// flag (v1 `T extends { missing?: boolean }`). The fetch
/// error carries its permanent-miss class beside the message
/// every surface names (v1 `permanentMissKind(error)`).
pub struct GitStatusMisses<T> {
    last: Vec<(String, Result<T, String>)>,
}

impl<T> Default for GitStatusMisses<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> GitStatusMisses<T> {
    /// No remembered answers yet.
    pub fn new() -> Self {
        Self { last: Vec::new() }
    }
}

impl<T: Clone> GitStatusMisses<T> {
    /// The remembered answer for `key` inside its window, or
    /// `None` to probe (explicit actions always probe).
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1 model port; bool fields mirror v1"
    )]
    pub fn remembered(
        &self,
        cache: &mut NegativeCache,
        account: &str,
        key: &str,
        explicit: bool,
    ) -> Option<Result<T, String>> {
        cache.lookup(account, key, explicit)?;
        self.last
            .iter()
            .find(|(kept, _)| kept == key)
            .map(|(_, answer)| answer.clone())
    }

    /// Folds one probed answer into the cache and hands it
    /// back: a `missing` status and a denied/not-found
    /// failure are remembered under `probe`; any other
    /// answer from a still-current probe ends a remembered
    /// miss at once (a transient answer to an explicit probe
    /// included), and a late reply from a previous account
    /// neither refills nor clears it.
    pub fn settle(
        &mut self,
        cache: &mut NegativeCache,
        probe: &NegativeProbe,
        account: &str,
        key: &str,
        missing: impl Fn(&T) -> bool,
        answer: Result<T, (String, Option<PermanentMissKind>)>,
    ) -> Result<T, String> {
        match answer {
            Ok(status) => {
                if missing(&status) {
                    self.remember(
                        cache,
                        probe,
                        key,
                        PermanentMissKind::NotFound,
                        Ok(status.clone()),
                    );
                } else if cache.is_current(probe) {
                    cache.forget(account, key);
                    self.last.retain(|(kept, _)| kept != key);
                }
                Ok(status)
            }
            Err((message, miss)) => {
                if let Some(kind) = miss {
                    self.remember(cache, probe, key, kind, Err(message.clone()));
                } else if cache.is_current(probe) {
                    cache.forget(account, key);
                    self.last.retain(|(kept, _)| kept != key);
                }
                Err(message)
            }
        }
    }

    /// One read through the cache (v1 `GitStatusMisses.read`):
    /// remembered answer inside the window, else probe and
    /// settle.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "v1 model port; surface wiring owed")
    )]
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1 model port; bool fields mirror v1"
    )]
    pub fn read(
        &mut self,
        cache: &mut NegativeCache,
        account: &str,
        key: &str,
        explicit: bool,
        missing: impl Fn(&T) -> bool,
        fetch: impl FnOnce() -> Result<T, (String, Option<PermanentMissKind>)>,
    ) -> Result<T, String> {
        if let Some(remembered) = self.remembered(cache, account, key, explicit) {
            return remembered;
        }
        let probe = cache.begin(account);
        let answer = fetch();
        self.settle(cache, &probe, account, key, missing, answer)
    }

    fn remember(
        &mut self,
        cache: &mut NegativeCache,
        probe: &NegativeProbe,
        key: &str,
        kind: PermanentMissKind,
        answer: Result<T, String>,
    ) {
        if !cache.record(probe, key, kind) {
            return;
        }
        self.last.retain(|(kept, _)| kept != key);
        self.last.push((key.to_owned(), answer));
        while self.last.len() > NEGATIVE_CACHE_MAX_ENTRIES {
            drop(self.last.remove(0));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;

    /// The injected clock, shared with the cache's
    /// `Send` closure (the daemon's fetch threads settle
    /// into the same cache).
    #[derive(Clone)]
    struct Clock(Arc<AtomicU64>);

    impl Clock {
        fn new(at: u64) -> Self {
            Self(Arc::new(AtomicU64::new(at)))
        }

        fn get(&self) -> u64 {
            self.0.load(Ordering::Relaxed)
        }

        fn set(&self, at: u64) {
            self.0.store(at, Ordering::Relaxed);
        }
    }

    fn cache(now: &Clock, max: usize) -> NegativeCache {
        let clock = now.clone();
        NegativeCache::with_clock(60_000, max, move || clock.get())
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    struct Status {
        is_git: bool,
        missing: bool,
        repos: Vec<String>,
    }

    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "test fixture mirrors v1 status fields"
    )]
    fn status(is_git: bool, missing: bool) -> Status {
        Status {
            is_git,
            missing,
            repos: Vec::new(),
        }
    }

    // v1 negativeCache.test.ts, case for case.
    #[test]
    fn only_confirmed_permanent_misses_classify() {
        assert_eq!(
            permanent_miss_kind_status(404),
            Some(PermanentMissKind::NotFound)
        );
        assert_eq!(
            permanent_miss_kind_status(410),
            Some(PermanentMissKind::NotFound)
        );
        assert_eq!(
            permanent_miss_kind_status(403),
            Some(PermanentMissKind::Permission)
        );
        assert_eq!(
            permanent_miss_kind_problem(Some("not_found")),
            Some(PermanentMissKind::NotFound)
        );
        assert_eq!(
            permanent_miss_kind_problem(Some("permission")),
            Some(PermanentMissKind::Permission)
        );
        // A token still refreshing, a timeout, an offline
        // machine and an internal error all keep their normal
        // retry behaviour.
        for transient in [401, 408, 429, 500, 503] {
            assert_eq!(permanent_miss_kind_status(transient), None);
        }
        for transient in [Some("offline"), Some("internal"), None] {
            assert_eq!(permanent_miss_kind_problem(transient), None);
        }
    }

    #[test]
    fn a_miss_is_served_for_one_window_and_hits_never_extend_it() {
        let now = Clock::new(1_000);
        let mut misses = cache(&now, 3);
        let key = directory_miss_key("mac", "/work/gone");
        assert_eq!(misses.lookup("acct", &key, false), None);
        let probe = misses.begin("acct");
        assert!(misses.record(&probe, &key, PermanentMissKind::NotFound));
        now.set(now.get() + 59_000);
        assert_eq!(
            misses.lookup("acct", &key, false).map(|entry| entry.kind),
            Some(PermanentMissKind::NotFound)
        );
        // The hit above did not renew: the first access after
        // the window probes.
        now.set(now.get() + 1_001);
        assert_eq!(misses.lookup("acct", &key, false), None);
        // Re-recording inside the window keeps the original
        // expiry too.
        let probe = misses.begin("acct");
        misses.record(&probe, &key, PermanentMissKind::NotFound);
        now.set(now.get() + 30_000);
        let probe = misses.begin("acct");
        misses.record(&probe, &key, PermanentMissKind::Permission);
        now.set(now.get() + 30_001);
        assert_eq!(misses.lookup("acct", &key, false), None);
    }

    #[test]
    fn an_explicit_user_action_bypasses_without_disturbing() {
        let now = Clock::new(0);
        let mut misses = cache(&now, 3);
        let key = media_miss_key("mac", "asset-1");
        let probe = misses.begin("acct");
        misses.record(&probe, &key, PermanentMissKind::NotFound);
        assert_eq!(misses.lookup("acct", &key, true), None);
        assert_eq!(
            misses.lookup("acct", &key, false).map(|entry| entry.kind),
            Some(PermanentMissKind::NotFound)
        );
        misses.forget("acct", &key);
        assert_eq!(misses.lookup("acct", &key, false), None);
    }

    #[test]
    fn switching_accounts_clears_and_late_replies_cannot_refill() {
        let now = Clock::new(0);
        let mut misses = cache(&now, 3);
        let key = directory_miss_key("mac", "/work/gone");
        let late = misses.begin("acct-a");
        assert!(misses.record(&late, &key, PermanentMissKind::NotFound));
        assert!(misses.lookup("acct-a", &key, false).is_some());
        // Another account never sees the first account's
        // misses.
        assert_eq!(misses.lookup("acct-b", &key, false), None);
        // The first account's in-flight reply lands after the
        // switch: dropped.
        assert!(!misses.record(&late, &key, PermanentMissKind::NotFound));
        assert_eq!(misses.lookup("acct-b", &key, false), None);
        assert_eq!(misses.size(), 0);
    }

    #[test]
    fn entries_are_bounded_oldest_first_and_scoped_by_device() {
        let now = Clock::new(0);
        let mut misses = cache(&now, 2);
        let probe = misses.begin("acct");
        misses.record(
            &probe,
            &directory_miss_key("mac", "/a"),
            PermanentMissKind::NotFound,
        );
        misses.record(
            &probe,
            &directory_miss_key("mac", "/b"),
            PermanentMissKind::NotFound,
        );
        misses.record(
            &probe,
            &media_miss_key("mac", "asset-1"),
            PermanentMissKind::Permission,
        );
        assert_eq!(misses.size(), 2);
        assert_eq!(
            misses.lookup("acct", &directory_miss_key("mac", "/a"), false),
            None
        );
        assert!(
            misses
                .lookup("acct", &directory_miss_key("mac", "/b"), false)
                .is_some()
        );
        // The same path on another device is a different miss.
        assert_eq!(
            misses.lookup("acct", &directory_miss_key("fedora", "/b"), false),
            None
        );
    }

    #[test]
    fn directory_keys_use_one_normalized_spelling() {
        assert_eq!(normalize_remote_path("/work//gone/"), "/work/gone");
        assert_eq!(normalize_remote_path("/work/./gone/../gone"), "/work/gone");
        assert_eq!(normalize_remote_path("work\\gone\\"), "work/gone");
        assert_eq!(normalize_remote_path("C:\\Work\\Gone\\"), "c:/Work/Gone");
        assert_eq!(normalize_remote_path(""), "");
        assert_eq!(
            directory_miss_key("mac", "/work/gone/"),
            directory_miss_key("mac", "/work//gone")
        );
        // A network share and a drive-relative path are
        // different folders from the absolute paths they
        // resemble, so their misses stay apart.
        assert_eq!(
            normalize_remote_path("\\\\server\\share\\gone\\"),
            "//server/share/gone"
        );
        assert_eq!(
            normalize_remote_path("//server/share/gone"),
            "//server/share/gone"
        );
        assert_eq!(
            normalize_remote_path("\\\\server\\share\\dir\\..\\gone"),
            "//server/share/gone"
        );
        assert_eq!(
            normalize_remote_path("\\\\server\\share\\..\\gone"),
            "//server/share/gone"
        );
        assert_ne!(
            directory_miss_key("win", "\\\\server\\share\\gone"),
            directory_miss_key("win", "\\server\\share\\gone")
        );
        assert_eq!(normalize_remote_path("C:gone"), "c:gone");
        assert_ne!(
            directory_miss_key("win", "C:gone"),
            directory_miss_key("win", "C:\\gone")
        );
    }

    #[test]
    fn a_deleted_working_folder_is_served_for_the_window_then_asked_again() {
        let now = Clock::new(1_000);
        let mut cache = cache(&now, 3);
        let mut misses = GitStatusMisses::<Status>::new();
        let key = git_status_miss_key("local", "thread-1", None);
        let calls = Cell::new(0);
        let answer = Cell::new(status(false, true));
        let read =
            |misses: &mut GitStatusMisses<Status>, cache: &mut NegativeCache, explicit: bool| {
                misses.read(
                    cache,
                    "acct",
                    &key,
                    explicit,
                    |s| s.missing,
                    || {
                        calls.set(calls.get() + 1);
                        Ok(answer.take())
                    },
                )
            };
        assert_eq!(
            read(&mut misses, &mut cache, false),
            Ok(status(false, true))
        );
        // Renders, focus and reconnects inside the window do
        // not ask again.
        now.set(now.get() + 30_000);
        assert!(read(&mut misses, &mut cache, false).is_ok_and(|s| s.missing));
        assert_eq!(calls.get(), 1);
        // Refresh (explicit) always asks.
        answer.set(status(false, true));
        assert!(read(&mut misses, &mut cache, true).is_ok());
        assert_eq!(calls.get(), 2);
        // The folder is restored: the first read after the
        // window sees it, and nothing stale is served after
        // that.
        answer.set(status(true, false));
        now.set(now.get() + 31_000);
        assert_eq!(
            read(&mut misses, &mut cache, false),
            Ok(status(true, false))
        );
        assert_eq!(calls.get(), 3);
        answer.set(status(true, false));
        assert!(read(&mut misses, &mut cache, false).is_ok());
        assert_eq!(calls.get(), 4);
    }

    #[test]
    fn a_group_with_no_live_member_is_served_with_its_member_rows() {
        let now = Clock::new(1_000);
        let mut cache = cache(&now, 3);
        let mut misses = GitStatusMisses::<Status>::new();
        let key = git_status_miss_key("local", "group-1", None);
        let calls = Cell::new(0);
        let answer = Status {
            is_git: false,
            missing: true,
            repos: vec!["api".to_owned()],
        };
        for _ in 0..2 {
            let got = misses.read(
                &mut cache,
                "acct",
                &key,
                false,
                |s| s.missing,
                || {
                    calls.set(calls.get() + 1);
                    Ok(answer.clone())
                },
            );
            assert_eq!(got, Ok(answer.clone()));
            now.set(now.get() + 30_000);
        }
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn a_plain_folder_a_failure_and_another_account_are_never_served() {
        let now = Clock::new(1_000);
        let mut cache = cache(&now, 3);
        let mut misses = GitStatusMisses::<Status>::new();
        let key = git_status_miss_key("machine-a", "thread-1", Some("root-2"));
        let calls = Cell::new(0);
        let plain = |misses: &mut GitStatusMisses<Status>, cache: &mut NegativeCache| {
            misses.read(
                cache,
                "acct",
                &key,
                false,
                |s| s.missing,
                || {
                    calls.set(calls.get() + 1);
                    Ok(status(false, false))
                },
            )
        };
        assert!(plain(&mut misses, &mut cache).is_ok());
        assert!(plain(&mut misses, &mut cache).is_ok());
        assert_eq!(calls.get(), 2);
        let failed = misses.read(
            &mut cache,
            "acct",
            &key,
            false,
            |s| s.missing,
            || {
                calls.set(calls.get() + 1);
                Err(("timed out".to_owned(), None))
            },
        );
        assert_eq!(failed, Err("timed out".to_owned()));
        assert!(plain(&mut misses, &mut cache).is_ok());
        assert_eq!(calls.get(), 4);
        let gone = misses.read(
            &mut cache,
            "acct",
            &key,
            false,
            |s| s.missing,
            || Ok(status(false, true)),
        );
        assert!(gone.is_ok());
        let other = misses.read(
            &mut cache,
            "other",
            &key,
            false,
            |s| s.missing,
            || {
                calls.set(calls.get() + 1);
                Ok(status(true, false))
            },
        );
        assert!(other.is_ok());
        assert_eq!(calls.get(), 5);
    }

    #[test]
    fn a_denied_branch_read_is_remembered_per_project_for_one_window() {
        let now = Clock::new(1_000);
        let mut misses = cache(&now, 3);
        let key = branch_miss_key("project-1");
        assert_ne!(key, branch_miss_key("project-2"));
        let probe = misses.begin("acct");
        misses.record(&probe, &key, PermanentMissKind::Permission);
        now.set(now.get() + 59_000);
        assert_eq!(
            misses.lookup("acct", &key, false).map(|entry| entry.kind),
            Some(PermanentMissKind::Permission)
        );
        assert_eq!(
            misses.lookup("acct", &branch_miss_key("project-2"), false),
            None
        );
        now.set(now.get() + 1_001);
        assert_eq!(misses.lookup("acct", &key, false), None);
    }

    // v1 tests/negative-cache.test.mjs (the shared client
    // suite CI runs): the denied-read window.
    #[test]
    fn a_denied_git_status_read_is_remembered_for_the_window_then_asked_again() {
        let now = Clock::new(1_000);
        let mut cache = cache(&now, 3);
        let mut misses = GitStatusMisses::<Status>::new();
        let key = git_status_miss_key("machine-a", "thread-1", None);
        let denied = || ("x".to_owned(), Some(PermanentMissKind::Permission));
        let calls = Cell::new(0);
        let answer: Cell<Option<Status>> = Cell::new(None);
        let read = |misses: &mut GitStatusMisses<Status>,
                    cache: &mut NegativeCache,
                    account: &str,
                    explicit: bool| {
            misses.read(
                cache,
                account,
                &key,
                explicit,
                |s| s.missing,
                || {
                    calls.set(calls.get() + 1);
                    match answer.take() {
                        Some(status) => Ok(status),
                        None => Err(denied()),
                    }
                },
            )
        };
        assert_eq!(
            read(&mut misses, &mut cache, "acct", false),
            Err("x".into())
        );
        // Focus, visibility and timer reads inside the window
        // hand back the same denial without asking again.
        now.set(now.get() + 30_000);
        assert_eq!(
            read(&mut misses, &mut cache, "acct", false),
            Err("x".into())
        );
        assert_eq!(calls.get(), 1);
        // Refresh (explicit) always asks, and its success ends
        // the remembered denial.
        answer.set(Some(status(true, false)));
        assert_eq!(
            read(&mut misses, &mut cache, "acct", true),
            Ok(status(true, false))
        );
        assert_eq!(calls.get(), 2);
        answer.set(Some(status(true, false)));
        assert!(read(&mut misses, &mut cache, "acct", false).is_ok());
        assert_eq!(calls.get(), 3);
        // A denial remembered again expires on its own window:
        // hits do not renew it.
        assert_eq!(
            read(&mut misses, &mut cache, "acct", false),
            Err("x".into())
        );
        now.set(now.get() + 59_000);
        assert_eq!(
            read(&mut misses, &mut cache, "acct", false),
            Err("x".into())
        );
        now.set(now.get() + 1_001);
        answer.set(Some(status(true, false)));
        assert_eq!(
            read(&mut misses, &mut cache, "acct", false),
            Ok(status(true, false))
        );
        // Another account never sees the denial.
        assert_eq!(
            read(&mut misses, &mut cache, "acct", false),
            Err("x".into())
        );
        let before = calls.get();
        assert_eq!(
            read(&mut misses, &mut cache, "other", false),
            Err("x".into())
        );
        assert_eq!(calls.get(), before + 1);
    }

    #[test]
    fn a_transient_explicit_answer_ends_the_remembered_denial() {
        let now = Clock::new(1_000);
        let mut cache = cache(&now, 3);
        let mut misses = GitStatusMisses::<Status>::new();
        let key = git_status_miss_key("local", "thread-1", None);
        let denied = misses.read(
            &mut cache,
            "acct",
            &key,
            false,
            |s| s.missing,
            || Err(("denied".to_owned(), Some(PermanentMissKind::Permission))),
        );
        assert_eq!(denied, Err("denied".to_owned()));
        // Explicit Refresh asks and gets a transient answer:
        // the next read asks again instead of serving the old
        // denial.
        let transient = misses.read(
            &mut cache,
            "acct",
            &key,
            true,
            |s| s.missing,
            || Err(("timed out".to_owned(), None)),
        );
        assert_eq!(transient, Err("timed out".to_owned()));
        let calls = Cell::new(0);
        let next = misses.read(
            &mut cache,
            "acct",
            &key,
            false,
            |s| s.missing,
            || {
                calls.set(calls.get() + 1);
                Ok(status(true, false))
            },
        );
        assert!(next.is_ok());
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn a_late_reply_from_a_previous_account_cannot_clear_a_miss() {
        let now = Clock::new(0);
        let mut cache = cache(&now, 3);
        let mut misses = GitStatusMisses::<Status>::new();
        let key = git_status_miss_key("local", "thread-1", None);
        // Account A probes; the switch to B lands first and B
        // remembers its own denial.
        let late = cache.begin("acct-a");
        let denied = misses.read(
            &mut cache,
            "acct-b",
            &key,
            false,
            |s| s.missing,
            || Err(("denied".to_owned(), Some(PermanentMissKind::Permission))),
        );
        assert_eq!(denied, Err("denied".to_owned()));
        // A's late success settles after the switch: B's
        // remembered denial stands.
        let settled = misses.settle(
            &mut cache,
            &late,
            "acct-a",
            &key,
            |s| s.missing,
            Ok(status(true, false)),
        );
        assert!(settled.is_ok());
        assert_eq!(
            misses.remembered(&mut cache, "acct-b", &key, false),
            Some(Err("denied".to_owned()))
        );
    }
}
