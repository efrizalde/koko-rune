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

use crate::settings::On;

/// A saved SSH route to a member (v1 `environment/
/// EditorAction.tsx` at 2f5f43a): the user/host a
/// person saved for reaching that machine over SSH.
/// A discovery hint never becomes one — it names no
/// user/host to open a folder with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshRoute {
    /// SSH user.
    pub user: String,
    /// SSH host (hostname, IPv4, or bracketless IPv6).
    pub host: String,
    /// SSH port, when the route spells one.
    pub port: Option<u16>,
}

impl SshRoute {
    /// `user@host[:port]` for an editor's remote
    /// authority; an IPv6 host brackets so the port
    /// stays unambiguous.
    pub fn authority(&self) -> String {
        let host = if self.host.contains(':') && !self.host.starts_with('[') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        };
        match self.port {
            Some(port) => format!("{}@{host}:{port}", self.user),
            None => format!("{}@{host}", self.user),
        }
    }
}

/// One network member (`network.status` `members[]` subset).
#[derive(Debug, Clone, PartialEq)]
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
    /// Reported version (v1 `MachineCard.version`), for
    /// the Updates rows / behind check.
    pub version: Option<String>,
    /// Tailscale name (v1 `ts_name`): friendly-name source
    /// + card tooltip.
    pub ts_name: Option<String>,
    /// Daemon update report (v1 `MachineCard.update`):
    /// the update-run reconcile reads it on every fold.
    pub update: Option<crate::update_run::DaemonUpdate>,
    /// `update.progress.v1` in the member's features:
    /// started updates stream phases, not one-shot.
    pub update_progress: bool,
    /// Reachable share of the last week (v1
    /// `MachineCard.online_ratio_7d`): the always-on
    /// lender fallback when the daemon gives no verdict.
    pub online_ratio_7d: Option<f64>,
    /// Saved SSH route to this member, when one names
    /// a user and host; `None` for a discovery hint
    /// alone (v1 EditorAction offers the remote folder
    /// only off a saved route).
    pub ssh_route: Option<SshRoute>,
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

/// Tailscale as this machine has it (v1
/// `TailscaleState`): the intro requirement guide reads
/// `issue` first, then the older-daemon `detail`
/// sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TailscaleState {
    pub installed: bool,
    pub running: bool,
    pub issue: Option<String>,
    pub detail: Option<String>,
}

/// Parsed `network.status` (also every mutation's answer).
#[derive(Debug, Clone, PartialEq)]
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
    /// Raw Tailscale state for the intro guide; `None`
    /// where the daemon does not report it (v1
    /// "checking").
    pub tailscale: Option<TailscaleState>,
    /// Work waiting for away machines (v1
    /// `NetworkStatus.outbox.queued`): the sidebar
    /// footer's "· N waiting". Absent reads 0 (v1
    /// `?? 0`).
    pub outbox_queued: u64,
}

/// One machine's contribution to a merged (`machine: "all"`)
/// notes/tasks read (v1 `FederationSection`): the ids it
/// returned, in its order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FederationSection {
    /// Contributing machine id.
    pub machine_id: String,
    /// Contributing machine display name.
    pub machine_name: String,
    /// This machine's own section.
    pub is_self: bool,
    /// Item ids this machine contributed.
    pub ids: Vec<String>,
}

/// One machine a merged read left out (v1
/// `FederationSkipped`); `reason` is the wire word
/// (`offline|paused|unsupported|refused|timed_out|failed`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FederationSkipped {
    /// Skipped machine display name.
    pub machine_name: String,
    /// Wire skip reason.
    pub reason: String,
}

/// The `federation` block of a merged notes/tasks answer
/// (v1 `Federation`, types.ts at 7d6028d): which machine
/// each id came from and which were left out. Only present
/// when `machine` was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Federation {
    /// Per-machine contributions, daemon order.
    pub sections: Vec<FederationSection>,
    /// Machines left out of the merged read.
    pub skipped: Vec<FederationSkipped>,
    /// The daemon's own footer sentence, when it sends one.
    pub footer: Option<String>,
}

/// Parses a result's `federation` block; absent or
/// unreadable is `None` (a local-only answer), never an
/// invented merge. Sections naming no canonical machine
/// drop; blank ids drop.
pub fn parse_federation(result: &Value) -> Option<Federation> {
    let block = result.get("federation")?;
    let sections = block
        .get("sections")?
        .as_array()?
        .iter()
        .filter_map(|section| {
            Some(FederationSection {
                machine_id: canonical_id(str_field(section, "machine_id"))?,
                machine_name: str_field(section, "machine_name").to_owned(),
                is_self: bool_field(section, "is_self"),
                ids: section
                    .get("ids")
                    .and_then(Value::as_array)
                    .map(|ids| {
                        ids.iter()
                            .filter_map(Value::as_str)
                            .filter(|id| !id.is_empty())
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default(),
            })
        })
        .collect();
    let skipped = block
        .get("skipped")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let name = str_field(row, "machine_name");
                    (!name.is_empty()).then(|| FederationSkipped {
                        machine_name: name.to_owned(),
                        reason: str_field(row, "reason").to_owned(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let footer = block
        .get("footer")
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned);
    Some(Federation {
        sections,
        skipped,
        footer,
    })
}

/// Item owners from a merged read (v1 `recordFederation`):
/// `(item id, machine id, machine name)` for every id a
/// non-self section contributed; this machine's ids are
/// not tracked (they are written as always).
pub fn federation_owners(federation: &Federation) -> Vec<(String, String, String)> {
    federation
        .sections
        .iter()
        .filter(|section| !section.is_self)
        .flat_map(|section| {
            section.ids.iter().map(|id| {
                (
                    id.clone(),
                    section.machine_id.clone(),
                    section.machine_name.clone(),
                )
            })
        })
        .collect()
}

/// The footer to show for a merged read (v1 `footerOf` +
/// `federationFooter`, sharedState.ts): the daemon's own
/// text, else "satyamas offline; its tasks are not
/// included." built from the skipped rows. `None` when
/// nothing was left out.
pub fn federation_footer(federation: &Federation, noun: &str) -> Option<String> {
    if let Some(footer) = &federation.footer {
        return Some(footer.clone());
    }
    if federation.skipped.is_empty() {
        return None;
    }
    let list = federation
        .skipped
        .iter()
        .map(|item| {
            let word = match item.reason.as_str() {
                "offline" => "offline",
                "paused" => "paused",
                "unsupported" => "needs a newer Koko",
                "refused" => "has sharing turned off",
                "timed_out" => "did not answer in time",
                _ => "could not be read",
            };
            format!("{} {word}", item.machine_name)
        })
        .collect::<Vec<_>>()
        .join(", ");
    let pronoun = if federation.skipped.len() == 1 {
        "its"
    } else {
        "their"
    };
    Some(format!("{list}; {pronoun} {noun} are not included."))
}

/// The sidebar footer line (v1 `footerText`,
/// machines/format.ts): "4 machines · 1 offline ·
/// 1 paused", plus "· 2 waiting" while the outbox
/// holds work. A paused machine is on purpose, so it
/// is not "offline". `rows` is (offline, paused) per
/// machine; every row here is a network member, so
/// v1's saved-only (`member: false`) exclusion has
/// no row to exclude.
pub fn machines_footer_text(rows: &[(bool, bool)], waiting: u64) -> String {
    let paused = rows.iter().filter(|(_, paused)| *paused).count();
    let offline = rows
        .iter()
        .filter(|(offline, paused)| *offline && !paused)
        .count();
    let mut parts = vec![format!("{} machines", rows.len())];
    if offline > 0 {
        parts.push(format!("{offline} offline"));
    }
    if paused > 0 {
        parts.push(format!("{paused} paused"));
    }
    if waiting > 0 {
        parts.push(format!("{waiting} waiting"));
    }
    parts.join(" · ")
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
    /// `network.remove` (v1 `RemoveDialog`): the member
    /// leaves the network everywhere.
    Remove {
        /// Machine to remove.
        machine_id: String,
        /// "This machine might be lost or stolen": every
        /// machine drops the keys/tokens it gave it.
        stolen: bool,
        /// Other members ticked under "Also remove
        /// machines it added", daemon order.
        also_remove: Vec<String>,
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
    /// `network.update_all {}`: "Update all machines"
    /// (v1 `updateAllMachines`); answers
    /// `NetworkUpdateAllResult`, not a status.
    UpdateAll,
    /// `daemon_update.run {}` on one machine (v1
    /// `retryMachineUpdate`): the failed row's Retry,
    /// routed to that machine's own connection (relay
    /// for a member, local for this machine).
    RetryUpdate {
        /// Machine whose update retries.
        machine_id: String,
    },
    /// `network.doctor {machine_id: null}`: "Check the
    /// network" / Run check (v1 Machines > Your network);
    /// answers a `DoctorReport`, not a status.
    Doctor,
    /// `outbox.list {}`: work waiting for another machine
    /// (v1 `loadOutbox` on pane entry); answers `{items[]}`.
    /// A silent read: failure paints nothing (v1 catch).
    OutboxList,
    /// `outbox.retry {id}`: send stuck work again; answers
    /// the item, then the list is re-read (v1).
    OutboxRetry {
        /// Outbox item id.
        id: String,
    },
    /// `outbox.cancel {id}`: drop queued work; answers the
    /// item, then the list is re-read (v1).
    OutboxCancel {
        /// Outbox item id.
        id: String,
    },
    /// `clipboard.status {}`: whether this machine shares
    /// its clipboard automatically (v1 `readClipboardAuto`
    /// on Machines pane entry); answers `ClipboardStatus`.
    /// A silent read: failure reads as off (v1 catch).
    ClipboardStatus,
    /// `network.allow.set` capability `clipboard_auto`:
    /// turn automatic clipboard sharing on/off for this
    /// machine (v1 `setClipboardAuto`); answers a
    /// `MachineCard`, not a status.
    SetClipboardAuto {
        /// This machine's id (v1 passes the local member).
        machine_id: String,
        /// New allowed state.
        allowed: bool,
    },
    /// `clipboard.set {machine, text}`: put this machine's
    /// clipboard text on another machine (v1
    /// `sendClipboardTo`; the local daemon relays).
    /// `name` only words the settle notice.
    ClipboardSend {
        /// Target machine id.
        machine_id: String,
        /// Target display name.
        name: String,
        /// Clipboard text read locally before queueing.
        text: String,
    },
    /// `clipboard.get {machine}`: read another machine's
    /// clipboard text (v1 `readClipboardFrom` / Paste
    /// from…). `name` only words the settle notice.
    ClipboardPaste {
        /// Source machine id.
        machine_id: String,
        /// Source display name.
        name: String,
        /// Terminal session the text pastes into (v1
        /// terminal Paste from…); `None` inserts at the
        /// composer draft selection instead.
        terminal_id: Option<String>,
    },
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
            Self::UpdateAll => "network.update_all",
            Self::RetryUpdate { .. } => "daemon_update.run",
            Self::Doctor => "network.doctor",
            Self::OutboxList => "outbox.list",
            Self::OutboxRetry { .. } => "outbox.retry",
            Self::OutboxCancel { .. } => "outbox.cancel",
            Self::ClipboardStatus => "clipboard.status",
            Self::SetClipboardAuto { .. } => "network.allow.set",
            Self::ClipboardSend { .. } => "clipboard.set",
            Self::ClipboardPaste { .. } => "clipboard.get",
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
            Self::Remove {
                machine_id,
                stolen,
                also_remove,
            } => json!({
                "machine_id": machine_id,
                "stolen": stolen,
                "also_remove": also_remove,
            }),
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
            Self::Doctor => json!({ "machine_id": null }),
            Self::OutboxList
            | Self::ClipboardStatus
            | Self::UpdateAll
            | Self::RetryUpdate { .. } => json!({}),
            Self::OutboxRetry { id } | Self::OutboxCancel { id } => json!({ "id": id }),
            Self::SetClipboardAuto {
                machine_id,
                allowed,
            } => json!({
                "machine_id": machine_id,
                "capability": "clipboard_auto",
                "allowed": allowed,
            }),
            Self::ClipboardSend {
                machine_id, text, ..
            } => json!({ "machine": machine_id, "text": text }),
            Self::ClipboardPaste { machine_id, .. } => {
                json!({ "machine": machine_id })
            }
        }
    }

    /// A write the UI busy-guards until its settle; a refresh
    /// never blocks (or is blocked by) the page.
    pub fn is_mutation(&self) -> bool {
        !matches!(
            self,
            Self::Refresh | Self::OutboxList | Self::ClipboardStatus
        )
    }
}

/// One `network.doctor` check (v1 `DoctorCheck`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorCheck {
    /// Stable id, e.g. `tailscale.running`.
    pub id: String,
    /// Raw status: pass / warn / fail (anything else reads
    /// as fail, v1 `doctorRows` tone fold).
    pub status: String,
    /// What was checked, in the daemon's words.
    pub title: String,
    /// What to do next; empty on a pass (v1 paints none).
    pub next_step: String,
    /// The peer a per-machine check is about.
    pub machine_id: Option<String>,
}

/// Parsed `network.doctor` answer (v1 `DoctorReport`;
/// `generated_at` is not painted, so not kept).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorReport {
    /// Checks in daemon order; rows sort fail/warn/pass.
    pub checks: Vec<DoctorCheck>,
}

/// One queued piece of work for another machine (v1
/// `OutboxItem` subset the Outbox section paints; the
/// payload is folded to the recoverable edit text only,
/// never kept whole).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboxItem {
    /// Item id (canonical).
    pub id: String,
    /// Machine the work is for.
    pub target: String,
    /// Raw kind (`thread_send`, `item_edit`, …).
    pub kind: String,
    /// Raw state: queued/sending/delivered/failed/expired/
    /// cancelled.
    pub state: String,
    /// Delivery attempts so far.
    pub attempts: u64,
    /// Why it last failed, when reported.
    pub last_error: Option<String>,
    /// Recoverable note/task edit text (v1
    /// `pendingEditText`), for the Copy edit button.
    pub edit_text: Option<String>,
}

