#!/usr/bin/env bash
# Capture the v1 v0.5.2-surface reference snaps at
# efrizalde/koko e8bec33: worktree groups, Storage
# worktrees, Usage Profile, queued tray, skill
# insert-as-text, startup-failed, light + dark at
# 1280x820. These are the seeded Rune scenes the
# 48-frame denominator does not cover yet
# (docs/seed052-r58.md).
# Same harness as the r5 refs (capture-v1-r5.sh).
#
#   tools/refs/capture-v1-v052.sh [out-root]
#
# Out root gets the repo parity layout (v052/
# reference-e8bec33/ with PNGs + manifest.json) plus the
# fakedaemon log. Default out root is the repo parity/ dir.
#
# Env: REFS_WORK, V1_REPO, SKIP_ADDON_BUILD as in the sidebar
# script. Needs the same Linux packages; preflight fails with
# the exact apt line instead of hanging in the app.
set -euo pipefail

V1_REV=e8bec3326776771603ea7e4aba6678d70b91fec3
here=$(cd "$(dirname "$0")" && pwd)
out=${1:-"$here/../../parity"}
mkdir -p "$out"
out=$(cd "$out" && pwd)
work=${REFS_WORK:-"$HOME/.cache/koko-rune-refs"}
v1="$work/koko-v1"
mkdir -p "$work"

fail() { echo "refs: $*" >&2; exit 1; }

# --- preflight -------------------------------------------------
for tool in bun pnpm cargo xvfb-run git; do
  command -v "$tool" >/dev/null || fail "missing $tool"
done
rustc +1.97.1 --version >/dev/null 2>&1 \
  || fail "missing Rust 1.97.1 (rustup toolchain install 1.97.1 --profile minimal)"
apt_line="gcc g++ clang pkg-config libfontconfig-dev libfreetype-dev libwayland-dev libxkbcommon-x11-dev libx11-xcb-dev libxcb1-dev libssl-dev libzstd-dev libvulkan1 mesa-vulkan-drivers vulkan-tools xvfb xauth x11-utils imagemagick fonts-dejavu-core dbus fonts-noto-color-emoji fonts-noto-cjk"
if [ "$(uname)" = Linux ]; then
  ldconfig -p 2>/dev/null | grep -q 'libxkbcommon-x11\.so' \
    || fail "libxkbcommon-x11 missing; install: sudo apt-get install -y $apt_line"
  ls /usr/share/vulkan/icd.d/*.json >/dev/null 2>&1 \
    || fail "no Vulkan ICD (headless needs Mesa lavapipe); install: sudo apt-get install -y $apt_line"
fi

repo=$(cd "$here/../.." && pwd)
# Seeded fakedaemon + manifest verification are Rust xtask;
# build once, standalone: a workspace build resolves the
# app's git `rune` dependency, which the capture does not
# need and refs CI cannot always fetch. Prefer the v1 fork
# toolchain when installed (refs CI).
rm -rf "$work/xtask-src"
cp -r "$repo/xtask" "$work/xtask-src"
printf '\n[workspace]\n' >>"$work/xtask-src/Cargo.toml"
sed -i '/^\[lints\]/,/^workspace = true/d' "$work/xtask-src/Cargo.toml"
if rustup toolchain list 2>/dev/null | grep -q '^1\.97\.1'; then
  RUSTUP_TOOLCHAIN=1.97.1 cargo build --release \
    --manifest-path "$work/xtask-src/Cargo.toml" \
    --target-dir "$work/xtask-target"
else
  cargo build --release \
    --manifest-path "$work/xtask-src/Cargo.toml" \
    --target-dir "$work/xtask-target"
fi
xtask="$work/xtask-target/release/xtask"

# --- v1 checkout at the pinned rev ----------------------------
if [ ! -d "$v1/.git" ]; then
  if [ -d "$v1" ] && [ -n "$(ls -A "$v1")" ]; then
    # CI cache restored native/build without the checkout.
    git init -q "$v1"
    git -C "$v1" remote add origin "${V1_REPO:-https://github.com/efrizalde/koko}"
  else
    git clone --filter=blob:none "${V1_REPO:-https://github.com/efrizalde/koko}" "$v1"
  fi
fi
git -C "$v1" fetch -q origin "$V1_REV" || true
git -C "$v1" checkout -q --detach "$V1_REV"
[ "$(git -C "$v1" rev-parse HEAD)" = "$V1_REV" ] \
  || fail "v1 checkout is not at $V1_REV"
echo "refs: v1 at $(git -C "$v1" rev-parse --short HEAD)"

app="$v1/apps/gpuix"
(cd "$app" && pnpm install --frozen-lockfile)

# --- fork native addon (the reference renderer, not npm) ------
# Stamp guard: a cached addon from an older pin must not
# render new-pin refs. Rebuild unless the stamp matches the
# FORK commit in this checkout (stamp caches with the addon).
fork_commit=$(sed -n 's/^commit=//p' "$app/native/FORK" | head -n 1)
[ -n "$fork_commit" ] || fail "no commit= in native/FORK"
stamp="$app/native/build/.refs-fork-commit"
if [ "${SKIP_ADDON_BUILD:-0}" != 1 ] && { \
     ! ls "$app"/native/build/gpuix-native.*.node >/dev/null 2>&1 \
     || [ "$(cat "$stamp" 2>/dev/null)" != "$fork_commit" ]; }; then
  echo "refs: building fork addon for FORK commit $fork_commit"
  (cd "$app" && KOKO_NATIVE_CHECKS=0 ./native/update.sh)
  mkdir -p "$app/native/build"
  printf '%s' "$fork_commit" >"$stamp"
else
  echo "refs: fork addon stamp matches FORK commit $fork_commit"
fi
ls "$app"/native/build/gpuix-native.*.node >/dev/null 2>&1 \
  || fail "fork addon missing after update.sh (native/build/gpuix-native.*.node)"

# --- seeded daemon + capture ----------------------------------
# One fakedaemon (`v052` profile: full thread set + the
# v0.5.2 surface rows, xtask/src/seed_v052.rs) serves
# both themes; the driver launches the app twice per
# theme (second launch has no daemon URL, for the
# startup-failed surface).
cp "$here/capture-v052.ts" "$app/scripts/refs-capture-v052.ts"
port=${REFS_PORT:-44173}
export KOKO_URL="http://127.0.0.1:$port" KOKO_TOKEN=parity
export REFS_SCRATCH="$work/scratch-v052"
rm -rf "$REFS_SCRATCH"

"$xtask" fakedaemon "$port" v052 \
  >"$out/fakedaemon-v052.log" 2>&1 &
fake_pid=$!
# shellcheck disable=SC2064
trap "kill $fake_pid 2>/dev/null || true" EXIT
sleep 1
grep -q "profile=v052" "$out/fakedaemon-v052.log" \
  || fail "fakedaemon did not start; see $out/fakedaemon-v052.log"
# -extension Composite: without it captures come out black
# (see capture-v1-sidebar.sh).
(cd "$app" && timeout 900 xvfb-run -a \
  -s '-screen 0 1440x900x24 -extension Composite' \
  bun scripts/refs-capture-v052.ts "$out")
kill "$fake_pid" 2>/dev/null || true
trap - EXIT
for rpc in threads.list storage.worktrees usage.summary \
    queue.list skills.list; do
  grep -q "rpc $rpc" "$out/fakedaemon-v052.log" \
    || fail "app never asked fakedaemon for $rpc"
done

# --- verify PNGs + write the manifest -------------------------
"$xtask" manifest-v052 "$out" "$V1_REV"
echo "refs: done -> $out"
