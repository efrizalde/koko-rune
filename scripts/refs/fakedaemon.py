#!/usr/bin/env python3
"""Seeded fake kokod for parity captures (stdlib only).

HTTP POST /session + WebSocket JSON-RPC on 127.0.0.1:<port>
(default 44173), answering the boot sequence with the M2/M3 seed
(projects Alpha/Beta/Gamma, fixed thread ids, transcript fixture
turns, provider catalog) and empty/generic shapes for everything
else. State is canned; mutations return ok. This is the CI port
of the local bitmap-harness fakedaemon (parity-new/src/
fakedaemon.rs in the rescore worktree).

The parity/ references were captured per milestone against a
seed that changed between passes, so no single seed state
matches every reference: the M2 sidebar shots predate the M3
fixture threads (Alpha shows three threads and the Recents
section fits), the M3 transcript shot orders Alpha by fixture
recency, and the M4 composer shots show Streaming second. The
profile argument selects the reference-era state per scene
instead of scoring one scene against another era's seed:

- full (default): every thread, transcript-era Alpha order.
- sidebar: no approval/streaming/transcript fixture threads,
  so Recents is on screen like the M2 selected reference.
- composer: Alpha in the M4 draft/model-picker order
  (Streaming second), same thread set as full.

Provider catalog contents mirror the model-picker reference
(agent order, Codex models) and the M4 new-app capture (Claude
Sonnet/Opus); model descriptions are reconstructed past the
reference's truncation point. The reference's Codex/GPT-6.1-Sol
composer default came from stored client defaults, not the
daemon; the capture harness seeds that stored state with
scripts/parity/seed_composer_state.py instead of relabelling
the Claude catalog here.

Usage: fakedaemon.py [port] [profile]
Point the app at it with KOKO_URL=http://127.0.0.1:<port>
KOKO_TOKEN=parity. Every RPC is logged to stdout (flush per line)
so a capture that never connected is visible in the job log.
"""

import base64
import binascii
import hashlib
import json
import socket
import struct
import sys
import threading

WS_GUID = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11"


def tid(n):
    return "01a2583e-0000-7000-8000-%012d" % n


def project(pid, name, path):
    return {"id": pid, "name": name, "path": path, "is_git": True,
            "created_at": "2026-12-09T00:00:00Z",
            "updated_at": "2026-12-09T00:00:00Z"}


PROFILES = ("full", "sidebar", "composer")


def thread(n, proj, title, status, seq, pinned, updated="12:00"):
    return {"id": tid(n), "project_id": proj, "title": title,
            "provider": {"kind": "claude-code", "instance": "default"},
            "status": status, "pinned": pinned,
            "permission_mode": "supervised", "cwd": "/seed",
            "created_at": "2026-12-09T00:00:00Z",
            "updated_at": "2026-12-09T%s:00Z" % updated,
            "last_seq": seq}


def projects():
    return {"projects": [
        project("alpha", "Alpha Service", "/seed/alpha"),
        project("beta", "Beta Mobile", "/seed/beta"),
        project("gamma", "Gamma Experiments With A Long Project Name",
                "/seed/gamma"),
    ]}


def threads(profile="full"):
    free = "00000000-0000-0000-0000-000000000001"
    # Sidebar order is pinned, then updated_at, then last_seq.
    # The composer-era Alpha order (Streaming second) is the
    # only profile difference besides the sidebar thread set;
    # Investigate stays first on its pin either way.
    alpha_updated = {}
    if profile == "composer":
        alpha_updated = {12: "12:05", 2: "12:04", 1: "12:03",
                         11: "12:02", 13: "12:01"}
    rows = [
        thread(3, "alpha", "Investigate p99 latency", "idle", 30, True),
        thread(2, "alpha",
               "Add retry backoff to the payment webhook handler "
               "and cover it with tests", "idle", 29, False,
               alpha_updated.get(2, "12:00")),
        thread(1, "alpha", "Fix the flaky checkout test", "idle", 28,
               False, alpha_updated.get(1, "12:00")),
    ]
    if profile != "sidebar":
        # M3 fixture threads; absent from the M2 sidebar seed,
        # where their rows push Recents off the 820px frame.
        rows += [
            thread(11, "alpha", "Approval fixture",
                   "awaiting-approval", 27, False,
                   alpha_updated.get(11, "12:00")),
            thread(12, "alpha", "Streaming fixture", "running", 26,
                   False, alpha_updated.get(12, "12:00")),
            thread(13, "alpha", "Transcript parity fixture", "idle",
                   25, False, alpha_updated.get(13, "12:00")),
        ]
    rows += [
        thread(4, "beta", "Turn that will fail without a provider",
               "failed", 24, False),
        thread(5, "beta", "Offline queue for uploads", "idle", 23, False),
        thread(6, "beta", "Crash on rotation in the photo picker",
               "idle", 22, False),
        thread(7, "gamma", "Spike: on-device summarization", "idle", 21, False),
        thread(8, "gamma", "Prototype the new onboarding flow",
               "idle", 20, False),
        # Recents/Continue order in every reference that shows
        # them is Brainstorm before Quick question.
        thread(102, free, "Brainstorm names for the release",
               "idle", 19, False, "12:02"),
        thread(101, free, "Quick question about lifetimes", "idle",
               18, False, "12:01"),
    ]
    return {"threads": rows, "activity": [], "head_seq": 100,
            "archived": [{"project_id": "alpha", "count": 1}]}