/// Parsed `network.update_all` answer (v1
/// `NetworkUpdateAllResult`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UpdateAllResult {
    /// Machines the daemon started updating, daemon order.
    pub started: Vec<String>,
    /// Machines it skipped, with its reason, daemon order.
    pub skipped: Vec<UpdateSkipped>,
}

/// One skipped machine in an update-all answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateSkipped {
    /// Machine id (canonical).
    pub machine_id: String,
    /// The daemon's reason, verbatim.
    pub reason: String,
}

/// What a settled machines call carries back.
#[derive(Debug, Clone, PartialEq)]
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
    /// A `network.doctor` report; stays on the page until
    /// the next check (v1).
    Doctor(Box<DoctorReport>),
    /// The `outbox.list` items, daemon order.
    Outbox(Vec<OutboxItem>),
    /// The item `outbox.retry`/`outbox.cancel` answered;
    /// the fold re-reads the list (v1 `loadOutbox`).
    OutboxSettled(Box<OutboxItem>),
    /// `clipboard.status`'s `auto`: this machine shares
    /// its clipboard automatically (v1 switch state).
    ClipboardAuto(bool),
    /// `network.allow.set` answered (a `MachineCard` the
    /// pane does not paint); the switch flips to the
    /// action's `allowed` only now (v1 `then(setOn)`).
    ClipboardAutoSettled,
    /// `clipboard.set` answered (v1 `ClipboardSetResult`):
    /// where the text landed (`system`/`buffer`) + bytes.
    ClipboardSent {
        /// `stored` word, verbatim.
        stored: String,
        /// `bytes` the daemon reports.
        bytes: u64,
    },
    /// `clipboard.get` answered: the source's text
    /// (empty = nothing to paste, v1).
    ClipboardText(String),
    /// `network.update_all` answered; accepted into the
    /// update run (v1 `updateRuns.accept`).
    UpdateAll(Box<UpdateAllResult>),
    /// `daemon_update.run` answered with that machine's
    /// fresh report; reconciled into the run (v1
    /// `retryMachineUpdate`).
    RetryUpdate(Box<crate::update_run::DaemonUpdate>),
}

/// A host name as people say it (v1 `shortMachineName`,
/// forkMachine.ts at 7d6028d): "Treshnandas-Macbook.local"
/// -> "Treshnandas-Macbook", tailnet suffix dropped too.
pub fn short_machine_name(name: &str) -> String {
    let trimmed = name.trim();
    let lower = trimmed.to_lowercase();
    // `\.[a-z0-9-]+\.ts\.net$` (case-insensitive).
    if let Some(stripped) = lower.strip_suffix(".ts.net")
        && let Some(dot) = stripped.rfind('.')
    {
        let label = &stripped[dot + 1..];
        if !label.is_empty() && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            // Slice by the ASCII tail length, not the
            // lowercased index (case folding can move
            // byte offsets in the head).
            let tail = label.len() + ".ts.net".len() + 1;
            return trimmed[..trimmed.len() - tail].to_owned();
        }
    }
    for suffix in [".local", ".lan", ".home", ".localdomain"] {
        if lower.ends_with(suffix) {
            return trimmed[..trimmed.len() - suffix.len()].to_owned();
        }
    }
    trimmed.to_owned()
}

/// A name a provider or installer made up (v1
/// `looksGeneratedName`): `srv1544252`, `VM-3-60-ubuntu`,
/// `ip-10-0-0-1`, `3f9a1c07`, rather than one a person
/// chose. Drives the "Name your machines" hint.
pub fn looks_generated_name(name: &str) -> bool {
    let short = short_machine_name(name);
    let short = short.split('.').next().unwrap_or_default();
    if short.is_empty() {
        return false;
    }
    if short.chars().all(|c| c.is_ascii_digit()) {
        return true;
    }
    if short.len() >= 6
        && short.chars().all(|c| c.is_ascii_hexdigit())
        && short.chars().any(|c| c.is_ascii_digit())
    {
        return true;
    }
    let lower = short.to_lowercase();
    const PREFIXES: [&str; 14] = [
        "vm", "ip", "srv", "vps", "ec2", "instance", "host", "server", "node", "ubuntu", "debian",
        "centos", "lin", "win",
    ];
    // `^(?:vm|ip|...) [-_]? \d`
    let prefixed = PREFIXES.iter().any(|prefix| {
        lower.strip_prefix(prefix).is_some_and(|rest| {
            let rest = rest.strip_prefix(['-', '_']).unwrap_or(rest);
            rest.starts_with(|c: char| c.is_ascii_digit())
        })
    });
    if prefixed {
        return true;
    }
    // `^(?:ubuntu|debian|centos)-s-`
    if ["ubuntu-s-", "debian-s-", "centos-s-"]
        .iter()
        .any(|prefix| lower.starts_with(prefix))
    {
        return true;
    }
    // `\d{5,}` anywhere.
    let mut run = 0usize;
    for c in short.chars() {
        run = if c.is_ascii_digit() { run + 1 } else { 0 };
        if run >= 5 {
            return true;
        }
    }
    false
}

/// The name to show (v1 `friendlyMachineName`): its own
/// short name, except a generated-looking one yields to a
/// different, human Tailscale name.
pub fn friendly_machine_name(name: &str, ts_name: Option<&str>) -> String {
    let own = short_machine_name(name);
    let ts = short_machine_name(ts_name.unwrap_or_default());
    let ts = ts.split('.').next().unwrap_or_default();
    if !own.is_empty()
        && !ts.is_empty()
        && looks_generated_name(&own)
        && !looks_generated_name(ts)
        && !ts.eq_ignore_ascii_case(&own)
    {
        return ts.to_owned();
    }
    own
}

/// One SSH destination (v1 `parseSshTarget`): the
/// target ssh itself wants, plus an optional port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshTarget {
    /// `user@host`, `host`, or `user@[ipv6]`.
    pub target: String,
    /// SSH port, when spelled `host:port`.
    pub port: Option<u16>,
}

fn ssh_part_ok(part: &str) -> bool {
    let mut chars = part.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
        && part
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
}

/// Parse an SSH machine as typed (v1 `parseSshTarget`,
/// rule for rule): `ssh://` and trailing slashes drop,
/// bracketed IPv6 with optional user/port, `host:port`,
/// else letters/digits/dots/dashes/underscores only.
pub fn parse_ssh_target(input: &str) -> Result<SshTarget, String> {
    let mut target = input.trim().strip_prefix("ssh://").unwrap_or(input.trim());
    while let Some(stripped) = target.strip_suffix('/') {
        target = stripped;
    }
    if target.is_empty() {
        return Err("Enter the machine as user@host".to_owned());
    }
    if target.contains('[') || target.contains(']') {
        let (user, rest) = match target.split_once("@[") {
            Some((user, rest)) => (Some(user), rest),
            None => (None, target.strip_prefix('[').unwrap_or(target)),
        };
        let Some((addr, tail)) = rest.split_once(']') else {
            return Err(
                "Enter the machine as user@host, or user@[ipv6-address] for an IPv6 literal"
                    .to_owned(),
            );
        };
        if addr.parse::<std::net::Ipv6Addr>().is_err()
            || user.is_some_and(|user| !ssh_part_ok(user))
        {
            return Err(
                "Enter the machine as user@host, or user@[ipv6-address] for an IPv6 literal"
                    .to_owned(),
            );
        }
        let port = if tail.is_empty() {
            None
        } else if let Some(digits) = tail.strip_prefix(':') {
            match digits.parse::<u16>() {
                Ok(port) if port >= 1 => Some(port),
                _ => return Err("Enter an SSH port between 1 and 65535".to_owned()),
            }
        } else {
            return Err(
                "Enter the machine as user@host, or user@[ipv6-address] for an IPv6 literal"
                    .to_owned(),
            );
        };
        return Ok(SshTarget {
            target: match user {
                Some(user) => format!("{user}@[{}]", addr.to_lowercase()),
                None => format!("[{}]", addr.to_lowercase()),
            },
            port,
        });
    }
    let mut host = target;
    let mut port = None;
    if let Some((head, digits)) = target.rsplit_once(':')
        && !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit())
    {
        match digits.parse::<u16>() {
            Ok(value) if value >= 1 => {
                host = head;
                port = Some(value);
            }
            _ => return Err("Enter an SSH port between 1 and 65535".to_owned()),
        }
    }
    let parts: Vec<&str> = host.split('@').collect();
    if host.is_empty() || parts.len() > 2 || !parts.iter().all(|part| ssh_part_ok(part)) {
        return Err(
            "Enter the machine as user@host, using only letters, digits, dots, dashes and underscores"
                .to_owned(),
        );
    }
    Ok(SshTarget {
        target: host.to_owned(),
        port,
    })
}

