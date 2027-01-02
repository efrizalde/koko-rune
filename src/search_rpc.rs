//! Search daemon RPC: request/response shapes for the
//! palette's chat-history message search (#2325) and
//! find-in-thread, recorded from v1 `efrizalde/koko`
//! `fa16153`
//! (`packages/koko-client/src/types.ts`
//! `ThreadsSearchParams`/`ThreadSearchHit` and
//! `ThreadsFindParams`/`ThreadFindHit`,
//! `apps/gpuix/src/nav/Palette.tsx` + `nav/paletteTabs.ts`,
//! `apps/gpuix/src/find/{FindBar,store,keys}.ts`).
//! The daemon client (`crate::daemon`) runs these on its
//! `task::serve` thread; `crate::rest` renders the rows.
//! Seeded parity scenes never touch this module.
//!
//! Recorded v1 calls (docs/search-r5.md has the record):
//! palette history `threads.search{all_projects:true,
//! query|null, include_archived, archived_only, limit:40}`
//! per status (#2325 `threadHistorySearch.ts`): a query
//! searches active and archived separately so neither
//! starves the other, browsing reads archived only;
//! local title matches paint instantly while message
//! hits stream in. Debounced 180ms with a query,
//! immediate browsing without one; find
//! `threads.find{thread_id, query, limit:500, from_at?,
//! to_at?, offset?}` over the whole persisted history,
//! debounced 120ms, date days inclusive.

use serde_json::{Value, json};

/// Archived threads one palette open browses/searches
/// (v1 `PALETTE_ARCHIVED_LIMIT`).
pub const PALETTE_ARCHIVED_LIMIT: u64 = 40;
/// Find hits per page (v1 `FIND_LIMIT`).
pub const FIND_LIMIT: u64 = 500;
/// Palette archived-search debounce with a query, seconds
/// (v1 `setTimeout(..., q ? 180 : 0)`).
pub const PALETTE_DEBOUNCE: f64 = 0.18;
/// Find typing debounce, seconds (v1 `FIND_DEBOUNCE_MS`).
pub const FIND_DEBOUNCE: f64 = 0.12;
/// Find result rows drawn at once (v1 `RENDER_PAGE`).
pub const FIND_RENDER_PAGE: usize = 50;

/// The find session fields the bar's count reads (v1
/// `findCount`'s `Pick<FindSession, …>` in
/// `find/store.ts`): the criteria as edited, whether the
/// held hits are for them, and the held page itself —
/// which survives an edit until the next search settles.
pub struct FindCount<'a> {
    /// The fields search for anything (v1
    /// `hasFindCriteria`).
    pub criteria: bool,
    /// Failure headline while status is `failed`; a
    /// failed further page never sets it (v1 keeps the
    /// shown results and their count).
    pub failure: Option<&'a str>,
    /// The held hits are for the current criteria (v1
    /// `searchedKey === findKey(query, from, to)`).
    pub searched_current: bool,
    /// A fresh search is in flight (v1 status
    /// `searching`; paging is not).
    pub searching: bool,
    /// Hits the session holds, stale criteria included.
    pub hits: usize,
    /// Rank of the first held hit among every match.
    pub hits_offset: u64,
    /// More matches exist beyond the held page.
    pub truncated: bool,
    /// Every match; `None` when the daemon did not count.
    pub total: Option<u64>,
    /// The hit the bar points at, within the held page;
    /// `None` is v1 `index: -1` (no active match, as on
    /// the first page a failed jump leaves — the count
    /// still reads from the first hit, v1
    /// `Math.max(0, index)`).
    pub index: Option<usize>,
}

/// The bar's count (v1 `findCount`): "3 of 41" against
/// the whole-history total, "Searching…" only while the
/// daemon actually looks. Editing the criteria keeps the
/// old count until the new search settles — the debounce
/// is not a search, and with no hits held it paints
/// nothing, never "Searching…". A failure headline
/// likewise survives an edit until the retry settles.
pub fn find_count(count: &FindCount<'_>) -> String {
    if !count.criteria {
        return String::new();
    }
    if let Some(failure) = count.failure {
        return failure.to_owned();
    }
    if !count.searched_current && count.hits == 0 {
        return if count.searching {
            "Searching\u{2026}".to_owned()
        } else {
            String::new()
        };
    }
    if count.hits == 0 {
        return if count.searching {
            "Searching\u{2026}".to_owned()
        } else {
            "No results".to_owned()
        };
    }
    let held = count.hits_offset + u64::try_from(count.hits).unwrap_or(u64::MAX);
    let of = count.total.map_or_else(
        || format!("{held}{}", if count.truncated { "+" } else { "" }),
        |total| total.to_string(),
    );
    format!(
        "{} of {of}",
        count.hits_offset + u64::try_from(count.index.unwrap_or(0)).unwrap_or(u64::MAX) + 1
    )
}

/// The fields the bar's "Showing" line reads (v1
/// `FindBar.tsx`): the edited criteria, whether the
/// held hits are for them, and whether that search
/// settled done.
pub struct FindShowing {
    /// The fields search for anything (v1
    /// `hasFindCriteria`).
    pub criteria: bool,
    /// The held hits are for the current criteria.
    pub searched_current: bool,
    /// That search settled done (v1 status `done`;
    /// searching and failed paint no line).
    pub done: bool,
    /// Result rows drawn under the render cap.
    pub shown: usize,
    /// Hits the session holds for the criteria.
    pub hits: usize,
    /// More matches exist beyond the held page.
    pub truncated: bool,
    /// Every match; `None` when the daemon did not count.
    pub total: Option<u64>,
}

/// The date row's "Showing {shown} of {…}" line, or
/// `None` when v1 paints none: only a settled search
/// for the criteria as edited earns it, so an empty
/// result still reads "Showing 0 of 0" while a
/// re-search, a failure, or stale hits paint nothing.
pub fn find_showing(showing: &FindShowing) -> Option<String> {
    if !showing.criteria || !showing.searched_current || !showing.done {
        return None;
    }
    let of = showing.total.map_or_else(
        || {
            format!(
                "{}{}",
                showing.hits,
                if showing.truncated { "+" } else { "" }
            )
        },
        |total| total.to_string(),
    );
    Some(format!("Showing {} of {of}", showing.shown))
}

/// Which thread status one history call searches (v1
/// `statuses: term ? [false, true] : [true]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryStatus {
    /// Non-archived threads.
    Active,
    /// Archived threads only.
    Archived,
}

impl HistoryStatus {
    /// Wire `include_archived` / `archived_only` value.
    pub fn archived(self) -> bool {
        self == Self::Archived
    }
}

