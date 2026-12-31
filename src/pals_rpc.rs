//! Koko Pals + saved-memory daemon RPC (v1 `9f61367`,
//! v0.5.1; heartbeat is the 9f61367 addition): request/response shapes for every `pals.*`,
//! `memory.*` and `peer.pals.adopt` method, recorded from
//! v1 `crates/koko-protocol/src/{pals,pal_channels,
//! pal_group_conversations,pal_learning,pal_packages,
//! methods}.rs` and the desktop call sites
//! (`apps/gpuix/src/pals/**`, `packages/koko-client/src/
//! pals.ts`). Pure parse/params logic in the house style
//! (`machines_rpc`, `storage_rpc`): the daemon client runs
//! a [`PalAction`] and folds the answer with
//! [`PalAction::parse_outcome`]; no UI lives here.
//!
//! Wire facts the callers must keep:
//! - A daemon without Pals answers `pals.list` (and
//!   `pals.groups.list` / `pals.channels.list`) with
//!   method-not-found; v1 then hides every Pals surface
//!   with no error shown (`supported = false`). Any other
//!   failure keeps the last list and leaves `supported`
//!   as it was.
//! - Change feeds are notifications, re-read on receipt:
//!   `pals.changed` -> `pals.list` (60ms coalesced in
//!   v1), `memory.changed` -> the named scope's list,
//!   `pals.groups.changed` -> `pals.groups.list` plus,
//!   for an open group, `pals.groups.messages` after the
//!   last held `seq`; `pals.channels.changed` ->
//!   `pals.channels.list`. A Pal deletion also re-reads
//!   the groups list. On reconnect v1 re-reads all of
//!   them.
//! - Profile writes are versioned: `pals.update` and
//!   `pals.avatar.set` name `expected_version` and are
//!   refused with a conflict when it is not current (the
//!   settings form rebases onto the newer copy). Flags
//!   (`pals.set_flags`) never make a new version.
//! - Channel tokens are write-only: `pals.channels.
//!   set_secrets` takes them once, reads only ever say
//!   set/missing. Nothing here logs or echoes a token.
//! - `peer.pals.adopt` is the receiving half of a move
//!   (machine-delegate scope, `pals.transfer.v1`); the
//!   desktop client normally never sends it, it is here
//!   so the shape is recorded in one place.
//!
//! Parse tolerance mirrors the protocol's serde defaults
//! (absent optional = default) and keeps unknown enum
//! spellings as `Unknown(..)` so a newer kokod does not
//! blank a surface. Entries without a usable id are
//! skipped, never twinned. Timestamps stay ISO strings;
//! v1 orders them lexicographically.

use std::collections::{BTreeMap, HashSet};

use serde_json::{Map, Value, json};

/// `pals.changed` notification method.
pub const PALS_CHANGED: &str = "pals.changed";
/// `memory.changed` notification method.
pub const MEMORY_CHANGED: &str = "memory.changed";
/// `pals.groups.changed` notification method.
pub const PAL_GROUPS_CHANGED: &str = "pals.groups.changed";
/// `pals.channels.changed` notification method.
pub const PAL_CHANNELS_CHANGED: &str = "pals.channels.changed";
/// Tool name Pal sessions use for memory; transcript
/// receipts ("Remembered: ..", "Read N memories") are
/// derived from its calls.
pub const PAL_MEMORY_TOOL: &str = "koko_memory";
/// Network capability a move needs on the receiving
/// computer.
pub const PALS_TRANSFER_V1: &str = "pals.transfer.v1";
/// Network capability (v1 9f61367
/// `PALS_TRANSFER_HEARTBEAT_V1`): the receiving machine
/// imports heartbeat settings, ideas and HEARTBEAT.md
/// before enabling routines (`peer.pals.adopt` carries
/// `heartbeat`/`heartbeat_guide`, answers
/// `heartbeat_imported`). A machine without it still
/// takes the Pal; the heartbeat simply does not import
/// and the original is kept until import is confirmed,
/// so this never blocks a move.
pub const PALS_TRANSFER_HEARTBEAT_V1: &str = "pals.transfer.heartbeat.v1";

/// Whether a receiving machine's features import a moved
/// Pal's heartbeat. Unknown features (`None`) cannot
/// claim the import.
pub fn transfer_heartbeat_supported(features: Option<&[String]>) -> bool {
    features.is_some_and(|features| features.iter().any(|f| f == PALS_TRANSFER_HEARTBEAT_V1))
}

/// v1 `heartbeatConsent` (client `palHeartbeat.ts`):
/// what turning heartbeat on sends, word for word.
pub const HEARTBEAT_CONSENT: &str = "Uses Claude Code Haiku on this computer. Sends up to three recent chat prompts, a saved idea and short excerpts from the Pal\u{2019}s personality and HEARTBEAT.md.";
/// v1 `heartbeatBudget`: the shared token limits copy.
pub const HEARTBEAT_BUDGET: &str = "All Pals share a 100,000-token monthly target. Checks pause after about 3,225 tokens per day. A call can exceed the estimate.";
/// v1 `heartbeatPresets`: (minutes, name), in order.
pub const HEARTBEAT_PRESETS: [(u32, &str); 3] = [(240, "Quiet"), (60, "Balanced"), (30, "Curious")];
/// Custom interval bounds the settings UI accepts.
pub const HEARTBEAT_INTERVAL_MIN: u32 = 15;
/// See [`HEARTBEAT_INTERVAL_MIN`].
pub const HEARTBEAT_INTERVAL_MAX: u32 = 1440;
/// Longest saved idea the settings UI accepts.
pub const HEARTBEAT_IDEA_MAX_CHARS: usize = 240;

/// Longest Pal display name, in characters.
pub const PAL_NAME_MAX_CHARS: usize = 200;
/// Longest Pal self-introduction, in characters.
pub const PAL_DESCRIPTION_MAX_CHARS: usize = 2_000;
/// Longest soul, in characters.
pub const PAL_SOUL_MAX_CHARS: usize = 12_000;
/// Longest "what you know about me", in characters.
pub const PAL_USER_CONTEXT_MAX_CHARS: usize = 12_000;
/// Longest system prompt override, in characters.
pub const PAL_SYSTEM_PROMPT_MAX_CHARS: usize = 12_000;
/// Largest uploaded avatar image, in bytes.
pub const PAL_AVATAR_MAX_BYTES: usize = 5 * 1024 * 1024;
/// Fewest and most Pals in a group.
pub const PAL_GROUP_MIN_MEMBERS: usize = 1;
/// Most Pals in a group.
pub const PAL_GROUP_MAX_MEMBERS: usize = 6;
/// Longest group name, in characters.
pub const PAL_GROUP_NAME_MAX_CHARS: usize = 40;
/// Longest group user message, in characters.
pub const PAL_GROUP_MESSAGE_MAX_CHARS: usize = 8_000;
/// Longest group instructions, in characters.
pub const PAL_GROUP_PROMPT_MAX_CHARS: usize = 8_000;
/// Default and largest page of `pals.groups.messages`.
pub const PAL_GROUP_PAGE_SIZE: u32 = 100;
/// A Pal reply that is exactly this (or empty) means it
/// chose to stay quiet in a group.
pub const PAL_GROUP_NO_REPLY: &str = "NO_REPLY";
/// Most attachments on one group user message.
pub const PAL_GROUP_ATTACHMENTS_MAX: usize = 20;
/// Most steps in a group plan.
pub const PAL_GROUP_PLAN_MAX_STEPS: usize = 6;
/// Most rounds "Keep talking" adds after one message.
pub const PAL_GROUP_KEEP_TALKING_MAX_ROUNDS: u32 = 3;
/// Longest description a draft is made from.
pub const PAL_DRAFT_DESCRIPTION_MAX_CHARS: usize = 4_000;
/// Most skills a draft suggests.
pub const PAL_DRAFT_SKILLS_MAX: usize = 8;
/// Package `format` every `.kokopal` file names.
pub const PAL_PACKAGE_FORMAT: &str = "koko.pal";
/// Package format version this Koko writes and reads.
pub const PAL_PACKAGE_FORMAT_VERSION: u32 = 1;
/// Package file extension, without the dot.
pub const PAL_PACKAGE_EXTENSION: &str = "kokopal";
/// Largest package file, in bytes of JSON text.
pub const PAL_PACKAGE_MAX_BYTES: usize = 12 * 1024 * 1024;
/// Longest channel connection label, in characters.
pub const PAL_CHANNEL_LABEL_MAX_CHARS: usize = 60;
/// Default guest replies in a row before the Pal waits
/// for the owner.
pub const PAL_CHANNEL_GUEST_LIMIT_DEFAULT: u32 = 5;
/// Largest memory entry body, in bytes; longer writes
/// are refused.
pub const MEMORY_BODY_HARD_BYTES: usize = 8 * 1024;
/// Longest memory entry title, in characters.
pub const MEMORY_TITLE_MAX_CHARS: usize = 100;

/// A string-spelled wire enum that keeps spellings this
/// build does not know instead of failing the parse.
macro_rules! wire_enum {
    ($(#[$meta:meta])* $name:ident {
        $first:ident => $first_wire:literal
        $(, $variant:ident => $wire:literal)+ $(,)?
    }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
        pub enum $name {
            #[doc = concat!("Wire spelling `", $first_wire, "` (the default).")]
            #[default]
            $first,
            $(
                #[doc = concat!("Wire spelling `", $wire, "`.")]
                $variant,
            )+
            /// A spelling from a newer daemon, kept verbatim.
            Unknown(String),
        }

        impl $name {
            /// Parse a wire spelling; anything unrecognised
            /// is kept as [`Self::Unknown`].
            pub fn parse(raw: &str) -> Self {
                match raw {
                    $first_wire => Self::$first,
                    $($wire => Self::$variant,)+
                    other => Self::Unknown(other.to_owned()),
                }
            }

            /// The wire spelling.
            pub fn as_str(&self) -> &str {
                match self {
                    Self::$first => $first_wire,
                    $(Self::$variant => $wire,)+
                    Self::Unknown(raw) => raw,
                }
            }
        }
    };
}

fn str_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn opt_str(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn bool_field(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// Boolean with a protocol default of true (capability
/// switches): absent reads as on.
fn bool_default_true(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(true)
}

fn u32_field(value: &Value, key: &str) -> u32 {
    value
        .get(key)
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0)
}

fn opt_u32(value: &Value, key: &str) -> Option<u32> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
}

fn u64_field(value: &Value, key: &str) -> u64 {
    value.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn str_list(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Canonical id: blank or padded spellings name nothing
/// (they would twin the real row when fired back).
fn canonical_id(raw: &str) -> Option<String> {
    if raw.is_empty() || raw.trim() != raw {
        None
    } else {
        Some(raw.to_owned())
    }
}

fn id_field(value: &Value, key: &str) -> Option<String> {
    canonical_id(str_field(value, key))
}

/// Insert `key` only when `value` is present, mirroring
/// the protocol's `skip_serializing_if = Option::is_none`.
fn put(map: &mut Map<String, Value>, key: &str, value: Option<Value>) {
    if let Some(value) = value {
        map.insert(key.to_owned(), value);
    }
}

fn put_str(map: &mut Map<String, Value>, key: &str, value: &Option<String>) {
    put(map, key, value.as_ref().map(|s| json!(s)));
}

wire_enum! {
    /// Where a Pal is in its life (`status`).
    PalStatus {
        Active => "active",
        Paused => "paused",
        Error => "error",
        Archived => "archived",
        Deleting => "deleting",
    }
}

wire_enum! {
    /// Why a Pal needs the user (`attention.reason`).
    PalAttentionReason {
        Blocked => "blocked",
        MissingConfig => "missing_config",
        Auth => "auth",
        Quota => "quota",
    }
}

wire_enum! {
    /// `pals.lifecycle` action.
    PalLifecycleAction {
        Pause => "pause",
        Resume => "resume",
        Restart => "restart",
    }
}

wire_enum! {
    /// Where a profile version came from.
    PalVersionSource {
        Create => "create",
        Edit => "edit",
        Folder => "folder",
        Duplicate => "duplicate",
    }
}

/// How a Pal looks in lists and its chat header
/// (`avatar`, tagged by `kind`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PalAvatar {
    /// One of the shipped portraits, by id.
    Preset {
        /// Preset id.
        id: String,
    },
    /// A single emoji grapheme.
    Emoji {
        /// The emoji.
        emoji: String,
    },
    /// An uploaded image; read bytes with
    /// `pals.avatar.get`. `revision` changes per upload.
    Image {
        /// Upload revision.
        revision: u32,
    },
    /// A kind from a newer daemon, kept verbatim.
    Unknown {
        /// The unrecognised `kind`.
        kind: String,
    },
}

impl Default for PalAvatar {
    fn default() -> Self {
        Self::Emoji {
            emoji: "\u{1f642}".to_owned(),
        }
    }
}

impl PalAvatar {
    /// Parse an avatar object; absent reads as the
    /// protocol default emoji.
    pub fn parse(value: Option<&Value>) -> Self {
        let Some(value) = value else {
            return Self::default();
        };
        match str_field(value, "kind") {
            "preset" => Self::Preset {
                id: str_field(value, "id").to_owned(),
            },
            "emoji" => Self::Emoji {
                emoji: str_field(value, "emoji").to_owned(),
            },
            "image" => Self::Image {
                revision: u32_field(value, "revision"),
            },
            other => Self::Unknown {
                kind: other.to_owned(),
            },
        }
    }

    /// Wire shape.
    pub fn to_json(&self) -> Value {
        match self {
            Self::Preset { id } => json!({ "kind": "preset", "id": id }),
            Self::Emoji { emoji } => json!({ "kind": "emoji", "emoji": emoji }),
            Self::Image { revision } => json!({ "kind": "image", "revision": revision }),
            Self::Unknown { kind } => json!({ "kind": kind }),
        }
    }

    /// An image avatar's bytes travel through
    /// `pals.avatar.set`, never inside create/update
    /// (v1 client rule).
    pub fn is_image(&self) -> bool {
        matches!(self, Self::Image { .. })
    }
}

/// One provider account instance (`provider` on a model
/// choice): harness kind spelling + instance name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderInstance {
    /// Harness kind wire spelling (kebab-case, e.g.
    /// `claude-code`, `grok-build`).
    pub kind: String,
    /// Instance/account name (`default` when unnamed).
    pub instance: String,
}

impl ProviderInstance {
    fn parse(value: &Value) -> Option<Self> {
        let kind = str_field(value, "kind");
        if kind.is_empty() {
            return None;
        }
        Some(Self {
            kind: kind.to_owned(),
            instance: {
                let instance = str_field(value, "instance");
                if instance.is_empty() {
                    "default".to_owned()
                } else {
                    instance.to_owned()
                }
            },
        })
    }

    fn to_json(&self) -> Value {
        json!({ "kind": self.kind, "instance": self.instance })
    }
}

/// The model a Pal runs on. Absent fields fall back to
/// the app default on the daemon; the desktop create
/// flow still requires an explicit model choice.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PalModel {
    /// Provider instance, when pinned.
    pub provider: Option<ProviderInstance>,
    /// Model id, when pinned.
    pub model: Option<String>,
    /// Effort spelling, when pinned.
    pub effort: Option<String>,
}

impl PalModel {
    /// Parse a model object (absent = all unpinned).
    pub fn parse(value: Option<&Value>) -> Self {
        let Some(value) = value else {
            return Self::default();
        };
        Self {
            provider: value.get("provider").and_then(ProviderInstance::parse),
            model: opt_str(value, "model"),
            effort: opt_str(value, "effort"),
        }
    }

    /// Wire shape, absent fields omitted.
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        put(
            &mut map,
            "provider",
            self.provider.as_ref().map(ProviderInstance::to_json),
        );
        put_str(&mut map, "model", &self.model);
        put_str(&mut map, "effort", &self.effort);
        Value::Object(map)
    }
}

/// What a Pal may do; every switch defaults on and is
/// re-read at the start of each session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalCapabilities {
    /// Keeps and reads its own long-term memory.
    pub memory: bool,
    /// May start ordinary tasks and message other Pals.
    pub tasks: bool,
    /// May create schedules (routines) for itself.
    pub automations: bool,
    /// May save methods as its own skills when asked.
    pub own_skills: bool,
    /// May use the browser tools while Browser use is on.
    pub browser: bool,
    /// Its model choice.
    pub model: PalModel,
}

impl Default for PalCapabilities {
    fn default() -> Self {
        Self {
            memory: true,
            tasks: true,
            automations: true,
            own_skills: true,
            browser: true,
            model: PalModel::default(),
        }
    }
}

impl PalCapabilities {
    /// Parse capabilities (absent = all on, no model).
    pub fn parse(value: Option<&Value>) -> Self {
        let Some(value) = value else {
            return Self::default();
        };
        Self {
            memory: bool_default_true(value, "memory"),
            tasks: bool_default_true(value, "tasks"),
            automations: bool_default_true(value, "automations"),
            own_skills: bool_default_true(value, "own_skills"),
            browser: bool_default_true(value, "browser"),
            model: PalModel::parse(value.get("model")),
        }
    }

    /// Wire shape. Switches are always sent (the daemon
    /// replaces the whole capabilities object); the
    /// model omits its absent fields.
    pub fn to_json(&self) -> Value {
        json!({
            "memory": self.memory,
            "tasks": self.tasks,
            "automations": self.automations,
            "own_skills": self.own_skills,
            "browser": self.browser,
            "model": self.model.to_json(),
        })
    }
}

/// The versioned part of a Pal: who it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PalProfile {
    /// Display name.
    pub name: String,
    /// Self-introduction.
    pub description: String,
    /// Avatar.
    pub avatar: PalAvatar,
    /// Hue for the avatar ring and accents, 0..=359.
    pub hue: Option<u32>,
    /// The soul: identity, personality, role, manner.
    pub soul: String,
    /// What the Pal knows about the user.
    pub user_context: String,
    /// Extra instructions appended after Koko's guidance.
    pub system_prompt: String,
    /// Capability switches + model.
    pub capabilities: PalCapabilities,
}

impl PalProfile {
    fn parse(value: Option<&Value>) -> Self {
        let Some(value) = value else {
            return Self::default();
        };
        Self {
            name: str_field(value, "name").to_owned(),
            description: str_field(value, "description").to_owned(),
            avatar: PalAvatar::parse(value.get("avatar")),
            hue: opt_u32(value, "hue"),
            soul: str_field(value, "soul").to_owned(),
            user_context: str_field(value, "user_context").to_owned(),
            system_prompt: str_field(value, "system_prompt").to_owned(),
            capabilities: PalCapabilities::parse(value.get("capabilities")),
        }
    }
}

/// Why a Pal needs the user, when it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalAttention {
    /// Reason category.
    pub reason: PalAttentionReason,
    /// Plain-words message.
    pub message: String,
    /// When it was raised (ISO).
    pub at: String,
}