/// One route object as a saved SSH route, or `None`:
/// both user and host must be named and well-formed
/// (the `parse_ssh_target` part rules), a spelled
/// port must be 1..=65535, and a discovery-marked
/// entry never counts however it is shaped.
fn ssh_route_of(route: &Value) -> Option<SshRoute> {
    if !route.is_object() {
        return None;
    }
    let marked_discovery = ["kind", "type", "source", "origin"]
        .iter()
        .any(|key| str_field(route, key).eq_ignore_ascii_case("discovery"))
        || route.get("discovery").and_then(Value::as_bool) == Some(true)
        || route.get("saved").and_then(Value::as_bool) == Some(false);
    if marked_discovery {
        return None;
    }
    let user = str_field(route, "user").trim();
    let host = str_field(route, "host").trim();
    if !ssh_part_ok(user) {
        return None;
    }
    let host = host
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(host);
    if !ssh_part_ok(host) && host.parse::<std::net::Ipv6Addr>().is_err() {
        return None;
    }
    let port = match route.get("port") {
        None | Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_u64()
                .and_then(|port| u16::try_from(port).ok())
                .filter(|port| *port >= 1)?,
        ),
    };
    Some(SshRoute {
        user: user.to_owned(),
        host: host.to_owned(),
        port,
    })
}

/// A member's saved SSH route (v1 EditorAction gate):
/// an `ssh_route`/`ssh` object naming user+host, or
/// the first `routes[]` entry of kind `ssh` that
/// does. A discovery hint (a hint line, a found
/// machine, a route naming neither) yields `None`,
/// so the remote folder is never offered off one.
pub fn saved_ssh_route(member: &Value) -> Option<SshRoute> {
    for key in ["ssh_route", "ssh"] {
        if let Some(route) = member.get(key).and_then(ssh_route_of) {
            return Some(route);
        }
    }
    member
        .get("routes")
        .and_then(Value::as_array)?
        .iter()
        .filter(|route| {
            ["kind", "type"]
                .iter()
                .any(|key| str_field(route, key).eq_ignore_ascii_case("ssh"))
        })
        .find_map(ssh_route_of)
}

/// Why an ssh run failed, in words (v1 `explain` in
/// environments/ssh.ts, word for word): a port that never
/// connected and a handshake that stalled after connecting
/// read differently and name host + port.
pub fn explain_ssh_failure(target: &str, code: Option<i32>, stderr: &str) -> String {
    let host = target.rsplit('@').next().unwrap_or(target);
    let detail = stderr.trim();
    let lower = detail.to_lowercase();
    if (lower.contains("sh") && (lower.contains("not found") || lower.contains("not recognized")))
        || lower.contains("not recognized")
    {
        // v1: /sh.*(not found|not recognized)|not recognized.*sh/i
        let sh_arm = detail.lines().any(|line| {
            let line = line.to_lowercase();
            match line.find("sh") {
                Some(at) => {
                    let rest = &line[at..];
                    rest.contains("not found") || rest.contains("not recognized")
                }
                None => false,
            }
        });
        let recognized_arm = detail.lines().any(|line| {
            let line = line.to_lowercase();
            line.find("not recognized")
                .is_some_and(|at| line[at..].contains("sh"))
        });
        if sh_arm || recognized_arm {
            return "This SSH account uses a Windows shell. Install Koko from a release archive after verifying its detached signature with a separately trusted key, configure a persistent Windows service, then add its pairing invitation. Automatic Windows SSH installation is not supported.".to_owned();
        }
    }
    // `ssh: connect to host H port P: reason`
    if let Some(rest) = detail.split("connect to host ").nth(1)
        && let Some((connect_host, rest)) = rest.split_once(" port ")
        && let Some((port, reason)) = rest.split_once(": ")
        && !port.is_empty()
        && port.chars().all(|c| c.is_ascii_digit())
    {
        let reason_lower = reason.to_lowercase();
        if reason_lower.contains("timed out")
            || reason_lower.contains("no route to host")
            || reason_lower.contains("network is unreachable")
        {
            return format!(
                "{connect_host} port {port} never answered. Check the address, and that no firewall or security group blocks that port"
            );
        }
        if reason_lower.contains("refused") {
            return format!(
                "{connect_host} refused the connection on port {port}. Check that SSH runs there and listens on that port"
            );
        }
    }
    if lower.contains("timed out during banner exchange") {
        return format!(
            "{target} accepted the connection, but its SSH service did not answer in time. The service may be down or overloaded"
        );
    }
    if lower.contains("kex_exchange_identification")
        || lower.contains("connection reset by")
        || detail.lines().any(|line| {
            line.contains("Connection closed by ")
                && line.rsplit(" port ").next().is_some_and(|tail| {
                    !tail.trim().is_empty() && tail.trim().chars().all(|c| c.is_ascii_digit())
                })
        })
    {
        return format!(
            "{target} closed the connection before SSH could start. Its SSH service may be restarting, or it does not accept this address"
        );
    }
    if detail.contains("Permission denied") {
        return format!(
            "SSH could not sign in to {target} without a password. Copy your key there with `ssh-copy-id {target}` or load it in ssh-agent, then try again"
        );
    }
    if detail.contains("Could not resolve hostname") || detail.contains("Name or service not known")
    {
        return format!("Unable to resolve {host}. Check the address");
    }
    if detail.contains("REVOKED HOST KEY") {
        return format!("The SSH host key for {host} is revoked. Koko will not connect to it");
    }
    if detail.contains("REMOTE HOST IDENTIFICATION HAS CHANGED") {
        return format!(
            "The SSH host key for {host} changed. Check the machine, then add it over SSH to compare fingerprints"
        );
    }
    if detail.contains("Host key verification failed") {
        return format!(
            "Koko has not trusted the SSH host key for {host} yet. Add the machine over SSH to check its fingerprint"
        );
    }
    if detail.contains("Connection refused")
        || detail.contains("timed out")
        || detail.contains("No route to host")
    {
        return format!(
            "Unable to reach {target} over SSH. Check that the machine is on and its SSH port is open"
        );
    }
    let last = detail
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .map(str::trim)
        .unwrap_or_default();
    if code == Some(255) {
        return if last.is_empty() {
            format!("SSH to {target} failed")
        } else {
            format!("SSH to {target} failed: {last}")
        };
    }
    if last.is_empty() {
        return match code {
            None => format!("The command on {target} was killed by a signal"),
            Some(code) => {
                format!("The command on {target} exited with status {code} and no output")
            }
        };
    }
    format!("{target}: {last}")
}

/// Whether `version` is older than `latest` (v1
/// `isBehind`, machinesModel): numeric parts only; a
/// missing/odd version is never behind.
pub fn is_behind(version: Option<&str>, latest: Option<&str>) -> bool {
    let parse = |v: Option<&str>| -> Option<Vec<i64>> {
        let v = v?;
        let head = v.split('-').next().unwrap_or_default();
        // v1 parseInt per part: leading digits, NaN odd.
        head.split('.')
            .map(|part| {
                let digits: String = part
                    .trim_start()
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '-')
                    .collect();
                digits.parse::<i64>().ok()
            })
            .collect()
    };
    let (Some(a), Some(b)) = (parse(version), parse(latest)) else {
        return false;
    };
    if a.is_empty() || b.is_empty() {
        return false;
    }
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (
            a.get(i).copied().unwrap_or(0),
            b.get(i).copied().unwrap_or(0),
        );
        if x != y {
            return x < y;
        }
    }
    false
}

/// Parses a `network.update_all` answer. No started/
/// skipped lists is unreadable, not "nothing updated".
pub fn parse_update_all(result: &Value) -> Result<MachineOutcome, String> {
    let (Some(started), Some(skipped)) = (
        result.get("started").and_then(Value::as_array),
        result.get("skipped").and_then(Value::as_array),
    ) else {
        return Err("The daemon returned no update result.".to_owned());
    };
    let mut seen = HashSet::new();
    let started = started
        .iter()
        .filter_map(|id| id.as_str().and_then(canonical_id))
        .filter(|id| seen.insert(id.clone()))
        .collect();
    let skipped = skipped
        .iter()
        .filter_map(|item| {
            let machine_id = canonical_id(str_field(item, "machine_id"))?;
            if !seen.insert(machine_id.clone()) {
                return None;
            }
            Some(UpdateSkipped {
                machine_id,
                reason: str_field(item, "reason").to_owned(),
            })
        })
        .collect();
    Ok(MachineOutcome::UpdateAll(Box::new(UpdateAllResult {
        started,
        skipped,
    })))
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
    if status.contains("unpaired") {
        ("Unpaired", false)
    } else if status.contains("offline") || status.contains("away") {
        ("Offline", false)
    } else if status.contains("paused") {
        ("Paused", false)
    } else if status.contains("link") {
        ("Link down", false)
    } else {
        ("Online", true)
    }
}

/// Reachable at least this share of the last week counts
/// as always on (v1 `ALWAYS_ON_RATIO`).
pub const ALWAYS_ON_RATIO: f64 = 0.9;

/// Whether a machine being set up may borrow from the
/// sharing machine (v1 `lenderUsable`): the daemon's
/// word, else only an always-on one.
pub fn lender_usable(said: Option<bool>, online_ratio: Option<f64>) -> bool {
    said.unwrap_or_else(|| online_ratio.unwrap_or(0.0) >= ALWAYS_ON_RATIO)
}

/// The machine whose sign-ins the others can use (v1
/// `Sharing`, from `login.broker.status`).
#[derive(Debug, Clone, PartialEq)]
pub struct Sharing {
    /// Lending machine id.
    pub machine_id: String,
    /// Lending machine name.
    pub machine: String,
    /// A machine being set up may borrow from it;
    /// existing borrowers keep borrowing either way.
    pub usable: bool,
    /// The daemon's sentence for why it is not usable.
    pub reason: Option<String>,
}

