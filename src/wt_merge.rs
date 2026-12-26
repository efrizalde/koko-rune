//! Worktree branch merge (v1 9f61367
//! `dialogs/MergeBranch.tsx`, #1870): preview a
//! fast-forward of a thread's worktree branch into a
//! local target branch, then confirm with the exact
//! heads the preview showed — the daemon refuses when
//! either head moved. Pure core + dialog state here;
//! paint lives in main, wire in daemon via
//! `crate::features::Call`. Recorded from v1
//! `packages/koko-client/src/types.ts`
//! (`WorktreeMerge*`, `WORKTREE_MERGE_FEATURE`) and the
//! dialog at 9f61367; verdict/message copy is the
//! daemon's, painted verbatim.

use serde_json::Value;

/// Feature gate (v1 `WORKTREE_MERGE_FEATURE`): the
/// header menu row paints only when the thread's
/// daemon lists it; an older kokod never does.
pub const FEATURE: &str = "threads.worktree.merge.v1";

/// The daemon lists the merge feature.
pub fn supported(features: &[String]) -> bool {
    features.iter().any(|feature| feature == FEATURE)
}

/// Preview verdict (v1 `WorktreeMergeVerdict`): only
/// `FastForward` can confirm; `AlreadyMerged` reads
/// calm, every other verdict paints red (v1 dialog).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Target can fast-forward to the source head.
    FastForward,
    /// Source is already contained in the target.
    AlreadyMerged,
    /// Histories diverged; fast-forward impossible.
    Diverged,
    /// The worktree has uncommitted changes.
    DirtyWorktree,
    /// The target checkout has uncommitted changes.
    DirtyTarget,
    /// The target branch is checked out elsewhere.
    TargetCheckedOut,
    /// Source and target are the same branch.
    SameBranch,
    /// No target branch to merge into.
    NoTarget,
}

impl Verdict {
    /// Parses the wire word; unknown words refuse so a
    /// newer daemon's verdict never paints as mergeable.
    pub fn parse(word: &str) -> Option<Self> {
        Some(match word {
            "fast_forward" => Self::FastForward,
            "already_merged" => Self::AlreadyMerged,
            "diverged" => Self::Diverged,
            "dirty_worktree" => Self::DirtyWorktree,
            "dirty_target" => Self::DirtyTarget,
            "target_checked_out" => Self::TargetCheckedOut,
            "same_branch" => Self::SameBranch,
            "no_target" => Self::NoTarget,
            _ => return None,
        })
    }

    /// Message paints in text ink, not red (v1).
    pub fn calm(self) -> bool {
        matches!(self, Self::FastForward | Self::AlreadyMerged)
    }
}

/// One commit the merge would bring in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    /// Full commit id (painted as its first 7 chars).
    pub id: String,
    /// Subject line, verbatim.
    pub subject: String,
}

impl Commit {
    /// Short id as v1 paints it (`id.slice(0, 7)`).
    pub fn short_id(&self) -> String {
        short(&self.id)
    }
}

/// First 7 chars of a head/id (v1 `slice(0, 7)`).
pub fn short(id: &str) -> String {
    id.chars().take(7).collect()
}

/// `threads.worktree.merge_preview` result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    /// The thread's worktree branch.
    pub source_branch: String,
    /// Local branches the picker offers.
    pub targets: Vec<String>,
    /// Chosen/default target; `None` = no target.
    pub target_branch: Option<String>,
    /// Capped commit list, newest first as sent.
    pub commits: Vec<Commit>,
    /// Full commit count (may exceed `commits.len()`).
    pub commit_count: u64,
    /// Merge verdict for this target.
    pub verdict: Verdict,
    /// Plain-words verdict line, daemon copy verbatim.
    pub message: String,
    /// Source head the confirm must still match.
    pub source_head: String,
    /// Target head the confirm must still match.
    pub target_head: Option<String>,
}

impl Preview {
    /// Commits past the capped list ("And N more.").
    pub fn more_commits(&self) -> u64 {
        self.commit_count
            .saturating_sub(u64::try_from(self.commits.len()).unwrap_or(u64::MAX))
    }
}