/// A Pal as clients see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pal {
    /// Pal id (uuid spelling).
    pub id: String,
    /// Opt-in heartbeat state; absent on a daemon
    /// without it (v1 9f61367, machine-local).
    pub heartbeat: Option<PalHeartbeat>,
    /// Versioned profile.
    pub profile: PalProfile,
    /// Current profile version; name it as
    /// `expected_version` when updating.
    pub version: u32,
    /// Lifecycle status.
    pub status: PalStatus,
    /// The built-in first Pal (cannot be duplicated;
    /// deleting it is final).
    pub built_in: bool,
    /// Hidden from the sidebar grid.
    pub hidden: bool,
    /// Pinned (tiles first in v1's sidebar).
    pub pinned: bool,
    /// Its one continuous conversation, absent until
    /// first opened.
    pub canonical_thread_id: Option<String>,
    /// Every thread linked to this Pal; clients keep
    /// these out of the ordinary chat list.
    pub thread_ids: Vec<String>,
    /// Its nightly learning-review conversation (one of
    /// `thread_ids`); never a source of row marks.
    pub review_thread_id: Option<String>,
    /// Its folder on its home machine.
    pub home_dir: String,
    /// Why it needs the user, when it does.
    pub attention: Option<PalAttention>,
    /// Created (ISO).
    pub created_at: String,
    /// Last profile change (ISO).
    pub updated_at: String,
    /// Last activity (ISO), when any.
    pub last_activity_at: Option<String>,
}

impl Pal {
    /// Parse one Pal; `None` when it names no usable id.
    pub fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            id: id_field(value, "id")?,
            heartbeat: value
                .get("heartbeat")
                .filter(|h| !h.is_null())
                .map(PalHeartbeat::parse),
            profile: PalProfile::parse(value.get("profile")),
            version: u32_field(value, "version"),
            status: value
                .get("status")
                .and_then(Value::as_str)
                .map_or_else(PalStatus::default, PalStatus::parse),
            built_in: bool_field(value, "built_in"),
            hidden: bool_field(value, "hidden"),
            pinned: bool_field(value, "pinned"),
            canonical_thread_id: opt_str(value, "canonical_thread_id"),
            thread_ids: str_list(value, "thread_ids"),
            review_thread_id: opt_str(value, "review_thread_id"),
            home_dir: str_field(value, "home_dir").to_owned(),
            attention: value.get("attention").and_then(|a| {
                if a.is_null() {
                    None
                } else {
                    Some(PalAttention {
                        reason: PalAttentionReason::parse(str_field(a, "reason")),
                        message: str_field(a, "message").to_owned(),
                        at: str_field(a, "at").to_owned(),
                    })
                }
            }),
            created_at: str_field(value, "created_at").to_owned(),
            updated_at: str_field(value, "updated_at").to_owned(),
            last_activity_at: opt_str(value, "last_activity_at"),
        })
    }

    /// Ordering stamp (v1 `palActivityAt`): last
    /// activity, else last edit, else creation.
    pub fn activity_at(&self) -> &str {
        self.last_activity_at
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or(if self.updated_at.is_empty() {
                &self.created_at
            } else {
                &self.updated_at
            })
    }
}

/// Every thread that belongs to a Pal (canonical + side
/// threads): kept out of the ordinary thread lists
/// (v1 `palThreadIds`).
pub fn pal_thread_ids(pals: &[Pal]) -> HashSet<String> {
    let mut ids = HashSet::new();
    for pal in pals {
        if let Some(id) = &pal.canonical_thread_id {
            ids.insert(id.clone());
        }
        ids.extend(pal.thread_ids.iter().cloned());
    }
    ids
}

/// One saved idea a heartbeat may revisit
/// (`intentions[]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PalIntention {
    /// Idea id (uuid spelling).
    pub id: String,
    /// The idea.
    pub text: String,
    /// When it comes due (ISO).
    pub due: String,
    /// When it lapses (ISO).
    pub expires: String,
}

impl PalIntention {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            id: id_field(value, "id")?,
            text: str_field(value, "text").to_owned(),
            due: str_field(value, "due").to_owned(),
            expires: str_field(value, "expires").to_owned(),
        })
    }

    fn to_json(&self) -> Value {
        json!({
            "id": self.id, "text": self.text,
            "due": self.due, "expires": self.expires,
        })
    }
}

/// One past heartbeat check (`history[]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeartbeatRun {
    /// When it ran (ISO).
    pub at: String,
    /// What came of it, daemon words.
    pub outcome: String,
    /// Tokens it spent.
    pub tokens: u64,
}

impl HeartbeatRun {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            at: str_field(value, "at").to_owned(),
            outcome: str_field(value, "outcome").to_owned(),
            tokens: u64_field(value, "tokens"),
        })
    }

    fn to_json(&self) -> Value {
        json!({
            "at": self.at, "outcome": self.outcome,
            "tokens": self.tokens,
        })
    }
}

/// The suggestion a heartbeat left in the Pal's chat.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeartbeatMessage {
    /// Message id (uuid spelling).
    pub id: String,
    /// Chat it was left in.
    pub thread_id: String,
    /// When it was left (ISO).
    pub at: String,
    /// The suggestion.
    pub text: String,
    /// Why this, for "Why this?".
    pub reason: String,
}

impl HeartbeatMessage {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            id: id_field(value, "id")?,
            thread_id: str_field(value, "thread_id").to_owned(),
            at: str_field(value, "at").to_owned(),
            text: str_field(value, "text").to_owned(),
            reason: str_field(value, "reason").to_owned(),
        })
    }

    fn to_json(&self) -> Value {
        json!({
            "id": self.id, "thread_id": self.thread_id,
            "at": self.at, "text": self.text,
            "reason": self.reason,
        })
    }
}

/// Private, machine-local initiative (v1
/// `PalHeartbeat`): opt-in, hourly by default, quiet
/// 00:00-08:00 local. `revision` is the optimistic-
/// concurrency stamp `pals.heartbeat` names back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PalHeartbeat {
    /// Revision to name on the next write.
    pub revision: u64,
    /// Turned on (opt-in; default off).
    pub enabled: bool,
    /// Minutes between checks.
    pub interval_minutes: u32,
    /// Quiet from this local hour (0..=23).
    pub quiet_start: u32,
    /// Quiet until this local hour; equal hours turn
    /// quiet time off.
    pub quiet_end: u32,
    /// Next check (ISO), when scheduled.
    pub next_at: Option<String>,
    /// Ideas to revisit.
    pub intentions: Vec<PalIntention>,
    /// Past checks, daemon order.
    pub history: Vec<HeartbeatRun>,
    /// The suggestion waiting in chat, when any.
    pub message: Option<HeartbeatMessage>,
    /// Tokens spent this month (all Pals share the
    /// budget; this is this Pal's share).
    pub month_tokens: u64,
    /// Plain-words next-check line ("Next check ...").
    pub preview: String,
}

impl PalHeartbeat {
    /// Parse one heartbeat object; absent fields take
    /// the protocol defaults (a bare object is the
    /// opt-in default shape).
    pub fn parse(value: &Value) -> Self {
        Self {
            revision: u64_field(value, "revision"),
            enabled: bool_field(value, "enabled"),
            interval_minutes: u32_field(value, "interval_minutes"),
            quiet_start: u32_field(value, "quiet_start"),
            quiet_end: u32_field(value, "quiet_end"),
            next_at: opt_str(value, "next_at"),
            intentions: parse_rows(value, "intentions", PalIntention::parse),
            history: parse_rows(value, "history", HeartbeatRun::parse),
            message: value
                .get("message")
                .filter(|m| !m.is_null())
                .and_then(HeartbeatMessage::parse),
            month_tokens: u64_field(value, "month_tokens"),
            preview: str_field(value, "preview").to_owned(),
        }
    }

    /// Wire shape, for `peer.pals.adopt` (preferences
    /// and open ideas travel; the new home needs its
    /// own consent, so the daemon re-gates `enabled`).
    pub fn to_json(&self) -> Value {
        json!({
            "revision": self.revision,
            "enabled": self.enabled,
            "interval_minutes": self.interval_minutes,
            "quiet_start": self.quiet_start,
            "quiet_end": self.quiet_end,
            "next_at": self.next_at,
            "intentions": self.intentions.iter()
                .map(PalIntention::to_json).collect::<Vec<_>>(),
            "history": self.history.iter()
                .map(HeartbeatRun::to_json).collect::<Vec<_>>(),
            "message": self.message.as_ref().map(HeartbeatMessage::to_json),
            "month_tokens": self.month_tokens,
            "preview": self.preview,
        })
    }

    /// v1 `heartbeatConfig`: the configure action this
    /// state (or its absence) starts from — opt-in,
    /// hourly, quiet 00:00-08:00.
    pub fn config(heartbeat: Option<&Self>) -> HeartbeatAction {
        HeartbeatAction::Configure {
            enabled: heartbeat.is_some_and(|h| h.enabled),
            interval_minutes: heartbeat.map_or(60, |h| h.interval_minutes),
            quiet_start: heartbeat.map_or(0, |h| h.quiet_start),
            quiet_end: heartbeat.map_or(8, |h| h.quiet_end),
        }
    }
}

/// One `pals.heartbeat` action (v1 `HeartbeatAction`,
/// flattened beside `pal_id` + `revision` on the wire).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeartbeatAction {
    /// Turn on/off + interval + quiet hours, whole.
    Configure {
        /// Turned on.
        enabled: bool,
        /// Minutes between checks (15..=1440 in the UI).
        interval_minutes: u32,
        /// Quiet from this local hour.
        quiet_start: u32,
        /// Quiet until this local hour.
        quiet_end: u32,
    },
    /// Save an idea to revisit ("Save idea").
    Remember {
        /// The idea (at most 240 chars in the UI).
        text: String,
    },
    /// Forget a saved idea.
    Forget {
        /// Idea id.
        id: String,
    },
    /// Dismiss the waiting suggestion.
    Dismiss {
        /// Message id.
        id: String,
    },
    /// Put the waiting suggestion off ("Later").
    Later {
        /// Message id.
        id: String,
    },
    /// Check now.
    Run,
}

impl HeartbeatAction {
    fn params(&self, pal_id: &str, revision: u64) -> Value {
        let mut map = Map::new();
        map.insert("pal_id".to_owned(), json!(pal_id));
        map.insert("revision".to_owned(), json!(revision));
        match self {
            Self::Configure {
                enabled,
                interval_minutes,
                quiet_start,
                quiet_end,
            } => {
                map.insert("action".to_owned(), json!("configure"));
                map.insert("enabled".to_owned(), json!(enabled));
                map.insert("interval_minutes".to_owned(), json!(interval_minutes));
                map.insert("quiet_start".to_owned(), json!(quiet_start));
                map.insert("quiet_end".to_owned(), json!(quiet_end));
            }
            Self::Remember { text } => {
                map.insert("action".to_owned(), json!("remember"));
                map.insert("text".to_owned(), json!(text));
            }
            Self::Forget { id } => {
                map.insert("action".to_owned(), json!("forget"));
                map.insert("id".to_owned(), json!(id));
            }
            Self::Dismiss { id } => {
                map.insert("action".to_owned(), json!("dismiss"));
                map.insert("id".to_owned(), json!(id));
            }
            Self::Later { id } => {
                map.insert("action".to_owned(), json!("later"));
                map.insert("id".to_owned(), json!(id));
            }
            Self::Run => {
                map.insert("action".to_owned(), json!("run"));
            }
        }
        Value::Object(map)
    }

    /// v1 `lessOften`: double the interval, capped at
    /// a day; other config fields ride unchanged.
    pub fn less_often(heartbeat: Option<&PalHeartbeat>) -> Self {
        match PalHeartbeat::config(heartbeat) {
            Self::Configure {
                enabled,
                interval_minutes,
                quiet_start,
                quiet_end,
            } => Self::Configure {
                enabled,
                interval_minutes: interval_minutes
                    .saturating_mul(2)
                    .min(HEARTBEAT_INTERVAL_MAX),
                quiet_start,
                quiet_end,
            },
            other => other,
        }
    }
}

/// v1 `heartbeatCard`: the waiting suggestion, only
/// for an active Pal in its canonical chat with
/// heartbeat on and the message left in that chat.
pub fn heartbeat_card<'a>(pal: Option<&'a Pal>, thread_id: &str) -> Option<&'a HeartbeatMessage> {
    let pal = pal?;
    let heartbeat = pal.heartbeat.as_ref()?;
    let message = heartbeat.message.as_ref()?;
    (pal.status == PalStatus::Active
        && pal.canonical_thread_id.as_deref() == Some(thread_id)
        && heartbeat.enabled
        && message.thread_id == thread_id)
        .then_some(message)
}

/// v1 `exploreHeartbeat`: the follow-up a card's
/// "Explore this" sends through the normal chat.
pub fn explore_heartbeat(text: &str) -> String {
    format!("Explore this idea and suggest a next step. Ask before taking any action.\n\n{text}")
}

/// v1 `formatHeartbeatInterval` (44e1640 #2447):
/// "30m", "1h", "1h 30m", "24h".
pub fn format_heartbeat_interval(minutes: u32) -> String {
    if minutes >= 60 && minutes.is_multiple_of(60) {
        format!("{}h", minutes / 60)
    } else if minutes > 60 {
        format!("{}h {}m", minutes / 60, minutes % 60)
    } else {
        format!("{minutes}m")
    }
}

/// v1 `heartbeatHour`: "08:00".
pub fn heartbeat_hour(hour: u32) -> String {
    format!("{hour:02}:00")
}

/// A starting point offered when creating a Pal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalPreset {
    /// Preset id.
    pub id: String,
    /// Suggested name.
    pub name: String,
    /// Suggested introduction.
    pub description: String,
    /// Suggested avatar.
    pub avatar: PalAvatar,
    /// Suggested hue.
    pub hue: Option<u32>,
    /// Suggested soul.
    pub soul: String,
}

impl PalPreset {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            id: id_field(value, "id")?,
            name: str_field(value, "name").to_owned(),
            description: str_field(value, "description").to_owned(),
            avatar: PalAvatar::parse(value.get("avatar")),
            hue: opt_u32(value, "hue"),
            soul: str_field(value, "soul").to_owned(),
        })
    }
}

/// `pals.list` answer: pinned first, then by last
/// activity, plus the create presets.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PalsListResult {
    /// The Pals, daemon order.
    pub pals: Vec<Pal>,
    /// Create presets.
    pub presets: Vec<PalPreset>,
}

impl PalsListResult {
    fn parse(value: &Value) -> Self {
        Self {
            pals: parse_rows(value, "pals", Pal::parse),
            presets: parse_rows(value, "presets", PalPreset::parse),
        }
    }
}

fn parse_rows<T>(value: &Value, key: &str, parse: fn(&Value) -> Option<T>) -> Vec<T> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|rows| rows.iter().filter_map(parse).collect())
        .unwrap_or_default()
}

/// `pals.open` answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalsOpenResult {
    /// The Pal (fresh copy).
    pub pal: Pal,
    /// Its canonical conversation, created when it had
    /// none.
    pub thread_id: String,
}

/// `pals.avatar.get` answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalAvatarImage {
    /// `image/png`, `image/jpeg` or `image/webp`.
    pub mime: String,
    /// Standard base64 bytes.
    pub data_base64: String,
    /// Upload revision these bytes belong to.
    pub revision: u32,
}

/// One profile version in `pals.versions`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalVersionSummary {
    /// Version number.
    pub version: u32,
    /// Where it came from.
    pub source: PalVersionSource,
    /// When it was made (ISO).
    pub created_at: String,
}

impl PalVersionSummary {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            version: u32_field(value, "version"),
            source: PalVersionSource::parse(str_field(value, "source")),
            created_at: str_field(value, "created_at").to_owned(),
        })
    }

    fn to_json(&self) -> Value {
        json!({
            "version": self.version,
            "source": self.source.as_str(),
            "created_at": self.created_at,
        })
    }
}

// ---- memory ----

/// Which memory store (tagged by `kind`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MemoryScope {
    /// "About you": account-level, every Pal may read.
    User,
    /// One Pal's own memory.
    Pal {
        /// The Pal.
        pal_id: String,
    },
    /// One project's shared memory (#2357).
    Project {
        /// The project.
        project_id: String,
    },
}

impl MemoryScope {
    /// Parse a scope object; `None` on an unknown kind
    /// or a Pal scope naming no Pal.
    pub fn parse(value: &Value) -> Option<Self> {
        match str_field(value, "kind") {
            "user" => Some(Self::User),
            "pal" => id_field(value, "pal_id").map(|pal_id| Self::Pal { pal_id }),
            "project" => {
                id_field(value, "project_id").map(|project_id| Self::Project { project_id })
            }
            _ => None,
        }
    }

    /// Wire shape.
    pub fn to_json(&self) -> Value {
        match self {
            Self::User => json!({ "kind": "user" }),
            Self::Pal { pal_id } => json!({ "kind": "pal", "pal_id": pal_id }),
            Self::Project { project_id } => {
                json!({ "kind": "project", "project_id": project_id })
            }
        }
    }

    /// Stable key (v1 `memoryScopeKey`): `user`,
    /// `pal:<id>` or `project:<id>`.
    pub fn key(&self) -> String {
        match self {
            Self::User => "user".to_owned(),
            Self::Pal { pal_id } => format!("pal:{pal_id}"),
            Self::Project { project_id } => format!("project:{project_id}"),
        }
    }
}

wire_enum! {
    /// What a memory entry is about (`type`).
    MemoryType {
        User => "user",
        Feedback => "feedback",
        Project => "project",
        Reference => "reference",
    }
}

impl MemoryType {
    /// Saved-memories group heading (v1
    /// `MEMORY_GROUPS`, in this order).
    pub fn label(&self) -> &str {
        match self {
            Self::User => "About you",
            Self::Feedback => "Preferences",
            Self::Project => "Projects",
            Self::Reference => "References",
            Self::Unknown(raw) => raw,
        }
    }
}

/// One saved-memory entry without its body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryEntrySummary {
    /// File name without `.md`, e.g.
    /// `feedback_short_answers`.
    pub name: String,
    /// Entry type.
    pub kind: MemoryType,
    /// Title.
    pub title: String,
    /// One-line description.
    pub description: String,
    /// Last change (ISO); the editor's optimistic-
    /// concurrency stamp.
    pub updated_at: String,
}

impl MemoryEntrySummary {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            name: id_field(value, "name")?,
            kind: MemoryType::parse(str_field(value, "type")),
            title: str_field(value, "title").to_owned(),
            description: str_field(value, "description").to_owned(),
            updated_at: str_field(value, "updated_at").to_owned(),
        })
    }
}

/// One saved-memory entry with its body
/// (`memory.read` / `memory.update` answer).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryEntry {
    /// Summary fields (flattened on the wire).
    pub summary: MemoryEntrySummary,
    /// Markdown body.
    pub body: String,
}

impl MemoryEntry {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            summary: MemoryEntrySummary::parse(value)?,
            body: str_field(value, "body").to_owned(),
        })
    }
}

/// One scope in `memory.scopes`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryScopeInfo {
    /// The scope.
    pub scope: MemoryScope,
    /// "About you", or the Pal's name.
    pub label: String,
    /// Entry count.
    pub entries: u32,
    /// Index size in bytes.
    pub index_bytes: u32,
    /// The Pal's memory switch; always true for the
    /// shared scope.
    pub enabled: bool,
}

impl MemoryScopeInfo {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            scope: MemoryScope::parse(value.get("scope")?)?,
            label: str_field(value, "label").to_owned(),
            entries: u32_field(value, "entries"),
            index_bytes: u32_field(value, "index_bytes"),
            enabled: bool_field(value, "enabled"),
        })
    }
}

/// One `memory.search` hit.
#[derive(Debug, Clone, PartialEq)]
pub struct MemorySearchHit {
    /// Scope the entry lives in.
    pub scope: MemoryScope,
    /// Summary fields (flattened on the wire).
    pub summary: MemoryEntrySummary,
    /// Short excerpt, matches wrapped in `**`.
    pub snippet: String,
    /// Relevance score.
    pub score: f64,
}