/// One machine "Shared sign-ins" can pick (v1
/// `LenderOption`, `login.broker.status` `lenders`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LenderOption {
    /// Candidate machine id.
    pub machine_id: String,
    /// Candidate machine name.
    pub name: String,
    /// It can share now (or already is the lender).
    pub can_share: bool,
    /// Why it cannot, when the daemon says.
    pub reason: Option<String>,
}

/// Parsed `login.broker.status` (v1 `sharingFrom` /
/// `lendersByKind` / `lenderOptions`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BrokerStatus {
    /// Network-wide lender; `None` = nobody shares.
    pub sharing: Option<Sharing>,
    /// Per-agent lenders (`lenders_by_kind`); `None`
    /// from a daemon that lends every agent from one
    /// machine. A kind missing from the list has no
    /// lender: each machine signs in itself.
    pub lenders_by_kind: Option<Vec<(String, Option<Sharing>)>>,
    /// Pickable lenders (`lenders`); `None` from older
    /// daemons, which fall back to online members
    /// carrying the sharing feature.
    pub options: Option<Vec<LenderOption>>,
}

impl BrokerStatus {
    /// The machine that lends `kind`'s sign-ins (v1
    /// `lenderOf`): its own lender, else the one for
    /// every agent.
    pub fn lender_of(&self, kind: &str) -> Option<&Sharing> {
        match &self.lenders_by_kind {
            Some(lenders) => lenders
                .iter()
                .find(|(k, _)| k == kind)
                .and_then(|(_, lender)| lender.as_ref()),
            None => self.sharing.as_ref(),
        }
    }
}

/// One lender entry (`broker` / `lenders_by_kind[kind]`)
/// as a `Sharing`; members are `(id, name, ratio)`.
fn sharing_entry(
    entry: Option<&Value>,
    verdict: Option<&Value>,
    members: &[(String, String, Option<f64>)],
) -> Option<Sharing> {
    let entry = entry?;
    let machine_id = entry.get("machine_id").and_then(Value::as_str)?;
    if machine_id.is_empty() {
        return None;
    }
    let member = members.iter().find(|(id, _, _)| id == machine_id);
    let name = entry
        .get("name")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .or_else(|| member.map(|(_, name, _)| name.clone()))
        .unwrap_or_else(|| "your other machine".to_owned());
    // Per-kind entries carry their own verdict; the
    // network-wide one rides `lender` beside `broker`.
    let said = entry
        .get("usable_for_new")
        .and_then(Value::as_bool)
        .or_else(|| {
            verdict
                .and_then(|v| v.get("usable_for_new"))
                .and_then(Value::as_bool)
        });
    let reason = entry
        .get("reason")
        .and_then(Value::as_str)
        .filter(|reason| !reason.is_empty())
        .or_else(|| {
            verdict
                .and_then(|v| v.get("reason"))
                .and_then(Value::as_str)
                .filter(|reason| !reason.is_empty())
        })
        .map(str::to_owned);
    Some(Sharing {
        machine_id: machine_id.to_owned(),
        machine: name,
        usable: lender_usable(said, member.and_then(|(_, _, ratio)| *ratio)),
        reason,
    })
}

/// Parses `login.broker.status`; members are
/// `(id, name, online_ratio_7d)` from `network.status`.
/// Anything unreadable reads as nobody sharing, never
/// an invented lender.
pub fn parse_broker_status(
    result: &Value,
    members: &[(String, String, Option<f64>)],
) -> BrokerStatus {
    let sharing = sharing_entry(result.get("broker"), result.get("lender"), members);
    let lenders_by_kind = result
        .get("lenders_by_kind")
        .and_then(Value::as_object)
        .map(|map| {
            map.iter()
                .map(|(kind, entry)| (kind.clone(), sharing_entry(Some(entry), None, members)))
                .collect()
        });
    let options = result.get("lenders").and_then(Value::as_array).map(|rows| {
        rows.iter()
            .filter(|row| bool_field(row, "supported") || bool_field(row, "is_lender"))
            .filter_map(|row| {
                let machine_id = canonical_id(str_field(row, "machine_id"))?;
                Some(LenderOption {
                    machine_id,
                    name: str_field(row, "name").to_owned(),
                    can_share: bool_field(row, "can_share") || bool_field(row, "is_lender"),
                    reason: row
                        .get("reason")
                        .and_then(Value::as_str)
                        .filter(|reason| !reason.is_empty())
                        .map(str::to_owned),
                })
            })
            .collect()
    });
    BrokerStatus {
        sharing,
        lenders_by_kind,
        options,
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
            let ts_name = {
                let ts = str_field(member, "ts_name").trim();
                (!ts.is_empty()).then(|| ts.to_owned())
            };
            // v1 row name: `friendlyMachineName(name,
            // tsName) || name` (machines.ts), then card
            // `shortMachineName(row.name) || row.name`.
            let friendly = friendly_machine_name(name, ts_name.as_deref());
            let name = if friendly.is_empty() {
                name.to_owned()
            } else {
                friendly
            };
            let version = {
                let v = str_field(member, "version").trim();
                (!v.is_empty()).then(|| v.to_owned())
            };
            let spec = spec_line(member, "Running Koko");
            let update = member
                .get("update")
                .and_then(crate::update_run::parse_daemon_update);
            let update_progress = member
                .get("features")
                .and_then(Value::as_array)
                .is_some_and(|features| {
                    features
                        .iter()
                        .any(|feature| feature.as_str() == Some("update.progress.v1"))
                });
            Some(MachineRow {
                name: if name.is_empty() && local {
                    "This computer".to_owned()
                } else if name.is_empty() {
                    id.clone()
                } else {
                    name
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
                version,
                ts_name,
                update,
                update_progress,
                online_ratio_7d: member
                    .get("online_ratio_7d")
                    .and_then(Value::as_f64)
                    .filter(|ratio| ratio.is_finite()),
                ssh_route: saved_ssh_route(member),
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
                    // v1 desc: [os, ts_name, Version v].
                    let mut parts: Vec<String> = Vec::new();
                    for key in ["os", "ts_name"] {
                        let part = str_field(entry, key).trim();
                        if !part.is_empty() {
                            parts.push(part.to_owned());
                        }
                    }
                    let version = str_field(entry, "version").trim();
                    if !version.is_empty() {
                        parts.push(format!("Version {version}"));
                    }
                    Some(FoundRow {
                        name: if name.is_empty() {
                            id.clone()
                        } else {
                            name.to_owned()
                        },
                        detail: if parts.is_empty() {
                            "Running Koko".to_owned()
                        } else {
                            parts.join(" · ")
                        },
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
        outbox_queued: result
            .pointer("/outbox/queued")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        tailscale: tailscale.filter(|ts| ts.is_object()).map(|ts| {
            let text = |key: &str| {
                let value = str_field(ts, key).trim();
                (!value.is_empty()).then(|| value.to_owned())
            };
            TailscaleState {
                installed: bool_field(ts, "installed"),
                running: bool_field(ts, "running"),
                issue: text("issue"),
                detail: text("detail"),
            }
        }),
    })
}

/// A `network.changed` push (v1 `applyNetworkChanged` +
/// `isNetworkStatus`): the whole status rides the
/// notification and is shown as-is, no `network.status`
/// re-read (which would tick daemon discovery as if
/// Machines were open). `None` for a payload that is no
/// status (an older daemon sends `{}`): the caller
/// re-reads then. The gate is v1's exactly: `enabled`
/// boolean, `members` array, `self_machine.machine_id`
/// string.
pub fn parse_network_changed(params: &Value) -> Option<NetworkStatus> {
    let is_status = params.get("enabled").is_some_and(Value::is_boolean)
        && params.get("members").is_some_and(Value::is_array)
        && params
            .pointer("/self_machine/machine_id")
            .is_some_and(Value::is_string);
    is_status.then(|| parse_status(params).ok()).flatten()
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

/// Parses a `network.doctor` answer. No `checks` list is
/// unreadable, not an all-passed report.
pub fn parse_doctor(result: &Value) -> Result<MachineOutcome, String> {
    let Some(checks) = result.get("checks").and_then(Value::as_array) else {
        return Err("The daemon returned no network check.".to_owned());
    };
    let checks = checks
        .iter()
        .map(|check| DoctorCheck {
            id: str_field(check, "id").to_owned(),
            status: str_field(check, "status").to_owned(),
            title: str_field(check, "title").to_owned(),
            next_step: str_field(check, "next_step").to_owned(),
            machine_id: check
                .get("machine_id")
                .and_then(Value::as_str)
                .and_then(canonical_id),
        })
        .collect();
    Ok(MachineOutcome::Doctor(Box::new(DoctorReport { checks })))
}

/// Recoverable edit text off an `item_edit` payload (v1
/// `pendingEditText`): labelled fields, then the body.
fn pending_edit_text(item: &Value) -> Option<String> {
    if str_field(item, "kind") != "item_edit" {
        return None;
    }
    let params = item.get("payload")?.get("params")?;
    let mut fields: Vec<String> = Vec::new();
    for (key, label) in [
        ("title", "Title"),
        ("status", "Status"),
        ("priority", "Priority"),
        ("category", "Category"),
    ] {
        if let Some(value) = params.get(key) {
            // v1 interpolates the raw value; strings paint
            // bare, the rest as their JSON spelling.
            let text = value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned);
            fields.push(format!("{label}: {text}"));
        }
    }
    if bool_field(params, "clear_category") {
        fields.push("Remove category".to_owned());
    }
    if let Some(body) = params.get("body").and_then(Value::as_str) {
        fields.push(body.to_owned());
    }
    Some(fields.join("\n\n"))
}

/// One outbox item; a blank/padded id names no work and is
/// dropped, never fired back verbatim.
fn parse_outbox_item(item: &Value) -> Option<OutboxItem> {
    Some(OutboxItem {
        id: canonical_id(str_field(item, "id"))?,
        target: str_field(item, "target").to_owned(),
        kind: str_field(item, "kind").to_owned(),
        state: str_field(item, "state").to_owned(),
        attempts: item
            .get("attempts")
            .and_then(Value::as_u64)
            .unwrap_or_default(),
        last_error: item
            .get("last_error")
            .and_then(Value::as_str)
            .filter(|error| !error.is_empty())
            .map(str::to_owned),
        edit_text: pending_edit_text(item),
    })
}

/// Parses an `outbox.list` answer (`{items[]}`).
pub fn parse_outbox(result: &Value) -> Result<MachineOutcome, String> {
    let Some(items) = result.get("items").and_then(Value::as_array) else {
        return Err("The daemon returned no outbox.".to_owned());
    };
    let mut seen = HashSet::new();
    let items = items
        .iter()
        .filter_map(parse_outbox_item)
        .filter(|item| seen.insert(item.id.clone()))
        .collect();
    Ok(MachineOutcome::Outbox(items))
}

/// Parses an `outbox.retry`/`outbox.cancel` answer (the item).
pub fn parse_outbox_settled(result: &Value) -> Result<MachineOutcome, String> {
    parse_outbox_item(result)
        .map(|item| MachineOutcome::OutboxSettled(Box::new(item)))
        .ok_or_else(|| "The daemon returned no outbox item.".to_owned())
}

/// One painted doctor row (v1 `doctorRows`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorRow {
    /// Row key: `{check id}:{machine id}:{index}` (v1).
    pub id: String,
    /// pass = good, warn = warn, anything else = bad.
    pub tone: DoctorTone,
    /// Title, prefixed with the machine's name where the
    /// daemon did not already name it.
    pub title: String,
    /// What to do next; empty on a pass.
    pub next: String,
}

/// Doctor row tone (v1 `DoctorRow.tone`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoctorTone {
    /// Passed.
    Good,
    /// Warning.
    Warn,
    /// Failed (or an unknown status).
    Bad,
}

/// Failures first, then warnings, then passes; each keeps
/// the daemon's order (v1 `doctorRows`, names by machine id).
pub fn doctor_rows(report: &DoctorReport, names: &[(&str, &str)]) -> Vec<DoctorRow> {
    let mut rows: Vec<(u8, usize, DoctorRow)> = report
        .checks
        .iter()
        .enumerate()
        .map(|(index, check)| {
            let (rank, tone) = match check.status.as_str() {
                "pass" => (2, DoctorTone::Good),
                "warn" => (1, DoctorTone::Warn),
                _ => (0, DoctorTone::Bad),
            };
            let name = check.machine_id.as_deref().and_then(|id| {
                names
                    .iter()
                    .find(|(machine_id, _)| *machine_id == id)
                    .map(|(_, name)| *name)
            });
            let title = match name {
                Some(name) if !check.title.contains(name) => {
                    format!("{name}: {}", check.title)
                }
                _ => check.title.clone(),
            };
            (
                rank,
                index,
                DoctorRow {
                    id: format!(
                        "{}:{}:{index}",
                        check.id,
                        check.machine_id.as_deref().unwrap_or_default()
                    ),
                    tone,
                    title,
                    next: if check.status == "pass" {
                        String::new()
                    } else {
                        check.next_step.clone()
                    },
                },
            )
        })
        .collect();
    rows.sort_by_key(|(rank, index, _)| (*rank, *index));
    rows.into_iter().map(|(_, _, row)| row).collect()
}

/// "All 9 checks passed" / "2 of 9 checks need a look"
/// (v1 `doctorSummary`).
pub fn doctor_summary(report: &DoctorReport) -> String {
    let total = report.checks.len();
    let bad = report
        .checks
        .iter()
        .filter(|check| check.status != "pass")
        .count();
    if bad == 0 {
        format!(
            "All {total} {} passed",
            if total == 1 { "check" } else { "checks" }
        )
    } else {
        format!(
            "{bad} of {total} {} a look",
            if total == 1 {
                "check needs"
            } else {
                "checks need"
            }
        )
    }
}

/// One painted outbox row (v1 `outboxRows`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboxRow {
    /// Item id.
    pub id: String,
    /// Kind in words ("Message", "Delegated task", …).
    pub title: String,
    /// Where it stands, naming the target machine.
    pub detail: String,
    /// Failed/expired work can be sent again.
    pub can_retry: bool,
    /// Queued/failed/expired work can be dropped.
    pub can_cancel: bool,
    /// Recoverable edit text for Copy edit, when present.
    pub edit_text: Option<String>,
}

/// Work still on its way (or stuck) as rows; delivered and
/// cancelled are history, except a delivery that left a
/// note (v1 `outboxRows`, names by machine id).
pub fn outbox_rows(items: &[OutboxItem], names: &[(&str, &str)]) -> Vec<OutboxRow> {
    items
        .iter()
        .filter(|item| {
            matches!(
                item.state.as_str(),
                "queued" | "sending" | "failed" | "expired"
            ) || (item.state == "delivered" && item.last_error.is_some())
        })
        .map(|item| {
            let target = names
                .iter()
                .find(|(id, _)| *id == item.target)
                .map_or("another machine", |(_, name)| *name);
            let detail = match item.state.as_str() {
                "queued" => {
                    let tried = if item.attempts == 0 {
                        String::new()
                    } else {
                        format!(
                            " · tried {} {}",
                            item.attempts,
                            if item.attempts == 1 { "time" } else { "times" }
                        )
                    };
                    format!("Waiting for {target}{tried}")
                }
                "sending" => format!("Sending to {target}"),
                "expired" => format!("Not delivered to {target} in time"),
                "delivered" => format!(
                    "Delivered to {target} · {}",
                    item.last_error.as_deref().unwrap_or_default()
                ),
                _ => match &item.last_error {
                    Some(error) => format!("Did not reach {target}: {error}"),
                    None => format!("Did not reach {target}"),
                },
            };
            OutboxRow {
                id: item.id.clone(),
                title: match item.kind.as_str() {
                    "thread_create" => "New thread",
                    "thread_send" => "Message",
                    "delegate" => "Delegated task",
                    "files_push" => "Files",
                    "item_edit" => "Note or task edit",
                    "settings_patch" => "Settings change",
                    "secrets_put" => "Provider keys",
                    "fork" => "Fork of a thread",
                    "move" => "Move of a thread",
                    "provision" => "Project for another machine",
                    "plugin_install" => "Install plugin",
                    "skill_copy" => "Skill",
                    "schedule_report" => "Schedule result",
                    other => other,
                }
                .to_owned(),
                detail,
                can_retry: matches!(item.state.as_str(), "failed" | "expired"),
                can_cancel: matches!(item.state.as_str(), "queued" | "failed" | "expired"),
                edit_text: item.edit_text.clone(),
            }
        })
        .collect()
}

/// `follow_updates` off a raw `network.status` answer
/// ("Keep all machines on the same version"); absent or
/// non-bool on older daemons, where v1's switch stays
/// disabled — never guessed.
pub fn follow_updates(result: &Value) -> Option<bool> {
    result.get("follow_updates").and_then(Value::as_bool)
}

/// Longest text one clipboard send/paste carries
/// (v1 `MAX_CLIPBOARD_BYTES`, counted in UTF-8 bytes).
pub const MAX_CLIPBOARD_BYTES: usize = 1024 * 1024;

/// Whether this text is over the clipboard cap (v1
/// `clipboardTooLarge`).
pub fn clipboard_too_large(text: &str) -> bool {
    text.len() > MAX_CLIPBOARD_BYTES
}

/// `1.5 MiB`, `812 KiB`, `3 B` (v1 `formatBytes`).
pub fn format_bytes(bytes: u64) -> String {
    // Integer tenths, v1's one-decimal rounding.
    if bytes >= 1 << 30 {
        let tenths = (bytes * 10 + (1 << 29)) / (1 << 30);
        format!("{}.{} GiB", tenths / 10, tenths % 10)
    } else if bytes >= 1 << 20 {
        let tenths = (bytes * 10 + (1 << 19)) / (1 << 20);
        format!("{}.{} MiB", tenths / 10, tenths % 10)
    } else if bytes >= 1 << 10 {
        format!("{} KiB", (bytes + 512) / 1024)
    } else {
        format!("{bytes} B")
    }
}

/// One machine clipboard text can go to / come from
/// (v1 `SendTarget`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipboardTarget {
    /// Machine id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Answers now (online/relaying/needs-update).
    pub online: bool,
    /// Row second line (v1 `detail`).
    pub detail: String,
}

