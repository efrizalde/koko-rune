//! Machines/network daemon RPC: request/response shapes for
//! the Settings > Machines pane + add-machine dialog, recorded from v1
//! `efrizalde/koko` `b482d8f` as carried by the v2 sources
//! (`settings_ui/domain_machines.rs`, `settings_ui/machines.rs`,
//! `shell_ui/values.rs`): the list is `network.status`, pairing
//! is `network.join {code, address}` against a code minted by
//! `network.code.create`, and every mutation answers with the
//! fresh status (a `members` list). There is no `machines.*`
//! list/pair method — `machines.info` is this-machine detail
//! only and nothing folds it. The daemon client
//! (`crate::daemon`) runs these on its `task::serve` thread;
//! `crate::rest` renders the rows. Seeded parity scenes never
//! touch this module. The bundled kokod keeps its own
//! identity/data dir/port (docs/bundled-kokod.md); these calls
//! go to whichever daemon the client already dialled, never
//! v1's `~/.koko`/4173 by construction of discovery.

use std::collections::HashSet;

use serde_json::{Value, json};

/// One network member (`network.status` `members[]` subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineRow {
    /// Machine id (canonical: non-blank, unpadded).
    pub id: String,
    /// Display name (self falls back to "This computer").
    pub name: String,
    /// Spec line: "This computer · {os} · Version {version}"
    /// for self, "{os} · Version {version}" otherwise, parts
    /// omitted when the daemon does not report them.
    pub detail: String,
    /// Status word painted on the card (Online/Offline/Paused/
    /// Link down, from the member's raw `status`).
    pub status: String,
    /// Reachable now (green dot).
    pub online: bool,
    /// This machine (`is_self`).
    pub local: bool,
    /// Paused members run no agents until resumed.
    pub paused: bool,
}

/// One machine found on the tailnet, not yet a member
/// (`network.status` `found[]` subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundRow {
    /// Found id (`found_id`, canonical).
    pub id: String,
    /// Display name.
    pub name: String,
    /// Spec line, as [`MachineRow::detail`] minus the prefix.
    pub detail: String,
    /// Already in another network: Merge instead of Add.
    pub mergeable: bool,
}

/// Parsed `network.status` (also every mutation's answer).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkStatus {
    /// The Koko network is on for this machine.
    pub enabled: bool,
    /// Members, daemon order, self included.
    pub machines: Vec<MachineRow>,
    /// Tailnet machines that can be added/merged.
    pub found: Vec<FoundRow>,
    /// Why nothing can be found, when Tailscale is missing or
    /// stopped (v1 found-section notes); `None` otherwise.
    pub tailscale_note: Option<String>,
    /// Tailscale is not installed at all: the settings pane
    /// paints v1's "Koko couldn't find Tailscale" card row
    /// instead of the found-section note.
    pub tailscale_missing: bool,
    /// "Keep all machines on the same version" (v1
    /// `NetworkStatus.follow_updates`); `None` where the
    /// daemon does not report it (older daemon), which is
    /// v1's disabled-switch state.
    pub follow_updates: Option<bool>,
}

/// One machines call the UI asks the daemon client to run.
/// The settle event echoes it back so a join answer settles
/// only the join guard and a status answer never clears a
/// shown code it predates (v1/v2 slot discipline).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MachineAction {
    /// `network.status` (connect + pane open refresh).
    Refresh,
    /// `network.set_enabled` (turn the network on/off).
    SetEnabled(bool),
    /// `network.rename`.
    Rename {
        /// Machine to rename.
        machine_id: String,
        /// New name (trimmed, non-empty).
        name: String,
    },
    /// `network.remove` (also_remove, not stolen).
    Remove {
        /// Machine to remove.
        machine_id: String,
    },
    /// `network.join`: pair by the other machine's code.
    Join {
        /// Code shown on the other machine.
        code: String,
        /// Its address (both are required, v1).
        address: String,
    },
    /// `network.add` a found tailnet machine.
    AddFound {
        /// Found id.
        found_id: String,
    },
    /// `network.merge` a found machine from another network.
    MergeFound {
        /// Found id.
        found_id: String,
    },
    /// `network.pause`: pause/resume a member.
    Pause {
        /// Machine to pause or resume.
        machine_id: String,
        /// New paused state.
        paused: bool,
    },
    /// `network.code.create`: show a code for this machine.
    ShowCode,
    /// `network.keep_reachable.set`: start the daemon at
    /// login while in a network (v1 Machines "Keep this
    /// machine reachable when Koko is closed"); answers the
    /// fresh status, like every other mutation.
    SetKeepReachable(bool),
    /// `network.follow_updates.set`: a member that sees a
    /// newer version updates itself when idle (v1 Machines
    /// > Updates); answers the fresh status.
    SetFollowUpdates(bool),
}