impl MemorySearchHit {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            scope: MemoryScope::parse(value.get("scope")?)?,
            summary: MemoryEntrySummary::parse(value)?,
            snippet: str_field(value, "snippet").to_owned(),
            score: value.get("score").and_then(Value::as_f64).unwrap_or(0.0),
        })
    }
}

// ---- groups ----

wire_enum! {
    /// Who answers a group message that mentions no Pal.
    PalGroupReplyMode {
        All => "all",
        Mentioned => "mentioned",
    }
}

wire_enum! {
    /// How the first circle of a broadcast round runs.
    PalGroupSpeakingMode {
        Auto => "auto",
        Sequential => "sequential",
    }
}

wire_enum! {
    /// A member's standing in one group.
    PalGroupMemberStatus {
        Active => "active",
        Inactive => "inactive",
    }
}

/// One member of a group, in answering order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalGroupMember {
    /// The Pal.
    pub pal_id: String,
    /// Active members answer; inactive stay listed.
    pub status: PalGroupMemberStatus,
    /// Model this Pal uses in this group instead of its
    /// own, when set.
    pub model: Option<PalModel>,
}

impl PalGroupMember {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            pal_id: id_field(value, "pal_id")?,
            status: value
                .get("status")
                .and_then(Value::as_str)
                .map_or_else(PalGroupMemberStatus::default, PalGroupMemberStatus::parse),
            model: value
                .get("settings")
                .and_then(|s| s.get("model"))
                .filter(|m| !m.is_null())
                .map(|m| PalModel::parse(Some(m))),
        })
    }

    fn to_json(&self) -> Value {
        let mut settings = Map::new();
        put(
            &mut settings,
            "model",
            self.model.as_ref().map(PalModel::to_json),
        );
        json!({
            "pal_id": self.pal_id,
            "status": self.status.as_str(),
            "settings": Value::Object(settings),
        })
    }
}

/// The round running in a group, when one is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalGroupRound {
    /// Round id.
    pub id: String,
    /// Pals taking part, in first order.
    pub responders: Vec<String>,
    /// Pals whose turn is running now.
    pub speaking: Vec<String>,
    /// Conversation each speaking Pal answers in, same
    /// order: where it waits / whose browser it uses.
    pub speaking_threads: Vec<String>,
    /// Pal messages posted so far this round.
    pub posted: u32,
    /// Round start (ISO).
    pub started_at: String,
    /// 0 for a user-started round; n for the nth
    /// "Keep talking" round.
    pub auto_round: u32,
}

impl PalGroupRound {
    fn parse(value: &Value) -> Option<Self> {
        if value.is_null() {
            return None;
        }
        Some(Self {
            id: str_field(value, "id").to_owned(),
            responders: str_list(value, "responders"),
            speaking: str_list(value, "speaking"),
            speaking_threads: str_list(value, "speaking_threads"),
            posted: u32_field(value, "posted"),
            started_at: str_field(value, "started_at").to_owned(),
            auto_round: u32_field(value, "auto_round"),
        })
    }
}

wire_enum! {
    /// A group plan's standing.
    PalGroupPlanStatus {
        Proposed => "proposed",
        Running => "running",
        Waiting => "waiting",
        Done => "done",
        Cancelled => "cancelled",
    }
}

impl PalGroupPlanStatus {
    /// Whether the plan still takes part in the group.
    pub fn is_open(&self) -> bool {
        matches!(self, Self::Proposed | Self::Running | Self::Waiting)
    }
}

wire_enum! {
    /// One plan step's standing.
    PalGroupPlanStepStatus {
        Pending => "pending",
        Running => "running",
        Done => "done",
        Failed => "failed",
    }
}

/// One step of a group plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalGroupPlanStep {
    /// Pal who does it.
    pub pal_id: String,
    /// What it produces (at most 80 characters).
    pub task: String,
    /// Step standing.
    pub status: PalGroupPlanStepStatus,
    /// User messages waiting to reach this step's Pal.
    pub pending_notes: u32,
}

impl PalGroupPlanStep {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            pal_id: id_field(value, "pal_id")?,
            task: str_field(value, "task").to_owned(),
            status: value.get("status").and_then(Value::as_str).map_or_else(
                PalGroupPlanStepStatus::default,
                PalGroupPlanStepStatus::parse,
            ),
            pending_notes: u32_field(value, "pending_notes"),
        })
    }
}

/// The organizer's plan ("division of work") for one
/// group request: at most six steps, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalGroupPlan {
    /// Plan id.
    pub id: String,
    /// Group it belongs to.
    pub group_id: String,
    /// Pal who proposed it.
    pub organizer_pal_id: String,
    /// User message the plan answers (`seq`).
    pub request_seq: u64,
    /// Plan standing.
    pub status: PalGroupPlanStatus,
    /// Step running or last run, from 0.
    pub current_step: Option<u32>,
    /// Steps in order.
    pub steps: Vec<PalGroupPlanStep>,
    /// Folder every step works in, once started.
    pub work_dir: Option<String>,
    /// Proposed (ISO).
    pub created_at: String,
    /// Last change (ISO).
    pub updated_at: String,
}

impl PalGroupPlan {
    fn parse(value: &Value) -> Option<Self> {
        if value.is_null() {
            return None;
        }
        Some(Self {
            id: id_field(value, "id")?,
            group_id: str_field(value, "group_id").to_owned(),
            organizer_pal_id: str_field(value, "organizer_pal_id").to_owned(),
            request_seq: u64_field(value, "request_seq"),
            status: value
                .get("status")
                .and_then(Value::as_str)
                .map_or_else(PalGroupPlanStatus::default, PalGroupPlanStatus::parse),
            current_step: opt_u32(value, "current_step"),
            steps: parse_rows(value, "steps", PalGroupPlanStep::parse),
            work_dir: opt_str(value, "work_dir"),
            created_at: str_field(value, "created_at").to_owned(),
            updated_at: str_field(value, "updated_at").to_owned(),
        })
    }
}

wire_enum! {
    /// `pals.groups.plan.act` action.
    PalGroupPlanAction {
        Start => "start",
        Dismiss => "dismiss",
        Continue => "continue",
        Retry => "retry",
        Stop => "stop",
    }
}

/// One edit to a proposed plan step
/// (`pals.groups.plan.edit`, tagged by `kind`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PalGroupPlanStepEdit {
    /// Take the step out (one step must stay).
    Remove,
    /// Give the step to another active Pal.
    Reassign {
        /// The Pal who takes it.
        pal_id: String,
    },
}

impl PalGroupPlanStepEdit {
    fn to_json(&self) -> Value {
        match self {
            Self::Remove => json!({ "kind": "remove" }),
            Self::Reassign { pal_id } => json!({ "kind": "reassign", "pal_id": pal_id }),
        }
    }
}

/// A file attached to a group message: an uploaded
/// asset, as a thread attachment names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalGroupAttachment {
    /// Uploaded asset id.
    pub asset_id: String,
    /// File name.
    pub name: String,
    /// Media type.
    pub media_type: String,
    /// Size in bytes.
    pub size: u64,
}

impl PalGroupAttachment {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            asset_id: id_field(value, "asset_id")?,
            name: str_field(value, "name").to_owned(),
            media_type: str_field(value, "media_type").to_owned(),
            size: u64_field(value, "size"),
        })
    }

    fn to_json(&self) -> Value {
        json!({
            "asset_id": self.asset_id,
            "name": self.name,
            "media_type": self.media_type,
            "size": self.size,
        })
    }
}

/// Who wrote a group message (tagged by `kind`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PalGroupAuthor {
    /// The user.
    User,
    /// One Pal.
    Pal {
        /// The Pal.
        pal_id: String,
    },
    /// Koko itself (a round-end marker).
    System,
    /// A kind from a newer daemon, kept verbatim.
    Unknown {
        /// The unrecognised `kind`.
        kind: String,
    },
}

impl PalGroupAuthor {
    fn parse(value: Option<&Value>) -> Self {
        let Some(value) = value else {
            return Self::Unknown {
                kind: String::new(),
            };
        };
        match str_field(value, "kind") {
            "user" => Self::User,
            "pal" => Self::Pal {
                pal_id: str_field(value, "pal_id").to_owned(),
            },
            "system" => Self::System,
            other => Self::Unknown {
                kind: other.to_owned(),
            },
        }
    }
}

wire_enum! {
    /// What a group timeline entry is.
    PalGroupMessageKind {
        Message => "message",
        Notice => "notice",
        RoundEnd => "round_end",
        Plan => "plan",
        PlanEnd => "plan_end",
    }
}

wire_enum! {
    /// Why a group notice line was posted.
    PalGroupNotice {
        MemberUnavailable => "member_unavailable",
        MemberFailed => "member_failed",
        MemberTimeout => "member_timeout",
        PlanFailed => "plan_failed",
        PlanStopped => "plan_stopped",
    }
}

/// One entry in a group timeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalGroupMessage {
    /// Message id.
    pub id: String,
    /// Group it belongs to.
    pub group_id: String,
    /// Timeline position, from 1, without gaps.
    pub seq: u64,
    /// Author.
    pub author: PalGroupAuthor,
    /// Text (may be empty when files are attached).
    pub text: String,
    /// Pals addressed; for a round end, that round's
    /// Pals.
    pub mentions: Vec<String>,
    /// The user addressed everyone (`@everyone`).
    pub mention_all: bool,
    /// Entry kind.
    pub kind: PalGroupMessageKind,
    /// Notice reason, on notice entries.
    pub notice: Option<PalGroupNotice>,
    /// Posted (ISO).
    pub created_at: String,
    /// Files the user attached.
    pub attachments: Vec<PalGroupAttachment>,
    /// Plan a plan entry / hand-off / plan end belongs
    /// to.
    pub plan_id: Option<String>,
    /// Files a plan step made or changed, relative to
    /// the plan folder.
    pub files: Vec<String>,
}

impl PalGroupMessage {
    fn parse(value: &Value) -> Option<Self> {
        if value.is_null() {
            return None;
        }
        Some(Self {
            id: id_field(value, "id")?,
            group_id: str_field(value, "group_id").to_owned(),
            seq: u64_field(value, "seq"),
            author: PalGroupAuthor::parse(value.get("author")),
            text: str_field(value, "text").to_owned(),
            mentions: str_list(value, "mentions"),
            mention_all: bool_field(value, "mention_all"),
            kind: value
                .get("kind")
                .and_then(Value::as_str)
                .map_or_else(PalGroupMessageKind::default, PalGroupMessageKind::parse),
            notice: value
                .get("notice")
                .and_then(Value::as_str)
                .map(PalGroupNotice::parse),
            created_at: str_field(value, "created_at").to_owned(),
            attachments: parse_rows(value, "attachments", PalGroupAttachment::parse),
            plan_id: opt_str(value, "plan_id"),
            files: str_list(value, "files"),
        })
    }
}

/// A Pal group chat as clients see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalGroup {
    /// Group id.
    pub id: String,
    /// Name.
    pub name: String,
    /// Who answers an unmentioned message.
    pub reply_mode: PalGroupReplyMode,
    /// How a broadcast round's first circle runs.
    pub speaking_mode: PalGroupSpeakingMode,
    /// Members in answering order.
    pub members: Vec<PalGroupMember>,
    /// Rules every Pal follows in this group.
    pub group_prompt: String,
    /// Created (ISO).
    pub created_at: String,
    /// Last change (ISO).
    pub updated_at: String,
    /// The running round, when one is.
    pub round: Option<PalGroupRound>,
    /// Newest message, for lists.
    pub last_message: Option<Box<PalGroupMessage>>,
    /// Pal who splits work into a plan, when set.
    pub organizer_pal_id: Option<String>,
    /// After a round, the same Pals go on by themselves
    /// for a few more rounds.
    pub keep_talking: bool,
    /// A plan's next step starts by itself.
    pub auto_continue_plan: bool,
    /// The plan proposed, running or waiting.
    pub plan: Option<PalGroupPlan>,
    /// Organizer deciding whether to split the newest
    /// request, while it does.
    pub planning: Option<String>,
}

impl PalGroup {
    /// Parse one group; `None` when it names no usable
    /// id.
    pub fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            id: id_field(value, "id")?,
            name: str_field(value, "name").to_owned(),
            reply_mode: value
                .get("reply_mode")
                .and_then(Value::as_str)
                .map_or_else(PalGroupReplyMode::default, PalGroupReplyMode::parse),
            speaking_mode: value
                .get("speaking_mode")
                .and_then(Value::as_str)
                .map_or_else(PalGroupSpeakingMode::default, PalGroupSpeakingMode::parse),
            members: parse_rows(value, "members", PalGroupMember::parse),
            group_prompt: str_field(value, "group_prompt").to_owned(),
            created_at: str_field(value, "created_at").to_owned(),
            updated_at: str_field(value, "updated_at").to_owned(),
            round: value.get("round").and_then(PalGroupRound::parse),
            last_message: value
                .get("last_message")
                .and_then(PalGroupMessage::parse)
                .map(Box::new),
            organizer_pal_id: opt_str(value, "organizer_pal_id"),
            keep_talking: bool_field(value, "keep_talking"),
            auto_continue_plan: bool_field(value, "auto_continue_plan"),
            plan: value.get("plan").and_then(PalGroupPlan::parse),
            planning: opt_str(value, "planning"),
        })
    }
}

/// `pals.groups.messages` answer: one page, oldest
/// first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PalGroupsMessagesResult {
    /// The page.
    pub messages: Vec<PalGroupMessage>,
    /// More messages exist beyond this page in the
    /// direction read.
    pub has_more: bool,
}

// ---- drafts + learning ----

/// One skill a draft suggests; written to
/// `skills/<slug>/SKILL.md` when the draft is applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalDraftSkill {
    /// Folder name: lowercase ASCII kebab case.
    pub slug: String,
    /// Skill name.
    pub name: String,
    /// When to use it.
    pub description: String,
    /// The method, as Markdown steps.
    pub steps: String,
}

impl PalDraftSkill {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            slug: id_field(value, "slug")?,
            name: str_field(value, "name").to_owned(),
            description: str_field(value, "description").to_owned(),
            steps: str_field(value, "steps").to_owned(),
        })
    }
}

/// A Pal drafted from a description
/// (`pals.drafts.create`). Nothing exists until
/// `pals.create` applies it by `draft_id`; drafts live
/// in the daemon for an hour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalDraft {
    /// Draft id to pass to `pals.create`.
    pub draft_id: String,
    /// When it stops being applicable (ISO).
    pub expires_at: String,
    /// Suggested name (or the name the user gave).
    pub name: String,
    /// First-person self-introduction.
    pub description: String,
    /// Background sketch.
    pub background: String,
    /// Conversation style.
    pub conversation_style: String,
    /// The soul the Pal gets.
    pub soul: String,
    /// Suggested emoji avatar (no image generation).
    pub avatar: PalAvatar,
    /// Suggested skills, at most eight.
    pub skills: Vec<PalDraftSkill>,
}

impl PalDraft {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            draft_id: id_field(value, "draft_id")?,
            expires_at: str_field(value, "expires_at").to_owned(),
            name: str_field(value, "name").to_owned(),
            description: str_field(value, "description").to_owned(),
            background: str_field(value, "background").to_owned(),
            conversation_style: str_field(value, "conversation_style").to_owned(),
            soul: str_field(value, "soul").to_owned(),
            avatar: PalAvatar::parse(value.get("avatar")),
            skills: parse_rows(value, "skills", PalDraftSkill::parse),
        })
    }
}

wire_enum! {
    /// Which background learning job ran.
    PalLearningJob {
        Review => "review",
        Tidy => "tidy",
    }
}

wire_enum! {
    /// How a learning run ended.
    PalLearningOutcome {
        Running => "running",
        Updated => "updated",
        NoChanges => "no_changes",
        Failed => "failed",
    }
}

/// One run of a learning job for a Pal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalLearningRun {
    /// Which job.
    pub job: PalLearningJob,
    /// Started (ISO).
    pub started_at: String,
    /// Finished (ISO), absent while running.
    pub finished_at: Option<String>,
    /// How it ended.
    pub outcome: PalLearningOutcome,
    /// The user started it ("Run review now").
    pub manual: bool,
    /// What it reported, or why it failed, in a line.
    pub summary: Option<String>,
}

impl PalLearningRun {
    fn parse(value: &Value) -> Option<Self> {
        if value.is_null() {
            return None;
        }
        Some(Self {
            job: PalLearningJob::parse(str_field(value, "job")),
            started_at: str_field(value, "started_at").to_owned(),
            finished_at: opt_str(value, "finished_at"),
            outcome: PalLearningOutcome::parse(str_field(value, "outcome")),
            manual: bool_field(value, "manual"),
            summary: opt_str(value, "summary"),
        })
    }
}

/// A Pal's learning switches and last runs
/// (`pals.learning.get/set/run` answer). A change is
/// announced with `pals.changed` for the Pal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalLearningState {
    /// The Pal.
    pub pal_id: String,
    /// Nightly review on (runs only while memory is
    /// on).
    pub nightly_review: bool,
    /// The Pal's memory is on.
    pub memory_enabled: bool,
    /// Weekly memory tidy on (one switch, every Pal).
    pub weekly_tidy: bool,
    /// A review or tidy of this Pal is running now.
    pub running: bool,
    /// Last nightly review.
    pub last_review: Option<PalLearningRun>,
    /// Last weekly tidy touching this Pal.
    pub last_tidy: Option<PalLearningRun>,
}

impl PalLearningState {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            pal_id: id_field(value, "pal_id")?,
            nightly_review: bool_field(value, "nightly_review"),
            memory_enabled: bool_field(value, "memory_enabled"),
            weekly_tidy: bool_field(value, "weekly_tidy"),
            running: bool_field(value, "running"),
            last_review: value.get("last_review").and_then(PalLearningRun::parse),
            last_tidy: value.get("last_tidy").and_then(PalLearningRun::parse),
        })
    }
}

// ---- chat apps (channels) ----

wire_enum! {
    /// Chat app a connection joins.
    PalChannelProvider {
        Slack => "slack",
        Telegram => "telegram",
        Discord => "discord",
    }
}

impl PalChannelProvider {
    /// Display name.
    pub fn label(&self) -> &str {
        match self {
            Self::Slack => "Slack",
            Self::Telegram => "Telegram",
            Self::Discord => "Discord",
            Self::Unknown(raw) => raw,
        }
    }

    /// Slack needs an app-level token for Socket Mode
    /// besides the bot token.
    pub fn needs_app_token(&self) -> bool {
        matches!(self, Self::Slack)
    }
}

wire_enum! {
    /// Whether a connection is running right now.
    PalChannelStatus {
        Stopped => "stopped",
        Connecting => "connecting",
        Connected => "connected",
        Error => "error",
    }
}

wire_enum! {
    /// Who besides the owner may talk to the Pal.
    PalChannelAudience {
        Owner => "owner",
        Listed => "listed",
        Anyone => "anyone",
    }
}

wire_enum! {
    /// When the Pal answers in a group chat or channel.
    PalChannelGroupReplies {
        Mentioned => "mentioned",
        Ambient => "ambient",
    }
}

wire_enum! {
    /// What a guest turn may do with tools.
    PalChannelGuestAccess {
        AskOwner => "ask_owner",
        Auto => "auto",
        SameAsOwner => "same_as_owner",
    }
}

wire_enum! {
    /// Whether a token is stored. Values never leave
    /// the daemon.
    PalChannelSecretState {
        Missing => "missing",
        Set => "set",
    }
}