def transcript():
    turns = [
        # The rich-bottom reference frames the tail with the
        # previous turn's 9:12 footer at the top; without this
        # turn the seed shows the date separator there instead.
        ("What about the rollout order?",
         "Start with the nullable column, then the compare-and-swap, "
         "and only then the backfill, so every step can be rolled "
         "back on its own if the numbers move.",
         "2026-12-09T09:11:00Z", "2026-12-09T09:12:00Z"),
        ("Can we ship the column without the code change?",
         "Yes. The column is nullable and unused until the "
         "compare-and-swap lands, so the migration can go out first "
         "and bake for a day. That also gives the backfill time to "
         "finish on the large tenant tables.",
         "2026-12-09T09:12:00Z", "2026-12-09T09:13:00Z"),
        ("How long does the backfill take?",
         "About 11 minutes for 2.1M rows at 500 rows per batch with "
         "the 50 ms pause. Without the pause it finishes in 3 minutes "
         "but holds row locks long enough to spike checkout latency, "
         "so keep the pause.",
         "2026-12-09T09:13:00Z", "2026-12-09T09:14:00Z"),
        ("Should the webhook return 200 on a lost CAS?",
         "Yes — a lost compare-and-swap means the order is already in "
         "a terminal state, which is a successful delivery from the "
         "provider's perspective. Returning 5xx would trigger retries "
         "that can never succeed.",
         "2026-12-09T09:14:00Z", "2026-12-09T09:15:00Z"),
        ("What about metrics?",
         "Added a counter `orders_cas_conflict_total` labelled by "
         "writer. If it stays near zero after rollout, the race is "
         "gone; a spike would mean a writer we missed.",
         "2026-12-09T09:15:00Z", "2026-12-09T09:16:00Z"),
    ]
    out = []
    for i, (q, a, user_at, at) in enumerate(turns):
        seq = i * 3 + 1
        out.append({"role": "user", "id": "u%d" % i, "turn_id": "t%d" % i,
                    "seq": seq, "at": user_at,
                    "message": {"parts": [{"type": "text", "text": q}]}})
        out.append({"role": "assistant", "id": "a%d" % i,
                    "turn_id": "t%d" % i, "seq": seq + 1, "at": at,
                    "segment": 0, "text": a, "complete": True})
        out.append({"role": "turn_summary", "turn_id": "t%d" % i,
                    "seq": seq + 2, "at": at, "stop_reason": "end_turn",
                    "usage": {}, "duration_ms": 60000,
                    "terminal_message_id": "a%d" % i})
    return out


def model(mid, name, description, efforts, is_default=False):
    return {"id": mid, "display_name": name,
            "description": description, "efforts": efforts,
            "default_effort": efforts[0] if efforts else None,
            "is_default": is_default}


CODEX_EFFORTS = ["low", "medium", "high", "xhigh", "max", "ultra"]
CLAUDE_EFFORTS = ["low", "medium", "high", "xhigh", "max"]


