//! Bell attention state beyond the rank itself: personal
//! mention reminders (v1 `mentionReminders.ts` +
//! `nav/mentions.ts` at 7d6028d) and the below-the-fold
//! pill rule (v1 `threadAttention.ts`
//! `belowFoldAttention`). Dismissals live on
//! `projects::Ui` beside the bell filter; the rank rule
//! itself stays in `main.rs` (`attention_rank`).

use std::collections::HashMap;

use serde_json::Value;

use crate::{Thread, attention_rank, settings::On};

/// Most reminders one group thread may hold; older ones
/// coalesce away (v1 `MENTION_REMINDERS_PER_GROUP`).
const PER_GROUP: usize = 5;
/// Most reminders kept across every group thread (v1
/// `MENTION_REMINDERS_TOTAL`).
const TOTAL: usize = 50;

/// One unsettled `@you` in a group thread (v1
/// `MentionReminder`): independent of the thread's
/// unread mark; only jumping to the message or
/// dismissing settles it, exactly once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MentionReminder {
    /// `{group_id}:{message_id}`.
    pub id: String,
    /// The group thread the mention landed in.
    pub group_id: String,
    /// The mentioning message (the jump target).
    pub message_id: String,
    /// The turn holding that message (v1 `turn_id`,
    /// for the jump's row lookup).
    pub turn_id: String,
    /// Event sequence of the mentioning message.
    pub seq: i64,
    /// `assistant` reply or inbound `user` row (v1
    /// `role`); validated on prefs read.
    pub role: String,
    /// The mentioning line, collapsed and bounded.
    pub preview: String,
    /// When the mention landed (RFC 3339).
    pub at: String,
}

/// The mentioning line of `text`, or null when it never
/// mentions the reader (v1 `mentionPreview`): mentions
/// inside fenced or inline code are examples, and an
/// address like `mail@you.example` is not one either.
pub fn mention_preview(text: &str) -> Option<String> {
    // Strip fenced blocks first, then inline code spans,
    // each replaced by a space like the v1 regexes.
    let mut prose = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("```") {
        prose.push_str(&rest[..start]);
        prose.push(' ');
        let after = &rest[start + 3..];
        rest = match after.find("```") {
            Some(end) => &after[end + 3..],
            None => "",
        };
    }
    prose.push_str(rest);
    let mut plain = String::with_capacity(prose.len());
    let mut rest = prose.as_str();
    while let Some(start) = rest.find('`') {
        plain.push_str(&rest[..start]);
        plain.push(' ');
        let after = &rest[start + 1..];
        rest = match after.find('`') {
            Some(end) => &after[end + 1..],
            None => after,
        };
    }
    plain.push_str(rest);
    for line in plain.lines() {
        if !mentions_you(line) {
            continue;
        }
        let collapsed: String = line
            .chars()
            .filter(|c| !matches!(c, '#' | '>' | '*' | '_' | '[' | ']'))
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if collapsed.is_empty() {
            continue;
        }
        let chars: Vec<char> = collapsed.chars().collect();
        return Some(if chars.len() > 140 {
            format!("{}\u{2026}", chars[..139].iter().collect::<String>())
        } else {
            collapsed
        });
    }
    None
}

/// v1 `/(?:^|[^\w@])@you(?![\w-])/i` over one line.
fn mentions_you(line: &str) -> bool {
    let lower = line.to_lowercase();
    let bytes = lower.as_bytes();
    let mut from = 0;
    while let Some(at) = lower[from..].find("@you") {
        let at = from + at;
        let before_ok = at == 0 || {
            let c = lower[..at].chars().next_back().unwrap_or(' ');
            !(c.is_alphanumeric() || c == '_' || c == '@')
        };
        let after = bytes.get(at + 4).map(|b| *b as char);
        let after_ok = after.is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '-'));
        if before_ok && after_ok {
            return true;
        }
        from = at + 1;
    }
    false
}

