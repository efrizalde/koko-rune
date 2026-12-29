//! Pal group chat stage (v1 `6b5042c`
//! `pals/GroupChat.tsx`, client `palGroups.ts` and
//! `palGroupConversations.ts`): floating member
//! cluster and frosted name/status chip, centered
//! timeline (user bubbles right, Pal bubbles with
//! portrait and name, notices, round/plan-end rules,
//! plan card with its actions), empty hero with
//! member chips, and the floating composer with
//! @mention picker, Split work, send/stop. State
//! lives on `PalsUi` (held timeline from r38); this
//! module paints it and queues the group send,
//! continue, stop, plan-act, and plan step edit calls
//! (r42: a proposed/pending step's who-select cycles
//! the active members, kit Select precedent, and a
//! proposed multi-step plan removes a step, both via
//! `pals.groups.plan.edit`). Attachments (r45, v1
//! `7d6028d` `conversations/Attachments.tsx` +
//! `actions.ts` `uploadGroupFiles` + client
//! `palGroupConversations.ts`): the paperclip picks
//! files, each uploads in pick order through the
//! owner's `POST /assets` seam, and the batch lands
//! as removable chips only when every upload did
//! (a refusal keeps the held chips and names the
//! line); send carries them, text may be empty,
//! over twenty blocks send + Split work with v1's
//! line. Group Details (r47, v1 `7d6028d`
//! `GroupDetailPane`): the dock content while a group
//! chat is open (header cluster / title toggle /
//! Ctrl+J), replacing the coding dock — identity card
//! with Edit group settings… (the sheet), Members
//! (press opens the Pal via `pals.open`, organizer
//! marked, Active/Muted), Rules (who/first answers,
//! group instructions when set). Group settings/delete
//! ride the sheet + confirm in `crate::pals_ui`.

use rune::{Color, El, Icon, Key, ScrollSpec, TextEdit, auto_grow, col, el, icon, row, text_input};

use crate::pals_rpc::{
    PAL_GROUP_ATTACHMENTS_MAX, PAL_GROUP_KEEP_TALKING_MAX_ROUNDS, PAL_GROUP_MESSAGE_MAX_CHARS,
    PalAction, PalGroupAttachment, PalGroupAuthor, PalGroupMessage, PalGroupMessageKind,
    PalGroupNotice, PalGroupPlan, PalGroupPlanAction, PalGroupPlanStatus, PalGroupPlanStepEdit,
    PalGroupPlanStepStatus, PalGroupReplyMode, PalGroupSpeakingMode, SendGroupMessage,
};
use crate::pals_ui::{Group, Intent, PalsUi, avatar, group_avatars_sized};
use crate::{State, Tokens, font, glyph, label};

static ARROW_UP: Icon = glyph(
    "group-arrow-up",
    r#"<path d="M12 19V5M6 11l6-6 6 6" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static ARROW_R: Icon = glyph(
    "group-arrow-r",
    r#"<path d="M5 12h14M13 6l6 6-6 6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static STOP: Icon = glyph(
    "group-stop",
    r#"<rect x="6" y="6" width="12" height="12" rx="2.5" fill="currentColor"/>"#,
);
static CLIP: Icon = glyph(
    "group-clip",
    r#"<path d="m21.4 11.05-9.19 9.19a6 6 0 0 1-8.49-8.49l8.57-8.57A4 4 0 1 1 18 8.84l-8.59 8.57a2 2 0 0 1-2.83-2.83l8.49-8.48" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static USERS: Icon = glyph(
    "group-users",
    r#"<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/><circle cx="9" cy="7" r="4" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M22 21v-2a4 4 0 0 0-3-3.87M16 3.13a4 4 0 0 1 0 7.75" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
);

static CHEVRON: Icon = glyph(
    "group-chevron",
    r#"<path d="m6 9 6 6 6-6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static CLOSE: Icon = glyph(
    "group-close",
    r#"<path d="M6 6l12 12M18 6L6 18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);
static GEAR: Icon = glyph(
    "group-detail-gear",
    r#"<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><circle cx="12" cy="12" r="3.2" fill="none" stroke="currentColor" stroke-width="1.7"/>"#,
);

/// The label that addresses everyone (v1 `EVERYONE_LABEL`).
const EVERYONE: &str = "everyone";

/// v1 `attachmentProblem`: why the composer's
/// attachments can't be sent, or none.
pub fn attachment_problem(count: usize) -> Option<String> {
    (count > PAL_GROUP_ATTACHMENTS_MAX)
        .then(|| format!("Attach up to {PAL_GROUP_ATTACHMENTS_MAX} files to one message"))
}

/// v1 `fileSize`: a file's size, short.
pub fn file_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        // v1 rounds half up (`Math.round`).
        format!("{} KB", (bytes + 512) / 1024)
    } else {
        // v1 `toFixed(1)`, in integer tenths.
        let tenths = (u128::from(bytes) * 10 + 512 * 1024) / (1024 * 1024);
        format!("{}.{} MB", tenths / 10, tenths % 10)
    }
}

/// v1 `addAttachments`: uploads join the held chips
/// once each (by asset), in the order picked.
pub fn add_attachments(held: &mut Vec<PalGroupAttachment>, added: Vec<PalGroupAttachment>) {
    for attachment in added {
        if !held.iter().any(|a| a.asset_id == attachment.asset_id) {
            held.push(attachment);
        }
    }
}

/// v1 `mentionQuery`: the `@query` at the end of the
/// text (byte start, query), or none. An `@` inside a
/// word (email) does not start one; a line break, a
/// second space, or >40 chars ends it.
pub fn mention_query(text: &str) -> Option<(usize, &str)> {
    let at = text.rfind('@')?;
    if at > 0
        && text[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_ascii_alphanumeric() || "._%+-".contains(c))
    {
        return None;
    }
    let query = &text[at + 1..];
    if query.contains('\n') || query.contains("  ") || query.chars().count() > 40 {
        return None;
    }
    // A second space after one space still ends it; the
    // check above covers "  " anywhere, v1's /\s\s/.
    Some((at, query))
}

/// v1 `mentionMatches`: starts-with then contains,
/// case-insensitive; everyone first when it matches
/// and more than one candidate exists.
pub fn mention_matches<'a>(
    candidates: &'a [(String, String)],
    query: &str,
) -> (bool, Vec<&'a (String, String)>) {
    let q = query.trim().to_lowercase();
    let starts: Vec<_> = candidates
        .iter()
        .filter(|(_, name)| name.to_lowercase().starts_with(&q))
        .collect();
    let contains: Vec<_> = candidates
        .iter()
        .filter(|c| !starts.contains(c) && c.1.to_lowercase().contains(&q))
        .collect();
    (
        candidates.len() > 1 && EVERYONE.starts_with(&q),
        [starts, contains].concat(),
    )
}