/// One search fetch/write the rest surfaces queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchFetch {
    /// Palette history threads for `query` (trimmed;
    /// empty browses archived most-recent-first), one
    /// status per call (v1 `statuses: term ? [false,
    /// true] : [true]`).
    History {
        /// Trimmed palette query.
        query: String,
        /// Status this call searches.
        status: HistoryStatus,
    },
    /// Find in one thread's whole history. `from`/`to` are
    /// committed inclusive days (`YYYY-MM-DD`) or empty.
    Find {
        /// Thread whose history is searched.
        thread_id: String,
        /// Plain substring query (may be empty date-only).
        query: String,
        /// Inclusive first day or empty.
        from: String,
        /// Inclusive last day or empty.
        to: String,
        /// Matches to skip (paging; 0 = first page).
        offset: u64,
    },
}

impl SearchFetch {
    /// Same surface: a newer fetch supersedes a queued one
    /// of the same kind (daemon pending coalescing).
    pub fn same_kind(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::History { status: a, .. }, Self::History { status: b, .. }) => a == b,
            (Self::Find { .. }, Self::Find { .. }) => true,
            _ => false,
        }
    }

    /// Wire method + params, exactly as v1 sends them.
    /// `None` only for a find whose committed days do not
    /// form a range (v1 fails it as "Check the dates"
    /// before any call).
    pub fn call(&self) -> Option<(&'static str, Value)> {
        match self {
            Self::History { query, status } => Some((
                "threads.search",
                json!({
                    "all_projects": true,
                    "query": if query.is_empty() { Value::Null } else { json!(query) },
                    "include_archived": status.archived(),
                    "archived_only": status.archived(),
                    "limit": PALETTE_ARCHIVED_LIMIT,
                }),
            )),
            Self::Find {
                thread_id,
                query,
                from,
                to,
                offset,
            } => {
                let (from_at, to_at) = find_range(from, to)?;
                let mut params = json!({
                    "thread_id": thread_id,
                    "query": query,
                    "limit": FIND_LIMIT,
                });
                if let Some(from_at) = from_at {
                    params["from_at"] = json!(from_at);
                }
                if let Some(to_at) = to_at {
                    params["to_at"] = json!(to_at);
                }
                if *offset > 0 {
                    params["offset"] = json!(offset);
                }
                Some(("threads.find", params))
            }
        }
    }
}

/// One history palette row (`ThreadSearchHit` subset):
/// the thread plus the matched message identity and
/// excerpt when a message matched (absent for
/// title/browse hits).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRow {
    /// Thread id (open key; viewing never un-archives).
    pub id: String,
    /// Owning project id.
    pub project_id: String,
    /// Thread title (may be empty; row paints Untitled).
    pub title: String,
    /// Last activity, ISO; merge order + relative meta.
    pub updated_at: String,
    /// Provider kind (`thread.provider.kind`); an
    /// unlisted active hit paints its `ProviderMark`
    /// (v1 `threadItems` over `activePaletteThreads`).
    pub provider_kind: String,
    /// `thread.status == "running"`; such a hit paints
    /// the `WorkingGlyph` instead (v1).
    pub running: bool,
    /// Event seq of the matched message, when one matched.
    pub matched_seq: Option<i64>,
    /// Message id of the matched message, when one matched.
    pub matched_item_id: Option<String>,
    /// Excerpt around the match (`snippet`), painted as
    /// the row's second line; only a message hit carries
    /// one (v1 `matched_seq != null ? snippet : undefined`).
    pub snippet: Option<String>,
}

/// One find hit (`ThreadFindHit` subset), transcript order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindHit {
    /// Transcript row seq.
    pub seq: i64,
    /// Message/item the match sits in (`item_id`), when
    /// the daemon reports it; same-part grouping and
    /// search-hit resolution key on it (v1), with `seq`
    /// the fallback for an older daemon.
    pub item_id: Option<String>,
    /// Part the match sits in (`message`/`reasoning`/
    /// `tool_input`/`tool_output`).
    pub part: String,
    /// Match with context around it, one line.
    pub snippet: String,
    /// Who wrote the row (`user`/`assistant`/`tool`),
    /// when the daemon reports it.
    pub role: Option<String>,
    /// When the row was written, ISO, when reported.
    pub at: Option<String>,
}

impl FindHit {
    /// Row role label (v1 `roleLabel` in `FindBar.tsx`).
    pub fn role_label(&self) -> &'static str {
        match self.role.as_deref() {
            Some("user") => "You",
            Some("tool") => "Tool",
            _ if self.part == "reasoning" => "Assistant \u{b7} reasoning",
            _ if self.part == "tool_input" => "Tool input",
            _ if self.part == "tool_output" => "Tool result",
            _ => "Assistant",
        }
    }

    /// Row date label (v1 `whenLabel`: short month, day,
    /// year, the hit's local day — v1 `toLocaleDateString`
    /// over the instant, so a hit near UTC midnight paints
    /// the day the reader's clock showed). The OS zone
    /// comes from Rune's `LocalTime` (DST included); an
    /// unparseable stamp paints empty, as v1's NaN guard.
    pub fn when_label(&self) -> String {
        self.at.as_deref().map_or_else(String::new, day_label)
    }
}

/// One `threads.find` page plus the honest total.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FindPage {
    /// Hits in transcript order.
    pub hits: Vec<FindHit>,
    /// More matches exist beyond this page.
    pub truncated: bool,
    /// Every match in the searched history; `None` when
    /// the daemon did not count.
    pub total: Option<u64>,
}

/// What a settled search fetch carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchData {
    /// History palette rows for one status, merged +
    /// bounded.
    History(Vec<HistoryRow>),
    /// One find page.
    Find(FindPage),
}

fn str_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// `threads.search` result → history rows for one
/// status, v1 `mergeArchivedPaletteThreads` /
/// `paletteMessageHits` filtering over one machine:
/// that status only, no subagent/inbound rows,
/// deduplicated by thread id, most recently active
/// first, bounded to [`PALETTE_ARCHIVED_LIMIT`].
pub fn parse_thread_history(result: &Value, status: HistoryStatus) -> Vec<HistoryRow> {
    let Some(hits) = result.get("threads").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut rows: Vec<HistoryRow> = Vec::new();
    for hit in hits {
        let thread = hit.get("thread").unwrap_or(&Value::Null);
        let id = str_field(thread, "id");
        if id.is_empty()
            || (str_field(thread, "status") == "archived") != status.archived()
            || thread.get("subagent").is_some_and(|v| !v.is_null())
            || thread.get("inbound").is_some_and(|v| !v.is_null())
            || rows.iter().any(|row| row.id == id)
        {
            continue;
        }
        rows.push(HistoryRow {
            id: id.to_owned(),
            project_id: str_field(thread, "project_id").to_owned(),
            title: str_field(thread, "title").to_owned(),
            updated_at: str_field(thread, "updated_at").to_owned(),
            provider_kind: thread
                .get("provider")
                .map_or("", |provider| str_field(provider, "kind"))
                .to_owned(),
            running: str_field(thread, "status") == "running",
            matched_seq: hit.get("matched_seq").and_then(Value::as_i64),
            matched_item_id: hit
                .get("matched_item_id")
                .and_then(Value::as_str)
                .map(str::to_owned),
            snippet: hit
                .get("matched_seq")
                .and_then(Value::as_i64)
                .and_then(|_| hit.get("snippet").and_then(Value::as_str))
                .filter(|snippet| !snippet.is_empty())
                .map(str::to_owned),
        });
    }
    rows.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    rows.truncate(usize::try_from(PALETTE_ARCHIVED_LIMIT).unwrap_or(usize::MAX));
    rows
}