/// The reminder one daemon event creates, or null (v1
/// `mentionReminderFromEvent`): only group threads
/// (member snapshot present) raise reminders, and only
/// for words aimed at the reader — an assistant reply,
/// or a `turn_started` carrying another thread's message
/// / a delegated result. The reader's own typed text
/// never reminds them.
pub fn reminder_from_event(event: &Value, group_members: On) -> Option<MentionReminder> {
    if group_members == On::No {
        return None;
    }
    let group_id = event.get("thread_id")?.as_str()?.to_owned();
    let turn_id = event.get("turn_id")?.as_str()?;
    if turn_id.is_empty() {
        return None;
    }
    let message_id = event.get("message_id")?.as_str()?.to_owned();
    let seq = event.get("seq")?.as_i64()?;
    let at = event.get("at")?.as_str()?.to_owned();
    let (role, preview) = match event.get("kind")?.as_str()? {
        "assistant_message_completed" => {
            ("assistant", mention_preview(event.get("text")?.as_str()?)?)
        }
        "turn_started" => {
            let parts = event.get("message")?.get("parts")?.as_array()?;
            let mut found = None;
            for part in parts {
                let text = match part.get("type").and_then(Value::as_str) {
                    Some("thread_message") => {
                        part.get("body").and_then(Value::as_str).map(str::to_owned)
                    }
                    Some("agent_results") => {
                        part.get("items").and_then(Value::as_array).map(|items| {
                            items
                                .iter()
                                .map(|item| {
                                    // v1 `result ?? error`: a
                                    // present-but-empty result
                                    // stays empty, only a
                                    // missing/null one falls
                                    // to the error.
                                    match item.get("result") {
                                        Some(Value::String(text)) => text.as_str(),
                                        _ => item
                                            .get("error")
                                            .and_then(Value::as_str)
                                            .unwrap_or_default(),
                                    }
                                })
                                .collect::<Vec<_>>()
                                .join("\n")
                        })
                    }
                    _ => None,
                };
                if let Some(text) = text
                    && let Some(preview) = mention_preview(&text)
                {
                    found = Some(preview);
                    break;
                }
            }
            ("user", found?)
        }
        _ => return None,
    };
    Some(MentionReminder {
        id: format!("{group_id}:{message_id}"),
        group_id,
        message_id,
        turn_id: turn_id.to_owned(),
        seq,
        role: role.to_owned(),
        preview,
        at,
    })
}

/// Add a reminder, coalescing a repeat of the same
/// message and capping each group (oldest first out)
/// and the whole list (v1 `addMentionReminder`).
pub fn add_reminder(reminders: &mut Vec<MentionReminder>, reminder: MentionReminder) {
    if reminders
        .iter()
        .any(|r| r.id == reminder.id && r.preview == reminder.preview && r.seq == reminder.seq)
    {
        return;
    }
    reminders.retain(|r| r.id != reminder.id);
    let group_id = reminder.group_id.clone();
    reminders.push(reminder);
    let in_group = reminders.iter().filter(|r| r.group_id == group_id).count();
    if in_group > PER_GROUP {
        let mut drop = in_group - PER_GROUP;
        reminders.retain(|r| {
            if r.group_id == group_id && drop > 0 {
                drop -= 1;
                false
            } else {
                true
            }
        });
    }
    if reminders.len() > TOTAL {
        reminders.drain(..reminders.len() - TOTAL);
    }
}

/// Note one deadline wake (v1 `noteSnoozeWake`'s
/// guard): true only the first time this thread's
/// `snooze_woke_at` marker is seen, however many list
/// reads or restarts carry it; a later snooze's new
/// marker notes again. The caller reminds (unread +
/// toast) on true, unless the thread is selected.
pub fn note_snooze_wake(
    seen: &mut std::collections::BTreeMap<String, String>,
    thread_id: &str,
    woke_at: &str,
) -> bool {
    if thread_id.is_empty()
        || woke_at.is_empty()
        || seen.get(thread_id).is_some_and(|kept| kept == woke_at)
    {
        return false;
    }
    seen.insert(thread_id.to_owned(), woke_at.to_owned());
    true
}

/// Settle one reminder (viewed or dismissed); an absent
/// id is a no-op (v1 `settleMentionReminder`).
pub fn settle_reminder(reminders: &mut Vec<MentionReminder>, id: &str) {
    reminders.retain(|r| r.id != id);
}

/// Dismiss every reminder of one group thread; other
/// groups keep theirs (v1 `dismissGroupMentions`).
pub fn dismiss_group(reminders: &mut Vec<MentionReminder>, group_id: &str) {
    reminders.retain(|r| r.group_id != group_id);
}