impl MachineAction {
    /// RPC method for the action.
    pub fn method(&self) -> &'static str {
        match self {
            Self::Refresh => "network.status",
            Self::SetEnabled(_) => "network.set_enabled",
            Self::Rename { .. } => "network.rename",
            Self::Remove { .. } => "network.remove",
            Self::Join { .. } => "network.join",
            Self::AddFound { .. } => "network.add",
            Self::MergeFound { .. } => "network.merge",
            Self::Pause { .. } => "network.pause",
            Self::ShowCode => "network.code.create",
            Self::SetKeepReachable(_) => "network.keep_reachable.set",
            Self::SetFollowUpdates(_) => "network.follow_updates.set",
        }
    }

    /// Wire params, exactly as v1/v2 send them.
    pub fn params(&self) -> Value {
        match self {
            Self::Refresh | Self::ShowCode => json!({}),
            Self::SetEnabled(enabled) => {
                json!({ "enabled": enabled, "only_if_unconfigured": false })
            }
            Self::Rename { machine_id, name } => {
                json!({ "machine_id": machine_id, "name": name })
            }
            Self::Remove { machine_id } => {
                json!({ "machine_id": machine_id, "stolen": false, "also_remove": true })
            }
            Self::Join { code, address } => json!({ "code": code, "address": address }),
            Self::Pause { machine_id, paused } => {
                json!({ "machine_id": machine_id, "paused": paused })
            }
            Self::AddFound { found_id } | Self::MergeFound { found_id } => {
                json!({ "found_id": found_id })
            }
            Self::SetKeepReachable(enabled) | Self::SetFollowUpdates(enabled) => {
                json!({ "enabled": enabled })
            }
        }
    }

    /// A write the UI busy-guards until its settle; a refresh
    /// never blocks (or is blocked by) the page.
    pub fn is_mutation(&self) -> bool {
        !matches!(self, Self::Refresh)
    }
}

/// What a settled machines call carries back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MachineOutcome {
    /// Fresh status (refresh and every mutation but ShowCode).
    Status(Box<NetworkStatus>),
    /// A shown pairing code + this machine's endpoints.
    Code {
        /// The code (works for ten minutes, v1).
        code: String,
        /// Reachable addresses to enter beside it.
        endpoints: Vec<String>,
    },
}