/// `threads.find` result → one page. Hits without a
/// snippet still count (the daemon counted them); blank
/// role/at spellings read as unreported.
pub fn parse_find(result: &Value) -> FindPage {
    let hits = result
        .get("hits")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| FindHit {
                    seq: row.get("seq").and_then(Value::as_i64).unwrap_or(0),
                    item_id: row
                        .get("item_id")
                        .and_then(Value::as_str)
                        .filter(|id| !id.is_empty())
                        .map(str::to_owned),
                    part: str_field(row, "part").to_owned(),
                    snippet: str_field(row, "snippet").to_owned(),
                    role: row
                        .get("role")
                        .and_then(Value::as_str)
                        .filter(|role| !role.is_empty())
                        .map(str::to_owned),
                    at: row
                        .get("at")
                        .and_then(Value::as_str)
                        .filter(|at| !at.is_empty())
                        .map(str::to_owned),
                })
                .collect()
        })
        .unwrap_or_default();
    FindPage {
        hits,
        truncated: result
            .get("truncated")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        total: result.get("total").and_then(Value::as_u64),
    }
}

/// A real `YYYY-MM-DD` day (v1 `findDay`): exact shape
/// and a day that exists (leap years included).
pub fn find_day(day: &str) -> Option<(i64, u32, u32)> {
    let bytes = day.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let digits = |range: std::ops::Range<usize>| -> Option<i64> {
        let text = day.get(range)?;
        text.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| text.parse().ok())
            .flatten()
    };
    let year = digits(0..4)?;
    let month = u32::try_from(digits(5..7)?).ok()?;
    let date = u32::try_from(digits(8..10)?).ok()?;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    (1..=days).contains(&date).then_some((year, month, date))
}

/// The daemon range for the bar's inclusive days (v1
/// `findRange`): from the first day's local midnight to
/// the day after the last, exclusive, each spelled as the
/// UTC instant v1's `Date.toISOString()` sends. `None`
/// when a committed day is not real or the range runs
/// backwards. The days are local (v1 `findDay` builds a
/// local `Date`), so a Tokyo reader's Dec 9 starts
/// Dec 8 15:00Z, not at UTC midnight. The OS zone (DST
/// included) comes from Rune's `LocalTime`.
pub fn find_range(from: &str, to: &str) -> Option<(Option<String>, Option<String>)> {
    find_range_at(from, to, |secs| {
        rune::LocalTime::at(secs.saturating_mul(1000)).offset
    })
}

/// [`find_range`] with the zone offset (seconds east of
/// UTC at an epoch second) supplied, so tests pin a zone
/// instead of reading the host's.
fn find_range_at(
    from: &str,
    to: &str,
    offset_at: impl Fn(i64) -> i32,
) -> Option<(Option<String>, Option<String>)> {
    let start = if from.is_empty() {
        None
    } else {
        Some(find_day(from)?)
    };
    let end = if to.is_empty() {
        None
    } else {
        Some(find_day(to)?)
    };
    if let (Some(start), Some(end)) = (start, end)
        && start > end
    {
        return None;
    }
    let midnight = |day: (i64, u32, u32)| iso_instant(local_midnight(day, &offset_at));
    Some((start.map(midnight), end.map(|day| midnight(next_day(day)))))
}

/// Days since the epoch for a civil day (Howard
/// Hinnant's `days_from_civil`).
fn days_from_civil((year, month, date): (i64, u32, u32)) -> i64 {
    let (year, month, date) = (year, i64::from(month), i64::from(date));
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + date - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The epoch second of a local day's midnight under
/// `offset_at` (v1 `new Date(y, m, d)`): the instant
/// whose wall clock reads the day at 00:00. The offset
/// depends on the instant, so iterate from UTC midnight;
/// when a DST jump skips midnight itself (spring forward
/// at 00:00) no instant reads 00:00 and the first instant
/// of the day (01:00 wall) wins, as JS `Date` resolves
/// it. A repeated midnight (fall back) is the one real
/// 00:00 the iteration lands on.
fn local_midnight(day: (i64, u32, u32), offset_at: &impl Fn(i64) -> i32) -> i64 {
    let wall = days_from_civil(day) * 86_400;
    let mut candidates = [wall; 3];
    let mut at = wall;
    for slot in &mut candidates {
        at = wall - i64::from(offset_at(at));
        *slot = at;
    }
    // First candidate whose wall clock reaches the day;
    // in a skipped-midnight gap that is the 01:00 instant,
    // never the 23:00 of the day before.
    candidates
        .into_iter()
        .filter(|&at| at + i64::from(offset_at(at)) >= wall)
        .min()
        .unwrap_or(wall)
}

/// An epoch second spelled as v1's `toISOString()`:
/// `YYYY-MM-DDTHH:MM:SS.000Z`.
fn iso_instant(secs: i64) -> String {
    let at = rune::LocalTime::at_offset(secs.saturating_mul(1000), 0);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.000Z",
        at.year, at.month, at.day, at.hour, at.minute, at.second
    )
}

/// The calendar day after `day`.
fn next_day((year, month, date): (i64, u32, u32)) -> (i64, u32, u32) {
    // Reuse find_day's month lengths via a probe date.
    let probe = format!("{year:04}-{month:02}-{:02}", date + 1);
    if find_day(&probe).is_some() {
        (year, month, date + 1)
    } else if month == 12 {
        (year + 1, 1, 1)
    } else {
        (year, month + 1, 1)
    }
}

/// `Dec 9, 2026` for an ISO instant on the reader's
/// clock (v1 `whenLabel`); empty when the spelling is
/// not a real instant.
fn day_label(at: &str) -> String {
    let Some(secs) = iso_secs(at) else {
        return String::new();
    };
    let local = rune::LocalTime::at(secs.saturating_mul(1000));
    month_day_label(local.year, local.month, local.day)
}

/// [`day_label`] at a fixed offset east of UTC, for
/// tests that pin a zone.
#[cfg(test)]
fn day_label_at(at: &str, offset: i32) -> String {
    let Some(secs) = iso_secs(at) else {
        return String::new();
    };
    let local = rune::LocalTime::at_offset(secs.saturating_mul(1000), offset);
    month_day_label(local.year, local.month, local.day)
}

fn month_day_label(year: i32, month: u32, day: u32) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let Some(name) = MONTHS.get(usize::try_from(month).unwrap_or(0).saturating_sub(1)) else {
        return String::new();
    };
    format!("{name} {day}, {year}")
}