def provider_status(kind):
    """One ProviderStatus, as providers.list/catalog return it.

    Agent order and Codex models mirror the model-picker
    reference; Claude models mirror the M4 new-app capture
    (Sonnet, then Opus). No Claude model is marked default:
    the seeded target has no model pick, and a catalog default
    would rename the chip from Claude Code to that model on
    every scene, which no reference shows. Other agents carry
    no models; their catalogs were never captured.
    """
    catalogs = {
        "codex": ("Codex", CODEX_EFFORTS, [
            model("gpt-6.1-sol", "GPT-6.1-Sol",
                  "Latest workhorse model for coding",
                  CODEX_EFFORTS, is_default=True),
            model("gpt-6-astra", "GPT-6-Astra",
                  "Frontier intelligence for the most demanding work",
                  CODEX_EFFORTS),
            model("gpt-6-sol", "GPT-6-Sol",
                  "Previous generation workhorse model",
                  CODEX_EFFORTS),
            model("gpt-6-luna", "GPT-6-Luna",
                  "Fast and affordable model for everyday tasks",
                  CODEX_EFFORTS),
            model("gpt-5.6-sol", "GPT-5.6-Sol",
                  "Older generation workhorse model",
                  CODEX_EFFORTS),
            model("gpt-5.6-terra", "GPT-5.6-Terra",
                  "Older balanced model for straightforward work",
                  CODEX_EFFORTS),
        ]),
        "claude-code": ("Claude Code", CLAUDE_EFFORTS, [
            model("sonnet", "Sonnet",
                  "Balanced model for everyday coding",
                  CLAUDE_EFFORTS),
            model("opus", "Opus",
                  "Most capable model for complex work",
                  CLAUDE_EFFORTS),
        ]),
        "opencode": ("OpenCode", [], []),
        "pi": ("pi", [], []),
        "omp": ("Oh My Pi", [], []),
        "cursor": ("Cursor", [], []),
        "antigravity": ("Antigravity", [], []),
        "grok-build": ("Grok Build", [], []),
    }
    name, efforts, models = catalogs.get(kind, (kind, [], []))
    return {"kind": kind, "display_name": name, "available": True,
            "supported_permission_modes": ["supervised",
                                           "accept-edits", "auto",
                                           "full-access"],
            "supports_model_switch": True,
            "supports_effort_switch": True,
            "supported_efforts": efforts, "models": models,
            "instances": ["default"]}


AGENT_KINDS = ["codex", "claude-code", "opencode", "pi", "omp",
               "cursor", "antigravity", "grok-build"]


def providers():
    return {"providers": [provider_status(k) for k in AGENT_KINDS]}


def accounts():
    return {"accounts": [
        {"provider": {"kind": k, "instance": "default"},
         "name": provider_status(k)["display_name"],
         "status": "signed_in", "is_default": True}
        for k in AGENT_KINDS]}


# --- R3 dock seed (docs/refs-dock-b482d8f.md) ------------------
# One coherent Alpha workspace behind the transcript fixture
# thread tid(13): the same files appear in Changes, Explorer,
# the editor tab and commit history, so every dock scene is a
# view of one seeded repo, not seven unrelated fixtures.

DOCK_FILES = [
    {"path": "src/payments/webhook.rs", "status": "modified",
     "additions": 42, "deletions": 18, "binary": False},
    {"path": "src/payments/retry.rs", "status": "added",
     "additions": 87, "deletions": 0, "binary": False},
    {"path": "tests/webhook_retry.rs", "status": "modified",
     "additions": 64, "deletions": 6, "binary": False},
    {"path": "Cargo.lock", "status": "modified",
     "additions": 12, "deletions": 12, "binary": False,
     "generated": True},
]

WEBHOOK_RS = """//! Payment webhook handler: verify, deduplicate, apply.

use crate::payments::retry::{backoff, RetryPolicy};
use crate::store::Orders;

pub struct Webhook {
    orders: Orders,
    policy: RetryPolicy,
}

impl Webhook {
    pub fn new(orders: Orders) -> Self {
        Self { orders, policy: RetryPolicy::default() }
    }

    /// Applies one delivery. A lost compare-and-swap means the
    /// order is already terminal, so the caller answers 200.
    pub async fn handle(&self, event: Event) -> Result<Ack, Error> {
        let order = self.orders.get(event.order_id).await?;
        if order.state.is_terminal() {
            return Ok(Ack::AlreadyApplied);
        }
        match self.orders.apply(event.id, event.kind).await {
            Ok(()) => Ok(Ack::Applied),
            Err(Error::Conflict) => Ok(Ack::AlreadyApplied),
            Err(err) if err.is_transient() => {
                let delay = backoff(self.policy, event.attempt);
                Err(Error::RetryAfter(delay))
            }
            Err(err) => Err(err),
        }
    }
}
"""


def dock_diff(params):
    source = params.get("source") or {}
    kind = source.get("kind", "thread") if isinstance(source, dict) \
        else "thread"
    if params.get("thread_id") != tid(13):
        return {"from": "", "to": "", "files": [], "patch": ""}
    if kind == "commit":
        files = DOCK_FILES[:2]
    elif kind in ("staged",):
        files = DOCK_FILES[:1]
    else:
        files = DOCK_FILES
    return {"from": "9f31c2a", "to": "working tree",
            "files": files, "patch": ""}