/// v1 `keptMentions`: picks whose `@name` is still in
/// the text, in text order, once each.
pub fn kept_mentions(text: &str, picked: &[(String, String)]) -> Vec<String> {
    let lower = text.to_lowercase();
    let mut found: Vec<(usize, String)> = picked
        .iter()
        .filter_map(|(id, name)| {
            lower
                .find(&format!("@{}", name.to_lowercase()))
                .map(|at| (at, id.clone()))
        })
        .collect();
    found.sort_by_key(|(at, _)| *at);
    let mut out: Vec<String> = Vec::new();
    for (_, id) in found {
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// v1 `keepsEveryone`: `@everyone` still written, not
/// glued to a word on either side.
pub fn keeps_everyone(text: &str) -> bool {
    let lower = text.to_lowercase();
    let needle = format!("@{EVERYONE}");
    let mut from = 0;
    while let Some(rel) = lower[from..].find(&needle) {
        let at = from + rel;
        let before_ok = at == 0
            || !lower[..at]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || "._%+-".contains(c));
        let after = &lower[at + needle.len()..];
        let after_ok = !after
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        if before_ok && after_ok {
            return true;
        }
        from = at + needle.len();
    }
    false
}

/// v1 `noticeLine`.
pub fn notice_line(notice: Option<&PalGroupNotice>, detail: &str) -> String {
    let detail = detail.trim();
    match notice {
        Some(PalGroupNotice::MemberUnavailable) => {
            "Can't answer right now. It is inactive or paused.".to_owned()
        }
        Some(PalGroupNotice::MemberTimeout) => {
            "Ran out of time and sat out the rest of the round.".to_owned()
        }
        Some(PalGroupNotice::MemberFailed) => {
            if detail.is_empty() {
                "Couldn't answer and sat out the rest of the round.".to_owned()
            } else {
                format!("Couldn't answer and sat out the rest of the round: {detail}")
            }
        }
        Some(PalGroupNotice::PlanFailed) => {
            if detail.is_empty() {
                "Couldn't make a plan.".to_owned()
            } else {
                format!("Couldn't make a plan: {detail}")
            }
        }
        Some(PalGroupNotice::PlanStopped) => "The plan was stopped.".to_owned(),
        _ => detail.to_owned(),
    }
}

/// v1 `canContinue`: no round/planning running and the
/// newest message is a round end.
pub fn can_continue(group: &Group, timeline: &[PalGroupMessage]) -> bool {
    if group.talking || group.planning.is_some() {
        return false;
    }
    let last = timeline.last().or(group.last_message.as_deref());
    last.is_some_and(|m| m.kind == PalGroupMessageKind::RoundEnd)
}

/// v1 `keepTalkingLine`.
fn keep_talking_line(group: &Group) -> Option<String> {
    (group.auto_round > 0).then(|| {
        format!(
            "Keep talking: round {} of {PAL_GROUP_KEEP_TALKING_MAX_ROUNDS}",
            group.auto_round
        )
    })
}

/// v1 `planActions`, in button order.
fn plan_actions(plan: &PalGroupPlan) -> Vec<PalGroupPlanAction> {
    let step = plan.current_step.and_then(|at| plan.steps.get(at as usize));
    match plan.status {
        PalGroupPlanStatus::Proposed => {
            vec![PalGroupPlanAction::Start, PalGroupPlanAction::Dismiss]
        }
        PalGroupPlanStatus::Running => vec![PalGroupPlanAction::Stop],
        PalGroupPlanStatus::Waiting => {
            if step.is_some_and(|s| s.status == PalGroupPlanStepStatus::Failed) {
                vec![PalGroupPlanAction::Retry, PalGroupPlanAction::Dismiss]
            } else if step.is_some_and(|s| s.status == PalGroupPlanStepStatus::Done)
                && plan
                    .current_step
                    .is_some_and(|at| (at as usize) + 1 < plan.steps.len())
            {
                vec![PalGroupPlanAction::Continue, PalGroupPlanAction::Dismiss]
            } else {
                vec![PalGroupPlanAction::Dismiss]
            }
        }
        _ => Vec::new(),
    }
}

fn plan_action_label(action: &PalGroupPlanAction) -> &'static str {
    match action {
        PalGroupPlanAction::Start => "Start",
        PalGroupPlanAction::Dismiss => "Dismiss",
        PalGroupPlanAction::Continue => "Next step",
        PalGroupPlanAction::Retry => "Try again",
        PalGroupPlanAction::Stop => "Stop",
        _ => "Plan",
    }
}

/// v1 `planStatusLine`.
fn plan_status_line(plan: &PalGroupPlan, name_of: &dyn Fn(&str) -> String) -> String {
    let total = plan.steps.len();
    let current = plan.current_step.unwrap_or(0) as usize;
    let step = plan.steps.get(current);
    match plan.status {
        PalGroupPlanStatus::Proposed => format!(
            "{} proposed {total} {}. Start it, or reply to change it.",
            name_of(&plan.organizer_pal_id),
            if total == 1 { "step" } else { "steps" }
        ),
        PalGroupPlanStatus::Running => format!(
            "Step {} of {total}: {} is working.",
            current + 1,
            step.map_or_else(|| "A Pal".to_owned(), |s| name_of(&s.pal_id))
        ),
        PalGroupPlanStatus::Waiting => {
            if step.is_some_and(|s| s.status == PalGroupPlanStepStatus::Failed) {
                format!(
                    "Step {} didn't finish. Try again, or reply to say what to change.",
                    current + 1
                )
            } else {
                format!(
                    "Step {} of {total} is done. Reply to ask for changes.",
                    current + 1
                )
            }
        }
        PalGroupPlanStatus::Done => "Every step is done.".to_owned(),
        PalGroupPlanStatus::Cancelled => "This plan was ended.".to_owned(),
        _ => String::new(),
    }
}

fn step_status_label(status: &PalGroupPlanStepStatus) -> &'static str {
    match status {
        PalGroupPlanStepStatus::Running => "Working",
        PalGroupPlanStepStatus::Done => "Done",
        PalGroupPlanStepStatus::Failed => "Didn't finish",
        _ => "Up next",
    }
}

/// Composer send kind (v1 `send(splitWork)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendKind {
    /// Plain message.
    Message,
    /// Split work into a plan.
    SplitWork,
}

impl PalsUi {
    /// The group shown in the main stage, when its
    /// record is held (v1 `usePalGroup(open)`).
    pub fn open_group_record(&self) -> Option<&Group> {
        let id = self.open_group.as_deref()?;
        self.groups.iter().find(|group| group.id == id)
    }

    /// v1 `closeGroup`: leaving for a thread / Pal /
    /// new chat drops the stage (timeline held).
    pub fn close_group(&mut self) {
        self.open_group = None;
        self.selected_group = None;
        self.group_actions_open = false;
        self.group_error = None;
    }

    /// Mention candidates: members that are loaded
    /// Pals, member order, trimmed names (v1).
    fn mention_candidates(&self, group: &Group) -> Vec<(String, String)> {
        group
            .members
            .iter()
            .filter_map(|member| {
                self.pals
                    .iter()
                    .find(|pal| pal.id == member.pal_id)
                    .map(|pal| (pal.id.clone(), pal.name.trim().to_owned()))
            })
            .collect()
    }

    /// Pick a mention row: replace the `@query` with
    /// `@label ` and remember the pick (v1 `pick`).
    pub fn pick_mention(&mut self, pick: Option<(String, String)>) {
        let Some((start, _)) = mention_query(&self.group_draft.text) else {
            return;
        };
        let label = pick
            .as_ref()
            .map_or_else(|| EVERYONE.to_owned(), |(_, name)| name.clone());
        let mut text = self.group_draft.text[..start].to_owned();
        text.push('@');
        text.push_str(&label);
        text.push(' ');
        self.group_draft = TextEdit::new(&text);
        if let Some(candidate) = pick
            && !self.group_picked.iter().any(|(id, _)| id == &candidate.0)
        {
            self.group_picked.push(candidate);
        }
    }

    /// A picked batch starts uploading (v1 `attach`):
    /// the error line clears, send waits.
    pub fn begin_group_attach(&mut self) {
        self.group_uploading = true;
        self.group_error = None;
    }

    /// A picked batch settles (v1 `attach`): every
    /// upload landed, the chips join once each; a
    /// refusal adds none of the batch, keeps the held
    /// chips, and names the line.
    pub fn settle_group_attach(&mut self, result: Result<Vec<PalGroupAttachment>, String>) {
        self.group_uploading = false;
        match result {
            Ok(uploaded) => add_attachments(&mut self.group_attachments, uploaded),
            Err(reason) => self.group_error = Some(reason),
        }
    }

    /// Chip remove (v1 `onRemove`): by asset id.
    pub fn remove_group_attachment(&mut self, asset_id: &str) {
        self.group_attachments
            .retain(|attachment| attachment.asset_id != asset_id);
    }

    /// Composer send (v1 `send`): busy-guarded, over-
    /// limit refused, mentions from the picks still
    /// written (`@everyone` addresses every member).
    /// Attached files carry an empty text (Split work
    /// still needs words); over twenty files or an
    /// upload in flight refuses. The draft clears
    /// only when the daemon settles ok; a refusal
    /// keeps it, and the chips, with the error line.
    pub fn send_group(&mut self, kind: SendKind) {
        let split_work = kind == SendKind::SplitWork;
        let Some(group) = self.open_group_record().cloned() else {
            return;
        };
        let body = self.group_draft.text.trim().to_owned();
        let over = body.chars().count() > PAL_GROUP_MESSAGE_MAX_CHARS;
        let too_many = attachment_problem(self.group_attachments.len()).is_some();
        let can_send = (!body.is_empty() || !self.group_attachments.is_empty())
            && !over
            && !too_many
            && !self.group_uploading;
        let can_split = !body.is_empty()
            && !over
            && !too_many
            && !self.group_uploading
            && group
                .plan
                .as_ref()
                .is_none_or(|plan| plan.status == PalGroupPlanStatus::Proposed);
        if self.group_send_busy || (split_work && !can_split) || (!split_work && !can_send) {
            return;
        }
        let everyone = keeps_everyone(&body);
        let mentions = if everyone {
            group
                .members
                .iter()
                .map(|member| member.pal_id.clone())
                .collect()
        } else {
            kept_mentions(&body, &self.group_picked)
        };
        self.group_send_busy = true;
        self.group_error = None;
        // v1 mints one client id per send and keeps it
        // across a failed retry (posts once); a fresh
        // one after each success.
        let client_id = format!("group-{}-{}", group.id, self.group_client_seq);
        self.queue(PalAction::GroupsSend(Box::new(SendGroupMessage {
            group_id: group.id,
            text: body,
            mentions,
            mention_all: everyone,
            client_id,
            attachments: self.group_attachments.clone(),
            split_work,
        })));
    }

    /// v1 `stopRound`.
    pub fn stop_group(&mut self) {
        if let Some(id) = self.open_group.clone() {
            self.group_actions_open = false;
            self.queue(PalAction::GroupsStop { group_id: id });
        }
    }

