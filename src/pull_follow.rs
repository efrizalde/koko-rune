//! Followed pull requests (v1 `pulls/follow.ts` +
//! `followModel.ts` at 62b5248, #210/#1466): the list
//! persists device-locally, each followed pull request is
//! re-read every minute while the app runs (backing off to
//! fifteen on failures, at most three at a time), and a
//! change worth hearing about announces once through the
//! notice pill, under the same `notifications` setting as
//! agent toasts. Following ends on merge, close, or
//! unfollow. Pull requests opened from a thread are followed
//! on their own unless auto-follow is off (Settings,
//! Notifications). Quiet hours park the checks themselves:
//! the first read after the window diffs against the last
//! one before it and announces the night's changes once,
//! together. Per-event switches filter what announces.
//!
//! Announcements carry the OS fields too (src/notify.rs):
//! the notice pill always paints, and while the window is
//! unfocused a system notification posts under the same
//! master setting (v1 announce). Deviation, named: no
//! window-visibility signal, so polling runs while the app
//! runs rather than only while visible.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use crate::dock::Link;
use crate::features::{FOLLOW_KINDS, NotifyPrefs, QuietHours};
use crate::notify::Announce;

/// Followed-list cap (v1).
pub const CAP: usize = 50;
/// Concurrent detail reads (v1).
pub const MAX_IN_FLIGHT: usize = 3;

/// What a follow points at (v1 `FollowTarget`; `machine`
/// is federation, not ported — records keep the field so a
/// stored list stays readable).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// Owning project id.
    pub project_id: String,
    /// Pull-request number.
    pub number: u64,
    /// Repo override for group projects, when known.
    pub repo: Option<String>,
}

impl Target {
    /// Stable identity key (v1 `followKey`, machine-less).
    pub fn key(&self) -> String {
        match &self.repo {
            Some(repo) => format!("{}/{repo}:{}", self.project_id, self.number),
            None => format!("{}:{}", self.project_id, self.number),
        }
    }
}

/// The part of a detail read worth announcing about
/// (v1 `FollowSignature`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    /// Uppercase PR state (`OPEN`/`MERGED`/`CLOSED`).
    pub state: String,
    /// Draft pull request.
    pub draft: bool,
    /// Head commit sha.
    pub head: String,
    /// Names of currently failing checks, sorted.
    pub failing: Vec<String>,
    /// Uppercase review decision.
    pub review: String,
    /// Comment count, when reported.
    pub comments: Option<u64>,
    /// Merge conflict present.
    pub conflict: bool,
    /// Uppercase merge-state status.
    pub merge_state: String,
    /// The host is still calculating mergeability, so
    /// conflict and readiness are not known yet (v1
    /// `mergeUnknown`).
    pub merge_unknown: bool,
}

/// One persisted follow (v1 `FollowRecord`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// What is followed.
    pub target: Target,
    /// Last-seen title.
    pub title: String,
    /// Web URL.
    pub url: String,
    /// Baseline signature; `None` until the first read,
    /// which announces nothing.
    pub signature: Option<Signature>,
}

/// One change worth announcing (v1 `FollowEvent`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// `FOLLOW_KINDS` kind word.
    pub kind: &'static str,
    /// Notice text (`Merged`, `Check failed: ci`, …).
    pub text: String,
}

fn str_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// v1 `checkBucket`: failed conclusions, unless the check
/// is allowed to fail (GitLab) or still pending.
fn check_failed(check: &Value) -> bool {
    let status = str_field(check, "status").to_ascii_uppercase();
    let conclusion = str_field(check, "conclusion").to_ascii_uppercase();
    if matches!(conclusion.as_str(), "PENDING" | "EXPECTED") {
        return false;
    }
    if !status.is_empty()
        && status != "COMPLETED"
        && !matches!(status.as_str(), "SUCCESS" | "FAILURE" | "ERROR")
    {
        return false;
    }
    matches!(
        conclusion.as_str(),
        "FAILURE" | "TIMED_OUT" | "CANCELLED" | "ACTION_REQUIRED" | "STARTUP_FAILURE" | "ERROR"
    ) && check.get("allow_failure").and_then(Value::as_bool) != Some(true)
}

