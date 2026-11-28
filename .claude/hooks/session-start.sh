#!/bin/bash
# Cloud-session setup: native build deps, software Vulkan (lavapipe) for captures, a working
# pinned Rust toolchain, the wasm32 target and wasm-bindgen for the browser build, Playwright's
# Chromium check, and a prebuilt `pav` for the MCP server (.mcp.json). The server connects while
# this hook still runs: its `cargo run` waits on the build lock, so `MCP_TIMEOUT` in settings.json
# (default 30 s) must outlast a cold build (~4.5 min on 4 cores). Assassin's Keg additions:
# scripts/setup-game.sh. The Windows cross-build and Wine (1.4 GB) stay with scripts/setup-linux.sh.
set -euo pipefail

if [ "${CLAUDE_CODE_REMOTE:-}" != "true" ]; then
  exit 0
fi

cd "$CLAUDE_PROJECT_DIR"

pkgs=(build-essential pkg-config libasound2-dev libudev-dev mesa-vulkan-drivers vulkan-tools
  xvfb libxkbcommon-x11-0 libx11-xcb1 libxcursor1 libxrandr2 libxi6)
missing=()
for p in "${pkgs[@]}"; do
  dpkg -s "$p" >/dev/null 2>&1 || missing+=("$p")
done
if [ ${#missing[@]} -gt 0 ]; then
  sudo_() { if [ "$(id -u)" = 0 ]; then "$@"; else sudo "$@"; fi; }
  sudo_ apt-get update -q
  sudo_ env DEBIAN_FRONTEND=noninteractive apt-get install -y -q "${missing[@]}"
fi

# The pinned toolchain (rust-toolchain.toml) isn't in the image: rustup installs it on first use,
# and the MCP server's `cargo run` starts with this hook. rustup isn't safe to run twice at once
# (on 2026-11-28 the two left it half-installed, with no cargo), so let a running install finish,
# then check the toolchain and reinstall it if it's broken.
rustup_bin=$(command -v rustup)
rustup_busy() { # a proxy (cargo, rustc) execs the real tool once its toolchain is in, so a
  local p       # process still running rustup's own binary is installing or another rustup command
  for p in /proc/[0-9]*; do [ "$p/exe" -ef "$rustup_bin" ] && return 0; done 2>/dev/null
  return 1
}
wait_rustup() { # at most 3 min (an install takes under 1): a rustup that collided can hang for good
  local _
  for _ in $(seq 90); do rustup_busy || return 0; sleep 2; done
  echo "session-start: a rustup process is still running after 3 min; going on" >&2
}
toolchain_ok() ( # look, don't install
  export RUSTUP_AUTO_INSTALL=0
  { cargo --version && rustc --version && cargo fmt --version && cargo clippy --version; } >/dev/null 2>&1
)
if ! toolchain_ok; then # give the MCP server's `cargo run` the first go at installing it
  for _ in $(seq 10); do rustup_busy && break; sleep 1; done
fi
for _ in 1 2 3; do
  wait_rustup
  toolchain_ok && break
  rustup toolchain uninstall "$(sed -n 's/^channel *= *"\(.*\)"$/\1/p' rust-toolchain.toml)" >/dev/null 2>&1 || true
  rustup toolchain install || true # a rustup that starts meanwhile can break this one: go round
done
toolchain_ok || { echo "session-start: the Rust toolchain is still broken after 3 installs" >&2; exit 1; }

echo 'export CARGO_BUILD_JOBS=4' >> "${CLAUDE_ENV_FILE:-/dev/null}"
scripts/setup-game.sh
CARGO_BUILD_JOBS=4 cargo build --locked -q -p pav_tools --bin pav