    /// v1 `continueRound`.
    pub fn continue_group(&mut self) {
        if let Some(id) = self.open_group.clone() {
            self.queue(PalAction::GroupsContinue { group_id: id });
        }
    }

    /// Older page (v1 `loadTimeline(group, 'older')`).
    pub fn load_older_group(&mut self) {
        if self.timeline_loading {
            return;
        }
        if let (Some(id), Some(first)) = (
            self.open_group.clone(),
            self.timeline.first().map(|m| m.seq),
        ) {
            self.load_timeline(id, Some(first), None);
        }
    }

    /// Plan card action (v1 `actOnPlan`).
    pub fn plan_act(&mut self, action: PalGroupPlanAction) {
        let Some(group) = self.open_group_record() else {
            return;
        };
        let Some(plan) = &group.plan else {
            return;
        };
        let (group_id, plan_id) = (group.id.clone(), plan.id.clone());
        self.queue(PalAction::GroupsPlanAct {
            group_id,
            plan_id,
            action,
        });
    }

    /// Active members loaded as Pals, member order
    /// (v1 `LiveSteps` options).
    fn plan_step_options(&self, group: &Group) -> Vec<String> {
        group
            .members
            .iter()
            .filter(|member| member.active && self.pals.iter().any(|pal| pal.id == member.pal_id))
            .map(|member| member.pal_id.clone())
            .collect()
    }

    /// Plan step edit (v1 `editPlanStep`): remove only
    /// from a proposed plan keeping one step; reassign
    /// only an editable step to another active member.
    pub fn plan_edit_step(&mut self, position: usize, edit: PalGroupPlanStepEdit) {
        let Some(group) = self.open_group_record().cloned() else {
            return;
        };
        let Some(plan) = &group.plan else {
            return;
        };
        let Some(step) = plan.steps.get(position) else {
            return;
        };
        let proposed = plan.status == PalGroupPlanStatus::Proposed;
        let allowed = match &edit {
            PalGroupPlanStepEdit::Remove => proposed && plan.steps.len() > 1,
            PalGroupPlanStepEdit::Reassign { pal_id } => {
                let editable = proposed
                    || (step.status == PalGroupPlanStepStatus::Pending
                        && plan.status != PalGroupPlanStatus::Done
                        && plan.status != PalGroupPlanStatus::Cancelled);
                editable
                    && pal_id != &step.pal_id
                    && self.plan_step_options(&group).contains(pal_id)
            }
        };
        if !allowed {
            return;
        }
        let Ok(position) = u32::try_from(position) else {
            return;
        };
        let (group_id, plan_id) = (group.id.clone(), plan.id.clone());
        self.queue(PalAction::GroupsPlanEdit {
            group_id,
            plan_id,
            position,
            edit,
        });
    }

    /// Who-select press: cycle to the next active
    /// member (kit Select precedent, organizer select).
    pub fn cycle_plan_step(&mut self, position: usize) {
        let Some(group) = self.open_group_record().cloned() else {
            return;
        };
        let Some(current) = group
            .plan
            .as_ref()
            .and_then(|plan| plan.steps.get(position))
            .map(|step| step.pal_id.clone())
        else {
            return;
        };
        let options = self.plan_step_options(&group);
        if options.len() < 2 {
            return;
        }
        let at = options.iter().position(|id| id == &current);
        let next = match at {
            Some(at) => options[(at + 1) % options.len()].clone(),
            None => options[0].clone(),
        };
        self.plan_edit_step(position, PalGroupPlanStepEdit::Reassign { pal_id: next });
    }
}

/// Speaking names for the status lines (v1: loaded
/// Pals only, speaking order).
fn speaking_names(ui: &PalsUi, group: &Group) -> Vec<String> {
    group
        .speaking
        .iter()
        .filter_map(|id| {
            ui.pals
                .iter()
                .find(|pal| &pal.id == id)
                .map(|pal| pal.name.clone())
        })
        .collect()
}

/// First speaking Pal waiting on the user (v1
/// `useWaitingPal`): its conversation thread holds a
/// pending request card. (name, thread_id)
fn waiting_pal(s: &State, group: &Group) -> Option<(String, String)> {
    let ui = &s.pals_ui;
    for (at, thread_id) in group.speaking_threads.iter().enumerate() {
        if s.settings
            .requests
            .iter()
            .any(|request| &request.thread_id == thread_id)
        {
            let name = group
                .speaking
                .get(at)
                .and_then(|id| ui.pals.iter().find(|pal| &pal.id == id))
                .map_or_else(|| "A Pal".to_owned(), |pal| pal.name.clone());
            return Some((name, thread_id.clone()));
        }
    }
    None
}

fn writing_line(names: &[String]) -> String {
    match names {
        [] => "The Pals are talking\u{2026}".to_owned(),
        [one] => format!("{one} is writing\u{2026}"),
        many => format!("{} are writing\u{2026}", many.join(", ")),
    }
}

/// The whole stage (v1 `GroupChatPage`): timeline or
/// empty hero, floating header, floating composer.
pub fn stage(s: &State, t: Tokens) -> El {
    let ui = &s.pals_ui;
    let Some(group) = ui.open_group_record() else {
        return col().key("group-chat").grow(1.0);
    };
    let column_w = if s.dock.open || s.rest.terminal_open || s.rest.panes.len() == 2 {
        312.0
    } else {
        736.0
    };
    let mut body = col()
        .key("group-chat")
        .grow(1.0)
        .min_h(0.0)
        .child(if !ui.timeline_loading && ui.timeline.is_empty() {
            empty_hero(ui, group, t)
        } else {
            timeline(s, ui, group, column_w, t)
        })
        .child(floating_header(s, ui, group, t))
        .child(
            row()
                .key("group-composer-row")
                .justify_center()
                .px(24.0)
                .pb(16.0)
                .child(composer(ui, group, column_w, t)),
        );
    if ui.group_actions_open {
        body = body.child(actions_menu(group, t));
    }
    body
}

/// Title-bar actions menu (v1 `GroupTitleActions`
/// menu): settings / stop / delete. Settings opens
/// the sheet, delete asks the confirm (both in
/// `crate::pals_ui`).
fn actions_menu(group: &Group, t: Tokens) -> El {
    let talking = group.talking || group.planning.is_some();
    let settings_id = group.id.clone();
    let delete_id = group.id.clone();
    let mut menu = col()
        .key("group-actions")
        .w(204.0)
        .padding(4.0)
        .radius(10.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.08))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
        .child(menu_row(
            "group-action-settings",
            "Group settings\u{2026}",
            t.text,
            t,
            move |s: &mut State, tx: &mut rune::Tx| {
                s.pals_ui.group_actions_open = false;
                // Menu row unmounts; focus returns to
                // the title-bar actions button.
                s.pals_ui
                    .open_group_settings_from(&settings_id, "group-actions-button");
                tx.focus("group-settings-name-input", false);
            },
        ));
    if talking {
        menu = menu.child(menu_row(
            "group-action-stop",
            "Stop discussion",
            t.text,
            t,
            |s: &mut State, _tx: &mut rune::Tx| s.pals_ui.stop_group(),
        ));
    }
    let menu = menu
        .child(el().h(1.0).fill(t.wash(0.08)).my(4.0))
        .child(menu_row(
            "group-action-delete",
            "Delete group\u{2026}",
            t.red,
            t,
            move |s: &mut State, tx: &mut rune::Tx| {
                s.pals_ui.group_actions_open = false;
                s.pals_ui
                    .ask_delete_group_from(&delete_id, Some("group-actions-button".to_owned()));
                tx.focus_when_shown("delete-group-cancel", false);
            },
        ));
    row()
        .key("group-actions-row")
        .w_full()
        .justify_end()
        .pr(16.0)
        .absolute(0.0, 8.0)
        .child(menu)
}

fn menu_row(
    key: &str,
    text: &str,
    ink: Color,
    t: Tokens,
    press: impl Fn(&mut State, &mut rune::Tx) + 'static,
) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(8.0)
        .radius(6.0)
        .hover(t.wash(0.05))
        .on_press(press)
        .child(label(text, 13.0, 400.0, ink))
}

/// v1 `GroupDetailPane` reply label.
fn reply_label(mode: &PalGroupReplyMode) -> &'static str {
    // v1 ternary: anything not 'mentioned' (incl. an
    // unknown newer-daemon mode) reads as all.
    match mode {
        PalGroupReplyMode::Mentioned => "Only @mentioned",
        _ => "Every Pal answers",
    }
}

/// v1 `GroupDetailPane` speaking label.
fn speaking_label(mode: &PalGroupSpeakingMode) -> &'static str {
    match mode {
        PalGroupSpeakingMode::Sequential => "One at a time",
        _ => "All at once, then in turns",
    }
}