/// Whether each token is stored.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PalChannelSecrets {
    /// Bot token state.
    pub bot_token: PalChannelSecretState,
    /// Slack app-level token state; absent on other
    /// providers.
    pub app_token: Option<PalChannelSecretState>,
}

impl PalChannelSecrets {
    fn parse(value: Option<&Value>) -> Self {
        let Some(value) = value else {
            return Self::default();
        };
        Self {
            bot_token: value
                .get("bot_token")
                .and_then(Value::as_str)
                .map_or_else(PalChannelSecretState::default, PalChannelSecretState::parse),
            app_token: value
                .get("app_token")
                .and_then(Value::as_str)
                .map(PalChannelSecretState::parse),
        }
    }
}

/// One chat-app connection: one Pal, one bot, one app.
/// Outbound only; the owner hosts nothing public.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalChannel {
    /// Connection id.
    pub id: String,
    /// The Pal it talks to.
    pub pal_id: String,
    /// Chat app.
    pub provider: PalChannelProvider,
    /// Connection label.
    pub label: String,
    /// Turned on.
    pub enabled: bool,
    /// Running state.
    pub status: PalChannelStatus,
    /// Why it is in error/stopped, in plain words.
    pub status_reason: Option<String>,
    /// The bot's own name on the platform, once
    /// connected.
    pub bot_name: Option<String>,
    /// Owner's user id(s) on this platform; their
    /// messages are owner turns.
    pub owner_user_ids: Vec<String>,
    /// Who besides the owner may talk.
    pub audience: PalChannelAudience,
    /// Listed users (audience `listed`/`anyone`).
    pub allowed_user_ids: Vec<String>,
    /// Group chats/channels it may talk in. Empty:
    /// only the owner, anywhere.
    pub allowed_chat_ids: Vec<String>,
    /// Group reply behaviour.
    pub group_replies: PalChannelGroupReplies,
    /// Guest tool access.
    pub guest_access: PalChannelGuestAccess,
    /// Guests may use the Pal's own memory (never
    /// "About you").
    pub guest_memory: bool,
    /// Guest replies in a row before it waits for the
    /// owner.
    pub guest_reply_limit: u32,
    /// Token states (never values).
    pub secrets: PalChannelSecrets,
    /// Created (ISO).
    pub created_at: String,
    /// Last change (ISO).
    pub updated_at: String,
}

impl PalChannel {
    /// Parse one connection; `None` without a usable
    /// id.
    pub fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            id: id_field(value, "id")?,
            pal_id: str_field(value, "pal_id").to_owned(),
            provider: PalChannelProvider::parse(str_field(value, "provider")),
            label: str_field(value, "label").to_owned(),
            enabled: bool_field(value, "enabled"),
            status: value
                .get("status")
                .and_then(Value::as_str)
                .map_or_else(PalChannelStatus::default, PalChannelStatus::parse),
            status_reason: opt_str(value, "status_reason"),
            bot_name: opt_str(value, "bot_name"),
            owner_user_ids: str_list(value, "owner_user_ids"),
            audience: value
                .get("audience")
                .and_then(Value::as_str)
                .map_or_else(PalChannelAudience::default, PalChannelAudience::parse),
            allowed_user_ids: str_list(value, "allowed_user_ids"),
            allowed_chat_ids: str_list(value, "allowed_chat_ids"),
            group_replies: value
                .get("group_replies")
                .and_then(Value::as_str)
                .map_or_else(
                    PalChannelGroupReplies::default,
                    PalChannelGroupReplies::parse,
                ),
            guest_access: value
                .get("guest_access")
                .and_then(Value::as_str)
                .map_or_else(PalChannelGuestAccess::default, PalChannelGuestAccess::parse),
            guest_memory: bool_field(value, "guest_memory"),
            guest_reply_limit: u32_field(value, "guest_reply_limit"),
            secrets: PalChannelSecrets::parse(value.get("secrets")),
            created_at: str_field(value, "created_at").to_owned(),
            updated_at: str_field(value, "updated_at").to_owned(),
        })
    }
}

/// `pals.channels.test` answer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PalChannelTestResult {
    /// The tokens check out with the platform.
    pub ok: bool,
    /// The bot's own name, when the check reached it.
    pub bot_name: Option<String>,
    /// What is wrong, in plain words, when not `ok`.
    pub problem: Option<String>,
}

// ---- packages + move ----

/// Capability switches a package may set. No model: a
/// model is chosen on each computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalPackageCapabilities {
    /// Memory switch.
    pub memory: bool,
    /// Tasks switch.
    pub tasks: bool,
    /// Automations switch.
    pub automations: bool,
    /// Own-skills switch.
    pub own_skills: bool,
}

impl Default for PalPackageCapabilities {
    fn default() -> Self {
        Self {
            memory: true,
            tasks: true,
            automations: true,
            own_skills: true,
        }
    }
}

impl PalPackageCapabilities {
    fn parse(value: Option<&Value>) -> Self {
        let Some(value) = value else {
            return Self::default();
        };
        Self {
            memory: bool_default_true(value, "memory"),
            tasks: bool_default_true(value, "tasks"),
            automations: bool_default_true(value, "automations"),
            own_skills: bool_default_true(value, "own_skills"),
        }
    }

    fn to_json(&self) -> Value {
        json!({
            "memory": self.memory,
            "tasks": self.tasks,
            "automations": self.automations,
            "own_skills": self.own_skills,
        })
    }
}

wire_enum! {
    /// How a bundled package file's `content` is coded.
    PalPackageEncoding {
        Utf8 => "utf8",
        Base64 => "base64",
    }
}

/// One bundled file in a package. Paths use `/` and
/// stay inside the package (`SOUL.md`, `skills/..`,
/// `avatar.png`, ..).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalPackageFile {
    /// Package-relative path.
    pub path: String,
    /// Content coding.
    pub encoding: PalPackageEncoding,
    /// File text, or base64 bytes.
    pub content: String,
}

impl PalPackageFile {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            path: id_field(value, "path")?,
            encoding: value
                .get("encoding")
                .and_then(Value::as_str)
                .map_or_else(PalPackageEncoding::default, PalPackageEncoding::parse),
            content: str_field(value, "content").to_owned(),
        })
    }

    fn to_json(&self) -> Value {
        json!({
            "path": self.path,
            "encoding": self.encoding.as_str(),
            "content": self.content,
        })
    }
}

/// When a routine runs (schedule `timing`, tagged by
/// `kind`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleTiming {
    /// One run at this moment (ISO).
    Once {
        /// Run moment.
        at: String,
    },
    /// Every `hours` hours of elapsed time from `from`.
    EveryHours {
        /// Interval hours.
        hours: u32,
        /// Counted from (ISO).
        from: String,
    },
    /// `minutes` after the previous run finishes.
    AfterFinish {
        /// Interval minutes.
        minutes: u32,
    },
    /// Every day at `time` (`HH:MM`).
    Daily {
        /// Time of day.
        time: String,
    },
    /// On the chosen weekdays (0 is Sunday) at `time`.
    Weekly {
        /// Weekdays, 0 = Sunday.
        days: Vec<u32>,
        /// Time of day.
        time: String,
    },
    /// A five-field cron line.
    Cron {
        /// Cron expression.
        expr: String,
    },
    /// A kind from a newer daemon, kept verbatim so a
    /// package carrying it round-trips untouched.
    Unknown(Value),
}

impl ScheduleTiming {
    fn parse(value: &Value) -> Self {
        match str_field(value, "kind") {
            "once" => Self::Once {
                at: str_field(value, "at").to_owned(),
            },
            "every_hours" => Self::EveryHours {
                hours: u32_field(value, "hours"),
                from: str_field(value, "from").to_owned(),
            },
            "after_finish" => Self::AfterFinish {
                minutes: u32_field(value, "minutes"),
            },
            "daily" => Self::Daily {
                time: str_field(value, "time").to_owned(),
            },
            "weekly" => Self::Weekly {
                days: value
                    .get("days")
                    .and_then(Value::as_array)
                    .map(|rows| {
                        rows.iter()
                            .filter_map(Value::as_u64)
                            .filter_map(|n| u32::try_from(n).ok())
                            .collect()
                    })
                    .unwrap_or_default(),
                time: str_field(value, "time").to_owned(),
            },
            "cron" => Self::Cron {
                expr: str_field(value, "expr").to_owned(),
            },
            _ => Self::Unknown(value.clone()),
        }
    }

    pub(crate) fn to_json(&self) -> Value {
        match self {
            Self::Once { at } => json!({ "kind": "once", "at": at }),
            Self::EveryHours { hours, from } => {
                json!({ "kind": "every_hours", "hours": hours, "from": from })
            }
            Self::AfterFinish { minutes } => {
                json!({ "kind": "after_finish", "minutes": minutes })
            }
            Self::Daily { time } => json!({ "kind": "daily", "time": time }),
            Self::Weekly { days, time } => {
                json!({ "kind": "weekly", "days": days, "time": time })
            }
            Self::Cron { expr } => json!({ "kind": "cron", "expr": expr }),
            Self::Unknown(raw) => raw.clone(),
        }
    }
}

/// A routine a package brings. A package's routines
/// always arrive off; a move keeps the user's choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalPackageRoutine {
    /// Routine name.
    pub name: String,
    /// What it asks the Pal to do.
    pub prompt: String,
    /// When it runs.
    pub timing: ScheduleTiming,
    /// IANA zone; empty uses the computer's own.
    pub time_zone: String,
    /// On or off.
    pub enabled: bool,
}

impl PalPackageRoutine {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            name: str_field(value, "name").to_owned(),
            prompt: str_field(value, "prompt").to_owned(),
            timing: ScheduleTiming::parse(value.get("timing")?),
            time_zone: str_field(value, "time_zone").to_owned(),
            enabled: bool_field(value, "enabled"),
        })
    }

    fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("name".to_owned(), json!(self.name));
        map.insert("prompt".to_owned(), json!(self.prompt));
        map.insert("timing".to_owned(), self.timing.to_json());
        if !self.time_zone.is_empty() {
            map.insert("time_zone".to_owned(), json!(self.time_zone));
        }
        map.insert("enabled".to_owned(), json!(self.enabled));
        Value::Object(map)
    }
}

/// The `.kokopal` file itself: a JSON manifest carrying
/// every bundled file inline, each listed in
/// `integrity` with its SHA-256.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalPackage {
    /// Always `koko.pal`.
    pub format: String,
    /// Format version.
    pub format_version: u32,
    /// Names the package across versions.
    pub package_id: String,
    /// Such as `1.2.0`.
    pub package_version: String,
    /// Pal name.
    pub name: String,
    /// Introduction.
    pub description: String,
    /// Emoji/preset avatar; an image avatar is the
    /// `avatar.*` file instead.
    pub avatar: Option<PalAvatar>,
    /// Hue.
    pub hue: Option<u32>,
    /// Capability switches it asks for.
    pub capabilities: PalPackageCapabilities,
    /// First-use welcome.
    pub welcome: Option<String>,
    /// Routines it brings (off on install).
    pub routines: Vec<PalPackageRoutine>,
    /// Bundled files.
    pub files: Vec<PalPackageFile>,
    /// Path -> SHA-256 of decoded bytes, lowercase hex.
    pub integrity: BTreeMap<String, String>,
    /// Exported (ISO), when stamped.
    pub created_at: Option<String>,
}

impl PalPackage {
    /// Parse a package object (the `package` field of
    /// `peer.pals.adopt`; inspect/install take the file
    /// text instead and let the daemon parse it).
    pub fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            format: str_field(value, "format").to_owned(),
            format_version: u32_field(value, "format_version"),
            package_id: id_field(value, "package_id")?,
            package_version: str_field(value, "package_version").to_owned(),
            name: str_field(value, "name").to_owned(),
            description: str_field(value, "description").to_owned(),
            avatar: value
                .get("avatar")
                .filter(|a| !a.is_null())
                .map(|a| PalAvatar::parse(Some(a))),
            hue: opt_u32(value, "hue"),
            capabilities: PalPackageCapabilities::parse(value.get("capabilities")),
            welcome: opt_str(value, "welcome"),
            routines: parse_rows(value, "routines", PalPackageRoutine::parse),
            files: parse_rows(value, "files", PalPackageFile::parse),
            integrity: value
                .get("integrity")
                .and_then(Value::as_object)
                .map(|rows| {
                    rows.iter()
                        .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_owned())))
                        .collect()
                })
                .unwrap_or_default(),
            created_at: opt_str(value, "created_at"),
        })
    }

    /// Wire shape.
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("format".to_owned(), json!(self.format));
        map.insert("format_version".to_owned(), json!(self.format_version));
        map.insert("package_id".to_owned(), json!(self.package_id));
        map.insert("package_version".to_owned(), json!(self.package_version));
        map.insert("name".to_owned(), json!(self.name));
        map.insert("description".to_owned(), json!(self.description));
        put(
            &mut map,
            "avatar",
            self.avatar.as_ref().map(PalAvatar::to_json),
        );
        put(&mut map, "hue", self.hue.map(|h| json!(h)));
        map.insert("capabilities".to_owned(), self.capabilities.to_json());
        put_str(&mut map, "welcome", &self.welcome);
        if !self.routines.is_empty() {
            map.insert(
                "routines".to_owned(),
                Value::Array(
                    self.routines
                        .iter()
                        .map(PalPackageRoutine::to_json)
                        .collect(),
                ),
            );
        }
        map.insert(
            "files".to_owned(),
            Value::Array(self.files.iter().map(PalPackageFile::to_json).collect()),
        );
        map.insert("integrity".to_owned(), json!(self.integrity));
        put_str(&mut map, "created_at", &self.created_at);
        Value::Object(map)
    }
}

wire_enum! {
    /// What something left out of a transfer was.
    PalGapKind {
        Memory => "memory",
        Knowledge => "knowledge",
        Skill => "skill",
        Routine => "routine",
        Avatar => "avatar",
        Conversation => "conversation",
        UserContext => "user_context",
        Profile => "profile",
    }
}

/// Something an export/install/update/move could not
/// carry, and why. Gaps are reported, never dropped
/// silently.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalTransferGap {
    /// What was left out.
    pub kind: PalGapKind,
    /// The file, entry or routine.
    pub item: String,
    /// Why it stayed behind.
    pub reason: String,
}

impl PalTransferGap {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            kind: PalGapKind::parse(str_field(value, "kind")),
            item: str_field(value, "item").to_owned(),
            reason: str_field(value, "reason").to_owned(),
        })
    }
}

fn parse_gaps(value: &Value) -> Vec<PalTransferGap> {
    parse_rows(value, "gaps", PalTransferGap::parse)
}

/// One skill a package holds, for the inspect summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalPackageSkillInfo {
    /// Skill folder slug.
    pub slug: String,
    /// Skill name.
    pub name: String,
    /// When to use it.
    pub description: String,
    /// Bundled file count.
    pub files: u32,
}

impl PalPackageSkillInfo {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            slug: id_field(value, "slug")?,
            name: str_field(value, "name").to_owned(),
            description: str_field(value, "description").to_owned(),
            files: u32_field(value, "files"),
        })
    }
}

/// A Pal on this computer installed from the same
/// package (inspect offers Update for it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalPackageInstalled {
    /// Installed Pal id.
    pub pal_id: String,
    /// Its current name.
    pub name: String,
    /// Package version it came from.
    pub package_version: String,
}

/// What a package holds and asks for, read without
/// installing it (`pals.packages.inspect`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalPackageSummary {
    /// Package id.
    pub package_id: String,
    /// Package version.
    pub package_version: String,
    /// Format version.
    pub format_version: u32,
    /// Pal name.
    pub name: String,
    /// Introduction.
    pub description: String,
    /// Emoji/preset avatar.
    pub avatar: Option<PalAvatar>,
    /// Hue.
    pub hue: Option<u32>,
    /// It brings an avatar image file.
    pub has_image: bool,
    /// Soul length in characters.
    pub soul_chars: u32,
    /// It brings a system prompt.
    pub has_system_prompt: bool,
    /// It brings what the Pal knew about its exporter.
    pub includes_user_context: bool,
    /// Capability switches it asks for.
    pub capabilities: PalPackageCapabilities,
    /// Skills it holds.
    pub skills: Vec<PalPackageSkillInfo>,
    /// Knowledge document titles.
    pub knowledge: Vec<String>,
    /// Memory entries it brings.
    pub memories: u32,
    /// Routines it brings (off on install).
    pub routines: Vec<PalPackageRoutine>,
    /// First-use welcome.
    pub welcome: Option<String>,
    /// Bundled file count.
    pub file_count: u32,
    /// Decoded bytes of every bundled file.
    pub content_bytes: u64,
    /// Same-package Pal already here, when any.
    pub installed: Option<PalPackageInstalled>,
}

impl PalPackageSummary {
    fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            package_id: id_field(value, "package_id")?,
            package_version: str_field(value, "package_version").to_owned(),
            format_version: u32_field(value, "format_version"),
            name: str_field(value, "name").to_owned(),
            description: str_field(value, "description").to_owned(),
            avatar: value
                .get("avatar")
                .filter(|a| !a.is_null())
                .map(|a| PalAvatar::parse(Some(a))),
            hue: opt_u32(value, "hue"),
            has_image: bool_field(value, "has_image"),
            soul_chars: u32_field(value, "soul_chars"),
            has_system_prompt: bool_field(value, "has_system_prompt"),
            includes_user_context: bool_field(value, "includes_user_context"),
            capabilities: PalPackageCapabilities::parse(value.get("capabilities")),
            skills: parse_rows(value, "skills", PalPackageSkillInfo::parse),
            knowledge: str_list(value, "knowledge"),
            memories: u32_field(value, "memories"),
            routines: parse_rows(value, "routines", PalPackageRoutine::parse),
            welcome: opt_str(value, "welcome"),
            file_count: u32_field(value, "file_count"),
            content_bytes: u64_field(value, "content_bytes"),
            installed: value.get("installed").and_then(|i| {
                if i.is_null() {
                    None
                } else {
                    Some(PalPackageInstalled {
                        pal_id: id_field(i, "pal_id")?,
                        name: str_field(i, "name").to_owned(),
                        package_version: str_field(i, "package_version").to_owned(),
                    })
                }
            }),
        })
    }
}

/// `pals.packages.export` answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalsPackagesExportResult {
    /// Suggested file name, ending in `.kokopal`.
    pub file_name: String,
    /// The package file's text, to save as-is.
    pub package: String,
    /// What it holds.
    pub summary: PalPackageSummary,
    /// What stayed behind.
    pub gaps: Vec<PalTransferGap>,
}

/// `pals.packages.install` answer. Installing makes a
/// new Pal with routines off and never widens what a
/// Pal may do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalsPackagesInstallResult {
    /// The new Pal.
    pub pal: Pal,
    /// Routines added, all switched off.
    pub routines_added: u32,
    /// First-use welcome.
    pub welcome: Option<String>,
    /// What stayed behind.
    pub gaps: Vec<PalTransferGap>,
}

/// `pals.packages.update` answer. An update keeps the
/// user's edits (soul, memory, user context, history,
/// routine choices).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalsPackagesUpdateResult {
    /// The updated Pal.
    pub pal: Pal,
    /// Package version now installed.
    pub package_version: String,
    /// What the update changed.
    pub updated: Vec<String>,
    /// What the user changed and it left as it was.
    pub kept: Vec<String>,
    /// New routines added, switched off.
    pub routines_added: u32,
    /// What stayed behind.
    pub gaps: Vec<PalTransferGap>,
}