/// Machines a clipboard can be sent to (v1 `sendTargets`):
/// every other machine neither paused nor unpaired, in
/// list order; offline ones receive when they return.
/// Rows are `(id, name, online, local, paused, status)`.
pub fn clipboard_targets<'a>(
    machines: impl IntoIterator<Item = (&'a str, &'a str, bool, bool, bool, &'a str)>,
) -> Vec<ClipboardTarget> {
    machines
        .into_iter()
        .filter(|(_, _, _, local, paused, status)| {
            !local && !paused && *status != "Paused" && *status != "Unpaired"
        })
        .map(|(id, name, online, _, _, _)| ClipboardTarget {
            id: id.to_owned(),
            name: name.to_owned(),
            online,
            detail: if online {
                "Online".to_owned()
            } else {
                "Offline · sends when it returns".to_owned()
            },
        })
        .collect()
}

/// Machines Paste from… can read (v1 `clipboardSources`):
/// send targets that answer now.
pub fn clipboard_sources(targets: &[ClipboardTarget]) -> Vec<ClipboardTarget> {
    targets.iter().filter(|t| t.online).cloned().collect()
}

/// Notice after a clipboard send (v1
/// `clipboardSentNotice`): a machine with no desktop
/// session buffers the text for ten minutes.
pub fn clipboard_sent_notice(name: &str, stored: &str, bytes: u64) -> (String, String) {
    (
        format!("Sent clipboard to {name}"),
        if stored == "buffer" {
            format!(
                "{name} has no desktop session, so the text waits in Koko for 10 minutes. Paste it there with Paste from."
            )
        } else {
            format_bytes(bytes)
        },
    )
}

/// Balancing weights (v1 `MACHINE_WEIGHTS` +
/// `MACHINE_WEIGHT_LABELS`, machineBalance.ts), menu order:
/// wire value + label. Absent weight means `normal`.
pub const MACHINE_WEIGHTS: [(&str, &str); 4] = [
    ("prefer", "Prefer"),
    ("normal", "Normal"),
    ("less", "Less often"),
    ("manual", "Manual only"),
];

/// Index of a saved weight in [`MACHINE_WEIGHTS`]; an
/// absent/unknown weight reads as Normal (v1
/// `prefs.weights[id] ?? 'normal'`).
pub fn machine_weight_index(weight: Option<&str>) -> usize {
    MACHINE_WEIGHTS
        .iter()
        .position(|(wire, _)| Some(*wire) == weight)
        .unwrap_or(1)
}

/// Background-sync mode (v1 `parseBackgroundSyncMode`,
/// machines/backgroundSync.ts): Light only when the saved
/// value says so; anything else is Full, the default.
pub fn background_sync_light(saved: Option<&Value>) -> bool {
    saved.and_then(Value::as_str) == Some("light")
}

/// Balancing prefs (v1 machines/balancePrefs.ts `read`):
/// enabled only when literally true, weights kept only
/// where the value is a known weight. Returns
/// `(enabled, weights)` in saved order.
pub fn parse_balance_prefs(saved: Option<&Value>) -> (bool, Vec<(String, String)>) {
    let Some(saved) = saved else {
        return (false, Vec::new());
    };
    let enabled = saved.get("enabled").and_then(Value::as_bool) == Some(true);
    let weights = saved
        .get("weights")
        .and_then(Value::as_object)
        .map(|weights| {
            weights
                .iter()
                .filter_map(|(id, weight)| {
                    let weight = weight.as_str()?;
                    MACHINE_WEIGHTS
                        .iter()
                        .any(|(wire, _)| *wire == weight)
                        .then(|| (id.clone(), weight.to_owned()))
                })
                .collect()
        })
        .unwrap_or_default();
    (enabled, weights)
}