/// The reminder list order: newest mention first (v1
/// `orderedMentionReminders`).
pub fn ordered(reminders: &[MentionReminder]) -> Vec<MentionReminder> {
    let mut ordered = reminders.to_vec();
    ordered.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| b.seq.cmp(&a.seq)));
    ordered
}

/// One reminder as persisted in nav prefs (v1
/// `MentionReminder` record, field for field).
pub fn reminder_json(reminder: &MentionReminder) -> Value {
    serde_json::json!({
        "id": reminder.id,
        "group_id": reminder.group_id,
        "message_id": reminder.message_id,
        "turn_id": reminder.turn_id,
        "seq": reminder.seq,
        "role": reminder.role,
        "preview": reminder.preview,
        "at": reminder.at,
    })
}

/// Validate a persisted reminder list (v1
/// `parseMentionReminders`): anything malformed
/// drops, never fatal; the newest `TOTAL` survive.
pub fn parse_reminders(value: &Value) -> Vec<MentionReminder> {
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    let mut out: Vec<MentionReminder> = items
        .iter()
        .filter_map(|item| {
            let text = |key: &str| item.get(key)?.as_str().map(str::to_owned);
            let role = text("role")?;
            if role != "assistant" && role != "user" {
                return None;
            }
            Some(MentionReminder {
                id: text("id")?,
                group_id: text("group_id")?,
                message_id: text("message_id")?,
                turn_id: text("turn_id")?,
                seq: item.get("seq")?.as_i64()?,
                role,
                preview: text("preview")?,
                at: text("at")?,
            })
        })
        .collect();
    if out.len() > TOTAL {
        out.drain(..out.len() - TOTAL);
    }
    out
}

/// What the below-the-fold pill names (v1
/// `BelowFoldAttention`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BelowFold {
    /// Waiting (blocked) threads take precedence over
    /// unread ones.
    pub waiting: bool,
    /// Distinct threads below the fold in the named kind.
    pub count: usize,
    /// The first such thread in list order; the pill
    /// scrolls to it.
    pub thread_id: String,
    /// That thread's title, for naming it in the pill.
    pub title: String,
}

