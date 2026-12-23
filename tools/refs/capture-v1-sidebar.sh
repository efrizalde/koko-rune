#!/usr/bin/env bash
# Re-capture the v1 sidebar reference snaps at efrizalde/koko
# 8e4c057 (v0.4.0), seeded identically to the Rune
# `sidebar-selected{,-dark}` scenes (docs/r1-sidebar-audit.md
# §7.2). Method + local blocker: docs/v1-8e4c057-refs-plan.md.
#
#   tools/refs/capture-v1-sidebar.sh [out-dir]
#
# Env: REFS_WORK (scratch checkout root, default
# ~/.cache/koko-rune-refs), V1_REPO (default
# https://github.com/efrizalde/koko), SKIP_ADDON_BUILD=1 to
# reuse an already-built fork addon in the checkout.
#
# Needs (Linux): bun, pnpm 11.25.0, xvfb-run, Rust
# 1.97.1 (GPUIX fork toolchain) + cargo for xtask (seeded
# fakedaemon + manifests, Rust; no python), and GPUI's
# system packages
# incl. a Vulkan ICD (Mesa lavapipe headless). Preflight
# fails with the exact apt line instead of hanging in the app.
set -euo pipefail

V1_REV=8e4c057e07a7ae309201960f01e203c30782d128
here=$(cd "$(dirname "$0")" && pwd)
out=${1:-"$here/../../parity/sidebar/reference-8e4c057"}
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
printf '
[workspace]
' >>"$work/xtask-src/Cargo.toml"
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

# --- fork native addon (the slow part, ~7 min in v1 CI) -------
# The npm @gpuix/native prebuilt is NOT the reference renderer:
# Koko's fork addon (native/FORK pin) is. update.sh fetches and
# builds it; KOKO_NATIVE_CHECKS=0 skips its on-screen checks.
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
cp "$here/capture-sidebar.ts" "$app/scripts/refs-capture-sidebar.ts"
port=${REFS_PORT:-44173}
"$xtask" fakedaemon "$port" sidebar >"$out/fakedaemon.log" 2>&1 &
fake_pid=$!
trap 'kill $fake_pid 2>/dev/null || true' EXIT
sleep 1
grep -q "profile=sidebar" "$out/fakedaemon.log" \
  || fail "fakedaemon did not start; see $out/fakedaemon.log"

export KOKO_URL="http://127.0.0.1:$port" KOKO_TOKEN=parity
export REFS_SCRATCH="$work/scratch"
rm -rf "$REFS_SCRATCH"
# -extension Composite: without it Xvfb's 32-bit visual makes
# GPUI's window redirect off-screen and captures come out black
# (v1 .github/workflows/gpuix-platforms.yml).
(cd "$app" && timeout 600 xvfb-run -a \
  -s '-screen 0 1440x900x24 -extension Composite' \
  bun scripts/refs-capture-sidebar.ts "$out")

# --- verify: seeded state was really reached -------------------
grep -q "rpc threads.list" "$out/fakedaemon.log" \
  || fail "app never asked fakedaemon for threads.list"
grep -q "rpc threads.get" "$out/fakedaemon.log" \
  || fail "selected thread never opened (no threads.get)"
"$xtask" manifest-sidebar "$out" "$V1_REV"
echo "refs: done -> $out"