/// `pals.move` answer. The Pal leaves this computer
/// only after the new one confirmed; its old
/// conversation stays here as an ordinary chat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalsMoveResult {
    /// Member it moved to.
    pub machine_id: String,
    /// That computer's name.
    pub machine_name: String,
    /// The Pal on its new computer.
    pub pal_id: String,
    /// Its new conversation there.
    pub thread_id: Option<String>,
    /// Messages carried into the new conversation.
    pub carried_messages: u32,
    /// Old conversation, kept here as an ordinary chat.
    pub kept_thread_id: Option<String>,
    /// What stayed behind.
    pub gaps: Vec<PalTransferGap>,
}

/// Where a package-installed Pal came from, and the
/// hashes of what the package last brought (so an
/// update can tell user edits from its own).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalPackageOrigin {
    /// Package id.
    pub package_id: String,
    /// Package version installed.
    pub package_version: String,
    /// Installed (ISO).
    pub installed_at: String,
    /// Last updated (ISO).
    pub updated_at: String,
    /// Field/file path -> SHA-256 baseline.
    pub baseline: BTreeMap<String, String>,
}

impl PalPackageOrigin {
    /// Parse an origin object; `None` on null or no
    /// package id.
    pub fn parse(value: &Value) -> Option<Self> {
        if value.is_null() {
            return None;
        }
        Some(Self {
            package_id: id_field(value, "package_id")?,
            package_version: str_field(value, "package_version").to_owned(),
            installed_at: str_field(value, "installed_at").to_owned(),
            updated_at: str_field(value, "updated_at").to_owned(),
            baseline: value
                .get("baseline")
                .and_then(Value::as_object)
                .map(|rows| {
                    rows.iter()
                        .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_owned())))
                        .collect()
                })
                .unwrap_or_default(),
        })
    }

    fn to_json(&self) -> Value {
        json!({
            "package_id": self.package_id,
            "package_version": self.package_version,
            "installed_at": self.installed_at,
            "updated_at": self.updated_at,
            "baseline": self.baseline,
        })
    }
}

/// `peer.pals.adopt` answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerPalsAdoptResult {
    /// The Pal on this computer.
    pub pal_id: String,
    /// Heartbeat preferences were taken in (older
    /// peers ignore them; absent reads false).
    pub heartbeat_imported: bool,
    /// Its new conversation here.
    pub thread_id: Option<String>,
    /// What stayed behind.
    pub gaps: Vec<PalTransferGap>,
}

// ---- change notifications ----

/// `pals.changed` payload: re-read `pals.list`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PalsChanged {
    /// The Pal that changed; absent when several did.
    pub pal_id: Option<String>,
    /// True when the Pal was deleted (also re-read
    /// groups).
    pub deleted: bool,
}

impl PalsChanged {
    /// Parse notification params.
    pub fn parse(value: &Value) -> Self {
        Self {
            pal_id: opt_str(value, "pal_id"),
            deleted: bool_field(value, "deleted"),
        }
    }
}

/// `memory.changed` payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryChanged {
    /// Scope that changed.
    pub scope: Option<MemoryScope>,
    /// Entry name; absent when the whole scope changed
    /// (cleared).
    pub name: Option<String>,
}

impl MemoryChanged {
    /// Parse notification params.
    pub fn parse(value: &Value) -> Self {
        Self {
            scope: value.get("scope").and_then(MemoryScope::parse),
            name: opt_str(value, "name"),
        }
    }
}

/// `pals.groups.changed` payload: re-read
/// `pals.groups.list`, and an open group's messages
/// after the last held `seq`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalGroupsChanged {
    /// The group that changed.
    pub group_id: Option<String>,
    /// Newest message, when the timeline grew.
    pub seq: Option<u64>,
    /// True when the group was deleted.
    pub deleted: bool,
}

impl PalGroupsChanged {
    /// Parse notification params.
    pub fn parse(value: &Value) -> Self {
        Self {
            group_id: opt_str(value, "group_id"),
            seq: value.get("seq").and_then(Value::as_u64),
            deleted: bool_field(value, "deleted"),
        }
    }
}

/// `pals.channels.changed` payload: re-read
/// `pals.channels.list`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PalChannelsChanged {
    /// Connection that changed, when named.
    pub channel_id: Option<String>,
    /// Its Pal, when named.
    pub pal_id: Option<String>,
    /// True when the connection was deleted.
    pub deleted: bool,
}

impl PalChannelsChanged {
    /// Parse notification params.
    pub fn parse(value: &Value) -> Self {
        Self {
            channel_id: opt_str(value, "channel_id"),
            pal_id: opt_str(value, "pal_id"),
            deleted: bool_field(value, "deleted"),
        }
    }
}

// ---- request params ----

/// `pals.create` params. Params building mirrors the
/// v1 client (`palCreateParams`): name/description
/// trimmed, empty description/soul omitted, an image
/// avatar left out (set after creation).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreatePal {
    /// Display name (trimmed on send).
    pub name: String,
    /// Self-introduction.
    pub description: String,
    /// Avatar; image avatars are omitted on send.
    pub avatar: Option<PalAvatar>,
    /// Hue.
    pub hue: Option<u32>,
    /// Soul; empty generates one from name +
    /// description on the daemon.
    pub soul: String,
    /// What it knows about the user.
    pub user_context: String,
    /// Capabilities; absent = daemon defaults. The
    /// create flow requires an explicit model inside.
    pub capabilities: Option<PalCapabilities>,
    /// Draft to apply (`pals.drafts.create`): its soul
    /// when `soul` is empty, its skills written into
    /// the new Pal's folder.
    pub draft_id: Option<String>,
}

impl CreatePal {
    fn params(&self) -> Value {
        let mut map = Map::new();
        map.insert("name".to_owned(), json!(self.name.trim()));
        if !self.description.trim().is_empty() {
            map.insert("description".to_owned(), json!(self.description.trim()));
        }
        if let Some(avatar) = &self.avatar
            && !avatar.is_image()
        {
            map.insert("avatar".to_owned(), avatar.to_json());
        }
        put(&mut map, "hue", self.hue.map(|h| json!(h)));
        if !self.soul.trim().is_empty() {
            map.insert("soul".to_owned(), json!(self.soul));
        }
        if !self.user_context.is_empty() {
            map.insert("user_context".to_owned(), json!(self.user_context));
        }
        put(
            &mut map,
            "capabilities",
            self.capabilities.as_ref().map(PalCapabilities::to_json),
        );
        put_str(&mut map, "draft_id", &self.draft_id);
        Value::Object(map)
    }
}

/// `pals.update` params: absent fields stay as they
/// are; any change makes a new version. An image
/// avatar and a cleared hue cannot travel here (v1
/// client rule) and are omitted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdatePal {
    /// Pal to change.
    pub pal_id: String,
    /// Version the edit started from.
    pub expected_version: u32,
    /// New name.
    pub name: Option<String>,
    /// New introduction.
    pub description: Option<String>,
    /// New avatar (preset/emoji only on the wire).
    pub avatar: Option<PalAvatar>,
    /// New hue.
    pub hue: Option<u32>,
    /// New soul.
    pub soul: Option<String>,
    /// New user context.
    pub user_context: Option<String>,
    /// New system prompt.
    pub system_prompt: Option<String>,
    /// New capabilities (whole object replaces).
    pub capabilities: Option<PalCapabilities>,
}

impl UpdatePal {
    fn params(&self) -> Value {
        let mut map = Map::new();
        map.insert("pal_id".to_owned(), json!(self.pal_id));
        map.insert("expected_version".to_owned(), json!(self.expected_version));
        put_str(&mut map, "name", &self.name);
        put_str(&mut map, "description", &self.description);
        if let Some(avatar) = &self.avatar
            && !avatar.is_image()
        {
            map.insert("avatar".to_owned(), avatar.to_json());
        }
        put(&mut map, "hue", self.hue.map(|h| json!(h)));
        put_str(&mut map, "soul", &self.soul);
        put_str(&mut map, "user_context", &self.user_context);
        put_str(&mut map, "system_prompt", &self.system_prompt);
        put(
            &mut map,
            "capabilities",
            self.capabilities.as_ref().map(PalCapabilities::to_json),
        );
        Value::Object(map)
    }

    /// Whether anything would actually be sent beyond
    /// the id/version (v1 sends no call when nothing
    /// changed).
    pub fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.description.is_none()
            && self.avatar.as_ref().is_none_or(PalAvatar::is_image)
            && self.hue.is_none()
            && self.soul.is_none()
            && self.user_context.is_none()
            && self.system_prompt.is_none()
            && self.capabilities.is_none()
    }
}

/// `pals.groups.create` params: one to six Pals, in
/// answering order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateGroup {
    /// Group name.
    pub name: String,
    /// Member Pal ids in answering order.
    pub pal_ids: Vec<String>,
    /// Who answers an unmentioned message.
    pub reply_mode: Option<PalGroupReplyMode>,
    /// Broadcast round shape.
    pub speaking_mode: Option<PalGroupSpeakingMode>,
    /// Group rules.
    pub group_prompt: Option<String>,
}

impl CreateGroup {
    fn params(&self) -> Value {
        let mut map = Map::new();
        map.insert("name".to_owned(), json!(self.name));
        map.insert("pal_ids".to_owned(), json!(self.pal_ids));
        put(
            &mut map,
            "reply_mode",
            self.reply_mode.as_ref().map(|m| json!(m.as_str())),
        );
        put(
            &mut map,
            "speaking_mode",
            self.speaking_mode.as_ref().map(|m| json!(m.as_str())),
        );
        put_str(&mut map, "group_prompt", &self.group_prompt);
        Value::Object(map)
    }
}

/// `pals.groups.update` params: absent fields stay;
/// `members` replaces the whole list (a member change
/// stops a running round). `organizer_pal_id` is
/// three-state: absent = unchanged, `Some(None)` =
/// no organizer, `Some(Some(id))` = that member.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateGroup {
    /// Group to change.
    pub group_id: String,
    /// New name.
    pub name: Option<String>,
    /// New reply mode.
    pub reply_mode: Option<PalGroupReplyMode>,
    /// New speaking mode.
    pub speaking_mode: Option<PalGroupSpeakingMode>,
    /// New group rules.
    pub group_prompt: Option<String>,
    /// Whole replacement member list, in order.
    pub members: Option<Vec<PalGroupMember>>,
    /// Organizer three-state (see type docs).
    pub organizer_pal_id: Option<Option<String>>,
    /// "Keep talking" switch.
    pub keep_talking: Option<bool>,
    /// Plan auto-continue switch.
    pub auto_continue_plan: Option<bool>,
}

impl UpdateGroup {
    fn params(&self) -> Value {
        let mut map = Map::new();
        map.insert("group_id".to_owned(), json!(self.group_id));
        put_str(&mut map, "name", &self.name);
        put(
            &mut map,
            "reply_mode",
            self.reply_mode.as_ref().map(|m| json!(m.as_str())),
        );
        put(
            &mut map,
            "speaking_mode",
            self.speaking_mode.as_ref().map(|m| json!(m.as_str())),
        );
        put_str(&mut map, "group_prompt", &self.group_prompt);
        put(
            &mut map,
            "members",
            self.members
                .as_ref()
                .map(|rows| Value::Array(rows.iter().map(PalGroupMember::to_json).collect())),
        );
        if let Some(organizer) = &self.organizer_pal_id {
            map.insert("organizer_pal_id".to_owned(), json!(organizer));
        }
        put(
            &mut map,
            "keep_talking",
            self.keep_talking.map(|b| json!(b)),
        );
        put(
            &mut map,
            "auto_continue_plan",
            self.auto_continue_plan.map(|b| json!(b)),
        );
        Value::Object(map)
    }
}

/// `pals.groups.send` params. Mentions picked in the
/// composer win over `@name` text; `text` may be empty
/// when files are attached. The v1 client always sends
/// `mentions`, `mention_all` and a `client_id` (a
/// retried send posts once).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SendGroupMessage {
    /// Group to post in.
    pub group_id: String,
    /// Message text.
    pub text: String,
    /// Pals addressed.
    pub mentions: Vec<String>,
    /// Addressed everyone.
    pub mention_all: bool,
    /// Idempotency id for this send.
    pub client_id: String,
    /// Uploaded files, at most twenty.
    pub attachments: Vec<PalGroupAttachment>,
    /// Ask the organizer to split this into a plan
    /// ("Split work").
    pub split_work: bool,
}

impl SendGroupMessage {
    fn params(&self) -> Value {
        let mut map = Map::new();
        map.insert("group_id".to_owned(), json!(self.group_id));
        map.insert("text".to_owned(), json!(self.text));
        map.insert("mentions".to_owned(), json!(self.mentions));
        map.insert("mention_all".to_owned(), json!(self.mention_all));
        map.insert("client_id".to_owned(), json!(self.client_id));
        if !self.attachments.is_empty() {
            map.insert(
                "attachments".to_owned(),
                Value::Array(
                    self.attachments
                        .iter()
                        .map(PalGroupAttachment::to_json)
                        .collect(),
                ),
            );
        }
        if self.split_work {
            map.insert("split_work".to_owned(), json!(true));
        }
        Value::Object(map)
    }
}

/// `pals.channels.create` params. A new connection
/// starts turned off; set the tokens, then turn it on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateChannel {
    /// Pal it talks to.
    pub pal_id: String,
    /// Chat app.
    pub provider: PalChannelProvider,
    /// Label; absent takes the daemon default.
    pub label: Option<String>,
    /// Owner ids on the platform.
    pub owner_user_ids: Vec<String>,
}

impl CreateChannel {
    fn params(&self) -> Value {
        let mut map = Map::new();
        map.insert("pal_id".to_owned(), json!(self.pal_id));
        map.insert("provider".to_owned(), json!(self.provider.as_str()));
        put_str(&mut map, "label", &self.label);
        if !self.owner_user_ids.is_empty() {
            map.insert("owner_user_ids".to_owned(), json!(self.owner_user_ids));
        }
        Value::Object(map)
    }
}

/// `pals.channels.update` params: absent fields stay;
/// lists replace the whole list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateChannel {
    /// Connection to change.
    pub channel_id: String,
    /// New label.
    pub label: Option<String>,
    /// Turn on/off.
    pub enabled: Option<bool>,
    /// Owner ids (whole list).
    pub owner_user_ids: Option<Vec<String>>,
    /// Audience.
    pub audience: Option<PalChannelAudience>,
    /// Listed users (whole list).
    pub allowed_user_ids: Option<Vec<String>>,
    /// Allowed chats (whole list).
    pub allowed_chat_ids: Option<Vec<String>>,
    /// Group reply behaviour.
    pub group_replies: Option<PalChannelGroupReplies>,
    /// Guest tool access.
    pub guest_access: Option<PalChannelGuestAccess>,
    /// Guests may use the Pal's own memory.
    pub guest_memory: Option<bool>,
    /// Guest reply limit (1..=50).
    pub guest_reply_limit: Option<u32>,
}

impl UpdateChannel {
    fn params(&self) -> Value {
        let mut map = Map::new();
        map.insert("channel_id".to_owned(), json!(self.channel_id));
        put_str(&mut map, "label", &self.label);
        put(&mut map, "enabled", self.enabled.map(|b| json!(b)));
        put(
            &mut map,
            "owner_user_ids",
            self.owner_user_ids.as_ref().map(|rows| json!(rows)),
        );
        put(
            &mut map,
            "audience",
            self.audience.as_ref().map(|a| json!(a.as_str())),
        );
        put(
            &mut map,
            "allowed_user_ids",
            self.allowed_user_ids.as_ref().map(|rows| json!(rows)),
        );
        put(
            &mut map,
            "allowed_chat_ids",
            self.allowed_chat_ids.as_ref().map(|rows| json!(rows)),
        );
        put(
            &mut map,
            "group_replies",
            self.group_replies.as_ref().map(|g| json!(g.as_str())),
        );
        put(
            &mut map,
            "guest_access",
            self.guest_access.as_ref().map(|g| json!(g.as_str())),
        );
        put(
            &mut map,
            "guest_memory",
            self.guest_memory.map(|b| json!(b)),
        );
        put(
            &mut map,
            "guest_reply_limit",
            self.guest_reply_limit.map(|n| json!(n)),
        );
        Value::Object(map)
    }
}

/// `pals.channels.set_secrets` params: store or remove
/// tokens. Absent stays as it is; an empty string
/// removes that token. The v1 settings UI only sends
/// non-empty boxes, so an empty box never removes a
/// saved token there. Debug is redacted: token values
/// must never reach a log.
#[derive(Clone, PartialEq, Eq)]
pub struct SetChannelSecrets {
    /// Connection.
    pub channel_id: String,
    /// Bot token to store, `Some("")` to remove.
    pub bot_token: Option<String>,
    /// Slack app-level token, same rules.
    pub app_token: Option<String>,
}

impl std::fmt::Debug for SetChannelSecrets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SetChannelSecrets")
            .field("channel_id", &self.channel_id)
            .field("bot_token", &self.bot_token.as_ref().map(|_| "<redacted>"))
            .field("app_token", &self.app_token.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

impl SetChannelSecrets {
    fn params(&self) -> Value {
        let mut map = Map::new();
        map.insert("channel_id".to_owned(), json!(self.channel_id));
        put_str(&mut map, "bot_token", &self.bot_token);
        put_str(&mut map, "app_token", &self.app_token);
        Value::Object(map)
    }
}

/// `peer.pals.adopt` params: another member hands this
/// computer a Pal to keep. A repeat with the same
/// `transfer_id` answers with the Pal already made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdoptPal {
    /// One move's id.
    pub transfer_id: String,
    /// Pal id on the sending computer.
    pub source_pal_id: String,
    /// Heartbeat preferences + open ideas; the new
    /// home needs its own consent before checks run.
    pub heartbeat: Option<PalHeartbeat>,
    /// The Pal's HEARTBEAT.md guide, when it has one.
    pub heartbeat_guide: Option<String>,
    /// Version that was packaged; older than one
    /// already taken is refused.
    pub source_version: u32,
    /// Sending computer's version history, newest
    /// first.
    pub versions: Vec<PalVersionSummary>,
    /// The full package.
    pub package: PalPackage,
    /// Package origin, when it was installed from one.
    pub package_origin: Option<PalPackageOrigin>,
    /// Latest conversation messages, for the first turn
    /// on the new home.
    pub carry_over: Option<String>,
    /// How many messages the carry-over holds.
    pub carried_messages: u32,
    /// Sending computer's name.
    pub from_name: String,
}

impl AdoptPal {
    fn params(&self) -> Value {
        let mut map = Map::new();
        map.insert("transfer_id".to_owned(), json!(self.transfer_id));
        map.insert("source_pal_id".to_owned(), json!(self.source_pal_id));
        put(
            &mut map,
            "heartbeat",
            self.heartbeat.as_ref().map(PalHeartbeat::to_json),
        );
        put_str(&mut map, "heartbeat_guide", &self.heartbeat_guide);
        map.insert("source_version".to_owned(), json!(self.source_version));
        map.insert(
            "versions".to_owned(),
            Value::Array(
                self.versions
                    .iter()
                    .map(PalVersionSummary::to_json)
                    .collect(),
            ),
        );
        map.insert("package".to_owned(), self.package.to_json());
        put(
            &mut map,
            "package_origin",
            self.package_origin.as_ref().map(PalPackageOrigin::to_json),
        );
        put_str(&mut map, "carry_over", &self.carry_over);
        map.insert("carried_messages".to_owned(), json!(self.carried_messages));
        map.insert("from_name".to_owned(), json!(self.from_name));
        Value::Object(map)
    }
}