fn str_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn bool_field(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// Canonical id: blank or padded spellings name no machine
/// (they would twin the real row when fired back verbatim).
fn canonical_id(raw: &str) -> Option<String> {
    if raw.is_empty() || raw.trim() != raw {
        None
    } else {
        Some(raw.to_owned())
    }
}

/// "{os} · Version {version}", omitting unreported parts;
/// `fallback` when neither is reported.
fn spec_line(row: &Value, fallback: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let os = str_field(row, "os").trim();
    if !os.is_empty() {
        parts.push(os.to_owned());
    }
    let version = str_field(row, "version").trim();
    if !version.is_empty() {
        parts.push(format!("Version {version}"));
    }
    if parts.is_empty() {
        fallback.to_owned()
    } else {
        parts.join(" · ")
    }
}

/// Card status word from the raw member status (v2 shell
/// fold): offline/away, paused and link-down are named,
/// anything else is online.
fn status_word(raw: &str) -> (&'static str, bool) {
    let status = raw.trim().to_lowercase();
    if status.contains("offline") || status.contains("away") {
        ("Offline", false)
    } else if status.contains("paused") {
        ("Paused", false)
    } else if status.contains("link") {
        ("Link down", false)
    } else {
        ("Online", true)
    }
}

/// Parses a `network.status`/mutation answer. An answer
/// naming no member list is unreadable, not an empty network
/// (the caller keeps its cache under the problem, v1/v2).
pub fn parse_status(result: &Value) -> Result<NetworkStatus, String> {
    let Some(members) = result.get("members").and_then(Value::as_array) else {
        return Err("The daemon returned no machine list.".to_owned());
    };
    let mut seen = HashSet::new();
    let machines = members
        .iter()
        .filter_map(|member| {
            let id = canonical_id(str_field(member, "machine_id"))?;
            if !seen.insert(id.clone()) {
                return None;
            }
            let local = bool_field(member, "is_self");
            let paused = bool_field(member, "paused");
            let (status, online) = if paused {
                ("Paused", false)
            } else {
                status_word(str_field(member, "status"))
            };
            let name = str_field(member, "name").trim();
            let spec = spec_line(member, "Running Koko");
            Some(MachineRow {
                name: if name.is_empty() && local {
                    "This computer".to_owned()
                } else if name.is_empty() {
                    id.clone()
                } else {
                    name.to_owned()
                },
                detail: if local {
                    format!("This computer · {spec}")
                } else {
                    spec
                },
                status: status.to_owned(),
                online: online && !paused,
                local,
                paused,
                id,
            })
        })
        .collect();
    let mut seen_found = HashSet::new();
    let found = result
        .get("found")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|entry| {
                    let id = canonical_id(str_field(entry, "found_id"))?;
                    if !seen_found.insert(id.clone()) {
                        return None;
                    }
                    let name = str_field(entry, "name").trim();
                    Some(FoundRow {
                        name: if name.is_empty() {
                            id.clone()
                        } else {
                            name.to_owned()
                        },
                        detail: spec_line(entry, "Running Koko"),
                        mergeable: bool_field(entry, "mergeable"),
                        id,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let tailscale = result.get("tailscale");
    let tailscale_note = match tailscale {
        Some(ts) if !bool_field(ts, "installed") => Some(
            "Tailscale isn’t installed on this computer, so other machines can’t be found. Add one with a code instead."
                .to_owned(),
        ),
        Some(ts) if !bool_field(ts, "running") => {
            Some("Tailscale isn’t running. Start it to find your other machines.".to_owned())
        }
        _ => None,
    };
    Ok(NetworkStatus {
        enabled: bool_field(result, "enabled"),
        machines,
        found,
        tailscale_note,
        tailscale_missing: matches!(tailscale, Some(ts) if !bool_field(ts, "installed")),
        follow_updates: follow_updates(result),
    })
}

/// Parses a `network.code.create` answer. A blank code names
/// no invitation and must not wipe the code already shown.
pub fn parse_code(result: &Value) -> Result<MachineOutcome, String> {
    let code = str_field(result, "code").trim();
    if code.is_empty() {
        return Err("The daemon returned no pairing code.".to_owned());
    }
    let mut seen = HashSet::new();
    let endpoints = result
        .get("endpoints")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|entry| entry.as_str().and_then(canonical_id))
                .filter(|endpoint| seen.insert(endpoint.clone()))
                .collect()
        })
        .unwrap_or_default();
    Ok(MachineOutcome::Code {
        code: code.to_owned(),
        endpoints,
    })
}

/// `follow_updates` off a raw `network.status` answer
/// ("Keep all machines on the same version"); absent or
/// non-bool on older daemons, where v1's switch stays
/// disabled — never guessed.
pub fn follow_updates(result: &Value) -> Option<bool> {
    result.get("follow_updates").and_then(Value::as_bool)
}

/// Runs the parse leg for one settled action.
pub fn parse_outcome(action: &MachineAction, result: &Value) -> Result<MachineOutcome, String> {
    match action {
        MachineAction::ShowCode => parse_code(result),
        _ => parse_status(result).map(|status| MachineOutcome::Status(Box::new(status))),
    }
}

/// The machine the sidebar filter names, or `None` for all
/// (v1 `activeMachineFilter`, sidebar/MachineFilter.tsx): a
/// machine that is gone counts as all, and a lone machine
/// has no filter at all (the row is a Settings shortcut).
pub fn active_filter_id<'a>(machine_ids: &[&'a str], chosen: Option<&str>) -> Option<&'a str> {
    let chosen = chosen?;
    if machine_ids.len() < 2 {
        return None;
    }
    machine_ids.iter().copied().find(|id| *id == chosen)
}

/// Sidebar trigger label for the filter (v1 MachineFilter):
/// the chosen machine's name, else "All machines".
pub fn filter_label(machines: &[(&str, &str)], chosen: Option<&str>) -> String {
    let ids: Vec<&str> = machines.iter().map(|(id, _)| *id).collect();
    match active_filter_id(&ids, chosen) {
        Some(active) => machines
            .iter()
            .find(|(id, _)| *id == active)
            .map_or_else(|| "All machines".to_owned(), |(_, name)| (*name).to_owned()),
        None => "All machines".to_owned(),
    }
}

/// Whether a thread stays in the sidebar under the filter
/// (v1 `filterByMachine`): its owner is its `machineId`, or
/// the local machine when it carries none. No active filter
/// keeps everything.
pub fn thread_visible(
    active: Option<&str>,
    thread_machine: Option<&str>,
    local: Option<&str>,
) -> bool {
    match active {
        None => true,
        Some(active) => thread_machine.or(local) == Some(active),
    }
}