/// One v1 `DetailCard` (settings card, radius 12).
fn detail_card(key: &str, body: El, t: Tokens) -> El {
    col()
        .key(key.to_owned())
        .radius(12.0)
        .fill(t.settings_card)
        .border(1.0, t.wash(if t.dark { 0.082 } else { 0.072 }))
        .shrink()
        .child(body)
}

/// One Rules row: secondary name, medium value.
fn rule_row(name: &str, value: &str, t: Tokens) -> El {
    row()
        .justify_between()
        .gap(8.0)
        .child(label(name, 12.0, 400.0, t.dim(0.68)))
        .child(label(value, 12.0, 500.0, t.text))
}

/// Open a group member's Pal (v1 `openPal`): select
/// it, drop the group selection, queue `pals.open`.
fn open_member(s: &mut State, id: &str) {
    s.pals_ui.selected_pal = Some(id.to_owned());
    s.pals_ui.selected_group = None;
    s.pals_ui.intent = Some(Intent::OpenPal(id.to_owned()));
}

/// v1 member-row `onKeyDown`: Enter or Space opens,
/// every other key falls through.
fn member_key_opens(key: &Key) -> bool {
    match key {
        Key::Enter => true,
        Key::Text(text) => text == " ",
        _ => false,
    }
}

/// The Group Details pane (v1 `GroupDetailPane`): the
/// dock content while a group chat is open, replacing
/// the coding dock. None when no group is open, so the
/// caller falls through to the Pal/thread dock.
pub fn detail_pane(s: &State, t: Tokens) -> Option<El> {
    let ui = &s.pals_ui;
    let group = ui.open_group_record()?;
    let active = group.members.iter().filter(|m| m.active).count();
    let settings_id = group.id.clone();

    let identity = detail_card(
        "group-detail-identity",
        col()
            .px(14.0)
            .py(14.0)
            .gap(12.0)
            .child(
                row()
                    .items_center()
                    .gap(12.0)
                    .child(group_avatars_sized(ui, group, 36.0, t))
                    .child(
                        col()
                            .gap(2.0)
                            .grow(1.0)
                            .shrink()
                            .child(
                                label(&group.name, 15.0, 600.0, t.text)
                                    .font(font(15.0, 600.0).lh(20.0))
                                    .truncate(),
                            )
                            .child(
                                label(
                                    &format!("{active} of {} active", group.members.len()),
                                    12.0,
                                    400.0,
                                    t.dim(0.68),
                                )
                                .font(font(12.0, 400.0).lh(16.0)),
                            ),
                    ),
            )
            .child(
                row()
                    .key("group-detail-settings")
                    .role("button")
                    .label("Edit group settings\u{2026}")
                    .focusable(true)
                    .h(30.0)
                    .items_center()
                    .justify_center()
                    .gap(6.0)
                    .radius(8.0)
                    .fill(t.text)
                    .hover(t.dim(0.85))
                    .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                        s.pals_ui
                            .open_group_settings_from(&settings_id, "group-detail-settings");
                        tx.focus("group-settings-name-input", false);
                    })
                    .child(icon(&GEAR, 13.0).color(t.content))
                    .child(label("Edit group settings\u{2026}", 13.0, 500.0, t.content)),
            ),
        t,
    );

    let mut member_rows = col().gap(2.0);
    for member in &group.members {
        let pal = ui.pals.iter().find(|pal| pal.id == member.pal_id);
        let organizer =
            group.organizer_pal_id.as_deref() == Some(member.pal_id.as_str()) && pal.is_some();
        let mut name_col = col().grow(1.0).shrink().child(
            label(
                pal.map_or("A Pal who left", |pal| pal.name.as_str()),
                12.5,
                500.0,
                t.text,
            )
            .font(font(12.5, 500.0).lh(16.0))
            .truncate(),
        );
        if organizer {
            name_col = name_col.child(
                label("Organizer", 11.0, 400.0, t.accent()).font(font(11.0, 400.0).lh(14.0)),
            );
        }
        let mut row_el = row()
            .key(format!("group-detail-member-{}", member.pal_id))
            .items_center()
            .gap(10.0)
            .px(8.0)
            .py(6.0)
            .radius(8.0)
            .child(match pal {
                Some(pal) => avatar(pal, 26.0, None, t),
                None => el().size(26.0, 26.0).shrink(),
            })
            .child(name_col)
            .child(
                label(
                    if member.active { "Active" } else { "Muted" },
                    11.0,
                    500.0,
                    if member.active {
                        Color::srgb(if t.dark { 0x0040_C977 } else { 0x0016_A34A })
                    } else {
                        t.dim(0.5)
                    },
                )
                .font(font(11.0, 500.0).lh(14.0)),
            );
        if let Some(pal) = pal {
            // v1 member row: role button, tabIndex 0,
            // Enter/Space opens the Pal like a press; a
            // member who left gets none of it (above).
            let id = pal.id.clone();
            let key_id = pal.id.clone();
            row_el = row_el
                .role("button")
                .label(pal.name.clone())
                .focusable(true)
                .hover(t.wash(0.037))
                .on_press(move |s: &mut State| open_member(s, &id))
                .on_key(
                    move |s: &mut State, ev: &rune::KeyEvent, _tx: &mut rune::Tx| {
                        if member_key_opens(&ev.key) {
                            open_member(s, &key_id);
                            return true;
                        }
                        false
                    },
                );
        }
        member_rows = member_rows.child(row_el);
    }
    let members = detail_card(
        "group-detail-members",
        col()
            .px(14.0)
            .py(12.0)
            .gap(8.0)
            .child(label("Members", 13.0, 600.0, t.text).font(font(13.0, 600.0).lh(18.0)))
            .child(member_rows),
        t,
    );

    let mut rules_body = col()
        .px(14.0)
        .py(12.0)
        .gap(10.0)
        .child(label("Rules", 13.0, 600.0, t.text).font(font(13.0, 600.0).lh(18.0)))
        .child(rule_row("Who answers", reply_label(&group.reply_mode), t))
        .child(rule_row(
            "First answers",
            speaking_label(&group.speaking_mode),
            t,
        ));
    let prompt = group.group_prompt.trim();
    if !prompt.is_empty() {
        rules_body = rules_body.child(
            col()
                .gap(4.0)
                .pt(6.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], t.wash(0.07))
                .child(label("Group instructions", 11.5, 500.0, t.dim(0.68)))
                .child(label(prompt, 12.0, 400.0, t.text).font(font(12.0, 400.0).lh(17.0))),
        );
    }
    let rules = detail_card("group-detail-rules", rules_body, t);

    Some(
        col()
            .key("group-detail-pane")
            .w(crate::dock::WIDTH)
            .min_h(0.0)
            .fill(t.content)
            .corners([0.0, 12.0, 12.0, 0.0])
            .border_sides([0.6, 0.6, 0.6, 0.0], t.dim(0.10))
            .clip_rounded(12.0)
            .child(
                row()
                    .items_center()
                    .justify_between()
                    .h(40.0)
                    .pl(16.0)
                    .pr(10.0)
                    .shrink()
                    .border_sides(
                        [0.0, 0.0, 1.0, 0.0],
                        t.wash(if t.dark { 0.09 } else { 0.08 }),
                    )
                    .child(
                        label("Group details", 13.0, 600.0, t.text)
                            .font(font(13.0, 600.0).lh(18.0)),
                    )
                    .child(
                        el().key("group-detail-close")
                            .role("button")
                            .label("Close Group details")
                            .size(28.0, 28.0)
                            .radius(7.0)
                            .center()
                            .hover(t.wash(0.037))
                            .shrink()
                            .on_press(|s: &mut State| {
                                s.dock.open = false;
                            })
                            .child(icon(&CLOSE, 15.0).color(t.dim(0.72))),
                    ),
            )
            .child(
                col()
                    .key("group-detail-body")
                    .px(16.0)
                    .py(16.0)
                    .gap(16.0)
                    .scroll(ScrollSpec::default())
                    .shrink()
                    .min_h(0.0)
                    .child(identity)
                    .child(members)
                    .child(rules),
            ),
    )
}