/// One Pals/memory call the UI asks the daemon client
/// to run. The settle event echoes it back so an answer
/// settles only its own guard (house slot discipline).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PalAction {
    /// `pals.list`.
    List,
    /// `pals.get`.
    Get {
        /// Pal id.
        pal_id: String,
    },
    /// `pals.create`.
    Create(Box<CreatePal>),
    /// `pals.update`.
    Update(Box<UpdatePal>),
    /// `pals.set_flags` (pin/hide; no new version).
    SetFlags {
        /// Pal id.
        pal_id: String,
        /// New hidden state, when changing it.
        hidden: Option<bool>,
        /// New pinned state, when changing it.
        pinned: Option<bool>,
    },
    /// `pals.lifecycle` (pause/resume/restart).
    Lifecycle {
        /// Pal id.
        pal_id: String,
        /// Lifecycle action.
        action: PalLifecycleAction,
    },
    /// `pals.duplicate`.
    Duplicate {
        /// Pal id.
        pal_id: String,
    },
    /// `pals.delete` (always confirmed by the caller;
    /// removes folder, memory and routines).
    Delete {
        /// Pal id.
        pal_id: String,
        /// Keep its threads as ordinary chats.
        keep_threads: bool,
    },
    /// `pals.open` (canonical conversation).
    Open {
        /// Pal id.
        pal_id: String,
    },
    /// `pals.versions`.
    Versions {
        /// Pal id.
        pal_id: String,
    },
    /// `pals.avatar.get`.
    AvatarGet {
        /// Pal id.
        pal_id: String,
        /// Revision asked for (cache key only; the
        /// wire call carries just `pal_id`, v1
        /// `avatarFile`).
        revision: u32,
    },
    /// `pals.avatar.set` (client crops square first).
    AvatarSet {
        /// Pal id.
        pal_id: String,
        /// Version the edit started from.
        expected_version: u32,
        /// `image/png`, `image/jpeg` or `image/webp`.
        mime: String,
        /// Standard base64, at most
        /// [`PAL_AVATAR_MAX_BYTES`] decoded.
        data_base64: String,
    },
    /// `memory.scopes`.
    MemoryScopes,
    /// `memory.list`.
    MemoryList {
        /// Scope to list.
        scope: MemoryScope,
    },
    /// `memory.read`.
    MemoryRead {
        /// Entry scope.
        scope: MemoryScope,
        /// Entry name.
        name: String,
    },
    /// `memory.search`.
    MemorySearch {
        /// Scope to search; absent searches every
        /// scope.
        scope: Option<MemoryScope>,
        /// Query text.
        query: String,
        /// Hit cap (v1's saved-memories search asks
        /// 50).
        limit: Option<u32>,
    },
    /// `memory.update`. The description is refreshed
    /// from the body's first sentence on the daemon;
    /// a change since `expected_updated_at` conflicts
    /// unless `force`.
    MemoryUpdate {
        /// Entry scope.
        scope: MemoryScope,
        /// Entry name.
        name: String,
        /// New title.
        title: String,
        /// New body.
        body: String,
        /// Stamp the editor opened the entry at.
        expected_updated_at: Option<String>,
        /// Save over a newer change ("Keep my
        /// changes").
        force: bool,
    },
    /// `memory.delete`.
    MemoryDelete {
        /// Entry scope.
        scope: MemoryScope,
        /// Entry name.
        name: String,
        /// Stamp the editor opened the entry at.
        expected_updated_at: Option<String>,
        /// Delete over a newer change.
        force: bool,
    },
    /// `memory.clear` (always confirmed by the
    /// caller).
    MemoryClear {
        /// Scope to clear.
        scope: MemoryScope,
    },
    /// `pals.groups.list`.
    GroupsList,
    /// `pals.groups.create`.
    GroupsCreate(Box<CreateGroup>),
    /// `pals.groups.update`.
    GroupsUpdate(Box<UpdateGroup>),
    /// `pals.groups.delete`.
    GroupsDelete {
        /// Group id.
        group_id: String,
    },
    /// `pals.groups.messages` (no cursors = newest
    /// page).
    GroupsMessages {
        /// Group id.
        group_id: String,
        /// Page back before this `seq`.
        before_seq: Option<u64>,
        /// Read what came after this `seq`.
        after_seq: Option<u64>,
        /// Page size, at most [`PAL_GROUP_PAGE_SIZE`].
        limit: Option<u32>,
    },
    /// `pals.groups.send`.
    GroupsSend(Box<SendGroupMessage>),
    /// `pals.groups.continue` (another round, same
    /// Pals).
    GroupsContinue {
        /// Group id.
        group_id: String,
    },
    /// `pals.groups.stop`.
    GroupsStop {
        /// Group id.
        group_id: String,
    },
    /// `pals.groups.plan.act`.
    GroupsPlanAct {
        /// Group id.
        group_id: String,
        /// Plan id.
        plan_id: String,
        /// Plan action.
        action: PalGroupPlanAction,
    },
    /// `pals.groups.plan.edit`.
    GroupsPlanEdit {
        /// Group id.
        group_id: String,
        /// Plan id.
        plan_id: String,
        /// Step position, from 0.
        position: u32,
        /// The edit.
        edit: PalGroupPlanStepEdit,
    },
    /// `pals.drafts.create` (describe-the-Pal draft).
    DraftsCreate {
        /// What the user wants the Pal to be.
        description: String,
        /// Name already chosen; absent asks the model
        /// to suggest one.
        name: Option<String>,
    },
    /// `pals.learning.get`.
    LearningGet {
        /// Pal id.
        pal_id: String,
    },
    /// `pals.learning.set`.
    LearningSet {
        /// Pal id.
        pal_id: String,
        /// Nightly review switch for this Pal.
        nightly_review: Option<bool>,
        /// Weekly tidy switch (every Pal).
        weekly_tidy: Option<bool>,
    },
    /// `pals.learning.run` ("Run review now").
    LearningRun {
        /// Pal id.
        pal_id: String,
    },
    /// `pals.packages.export`. Memory and about-you
    /// are both off unless chosen.
    PackagesExport {
        /// Pal id.
        pal_id: String,
        /// Bring its memory entries.
        include_memory: bool,
        /// Bring what it knows about you.
        include_user_context: bool,
    },
    /// `pals.packages.inspect` (read a package file
    /// without installing it).
    PackagesInspect {
        /// Package file text.
        package: String,
    },
    /// `pals.packages.install` (new Pal, routines
    /// off).
    PackagesInstall {
        /// Package file text.
        package: String,
    },
    /// `pals.packages.update` (newer version to its
    /// origin Pal, user edits kept).
    PackagesUpdate {
        /// Installed Pal id.
        pal_id: String,
        /// Package file text.
        package: String,
    },
    /// `pals.move` (to another network member; local
    /// copy removed only after it took the Pal).
    Move {
        /// Pal id.
        pal_id: String,
        /// Member to move it to.
        machine_id: String,
        /// Version the user saw.
        expected_version: u32,
    },
    /// `peer.pals.adopt` (receiving half of a move;
    /// normally daemon-to-daemon).
    PeerAdopt(Box<AdoptPal>),
    /// `pals.channels.list`.
    ChannelsList {
        /// Only this Pal's connections; absent = every
        /// connection (what v1 asks).
        pal_id: Option<String>,
    },
    /// `pals.channels.create`.
    ChannelsCreate(Box<CreateChannel>),
    /// `pals.channels.update`.
    ChannelsUpdate(Box<UpdateChannel>),
    /// `pals.channels.delete`.
    ChannelsDelete {
        /// Connection id.
        channel_id: String,
    },
    /// `pals.channels.test`.
    ChannelsTest {
        /// Connection id.
        channel_id: String,
    },
    /// `pals.channels.set_secrets` (write-only
    /// tokens).
    ChannelsSetSecrets(Box<SetChannelSecrets>),
    /// `pals.heartbeat` (configure / remember /
    /// forget / dismiss / later / run); `revision`
    /// is the heartbeat revision the edit started
    /// from (0 when the Pal has none yet), refused
    /// when it has moved.
    Heartbeat {
        /// Pal id.
        pal_id: String,
        /// Heartbeat revision named back.
        revision: u64,
        /// The action.
        action: HeartbeatAction,
    },
}

impl PalAction {
    /// RPC method for the action.
    pub fn method(&self) -> &'static str {
        match self {
            Self::List => "pals.list",
            Self::Get { .. } => "pals.get",
            Self::Create(_) => "pals.create",
            Self::Update(_) => "pals.update",
            Self::SetFlags { .. } => "pals.set_flags",
            Self::Lifecycle { .. } => "pals.lifecycle",
            Self::Duplicate { .. } => "pals.duplicate",
            Self::Delete { .. } => "pals.delete",
            Self::Open { .. } => "pals.open",
            Self::Versions { .. } => "pals.versions",
            Self::AvatarGet { .. } => "pals.avatar.get",
            Self::AvatarSet { .. } => "pals.avatar.set",
            Self::MemoryScopes => "memory.scopes",
            Self::MemoryList { .. } => "memory.list",
            Self::MemoryRead { .. } => "memory.read",
            Self::MemorySearch { .. } => "memory.search",
            Self::MemoryUpdate { .. } => "memory.update",
            Self::MemoryDelete { .. } => "memory.delete",
            Self::MemoryClear { .. } => "memory.clear",
            Self::GroupsList => "pals.groups.list",
            Self::GroupsCreate(_) => "pals.groups.create",
            Self::GroupsUpdate(_) => "pals.groups.update",
            Self::GroupsDelete { .. } => "pals.groups.delete",
            Self::GroupsMessages { .. } => "pals.groups.messages",
            Self::GroupsSend(_) => "pals.groups.send",
            Self::GroupsContinue { .. } => "pals.groups.continue",
            Self::GroupsStop { .. } => "pals.groups.stop",
            Self::GroupsPlanAct { .. } => "pals.groups.plan.act",
            Self::GroupsPlanEdit { .. } => "pals.groups.plan.edit",
            Self::DraftsCreate { .. } => "pals.drafts.create",
            Self::LearningGet { .. } => "pals.learning.get",
            Self::LearningSet { .. } => "pals.learning.set",
            Self::LearningRun { .. } => "pals.learning.run",
            Self::PackagesExport { .. } => "pals.packages.export",
            Self::PackagesInspect { .. } => "pals.packages.inspect",
            Self::PackagesInstall { .. } => "pals.packages.install",
            Self::PackagesUpdate { .. } => "pals.packages.update",
            Self::Move { .. } => "pals.move",
            Self::PeerAdopt(_) => "peer.pals.adopt",
            Self::ChannelsList { .. } => "pals.channels.list",
            Self::ChannelsCreate(_) => "pals.channels.create",
            Self::ChannelsUpdate(_) => "pals.channels.update",
            Self::ChannelsDelete { .. } => "pals.channels.delete",
            Self::ChannelsTest { .. } => "pals.channels.test",
            Self::ChannelsSetSecrets(_) => "pals.channels.set_secrets",
            Self::Heartbeat { .. } => "pals.heartbeat",
        }
    }

    /// A write the UI busy-guards until its settle;
    /// reads never block (or are blocked by) a surface.
    /// Matches the protocol scopes: reads are
    /// `orchestration:read`, writes
    /// `orchestration:operate` (`peer.pals.adopt` is
    /// machine-delegate).
    pub fn is_mutation(&self) -> bool {
        !matches!(
            self,
            Self::List
                | Self::Get { .. }
                | Self::Versions { .. }
                | Self::AvatarGet { .. }
                | Self::MemoryScopes
                | Self::MemoryList { .. }
                | Self::MemoryRead { .. }
                | Self::MemorySearch { .. }
                | Self::GroupsList
                | Self::GroupsMessages { .. }
                | Self::LearningGet { .. }
                | Self::PackagesInspect { .. }
                | Self::ChannelsList { .. }
        )
    }

    /// Wire params, exactly as the v1 client sends
    /// them (absent optionals omitted, confirmations
    /// explicit).
    pub fn params(&self) -> Value {
        match self {
            Self::List | Self::MemoryScopes | Self::GroupsList => json!({}),
            Self::Get { pal_id }
            | Self::Duplicate { pal_id }
            | Self::Open { pal_id }
            | Self::Versions { pal_id }
            | Self::AvatarGet { pal_id, .. }
            | Self::LearningGet { pal_id }
            | Self::LearningRun { pal_id } => json!({ "pal_id": pal_id }),
            Self::Create(params) => params.params(),
            Self::Update(params) => params.params(),
            Self::SetFlags {
                pal_id,
                hidden,
                pinned,
            } => {
                let mut map = Map::new();
                map.insert("pal_id".to_owned(), json!(pal_id));
                put(&mut map, "hidden", hidden.map(|b| json!(b)));
                put(&mut map, "pinned", pinned.map(|b| json!(b)));
                Value::Object(map)
            }
            Self::Lifecycle { pal_id, action } => {
                json!({ "pal_id": pal_id, "action": action.as_str() })
            }
            Self::Delete {
                pal_id,
                keep_threads,
            } => json!({
                "pal_id": pal_id,
                "confirm": true,
                "keep_threads": keep_threads,
            }),
            Self::AvatarSet {
                pal_id,
                expected_version,
                mime,
                data_base64,
            } => json!({
                "pal_id": pal_id,
                "expected_version": expected_version,
                "mime": mime,
                "data_base64": data_base64,
            }),
            Self::MemoryList { scope } => json!({ "scope": scope.to_json() }),
            Self::MemoryRead { scope, name } => {
                json!({ "scope": scope.to_json(), "name": name })
            }
            Self::MemorySearch {
                scope,
                query,
                limit,
            } => {
                let mut map = Map::new();
                put(&mut map, "scope", scope.as_ref().map(MemoryScope::to_json));
                map.insert("query".to_owned(), json!(query));
                put(&mut map, "limit", limit.map(|n| json!(n)));
                Value::Object(map)
            }
            Self::MemoryUpdate {
                scope,
                name,
                title,
                body,
                expected_updated_at,
                force,
            } => {
                let mut map = Map::new();
                map.insert("scope".to_owned(), scope.to_json());
                map.insert("name".to_owned(), json!(name));
                map.insert("title".to_owned(), json!(title));
                map.insert("body".to_owned(), json!(body));
                put_str(&mut map, "expected_updated_at", expected_updated_at);
                if *force {
                    map.insert("force".to_owned(), json!(true));
                }
                Value::Object(map)
            }
            Self::MemoryDelete {
                scope,
                name,
                expected_updated_at,
                force,
            } => {
                let mut map = Map::new();
                map.insert("scope".to_owned(), scope.to_json());
                map.insert("name".to_owned(), json!(name));
                put_str(&mut map, "expected_updated_at", expected_updated_at);
                if *force {
                    map.insert("force".to_owned(), json!(true));
                }
                Value::Object(map)
            }
            Self::MemoryClear { scope } => {
                json!({ "scope": scope.to_json(), "confirm": true })
            }
            Self::GroupsCreate(params) => params.params(),
            Self::GroupsUpdate(params) => params.params(),
            Self::GroupsDelete { group_id }
            | Self::GroupsContinue { group_id }
            | Self::GroupsStop { group_id } => json!({ "group_id": group_id }),
            Self::GroupsMessages {
                group_id,
                before_seq,
                after_seq,
                limit,
            } => {
                let mut map = Map::new();
                map.insert("group_id".to_owned(), json!(group_id));
                put(&mut map, "before_seq", before_seq.map(|n| json!(n)));
                put(&mut map, "after_seq", after_seq.map(|n| json!(n)));
                put(&mut map, "limit", limit.map(|n| json!(n)));
                Value::Object(map)
            }
            Self::GroupsSend(params) => params.params(),
            Self::GroupsPlanAct {
                group_id,
                plan_id,
                action,
            } => json!({
                "group_id": group_id,
                "plan_id": plan_id,
                "action": action.as_str(),
            }),
            Self::GroupsPlanEdit {
                group_id,
                plan_id,
                position,
                edit,
            } => json!({
                "group_id": group_id,
                "plan_id": plan_id,
                "position": position,
                "edit": edit.to_json(),
            }),
            Self::DraftsCreate { description, name } => {
                let mut map = Map::new();
                map.insert("description".to_owned(), json!(description));
                if let Some(name) = name.as_ref().filter(|n| !n.is_empty()) {
                    map.insert("name".to_owned(), json!(name));
                }
                Value::Object(map)
            }
            Self::LearningSet {
                pal_id,
                nightly_review,
                weekly_tidy,
            } => {
                let mut map = Map::new();
                map.insert("pal_id".to_owned(), json!(pal_id));
                put(&mut map, "nightly_review", nightly_review.map(|b| json!(b)));
                put(&mut map, "weekly_tidy", weekly_tidy.map(|b| json!(b)));
                Value::Object(map)
            }
            Self::PackagesExport {
                pal_id,
                include_memory,
                include_user_context,
            } => json!({
                "pal_id": pal_id,
                "include_memory": include_memory,
                "include_user_context": include_user_context,
            }),
            Self::PackagesInspect { package } | Self::PackagesInstall { package } => {
                json!({ "package": package })
            }
            Self::PackagesUpdate { pal_id, package } => {
                json!({ "pal_id": pal_id, "package": package })
            }
            Self::Move {
                pal_id,
                machine_id,
                expected_version,
            } => json!({
                "pal_id": pal_id,
                "machine_id": machine_id,
                "expected_version": expected_version,
            }),
            Self::PeerAdopt(params) => params.params(),
            Self::ChannelsList { pal_id } => {
                let mut map = Map::new();
                put_str(&mut map, "pal_id", pal_id);
                Value::Object(map)
            }
            Self::ChannelsCreate(params) => params.params(),
            Self::ChannelsUpdate(params) => params.params(),
            Self::ChannelsDelete { channel_id } | Self::ChannelsTest { channel_id } => {
                json!({ "channel_id": channel_id })
            }
            Self::ChannelsSetSecrets(params) => params.params(),
            Self::Heartbeat {
                pal_id,
                revision,
                action,
            } => action.params(pal_id, *revision),
        }
    }

    /// Fold this call's answer. A shape this build
    /// cannot read is an error naming the surface, not
    /// an empty result the caller would paint as truth;
    /// list answers keep v1's tolerance (a missing list
    /// reads as empty).
    pub fn parse_outcome(&self, result: &Value) -> Result<PalOutcome, String> {
        let pal = |value: &Value| {
            Pal::parse(value)
                .map(|pal| PalOutcome::Pal(Box::new(pal)))
                .ok_or_else(|| "The daemon returned no Pal.".to_owned())
        };
        let group = |value: &Value| {
            PalGroup::parse(value)
                .map(|group| PalOutcome::Group(Box::new(group)))
                .ok_or_else(|| "The daemon returned no group.".to_owned())
        };
        let channel = |value: &Value| {
            PalChannel::parse(value)
                .map(|channel| PalOutcome::Channel(Box::new(channel)))
                .ok_or_else(|| "The daemon returned no connection.".to_owned())
        };
        match self {
            Self::List => Ok(PalOutcome::List(PalsListResult::parse(result))),
            Self::Get { .. }
            | Self::Create(_)
            | Self::Update(_)
            | Self::SetFlags { .. }
            | Self::Lifecycle { .. }
            | Self::Duplicate { .. }
            | Self::Heartbeat { .. }
            | Self::AvatarSet { .. } => pal(result),
            Self::Delete { .. }
            | Self::MemoryDelete { .. }
            | Self::MemoryClear { .. }
            | Self::GroupsDelete { .. }
            | Self::ChannelsDelete { .. } => Ok(PalOutcome::Empty),
            Self::Open { .. } => {
                let opened = result
                    .get("pal")
                    .and_then(Pal::parse)
                    .zip(id_field(result, "thread_id"))
                    .map(|(pal, thread_id)| PalsOpenResult { pal, thread_id })
                    .ok_or_else(|| "The daemon did not open the Pal.".to_owned())?;
                Ok(PalOutcome::Open(Box::new(opened)))
            }
            Self::Versions { .. } => Ok(PalOutcome::Versions(parse_rows(
                result,
                "versions",
                PalVersionSummary::parse,
            ))),
            Self::AvatarGet { .. } => Ok(PalOutcome::AvatarImage(PalAvatarImage {
                mime: str_field(result, "mime").to_owned(),
                data_base64: str_field(result, "data_base64").to_owned(),
                revision: u32_field(result, "revision"),
            })),
            Self::MemoryScopes => Ok(PalOutcome::MemoryScopes(parse_rows(
                result,
                "scopes",
                MemoryScopeInfo::parse,
            ))),
            Self::MemoryList { .. } => Ok(PalOutcome::MemoryEntries(parse_rows(
                result,
                "entries",
                MemoryEntrySummary::parse,
            ))),
            Self::MemoryRead { .. } | Self::MemoryUpdate { .. } => MemoryEntry::parse(result)
                .map(PalOutcome::MemoryEntry)
                .ok_or_else(|| "The daemon returned no memory entry.".to_owned()),
            Self::MemorySearch { .. } => Ok(PalOutcome::MemorySearch(parse_rows(
                result,
                "hits",
                MemorySearchHit::parse,
            ))),
            Self::GroupsList => Ok(PalOutcome::Groups(parse_rows(
                result,
                "groups",
                PalGroup::parse,
            ))),
            Self::GroupsCreate(_)
            | Self::GroupsUpdate(_)
            | Self::GroupsContinue { .. }
            | Self::GroupsStop { .. }
            | Self::GroupsPlanAct { .. }
            | Self::GroupsPlanEdit { .. } => group(result),
            Self::GroupsMessages { .. } => Ok(PalOutcome::GroupMessages(PalGroupsMessagesResult {
                messages: parse_rows(result, "messages", PalGroupMessage::parse),
                has_more: bool_field(result, "has_more"),
            })),
            Self::GroupsSend(_) => PalGroupMessage::parse(result)
                .map(|message| PalOutcome::GroupMessage(Box::new(message)))
                .ok_or_else(|| "The daemon returned no message.".to_owned()),
            Self::DraftsCreate { .. } => PalDraft::parse(result)
                .map(|draft| PalOutcome::Draft(Box::new(draft)))
                .ok_or_else(|| "The daemon returned no draft.".to_owned()),
            Self::LearningGet { .. } | Self::LearningSet { .. } | Self::LearningRun { .. } => {
                PalLearningState::parse(result)
                    .map(|state| PalOutcome::Learning(Box::new(state)))
                    .ok_or_else(|| "The daemon returned no learning state.".to_owned())
            }
            Self::PackagesExport { .. } => {
                let summary = result
                    .get("summary")
                    .and_then(PalPackageSummary::parse)
                    .ok_or_else(|| "The daemon returned no package.".to_owned())?;
                Ok(PalOutcome::PackageExport(Box::new(
                    PalsPackagesExportResult {
                        file_name: str_field(result, "file_name").to_owned(),
                        package: str_field(result, "package").to_owned(),
                        summary,
                        gaps: parse_gaps(result),
                    },
                )))
            }
            Self::PackagesInspect { .. } => PalPackageSummary::parse(result)
                .map(|summary| PalOutcome::PackageSummary(Box::new(summary)))
                .ok_or_else(|| "The daemon could not read that package.".to_owned()),
            Self::PackagesInstall { .. } => {
                let pal = result
                    .get("pal")
                    .and_then(Pal::parse)
                    .ok_or_else(|| "The daemon did not install the package.".to_owned())?;
                Ok(PalOutcome::PackageInstall(Box::new(
                    PalsPackagesInstallResult {
                        pal,
                        routines_added: u32_field(result, "routines_added"),
                        welcome: opt_str(result, "welcome"),
                        gaps: parse_gaps(result),
                    },
                )))
            }
            Self::PackagesUpdate { .. } => {
                let pal = result
                    .get("pal")
                    .and_then(Pal::parse)
                    .ok_or_else(|| "The daemon did not update the Pal.".to_owned())?;
                Ok(PalOutcome::PackageUpdate(Box::new(
                    PalsPackagesUpdateResult {
                        pal,
                        package_version: str_field(result, "package_version").to_owned(),
                        updated: str_list(result, "updated"),
                        kept: str_list(result, "kept"),
                        routines_added: u32_field(result, "routines_added"),
                        gaps: parse_gaps(result),
                    },
                )))
            }
            Self::Move { .. } => Ok(PalOutcome::Move(PalsMoveResult {
                machine_id: str_field(result, "machine_id").to_owned(),
                machine_name: str_field(result, "machine_name").to_owned(),
                pal_id: str_field(result, "pal_id").to_owned(),
                thread_id: opt_str(result, "thread_id"),
                carried_messages: u32_field(result, "carried_messages"),
                kept_thread_id: opt_str(result, "kept_thread_id"),
                gaps: parse_gaps(result),
            })),
            Self::PeerAdopt(_) => Ok(PalOutcome::Adopt(PeerPalsAdoptResult {
                pal_id: str_field(result, "pal_id").to_owned(),
                heartbeat_imported: bool_field(result, "heartbeat_imported"),
                thread_id: opt_str(result, "thread_id"),
                gaps: parse_gaps(result),
            })),
            Self::ChannelsList { .. } => Ok(PalOutcome::Channels(parse_rows(
                result,
                "channels",
                PalChannel::parse,
            ))),
            Self::ChannelsCreate(_) | Self::ChannelsUpdate(_) | Self::ChannelsSetSecrets(_) => {
                channel(result)
            }
            Self::ChannelsTest { .. } => Ok(PalOutcome::ChannelTest(PalChannelTestResult {
                ok: bool_field(result, "ok"),
                bot_name: opt_str(result, "bot_name"),
                problem: opt_str(result, "problem"),
            })),
        }
    }
}