/// Signature of a `github.pr.detail` result (v1
/// `signatureOf`); `None` when the shape is not one.
pub fn signature_of(detail: &Value) -> Option<(String, String, Signature)> {
    let pr = detail.get("pull_request")?;
    let merge_state = detail
        .get("merge_state_status")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| str_field(pr, "merge_state_status"))
        .to_ascii_uppercase();
    let mut failing: Vec<String> = detail
        .get("checks")
        .and_then(Value::as_array)
        .map(|checks| {
            checks
                .iter()
                .filter(|check| check_failed(check))
                .map(|check| str_field(check, "name").to_owned())
                .collect()
        })
        .unwrap_or_default();
    failing.sort();
    let state = str_field(pr, "state").to_ascii_uppercase();
    let merge_unknown = state == "OPEN"
        && (merge_state == "UNKNOWN"
            || (str_field(pr, "mergeable").eq_ignore_ascii_case("UNKNOWN")
                && merge_state.is_empty()));
    Some((
        str_field(pr, "title").to_owned(),
        str_field(pr, "url").to_owned(),
        Signature {
            state,
            draft: pr.get("is_draft").and_then(Value::as_bool).unwrap_or(false),
            head: str_field(detail, "head_sha").to_owned(),
            failing,
            review: str_field(pr, "review_decision").to_ascii_uppercase(),
            comments: detail.get("comment_count").and_then(Value::as_u64),
            conflict: str_field(pr, "mergeable") == "CONFLICTING" || merge_state == "DIRTY",
            merge_state,
            merge_unknown,
        },
    ))
}

/// Mergeability still calculating (v1 `mergeUnknown`): the
/// mark, or a stored `UNKNOWN` merge state from before it.
pub fn merge_unknown(signature: &Signature) -> bool {
    signature.merge_unknown || signature.merge_state == "UNKNOWN"
}

/// An unknown mergeability read carries the last known
/// conflict and merge state, so it cannot hide a conflict
/// or make the next known read announce the same conflict
/// again; the unknown mark stays for the short recheck
/// (v1 `withKnownMergeState`).
pub fn with_known_merge_state(previous: Option<&Signature>, next: Signature) -> Signature {
    let Some(previous) = previous.filter(|_| merge_unknown(&next)) else {
        return next;
    };
    Signature {
        conflict: previous.conflict,
        merge_state: previous.merge_state.clone(),
        merge_unknown: true,
        ..next
    }
}

/// Changes worth one notice; no previous signature is the
/// baseline and announces nothing (v1 `followEvents`).
pub fn events(previous: Option<&Signature>, next: &Signature) -> Vec<Event> {
    let Some(previous) = previous else {
        return Vec::new();
    };
    if next.state == "MERGED" && previous.state != "MERGED" {
        return vec![Event {
            kind: "merged",
            text: "Merged".to_owned(),
        }];
    }
    if next.state == "CLOSED" && previous.state != "CLOSED" {
        return vec![Event {
            kind: "closed",
            text: "Closed".to_owned(),
        }];
    }
    if next.state != "OPEN" {
        return Vec::new();
    }
    let mut out = Vec::new();
    if !next.draft {
        let fresh: Vec<&String> = next
            .failing
            .iter()
            .filter(|name| !previous.failing.contains(name))
            .collect();
        if fresh.len() == 1 {
            out.push(Event {
                kind: "checks",
                text: format!("Check failed: {}", fresh[0]),
            });
        } else if fresh.len() > 1 {
            out.push(Event {
                kind: "checks",
                text: format!("{} checks failed", fresh.len()),
            });
        }
    }
    if next.review != previous.review && next.review == "APPROVED" {
        out.push(Event {
            kind: "verdict",
            text: "Approved".to_owned(),
        });
    }
    if next.review != previous.review && next.review == "CHANGES_REQUESTED" {
        out.push(Event {
            kind: "verdict",
            text: "Changes requested".to_owned(),
        });
    }
    if let (Some(before), Some(after)) = (previous.comments, next.comments)
        && after > before
    {
        let count = after - before;
        out.push(Event {
            kind: "comments",
            text: if count == 1 {
                "1 new comment".to_owned()
            } else {
                format!("{count} new comments")
            },
        });
    }
    if !merge_unknown(next) && next.conflict && !previous.conflict {
        out.push(Event {
            kind: "conflict",
            text: "Now has conflicts".to_owned(),
        });
    }
    let ready = |s: &Signature| matches!(s.merge_state.as_str(), "CLEAN" | "HAS_HOOKS");
    if !merge_unknown(next) && !next.draft && !next.conflict && ready(next) && !ready(previous) {
        out.push(Event {
            kind: "ready",
            text: "Ready to merge".to_owned(),
        });
    }
    out
}