/// Epoch seconds for a daemon ISO instant
/// (`YYYY-MM-DDTHH:MM:SS(.fff)?(Z|±HH:MM)`); `None` on
/// anything else, never a guessed date. A bare day is
/// not an instant here (v1 `new Date` would read it as
/// UTC midnight; the daemon always sends the time).
fn iso_secs(at: &str) -> Option<i64> {
    let bytes = at.as_bytes();
    if bytes.len() < 20 || bytes[10] != b'T' || bytes[13] != b':' || bytes[16] != b':' {
        return None;
    }
    let day = find_day(at.get(..10)?)?;
    let num = |from: usize| -> Option<i64> {
        let text = at.get(from..from + 2)?;
        text.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| text.parse().ok())
            .flatten()
    };
    let (hour, minute, second) = (num(11)?, num(14)?, num(17)?);
    if hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    // Zone: `Z`, or `±HH:MM`, after optional fractional
    // seconds (which cannot move the local day label
    // unless the second itself is the last of the day;
    // the fraction only adds, so floor is exact).
    let tail = at.get(19..)?;
    let tail = match tail.strip_prefix('.') {
        Some(rest) => {
            let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
            if digits == 0 {
                return None;
            }
            rest.get(digits..)?
        }
        None => tail,
    };
    let offset = if tail == "Z" {
        0
    } else {
        let (sign, zone) = match tail.as_bytes().first() {
            Some(b'+') => (1, tail.get(1..)?),
            Some(b'-') => (-1, tail.get(1..)?),
            _ => return None,
        };
        let (zh, zm) = zone.split_once(':')?;
        if zh.len() != 2 || zm.len() != 2 {
            return None;
        }
        let zh: i64 = zh.parse().ok()?;
        let zm: i64 = zm.parse().ok()?;
        if zh > 23 || zm > 59 {
            return None;
        }
        sign * (zh * 3600 + zm * 60)
    };
    Some(days_from_civil(day) * 86_400 + hour * 3600 + minute * 60 + second - offset)
}

/// Find pages probed at most resolving one search jump
/// (v1 `MAX_JUMP_PROBES` in `find/store.ts`).
pub const MAX_JUMP_PROBES: usize = 24;
/// Older-history pages loaded at most for one jump (v1
/// `MAX_FIND_PAGES` in `find/jump.ts`).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "older-history paging is daemon/main work (parallel lane); core landed first, docs/search-r5.md"
    )
)]
pub const MAX_FIND_PAGES: usize = 400;
/// Space a jump leaves below the find bar (v1
/// `FIND_BAR_CLEARANCE` in `find/FindBar.tsx`).
pub const FIND_BAR_CLEARANCE: f32 = 56.0;

/// The match the bar points at (v1 `FindTarget` in
/// `find/model.ts`): a block's part and which of that
/// part's matches it is, keyed by `item_id` when the
/// daemon reports it (`seq` fallback, older daemon).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindTarget {
    /// Transcript row seq holding the match.
    pub seq: i64,
    /// Item holding the match, when reported.
    pub item_id: Option<String>,
    /// Part the match sits in.
    pub part: String,
    /// The nth match of the query in that part's text.
    pub occurrence: usize,
    /// Bumped on every jump, so jumping to the same match
    /// again still scrolls to it (v1 `generation`).
    pub generation: u64,
}

/// What hit `index` points at (v1 `targetOf`): hits of
/// one part arrive in offset order, so its matches before
/// it give its occurrence.
pub fn target_of(hits: &[FindHit], index: usize, generation: u64) -> Option<FindTarget> {
    let hit = hits.get(index)?;
    // Same item+part, not just same row: one seq can hold
    // several items (tool calls), and counting another
    // item's matches would point at the wrong occurrence.
    let same = |prior: &FindHit| {
        prior.part == hit.part
            && match (&prior.item_id, &hit.item_id) {
                (Some(prior_id), Some(id)) => prior_id == id,
                _ => prior.seq == hit.seq,
            }
    };
    let occurrence = hits[..index]
        .iter()
        .rev()
        .take_while(|prior| same(prior))
        .count();
    Some(FindTarget {
        seq: hit.seq,
        item_id: hit.item_id.clone(),
        part: hit.part.clone(),
        occurrence,
        generation,
    })
}

/// Find stepping direction (v1 `stepFind` backwards flag).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindStep {
    /// Next hit (Enter / ⌘G / next button).
    Next,
    /// Previous hit (⇧Enter / ⇧⌘G / previous button).
    Prev,
}

/// The next (or previous) hit, wrapping (v1 `stepIndex`).
/// `index` `None` is before the first hit.
pub fn step_index(index: Option<usize>, count: usize, step: FindStep) -> Option<usize> {
    if count == 0 {
        return None;
    }
    Some(match (index, step) {
        (None, FindStep::Prev) => count - 1,
        (None, FindStep::Next) => 0,
        (Some(at), FindStep::Prev) => (at + count - 1) % count,
        (Some(at), FindStep::Next) => (at + 1) % count,
    })
}

/// The first hit at or after the reading position (a row
/// `seq`), so the first jump goes forward from where the
/// reader is (v1 `firstIndexFrom`); no position reads as
/// the tail, landing on the last hit.
pub fn first_index_from(hits: &[FindHit], seq: Option<i64>) -> Option<usize> {
    let last = hits.len().checked_sub(1)?;
    let Some(seq) = seq else {
        return Some(last);
    };
    Some(hits.iter().position(|hit| hit.seq >= seq).unwrap_or(last))
}

/// One decomposed piece of the original text (v1
/// `Decomposed`): the piece, the original char's byte
/// range, and whether it is a combining mark.
struct Decomposed {
    ch: char,
    start: usize,
    end: usize,
    mark: bool,
}

/// v1 `decompose`: per original char, lowercase then NFD,
/// then canonical ordering of each combining-mark run
/// (stable, by combining class). A mark is a char with a
/// non-zero combining class, plus U+0345 itself (v1's
/// `isMark` ordering trick).
fn decompose(text: &str) -> Vec<Decomposed> {
    let mut out = Vec::new();
    for (at, ch) in text.char_indices() {
        let folded: String = ch.to_lowercase().collect();
        for part in rune_unicode::to_nfd(&folded).chars() {
            out.push(Decomposed {
                ch: part,
                start: at,
                end: at + ch.len_utf8(),
                mark: part == '\u{345}' || rune_unicode::canonical_combining_class(part) != 0,
            });
        }
    }
    let mut run = 0;
    while run < out.len() {
        if !out[run].mark {
            run += 1;
            continue;
        }
        let mut end = run + 1;
        while end < out.len() && out[end].mark {
            end += 1;
        }
        out[run..end].sort_by_key(|part| rune_unicode::canonical_combining_class(part.ch));
        run = end;
    }
    out
}