/// Whether a project stays in the sidebar under the filter
/// (v1 `filterByMachine`): free chat (`checkout_machines`
/// `None`) always; a project with known checkouts stays
/// where it has one; a project with none recorded stays
/// only on the local machine. No active filter keeps
/// everything.
pub fn project_visible(
    active: Option<&str>,
    checkout_machines: Option<&[String]>,
    local: Option<&str>,
) -> bool {
    match active {
        None => true,
        Some(active) => match checkout_machines {
            None => true,
            Some([]) => Some(active) == local,
            Some(machines) => machines.iter().any(|id| id == active),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_parses_members_found_and_tailscale() {
        let status = parse_status(&json!({
            "enabled": true,
            "members": [
                {"machine_id": "m-self", "name": "Desk", "is_self": true,
                 "os": "Windows", "version": "0.3.2", "status": "online"},
                {"machine_id": "m-studio", "name": "Studio Mac", "is_self": false,
                 "os": "macOS", "version": "0.3.2", "status": "offline", "paused": false},
                {"machine_id": " m-studio ", "name": "Twin"},
                {"machine_id": "m-studio", "name": "Dupe"},
                {"machine_id": "", "name": "Blank"},
                {"machine_id": "m-paused", "name": "", "paused": true, "status": "online"},
            ],
            "found": [
                {"found_id": "f1", "name": "Laptop", "os": "Linux", "mergeable": true},
                {"found_id": "f1", "name": "Dupe"},
            ],
            "tailscale": {"installed": true, "running": false},
        }))
        .unwrap();
        assert!(status.enabled);
        assert_eq!(status.machines.len(), 3);
        assert_eq!(
            status.machines[0].detail,
            "This computer · Windows · Version 0.3.2"
        );
        assert!(status.machines[0].local && status.machines[0].online);
        assert_eq!(status.machines[1].status, "Offline");
        assert!(!status.machines[1].online);
        assert_eq!(status.machines[2].name, "m-paused");
        assert_eq!(status.machines[2].status, "Paused");
        assert_eq!(status.found.len(), 1);
        assert!(status.found[0].mergeable);
        assert_eq!(status.found[0].detail, "Linux");
        assert!(status.tailscale_note.unwrap().contains("isn’t running"));
        assert!(!status.tailscale_missing, "installed but stopped");
        // Not installed at all: the pane's couldn't-find card.
        let missing = parse_status(&json!({
            "members": [],
            "tailscale": {"installed": false, "running": false},
        }))
        .unwrap();
        assert!(missing.tailscale_missing);
        // No member list is unreadable, never an empty network.
        assert!(parse_status(&json!({})).is_err());
        assert!(parse_status(&json!({"machines": []})).is_err());
    }

    #[test]
    fn action_wire_shapes_match_v1() {
        assert_eq!(MachineAction::Refresh.method(), "network.status");
        assert_eq!(
            MachineAction::SetEnabled(true).params(),
            json!({"enabled": true, "only_if_unconfigured": false})
        );
        assert_eq!(
            MachineAction::Join {
                code: "KOKO-1234".into(),
                address: "100.64.0.2:4173".into(),
            }
            .params(),
            json!({"code": "KOKO-1234", "address": "100.64.0.2:4173"})
        );
        assert_eq!(
            MachineAction::Remove {
                machine_id: "m1".into()
            }
            .params(),
            json!({"machine_id": "m1", "stolen": false, "also_remove": true})
        );
        assert_eq!(MachineAction::ShowCode.method(), "network.code.create");
        assert!(!MachineAction::Refresh.is_mutation());
        assert!(MachineAction::ShowCode.is_mutation());
        assert_eq!(
            MachineAction::SetKeepReachable(true).method(),
            "network.keep_reachable.set"
        );
        assert_eq!(
            MachineAction::SetKeepReachable(false).params(),
            json!({"enabled": false})
        );
        assert!(MachineAction::SetKeepReachable(true).is_mutation());
        // It answers the fresh status (v1 types map), so the
        // status fold settles it like every other mutation.
        let outcome = parse_outcome(
            &MachineAction::SetKeepReachable(true),
            &json!({"enabled": true, "members": [
                {"machine_id": "m-self", "name": "Desk", "is_self": true},
            ]}),
        )
        .unwrap();
        assert!(matches!(outcome, MachineOutcome::Status(_)));
    }

    #[test]
    fn follow_updates_wire_and_parse() {
        assert_eq!(
            MachineAction::SetFollowUpdates(true).method(),
            "network.follow_updates.set"
        );
        assert_eq!(
            MachineAction::SetFollowUpdates(false).params(),
            json!({"enabled": false})
        );
        assert!(MachineAction::SetFollowUpdates(true).is_mutation());
        // Answers the fresh status, like keep-reachable.
        let outcome = parse_outcome(
            &MachineAction::SetFollowUpdates(true),
            &json!({"enabled": true, "follow_updates": true, "members": []}),
        )
        .unwrap();
        let MachineOutcome::Status(status) = outcome else {
            unreachable!("status outcome");
        };
        assert_eq!(status.follow_updates, Some(true));
        // A status without the field (older daemon) folds
        // to None, not a guessed off.
        let outcome = parse_outcome(
            &MachineAction::Refresh,
            &json!({"enabled": true, "members": []}),
        )
        .unwrap();
        let MachineOutcome::Status(status) = outcome else {
            unreachable!("status outcome");
        };
        assert_eq!(status.follow_updates, None);
        assert_eq!(follow_updates(&json!({"follow_updates": true})), Some(true));
        assert_eq!(
            follow_updates(&json!({"follow_updates": false})),
            Some(false)
        );
        // Absent (older daemon) or non-bool: undefined, the
        // v1 disabled-switch state — never guessed.
        assert_eq!(follow_updates(&json!({"members": []})), None);
        assert_eq!(follow_updates(&json!({"follow_updates": "yes"})), None);
    }

    /// Ported from v1 `sidebar/machineFilter.test.ts`
    /// (b482d8f): same projects/threads/machinesOf fixture.
    #[test]
    fn filter_matches_v1_machine_filter_cases() {
        // projects: both=[mac,vps], only-vps=[vps],
        // only-mac=[mac], free=free chat.
        let projects: [(&str, Option<Vec<String>>); 4] = [
            ("both", Some(vec!["mac".into(), "vps".into()])),
            ("only-vps", Some(vec!["vps".into()])),
            ("only-mac", Some(vec!["mac".into()])),
            ("free", None),
        ];
        // threads: a=local (no machineId), b=vps, c=sat.
        let threads: [(&str, Option<&str>); 3] =
            [("a", None), ("b", Some("vps")), ("c", Some("sat"))];
        let visible = |active: Option<&str>| {
            (
                projects
                    .iter()
                    .filter(|(_, checkouts)| {
                        project_visible(active, checkouts.as_deref(), Some("mac"))
                    })
                    .map(|(id, _)| *id)
                    .collect::<Vec<_>>(),
                threads
                    .iter()
                    .filter(|(_, machine)| thread_visible(active, *machine, Some("mac")))
                    .map(|(id, _)| *id)
                    .collect::<Vec<_>>(),
            )
        };
        // No filter keeps everything.
        assert_eq!(
            visible(None),
            (
                vec!["both", "only-vps", "only-mac", "free"],
                vec!["a", "b", "c"]
            )
        );
        // One machine: its threads, the projects it has a
        // checkout of, and free chat.
        assert_eq!(
            visible(Some("vps")),
            (vec!["both", "only-vps", "free"], vec!["b"])
        );
        assert_eq!(
            visible(Some("mac")),
            (vec!["both", "only-mac", "free"], vec!["a"])
        );
        // A project with no recorded checkout is local-only.
        assert!(project_visible(Some("mac"), Some(&[]), Some("mac")));
        assert!(!project_visible(Some("vps"), Some(&[]), Some("mac")));
        // A machine that is gone is treated as no filter by
        // the header; a lone machine has no filter either.
        assert_eq!(active_filter_id(&["mac", "vps"], Some("nobody")), None);
        assert_eq!(active_filter_id(&["mac", "vps"], Some("vps")), Some("vps"));
        assert_eq!(active_filter_id(&["mac"], Some("mac")), None);
        assert_eq!(active_filter_id(&["mac", "vps"], None), None);
        // Trigger label follows the active filter.
        let rows = [("mac", "Desk"), ("vps", "Build server")];
        assert_eq!(filter_label(&rows, Some("vps")), "Build server");
        assert_eq!(filter_label(&rows, Some("nobody")), "All machines");
        assert_eq!(filter_label(&rows, None), "All machines");
    }

    #[test]
    fn code_parse_rejects_blank_and_dedupes_endpoints() {
        assert!(parse_code(&json!({"code": "  "})).is_err());
        let MachineOutcome::Code { code, endpoints } = parse_code(&json!({
            "code": " KOKO-9876 ",
            "endpoints": ["100.64.0.2:4173", "100.64.0.2:4173", " padded ", ""],
        }))
        .unwrap() else {
            unreachable!("code outcome");
        };
        assert_eq!(code, "KOKO-9876");
        assert_eq!(endpoints, vec!["100.64.0.2:4173"]);
    }
}