/// Floating cluster + chip (v1 `GroupFloatingHeader`):
/// 42px stacked avatars, name + count, status line
/// while planning/talking; press toggles the dock.
fn floating_header(s: &State, ui: &PalsUi, group: &Group, t: Tokens) -> El {
    let planner = group.planning.as_ref().map(|id| {
        ui.pals
            .iter()
            .find(|pal| &pal.id == id)
            .map_or_else(|| "The organizer".to_owned(), |pal| pal.name.clone())
    });
    let waiting = waiting_pal(s, group);
    let status = if let Some(planner) = &planner {
        Some(format!("{planner} is splitting the work\u{2026}"))
    } else if let Some((name, _)) = &waiting {
        Some(format!("{name} is waiting for you"))
    } else if group.talking {
        Some(writing_line(&speaking_names(ui, group)))
    } else {
        None
    };
    let count = group.members.len();
    let mut chip = col()
        .key("group-floating-chip")
        .items_center()
        .gap(1.0)
        .px(13.0)
        .pt(if status.is_some() { 5.0 } else { 4.0 })
        .pb(if status.is_some() { 6.0 } else { 4.0 })
        .radius(if status.is_some() { 14.0 } else { 999.0 })
        .border(1.0, t.wash(if t.dark { 0.11 } else { 0.09 }))
        .fill(if t.dark {
            Color::srgb(0x001C_1C1E).alpha(0.88)
        } else {
            Color::WHITE.alpha(0.9)
        })
        .shadow(
            6.0,
            18.0,
            Color::BLACK.alpha(if t.dark { 0.36 } else { 0.1 }),
        )
        .child(
            row()
                .items_center()
                .gap(6.0)
                .child(label(&group.name, 12.5, 600.0, t.text).truncate())
                .child(label(
                    &format!("{count} {}", if count == 1 { "Pal" } else { "Pals" }),
                    11.5,
                    400.0,
                    t.dim(0.55),
                ))
                .child(if status.is_some() {
                    el().size(6.0, 6.0).radius(3.0).fill(t.accent())
                } else {
                    el().size(0.0, 0.0)
                }),
        );
    if let Some(status) = &status {
        chip = chip.child(
            label(status, 11.0, 400.0, t.dim(0.72))
                .key("group-activity-status")
                .truncate(),
        );
    }
    row()
        .key("group-floating-header")
        .w_full()
        .justify_center()
        .absolute(0.0, 10.0)
        .child(
            col()
                .key("group-floating-cluster")
                .role("button")
                .label(match &status {
                    Some(status) => format!("{}, {status}. Open details", group.name),
                    None => format!("{} details", group.name),
                })
                .items_center()
                .gap(6.0)
                .on_press(|s: &mut State| s.dock.toggle())
                .child(group_avatars_sized(ui, group, 42.0, t))
                .child(chip),
        )
}

/// Empty group (v1 `GroupEmptyHero`): 56px cluster,
/// name, hello line, member chips opening each Pal.
fn empty_hero(ui: &PalsUi, group: &Group, t: Tokens) -> El {
    let mut chips = row().gap(8.0).justify_center();
    for member in &group.members {
        let Some(pal) = ui.pals.iter().find(|pal| pal.id == member.pal_id) else {
            continue;
        };
        let id = pal.id.clone();
        chips = chips.child(
            row()
                .key(format!("group-hero-member-{}", pal.id))
                .role("button")
                .label(pal.name.clone())
                .items_center()
                .gap(6.0)
                .pl(5.0)
                .pr(11.0)
                .py(4.0)
                .radius(999.0)
                .border(1.0, t.wash(if t.dark { 0.1 } else { 0.09 }))
                .fill(t.wash(if t.dark { 0.04 } else { 0.03 }))
                .hover(t.wash(if t.dark { 0.08 } else { 0.06 }))
                .on_press(move |s: &mut State| {
                    s.pals_ui.selected_pal = Some(id.clone());
                    s.pals_ui.selected_group = None;
                    s.pals_ui.intent = Some(Intent::OpenPal(id.clone()));
                })
                .child(avatar(pal, 22.0, None, t))
                .child(label(&pal.name, 12.5, 500.0, t.text)),
        );
    }
    col()
        .key("group-empty-hero")
        .grow(1.0)
        .min_h(0.0)
        .items_center()
        .justify_center()
        .gap(14.0)
        .px(28.0)
        .pt(120.0)
        .pb(120.0)
        .child(group_avatars_sized(ui, group, 56.0, t))
        .child(
            col()
                .items_center()
                .gap(6.0)
                .child(label(&group.name, 22.0, 600.0, t.text))
                .child(label(
                    "Say hello to the group, or type @ to mention a specific Pal.",
                    13.5,
                    400.0,
                    t.dim(0.72),
                )),
        )
        .child(chips)
}

/// Timeline (v1 `GroupTimeline`): scroll column,
/// 118 top / 132 bottom clearance for the floating
/// header + composer, older-page button, planning /
/// round status rows with Stop, Continue discussion.
fn timeline(s: &State, ui: &PalsUi, group: &Group, column_w: f32, t: Tokens) -> El {
    let mut column = col()
        .key("group-chat-column")
        .w(column_w)
        .gap(16.0)
        .pt(118.0)
        .pb(132.0);
    if ui.timeline_has_more {
        // v1 kit Button ghost sm, busy={timeline.loading}:
        // tabIndex 0 + Enter/Space at rest; busy keeps the
        // label, leads with a 12px spinner, drops out of
        // the tab order and never reacts (kit/Button.tsx).
        let busy = ui.timeline_loading;
        let mut older = row()
            .key("group-chat-older")
            .role("button")
            .label("Show earlier messages")
            .h(24.0)
            .items_center()
            .gap(4.0)
            .radius(8.0);
        if busy {
            older = older
                .pl(6.0)
                .pr(8.0)
                .child(crate::spinner(s, t, 12.0).key("group-chat-older-busy"));
        } else {
            older = older
                .px(8.0)
                .focusable(true)
                .hover(t.wash(0.06))
                .on_press(|s: &mut State| s.pals_ui.load_older_group())
                .on_key(|s: &mut State, ev: &rune::KeyEvent, _tx: &mut rune::Tx| {
                    if member_key_opens(&ev.key) {
                        s.pals_ui.load_older_group();
                        return true;
                    }
                    false
                });
        }
        column = column.child(
            row().justify_center().child(
                older.child(
                    label(
                        "Show earlier messages",
                        12.0,
                        500.0,
                        if busy {
                            t.dim(0.45)
                        } else if t.dark {
                            t.dim(0.70)
                        } else {
                            t.dim(0.68)
                        },
                    )
                    .font(font(12.0, 500.0).lh(16.0)),
                ),
            ),
        );
    }
    for message in &ui.timeline {
        column = column.child(message_row(ui, group, message, t));
    }
    let planner = group.planning.as_ref().map(|id| {
        ui.pals
            .iter()
            .find(|pal| &pal.id == id)
            .map_or_else(|| "The organizer".to_owned(), |pal| pal.name.clone())
    });
    if let Some(planner) = planner {
        column = column.child(status_row(
            "group-chat-planning",
            &format!("{planner} is deciding whether to split the work\u{2026}"),
            "group-chat-stop-planning",
            t,
        ));
    }
    if group.talking {
        let waiting = waiting_pal(s, group);
        let line = match &waiting {
            Some((name, _)) => format!("{name} is waiting for you"),
            None => {
                let keep = keep_talking_line(group);
                format!(
                    "{}{}",
                    keep.map_or_else(String::new, |k| format!("{k}. ")),
                    writing_line(&speaking_names(ui, group))
                )
            }
        };
        column = column.child(status_row_answer(
            "group-chat-round",
            &line,
            "group-chat-stop",
            waiting,
            t,
        ));
    }
    if can_continue(group, &ui.timeline) {
        column = column.child(
            row().justify_center().pt(4.0).child(
                row()
                    .key("group-chat-continue")
                    .role("button")
                    .label("Continue discussion")
                    .h(30.0)
                    .items_center()
                    .gap(6.0)
                    .px(12.0)
                    .radius(8.0)
                    .border(1.0, t.wash(0.1))
                    .fill(t.wash(if t.dark { 0.04 } else { 0.03 }))
                    .hover(t.wash(0.06))
                    .on_press(|s: &mut State| s.pals_ui.continue_group())
                    .child(label("Continue discussion", 12.5, 500.0, t.text))
                    .child(icon(&ARROW_R, 13.0).color(t.dim(0.7))),
            ),
        );
    }
    // items_start like the transcript: without it the
    // column stretches and the wheel goes nowhere.
    row()
        .key("group-chat-timeline")
        .grow(1.0)
        .min_h(0.0)
        .justify_center()
        .items_start()
        .px(24.0)
        .child(column)
        .scroll(ScrollSpec::stick_bottom())
}

fn status_row(key: &str, text: &str, stop_key: &str, t: Tokens) -> El {
    status_row_answer(key, text, stop_key, None, t)
}

fn status_row_answer(
    key: &str,
    text: &str,
    stop_key: &str,
    waiting: Option<(String, String)>,
    t: Tokens,
) -> El {
    let mut row_ = row()
        .key(key.to_owned())
        .items_center()
        .gap(10.0)
        .pt(4.0)
        .child(label(text, 13.0, 400.0, t.dim(0.8)).truncate())
        .child(el().grow(1.0));
    if let Some((name, thread_id)) = waiting {
        row_ = row_.child(
            row()
                .key("group-chat-answer")
                .role("button")
                .label(format!("Answer {name}"))
                .h(28.0)
                .items_center()
                .px(12.0)
                .radius(8.0)
                .fill(t.accent())
                .hover(t.accent())
                .on_press(move |s: &mut State| crate::open_thread_by_id(s, &thread_id))
                .child(label(&format!("Answer {name}"), 13.0, 600.0, t.on_accent())),
        );
    }
    row_.child(
        row()
            .key(stop_key.to_owned())
            .role("button")
            .label("Stop")
            .h(28.0)
            .items_center()
            .gap(5.0)
            .px(10.0)
            .radius(7.0)
            .border(1.0, t.wash(0.1))
            .hover(t.wash(0.05))
            .on_press(|s: &mut State| s.pals_ui.stop_group())
            .child(icon(&STOP, 11.0).color(t.text))
            .child(label("Stop", 12.5, 500.0, t.text)),
    )
}