def dock_git_status(params):
    if params.get("thread_id") != tid(13):
        return {"is_git": False, "dirty_files": 0,
                "ahead": 0, "behind": 0, "files": []}
    return {"is_git": True, "branch": "main", "dirty_files": 3,
            "staged_files": 1, "unstaged_files": 2,
            "conflicted_files": 0, "remote": "origin",
            "ahead": 1, "behind": 0, "upstream": "origin/main",
            "remote_url":
                "https://github.com/efrizalde/alpha-service",
            "pull_request": None,
            "files": [
                {"path": "src/payments/webhook.rs",
                 "staged": True, "unstaged": True},
                {"path": "src/payments/retry.rs",
                 "untracked": True},
                {"path": "tests/webhook_retry.rs",
                 "unstaged": True},
            ]}


def dock_git_log(params):
    rows = [
        ("a41f9c2e8b7d6c5a4f3e2d1c0b9a8f7e6d5c4b3a",
         "Add retry backoff to the payment webhook handler",
         "2026-12-09T08:42:00Z", ["main", "origin/main"], True),
        ("9f31c2a4b5c6d7e8f90a1b2c3d4e5f60718293a4",
         "Make order apply a compare-and-swap",
         "2026-12-08T16:05:00Z", [], False),
        ("77b0d19c2e3f4a5b6c7d8e9f0a1b2c3d4e5f6071",
         "Add orders_cas_conflict_total counter",
         "2026-12-08T11:31:00Z", [], False),
        ("51e8a04f3b2c1d0e9f8a7b6c5d4e3f2a1b0c9d8e",
         "Nullable rollout column for payments",
         "2026-12-07T15:54:00Z", [], False),
        ("3c6d92b81a0f9e8d7c6b5a4938271605f4e3d2c1",
         "Cover the flaky checkout test with a regression case",
         "2026-12-07T09:12:00Z", [], False),
        ("18aa47d5c6b7a8091a2b3c4d5e6f708192a3b4c5",
         "Initial Alpha Service scaffold",
         "2026-12-05T10:00:00Z", [], False),
    ]
    commits = []
    for i, (hash_, subject, date, refs, head) in enumerate(rows):
        commits.append({
            "hash": hash_, "author": "Grope", "date": date,
            "subject": subject, "refs": refs, "is_head": head,
            "parents": [rows[i + 1][0]] if i + 1 < len(rows)
                       else [],
            "lane": 0, "lane_count": 1,
            "incoming": [] if i == 0 else [0],
            "through": [],
            "outgoing": [0] if i + 1 < len(rows) else [],
        })
    return {"commits": commits, "branch": "main",
            "has_more": False}


def _entry(name, path, kind):
    return {"name": name, "path": path, "kind": kind,
            "size": None}


DOCK_TREE = {
    "": [_entry("docs", "docs", "directory"),
         _entry("src", "src", "directory"),
         _entry("tests", "tests", "directory"),
         _entry("Cargo.lock", "Cargo.lock", "file"),
         _entry("Cargo.toml", "Cargo.toml", "file"),
         _entry("README.md", "README.md", "file")],
    "src": [_entry("payments", "src/payments", "directory"),
            _entry("lib.rs", "src/lib.rs", "file"),
            _entry("main.rs", "src/main.rs", "file"),
            _entry("orders.rs", "src/orders.rs", "file")],
    "src/payments": [
        _entry("mod.rs", "src/payments/mod.rs", "file"),
        _entry("retry.rs", "src/payments/retry.rs", "file"),
        _entry("webhook.rs", "src/payments/webhook.rs", "file")],
    "tests": [_entry("webhook_retry.rs",
                     "tests/webhook_retry.rs", "file")],
    "docs": [_entry("rollout.md", "docs/rollout.md", "file")],
}


def dock_notes():
    def note(nid, title, preview, updated, pinned=False,
             scope="project", project="alpha", checklist=(0, 0)):
        return {"id": nid, "scope": scope, "project_id": project,
                "thread_id": None, "title": title,
                "preview": preview,
                "checklist": {"done": checklist[0],
                              "total": checklist[1]},
                "pinned": pinned, "revision": 1,
                "created_at": "2026-12-05T10:00:00Z",
                "updated_at": updated}
    return {"notes": [
        note("note-rollout", "Rollout order",
             "Nullable column first, then the compare-and-swap, "
             "then the backfill.",
             "2026-12-09T09:20:00Z", pinned=True),
        note("note-webhook", "Webhook retry budget",
             "Five attempts over two minutes; a lost CAS is a "
             "200, not a retry.",
             "2026-12-09T08:55:00Z", checklist=(2, 3)),
        note("note-backfill", "Backfill timings",
             "11 minutes for 2.1M rows at 500 per batch with "
             "the 50 ms pause.",
             "2026-12-08T17:40:00Z"),
        note("note-metrics", "Conflict counter watch",
             "orders_cas_conflict_total should stay near zero "
             "after rollout.",
             "2026-12-08T12:15:00Z"),
    ]}


