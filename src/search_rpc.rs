//! Search daemon RPC: request/response shapes for the
//! palette's archived-thread search and find-in-thread,
//! recorded from v1 `efrizalde/koko` `b482d8f`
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
//! palette archived `threads.search{all_projects:true,
//! query|null, include_archived:true, archived_only:true,
//! limit:40}` (active threads are the local list, filtered;
//! the daemon search is archived-only), debounced 180ms
//! with a query, immediate browsing without one; find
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

/// One search fetch/write the rest surfaces queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchFetch {
    /// Palette archived threads for `query` (trimmed;
    /// empty browses most-recent-first).
    Archived {
        /// Trimmed palette query.
        query: String,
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
        matches!(
            (self, other),
            (Self::Archived { .. }, Self::Archived { .. }) | (Self::Find { .. }, Self::Find { .. })
        )
    }

    /// Wire method + params, exactly as v1 sends them.
    /// `None` only for a find whose committed days do not
    /// form a range (v1 fails it as "Check the dates"
    /// before any call).
    pub fn call(&self) -> Option<(&'static str, Value)> {
        match self {
            Self::Archived { query } => Some((
                "threads.search",
                json!({
                    "all_projects": true,
                    "query": if query.is_empty() { Value::Null } else { json!(query) },
                    "include_archived": true,
                    "archived_only": true,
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

/// One archived palette row (`ThreadSearchHit` subset):
/// the thread plus the matched message identity when a
/// message matched (absent for title/browse hits).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivedRow {
    /// Thread id (open key; viewing never un-archives).
    pub id: String,
    /// Owning project id.
    pub project_id: String,
    /// Thread title (may be empty; row paints Untitled).
    pub title: String,
    /// Last activity, ISO; merge order + relative meta.
    pub updated_at: String,
    /// Event seq of the matched message, when one matched.
    pub matched_seq: Option<i64>,
    /// Message id of the matched message, when one matched.
    pub matched_item_id: Option<String>,
}

/// One find hit (`ThreadFindHit` subset), transcript order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindHit {
    /// Transcript row seq.
    pub seq: i64,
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
    /// year). The ISO date part paints as-is; v1 converts
    /// to the local day, which needs a timezone database
    /// this build does not carry (docs/search-r5.md).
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
    /// Archived palette rows, merged + bounded.
    Archived(Vec<ArchivedRow>),
    /// One find page.
    Find(FindPage),
}

fn str_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// `threads.search` result → archived rows, v1
/// `mergeArchivedPaletteThreads` over one machine:
/// archived only, no subagent/inbound rows, deduplicated
/// by thread id, most recently active first, bounded to
/// [`PALETTE_ARCHIVED_LIMIT`].
pub fn parse_archived(result: &Value) -> Vec<ArchivedRow> {
    let Some(hits) = result.get("threads").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut rows: Vec<ArchivedRow> = Vec::new();
    for hit in hits {
        let thread = hit.get("thread").unwrap_or(&Value::Null);
        let id = str_field(thread, "id");
        if id.is_empty()
            || str_field(thread, "status") != "archived"
            || thread.get("subagent").is_some_and(|v| !v.is_null())
            || thread.get("inbound").is_some_and(|v| !v.is_null())
            || rows.iter().any(|row| row.id == id)
        {
            continue;
        }
        rows.push(ArchivedRow {
            id: id.to_owned(),
            project_id: str_field(thread, "project_id").to_owned(),
            title: str_field(thread, "title").to_owned(),
            updated_at: str_field(thread, "updated_at").to_owned(),
            matched_seq: hit.get("matched_seq").and_then(Value::as_i64),
            matched_item_id: hit
                .get("matched_item_id")
                .and_then(Value::as_str)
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
/// `findRange`): from the first day's midnight to the day
/// after the last, exclusive. `None` when a committed day
/// is not real or the range runs backwards. Bounds spell
/// UTC midnight; v1 spells local midnight converted to
/// UTC, which needs a timezone database this build does
/// not carry (docs/search-r5.md).
pub fn find_range(from: &str, to: &str) -> Option<(Option<String>, Option<String>)> {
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
    let midnight = |(year, month, date): (i64, u32, u32)| {
        format!("{year:04}-{month:02}-{date:02}T00:00:00.000Z")
    };
    Some((start.map(midnight), end.map(|day| midnight(next_day(day)))))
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

/// `Dec 9, 2026` from an ISO instant's date part; empty
/// when the spelling carries no real day.
fn day_label(at: &str) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let Some((year, month, date)) = at.get(..10).and_then(find_day) else {
        return String::new();
    };
    format!("{} {date}, {year}", MONTHS[(month - 1) as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archived_call_is_v1_shape() {
        let (method, params) = SearchFetch::Archived {
            query: String::new(),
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
        let (_, params) = SearchFetch::Archived {
            query: "webhook".into(),
        }
        .call()
        .unwrap();
        assert_eq!(params["query"], "webhook");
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
        // Inclusive days: to is the next midnight, exclusive;
        // month/year roll over.
        let (_, params) = fetch("2026-12-01", "2026-12-31", 500).call().unwrap();
        assert_eq!(params["from_at"], "2026-12-01T00:00:00.000Z");
        assert_eq!(params["to_at"], "2027-01-01T00:00:00.000Z");
        assert_eq!(params["offset"], 500);
        // Backwards or unreal days never reach the daemon.
        assert!(fetch("2026-12-31", "2026-12-01", 0).call().is_none());
        assert!(fetch("2026-02-29", "", 0).call().is_none());
        assert!(fetch("", "2024-02-29", 0).call().is_some(), "leap day");
    }

    #[test]
    fn parse_archived_merges_like_v1() {
        let row = |id: &str, status: &str, updated: &str| {
            json!({"thread": {"id": id, "project_id": "p1", "title": id,
                              "status": status, "updated_at": updated}})
        };
        let rows = parse_archived(&json!({"threads": [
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
        ]}));
        let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, ["new", "hit", "old"], "archived only, newest first");
        assert_eq!(rows[1].matched_seq, Some(41));
        assert_eq!(rows[1].matched_item_id.as_deref(), Some("m1"));
        assert!(parse_archived(&json!({})).is_empty());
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
        assert_eq!(page.hits[0].role_label(), "You");
        assert_eq!(page.hits[0].when_label(), "Dec 9, 2026");
        assert_eq!(page.hits[1].role_label(), "Assistant \u{b7} reasoning");
        assert_eq!(page.hits[1].when_label(), "");
        assert_eq!(page.hits[2].role_label(), "Tool");
        assert_eq!(parse_find(&json!({})), FindPage::default());
    }
}