fn message_row(ui: &PalsUi, group: &Group, message: &PalGroupMessage, t: Tokens) -> El {
    let key = format!("group-message-{}", message.seq);
    match message.kind {
        PalGroupMessageKind::RoundEnd | PalGroupMessageKind::PlanEnd => {
            let word = if message.kind == PalGroupMessageKind::PlanEnd {
                "Plan finished"
            } else {
                "Round ended"
            };
            return row()
                .key(key)
                .items_center()
                .gap(10.0)
                .py(4.0)
                .child(el().grow(1.0).h(1.0).fill(t.wash(0.08)))
                .child(label(word, 11.5, 500.0, t.dim(0.55)))
                .child(el().grow(1.0).h(1.0).fill(t.wash(0.08)));
        }
        PalGroupMessageKind::Plan => return plan_card(ui, group, message, t),
        _ => {}
    }
    if message.author == PalGroupAuthor::User {
        let mut col_el = col().key(key).items_end().gap(6.0);
        if !message.text.is_empty() {
            col_el = col_el.child(
                row()
                    .max_w(560.0)
                    .px(14.0)
                    .py(9.0)
                    .radius(16.0)
                    .fill(t.wash(if t.dark { 0.09 } else { 0.065 }))
                    .child(label(&message.text, 14.0, 400.0, t.text).wrap()),
            );
        }
        if !message.attachments.is_empty() {
            // v1 `MessageAttachments`: wrapping chips
            // with the size detail, under the bubble.
            let mut chips = row()
                .key(format!("group-message-{}-attachments", message.seq))
                .flex_wrap()
                .gap(6.0);
            for attachment in &message.attachments {
                chips = chips.child(attachment_chip(
                    &format!(
                        "group-message-{}-attachments-{}",
                        message.seq, attachment.asset_id
                    ),
                    &attachment.name,
                    Some(file_size(attachment.size)),
                    None,
                    t,
                ));
            }
            col_el = col_el.child(chips);
        }
        return col_el;
    }
    let pal = match &message.author {
        PalGroupAuthor::Pal { pal_id } => ui.pals.iter().find(|pal| &pal.id == pal_id),
        _ => None,
    };
    let name = pal.map_or_else(|| "A Pal who left".to_owned(), |pal| pal.name.clone());
    if message.kind == PalGroupMessageKind::Notice {
        let mut row_el = row().key(key).items_center().gap(8.0).pl(4.0);
        if let Some(pal) = pal {
            row_el = row_el.child(avatar(pal, 18.0, None, t));
        }
        return row_el.child(
            label(
                &format!(
                    "{name}: {}",
                    notice_line(message.notice.as_ref(), &message.text)
                ),
                12.0,
                400.0,
                t.dim(0.65),
            )
            .wrap()
            .shrink(),
        );
    }
    let mut head = row()
        .items_center()
        .gap(7.0)
        .pl(2.0)
        .child(label(&name, 12.5, 600.0, t.text));
    if message.plan_id.is_some() {
        head = head.child(
            row()
                .px(6.0)
                .py(1.0)
                .radius(999.0)
                .fill(t.accent().alpha(if t.dark { 0.16 } else { 0.1 }))
                .child(label("Plan step", 10.5, 500.0, t.accent_fg())),
        );
    }
    let mut bubble = col()
        .gap(6.0)
        .px(14.0)
        .pt(9.0)
        .pb(10.0)
        .radius(16.0)
        .border(1.0, t.wash(if t.dark { 0.08 } else { 0.07 }))
        .fill(t.wash(if t.dark { 0.04 } else { 0.03 }))
        .child(label(&message.text, 14.0, 400.0, t.text).wrap());
    for file in &message.files {
        bubble = bubble.child(
            row()
                .items_center()
                .gap(6.0)
                .child(icon(&CLIP, 12.0).color(t.dim(0.6)))
                .child(label(file, 12.0, 400.0, t.dim(0.8)).truncate()),
        );
    }
    let avatar_el = match pal {
        Some(pal) => {
            let id = pal.id.clone();
            el().key(format!("group-message-{}-avatar", message.seq))
                .role("button")
                .label(format!("{name} settings"))
                .mt(2.0)
                .shrink()
                .on_press(move |s: &mut State| {
                    s.pals_ui.intent = Some(Intent::OpenSettings(id.clone()));
                })
                .child(avatar(pal, 32.0, None, t))
        }
        None => el().size(32.0, 32.0).shrink(),
    };
    row()
        .key(key)
        .items_start()
        .gap(11.0)
        .max_w(640.0)
        .child(avatar_el)
        .child(col().gap(4.0).min_w(0.0).shrink().child(head).child(bubble))
}

/// Plan card (v1 `PlanCard`): status line, steps,
/// allowed actions. Step remove/reassign editing is
/// owed; the steps paint read-only.
fn plan_card(ui: &PalsUi, group: &Group, message: &PalGroupMessage, t: Tokens) -> El {
    let name_of = |id: &str| {
        ui.pals
            .iter()
            .find(|pal| pal.id == id)
            .map_or_else(|| "A Pal who left".to_owned(), |pal| pal.name.clone())
    };
    let live = group
        .plan
        .as_ref()
        .filter(|plan| Some(&plan.id) == message.plan_id.as_ref());
    let organizer = match &message.author {
        PalGroupAuthor::Pal { pal_id } => ui.pals.iter().find(|pal| &pal.id == pal_id),
        _ => None,
    };
    let subtitle = match live {
        Some(plan) => plan_status_line(plan, &name_of),
        None => format!(
            "Proposed by {}",
            organizer.map_or_else(|| "a Pal who left".to_owned(), |pal| pal.name.clone())
        ),
    };
    let mut card = col()
        .key(format!("group-plan-{}", message.seq))
        .gap(10.0)
        .padding(12.0)
        .radius(12.0)
        .border(1.0, t.wash(0.08))
        .fill(t.wash(0.025))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(match organizer {
                    Some(pal) => avatar(pal, 20.0, None, t),
                    None => el().size(20.0, 20.0),
                })
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .child(label("Plan", 13.0, 600.0, t.text))
                        .child(label(&subtitle, 12.0, 400.0, t.dim(0.7)).wrap()),
                ),
        );
    match live {
        Some(plan) => {
            let proposed = plan.status == PalGroupPlanStatus::Proposed;
            // v1 `LiveSteps` options: active members
            // loaded as Pals.
            let options = ui.plan_step_options(group);
            let mut steps = col().key("group-plan-steps").gap(6.0);
            for (index, step) in plan.steps.iter().enumerate() {
                let pal = ui.pals.iter().find(|pal| pal.id == step.pal_id);
                let current = plan.current_step.is_some_and(|at| at as usize == index) && !proposed;
                let editable = proposed
                    || (step.status == PalGroupPlanStepStatus::Pending
                        && plan.status != PalGroupPlanStatus::Done
                        && plan.status != PalGroupPlanStatus::Cancelled);
                let who = if editable && options.len() > 1 {
                    // Who-select (v1 Select sm); press
                    // cycles, kit Select precedent here.
                    row()
                        .key(format!("group-plan-step-{index}-pal"))
                        .role("button")
                        .label(format!("Who does step {}", index + 1))
                        .h(24.0)
                        .items_center()
                        .gap(4.0)
                        .px(8.0)
                        .radius(6.0)
                        .fill(t.wash(0.04))
                        .border(1.0, t.wash(0.1))
                        .hover(t.wash(0.07))
                        .on_press(move |s: &mut State| {
                            s.pals_ui.cycle_plan_step(index);
                        })
                        .child(label(&name_of(&step.pal_id), 13.0, 600.0, t.text))
                        .child(icon(&CHEVRON, 12.0).color(t.dim(0.6)))
                } else {
                    row().child(label(&name_of(&step.pal_id), 13.0, 600.0, t.text))
                };
                let mut row_el = row()
                    .key(format!("group-plan-step-{index}"))
                    .items_center()
                    .gap(8.0)
                    .min_h(28.0)
                    .child(label(&format!("{}.", index + 1), 12.0, 400.0, t.dim(0.6)).w(16.0))
                    .child(match pal {
                        Some(pal) => avatar(pal, 18.0, None, t),
                        None => el().size(18.0, 18.0),
                    })
                    .child(who)
                    .child(
                        label(&step.task, 13.0, 400.0, t.text)
                            .truncate()
                            .grow(1.0)
                            .shrink(),
                    );
                if step.pending_notes > 0 {
                    row_el = row_el.child(label(
                        &format!("{} new", step.pending_notes),
                        11.0,
                        400.0,
                        t.dim(0.6),
                    ));
                }
                if !proposed {
                    row_el = row_el.child(label(
                        step_status_label(&step.status),
                        11.0,
                        if current { 600.0 } else { 400.0 },
                        if current { t.text } else { t.dim(0.6) },
                    ));
                }
                if proposed && plan.steps.len() > 1 {
                    row_el = row_el.child(
                        row()
                            .key(format!("group-plan-step-{index}-remove"))
                            .role("button")
                            .label(format!("Remove step {}", index + 1))
                            .size(24.0, 24.0)
                            .items_center()
                            .justify_center()
                            .radius(6.0)
                            .hover(t.wash(0.07))
                            .on_press(move |s: &mut State| {
                                s.pals_ui
                                    .plan_edit_step(index, PalGroupPlanStepEdit::Remove);
                            })
                            .child(icon(&CLOSE, 12.0).color(t.dim(0.65))),
                    );
                }
                steps = steps.child(row_el);
            }
            card = card.child(steps);
            let actions = plan_actions(plan);
            if !actions.is_empty() {
                let mut buttons = row().gap(8.0);
                for (index, action) in actions.into_iter().enumerate() {
                    let primary = index == 0 && action != PalGroupPlanAction::Stop;
                    let word = plan_action_label(&action);
                    buttons = buttons.child(
                        row()
                            .key(format!("group-plan-{}", action.as_str()))
                            .role("button")
                            .label(word)
                            .h(28.0)
                            .items_center()
                            .px(12.0)
                            .radius(7.0)
                            .fill(if primary { t.text } else { t.wash(0.04) })
                            .border(1.0, t.wash(0.1))
                            .hover(t.wash(0.07))
                            .on_press(move |s: &mut State| {
                                s.pals_ui.plan_act(action.clone());
                            })
                            .child(label(
                                word,
                                12.5,
                                500.0,
                                if primary { t.composer } else { t.text },
                            )),
                    );
                }
                card = card.child(buttons);
            }
        }
        None => {
            card = card.child(label(&message.text, 13.0, 400.0, t.dim(0.8)).wrap());
        }
    }
    card
}