def dock_pulls():
    def pr(number, title, head, additions, deletions, **kw):
        row = {"number": number, "title": title,
               "url": "https://github.com/efrizalde/"
                      "alpha-service/pull/%d" % number,
               "state": "OPEN", "head": head, "base": "main",
               "is_draft": False, "author": "efrizalde",
               "updated_at": "2026-12-09T09:05:00Z",
               "created_at": "2026-12-08T14:00:00Z",
               "additions": additions, "deletions": deletions}
        row.update(kw)
        return row
    return {"pull_requests": [
        pr(128, "Add retry backoff to the payment webhook "
                "handler", "webhook-retry", 193, 24,
           review_decision="REVIEW_REQUIRED",
           merge_state_status="BLOCKED"),
        pr(127, "Nullable rollout column for payments",
           "rollout-column", 86, 12,
           review_decision="APPROVED",
           merge_state_status="CLEAN"),
        pr(126, "Spike: on-device summarization for order "
                "notes", "summarize-spike", 412, 30,
           is_draft=True),
        pr(124, "Fix the flaky checkout test",
           "checkout-flake", 58, 41,
           checks_summary={"passed": 9, "failed": 2,
                           "pending": 0}),
    ]}


def dock_artifacts():
    def artifact(seq, title, path, output):
        return {"seq": seq, "at": "2026-12-09T09:10:00Z",
                "call": {"id": "art-%d" % seq, "name": "Artifact",
                         "input": {"title": title,
                                   "file_path": path}},
                "output": output, "is_error": False}
    return {"artifacts": [
        artifact(41, "Webhook retry dashboard",
                 "artifacts/retry-dashboard.html",
                 {"url": "https://claude.ai/artifacts/"
                         "webhook-retry-dashboard"}),
        artifact(38, "Rollout checklist",
                 "artifacts/rollout-checklist.html",
                 {"status": "completed"}),
    ], "next_before_seq": None}