/// A followed pull request stops being followed once it
/// merges or closes (v1 `followEnded`).
pub fn ended(signature: &Signature) -> bool {
    matches!(signature.state.as_str(), "MERGED" | "CLOSED")
}

/// Poll delay after `failures` consecutive failures: 60s,
/// doubling to a 15-minute cap (v1 `followDelayMs`).
pub fn delay_secs(failures: u32) -> i64 {
    60i64.saturating_mul(1i64 << failures.min(4)).min(15 * 60)
}

/// Seconds until the quiet window ends, or `None` outside
/// one (v1 `quietEndsAt` over local whole hours).
pub fn quiet_ends_in(quiet: &QuietHours, hour: u8, minute: u8, second: u8) -> Option<i64> {
    if !quiet.contains(hour) {
        return None;
    }
    let until_end_hour = if quiet.end > hour {
        i64::from(quiet.end - hour)
    } else {
        i64::from(quiet.end + 24 - hour)
    };
    Some(until_end_hour * 3600 - i64::from(minute) * 60 - i64::from(second))
}

/// How long background polling pauses for a rate-limit
/// failure, or `None` when it is not one (v1
/// `githubRateLimitPauseMs`, text form: our daemon errors
/// arrive as named lines, so the reset/wait is read from
/// the text the same way v1 reads older daemons).
pub fn rate_limit_pause_secs(reason: &str, now_unix: i64) -> Option<i64> {
    let lower = reason.to_ascii_lowercase();
    let named = [
        "api rate limit",
        "rate limit exceeded",
        "rate limit reached",
        "secondary rate limit",
        "rate-limited",
        "rate limited",
        "http 429",
        "too many requests",
        "gh_rate_limit",
    ]
    .iter()
    .any(|needle| lower.contains(needle));
    if !named {
        return None;
    }
    let clamp = |secs: i64| secs.clamp(60, 2 * 3600);
    // `retry after N seconds|minutes|hours` (v1 wait form).
    for marker in ["retry after", "try again in", "wait"] {
        if let Some(at) = lower.find(marker) {
            let rest = lower[at + marker.len()..].trim_start();
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            if let Ok(n) = digits.parse::<i64>() {
                let unit = rest[digits.len()..].trim_start();
                let scale = if unit.starts_with('h') {
                    3600
                } else if unit.starts_with('m') {
                    60
                } else {
                    1
                };
                return Some(clamp(n * scale));
            }
        }
    }
    // `reset at <iso>` form.
    for marker in ["reset at", "resets at"] {
        if let Some(at) = lower.find(marker) {
            let token = reason[at + marker.len()..]
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .trim_end_matches([')', '.', ',', ';']);
            if let Some(reset) = crate::features::parse_iso_unix(token) {
                return Some(clamp(reset - now_unix));
            }
        }
    }
    Some(delay_secs(9))
}

// ------------------------------------------------------------ persistence

fn signature_json(signature: &Signature) -> Value {
    json!({
        "state": signature.state,
        "draft": signature.draft,
        "head": signature.head,
        "failing": signature.failing,
        "review": signature.review,
        "comments": signature.comments,
        "conflict": signature.conflict,
        "mergeState": signature.merge_state,
        "mergeUnknown": signature.merge_unknown,
    })
}