/// Floating composer (v1 `GroupComposer`): mention
/// picker above, attached-file chips, attach, text,
/// Split work while it can split, Stop while talking
/// with nothing to send, else Send. Error / over-
/// limit / too-many / Attaching\u{2026} line under.
fn composer(ui: &PalsUi, group: &Group, column_w: f32, t: Tokens) -> El {
    let text = &ui.group_draft.text;
    let candidates = ui.mention_candidates(group);
    let query = mention_query(text);
    let matches = query.map(|(_, q)| mention_matches(&candidates, q));
    let show_picker = matches
        .as_ref()
        .is_some_and(|(everyone, members)| *everyone || !members.is_empty());
    let over = text.trim().chars().count() > PAL_GROUP_MESSAGE_MAX_CHARS;
    let too_many = attachment_problem(ui.group_attachments.len());
    let can_send = (!text.trim().is_empty() || !ui.group_attachments.is_empty())
        && !over
        && too_many.is_none()
        && !ui.group_uploading
        && !ui.group_send_busy;
    let can_split = !text.trim().is_empty()
        && !over
        && too_many.is_none()
        && !ui.group_uploading
        && !ui.group_send_busy
        && group.members.len() > 1
        && group
            .plan
            .as_ref()
            .is_none_or(|plan| plan.status == PalGroupPlanStatus::Proposed);
    let talking = group.talking || group.planning.is_some();

    let mut stack = col().key("group-composer-stack").w(column_w).gap(6.0);
    if show_picker && let Some((everyone, members)) = matches {
        let mut picker = col()
            .key("group-mention-picker")
            .role("listbox")
            .label("Mention a Pal")
            .gap(2.0)
            .py(5.0)
            .radius(12.0)
            .border(1.0, t.wash(0.09))
            .fill(t.popover)
            .shadow(
                6.0,
                20.0,
                Color::BLACK.alpha(if t.dark { 0.36 } else { 0.08 }),
            );
        if everyone {
            picker = picker.child(mention_option(
                "group-mention-everyone",
                "Everyone",
                Some("Every Pal answers"),
                None,
                t,
                |s: &mut State| s.pals_ui.pick_mention(None),
            ));
        }
        for candidate in members {
            let pal = ui.pals.iter().find(|pal| pal.id == candidate.0);
            let pick = candidate.clone();
            picker = picker.child(mention_option(
                &format!("group-mention-{}", candidate.0),
                &candidate.1,
                None,
                pal.map(|pal| avatar(pal, 20.0, None, t)),
                t,
                move |s: &mut State| s.pals_ui.pick_mention(Some(pick.clone())),
            ));
        }
        stack = stack.child(picker);
    }
    if !ui.group_attachments.is_empty() {
        // v1 `ComposerAttachments`: wrapping chips,
        // each removable by asset id.
        let mut chips = row().key("group-composer-attachments").flex_wrap().gap(6.0);
        for attachment in &ui.group_attachments {
            chips = chips.child(attachment_chip(
                &format!("group-composer-attachment-{}", attachment.asset_id),
                &attachment.name,
                Some(file_size(attachment.size)),
                Some(attachment.asset_id.clone()),
                t,
            ));
        }
        stack = stack.child(chips);
    }

    let editor = auto_grow(
        text_input(&ui.group_draft, font(14.0, 400.0).lh(21.0))
            .key("group-composer")
            .label(format!("Message {}", group.name))
            .color(t.text)
            .placeholder(
                format!("Message {}\u{2026} Type @ to mention a Pal", group.name),
                t.dim(0.36),
            )
            .caret(
                t.text,
                if t.dark {
                    t.accent().alpha(0.28)
                } else {
                    Color::srgb(0x003B_82F6).alpha(0.28)
                },
            )
            .on_edit(|s: &mut State| &mut s.pals_ui.group_draft)
            .on_submit(|s: &mut State, _| s.pals_ui.send_group(SendKind::Message)),
        1,
        8,
    )
    .grow(1.0)
    .shrink();

    let mut card = row()
        .key("group-composer-card")
        .items_end()
        .gap(6.0)
        .px(8.0)
        .py(7.0)
        .radius(14.0)
        .border(1.0, t.wash(0.08))
        .fill(t.composer)
        .shadow(
            6.0,
            20.0,
            Color::BLACK.alpha(if t.dark { 0.36 } else { 0.08 }),
        )
        .child(
            el().key("group-composer-attach")
                .role("button")
                .label("Attach files")
                .size(32.0, 32.0)
                .radius(16.0)
                .center()
                .shrink()
                .hover(t.wash(0.05))
                .opacity(if ui.group_uploading || ui.group_send_busy {
                    0.5
                } else {
                    1.0
                })
                .on_press(|s: &mut State| {
                    s.pals_ui.intent = Some(Intent::AttachGroupFiles);
                })
                .child(icon(&CLIP, 16.0).color(t.dim(0.7))),
        )
        .child(col().grow(1.0).min_w(0.0).px(4.0).py(5.0).child(editor));
    if can_split {
        card = card.child(
            row()
                .key("group-composer-split")
                .role("button")
                .label("Split work")
                .h(28.0)
                .items_center()
                .px(10.0)
                .radius(7.0)
                .shrink()
                .hover(t.wash(0.05))
                .on_press(|s: &mut State| s.pals_ui.send_group(SendKind::SplitWork))
                .child(label("Split work", 12.5, 500.0, t.text)),
        );
    }
    if talking && !can_send {
        card = card.child(
            el().key("group-composer-stop")
                .role("button")
                .label("Stop discussion")
                .size(32.0, 32.0)
                .radius(16.0)
                .center()
                .shrink()
                .fill(t.wash(if t.dark { 0.14 } else { 0.1 }))
                .hover(t.wash(0.16))
                .on_press(|s: &mut State| s.pals_ui.stop_group())
                .child(icon(&STOP, 13.0).color(t.text)),
        );
    } else {
        card = card.child(
            el().key("group-composer-send")
                .role("button")
                .label("Send message")
                .size(32.0, 32.0)
                .radius(16.0)
                .center()
                .shrink()
                .fill(if can_send { t.text } else { t.wash(0.06) })
                .opacity(if can_send { 1.0 } else { 0.5 })
                .on_press(|s: &mut State| s.pals_ui.send_group(SendKind::Message))
                .child(icon(&ARROW_UP, 15.0).color(if can_send {
                    t.composer
                } else {
                    t.dim(0.55)
                })),
        );
    }
    stack = stack.child(card);
    if let Some(error) = &ui.group_error {
        stack = stack.child(
            row()
                .pl(10.0)
                .child(label(error, 12.0, 400.0, t.red).truncate()),
        );
    } else if over {
        stack = stack.child(row().pl(10.0).child(label(
            &format!(
                "{} / {PAL_GROUP_MESSAGE_MAX_CHARS}",
                text.trim().chars().count()
            ),
            12.0,
            400.0,
            t.red,
        )));
    } else if let Some(problem) = &too_many {
        stack = stack.child(row().pl(10.0).child(label(problem, 12.0, 400.0, t.red)));
    } else if ui.group_uploading {
        stack = stack.child(row().pl(10.0).child(label(
            "Attaching\u{2026}",
            12.0,
            400.0,
            t.dim(0.7),
        )));
    }
    stack
}