def result(method, params, profile="full"):
    if not isinstance(params, dict):
        params = {}
    if method == "daemon.info":
        return {"version": "0.3.2", "protocol_version": 1,
                "environment_id": "parity", "hostname": "parity",
                "os": "linux", "arch": "x86_64",
                "data_dir": "/tmp/parity-new/data", "scopes": [],
                "started_at": "2026-12-20T00:00:00Z",
                "machine_id": "127.0.0.1"}
    if method == "projects.list":
        return projects()
    if method == "threads.list":
        return threads(profile)
    if method == "events.subscribe":
        return {"subscription_id": "sub-1", "head_seq": 100}
    if method == "threads.get":
        want = params.get("thread_id")
        if not isinstance(want, str):
            want = ""
        row = next((r for r in threads(profile)["threads"]
                    if r["id"] == want),
                   {"id": want, "title": "", "project_id": "alpha"})
        entries = transcript() if want == tid(13) else []
        return {"thread": row, "transcript": entries, "as_of_seq": 100,
                "pending_approvals": [], "notes": None}
    if method == "providers.list":
        return providers()
    if method == "providers.accounts.list":
        return accounts()
    if method == "providers.accounts.catalog":
        # The result is one ProviderStatus for the requested
        # account's kind, not a {models, efforts} wrapper.
        provider = params.get("provider")
        kind = provider.get("kind") if isinstance(provider, dict) else ""
        if not isinstance(kind, str):
            kind = ""
        return provider_status(kind)
    if method == "spaces.list":
        return {"spaces": []}
    if method == "network.status":
        return {"enabled": False, "machines": []}
    if method == "schedules.list":
        return {"schedules": []}
    if method == "notes.list":
        return dock_notes()
    if method == "tasks.items.list":
        return {"items": []}
    if method == "sessions.scan_projects":
        return {"projects": []}
    if method == "settings.get":
        # Required Settings fields at b482d8f; {} crashes the
        # composer on settings.providers[kind].
        return {"default_provider": "claude-code",
                "default_permission_mode": "supervised",
                "worktrees_default": False, "generate_titles": True,
                "providers": {}, "notifications": True,
                "auto_update_harnesses": False,
                "auto_update_daemon": False,
                "background": {"session_idle_minutes": 30,
                               "max_idle_sessions": 4,
                               "terminal_idle_minutes": 30,
                               "daemon_idle_exit_minutes": 0,
                               "save_power_on_battery": False,
                               "keep_awake_while_working": False},
                "access": {"tailscale": False},
                "computer_use": {"enabled": False,
                                 "foreground": "ask"},
                "orchestration": {"max_active_children": 4,
                                  "lead_max_children": 8,
                                  "max_depth": 2},
                "tell_agents_about_koko": True}
    # b482d8f boot RPCs the reference-era seed predates. Generic
    # {} crashes the client (usage.limits -> machine.globalLimits
    # .find on undefined, seen in CI debug shot); answer the
    # empty shapes from packages/koko-client types at b482d8f.
    if method == "usage.limits":
        return {"providers": [], "accounts": []}
    if method == "threads.unread.list":
        return []
    if method == "requests.progress":
        return {"items": []}
    if method == "harness_updates.list":
        return {"updates": []}
    if method == "ports.list":
        return {"forwards": []}
    # Thread-page RPCs: wrong list keys crash the content page
    # ("Something went wrong in this page") while the sidebar
    # paints fine.
    if method == "queue.list":
        return {"messages": []}
    if method == "tasks.list":
        return {"tasks": []}
    if method == "threads.messages.list":
        return {"messages": []}
    if method == "threads.target.get":
        return {"target": {"provider": {"kind": "claude-code",
                                         "instance": "default"}},
                "account_override": False,
                "effective_permission_mode": "supervised"}
    if method == "threads.diff":
        # R3 dock Changes (and per-turn footer hydration):
        # the seeded Alpha workspace diff for tid(13).
        return dock_diff(params)
    if method == "threads.checkpoints":
        return {"checkpoints": [
            {"thread_id": tid(13), "turn_id": "t3",
             "before": "9f31c2a", "after": "a41f9c2",
             "created_at": "2026-12-09T09:15:00Z"},
            {"thread_id": tid(13), "turn_id": "t4",
             "before": "a41f9c2", "after": "a41f9c2",
             "created_at": "2026-12-09T09:16:00Z"},
        ]}
    if method == "git.status":
        return dock_git_status(params)
    if method == "git.log":
        return dock_git_log(params)
    if method == "files.list":
        path = params.get("path") or ""
        return {"entries": DOCK_TREE.get(path, [])}
    if method in ("files.read", "threads.files.read"):
        content = WEBHOOK_RS
        return {"content": content, "truncated": False,
                "binary": False, "size": len(content.encode()),
                "version": "seed-1"}
    if method == "github.pr.list":
        return dock_pulls()
    if method == "github.issue.list":
        return {"issues": [], "has_more": False}
    if method == "threads.artifacts.list":
        return dock_artifacts()
    if method == "git.branches":
        # New-chat scope resolves to Alpha first, so the draft
        # tray loads branches before Free chat is picked;
        # generic {} crashes the page on result.branches.
        return {"current": "main", "remembered": None,
                "branches": [{"name": "main", "is_current": True,
                              "committed_at": 1765267200}]}
    if method == "threads.search":
        return {"hits": []}
    if method == "skills.list":
        return {"skills": []}
    if method == "files.search":
        return {"files": []}
    if method.endswith(".list"):
        return {"items": []}
    return {}


def log(msg):
    print(msg, flush=True)


def read_exact(conn, buf, n):
    while len(buf) < n:
        chunk = conn.recv(65536)
        if not chunk:
            raise ConnectionError("closed")
        buf += chunk
    return buf[:n], buf[n:]


def ws_send(conn, opcode, payload):
    head = bytes([0x80 | opcode])
    if len(payload) < 126:
        head += bytes([len(payload)])
    elif len(payload) <= 0xFFFF:
        head += b"\x7e" + struct.pack(">H", len(payload))
    else:
        head += b"\x7f" + struct.pack(">Q", len(payload))
    conn.sendall(head + payload)


MAX_WS_PAYLOAD = 16 * 1024 * 1024


class WsError(Exception):
    """Protocol violation: log it and close, never guess."""


def _no_dup_keys(pairs):
    obj = {}
    for key, value in pairs:
        if key in obj:
            raise ValueError("duplicate key %r" % key)
        obj[key] = value
    return obj