/// Non-overlapping match ranges of `query` in `text`, in
/// order, as UTF-8 byte ranges, case-insensitive (v1
/// `findRanges(text, query, false)`, find/model.ts at
/// 6b5042c). A query holding a newline never matches.
/// The daemon's matcher mirrored: both sides decompose
/// (NFD after per-char lowercasing) so composed and
/// decomposed spellings cross-match, a match must start
/// and end where a character ends (a starter plus its
/// combining marks; a Hangul syllable's jamo are one
/// character), and each range widens to whole grapheme
/// clusters (v1 `expandRangesToGraphemes`).
pub fn find_ranges(text: &str, query: &str) -> Vec<(usize, usize)> {
    if query.is_empty() || query.contains(['\n', '\r']) {
        return Vec::new();
    }
    let needle: String = decompose(query).iter().map(|part| part.ch).collect();
    let parts = decompose(text);
    let haystack: String = parts.iter().map(|part| part.ch).collect();
    if needle.is_empty() || haystack.is_empty() {
        return Vec::new();
    }
    // Byte offset in the haystack -> part index.
    let mut index_at = std::collections::HashMap::new();
    let mut at = 0;
    for (index, part) in parts.iter().enumerate() {
        index_at.insert(at, index);
        at += part.ch.len_utf8();
    }
    let is_lead = |ch: char| {
        ('\u{1100}'..='\u{115f}').contains(&ch) || ('\u{a960}'..='\u{a97c}').contains(&ch)
    };
    let is_vowel = |ch: char| {
        ('\u{1160}'..='\u{11a7}').contains(&ch) || ('\u{d7b0}'..='\u{d7c6}').contains(&ch)
    };
    let is_tail = |ch: char| {
        ('\u{11a8}'..='\u{11ff}').contains(&ch) || ('\u{d7cb}'..='\u{d7fb}').contains(&ch)
    };
    // Whether a match may start/end before part `index`
    // (v1 `edgeBefore`).
    let edge_before = |index: usize| {
        let part = &parts[index];
        if part.mark {
            return false;
        }
        if is_vowel(part.ch) && index > 0 && is_lead(parts[index - 1].ch) {
            return false;
        }
        !(is_tail(part.ch)
            && index > 1
            && is_vowel(parts[index - 1].ch)
            && is_lead(parts[index - 2].ch))
    };
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut from = 0;
    while let Some(rel) = haystack[from..].find(&needle) {
        let start = from + rel;
        let end = start + needle.len();
        let first = index_at.get(&start).copied();
        let past = if end == haystack.len() {
            Some(parts.len())
        } else {
            index_at.get(&end).copied()
        };
        if let (Some(first), Some(past)) = (first, past)
            && first < past
            && (first == 0 || edge_before(first))
            && (past == parts.len() || edge_before(past))
        {
            let covered = &parts[first..past];
            let range = (
                covered.iter().map(|part| part.start).min().unwrap_or(0),
                covered.iter().map(|part| part.end).max().unwrap_or(0),
            );
            // Widen to whole graphemes, merging overlaps
            // the widening creates.
            let widened = (
                rune_unicode::floor_grapheme_boundary(text, range.0),
                rune_unicode::ceil_grapheme_boundary(text, range.1),
            );
            match ranges.last_mut() {
                Some(last) if widened.0 < last.1 => last.1 = last.1.max(widened.1),
                _ => ranges.push(widened),
            }
            from = end;
        } else {
            // A refused candidate may overlap a real match,
            // so step one char, not past it (v1).
            from = start + haystack[start..].chars().next().map_or(1, char::len_utf8);
        }
    }
    ranges
}

/// Where the nth match of `query` in `text` starts (the
/// last one when the daemon counted more than the text
/// shows), or `None` (v1 `nthMatch`).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "transcript row reveal is rest.rs hookup (parallel lane); core landed first, docs/search-r5.md"
    )
)]
pub fn nth_match(text: &str, query: &str, occurrence: usize) -> Option<usize> {
    let ranges = find_ranges(text, query);
    ranges
        .get(occurrence.min(ranges.len().checked_sub(1)?))
        .map(|(start, _)| *start)
}

/// How many matches of `query` start before `offset` in
/// `text` (v1 `matchesBefore`: the active index inside a
/// piece that starts at 0).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "transcript row reveal is rest.rs hookup (parallel lane); core landed first, docs/search-r5.md"
    )
)]
pub fn matches_before(text: &str, query: &str, offset: usize) -> usize {
    find_ranges(text, query)
        .iter()
        .filter(|(start, _)| *start < offset)
        .count()
}

/// The identity a cross-thread search hit carries for its
/// matched message (v1 `SearchJumpTarget`, #734).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchJumpTarget {
    /// The search text that matched, for highlighting.
    pub query: String,
    /// Event sequence of the matched message.
    pub matched_seq: i64,
    /// Message id of the matched message.
    pub matched_item_id: String,
}

impl HistoryRow {
    /// This row's jump target, or `None` for a title/browse
    /// hit (or an older daemon that sent no identity) —
    /// v1 `searchJumpTarget`.
    pub fn jump_target(&self, query: &str) -> Option<SearchJumpTarget> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return None;
        }
        Some(SearchJumpTarget {
            query: trimmed.to_owned(),
            matched_seq: self.matched_seq?,
            matched_item_id: self.matched_item_id.clone()?,
        })
    }
}

/// Which of one find page's hits is the first match inside
/// the search hit's message, or `None` when this page
/// holds none (v1 `resolveSearchHit`). Only the message
/// part counts: reasoning or tool text in the same turn
/// is not the message the snippet promised. The message
/// is the one `matched_item_id` names; a hit carrying a
/// different `item_id` at the same `seq` is another
/// message, not this one. Hits with no `item_id` (older
/// daemon) fall back to the matched `seq`.
pub fn resolve_search_hit(
    hits: &[FindHit],
    matched_seq: i64,
    matched_item_id: &str,
) -> Option<usize> {
    hits.iter().position(|hit| {
        hit.part == "message"
            && match &hit.item_id {
                Some(id) => id == matched_item_id,
                None => hit.seq == matched_seq,
            }
    })
}

/// Where the matched message sits relative to one find
/// page (v1 `searchHitPageDirection`): a later page, an
/// earlier page, or this page's span. A page whose span
/// covers `matched_seq` without holding the message means
/// the message is gone or no longer matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchHitPage {
    /// Probe an earlier page.
    Earlier,
    /// Probe a later page.
    Later,
    /// This page's span (or no hits): stop probing.
    Here,
}