/// One file chip (v1 `Attachments.tsx` `Chip`): 26
/// high, paperclip, name, size detail, and on the
/// composer's chips a remove button.
fn attachment_chip(
    key: &str,
    name: &str,
    detail: Option<String>,
    remove_asset: Option<String>,
    t: Tokens,
) -> El {
    let mut chip = row()
        .key(key.to_owned())
        .h(26.0)
        .items_center()
        .gap(6.0)
        .pl(8.0)
        .pr(if remove_asset.is_some() { 2.0 } else { 10.0 })
        .radius(8.0)
        .fill(t.wash(0.06))
        .max_w(260.0)
        .child(icon(&CLIP, 13.0).color(t.dim(0.7)))
        .child(label(name, 12.0, 400.0, t.text).shrink().truncate());
    if let Some(detail) = detail {
        chip = chip.child(label(&detail, 11.0, 400.0, t.dim(0.6)).shrink());
    }
    if let Some(asset_id) = remove_asset {
        chip = chip.child(
            el().key(format!("{key}-remove"))
                .role("button")
                .label(format!("Remove {name}"))
                .size(22.0, 22.0)
                .radius(6.0)
                .center()
                .shrink()
                .hover(t.wash(0.07))
                .on_press(move |s: &mut State| {
                    s.pals_ui.remove_group_attachment(&asset_id);
                })
                .child(icon(&CLOSE, 11.0).color(t.dim(0.6))),
        );
    }
    chip
}

fn mention_option(
    key: &str,
    name: &str,
    detail: Option<&str>,
    avatar_el: Option<El>,
    t: Tokens,
    press: impl Fn(&mut State) + 'static,
) -> El {
    let mut row_el = row()
        .key(key.to_owned())
        .role("option")
        .label(name.to_owned())
        .h(30.0)
        .items_center()
        .gap(8.0)
        .pl(8.0)
        .pr(10.0)
        .mx(5.0)
        .radius(8.0)
        .hover(t.wash(0.07))
        .on_press(press)
        .child(match avatar_el {
            Some(el) => el,
            None => el()
                .size(20.0, 20.0)
                .radius(10.0)
                .fill(t.wash(0.08))
                .center()
                .child(icon(&USERS, 11.0).color(t.dim(0.7))),
        })
        .child(label(name, 13.0, 500.0, t.text).grow(1.0));
    if let Some(detail) = detail {
        row_el = row_el.child(label(detail, 12.0, 400.0, t.dim(0.65)));
    }
    row_el
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidates() -> Vec<(String, String)> {
        vec![
            ("riri".into(), "Riri".into()),
            ("rhea".into(), "Rhea".into()),
            ("milo".into(), "Milo".into()),
        ]
    }

    #[test]
    fn detail_pane_labels_match_v1() {
        assert_eq!(reply_label(&PalGroupReplyMode::All), "Every Pal answers");
        assert_eq!(
            reply_label(&PalGroupReplyMode::Mentioned),
            "Only @mentioned"
        );
        assert_eq!(
            speaking_label(&PalGroupSpeakingMode::Auto),
            "All at once, then in turns"
        );
        assert_eq!(
            speaking_label(&PalGroupSpeakingMode::Sequential),
            "One at a time"
        );
        // Unknown newer-daemon modes take v1's default arm.
        assert_eq!(
            reply_label(&PalGroupReplyMode::Unknown("x".into())),
            "Every Pal answers"
        );
        assert_eq!(
            speaking_label(&PalGroupSpeakingMode::Unknown("x".into())),
            "All at once, then in turns"
        );
    }

    #[test]
    fn detail_member_row_opens_on_enter_and_space() {
        // v1 GroupDetailPane member row onKeyDown.
        assert!(member_key_opens(&Key::Enter));
        assert!(member_key_opens(&Key::Text(" ".into())));
        assert!(!member_key_opens(&Key::Escape));
        assert!(!member_key_opens(&Key::Tab));
        assert!(!member_key_opens(&Key::Text("r".into())));
        // The key path lands the same state as a press.
        let mut s = State::default();
        s.pals_ui.selected_group = Some("group".into());
        open_member(&mut s, "rhea");
        assert_eq!(s.pals_ui.selected_pal.as_deref(), Some("rhea"));
        assert_eq!(s.pals_ui.selected_group, None);
        assert_eq!(s.pals_ui.intent, Some(Intent::OpenPal("rhea".into())));
    }

    #[test]
    fn older_trigger_busy_never_requeues() {
        // v1 kit Button busy={timeline.loading}: the
        // trigger is disabled while a page is in flight,
        // so a second Enter/Space/press queues nothing.
        assert!(member_key_opens(&Key::Enter));
        assert!(member_key_opens(&Key::Text(" ".into())));
        let mut ui = PalsUi::seeded_group_chat();
        ui.timeline_has_more = true;
        ui.outbox.clear();
        ui.load_older_group();
        assert!(ui.timeline_loading);
        assert_eq!(ui.outbox.len(), 1);
        assert_eq!(
            ui.outbox[0].params(),
            serde_json::json!({ "group_id": "group-release", "before_seq": 1 })
        );
        ui.load_older_group();
        assert_eq!(ui.outbox.len(), 1);
    }

    #[test]
    fn mention_query_rules() {
        assert_eq!(mention_query("hi @ri"), Some((3, "ri")));
        assert_eq!(mention_query("hi @"), Some((3, "")));
        assert_eq!(mention_query("mail a@b"), None);
        assert_eq!(mention_query("@Riri  go"), None);
        assert_eq!(mention_query("@Riri\ngo"), None);
        assert_eq!(mention_query("@Riri go"), Some((0, "Riri go")));
        assert_eq!(mention_query("plain"), None);
    }

    #[test]
    fn mention_matches_order_and_everyone() {
        let all = candidates();
        let (everyone, members) = mention_matches(&all, "r");
        assert!(!everyone);
        assert_eq!(
            members.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(),
            ["riri", "rhea"]
        );
        let (everyone, members) = mention_matches(&all, "ev");
        assert!(everyone);
        assert!(members.is_empty());
        let (_, members) = mention_matches(&all, "il");
        assert_eq!(members[0].0, "milo");
        // One candidate: no everyone row.
        let one = vec![("riri".into(), "Riri".into())];
        assert!(!mention_matches(&one, "").0);
    }

    #[test]
    fn kept_mentions_and_everyone() {
        let picked = candidates();
        assert_eq!(
            kept_mentions("@Milo then @riri, @Milo again", &picked),
            ["milo", "riri"]
        );
        assert!(kept_mentions("no picks here", &picked).is_empty());
        assert!(keeps_everyone("hey @everyone go"));
        assert!(keeps_everyone("@Everyone"));
        assert!(!keeps_everyone("a@everyone"));
        assert!(!keeps_everyone("@everyone2"));
    }

    #[test]
    fn attachment_helpers_match_v1() {
        // v1 `palGroupConversations.test.ts` values.
        assert_eq!(attachment_problem(20), None);
        assert_eq!(
            attachment_problem(21).as_deref(),
            Some("Attach up to 20 files to one message")
        );
        assert_eq!(file_size(820), "820 B");
        assert_eq!(file_size(14 * 1024), "14 KB");
        assert_eq!(file_size(3_355_443), "3.2 MB");
        let chip = |id: &str| PalGroupAttachment {
            asset_id: id.into(),
            name: format!("{id}.txt"),
            media_type: "text/plain".into(),
            size: 1,
        };
        let mut held = vec![chip("a")];
        add_attachments(&mut held, vec![chip("b"), chip("a")]);
        assert_eq!(
            held.iter().map(|a| a.asset_id.as_str()).collect::<Vec<_>>(),
            ["a", "b"]
        );
    }

    #[test]
    fn notice_lines() {
        assert_eq!(
            notice_line(Some(&PalGroupNotice::MemberUnavailable), ""),
            "Can't answer right now. It is inactive or paused."
        );
        assert_eq!(
            notice_line(Some(&PalGroupNotice::MemberFailed), " boom "),
            "Couldn't answer and sat out the rest of the round: boom"
        );
        assert_eq!(
            notice_line(Some(&PalGroupNotice::PlanFailed), ""),
            "Couldn't make a plan."
        );
        assert_eq!(notice_line(None, " hi "), "hi");
    }
}