def handle_ws(conn, buf, profile):
    """buf holds bytes already read past the upgrade headers."""
    log("ws connected")
    fragments = None  # None = no fragmented message in progress
    try:
        while True:
            head, buf = read_exact(conn, buf, 2)
            fin = head[0] & 0x80
            opcode = head[0] & 0x0F
            masked = head[1] & 0x80
            length = head[1] & 0x7F
            # Fail closed on framing no real client produces:
            # unmasked client frames, RSV bits, unknown
            # opcodes, fragmented/oversized control frames and
            # non-minimal length encodings used to be answered
            # like well-formed RPC, so a broken client stack
            # captured a healthy-looking scene. A payload cap
            # keeps a garbage length from buffering unboundedly.
            if head[0] & 0x70:
                raise WsError("RSV bits set")
            if not masked:
                raise WsError("unmasked client frame")
            if opcode not in (0x0, 0x1, 0x2, 0x8, 0x9, 0xA):
                raise WsError("unknown opcode 0x%x" % opcode)
            if length == 126:
                raw, buf = read_exact(conn, buf, 2)
                length = struct.unpack(">H", raw)[0]
                if length < 126:
                    raise WsError("non-minimal length encoding")
            elif length == 127:
                raw, buf = read_exact(conn, buf, 8)
                length = struct.unpack(">Q", raw)[0]
                if length <= 0xFFFF or length >> 63:
                    raise WsError("non-minimal length encoding")
            if opcode >= 0x8 and (not fin or length > 125):
                raise WsError("fragmented or oversized control frame")
            if length > MAX_WS_PAYLOAD:
                raise WsError("frame payload %d over cap" % length)
            mask, buf = read_exact(conn, buf, 4)
            payload, buf = read_exact(conn, buf, length)
            payload = bytes(b ^ mask[i % 4]
                            for i, b in enumerate(payload))
            if opcode == 0x8:  # close
                if length == 1:
                    raise WsError("close frame with 1-byte payload")
                ws_send(conn, 0x8, payload)
                break
            if opcode == 0x9:  # ping
                ws_send(conn, 0xA, payload)
                continue
            if opcode == 0xA:  # pong: nothing owed
                continue
            if opcode == 0x0:
                if fragments is None:
                    raise WsError("continuation without a message")
                fragments += payload
            else:
                if fragments is not None:
                    raise WsError("new message inside fragmented one")
                fragments = payload
            if len(fragments) > MAX_WS_PAYLOAD:
                raise WsError("fragmented message over cap")
            if not fin:
                continue
            text, fragments = fragments, None
            # Malformed RPC gets a JSON-RPC error (or a logged
            # close when there is no id to answer), never a
            # silent drop or a thread traceback: a capture
            # whose boot RPCs were garbage must read as broken
            # in the job log, not hang or fake a scene.
            try:
                req = json.loads(text.decode("utf-8"),
                                 object_pairs_hook=_no_dup_keys)
            except (ValueError, UnicodeDecodeError) as exc:
                log("rpc parse error: %s" % exc)
                ws_send(conn, 0x1, json.dumps(
                    {"jsonrpc": "2.0", "id": None,
                     "error": {"code": -32700,
                               "message": "parse error"}}).encode())
                continue
            if not isinstance(req, dict) \
                    or not isinstance(req.get("method"), str) \
                    or not isinstance(req.get("params", {}), dict):
                log("rpc invalid request: %r" % (req,))
                ws_send(conn, 0x1, json.dumps(
                    {"jsonrpc": "2.0",
                     "id": req.get("id") if isinstance(req, dict)
                     else None,
                     "error": {"code": -32600,
                               "message": "invalid request"}}
                    ).encode())
                continue
            method = req["method"]
            params = req.get("params", {})
            log("rpc %s params=%s" % (method, json.dumps(params)))
            if "id" in req:
                reply = {"jsonrpc": "2.0", "id": req["id"],
                         "result": result(method, params, profile)}
                ws_send(conn, 0x1, json.dumps(reply).encode("utf-8"))
    except WsError as exc:
        log("ws protocol error: %s" % exc)
        try:
            ws_send(conn, 0x8, struct.pack(">H", 1002))
        except OSError:
            pass
    except (ConnectionError, OSError) as exc:
        log("ws ended: %s" % exc)
    log("ws closed")


def _http_error(conn, status, why):
    log("http rejected: %s %s" % (status, why))
    body = why.encode("ascii", "replace")
    conn.sendall(
        b"HTTP/1.1 %s\r\ncontent-type: text/plain\r\n"
        b"content-length: %d\r\nconnection: close\r\n\r\n%s"
        % (status.encode("ascii"), len(body), body))