fn parse_signature(value: &Value) -> Option<Signature> {
    Some(Signature {
        state: value.get("state")?.as_str()?.to_owned(),
        draft: value.get("draft")?.as_bool()?,
        head: value.get("head")?.as_str()?.to_owned(),
        failing: value
            .get("failing")?
            .as_array()?
            .iter()
            .map(|name| name.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()?,
        review: value.get("review")?.as_str()?.to_owned(),
        comments: match value.get("comments") {
            Some(Value::Null) | None => None,
            Some(other) => Some(other.as_u64()?),
        },
        conflict: value.get("conflict")?.as_bool()?,
        merge_state: value.get("mergeState")?.as_str()?.to_owned(),
        // Optional in v1's stored shape; a non-boolean
        // mark drops the signature like any malformed field.
        merge_unknown: match value.get("mergeUnknown") {
            None => false,
            Some(other) => other.as_bool()?,
        },
    })
}

/// The persisted follows, dropping anything malformed and
/// capping the list (v1 `readFollows`).
pub fn parse_records(value: &Value) -> Vec<Record> {
    let Some(rows) = value.as_array() else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for row in rows {
        let Some(project_id) = row
            .get("projectId")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let Some(number) = row.get("number").and_then(Value::as_u64).filter(|n| *n > 0) else {
            continue;
        };
        let repo = match row.get("repo") {
            None | Some(Value::Null) => None,
            Some(other) => match other.as_str() {
                Some(repo) if !repo.is_empty() => Some(repo.to_owned()),
                _ => continue,
            },
        };
        let record = Record {
            target: Target {
                project_id: project_id.to_owned(),
                number,
                repo,
            },
            title: str_field(row, "title").to_owned(),
            url: str_field(row, "url").to_owned(),
            signature: row.get("signature").and_then(parse_signature),
        };
        if !seen.insert(record.target.key()) {
            continue;
        }
        out.push(record);
        if out.len() >= CAP {
            break;
        }
    }
    out
}

fn records_json(records: &[Record]) -> Value {
    Value::Array(
        records
            .iter()
            .map(|record| {
                let mut row = json!({
                    "projectId": record.target.project_id,
                    "number": record.target.number,
                    "title": record.title,
                    "url": record.url,
                    "signature": record.signature.as_ref().map(signature_json),
                });
                if let (Some(repo), Some(obj)) = (&record.target.repo, row.as_object_mut()) {
                    obj.insert("repo".into(), json!(repo));
                }
                row
            })
            .collect(),
    )
}

fn store_path() -> Option<std::path::PathBuf> {
    crate::bundle::data_dir()
        .parent()
        .map(|root| root.join("pull-follows.json"))
}

// ---------------------------------------------------------------- poller

/// Poller state (one slot on `Features`).
#[derive(Debug, Default)]
pub struct Follow {
    /// Followed records, oldest first.
    pub records: Vec<Record>,
    /// Loaded from disk (live only; seeded stays empty).
    pub loaded: bool,
    /// Next due unix second per record key.
    due: HashMap<String, i64>,
    /// Consecutive failures per record key.
    failures: HashMap<String, u32>,
    /// Keys already announced unreachable this stretch.
    unreachable: HashSet<String>,
    /// Keys with a detail read in flight.
    in_flight: HashSet<String>,
    /// Rate-limit pause end (unix seconds).
    rate_limited_until: i64,
    /// Head last given a short mergeability recheck per
    /// record key, so an unknown state rechecks once, not
    /// every few seconds (v1 `unknownRechecked`).
    unknown_rechecked: HashMap<String, String>,
}

impl Follow {
    /// Load the persisted list once (live startup).
    pub fn load(&mut self) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        if let Some(path) = store_path()
            && let Ok(text) = std::fs::read_to_string(path)
            && let Ok(value) = serde_json::from_str::<Value>(&text)
        {
            self.records = parse_records(&value);
        }
    }

    fn save(&self) {
        // Only a loaded (live) list persists; seeded/test
        // state never writes the real store.
        if !self.loaded {
            return;
        }
        let Some(path) = store_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            drop(std::fs::create_dir_all(parent));
        }
        // A failed write keeps the in-memory list; the next
        // change retries. Nothing pretends it persisted.
        drop(std::fs::write(
            path,
            records_json(&self.records).to_string(),
        ));
    }

    /// Whether `target` is followed (row mark).
    pub fn is_following(&self, target: &Target) -> bool {
        self.records.iter().any(|r| r.target.key() == target.key())
    }

    /// Follow manually: no signature yet, so the first read
    /// (due at once) is the baseline and announces nothing
    /// old (v1 `followPull` baselines on the detail already
    /// on screen; the dock list has no detail read, so the
    /// first poll takes that role).
    pub fn follow(&mut self, target: Target, title: String, url: String) {
        self.records.retain(|r| r.target.key() != target.key());
        self.records.push(Record {
            target,
            title,
            url,
            signature: None,
        });
        if self.records.len() > CAP {
            self.records.drain(..self.records.len() - CAP);
        }
        self.save();
    }

    /// Auto-follow a pull request just opened from a thread
    /// (v1 `autoFollowPull`): already-followed keeps its
    /// record and baseline.
    pub fn auto_follow(&mut self, prefs: &NotifyPrefs, target: Target, title: String, url: String) {
        if !prefs.auto_follow || target.number == 0 || self.is_following(&target) {
            return;
        }
        self.follow(target, title, url);
    }

    /// Stop following (v1 `unfollowPull`).
    pub fn unfollow(&mut self, target: &Target) {
        let key = target.key();
        self.failures.remove(&key);
        self.unreachable.remove(&key);
        self.unknown_rechecked.remove(&key);
        self.due.remove(&key);
        self.records.retain(|r| r.target.key() != key);
        self.save();
    }

    /// A changed quiet window takes effect now: nothing
    /// stays parked until the old end (v1 `setQuietHours`).
    pub fn quiet_changed(&mut self) {
        self.due.clear();
    }

    /// Records due a read now, parking everything inside
    /// quiet hours / a rate-limit pause (v1 `poll`).
    /// `local` is (hour, minute, second) local time.
    pub fn due_now(
        &mut self,
        prefs: &NotifyPrefs,
        now_unix: i64,
        local: (u8, u8, u8),
        link: Link,
    ) -> Vec<Record> {
        if self.records.is_empty() || self.in_flight.len() >= MAX_IN_FLIGHT {
            return Vec::new();
        }
        if link == Link::Offline {
            // Nothing to read yet; retry in a minute (v1).
            for record in &self.records {
                self.due
                    .insert(record.target.key(), now_unix + delay_secs(0));
            }
            return Vec::new();
        }
        if now_unix < self.rate_limited_until {
            return Vec::new();
        }
        if let Some(wait) = quiet_ends_in(&prefs.quiet, local.0, local.1, local.2) {
            for record in &self.records {
                self.due.insert(record.target.key(), now_unix + wait);
            }
            return Vec::new();
        }
        let mut due = Vec::new();
        for record in &self.records {
            if due.len() + self.in_flight.len() >= MAX_IN_FLIGHT {
                break;
            }
            let key = record.target.key();
            if self.in_flight.contains(&key) {
                continue;
            }
            if self.due.get(&key).copied().unwrap_or(0) <= now_unix {
                self.in_flight.insert(key);
                due.push(record.clone());
            }
        }
        due
    }

    /// Fold one settled detail read. Returns the
    /// announcement (notice pill + OS fields, v1 announce
    /// id/group), already filtered by the per-event
    /// switches (the caller applies the master gate).
    pub fn apply(
        &mut self,
        prefs: &NotifyPrefs,
        target: &Target,
        result: Result<Value, String>,
        now_unix: i64,
    ) -> Option<Announce> {
        let key = target.key();
        self.in_flight.remove(&key);
        // Unfollowed while the read was in flight: the
        // answer is no longer wanted (v1).
        if !self.is_following(target) {
            return None;
        }
        match result {
            Err(reason) => {
                // Transport loss is not an unreachable repo:
                // park a minute, count nothing (v1 reads
                // nothing before the daemon connects).
                if reason.starts_with("Not connected")
                    || reason.contains("daemon client stopped")
                    || reason.contains("connection lost")
                {
                    self.due.insert(key, now_unix + delay_secs(0));
                    return None;
                }
                if let Some(pause) = rate_limit_pause_secs(&reason, now_unix) {
                    self.rate_limited_until = self.rate_limited_until.max(now_unix + pause);
                    self.due.insert(key, self.rate_limited_until);
                    return None;
                }
                let count = self.failures.get(&key).copied().unwrap_or(0) + 1;
                self.failures.insert(key.clone(), count);
                self.due.insert(key.clone(), now_unix + delay_secs(count));
                if count >= 2 && self.unreachable.insert(key.clone()) {
                    let title = format!("Can't check #{}", target.number);
                    let body = "Its repository is unreachable. Koko keeps trying.".to_owned();
                    return Some(Announce {
                        notice: format!("{title}. {body}"),
                        id: format!("pull-follow:{key}::{body}"),
                        title,
                        body,
                        group: format!("pull-follow:{key}"),
                    });
                }
                None
            }
            Ok(detail) => {
                self.failures.remove(&key);
                self.unreachable.remove(&key);
                self.due.insert(key.clone(), now_unix + delay_secs(0));
                let (title, url, raw) = signature_of(&detail)?;
                // Mergeability still calculating: recheck
                // once shortly for this head, then back to
                // the normal minute so a stuck unknown
                // cannot spend quota (v1).
                if merge_unknown(&raw) && self.unknown_rechecked.get(&key) != Some(&raw.head) {
                    self.unknown_rechecked.insert(key.clone(), raw.head.clone());
                    self.due.insert(key.clone(), now_unix + 15);
                } else if !merge_unknown(&raw) {
                    self.unknown_rechecked.remove(&key);
                }
                let record = self.records.iter_mut().find(|r| r.target.key() == key)?;
                let signature = with_known_merge_state(record.signature.as_ref(), raw);
                let found = events(record.signature.as_ref(), &signature)
                    .into_iter()
                    .filter(|event| {
                        FOLLOW_KINDS
                            .iter()
                            .position(|(kind, _)| *kind == event.kind)
                            .is_some_and(|i| prefs.events[i])
                    })
                    .map(|event| event.text)
                    .collect::<Vec<_>>();
                record.title.clone_from(&title);
                record.url.clone_from(&url);
                let done = ended(&signature);
                let head = signature.head.clone();
                record.signature = Some(signature);
                let notice = (!found.is_empty()).then(|| {
                    let title = format!("#{} {title}", target.number);
                    let body = found.join(" \u{b7} ");
                    Announce {
                        notice: format!("{title} \u{b7} {body}"),
                        id: format!("pull-follow:{key}:{head}:{body}"),
                        title,
                        body,
                        group: format!("pull-follow:{key}"),
                    }
                });
                if done {
                    self.records.retain(|r| r.target.key() != key);
                    self.due.remove(&key);
                }
                self.save();
                notice
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sig(state: &str) -> Signature {
        Signature {
            state: state.to_owned(),
            draft: false,
            head: "abc".to_owned(),
            failing: Vec::new(),
            review: String::new(),
            comments: Some(1),
            conflict: false,
            merge_state: "BLOCKED".to_owned(),
            merge_unknown: false,
        }
    }

    #[test]
    fn events_match_v1() {
        assert!(events(None, &sig("OPEN")).is_empty(), "baseline is quiet");
        assert_eq!(events(Some(&sig("OPEN")), &sig("MERGED"))[0].text, "Merged");
        let mut next = sig("OPEN");
        next.failing = vec!["ci".to_owned()];
        next.review = "APPROVED".to_owned();
        next.comments = Some(3);
        next.merge_state = "CLEAN".to_owned();
        let texts: Vec<_> = events(Some(&sig("OPEN")), &next)
            .into_iter()
            .map(|e| e.text)
            .collect();
        assert_eq!(
            texts,
            [
                "Check failed: ci",
                "Approved",
                "2 new comments",
                "Ready to merge"
            ]
        );
        // Draft check failures stay quiet.
        next.draft = true;
        assert!(
            !events(Some(&sig("OPEN")), &next)
                .iter()
                .any(|e| e.kind == "checks")
        );
    }

    #[test]
    fn unknown_mergeability_keeps_last_known_and_rechecks_once() {
        // v1 followModel.test: an UNKNOWN read is marked,
        // a known CLEAN read is not.
        let detail = |mergeable: &str, merge_state: &str| {
            json!({
                "pull_request": {"title": "T", "url": "u", "state": "OPEN",
                    "is_draft": false, "review_decision": "",
                    "mergeable": mergeable, "merge_state_status": merge_state},
                "head_sha": "abc", "checks": [], "comment_count": 2,
            })
        };
        let (_, _, unknown) = signature_of(&detail("UNKNOWN", "")).expect("unknown detail parses");
        assert!(merge_unknown(&unknown));
        let (_, _, clean) =
            signature_of(&detail("MERGEABLE", "CLEAN")).expect("clean detail parses");
        assert!(!merge_unknown(&clean));
        // The carried signature keeps the known conflict,
        // so neither the unknown read nor the next known
        // conflicting read announces it again.
        let mut conflicting = sig("OPEN");
        conflicting.conflict = true;
        conflicting.merge_state = "DIRTY".to_owned();
        // Same comment count as the unknown read above,
        // so only mergeability differs between them.
        conflicting.comments = Some(2);
        let mut unknown_state = unknown.clone();
        unknown_state.merge_state = "UNKNOWN".to_owned();
        let carried = with_known_merge_state(Some(&conflicting), unknown_state);
        assert!(carried.conflict);
        assert_eq!(carried.merge_state, "DIRTY");
        assert!(carried.merge_unknown);
        assert!(events(Some(&conflicting), &carried).is_empty());
        assert!(events(Some(&carried), &conflicting).is_empty());
        // Unknown alone never announces conflict or readiness.
        let mut unknown_conflict = sig("OPEN");
        unknown_conflict.conflict = true;
        unknown_conflict.merge_state = "UNKNOWN".to_owned();
        assert!(events(Some(&sig("OPEN")), &unknown_conflict).is_empty());
        // A conflict first seen after an unknown baseline
        // still announces once.
        let baseline = with_known_merge_state(None, unknown);
        let texts: Vec<_> = events(Some(&baseline), &conflicting)
            .into_iter()
            .map(|e| e.text)
            .collect();
        assert_eq!(texts, ["Now has conflicts"]);
        // The poller rechecks an unknown head once after
        // 15s, then returns to the normal minute.
        let prefs = NotifyPrefs::default();
        let mut follow = Follow::default();
        let target = Target {
            project_id: "p1".to_owned(),
            number: 7,
            repo: None,
        };
        follow.follow(target.clone(), "T".into(), "u".into());
        assert_eq!(
            follow.apply(&prefs, &target, Ok(detail("UNKNOWN", "")), 1000),
            None,
            "first read is the baseline"
        );
        assert!(
            follow
                .due_now(&prefs, 1014, (12, 0, 0), Link::Online)
                .is_empty()
        );
        assert_eq!(
            follow.due_now(&prefs, 1015, (12, 0, 0), Link::Online).len(),
            1,
            "unknown head rechecks after 15s"
        );
        assert_eq!(
            follow.apply(&prefs, &target, Ok(detail("UNKNOWN", "")), 1015),
            None
        );
        assert!(
            follow
                .due_now(&prefs, 1030, (12, 0, 0), Link::Online)
                .is_empty(),
            "same unknown head is not rechecked short twice"
        );
        assert_eq!(
            follow.due_now(&prefs, 1075, (12, 0, 0), Link::Online).len(),
            1
        );
    }

    #[test]
    fn quiet_parks_until_window_end() {
        let quiet = QuietHours {
            enabled: true,
            start: 22,
            end: 7,
        };
        assert_eq!(quiet_ends_in(&quiet, 23, 30, 0), Some(7 * 3600 + 1800));
        assert_eq!(quiet_ends_in(&quiet, 6, 59, 30), Some(30));
        assert_eq!(quiet_ends_in(&quiet, 12, 0, 0), None);
        assert_eq!(delay_secs(0), 60);
        assert_eq!(delay_secs(9), 900);
    }

    #[test]
    fn rate_limit_pause_reads_the_named_wait() {
        assert_eq!(rate_limit_pause_secs("boom", 0), None);
        assert_eq!(
            rate_limit_pause_secs("API rate limit exceeded, retry after 5 minutes", 0),
            Some(300)
        );
        assert_eq!(
            rate_limit_pause_secs("secondary rate limit", 0),
            Some(900),
            "no time named: the 15 minute cap"
        );
    }

    #[test]
    fn poller_baselines_then_announces_once() {
        let prefs = NotifyPrefs::default();
        let mut follow = Follow::default();
        let target = Target {
            project_id: "p1".to_owned(),
            number: 7,
            repo: None,
        };
        follow.auto_follow(&prefs, target.clone(), "T".into(), "u".into());
        let due = follow.due_now(&prefs, 1000, (12, 0, 0), Link::Online);
        assert_eq!(due.len(), 1);
        let detail = json!({
            "pull_request": {"title": "T", "url": "u", "state": "OPEN",
                "is_draft": false, "review_decision": "", "mergeable": "MERGEABLE",
                "merge_state_status": "BLOCKED"},
            "head_sha": "abc", "checks": [], "comment_count": 0,
        });
        assert_eq!(
            follow.apply(&prefs, &target, Ok(detail.clone()), 1000),
            None,
            "first read is the baseline"
        );
        assert!(
            follow
                .due_now(&prefs, 1030, (12, 0, 0), Link::Online)
                .is_empty()
        );
        let mut merged = detail;
        merged["pull_request"]["state"] = json!("MERGED");
        assert_eq!(
            follow.due_now(&prefs, 1061, (12, 0, 0), Link::Online).len(),
            1
        );
        let announced = follow
            .apply(&prefs, &target, Ok(merged), 1061)
            .expect("merged announces");
        assert_eq!(announced.notice, "#7 T \u{b7} Merged");
        assert_eq!(announced.title, "#7 T");
        assert_eq!(announced.body, "Merged");
        assert_eq!(announced.group, "pull-follow:p1:7");
        assert_eq!(announced.id, "pull-follow:p1:7:abc:Merged");
        assert!(follow.records.is_empty(), "following ends on merge");
        // Quiet hours park the read itself.
        follow.follow(target, "T".into(), "u".into());
        let quiet_prefs = NotifyPrefs {
            quiet: QuietHours {
                enabled: true,
                start: 22,
                end: 7,
            },
            ..NotifyPrefs::default()
        };
        assert!(
            follow
                .due_now(&quiet_prefs, 2000, (23, 0, 0), Link::Online)
                .is_empty()
        );
        assert!(
            follow
                .due_now(&quiet_prefs, 2000 + 3600, (0, 0, 0), Link::Online)
                .is_empty()
        );
    }

    #[test]
    fn records_parse_drops_malformed() {
        let rows = parse_records(&json!([
            {"projectId": "p", "number": 1, "title": "a", "url": "u", "signature": null},
            {"projectId": "", "number": 2},
            {"projectId": "p", "number": 1, "title": "dup"},
            {"projectId": "p", "number": 0},
        ]));
        assert_eq!(rows.len(), 1);
        assert_eq!(parse_records(&records_json(&rows)), rows);
    }
}