/// What a settled Pals/memory call carries back.
#[derive(Debug, Clone, PartialEq)]
pub enum PalOutcome {
    /// `pals.list` (Pals + presets).
    List(PalsListResult),
    /// One fresh Pal (get/create/update/flags/
    /// lifecycle/duplicate/avatar-set).
    Pal(Box<Pal>),
    /// `pals.open`.
    Open(Box<PalsOpenResult>),
    /// `pals.versions`, newest first.
    Versions(Vec<PalVersionSummary>),
    /// `pals.avatar.get`.
    AvatarImage(PalAvatarImage),
    /// `memory.scopes`.
    MemoryScopes(Vec<MemoryScopeInfo>),
    /// `memory.list`.
    MemoryEntries(Vec<MemoryEntrySummary>),
    /// `memory.read` / `memory.update`.
    MemoryEntry(MemoryEntry),
    /// `memory.search` hits.
    MemorySearch(Vec<MemorySearchHit>),
    /// `pals.groups.list`, newest activity first.
    Groups(Vec<PalGroup>),
    /// One fresh group.
    Group(Box<PalGroup>),
    /// `pals.groups.messages` page.
    GroupMessages(PalGroupsMessagesResult),
    /// `pals.groups.send` posted message.
    GroupMessage(Box<PalGroupMessage>),
    /// `pals.drafts.create`.
    Draft(Box<PalDraft>),
    /// `pals.learning.*` state.
    Learning(Box<PalLearningState>),
    /// `pals.packages.export`.
    PackageExport(Box<PalsPackagesExportResult>),
    /// `pals.packages.inspect`.
    PackageSummary(Box<PalPackageSummary>),
    /// `pals.packages.install`.
    PackageInstall(Box<PalsPackagesInstallResult>),
    /// `pals.packages.update`.
    PackageUpdate(Box<PalsPackagesUpdateResult>),
    /// `pals.move`.
    Move(PalsMoveResult),
    /// `peer.pals.adopt`.
    Adopt(PeerPalsAdoptResult),
    /// `pals.channels.list`, oldest first.
    Channels(Vec<PalChannel>),
    /// One fresh connection.
    Channel(Box<PalChannel>),
    /// `pals.channels.test`.
    ChannelTest(PalChannelTestResult),
    /// A delete/clear with no payload.
    Empty,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pal_json() -> Value {
        json!({
            "id": "pal-1",
            "profile": {
                "name": "Riri",
                "description": "hi",
                "avatar": { "kind": "preset", "id": "riri" },
                "hue": 210,
                "soul": "be kind",
                "user_context": "likes tea",
                "system_prompt": "",
                "capabilities": {
                    "memory": true,
                    "tasks": false,
                    "model": {
                        "provider": { "kind": "grok-build", "instance": "default" },
                        "model": "grok-4",
                        "effort": "high"
                    }
                }
            },
            "version": 3,
            "status": "paused",
            "built_in": true,
            "pinned": true,
            "canonical_thread_id": "thread-1",
            "thread_ids": ["thread-1", "thread-2"],
            "review_thread_id": "thread-2",
            "home_dir": "/home/u/.koko/pals/riri",
            "attention": { "reason": "blocked", "message": "waiting", "at": "2026-12-26T00:00:00Z" },
            "created_at": "2026-12-01T00:00:00Z",
            "updated_at": "2026-12-20T00:00:00Z",
            "last_activity_at": "2026-12-25T00:00:00Z"
        })
    }

    #[test]
    fn pal_parse_full_and_defaults() {
        let pal = Pal::parse(&pal_json()).unwrap();
        assert_eq!(pal.profile.name, "Riri");
        assert_eq!(
            pal.profile.avatar,
            PalAvatar::Preset {
                id: "riri".to_owned()
            }
        );
        assert_eq!(pal.status, PalStatus::Paused);
        assert!(!pal.profile.capabilities.tasks);
        // Absent switches default on (protocol `yes`).
        assert!(pal.profile.capabilities.automations);
        assert_eq!(
            pal.profile
                .capabilities
                .model
                .provider
                .as_ref()
                .unwrap()
                .kind,
            "grok-build"
        );
        assert_eq!(pal.activity_at(), "2026-12-25T00:00:00Z");
        assert_eq!(
            pal_thread_ids(std::slice::from_ref(&pal)),
            HashSet::from(["thread-1".to_owned(), "thread-2".to_owned()])
        );

        // Minimal Pal: serde defaults everywhere.
        let bare = Pal::parse(&json!({ "id": "p2" })).unwrap();
        assert_eq!(bare.status, PalStatus::Active);
        assert_eq!(bare.profile.avatar, PalAvatar::default());
        assert!(bare.profile.capabilities.memory);
        assert_eq!(bare.activity_at(), "");

        // No usable id, no Pal; unknown status kept.
        assert!(Pal::parse(&json!({ "id": " padded " })).is_none());
        let future = Pal::parse(&json!({ "id": "p3", "status": "dreaming" })).unwrap();
        assert_eq!(future.status, PalStatus::Unknown("dreaming".to_owned()));
        assert_eq!(future.status.as_str(), "dreaming");
    }

    #[test]
    fn list_parse_skips_bad_rows() {
        let outcome = PalAction::List
            .parse_outcome(&json!({
                "pals": [pal_json(), { "profile": {} }],
                "presets": [{ "id": "riri", "name": "Riri", "avatar": { "kind": "emoji", "emoji": "x" } }]
            }))
            .unwrap();
        let PalOutcome::List(list) = outcome else {
            unreachable!("expected list");
        };
        assert_eq!(list.pals.len(), 1);
        assert_eq!(list.presets.len(), 1);
        // Missing lists read empty, like the v1 client.
        let PalOutcome::List(empty) = PalAction::List.parse_outcome(&json!({})).unwrap() else {
            unreachable!("expected list");
        };
        assert!(empty.pals.is_empty() && empty.presets.is_empty());
    }

    #[test]
    fn create_and_update_params_follow_client_rules() {
        let create = PalAction::Create(Box::new(CreatePal {
            name: "  Nova ".to_owned(),
            description: "  scout ".to_owned(),
            avatar: Some(PalAvatar::Image { revision: 1 }),
            soul: "  ".to_owned(),
            draft_id: Some("draft-1".to_owned()),
            ..CreatePal::default()
        }));
        assert_eq!(create.method(), "pals.create");
        assert_eq!(
            create.params(),
            json!({ "name": "Nova", "description": "scout", "draft_id": "draft-1" })
        );

        let mut update = UpdatePal {
            pal_id: "pal-1".to_owned(),
            expected_version: 3,
            avatar: Some(PalAvatar::Image { revision: 2 }),
            ..UpdatePal::default()
        };
        // Image-only update sends nothing (avatar.set
        // carries the bytes); the client skips the call.
        assert!(update.is_empty());
        update.name = Some("Nova".to_owned());
        assert!(!update.is_empty());
        assert_eq!(
            PalAction::Update(Box::new(update)).params(),
            json!({ "pal_id": "pal-1", "expected_version": 3, "name": "Nova" })
        );
    }

    #[test]
    fn core_params_shapes() {
        assert_eq!(PalAction::List.params(), json!({}));
        assert_eq!(
            PalAction::SetFlags {
                pal_id: "p".to_owned(),
                hidden: None,
                pinned: Some(true),
            }
            .params(),
            json!({ "pal_id": "p", "pinned": true })
        );
        assert_eq!(
            PalAction::Delete {
                pal_id: "p".to_owned(),
                keep_threads: true,
            }
            .params(),
            json!({ "pal_id": "p", "confirm": true, "keep_threads": true })
        );
        assert_eq!(
            PalAction::Lifecycle {
                pal_id: "p".to_owned(),
                action: PalLifecycleAction::Restart,
            }
            .params(),
            json!({ "pal_id": "p", "action": "restart" })
        );
        assert!(!PalAction::List.is_mutation());
        assert!(
            PalAction::Delete {
                pal_id: "p".to_owned(),
                keep_threads: false,
            }
            .is_mutation()
        );
    }

    #[test]
    fn memory_scope_and_params() {
        let scope = MemoryScope::Pal {
            pal_id: "pal-1".to_owned(),
        };
        assert_eq!(scope.key(), "pal:pal-1");
        assert_eq!(MemoryScope::User.key(), "user");
        assert_eq!(MemoryScope::parse(&scope.to_json()), Some(scope.clone()));
        assert!(MemoryScope::parse(&json!({ "kind": "pal" })).is_none());

        let search = PalAction::MemorySearch {
            scope: Some(scope.clone()),
            query: "tea".to_owned(),
            limit: Some(50),
        };
        assert_eq!(
            search.params(),
            json!({
                "scope": { "kind": "pal", "pal_id": "pal-1" },
                "query": "tea",
                "limit": 50
            })
        );
        // force only travels when true (v1 client).
        let update = PalAction::MemoryUpdate {
            scope: MemoryScope::User,
            name: "user_tea".to_owned(),
            title: "Tea".to_owned(),
            body: "Likes tea.".to_owned(),
            expected_updated_at: Some("2026-12-25T00:00:00Z".to_owned()),
            force: false,
        };
        assert_eq!(
            update.params(),
            json!({
                "scope": { "kind": "user" },
                "name": "user_tea",
                "title": "Tea",
                "body": "Likes tea.",
                "expected_updated_at": "2026-12-25T00:00:00Z"
            })
        );
        assert_eq!(
            PalAction::MemoryClear { scope }.params(),
            json!({ "scope": { "kind": "pal", "pal_id": "pal-1" }, "confirm": true })
        );

        let hits = PalAction::MemorySearch {
            scope: None,
            query: "tea".to_owned(),
            limit: None,
        }
        .parse_outcome(&json!({
            "hits": [{
                "scope": { "kind": "user" },
                "name": "user_tea",
                "type": "feedback",
                "title": "Tea",
                "description": "Likes tea",
                "updated_at": "2026-12-25T00:00:00Z",
                "snippet": "likes **tea**",
                "score": 1.5
            }]
        }))
        .unwrap();
        let PalOutcome::MemorySearch(hits) = hits else {
            unreachable!("expected hits");
        };
        assert_eq!(hits[0].summary.kind.label(), "Preferences");
        assert_eq!(hits[0].score, 1.5);
    }

    #[test]
    fn group_parse_plan_and_message() {
        let group = PalGroup::parse(&json!({
            "id": "group-1",
            "name": "Crew",
            "members": [
                { "pal_id": "pal-1" },
                { "pal_id": "pal-2", "status": "inactive",
                  "settings": { "model": { "model": "grok-4" } } }
            ],
            "created_at": "2026-12-01T00:00:00Z",
            "updated_at": "2026-12-02T00:00:00Z",
            "round": {
                "id": "round-1", "responders": ["pal-1"], "speaking": ["pal-1"],
                "posted": 1, "started_at": "2026-12-02T00:00:00Z"
            },
            "last_message": {
                "id": "msg-1", "group_id": "group-1", "seq": 7,
                "author": { "kind": "pal", "pal_id": "pal-1" },
                "text": "on it", "mentions": [], "created_at": "2026-12-02T00:00:00Z"
            },
            "organizer_pal_id": "pal-1",
            "keep_talking": true,
            "plan": {
                "id": "plan-1", "group_id": "group-1", "organizer_pal_id": "pal-1",
                "request_seq": 6, "status": "waiting", "current_step": 0,
                "steps": [{ "pal_id": "pal-2", "task": "draft", "status": "done" }],
                "created_at": "2026-12-02T00:00:00Z", "updated_at": "2026-12-02T00:00:00Z"
            }
        }))
        .unwrap();
        assert_eq!(group.reply_mode, PalGroupReplyMode::All);
        assert_eq!(group.members[1].status, PalGroupMemberStatus::Inactive);
        assert_eq!(
            group.members[1].model.as_ref().unwrap().model.as_deref(),
            Some("grok-4")
        );
        assert_eq!(group.round.unwrap().auto_round, 0);
        assert_eq!(group.last_message.unwrap().seq, 7);
        let plan = group.plan.unwrap();
        assert!(plan.status.is_open());
        assert_eq!(plan.steps[0].status, PalGroupPlanStepStatus::Done);
    }

    #[test]
    fn group_params_organizer_three_state_and_send() {
        let mut update = UpdateGroup {
            group_id: "group-1".to_owned(),
            ..UpdateGroup::default()
        };
        assert_eq!(
            PalAction::GroupsUpdate(Box::new(update.clone())).params(),
            json!({ "group_id": "group-1" })
        );
        update.organizer_pal_id = Some(None);
        assert_eq!(
            PalAction::GroupsUpdate(Box::new(update.clone())).params(),
            json!({ "group_id": "group-1", "organizer_pal_id": null })
        );
        update.organizer_pal_id = Some(Some("pal-1".to_owned()));
        assert_eq!(
            PalAction::GroupsUpdate(Box::new(update)).params(),
            json!({ "group_id": "group-1", "organizer_pal_id": "pal-1" })
        );

        // The client always sends mentions/mention_all/
        // client_id; attachments/split only when set.
        let send = PalAction::GroupsSend(Box::new(SendGroupMessage {
            group_id: "group-1".to_owned(),
            text: "hi".to_owned(),
            client_id: "client-1".to_owned(),
            ..SendGroupMessage::default()
        }));
        assert_eq!(
            send.params(),
            json!({
                "group_id": "group-1", "text": "hi", "mentions": [],
                "mention_all": false, "client_id": "client-1"
            })
        );
        assert_eq!(
            PalAction::GroupsMessages {
                group_id: "group-1".to_owned(),
                before_seq: None,
                after_seq: Some(7),
                limit: None,
            }
            .params(),
            json!({ "group_id": "group-1", "after_seq": 7 })
        );
        assert_eq!(
            PalAction::GroupsPlanEdit {
                group_id: "group-1".to_owned(),
                plan_id: "plan-1".to_owned(),
                position: 1,
                edit: PalGroupPlanStepEdit::Reassign {
                    pal_id: "pal-2".to_owned()
                },
            }
            .params()["edit"],
            json!({ "kind": "reassign", "pal_id": "pal-2" })
        );
    }