def handle(conn, profile):
    try:
        buf = b""
        while b"\r\n\r\n" not in buf:
            if len(buf) > 65536:
                _http_error(conn, "431 Request Header Fields Too Large",
                            "header block over cap")
                return
            chunk = conn.recv(65536)
            if not chunk:
                return
            buf += chunk
        head, _, rest = buf.partition(b"\r\n\r\n")
        text = head.decode("latin-1")
        lines = text.splitlines()
        log("http %s" % (lines[0] if lines else ""))
        parts = lines[0].split(" ") if lines else []
        if len(parts) != 3 or not parts[2].startswith("HTTP/1."):
            _http_error(conn, "400 Bad Request", "bad request line")
            return
        method, target = parts[0], parts[1]
        path = target.split("?", 1)[0]
        headers = {}
        for line in lines[1:]:
            if ":" not in line or line[:1] in (" ", "\t"):
                _http_error(conn, "400 Bad Request", "bad header line")
                return
            key, _, value = line.partition(":")
            key = key.strip().lower()
            if key in headers:
                _http_error(conn, "400 Bad Request",
                            "duplicate header %s" % key)
                return
            headers[key] = value.strip()

        def tokens(name):
            return {t.strip().lower()
                    for t in headers.get(name, "").split(",")}

        # Only the two boot exchanges are served. Anything else
        # -- a wrong path, a GET wearing the session route, an
        # upgrade missing its key/version -- used to get the
        # session ticket with 200, so a client pointed at the
        # wrong endpoint captured as if it had booted.
        if "websocket" in tokens("upgrade"):
            key = headers.get("sec-websocket-key", "")
            try:
                key_ok = len(base64.b64decode(key, validate=True)) == 16
            except (ValueError, binascii.Error):
                key_ok = False
            if method != "GET" or "upgrade" not in tokens("connection") \
                    or headers.get("sec-websocket-version") != "13" \
                    or not key_ok:
                _http_error(conn, "400 Bad Request",
                            "malformed websocket upgrade")
                return
            accept = base64.b64encode(hashlib.sha1(
                (key + WS_GUID).encode("ascii")
            ).digest()).decode("ascii")
            conn.sendall((
                "HTTP/1.1 101 Switching Protocols\r\n"
                "Upgrade: websocket\r\n"
                "Connection: Upgrade\r\n"
                "Sec-WebSocket-Accept: %s\r\n\r\n" % accept
            ).encode("ascii"))
            handle_ws(conn, rest, profile)
            return
        if method != "POST" or path != "/session":
            _http_error(conn, "404 Not Found",
                        "only POST /session and websocket upgrade")
            return
        body = b'{"ticket":"parity"}'
        conn.sendall(
            b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n"
            b"content-length: %d\r\nconnection: close\r\n\r\n%s"
            % (len(body), body))
    except (ConnectionError, OSError) as exc:
        log("handle ended: %s" % exc)
    finally:
        try:
            conn.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass
        conn.close()


def main():
    # Extra args used to be ignored (a mistyped profile landed
    # in argv[3] and the default seed served silently), a
    # non-numeric port tracebacked, and port 0 bound an
    # ephemeral port while the log claimed 127.0.0.1:0 -- the
    # app then never connected and the capture hung.
    if len(sys.argv) > 3:
        print("error: usage: fakedaemon.py [port] [profile]",
              file=sys.stderr)
        return 2
    port_text = sys.argv[1] if len(sys.argv) > 1 else "44173"
    if not (port_text.isascii() and port_text.isdigit()) \
            or not 1 <= int(port_text) <= 65535:
        print("error: bad port %r (want 1-65535)" % port_text,
              file=sys.stderr)
        return 2
    port = int(port_text)
    profile = sys.argv[2] if len(sys.argv) > 2 else "full"
    if profile not in PROFILES:
        print("error: unknown profile %r (want one of %s)"
              % (profile, ", ".join(PROFILES)), file=sys.stderr)
        return 2
    server = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    try:
        server.bind(("127.0.0.1", port))
    except OSError as exc:
        print("error: cannot bind 127.0.0.1:%d: %s" % (port, exc),
              file=sys.stderr)
        return 2
    server.listen(16)
    log("fakedaemon listening on 127.0.0.1:%d profile=%s"
        % (port, profile))
    while True:
        conn, _ = server.accept()
        threading.Thread(target=handle, args=(conn, profile),
                         daemon=True).start()


if __name__ == "__main__":
    sys.exit(main())
