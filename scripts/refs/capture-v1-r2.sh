#!/usr/bin/env bash
# Capture the v1 R2 reference snaps at efrizalde/koko b482d8f
# (v0.3.2): transcript tail, composer draft, model picker,
# light + dark at 1280x820. Same harness as the sidebar refs
# (capture-v1-sidebar.sh, docs/refs-b482d8f.md); scene/seed
# definitions: docs/refs-r2-b482d8f.md.
#
#   scripts/refs/capture-v1-r2.sh [out-root]
#
# Out root gets the repo parity layout (transcript/ + composer/
# reference-b482d8f/ with PNGs + manifest.json) plus fakedaemon
# logs. Default out root is the repo parity/ dir.
#
# Env: REFS_WORK, V1_REPO, SKIP_ADDON_BUILD as in the sidebar
# script. Needs the same Linux packages; preflight fails with
# the exact apt line instead of hanging in the app.
set -euo pipefail

V1_REV=b482d8f493096d9081b78b3f6c6bad2edab4e5f8
here=$(cd "$(dirname "$0")" && pwd)
out=${1:-"$here/../../parity"}
mkdir -p "$out"
out=$(cd "$out" && pwd)
work=${REFS_WORK:-"$HOME/.cache/koko-rune-refs"}
v1="$work/koko-v1"
mkdir -p "$work"

fail() { echo "refs: $*" >&2; exit 1; }

# --- preflight -------------------------------------------------
for tool in bun pnpm python3 xvfb-run git; do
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
if [ "${SKIP_ADDON_BUILD:-0}" != 1 ] \
   && ! ls "$app"/native/build/gpuix-native.*.node >/dev/null 2>&1; then
  (cd "$app" && KOKO_NATIVE_CHECKS=0 ./native/update.sh)
fi
ls "$app"/native/build/gpuix-native.*.node >/dev/null 2>&1 \
  || fail "fork addon missing after update.sh (native/build/gpuix-native.*.node)"

# --- seeded daemon + capture, one profile per scene group -----
# transcript: fakedaemon `full` (fixture threads, Alpha in
# transcript-era order). composer: `composer` profile (Streaming
# second, the draft/picker-era order). One daemon serves one
# profile, so each group gets its own daemon + log.
cp "$here/capture-r2.ts" "$app/scripts/refs-capture-r2.ts"
port=${REFS_PORT:-44173}
export KOKO_URL="http://127.0.0.1:$port" KOKO_TOKEN=parity
export REFS_SCRATCH="$work/scratch-r2"
rm -rf "$REFS_SCRATCH"

capture_group() {
  group=$1 profile=$2
  python3 "$here/fakedaemon.py" "$port" "$profile" \
    >"$out/fakedaemon-$group.log" 2>&1 &
  fake_pid=$!
  # shellcheck disable=SC2064
  trap "kill $fake_pid 2>/dev/null || true" EXIT
  sleep 1
  grep -q "profile=$profile" "$out/fakedaemon-$group.log" \
    || fail "fakedaemon ($profile) did not start; see $out/fakedaemon-$group.log"
  # -extension Composite: without it captures come out black
  # (see capture-v1-sidebar.sh).
  (cd "$app" && timeout 600 xvfb-run -a \
    -s '-screen 0 1440x900x24 -extension Composite' \
    bun scripts/refs-capture-r2.ts "$group" "$out")
  kill "$fake_pid" 2>/dev/null || true
  trap - EXIT
  grep -q "rpc threads.list" "$out/fakedaemon-$group.log" \
    || fail "$group: app never asked fakedaemon for threads.list"
}

capture_group transcript full
grep -q "rpc threads.get" "$out/fakedaemon-transcript.log" \
  || fail "transcript thread never opened (no threads.get)"
capture_group composer composer
grep -q "rpc providers.list" "$out/fakedaemon-composer.log" \
  || fail "composer never asked fakedaemon for providers.list"

# --- verify PNGs + write per-surface manifests ----------------
python3 - "$out" "$V1_REV" <<'PY'
import json, struct, sys, pathlib
out, rev = pathlib.Path(sys.argv[1]), sys.argv[2]
surfaces = {
    "transcript": ("rich-bottom", "fakedaemon full profile, "
                   "Transcript parity fixture tail"),
    "composer": (None, "fakedaemon composer profile, Free-chat draft, "
                       "stored Codex/GPT-6.1-Sol/Low choices"),
}
for surface, (stem, seed) in surfaces.items():
    ref = out / surface / "reference-b482d8f"
    names = ([f"{stem}-{t}-1280x820.png" for t in ("light", "dark")]
             if stem else
             [f"{s}-{t}-1280x820.png"
              for s in ("draft", "model-picker")
              for t in ("light", "dark")])
    manifest = {"v1_repo": "efrizalde/koko", "v1_rev": rev,
                "surface": surface, "size": [1280, 820],
                "seed": seed, "material": "solid", "files": {}}
    for name in names:
        data = (ref / name).read_bytes()
        assert data[:8] == b"\x89PNG\r\n\x1a\n", f"{name}: not a PNG"
        w, h = struct.unpack(">II", data[16:24])
        assert (w, h) == (1280, 820), f"{name}: {w}x{h}, want 1280x820"
        manifest["files"][name] = {"width": w, "height": h,
                                   "bytes": len(data)}
    (ref / "manifest.json").write_text(
        json.dumps(manifest, indent=2) + "\n")
    print("refs: verified", surface, ", ".join(manifest["files"]))
PY
echo "refs: done -> $out"