/// The pill for attention below the sidebar's fold (v1
/// `belowFoldAttention`): only rows below the last
/// visible one count, and a row with no visible anchor
/// names nothing, so the pill cannot stick. One mark
/// per thread: a thread both waiting and unread counts
/// once, as waiting.
pub fn below_fold(
    rows: &[(Option<&Thread>, bool)],
    dismissals: &HashMap<String, i64>,
    pending: &HashMap<String, crate::projects::Pending>,
    now: i64,
) -> Option<BelowFold> {
    let fold = rows.iter().rposition(|(_, visible)| *visible)?;
    let mut waiting: Vec<&Thread> = Vec::new();
    let mut unread: Vec<&Thread> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for (thread, _) in &rows[fold + 1..] {
        let Some(th) = thread else { continue };
        if seen.contains(&th.id.as_str()) {
            continue;
        }
        seen.push(th.id.as_str());
        if attention_rank(
            th,
            now,
            dismissals.get(&th.id).copied(),
            pending.get(&th.id).is_some_and(|wait| wait.child.is_some()),
        ) == Some(0)
        {
            waiting.push(th);
        } else if !th.archived && th.parent_thread_id.is_none() && !th.subagent && th.unread {
            // v1 reads `isUnread` here, not the done rank:
            // a failed or snoozed unread row still counts
            // as unread below the fold.
            unread.push(th);
        }
    }
    let (is_waiting, named) = if waiting.is_empty() {
        (false, unread)
    } else {
        (true, waiting)
    };
    let first = named.first()?;
    Some(BelowFold {
        waiting: is_waiting,
        count: named.len(),
        thread_id: first.id.clone(),
        title: first.title.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn reminder(group: &str, n: usize) -> MentionReminder {
        MentionReminder {
            id: format!("{group}:m{n}"),
            group_id: group.to_owned(),
            message_id: format!("m{n}"),
            turn_id: format!("t{n}"),
            seq: n as i64,
            role: "assistant".to_owned(),
            preview: format!("@you {n}"),
            at: format!("2026-12-27T00:00:{n:02}Z"),
        }
    }

    #[test]
    fn preview_skips_code_and_addresses() {
        assert_eq!(
            mention_preview("hey @you look"),
            Some("hey @you look".into())
        );
        assert_eq!(mention_preview("mail@you.example"), None);
        assert_eq!(mention_preview("`@you` example"), None);
        assert_eq!(mention_preview("```\n@you\n```\nplain"), None);
        assert_eq!(mention_preview("@yourself"), None);
        assert_eq!(
            mention_preview("**@you**  check   this"),
            Some("@you check this".into())
        );
    }

    #[test]
    fn event_reminders_need_group_and_reader_words() {
        let event = json!({
            "kind": "assistant_message_completed", "thread_id": "g1",
            "turn_id": "t1", "message_id": "m1", "seq": 7,
            "at": "2026-12-27T00:00:00Z", "text": "@you done",
        });
        assert!(reminder_from_event(&event, On::No).is_none());
        let made = reminder_from_event(&event, On::Yes).expect("group mention");
        assert_eq!(made.id, "g1:m1");
        let own = json!({
            "kind": "turn_started", "thread_id": "g1", "turn_id": "t1",
            "message_id": "m2", "seq": 8, "at": "2026-12-27T00:00:01Z",
            "message": {"parts": [{"type": "text", "text": "@you mine"}]},
        });
        assert!(reminder_from_event(&own, On::Yes).is_none());
        let inbound = json!({
            "kind": "turn_started", "thread_id": "g1", "turn_id": "t1",
            "message_id": "m3", "seq": 9, "at": "2026-12-27T00:00:02Z",
            "message": {"parts": [{"type": "thread_message", "body": "@you ping"}]},
        });
        assert!(reminder_from_event(&inbound, On::Yes).is_some());
    }

    #[test]
    fn reminders_cap_coalesce_and_settle() {
        let mut list = Vec::new();
        for n in 0..7 {
            add_reminder(&mut list, reminder("g1", n));
        }
        assert_eq!(list.len(), PER_GROUP);
        assert_eq!(list[0].message_id, "m2", "oldest coalesce away");
        add_reminder(&mut list, reminder("g1", 6));
        assert_eq!(list.len(), PER_GROUP, "repeat coalesces");
        add_reminder(&mut list, reminder("g2", 1));
        dismiss_group(&mut list, "g1");
        assert_eq!(list.len(), 1);
        settle_reminder(&mut list, "g2:m1");
        settle_reminder(&mut list, "g2:m1");
        assert!(list.is_empty());
        let ordered = ordered(&[reminder("g1", 1), reminder("g1", 3), reminder("g1", 2)]);
        assert_eq!(ordered[0].message_id, "m3", "newest first");
    }

    #[test]
    fn snooze_wake_notes_once_per_marker() {
        let mut seen = std::collections::BTreeMap::new();
        assert!(note_snooze_wake(&mut seen, "t1", "2027-01-01T09:00:00Z"));
        assert!(!note_snooze_wake(&mut seen, "t1", "2027-01-01T09:00:00Z"));
        // A later snooze's marker reminds again; blanks never do.
        assert!(note_snooze_wake(&mut seen, "t1", "2027-01-02T09:00:00Z"));
        assert!(!note_snooze_wake(&mut seen, "", "2027-01-02T09:00:00Z"));
        assert!(!note_snooze_wake(&mut seen, "t2", ""));
    }

    #[test]
    fn persisted_reminders_validate_like_v1() {
        // v1 `parseMentionReminders`: round-trip keeps
        // turn/role; malformed entries drop; a
        // non-array reads empty; newest TOTAL survive.
        let kept = reminder("g1", 1);
        let doc = json!([reminder_json(&kept), {"id": "x"}, "junk",
            {"id": "g:m", "group_id": "g", "message_id": "m",
             "turn_id": "t", "seq": 2, "role": "system",
             "preview": "@you", "at": "2026-12-27T00:00:00Z"}]);
        assert_eq!(parse_reminders(&doc), [kept]);
        assert!(parse_reminders(&json!({"id": "x"})).is_empty());
        let many: Vec<Value> = (0..TOTAL + 3)
            .map(|n| reminder_json(&reminder("g1", n)))
            .collect();
        let capped = parse_reminders(&Value::Array(many));
        assert_eq!(capped.len(), TOTAL);
        assert_eq!(capped[0].message_id, "m3", "oldest drop first");
    }
}