/// [`SearchHitPage`] for `matched_seq` against `hits`.
pub fn search_hit_page_direction(hits: &[FindHit], matched_seq: i64) -> SearchHitPage {
    match (hits.first(), hits.last()) {
        (Some(_), Some(last)) if last.seq < matched_seq => SearchHitPage::Later,
        (Some(first), Some(_)) if first.seq > matched_seq => SearchHitPage::Earlier,
        _ => SearchHitPage::Here,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_call_is_v1_shape() {
        let (method, params) = SearchFetch::History {
            query: String::new(),
            status: HistoryStatus::Archived,
        }
        .call()
        .unwrap();
        assert_eq!(method, "threads.search");
        assert_eq!(
            params,
            json!({"all_projects": true, "query": null,
                   "include_archived": true, "archived_only": true,
                   "limit": 40}),
            "browsing sends a null query"
        );
        // A query searches each status separately (#2325):
        // the active call excludes archived outright.
        for status in [HistoryStatus::Active, HistoryStatus::Archived] {
            let (_, params) = SearchFetch::History {
                query: "webhook".into(),
                status,
            }
            .call()
            .unwrap();
            assert_eq!(params["query"], "webhook");
            assert_eq!(params["include_archived"], status.archived());
            assert_eq!(params["archived_only"], status.archived());
        }
        assert!(
            !SearchFetch::History {
                query: "x".into(),
                status: HistoryStatus::Active
            }
            .same_kind(&SearchFetch::History {
                query: "x".into(),
                status: HistoryStatus::Archived
            }),
            "statuses never coalesce"
        );
    }

    #[test]
    fn find_call_ranges_and_pages() {
        let fetch = |from: &str, to: &str, offset: u64| SearchFetch::Find {
            thread_id: "t1".into(),
            query: "swap".into(),
            from: from.into(),
            to: to.into(),
            offset,
        };
        let (method, params) = fetch("", "", 0).call().unwrap();
        assert_eq!(method, "threads.find");
        assert_eq!(
            params,
            json!({"thread_id": "t1", "query": "swap", "limit": 500})
        );
        // Inclusive days ride the call as instants (the
        // host zone decides the spelling; pinned zones
        // below); paging offset rides along.
        let (_, params) = fetch("2026-12-01", "2026-12-31", 500).call().unwrap();
        assert!(
            params["from_at"]
                .as_str()
                .is_some_and(|at| at.ends_with('Z'))
        );
        assert!(params["to_at"].as_str().is_some_and(|at| at.ends_with('Z')));
        assert_eq!(params["offset"], 500);
        // Backwards or unreal days never reach the daemon.
        assert!(fetch("2026-12-31", "2026-12-01", 0).call().is_none());
        assert!(fetch("2026-02-29", "", 0).call().is_none());
        assert!(fetch("", "2024-02-29", 0).call().is_some(), "leap day");
    }

    #[test]
    fn find_count_matches_v1_find_count() {
        // v1 find.test.ts count cases, then the edit
        // window store.ts keeps: stale hits/failure paint
        // until the new search settles, debounce alone
        // never reads as searching.
        let base = FindCount {
            criteria: true,
            failure: None,
            searched_current: true,
            searching: false,
            hits: 1,
            hits_offset: 0,
            truncated: true,
            total: Some(1234),
            index: Some(0),
        };
        assert_eq!(find_count(&base), "1 of 1234");
        // No active match (v1 `index: -1`, the failed
        // jump's first page) still counts from the first.
        assert_eq!(
            find_count(&FindCount {
                index: None,
                ..base
            }),
            "1 of 1234"
        );
        assert_eq!(
            find_count(&FindCount {
                total: None,
                ..base
            }),
            "1 of 1+"
        );
        assert_eq!(
            find_count(&FindCount {
                hits: 0,
                total: Some(0),
                truncated: false,
                ..base
            }),
            "No results"
        );
        assert_eq!(
            find_count(&FindCount {
                hits: 0,
                total: None,
                searched_current: false,
                searching: true,
                ..base
            }),
            "Searching\u{2026}"
        );
        // Jump window rank (v1: 1234 of 1234).
        assert_eq!(
            find_count(&FindCount {
                hits_offset: 1233,
                truncated: false,
                ..base
            }),
            "1234 of 1234"
        );
        // Edited criteria, debounce pending: old count
        // stands; with nothing held, nothing paints.
        assert_eq!(
            find_count(&FindCount {
                searched_current: false,
                ..base
            }),
            "1 of 1234"
        );
        assert_eq!(
            find_count(&FindCount {
                searched_current: false,
                hits: 0,
                total: None,
                ..base
            }),
            ""
        );
        // A failure headline survives the edit; clearing
        // the criteria clears the count outright.
        assert_eq!(
            find_count(&FindCount {
                failure: Some("Check the dates"),
                searched_current: false,
                hits: 0,
                ..base
            }),
            "Check the dates"
        );
        assert_eq!(
            find_count(&FindCount {
                criteria: false,
                failure: Some("Check the dates"),
                ..base
            }),
            ""
        );
    }

    #[test]
    fn find_showing_matches_v1_showing_line() {
        // v1 FindBar: criteria + searched-current + done
        // paints the line, empty result included; any
        // other state paints none.
        let base = FindShowing {
            criteria: true,
            searched_current: true,
            done: true,
            shown: 50,
            hits: 50,
            truncated: true,
            total: Some(1234),
        };
        assert_eq!(find_showing(&base).as_deref(), Some("Showing 50 of 1234"));
        assert_eq!(
            find_showing(&FindShowing {
                total: None,
                ..base
            })
            .as_deref(),
            Some("Showing 50 of 50+")
        );
        assert_eq!(
            find_showing(&FindShowing {
                shown: 0,
                hits: 0,
                truncated: false,
                total: Some(0),
                ..base
            })
            .as_deref(),
            Some("Showing 0 of 0")
        );
        for hidden in [
            FindShowing {
                criteria: false,
                ..base
            },
            FindShowing {
                searched_current: false,
                ..base
            },
            FindShowing {
                done: false,
                ..base
            },
        ] {
            assert_eq!(find_showing(&hidden), None);
        }
    }

    #[test]
    fn find_range_bounds_are_local_midnights() {
        let range =
            |from: &str, to: &str, offset: i32| find_range_at(from, to, |_| offset).unwrap();
        // Tokyo (+9): Dec 1 starts Nov 30 15:00Z; the
        // inclusive Dec 31 ends at Jan 1 local midnight.
        assert_eq!(
            range("2026-12-01", "2026-12-31", 9 * 3600),
            (
                Some("2026-11-30T15:00:00.000Z".into()),
                Some("2026-12-31T15:00:00.000Z".into())
            )
        );
        // West of UTC and half-hour zones shift the
        // other way / by the half hour.
        assert_eq!(
            range("2026-12-01", "", -5 * 3600).0,
            Some("2026-12-01T05:00:00.000Z".into())
        );
        assert_eq!(
            range("2026-12-01", "", 5 * 3600 + 1800).0,
            Some("2026-11-30T18:30:00.000Z".into())
        );
        // US DST 2026: spring forward Mar 8 07:00Z
        // (-5 -> -4) makes Mar 8 a 23-hour local day;
        // fall back Nov 1 06:00Z makes it 25 hours.
        let spring = iso_secs("2026-03-08T07:00:00Z").unwrap();
        assert_eq!(
            find_range_at("2026-03-08", "2026-03-08", |at| {
                if at < spring { -5 * 3600 } else { -4 * 3600 }
            })
            .unwrap(),
            (
                Some("2026-03-08T05:00:00.000Z".into()),
                Some("2026-03-09T04:00:00.000Z".into())
            )
        );
        let fall = iso_secs("2026-11-01T06:00:00Z").unwrap();
        assert_eq!(
            find_range_at("2026-11-01", "2026-11-01", |at| {
                if at < fall { -4 * 3600 } else { -5 * 3600 }
            })
            .unwrap(),
            (
                Some("2026-11-01T04:00:00.000Z".into()),
                Some("2026-11-02T05:00:00.000Z".into())
            )
        );
        // Midnight itself skipped (spring forward at
        // 00:00, -4 -> -3 at 04:00Z): the day starts at
        // its first instant, 01:00 wall, as JS `Date`
        // resolves it — never 23:00 the day before.
        let skip = iso_secs("2026-09-06T04:00:00Z").unwrap();
        assert_eq!(
            find_range_at("2026-09-06", "2026-09-06", |at| {
                if at < skip { -4 * 3600 } else { -3 * 3600 }
            })
            .unwrap(),
            (
                Some("2026-09-06T04:00:00.000Z".into()),
                Some("2026-09-07T03:00:00.000Z".into())
            )
        );
        // Midnight repeated (fall back at 00:00,
        // -3 -> -4 at 03:00Z): the day's one real 00:00
        // is 04:00Z.
        let repeat = iso_secs("2026-04-05T03:00:00Z").unwrap();
        assert_eq!(
            find_range_at("2026-04-05", "", |at| {
                if at < repeat { -3 * 3600 } else { -4 * 3600 }
            })
            .unwrap()
            .0,
            Some("2026-04-05T04:00:00.000Z".into())
        );
    }

    #[test]
    fn find_row_label_is_the_local_day() {
        // 16:30Z is already Dec 10 in Tokyo, still
        // Dec 9 in New York; 02:00Z is Dec 8 there.
        assert_eq!(
            day_label_at("2026-12-09T16:30:00Z", 9 * 3600),
            "Dec 10, 2026"
        );
        assert_eq!(
            day_label_at("2026-12-09T16:30:00Z", -5 * 3600),
            "Dec 9, 2026"
        );
        assert_eq!(
            day_label_at("2026-12-09T02:00:00Z", -5 * 3600),
            "Dec 8, 2026"
        );
        // A zoned stamp converts through its own offset;
        // fractional seconds ride along.
        assert_eq!(day_label_at("2026-12-09T01:00:00+09:00", 0), "Dec 8, 2026");
        assert_eq!(
            day_label_at("2026-12-09T23:59:59.999Z", 9 * 3600),
            "Dec 10, 2026"
        );
        // Not an instant: empty, as v1's NaN guard.
        for at in [
            "",
            "2026-12-09",
            "2026-02-29T00:00:00Z",
            "2026-12-09T25:00:00Z",
        ] {
            assert_eq!(day_label_at(at, 0), "", "{at}");
        }
    }

    #[test]
    fn parse_thread_history_merges_like_v1() {
        let row = |id: &str, status: &str, updated: &str| {
            json!({"thread": {"id": id, "project_id": "p1", "title": id,
                              "status": status, "updated_at": updated}})
        };
        let rows = parse_thread_history(
            &json!({"threads": [
                row("old", "archived", "2026-12-01T00:00:00Z"),
                row("live", "idle", "2026-12-09T00:00:00Z"),
                row("new", "archived", "2026-12-08T00:00:00Z"),
                row("new", "archived", "2026-12-08T00:00:00Z"),
                {"thread": {"id": "kid", "project_id": "p1", "title": "kid",
                            "status": "archived", "updated_at": "2026-12-09T00:00:00Z",
                            "subagent": {"x": 1}}},
                {"thread": {"id": "hit", "project_id": "p1", "title": "hit",
                            "status": "archived", "updated_at": "2026-12-07T00:00:00Z"},
                 "matched_seq": 41, "matched_item_id": "m1", "snippet": "swap"},
            ]}),
            HistoryStatus::Archived,
        );
        let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, ["new", "hit", "old"], "archived only, newest first");
        assert_eq!(rows[1].matched_seq, Some(41));
        assert_eq!(rows[1].matched_item_id.as_deref(), Some("m1"));
        assert_eq!(rows[1].snippet.as_deref(), Some("swap"));
        assert_eq!(rows[0].snippet, None, "title hit: no excerpt");
        assert!(parse_thread_history(&json!({}), HistoryStatus::Archived).is_empty());
        // The active status keeps message hits and drops
        // archived rows; a snippet without a matched
        // message never paints (v1).
        let rows = parse_thread_history(
            &json!({"threads": [
                row("gone", "archived", "2026-12-09T00:00:00Z"),
                {"thread": {"id": "msg", "project_id": "p1", "title": "msg",
                            "provider": {"kind": "codex", "instance": "default"},
                            "status": "idle", "updated_at": "2026-12-08T00:00:00Z"},
                 "matched_seq": 7, "matched_item_id": "m7", "snippet": "backoff here"},
                {"thread": {"id": "title", "project_id": "p1", "title": "title",
                            "provider": {"kind": "claude-code", "instance": "default"},
                            "status": "running", "updated_at": "2026-12-07T00:00:00Z"},
                 "snippet": "orphan excerpt"},
            ]}),
            HistoryStatus::Active,
        );
        let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, ["msg", "title"], "active only, newest first");
        assert_eq!(rows[0].snippet.as_deref(), Some("backoff here"));
        assert_eq!(rows[1].snippet, None);
        // Provider kind + running ride along for the
        // row's leading icon (v1 threadItems).
        assert_eq!(rows[0].provider_kind, "codex");
        assert!(!rows[0].running);
        assert_eq!(rows[1].provider_kind, "claude-code");
        assert!(rows[1].running);
    }

    #[test]
    fn parse_find_labels_like_v1() {
        let page = parse_find(&json!({
            "hits": [
                {"seq": 3, "part": "message", "item_id": "m1", "offset": 2,
                 "length": 4, "snippet": "a swap b", "role": "user",
                 "at": "2026-12-09T09:15:00Z"},
                {"seq": 4, "part": "reasoning", "item_id": "m2", "offset": 0,
                 "length": 4, "snippet": "swap", "role": "assistant"},
                {"seq": 5, "part": "tool_output", "item_id": "c1", "offset": 0,
                 "length": 4, "snippet": "swap out", "role": "tool", "at": ""},
            ],
            "truncated": true, "total": 41, "through_seq": 99,
        }));
        assert_eq!(page.hits.len(), 3);
        assert!(page.truncated);
        assert_eq!(page.total, Some(41));
        assert_eq!(page.hits[0].item_id.as_deref(), Some("m1"));
        assert_eq!(page.hits[0].role_label(), "You");
        assert_eq!(page.hits[0].when_label(), "Dec 9, 2026");
        assert_eq!(page.hits[1].role_label(), "Assistant \u{b7} reasoning");
        assert_eq!(page.hits[1].when_label(), "");
        assert_eq!(page.hits[2].role_label(), "Tool");
        assert_eq!(parse_find(&json!({})), FindPage::default());
    }

    fn hit(seq: i64, part: &str) -> FindHit {
        FindHit {
            seq,
            item_id: None,
            part: part.to_owned(),
            snippet: String::new(),
            role: None,
            at: None,
        }
    }

    #[test]
    fn target_of_counts_occurrence_in_part() {
        let hits = [
            hit(3, "message"),
            hit(3, "message"),
            hit(3, "reasoning"),
            hit(5, "message"),
            hit(5, "message"),
        ];
        assert_eq!(target_of(&hits, 0, 7).unwrap().occurrence, 0);
        assert_eq!(target_of(&hits, 1, 7).unwrap().occurrence, 1);
        assert_eq!(target_of(&hits, 2, 7).unwrap().occurrence, 0);
        let target = target_of(&hits, 4, 9).unwrap();
        assert_eq!(
            (target.seq, target.occurrence, target.generation),
            (5, 1, 9)
        );
        assert!(target_of(&hits, 5, 1).is_none());
        // Same seq+part, different items: occurrence counts
        // only the target item's own prior matches.
        let item = |id: &str| FindHit {
            item_id: Some(id.into()),
            ..hit(9, "tool_output")
        };
        let items = [item("a"), item("a"), item("b"), item("b")];
        assert_eq!(target_of(&items, 2, 1).unwrap().occurrence, 0);
        assert_eq!(target_of(&items, 3, 1).unwrap().occurrence, 1);
        assert_eq!(
            target_of(&items, 3, 1).unwrap().item_id.as_deref(),
            Some("b")
        );
    }

    #[test]
    fn step_and_first_index_wrap_like_v1() {
        assert_eq!(step_index(None, 3, FindStep::Next), Some(0));
        assert_eq!(step_index(None, 3, FindStep::Prev), Some(2));
        assert_eq!(
            step_index(Some(2), 3, FindStep::Next),
            Some(0),
            "wraps forward"
        );
        assert_eq!(
            step_index(Some(0), 3, FindStep::Prev),
            Some(2),
            "wraps back"
        );
        assert_eq!(step_index(Some(0), 0, FindStep::Next), None);
        let hits = [hit(10, "message"), hit(20, "message"), hit(30, "message")];
        assert_eq!(first_index_from(&hits, None), Some(2), "tail reader");
        assert_eq!(first_index_from(&hits, Some(15)), Some(1));
        assert_eq!(first_index_from(&hits, Some(99)), Some(2));
        assert_eq!(first_index_from(&[], Some(1)), None);
    }

    #[test]
    fn find_ranges_case_insensitive_whole_chars() {
        assert_eq!(
            find_ranges("Swap the swap, SWAP!", "swap"),
            [(0, 4), (9, 13), (15, 19)]
        );
        assert_eq!(find_ranges("aaaa", "aa"), [(0, 2), (2, 4)], "non-overlap");
        assert!(find_ranges("swap", "").is_empty());
        assert!(find_ranges("a\nb", "a\nb").is_empty(), "newline query");
        // Folding that changes byte length still maps back:
        // 'İ' lowercases to two chars, never a partial hit.
        assert_eq!(find_ranges("xİy", "i̇"), [(1, 3)]);
        assert_eq!(nth_match("a swap b swap", "swap", 1), Some(9));
        assert_eq!(nth_match("a swap", "swap", 5), Some(2), "clamps to last");
        assert_eq!(nth_match("none", "swap", 0), None);
        assert_eq!(matches_before("swap swap swap", "swap", 10), 2);
    }

    #[test]
    fn find_ranges_nfd_cross_matches_like_v1() {
        // Composed query, decomposed text and back (v1
        // find/model.ts decompose): ranges cover the whole
        // original character(s).
        assert_eq!(find_ranges("cafe\u{301} x", "caf\u{e9}"), [(0, 6)]);
        assert_eq!(find_ranges("caf\u{e9} x", "cafe\u{301}"), [(0, 5)]);
        assert_eq!(find_ranges("CAF\u{c9}", "cafe\u{301}"), [(0, 5)]);
        // A starter never matches half of a letter carrying
        // a further mark (character-edge rule).
        assert!(find_ranges("caf\u{e9}", "e").is_empty());
        assert!(find_ranges("cafe\u{301}\u{327}", "caf\u{e9}").is_empty());
        // Canonical ordering: marks typed out of class
        // order still match the composed query.
        assert_eq!(find_ranges("a\u{327}\u{301}", "\u{e1}\u{327}"), [(0, 5)]);
        // Hangul jamo are one character: a lone lead jamo
        // does not match inside a syllable, the syllable
        // spelled as jamo does.
        assert!(find_ranges("\u{ac01}", "\u{1100}").is_empty());
        assert_eq!(
            find_ranges("\u{ac01}", "\u{1100}\u{1161}\u{11a8}"),
            [(0, 3)]
        );
        // Grapheme widening: a ZWJ emoji match covers the
        // whole cluster, never half of it.
        let family = "x\u{1f468}\u{200d}\u{1f469}y";
        assert_eq!(find_ranges(family, "\u{1f468}"), [(1, 12)]);
    }

    #[test]
    fn search_jump_target_and_probing_like_v1() {
        let row = HistoryRow {
            id: "t1".into(),
            project_id: "p1".into(),
            title: "t".into(),
            updated_at: String::new(),
            provider_kind: "codex".to_owned(),
            running: false,
            matched_seq: Some(41),
            matched_item_id: Some("m1".into()),
            snippet: Some("swap".into()),
        };
        let target = row.jump_target(" swap ").unwrap();
        assert_eq!(target.query, "swap", "trimmed");
        assert_eq!(target.matched_seq, 41);
        assert!(row.jump_target("  ").is_none());
        let browse = HistoryRow {
            matched_seq: None,
            matched_item_id: None,
            ..row
        };
        assert!(browse.jump_target("swap").is_none(), "title/browse hit");
        let hits = [hit(40, "reasoning"), hit(41, "message"), hit(41, "message")];
        assert_eq!(
            resolve_search_hit(&hits, 41, "m1"),
            Some(1),
            "message part only, seq fallback"
        );
        assert_eq!(resolve_search_hit(&hits, 40, "m1"), None);
        // item_id names the message: another item at the
        // matched seq does not resolve, the named one does
        // even at a different seq spelling.
        let named = [
            FindHit {
                item_id: Some("other".into()),
                ..hit(41, "message")
            },
            FindHit {
                item_id: Some("m1".into()),
                ..hit(41, "reasoning")
            },
            FindHit {
                item_id: Some("m1".into()),
                ..hit(41, "message")
            },
        ];
        assert_eq!(resolve_search_hit(&named, 41, "m1"), Some(2));
        assert_eq!(search_hit_page_direction(&hits, 99), SearchHitPage::Later);
        assert_eq!(search_hit_page_direction(&hits, 1), SearchHitPage::Earlier);
        assert_eq!(search_hit_page_direction(&hits, 41), SearchHitPage::Here);
        assert_eq!(search_hit_page_direction(&[], 41), SearchHitPage::Here);
        assert_eq!((MAX_JUMP_PROBES, MAX_FIND_PAGES), (24, 400));
    }
}
