# BetterForests helpers. Source it, then:
#
#   run  [game args…]     build & launch the pinned game with this mod; everything you pass goes
#                         to the game, e.g. `run --world Test --creative`. The first line echoes
#                         the mod version from sunrise-mod.toml — the Mods screen shows the same.
#   conf                  open the game folder's config/ (where better_forests.toml lives) in
#                         your file explorer.
#
# Convention: every change to the mod bumps the last digit of `version` in sunrise-mod.toml, so
# you can always tell which build you are playing.
#
# Override the prepared resources without editing this file:
#   BF_RESOURCES=… . env.sh
#
# The game is the pinned SDK build's own: this tool refuses `--game` for a native mod, so the
# game comes with the pin (bots: sunrise-ctl launch --offscreen for unattended tests).

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# The mod tool (the same one the workspace's mods/env.sh puts on PATH).
export PATH="/home/kilian/dev/Rust/sunrise-ws/tools/bin:$PATH"

# Prepared with the dev build's (2026-11-26, ba1f24e) sunrise-prepare.
RESOURCES="${BF_RESOURCES:-$HOME/dev/Rust/sunrise-ws/mods/.resources/dev26.3}"

run() {
  (
    cd "$SCRIPT_DIR" || exit 1
    echo "better_forests $(sed -n 's/^version = "\(.*\)"/\1/p' sunrise-mod.toml)"
    if [ ! -d "$RESOURCES" ]; then
      echo "prepared resources missing: $RESOURCES" >&2
      echo "prepare them with the pinned build's sunrise-prepare (Java 25+):" >&2
      echo "  sunrise-prepare --prepare --server-jar <26.3 server.jar> --output \"$RESOURCES\"" >&2
      exit 1
    fi
    exec cargo sunrise-mod run --resources "$RESOURCES" -- "$@"
  )
}

conf() {
  local dir="$SCRIPT_DIR/target/sunrise-mod/run/game/config"
  mkdir -p "$dir"
  xdg-open "$dir" >/dev/null 2>&1 &
}