/// Balancing prefs as saved (v1 `save(KEY, prefs)` shape:
/// `{enabled, weights}`; Normal weights are absent, the
/// setter drops them as v1 `setMachineWeight` does).
pub fn balance_prefs_json(enabled: On, weights: &[(String, String)]) -> Value {
    let weights: serde_json::Map<String, Value> = weights
        .iter()
        .map(|(id, weight)| (id.clone(), Value::String(weight.clone())))
        .collect();
    serde_json::json!({ "enabled": enabled == On::Yes, "weights": weights })
}

/// Runs the parse leg for one settled action.
pub fn parse_outcome(action: &MachineAction, result: &Value) -> Result<MachineOutcome, String> {
    match action {
        MachineAction::ShowCode => parse_code(result),
        MachineAction::Doctor => parse_doctor(result),
        MachineAction::UpdateAll => parse_update_all(result),
        MachineAction::RetryUpdate { .. } => crate::update_run::parse_daemon_update(result)
            .map(|update| MachineOutcome::RetryUpdate(Box::new(update)))
            .ok_or_else(|| "The daemon returned no update report.".to_owned()),
        MachineAction::OutboxList => parse_outbox(result),
        MachineAction::OutboxRetry { .. } | MachineAction::OutboxCancel { .. } => {
            parse_outbox_settled(result)
        }
        MachineAction::ClipboardStatus => {
            Ok(MachineOutcome::ClipboardAuto(bool_field(result, "auto")))
        }
        MachineAction::SetClipboardAuto { .. } => Ok(MachineOutcome::ClipboardAutoSettled),
        MachineAction::ClipboardSend { .. } => Ok(MachineOutcome::ClipboardSent {
            stored: str_field(result, "stored").to_owned(),
            bytes: result.get("bytes").and_then(Value::as_u64).unwrap_or(0),
        }),
        MachineAction::ClipboardPaste { .. } => Ok(MachineOutcome::ClipboardText(
            str_field(result, "text").to_owned(),
        )),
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
    fn broker_status_parses_sharing_lenders_options() {
        let members = vec![
            ("m-here".to_owned(), "Here".to_owned(), Some(0.95)),
            ("m-there".to_owned(), "There".to_owned(), Some(0.5)),
        ];
        // Daemon verdict wins; per-kind lenders, options
        // filtered to supported/current lender.
        let status = parse_broker_status(
            &json!({
                "broker": {"machine_id": "m-there", "name": "There"},
                "lender": {"usable_for_new": false, "reason": "There is often off."},
                "lenders_by_kind": {
                    "codex": {"machine_id": "m-here", "usable_for_new": true},
                    "omp": null,
                },
                "lenders": [
                    {"machine_id": "m-here", "name": "Here", "supported": true, "can_share": true},
                    {"machine_id": "m-there", "name": "There", "supported": false, "is_lender": true, "can_share": false},
                    {"machine_id": "m-old", "name": "Old", "supported": false, "can_share": false},
                ],
            }),
            &members,
        );
        let sharing = status.sharing.as_ref().expect("sharing");
        assert_eq!(sharing.machine, "There");
        assert!(!sharing.usable);
        assert_eq!(sharing.reason.as_deref(), Some("There is often off."));
        assert_eq!(
            status.lender_of("codex").map(|l| l.machine.as_str()),
            Some("Here")
        );
        assert!(
            status.lender_of("omp").is_none(),
            "missing kind signs in itself"
        );
        let options = status.options.expect("options");
        assert_eq!(options.len(), 2);
        assert!(options[0].can_share);
        assert!(options[1].can_share, "current lender stays pickable");
        // No verdict: always-on ratio decides (v1
        // lenderUsable); unreadable reads as nobody.
        assert!(lender_usable(None, Some(0.9)));
        assert!(!lender_usable(None, Some(0.89)));
        assert!(!lender_usable(None, None));
        assert!(lender_usable(Some(true), Some(0.1)));
        let status = parse_broker_status(&json!({"broker": {"machine_id": "m-here"}}), &members);
        assert!(status.sharing.expect("sharing").usable);
        assert!(status.lenders_by_kind.is_none());
        assert!(status.options.is_none());
        assert_eq!(
            parse_broker_status(&json!({}), &members),
            BrokerStatus::default()
        );
        // Ratio rides network.status members.
        let parsed = parse_status(&json!({
            "members": [{"machine_id": "m-here", "name": "Here", "is_self": true,
                         "status": "online", "online_ratio_7d": 0.95}],
        }))
        .unwrap();
        assert_eq!(parsed.machines[0].online_ratio_7d, Some(0.95));
    }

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
    fn generated_names_match_v1_fork_machine() {
        // v1 shortMachineName: suffixes people don't say.
        assert_eq!(
            short_machine_name("Treshnandas-Macbook.local"),
            "Treshnandas-Macbook"
        );
        assert_eq!(short_machine_name(" studio.tail1234.ts.net "), "studio");
        assert_eq!(short_machine_name("box.LAN"), "box");
        assert_eq!(short_machine_name("Studio PC"), "Studio PC");
        assert_eq!(short_machine_name(""), "");
        // v1 looksGeneratedName examples + each rule.
        for name in [
            "srv1544252",
            "VM-3-60-ubuntu",
            "ip-10-0-0-1",
            "3f9a1c07",
            "12345",
            "ubuntu-s-2vcpu-4gb",
            "desktop-12345",
            "srv1544252.local",
            "WIN-9X8Y7",
        ] {
            assert!(looks_generated_name(name), "{name}");
        }
        for name in [
            "Studio PC",
            "Desk",
            "This computer",
            "macbook-pro",
            "",
            "winnie",
        ] {
            assert!(!looks_generated_name(name), "{name}");
        }
        // Card name folds short at parse (v1 buildCards).
        let status = parse_status(&json!({
            "enabled": true,
            "members": [
                {"machine_id": "m1", "name": "srv1544252.local", "is_self": true},
                {"machine_id": "m2", "name": "studio.tail1234.ts.net"},
            ],
        }))
        .unwrap();
        assert_eq!(status.machines[0].name, "srv1544252");
        assert_eq!(status.machines[1].name, "studio");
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
                machine_id: "m1".into(),
                stolen: true,
                also_remove: vec!["m2".into(), "m3".into()],
            }
            .params(),
            // v1 `NetworkRemoveParams`: also_remove is the
            // ticked member id list, never a bool.
            json!({"machine_id": "m1", "stolen": true,
                   "also_remove": ["m2", "m3"]})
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
    fn update_all_wire_parse_and_friendly_names() {
        assert_eq!(MachineAction::UpdateAll.method(), "network.update_all");
        assert_eq!(MachineAction::UpdateAll.params(), json!({}));
        assert!(MachineAction::UpdateAll.is_mutation());
        // v1 friendlyMachineName: generated own name yields
        // to a human ts name; a chosen name never does.
        assert_eq!(
            friendly_machine_name("srv1544252", Some("studio.tail1234.ts.net")),
            "studio"
        );
        assert_eq!(
            friendly_machine_name("Studio PC", Some("other.tail1234.ts.net")),
            "Studio PC"
        );
        assert_eq!(
            friendly_machine_name("srv1544252", Some("vm-12345")),
            "srv1544252"
        );
        assert_eq!(friendly_machine_name("Desk.local", None), "Desk");
        // Parse folds friendly name + version + ts_name;
        // found detail carries ts_name (v1 TailnetSection).
        let status = parse_status(&json!({
            "enabled": true,
            "members": [
                {"machine_id": "m-self", "name": "Desk", "is_self": true,
                 "version": "0.5.0", "status": "online"},
                {"machine_id": "m-vps", "name": "srv1544252",
                 "ts_name": "studio.tail1234.ts.net",
                 "version": "0.4.6", "status": "online"},
            ],
            "found": [
                {"found_id": "f1", "name": "Laptop", "os": "Linux",
                 "ts_name": "laptop.tail1234.ts.net", "version": "0.5.0"},
            ],
        }))
        .unwrap();
        assert_eq!(status.machines[1].name, "studio");
        assert_eq!(status.machines[1].version.as_deref(), Some("0.4.6"));
        assert_eq!(
            status.machines[1].ts_name.as_deref(),
            Some("studio.tail1234.ts.net")
        );
        assert_eq!(
            status.found[0].detail,
            "Linux · laptop.tail1234.ts.net · Version 0.5.0"
        );
        // v1 isBehind: numeric parts, odd/missing never.
        assert!(is_behind(Some("0.4.6"), Some("0.5.0")));
        assert!(!is_behind(Some("0.5.0"), Some("0.5.0")));
        assert!(!is_behind(Some("0.5"), Some("0.5.0")));
        assert!(!is_behind(None, Some("0.5.0")));
        assert!(!is_behind(Some("dev"), Some("0.5.0")));
        // Result parse: dupes/twins drop, reasons verbatim;
        // no lists is unreadable, not nothing-updated.
        let outcome = parse_outcome(
            &MachineAction::UpdateAll,
            &json!({
                "started": ["m-vps", "m-vps", " m-x "],
                "skipped": [
                    {"machine_id": "m-off", "reason": "Offline"},
                    {"machine_id": "m-vps", "reason": "dupe"},
                ],
            }),
        )
        .unwrap();
        let MachineOutcome::UpdateAll(result) = outcome else {
            unreachable!("update outcome");
        };
        assert_eq!(result.started, ["m-vps"]);
        assert_eq!(result.skipped.len(), 1);
        assert!(parse_outcome(&MachineAction::UpdateAll, &json!({})).is_err());
        // Member update report + progress feature parse
        // (v1 MachineCard.update/features); absent reads
        // as no report, never an invented phase.
        assert!(status.machines[0].update.is_none());
        assert!(!status.machines[0].update_progress);
        let status = parse_status(&json!({
            "enabled": true,
            "members": [{
                "machine_id": "m-vps", "name": "studio",
                "version": "0.4.6", "status": "online",
                "features": ["update.progress.v1"],
                "update": {
                    "update_id": "attempt-1",
                    "target_version": "0.5.0",
                    "download_percent": 64,
                    "status": "updating",
                    "message": "Downloading",
                    "current_version": "0.4.6",
                    "latest_version": "0.5.0",
                },
            }],
        }))
        .unwrap();
        assert!(status.machines[0].update_progress);
        let update = status.machines[0].update.as_ref().expect("report");
        assert_eq!(update.status, "updating");
        assert_eq!(update.download_percent, Some(64.0));
        // Retry wire: daemon_update.run {} on that machine;
        // the answer is its fresh report, unreadable is an
        // error, not a settled retry.
        let retry = MachineAction::RetryUpdate {
            machine_id: "m-vps".into(),
        };
        assert_eq!(retry.method(), "daemon_update.run");
        assert_eq!(retry.params(), json!({}));
        assert!(retry.is_mutation());
        let outcome = parse_outcome(
            &retry,
            &json!({"status": "restarting", "message": "",
                    "current_version": "0.4.6", "latest_version": "0.5.0"}),
        )
        .unwrap();
        let MachineOutcome::RetryUpdate(report) = outcome else {
            unreachable!("retry outcome");
        };
        assert_eq!(report.status, "restarting");
        assert!(parse_outcome(&retry, &json!({})).is_err());
    }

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

    #[test]
    fn doctor_wire_parse_rows_and_summary_match_v1() {
        assert_eq!(MachineAction::Doctor.method(), "network.doctor");
        assert_eq!(MachineAction::Doctor.params(), json!({"machine_id": null}));
        assert!(MachineAction::Doctor.is_mutation());
        assert!(parse_doctor(&json!({})).is_err());
        let MachineOutcome::Doctor(report) = parse_outcome(
            &MachineAction::Doctor,
            &json!({"checks": [
                {"id": "tailscale.running", "status": "pass", "title": "Tailscale is running", "next_step": "ignored"},
                {"id": "peer.reachable", "status": "fail", "title": "Cannot be reached", "next_step": "Open Koko there.", "machine_id": "vps"},
                {"id": "peer.version", "status": "warn", "title": "Build server runs an older version", "machine_id": "vps"},
                {"id": "odd", "status": "mystery", "title": "Odd check"},
            ], "generated_at": "2026-12-26T00:00:00Z"}),
        )
        .unwrap() else {
            unreachable!("doctor outcome");
        };
        let names = [("vps", "Build server")];
        let rows = doctor_rows(&report, &names);
        // Failures first (unknown status counts), then warn,
        // then pass; daemon order inside each band.
        assert_eq!(
            rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(),
            vec![
                "peer.reachable:vps:1",
                "odd::3",
                "peer.version:vps:2",
                "tailscale.running::0",
            ]
        );
        assert_eq!(rows[0].title, "Build server: Cannot be reached");
        assert_eq!(rows[0].next, "Open Koko there.");
        assert_eq!(rows[0].tone, DoctorTone::Bad);
        // Already named: no doubled prefix; pass paints no next.
        assert_eq!(rows[2].title, "Build server runs an older version");
        assert_eq!(rows[3].next, "");
        assert_eq!(doctor_summary(&report), "3 of 4 checks need a look");
        let all_pass = DoctorReport {
            checks: vec![DoctorCheck {
                id: "a".into(),
                status: "pass".into(),
                title: "Fine".into(),
                next_step: String::new(),
                machine_id: None,
            }],
        };
        assert_eq!(doctor_summary(&all_pass), "All 1 check passed");
    }

    #[test]
    fn network_changed_push_gate_matches_v1() {
        // Whole status: parsed as-is (v1 isNetworkStatus).
        let push = json!({"enabled": true, "follow_updates": false,
            "self_machine": {"machine_id": "m-self"},
            "members": [{"machine_id": "m-self", "name": "Desk",
                         "is_self": true, "status": "online"}]});
        let status = parse_network_changed(&push).expect("whole status");
        assert!(status.enabled);
        assert_eq!(status.follow_updates, Some(false));
        assert_eq!(status.machines.len(), 1);
        assert_eq!(status.machines[0].name, "Desk");
        // Older daemon `{}` and near-misses: no status, the
        // caller re-reads (v1 applyNetworkChanged false).
        for bad in [
            json!({}),
            json!({"enabled": true, "members": []}),
            json!({"members": [], "self_machine": {"machine_id": "m"}}),
            json!({"enabled": "yes", "members": [],
                   "self_machine": {"machine_id": "m"}}),
            json!({"enabled": true, "members": {},
                   "self_machine": {"machine_id": "m"}}),
            json!({"enabled": true, "members": [],
                   "self_machine": {"machine_id": 7}}),
            json!(null),
        ] {
            assert_eq!(parse_network_changed(&bad), None, "{bad}");
        }
    }

    #[test]
    fn outbox_wire_parse_and_rows_match_v1() {
        assert_eq!(MachineAction::OutboxList.method(), "outbox.list");
        assert_eq!(MachineAction::OutboxList.params(), json!({}));
        assert!(!MachineAction::OutboxList.is_mutation());
        assert_eq!(
            MachineAction::OutboxRetry { id: "o1".into() }.method(),
            "outbox.retry"
        );
        assert_eq!(
            MachineAction::OutboxCancel { id: "o1".into() }.params(),
            json!({"id": "o1"})
        );
        assert!(parse_outbox(&json!({})).is_err());
        let MachineOutcome::Outbox(items) = parse_outcome(
            &MachineAction::OutboxList,
            &json!({"items": [
                {"id": "o1", "target": "vps", "kind": "thread_send", "state": "queued", "attempts": 2},
                {"id": "o2", "target": "vps", "kind": "item_edit", "state": "failed", "attempts": 1,
                 "last_error": "peer refused",
                 "payload": {"params": {"title": "Ship it", "clear_category": true, "body": "Body text"}}},
                {"id": "o3", "target": "gone", "kind": "delegate", "state": "expired"},
                {"id": "o4", "target": "vps", "kind": "fork", "state": "delivered"},
                {"id": "o5", "target": "vps", "kind": "files_push", "state": "delivered", "last_error": "attach again"},
                {"id": "o6", "target": "vps", "kind": "move", "state": "cancelled"},
                {"id": " o1 ", "target": "vps", "kind": "move", "state": "queued"},
                {"id": "o1", "target": "vps", "kind": "move", "state": "queued"},
            ]}),
        )
        .unwrap() else {
            unreachable!("outbox outcome");
        };
        assert_eq!(items.len(), 6, "padded/dupe ids dropped");
        let rows = outbox_rows(&items, &[("vps", "Build server")]);
        assert_eq!(rows.len(), 4, "delivered/cancelled are history");
        assert_eq!(rows[0].title, "Message");
        assert_eq!(rows[0].detail, "Waiting for Build server · tried 2 times");
        assert!(!rows[0].can_retry && rows[0].can_cancel);
        assert_eq!(rows[1].title, "Note or task edit");
        assert_eq!(rows[1].detail, "Did not reach Build server: peer refused");
        assert!(rows[1].can_retry && rows[1].can_cancel);
        assert_eq!(
            rows[1].edit_text.as_deref(),
            Some("Title: Ship it\n\nRemove category\n\nBody text")
        );
        assert_eq!(rows[2].detail, "Not delivered to another machine in time");
        assert_eq!(rows[3].detail, "Delivered to Build server · attach again");
        assert!(!rows[3].can_retry && !rows[3].can_cancel);
        // Retry/cancel answer the item itself.
        let settled = parse_outcome(
            &MachineAction::OutboxRetry { id: "o2".into() },
            &json!({"id": "o2", "target": "vps", "kind": "item_edit", "state": "queued"}),
        )
        .unwrap();
        assert!(matches!(settled, MachineOutcome::OutboxSettled(_)));
    }

    #[test]
    fn saved_ssh_route_needs_user_and_host_not_a_hint() {
        // A saved route naming user+host (object or
        // routes[] ssh entry) is the only offer gate.
        assert_eq!(
            saved_ssh_route(&json!({
                "ssh_route": {"user": "ada", "host": "dev-box", "port": 2222}
            })),
            Some(SshRoute {
                user: "ada".into(),
                host: "dev-box".into(),
                port: Some(2222),
            })
        );
        assert_eq!(
            saved_ssh_route(&json!({
                "routes": [
                    {"kind": "discovery", "hint": "dev-box.local"},
                    {"kind": "ssh", "user": "ada", "host": "[2001:db8::1]"}
                ]
            }))
            .map(|route| route.authority()),
            Some("ada@[2001:db8::1]".to_owned())
        );
        // A discovery hint alone, a route missing its
        // user, a discovery-marked entry naming both,
        // and a spelled-out bad port all offer nothing.
        for member in [
            json!({"routes": [{"kind": "discovery", "hint": "ada@dev-box"}]}),
            json!({"ssh_route": {"host": "dev-box"}}),
            json!({"ssh_route": {"user": "ada"}}),
            json!({"routes": [{"kind": "ssh", "source": "discovery",
                                "user": "ada", "host": "dev-box"}]}),
            json!({"ssh_route": {"user": "ada", "host": "dev-box", "port": 70000}}),
            json!({"name": "dev-box", "ts_name": "dev-box.tail.ts.net"}),
        ] {
            assert_eq!(saved_ssh_route(&member), None, "{member}");
        }
        // The route rides the parsed member row.
        let status = parse_status(&json!({
            "enabled": true,
            "members": [
                {"machine_id": "m-self", "is_self": true, "status": "online"},
                {"machine_id": "m-dev", "status": "online",
                 "ssh_route": {"user": "ada", "host": "dev-box"}}
            ]
        }))
        .expect("status");
        assert_eq!(status.machines[0].ssh_route, None);
        assert_eq!(
            status.machines[1]
                .ssh_route
                .as_ref()
                .map(SshRoute::authority),
            Some("ada@dev-box".to_owned())
        );
    }

    #[test]
    fn ssh_target_hosts_and_explain_match_v1() {
        assert_eq!(
            parse_ssh_target(" ssh://user@dev-box:2222/ ").unwrap(),
            SshTarget {
                target: "user@dev-box".into(),
                port: Some(2222),
            }
        );
        assert_eq!(
            parse_ssh_target("user@[2001:DB8::1]:22").unwrap().target,
            "user@[2001:db8::1]"
        );
        assert_eq!(
            parse_ssh_target("").unwrap_err(),
            "Enter the machine as user@host"
        );
        assert_eq!(
            parse_ssh_target("host:70000").unwrap_err(),
            "Enter an SSH port between 1 and 65535"
        );
        assert!(parse_ssh_target("a@b@c").is_err());
        assert!(parse_ssh_target("*.example.com").is_err());
        assert_eq!(
            crate::ssh_host_keys::ssh_config_hosts(
                "Host dev *.example.com # work\nHostName x\n  Host vps dev\nHost !bad\n"
            ),
            ["dev", "vps"]
        );
        assert!(
            explain_ssh_failure("user@dev", Some(255), "Permission denied (publickey).")
                .contains("ssh-copy-id user@dev")
        );
        assert!(
            explain_ssh_failure("dev", Some(255), "Could not resolve hostname dev")
                .contains("Unable to resolve dev")
        );
        assert_eq!(
            explain_ssh_failure("dev", Some(255), "boom"),
            "SSH to dev failed: boom"
        );
        // v1 sshFailures.test.ts: never-connected vs
        // stalled handshake copy, host + port named.
        assert_eq!(
            explain_ssh_failure(
                "me@db",
                Some(255),
                "ssh: connect to host 10.0.0.9 port 2222: Connection timed out"
            ),
            "10.0.0.9 port 2222 never answered. Check the address, and that no firewall or security group blocks that port"
        );
        assert!(
            explain_ssh_failure(
                "me@db",
                Some(255),
                "ssh: connect to host db port 22: No route to host"
            )
            .contains("db port 22 never answered")
        );
        assert_eq!(
            explain_ssh_failure(
                "me@db",
                Some(255),
                "ssh: connect to host 127.0.0.1 port 2299: Connection refused"
            ),
            "127.0.0.1 refused the connection on port 2299. Check that SSH runs there and listens on that port"
        );
        assert_eq!(
            explain_ssh_failure(
                "me@db",
                Some(255),
                "Connection timed out during banner exchange"
            ),
            "me@db accepted the connection, but its SSH service did not answer in time. The service may be down or overloaded"
        );
        assert!(
            explain_ssh_failure(
                "me@db",
                Some(255),
                "kex_exchange_identification: read: Connection reset by peer"
            )
            .contains("closed the connection before SSH could start")
        );
        assert!(
            explain_ssh_failure("me@db", Some(255), "Connection closed by 10.0.0.9 port 22")
                .contains("closed the connection before SSH could start")
        );
        // Host-key arms split unknown / changed / revoked.
        assert!(
            explain_ssh_failure("dev", Some(255), "Host key verification failed.")
                .contains("has not trusted the SSH host key for dev yet")
        );
        assert!(
            explain_ssh_failure("dev", Some(255), "REMOTE HOST IDENTIFICATION HAS CHANGED!")
                .contains("host key for dev changed")
        );
        assert!(
            explain_ssh_failure("dev", Some(255), "REVOKED HOST KEY DETECTED!")
                .contains("host key for dev is revoked")
        );
    }

    #[test]
    fn clipboard_auto_wire_matches_v1() {
        // v1 clipboard.ts: status read, allow.set toggle.
        assert_eq!(MachineAction::ClipboardStatus.method(), "clipboard.status");
        assert_eq!(MachineAction::ClipboardStatus.params(), json!({}));
        assert!(!MachineAction::ClipboardStatus.is_mutation());
        let set = MachineAction::SetClipboardAuto {
            machine_id: "mac".into(),
            allowed: true,
        };
        assert_eq!(set.method(), "network.allow.set");
        assert_eq!(
            set.params(),
            json!({"machine_id": "mac", "capability": "clipboard_auto", "allowed": true})
        );
        assert!(set.is_mutation());
        assert_eq!(
            parse_outcome(
                &MachineAction::ClipboardStatus,
                &json!({"backend": "native", "auto": true, "skipped": 2}),
            )
            .unwrap(),
            MachineOutcome::ClipboardAuto(true)
        );
        // Missing/non-bool auto reads off, never guessed on.
        assert_eq!(
            parse_outcome(&MachineAction::ClipboardStatus, &json!({})).unwrap(),
            MachineOutcome::ClipboardAuto(false)
        );
        // allow.set answers a MachineCard: settled, unpainted.
        assert_eq!(
            parse_outcome(&set, &json!({"machine_id": "mac"})).unwrap(),
            MachineOutcome::ClipboardAutoSettled
        );
    }

    #[test]
    fn clipboard_send_paste_wire_and_targets_match_v1() {
        // v1 clipboard.ts + machineUtilities.ts (6b5042c):
        // set/get go to the local daemon, which relays.
        let send = MachineAction::ClipboardSend {
            machine_id: "studio".into(),
            name: "Studio".into(),
            text: "hello".into(),
        };
        assert_eq!(send.method(), "clipboard.set");
        assert_eq!(send.params(), json!({"machine": "studio", "text": "hello"}));
        assert!(send.is_mutation());
        assert_eq!(
            parse_outcome(&send, &json!({"stored": "buffer", "bytes": 5})).unwrap(),
            MachineOutcome::ClipboardSent {
                stored: "buffer".into(),
                bytes: 5
            }
        );
        let paste = MachineAction::ClipboardPaste {
            machine_id: "studio".into(),
            name: "Studio".into(),
            terminal_id: None,
        };
        assert_eq!(paste.method(), "clipboard.get");
        assert_eq!(paste.params(), json!({"machine": "studio"}));
        assert_eq!(
            parse_outcome(&paste, &json!({"text": "hi", "source": "system"})).unwrap(),
            MachineOutcome::ClipboardText("hi".into())
        );
        assert_eq!(
            parse_outcome(&paste, &json!({})).unwrap(),
            MachineOutcome::ClipboardText(String::new())
        );
        // sendTargets: other, unpaused, paired; offline
        // kept. clipboardSources: online only.
        let targets = clipboard_targets([
            ("self", "Desk", true, true, false, "Online"),
            ("studio", "Studio", true, false, false, "Online"),
            ("vps", "VPS", false, false, false, "Offline"),
            ("old", "Old", false, false, true, "Paused"),
            ("new", "New", false, false, false, "Unpaired"),
        ]);
        let ids: Vec<&str> = targets.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["studio", "vps"]);
        assert_eq!(targets[0].detail, "Online");
        assert_eq!(targets[1].detail, "Offline · sends when it returns");
        let sources = clipboard_sources(&targets);
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].id, "studio");
        // Cap + notice words (v1).
        assert!(!clipboard_too_large(&"x".repeat(MAX_CLIPBOARD_BYTES)));
        assert!(clipboard_too_large(&"x".repeat(MAX_CLIPBOARD_BYTES + 1)));
        assert_eq!(format_bytes(3), "3 B");
        assert_eq!(format_bytes(812 * 1024), "812 KiB");
        assert_eq!(format_bytes(1_572_864), "1.5 MiB");
        assert_eq!(
            clipboard_sent_notice("Studio", "system", 5),
            ("Sent clipboard to Studio".into(), "5 B".into())
        );
        assert_eq!(
            clipboard_sent_notice("Studio", "buffer", 5).1,
            "Studio has no desktop session, so the text waits in Koko for 10 minutes. Paste it there with Paste from."
        );
        // Unpaired members parse as such, never online.
        let status = parse_status(&json!({"enabled": true, "members": [
            {"machine_id": "new", "name": "New", "status": "unpaired"}
        ]}))
        .unwrap();
        assert_eq!(status.machines[0].status, "Unpaired");
        assert!(!status.machines[0].online);
    }

    #[test]
    fn background_sync_and_balance_prefs_match_v1_parse() {
        // Light only when saved so; anything else is Full.
        assert!(background_sync_light(Some(&json!("light"))));
        for saved in [
            None,
            Some(json!("full")),
            Some(json!("Light")),
            Some(json!(true)),
        ] {
            assert!(!background_sync_light(saved.as_ref()), "{saved:?}");
        }
        // Enabled only literally true; unknown weights drop.
        let (enabled, weights) = parse_balance_prefs(Some(&json!({
            "enabled": true,
            "weights": {"studio": "prefer", "vps": "manual", "odd": "heavy", "num": 3},
        })));
        assert!(enabled);
        assert_eq!(
            weights,
            [
                ("studio".to_owned(), "prefer".to_owned()),
                ("vps".to_owned(), "manual".to_owned()),
            ]
        );
        for saved in [None, Some(json!({"enabled": "yes"})), Some(json!("on"))] {
            assert_eq!(parse_balance_prefs(saved.as_ref()), (false, Vec::new()));
        }
        assert_eq!(machine_weight_index(Some("less")), 2);
        assert_eq!(machine_weight_index(None), 1, "absent is Normal");
        assert_eq!(machine_weight_index(Some("heavy")), 1);
        assert_eq!(
            balance_prefs_json(On::Yes, &weights),
            json!({"enabled": true, "weights": {"studio": "prefer", "vps": "manual"}})
        );
    }

    #[test]
    fn federation_parse_owners_and_footer_match_v1() {
        let result = json!({
            "tasks": [],
            "federation": {
                "sections": [
                    {"machine_id": "mac", "machine_name": "Studio", "is_self": true, "ids": ["t1"]},
                    {"machine_id": "vps", "machine_name": "VPS", "is_self": false, "ids": ["t2", ""]},
                    {"machine_id": " padded ", "machine_name": "Bad", "is_self": false, "ids": ["t3"]},
                ],
                "skipped": [
                    {"machine_id": "lap", "machine_name": "satyamas", "reason": "offline"},
                ],
                "footer": null,
            },
        });
        let fed = parse_federation(&result).expect("federation block");
        assert_eq!(fed.sections.len(), 2, "padded machine id drops");
        assert_eq!(
            federation_owners(&fed),
            [("t2".to_owned(), "vps".to_owned(), "VPS".to_owned())],
            "self ids untracked, blank ids drop"
        );
        assert_eq!(
            federation_footer(&fed, "tasks").as_deref(),
            Some("satyamas offline; its tasks are not included.")
        );
        // Daemon footer wins; several skipped take "their".
        let mut fed = fed;
        fed.skipped.push(FederationSkipped {
            machine_name: "oldbox".to_owned(),
            reason: "unsupported".to_owned(),
        });
        assert_eq!(
            federation_footer(&fed, "notes").as_deref(),
            Some("satyamas offline, oldbox needs a newer Koko; their notes are not included.")
        );
        fed.footer = Some("daemon words".to_owned());
        assert_eq!(
            federation_footer(&fed, "tasks").as_deref(),
            Some("daemon words")
        );
        fed.footer = None;
        fed.skipped.clear();
        assert_eq!(federation_footer(&fed, "tasks"), None);
        assert_eq!(parse_federation(&json!({"tasks": []})), None);
        assert_eq!(
            parse_federation(&json!({"federation": {"skipped": []}})),
            None
        );
    }

    #[test]
    fn machines_footer_text_counts_match_v1() {
        // v1 format.test.ts footer cases, (offline, paused).
        let on = (false, false);
        let off = (true, false);
        assert_eq!(
            machines_footer_text(&[on, off, on, on], 0),
            "4 machines · 1 offline"
        );
        assert_eq!(machines_footer_text(&[on, on], 0), "2 machines");
        assert_eq!(
            machines_footer_text(&[off, on], 2),
            "2 machines · 1 offline · 2 waiting"
        );
        // Paused on purpose is not "offline".
        assert_eq!(
            machines_footer_text(&[on, (true, true), on, off], 0),
            "4 machines · 1 offline · 1 paused"
        );
        assert_eq!(
            machines_footer_text(&[on, (true, true)], 0),
            "2 machines · 1 paused"
        );
        // Outbox queued rides network.status; absent is 0.
        let status = parse_status(&json!({
            "enabled": true,
            "members": [{"machine_id": "m-self", "is_self": true, "status": "online"}],
            "outbox": {"queued": 3, "failed": 1},
        }))
        .expect("status");
        assert_eq!(status.outbox_queued, 3);
        let status = parse_status(&json!({
            "enabled": true,
            "members": [{"machine_id": "m-self", "is_self": true, "status": "online"}],
        }))
        .expect("status");
        assert_eq!(status.outbox_queued, 0);
    }
}