    #[test]
    fn channel_parse_and_secret_redaction() {
        let channel = PalChannel::parse(&json!({
            "id": "chan-1",
            "pal_id": "pal-1",
            "provider": "slack",
            "label": "Work Slack",
            "enabled": true,
            "status": "connected",
            "owner_user_ids": ["U1"],
            "guest_reply_limit": 5,
            "secrets": { "bot_token": "set", "app_token": "missing" },
            "created_at": "2026-12-01T00:00:00Z",
            "updated_at": "2026-12-02T00:00:00Z"
        }))
        .unwrap();
        assert_eq!(channel.provider.label(), "Slack");
        assert!(channel.provider.needs_app_token());
        assert_eq!(channel.audience, PalChannelAudience::Owner);
        assert_eq!(channel.secrets.bot_token, PalChannelSecretState::Set);
        assert_eq!(
            channel.secrets.app_token,
            Some(PalChannelSecretState::Missing)
        );

        let secrets = SetChannelSecrets {
            channel_id: "chan-1".to_owned(),
            bot_token: Some("xoxb-secret".to_owned()),
            app_token: None,
        };
        let debug = format!("{secrets:?}");
        assert!(!debug.contains("xoxb-secret"), "token leaked: {debug}");
        assert!(debug.contains("<redacted>"));
        assert_eq!(
            PalAction::ChannelsSetSecrets(Box::new(secrets)).params(),
            json!({ "channel_id": "chan-1", "bot_token": "xoxb-secret" })
        );
        // Empty string removes; absent stays.
        let remove = SetChannelSecrets {
            channel_id: "chan-1".to_owned(),
            bot_token: Some(String::new()),
            app_token: None,
        };
        assert_eq!(
            PalAction::ChannelsSetSecrets(Box::new(remove)).params(),
            json!({ "channel_id": "chan-1", "bot_token": "" })
        );
    }

    #[test]
    fn learning_and_draft_parse() {
        let state = PalAction::LearningGet {
            pal_id: "pal-1".to_owned(),
        }
        .parse_outcome(&json!({
            "pal_id": "pal-1",
            "nightly_review": true,
            "memory_enabled": true,
            "weekly_tidy": false,
            "running": false,
            "last_review": {
                "job": "review",
                "started_at": "2026-12-25T03:00:00Z",
                "finished_at": "2026-12-25T03:02:00Z",
                "outcome": "updated",
                "manual": true,
                "summary": "Saved 2 memories"
            }
        }))
        .unwrap();
        let PalOutcome::Learning(state) = state else {
            unreachable!("expected learning");
        };
        assert_eq!(
            state.last_review.unwrap().outcome,
            PalLearningOutcome::Updated
        );
        assert_eq!(
            PalAction::DraftsCreate {
                description: "a scout".to_owned(),
                name: Some(String::new()),
            }
            .params(),
            json!({ "description": "a scout" })
        );
        assert_eq!(
            PalAction::LearningSet {
                pal_id: "pal-1".to_owned(),
                nightly_review: Some(false),
                weekly_tidy: None,
            }
            .params(),
            json!({ "pal_id": "pal-1", "nightly_review": false })
        );
    }

    #[test]
    fn package_summary_and_adopt_round_trip() {
        let summary = PalAction::PackagesInspect {
            package: "{}".to_owned(),
        }
        .parse_outcome(&json!({
            "package_id": "scout",
            "package_version": "1.2.0",
            "format_version": 1,
            "name": "Scout",
            "capabilities": { "memory": true, "tasks": true, "automations": false, "own_skills": true },
            "skills": [{ "slug": "notes", "name": "Notes", "files": 2 }],
            "knowledge": ["Map"],
            "memories": 3,
            "routines": [{
                "name": "Morning", "prompt": "check in",
                "timing": { "kind": "daily", "time": "09:00" }, "enabled": false
            }],
            "file_count": 4,
            "content_bytes": 1234,
            "installed": { "pal_id": "pal-9", "name": "Scout", "package_version": "1.1.0" }
        }))
        .unwrap();
        let PalOutcome::PackageSummary(summary) = summary else {
            unreachable!("expected summary");
        };
        assert!(!summary.capabilities.automations);
        assert_eq!(
            summary.routines[0].timing,
            ScheduleTiming::Daily {
                time: "09:00".to_owned()
            }
        );
        assert_eq!(summary.installed.unwrap().package_version, "1.1.0");

        // A package (incl. an unknown timing kind from a
        // newer daemon) round-trips through adopt params.
        let package = PalPackage::parse(&json!({
            "format": "koko.pal",
            "format_version": 1,
            "package_id": "scout",
            "package_version": "1.2.0",
            "name": "Scout",
            "routines": [{
                "name": "Odd", "prompt": "x",
                "timing": { "kind": "moon_phase", "phase": "full" }
            }],
            "files": [{ "path": "SOUL.md", "content": "be kind" }],
            "integrity": { "SOUL.md": "abc" }
        }))
        .unwrap();
        let adopt = PalAction::PeerAdopt(Box::new(AdoptPal {
            transfer_id: "move-1".to_owned(),
            source_pal_id: "pal-1".to_owned(),
            heartbeat: Some(PalHeartbeat {
                revision: 2,
                enabled: true,
                interval_minutes: 60,
                quiet_start: 0,
                quiet_end: 8,
                intentions: vec![PalIntention {
                    id: "idea-1".to_owned(),
                    text: "the garden".to_owned(),
                    due: "2026-12-27T00:00:00Z".to_owned(),
                    expires: "2027-01-03T00:00:00Z".to_owned(),
                }],
                ..PalHeartbeat::default()
            }),
            heartbeat_guide: Some("check the garden".to_owned()),
            source_version: 3,
            versions: vec![PalVersionSummary {
                version: 3,
                source: PalVersionSource::Edit,
                created_at: "2026-12-20T00:00:00Z".to_owned(),
            }],
            package,
            package_origin: None,
            carry_over: Some("last words".to_owned()),
            carried_messages: 12,
            from_name: "Desk".to_owned(),
        }));
        let params = adopt.params();
        assert_eq!(
            params["package"]["routines"][0]["timing"],
            json!({ "kind": "moon_phase", "phase": "full" })
        );
        assert_eq!(params["package"]["files"][0]["encoding"], json!("utf8"));
        assert_eq!(params["versions"][0]["source"], json!("edit"));
        assert!(params.get("package_origin").is_none());
        // Heartbeat preferences + guide travel on the
        // move (v1 9f61367); absent ones stay absent.
        assert_eq!(params["heartbeat"]["interval_minutes"], json!(60));
        assert_eq!(
            params["heartbeat"]["intentions"][0]["text"],
            json!("the garden")
        );
        assert_eq!(params["heartbeat_guide"], json!("check the garden"));
    }

    #[test]
    fn notifications_parse() {
        assert_eq!(
            PalsChanged::parse(&json!({ "pal_id": "pal-1", "deleted": true })),
            PalsChanged {
                pal_id: Some("pal-1".to_owned()),
                deleted: true
            }
        );
        assert_eq!(
            MemoryChanged::parse(&json!({ "scope": { "kind": "user" } })).name,
            None
        );
        assert_eq!(
            PalGroupsChanged::parse(&json!({ "group_id": "g", "seq": 9 })).seq,
            Some(9)
        );
        assert!(PalChannelsChanged::parse(&json!({ "channel_id": "c", "deleted": true })).deleted);
    }

    #[test]
    fn outcome_errors_name_the_surface() {
        let err = PalAction::Get {
            pal_id: "pal-1".to_owned(),
        }
        .parse_outcome(&json!({}))
        .unwrap_err();
        assert_eq!(err, "The daemon returned no Pal.");
        assert_eq!(
            PalAction::Delete {
                pal_id: "pal-1".to_owned(),
                keep_threads: false,
            }
            .parse_outcome(&json!(null))
            .unwrap(),
            PalOutcome::Empty
        );
    }

    #[test]
    fn method_table_covers_the_46_wire_methods() {
        let scope = MemoryScope::User;
        let actions = [
            PalAction::List,
            PalAction::Get { pal_id: "p".into() },
            PalAction::Create(Box::default()),
            PalAction::Update(Box::default()),
            PalAction::SetFlags {
                pal_id: "p".into(),
                hidden: None,
                pinned: None,
            },
            PalAction::Lifecycle {
                pal_id: "p".into(),
                action: PalLifecycleAction::Pause,
            },
            PalAction::Duplicate { pal_id: "p".into() },
            PalAction::Delete {
                pal_id: "p".into(),
                keep_threads: false,
            },
            PalAction::Open { pal_id: "p".into() },
            PalAction::Versions { pal_id: "p".into() },
            PalAction::AvatarGet {
                pal_id: "p".into(),
                revision: 1,
            },
            PalAction::AvatarSet {
                pal_id: "p".into(),
                expected_version: 1,
                mime: "image/png".into(),
                data_base64: String::new(),
            },
            PalAction::MemoryScopes,
            PalAction::MemoryList {
                scope: scope.clone(),
            },
            PalAction::MemoryRead {
                scope: scope.clone(),
                name: "n".into(),
            },
            PalAction::MemorySearch {
                scope: None,
                query: "q".into(),
                limit: None,
            },
            PalAction::MemoryUpdate {
                scope: scope.clone(),
                name: "n".into(),
                title: "t".into(),
                body: "b".into(),
                expected_updated_at: None,
                force: false,
            },
            PalAction::MemoryDelete {
                scope: scope.clone(),
                name: "n".into(),
                expected_updated_at: None,
                force: false,
            },
            PalAction::MemoryClear { scope },
            PalAction::GroupsList,
            PalAction::GroupsCreate(Box::default()),
            PalAction::GroupsUpdate(Box::default()),
            PalAction::GroupsDelete {
                group_id: "g".into(),
            },
            PalAction::GroupsMessages {
                group_id: "g".into(),
                before_seq: None,
                after_seq: None,
                limit: None,
            },
            PalAction::GroupsSend(Box::default()),
            PalAction::GroupsContinue {
                group_id: "g".into(),
            },
            PalAction::GroupsStop {
                group_id: "g".into(),
            },
            PalAction::GroupsPlanAct {
                group_id: "g".into(),
                plan_id: "pl".into(),
                action: PalGroupPlanAction::Start,
            },
            PalAction::GroupsPlanEdit {
                group_id: "g".into(),
                plan_id: "pl".into(),
                position: 0,
                edit: PalGroupPlanStepEdit::Remove,
            },
            PalAction::DraftsCreate {
                description: "d".into(),
                name: None,
            },
            PalAction::LearningGet { pal_id: "p".into() },
            PalAction::LearningSet {
                pal_id: "p".into(),
                nightly_review: None,
                weekly_tidy: None,
            },
            PalAction::LearningRun { pal_id: "p".into() },
            PalAction::PackagesExport {
                pal_id: "p".into(),
                include_memory: false,
                include_user_context: false,
            },
            PalAction::PackagesInspect {
                package: "{}".into(),
            },
            PalAction::PackagesInstall {
                package: "{}".into(),
            },
            PalAction::PackagesUpdate {
                pal_id: "p".into(),
                package: "{}".into(),
            },
            PalAction::Move {
                pal_id: "p".into(),
                machine_id: "m".into(),
                expected_version: 1,
            },
            PalAction::PeerAdopt(Box::new(AdoptPal {
                transfer_id: "t".into(),
                source_pal_id: "p".into(),
                heartbeat: None,
                heartbeat_guide: None,
                source_version: 1,
                versions: Vec::new(),
                package: PalPackage::parse(&json!({ "package_id": "x" })).unwrap(),
                package_origin: None,
                carry_over: None,
                carried_messages: 0,
                from_name: String::new(),
            })),
            PalAction::Heartbeat {
                pal_id: "p".into(),
                revision: 0,
                action: HeartbeatAction::Run,
            },
            PalAction::ChannelsList { pal_id: None },
            PalAction::ChannelsCreate(Box::new(CreateChannel {
                pal_id: "p".into(),
                provider: PalChannelProvider::Telegram,
                label: None,
                owner_user_ids: Vec::new(),
            })),
            PalAction::ChannelsUpdate(Box::default()),
            PalAction::ChannelsDelete {
                channel_id: "c".into(),
            },
            PalAction::ChannelsTest {
                channel_id: "c".into(),
            },
            PalAction::ChannelsSetSecrets(Box::new(SetChannelSecrets {
                channel_id: "c".into(),
                bot_token: None,
                app_token: None,
            })),
        ];
        assert_eq!(actions.len(), 46);
        let methods: HashSet<&str> = actions.iter().map(PalAction::method).collect();
        assert_eq!(methods.len(), 46, "duplicate method spellings");
        for expected in [
            "pals.list",
            "pals.avatar.set",
            "memory.clear",
            "pals.groups.plan.edit",
            "pals.drafts.create",
            "pals.learning.run",
            "pals.packages.inspect",
            "pals.move",
            "peer.pals.adopt",
            "pals.channels.set_secrets",
            "pals.heartbeat",
        ] {
            assert!(methods.contains(expected), "missing {expected}");
        }
        // 13 reads (orchestration:read), 33 writes.
        assert_eq!(actions.iter().filter(|a| !a.is_mutation()).count(), 13);
        // Every action builds params without panicking.
        for action in &actions {
            assert!(action.params().is_object(), "{}", action.method());
        }
    }

    #[test]
    fn heartbeat_parses_and_defaults_opt_in() {
        let mut value = pal_json();
        value["heartbeat"] = json!({
            "revision": 4, "enabled": true,
            "interval_minutes": 30, "quiet_start": 22,
            "quiet_end": 7, "next_at": "2026-12-27T01:00:00Z",
            "intentions": [{ "id": "i1", "text": "idea",
                "due": "2026-12-27T00:00:00Z",
                "expires": "2027-01-03T00:00:00Z" },
                { "text": "no id, skipped" }],
            "history": [{ "at": "2026-12-26T23:00:00Z",
                "outcome": "suggested", "tokens": 812 }],
            "message": { "id": "m1", "thread_id": "thread-1",
                "at": "2026-12-26T23:00:00Z", "text": "try this",
                "reason": "you mentioned it" },
            "month_tokens": 12_345,
            "preview": "Next check in 30 minutes"
        });
        let pal = Pal::parse(&value).unwrap();
        let heartbeat = pal.heartbeat.as_ref().unwrap();
        assert_eq!(heartbeat.revision, 4);
        assert_eq!(heartbeat.intentions.len(), 1);
        assert_eq!(heartbeat.history[0].tokens, 812);
        assert_eq!(heartbeat.month_tokens, 12_345);
        // Round-trips for peer.pals.adopt.
        assert_eq!(PalHeartbeat::parse(&heartbeat.to_json()), *heartbeat);
        // Absent heartbeat: opt-in hourly, quiet 0-8
        // (v1 palHeartbeat.test).
        assert!(Pal::parse(&pal_json()).unwrap().heartbeat.is_none());
        assert_eq!(
            PalHeartbeat::config(None),
            HeartbeatAction::Configure {
                enabled: false,
                interval_minutes: 60,
                quiet_start: 0,
                quiet_end: 8,
            }
        );
        let interval = |action: HeartbeatAction| match action {
            HeartbeatAction::Configure {
                interval_minutes, ..
            } => interval_minutes,
            _ => 0,
        };
        assert_eq!(interval(HeartbeatAction::less_often(None)), 120);
        assert_eq!(
            interval(HeartbeatAction::less_often(Some(&PalHeartbeat {
                interval_minutes: 960,
                ..PalHeartbeat::default()
            }))),
            1440
        );
        assert_eq!(heartbeat_hour(8), "08:00");
    }

    #[test]
    fn heartbeat_action_params_and_card_gate() {
        let configure = PalAction::Heartbeat {
            pal_id: "pal-1".into(),
            revision: 4,
            action: HeartbeatAction::Configure {
                enabled: true,
                interval_minutes: 60,
                quiet_start: 0,
                quiet_end: 8,
            },
        };
        assert_eq!(configure.method(), "pals.heartbeat");
        assert!(configure.is_mutation());
        assert_eq!(
            configure.params(),
            json!({ "pal_id": "pal-1", "revision": 4,
                "action": "configure", "enabled": true,
                "interval_minutes": 60, "quiet_start": 0,
                "quiet_end": 8 })
        );
        for (action, expected) in [
            (
                HeartbeatAction::Remember { text: "x".into() },
                json!({ "pal_id": "p", "revision": 0,
                    "action": "remember", "text": "x" }),
            ),
            (
                HeartbeatAction::Forget { id: "i".into() },
                json!({ "pal_id": "p", "revision": 0,
                    "action": "forget", "id": "i" }),
            ),
            (
                HeartbeatAction::Dismiss { id: "m".into() },
                json!({ "pal_id": "p", "revision": 0,
                    "action": "dismiss", "id": "m" }),
            ),
            (
                HeartbeatAction::Later { id: "m".into() },
                json!({ "pal_id": "p", "revision": 0,
                    "action": "later", "id": "m" }),
            ),
            (
                HeartbeatAction::Run,
                json!({ "pal_id": "p", "revision": 0,
                    "action": "run" }),
            ),
        ] {
            assert_eq!(
                PalAction::Heartbeat {
                    pal_id: "p".into(),
                    revision: 0,
                    action,
                }
                .params(),
                expected
            );
        }
        // Card gate (v1 palHeartbeat.test): active Pal,
        // canonical chat, enabled, message in that chat.
        let mut value = pal_json();
        value["status"] = json!("active");
        value["heartbeat"] = json!({ "enabled": true,
            "message": { "id": "m1", "thread_id": "thread-1",
                "at": "2026-12-26T23:00:00Z", "text": "hi",
                "reason": "why" } });
        let pal = Pal::parse(&value).unwrap();
        assert_eq!(
            heartbeat_card(Some(&pal), "thread-1").map(|m| m.id.as_str()),
            Some("m1")
        );
        assert!(heartbeat_card(Some(&pal), "other").is_none());
        assert!(heartbeat_card(None, "thread-1").is_none());
        let mut paused = pal.clone();
        paused.status = PalStatus::Paused;
        assert!(heartbeat_card(Some(&paused), "thread-1").is_none());
        let mut off = pal;
        off.heartbeat.as_mut().unwrap().enabled = false;
        assert!(heartbeat_card(Some(&off), "thread-1").is_none());
        assert!(explore_heartbeat("idea").ends_with("\n\nidea"));
        // v1 Heartbeat.test interval cases (44e1640).
        assert_eq!(format_heartbeat_interval(30), "30m");
        assert_eq!(format_heartbeat_interval(60), "1h");
        assert_eq!(format_heartbeat_interval(90), "1h 30m");
        assert_eq!(format_heartbeat_interval(240), "4h");
        assert_eq!(format_heartbeat_interval(1440), "24h");
    }
}