/// Parses a preview result; `None` when the shape is
/// not one this build can paint honestly.
pub fn parse_preview(value: &Value) -> Option<Preview> {
    let text = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_owned);
    let targets: Vec<String> = value
        .get("targets")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let commits: Vec<Commit> = value
        .get("commits")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    Some(Commit {
                        id: row.get("id")?.as_str()?.to_owned(),
                        subject: row.get("subject")?.as_str()?.to_owned(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Some(Preview {
        source_branch: text("source_branch")?,
        targets,
        target_branch: text("target_branch"),
        commit_count: value
            .get("commit_count")
            .and_then(Value::as_u64)
            .unwrap_or_else(|| u64::try_from(commits.len()).unwrap_or(0)),
        commits,
        verdict: Verdict::parse(value.get("verdict")?.as_str()?)?,
        message: text("message")?,
        source_head: text("source_head")?,
        target_head: text("target_head"),
    })
}

/// `threads.worktree.merge` result (the refreshed
/// inspect payload rides along unread: lists refresh
/// paints the new state, as v1 `refreshLists`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeResult {
    /// Branch merged into.
    pub target_branch: String,
    /// New target head.
    pub head: String,
    /// It was already merged; nothing moved.
    pub already_merged: bool,
}

impl MergeResult {
    /// Result line, v1 wording verbatim.
    pub fn line(&self) -> String {
        if self.already_merged {
            format!("Already merged into {}.", self.target_branch)
        } else {
            format!(
                "Merged into {} at {}.",
                self.target_branch,
                short(&self.head)
            )
        }
    }
}

/// Parses a merge result.
pub fn parse_result(value: &Value) -> Option<MergeResult> {
    Some(MergeResult {
        target_branch: value.get("target_branch")?.as_str()?.to_owned(),
        head: value.get("head")?.as_str()?.to_owned(),
        already_merged: value
            .get("already_merged")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

/// Confirm payload: the preview's exact heads, so a
/// branch that moved since preview refuses daemon-side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirm {
    /// Target branch from the preview.
    pub target_branch: String,
    /// Previewed source head.
    pub expected_source_head: String,
    /// Previewed target head.
    pub expected_target_head: String,
}

/// Merge dialog state (v1 `MergeBranch`): one thread,
/// preview refetched on open/target-pick/refresh and
/// after a refused confirm (fresh state beside the
/// refusal, never a blind retry). Stale preview
/// settles drop by request id (v1 request ref).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog {
    /// Thread whose worktree branch merges.
    pub thread_id: String,
    /// Owning machine; `None` = local daemon.
    pub machine: Option<String>,
    /// Worktree branch known before preview lands
    /// (header description seed, v1 `thread.worktree`).
    pub source_seed: Option<String>,
    /// Picked target; `None` = daemon default.
    pub target: Option<String>,
    /// Last preview; cleared on target pick (v1).
    pub preview: Option<Preview>,
    /// Settled merge, once confirmed.
    pub result: Option<MergeResult>,
    /// Problem line (preview or merge refusal).
    pub error: Option<String>,
    /// Merge confirm in flight; close refuses (v1).
    pub busy: bool,
    /// Target picker list open.
    pub picker_open: bool,
    /// Latest preview request id.
    pub request: u64,
}

impl Dialog {
    /// Opens for a thread; caller queues the preview.
    pub fn new(thread_id: String, machine: Option<String>, source_seed: Option<String>) -> Self {
        Self {
            thread_id,
            machine,
            source_seed,
            target: None,
            preview: None,
            result: None,
            error: None,
            busy: false,
            picker_open: false,
            request: 0,
        }
    }

    /// Source branch for the description: preview wins,
    /// then the thread's known branch, then v1's
    /// "This branch".
    pub fn source_label(&self) -> &str {
        if let Some(preview) = &self.preview {
            &preview.source_branch
        } else if let Some(seed) = &self.source_seed {
            seed
        } else {
            "This branch"
        }
    }

    /// Header description, v1 wording verbatim.
    pub fn description(&self) -> String {
        format!(
            "{} into a local branch. Fast-forward only.",
            self.source_label()
        )
    }

    /// Starts a preview fetch: bumps the request id and
    /// clears the problem line (v1 effect). The old
    /// preview stays painted on refresh; a target pick
    /// clears it first via [`Self::pick_target`].
    pub fn begin_preview(&mut self) -> u64 {
        self.request += 1;
        self.error = None;
        self.request
    }

    /// Picks a target: preview clears until the refetch
    /// lands, so stale commits/verdict never paint
    /// under the new target (v1 `setPreview(null)`).
    pub fn pick_target(&mut self, branch: String) {
        self.preview = None;
        self.picker_open = false;
        self.target = Some(branch);
    }

    /// Folds a preview settle; stale requests drop.
    pub fn apply_preview(&mut self, request: u64, result: Result<Preview, String>) {
        if request != self.request {
            return;
        }
        match result {
            Ok(preview) => {
                self.preview = Some(preview);
                self.error = None;
            }
            Err(reason) => self.error = Some(reason),
        }
    }

    /// Confirm gate (v1 `canMerge` + heads present):
    /// fast-forward verdict, both heads known, not busy,
    /// no result yet.
    pub fn can_merge(&self) -> bool {
        !self.busy
            && self.result.is_none()
            && self.preview.as_ref().is_some_and(|preview| {
                preview.verdict == Verdict::FastForward
                    && preview.target_branch.is_some()
                    && preview.target_head.is_some()
            })
    }

    /// Takes the confirm payload and marks busy; `None`
    /// when the gate refuses (nothing is sent).
    pub fn confirm(&mut self) -> Option<Confirm> {
        if !self.can_merge() {
            return None;
        }
        let preview = self.preview.as_ref()?;
        let confirm = Confirm {
            target_branch: preview.target_branch.clone()?,
            expected_source_head: preview.source_head.clone(),
            expected_target_head: preview.target_head.clone()?,
        };
        self.busy = true;
        self.error = None;
        self.picker_open = false;
        Some(confirm)
    }

    /// Folds a merge settle. True = refetch the preview
    /// (refusal: the branch may have moved under it).
    pub fn apply_merge(&mut self, result: Result<MergeResult, String>) -> bool {
        self.busy = false;
        match result {
            Ok(result) => {
                self.result = Some(result);
                self.error = None;
                false
            }
            Err(reason) => {
                self.error = Some(reason);
                true
            }
        }
    }

    /// Close gate (v1 `dismiss`): never while merging.
    pub fn dismissible(&self) -> bool {
        !self.busy
    }

    /// Loading line gate: no preview, no problem, no
    /// result yet (v1 "Checking branches").
    pub fn checking(&self) -> bool {
        self.preview.is_none() && self.error.is_none() && self.result.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn preview_json(verdict: &str) -> Value {
        json!({
            "source_branch": "koko/t1",
            "targets": ["main", "dev"],
            "target_branch": "main",
            "commits": [
                {"id": "abcdef1234567", "subject": "fix scroll"},
                {"id": "1234567abcdef", "subject": "add test"}
            ],
            "commit_count": 5,
            "verdict": verdict,
            "message": "main can fast-forward by 5 commits.",
            "source_head": "abcdef1234567",
            "target_head": "9999999aaaaaa"
        })
    }

    #[test]
    fn feature_gate_and_verdict_words() {
        assert!(supported(&[FEATURE.to_owned()]));
        assert!(!supported(&["queue.pause.v1".to_owned()]));
        assert!(!supported(&[]));
        for (word, verdict, calm) in [
            ("fast_forward", Verdict::FastForward, true),
            ("already_merged", Verdict::AlreadyMerged, true),
            ("diverged", Verdict::Diverged, false),
            ("dirty_worktree", Verdict::DirtyWorktree, false),
            ("dirty_target", Verdict::DirtyTarget, false),
            ("target_checked_out", Verdict::TargetCheckedOut, false),
            ("same_branch", Verdict::SameBranch, false),
            ("no_target", Verdict::NoTarget, false),
        ] {
            assert_eq!(Verdict::parse(word), Some(verdict), "{word}");
            assert_eq!(verdict.calm(), calm, "{word}");
        }
        assert_eq!(Verdict::parse("squash"), None);
    }

    #[test]
    fn preview_parse_caps_and_truncation() {
        let preview = parse_preview(&preview_json("fast_forward")).unwrap();
        assert_eq!(preview.source_branch, "koko/t1");
        assert_eq!(preview.targets, ["main", "dev"]);
        assert_eq!(preview.commits[0].short_id(), "abcdef1");
        assert_eq!(preview.more_commits(), 3);
        // Unknown verdict / missing heads refuse the shape.
        assert!(parse_preview(&preview_json("squash")).is_none());
        let mut broken = preview_json("fast_forward");
        broken.as_object_mut().unwrap().remove("source_head");
        assert!(parse_preview(&broken).is_none());
        // No-target shape: null target + head parse fine.
        let mut none = preview_json("no_target");
        none["target_branch"] = json!(null);
        none["target_head"] = json!(null);
        let preview = parse_preview(&none).unwrap();
        assert_eq!(preview.target_branch, None);
        assert_eq!(preview.target_head, None);
    }

    #[test]
    fn confirm_gated_on_verdict_and_heads() {
        let mut dialog = Dialog::new("t1".into(), None, Some("koko/t1".into()));
        assert_eq!(
            dialog.description(),
            "koko/t1 into a local branch. Fast-forward only."
        );
        assert!(dialog.checking());
        assert!(!dialog.can_merge());
        let request = dialog.begin_preview();
        // Stale settle drops.
        dialog.apply_preview(
            request + 1,
            Ok(parse_preview(&preview_json("fast_forward")).unwrap()),
        );
        assert!(dialog.preview.is_none());
        dialog.apply_preview(
            request,
            Ok(parse_preview(&preview_json("fast_forward")).unwrap()),
        );
        assert!(dialog.can_merge());
        let confirm = dialog.confirm().unwrap();
        assert_eq!(confirm.target_branch, "main");
        assert_eq!(confirm.expected_source_head, "abcdef1234567");
        assert_eq!(confirm.expected_target_head, "9999999aaaaaa");
        // Busy: no second confirm, no dismiss.
        assert!(dialog.confirm().is_none());
        assert!(!dialog.dismissible());
        // Refusal: error named, preview refetch owed.
        assert!(dialog.apply_merge(Err("target moved".into())));
        assert_eq!(dialog.error.as_deref(), Some("target moved"));
        assert!(dialog.dismissible());
        // Diverged preview never confirms.
        let request = dialog.begin_preview();
        assert!(dialog.error.is_none(), "refetch clears the problem");
        dialog.apply_preview(
            request,
            Ok(parse_preview(&preview_json("diverged")).unwrap()),
        );
        assert!(!dialog.can_merge());
        assert!(dialog.confirm().is_none());
    }

    #[test]
    fn pick_clears_preview_and_result_line() {
        let mut dialog = Dialog::new("t1".into(), None, None);
        assert_eq!(dialog.source_label(), "This branch");
        let request = dialog.begin_preview();
        dialog.apply_preview(
            request,
            Ok(parse_preview(&preview_json("already_merged")).unwrap()),
        );
        assert!(!dialog.can_merge(), "already merged is not a confirm");
        dialog.picker_open = true;
        dialog.pick_target("dev".into());
        assert!(dialog.preview.is_none());
        assert!(!dialog.picker_open);
        assert_eq!(dialog.target.as_deref(), Some("dev"));
        let merged = parse_result(&json!({
            "target_branch": "dev", "head": "abcdef1234567",
            "already_merged": false,
            "inspect": {"path": "/wt", "branch": "koko/t1"}
        }))
        .unwrap();
        assert!(!dialog.apply_merge(Ok(merged)));
        assert_eq!(
            dialog.result.as_ref().unwrap().line(),
            "Merged into dev at abcdef1."
        );
        let already = MergeResult {
            target_branch: "dev".into(),
            head: "abcdef1234567".into(),
            already_merged: true,
        };
        assert_eq!(already.line(), "Already merged into dev.");
    }
}
