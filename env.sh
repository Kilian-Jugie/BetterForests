# BetterForests helpers. Source it, then:
#
#   run  [game args…]     build & launch the game with this mod; everything you pass goes to the
#                         game, e.g. `run --world Test --creative`. The first line echoes the mod
#                         version from sunrise-mod.toml — the game's Mods screen shows the same.
#   conf                  open the game folder's config/ (where better_forests.toml lives) in
#                         your file explorer.
#
# Convention: every change to the mod bumps the last digit of `version` in sunrise-mod.toml, so
# you can always tell which build you are playing.
#
# Override the game or the prepared resources without editing this file:
#   BF_GAME=… BF_RESOURCES=… . env.sh

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# The mod tool (the same one the workspace's mods/env.sh puts on PATH).
export PATH="/home/kilian/dev/Rust/sunrise-ws/tools/bin:$PATH"

GAME="${BF_GAME:-$HOME/.local/share/sunrise/launcher/versions/nightly-2026-11-20-9425651/sunrise-client}"
RESOURCES="${BF_RESOURCES:-$HOME/dev/Rust/sunrise-ws/mods/.resources/26.3}"
PREPARED="$HOME/.local/share/sunrise/launcher/versions/nightly-2026-11-20-9425651/.local/sunrise-client/26.3"

run() {
  (
    cd "$SCRIPT_DIR" || exit 1
    echo "better_forests $(sed -n 's/^version = "\(.*\)"/\1/p' sunrise-mod.toml)"
    # The game refuses prepared resources inside the launcher's data folder (its lease), so a
    # scratch copy is kept outside; refresh it on demand if it is missing.
    if [ ! -d "$RESOURCES" ]; then
      echo "copying prepared resources (once, ~690 MB)…"
      mkdir -p "$(dirname "$RESOURCES")"
      cp -r "$PREPARED" "$RESOURCES" || exit 1
    fi
    exec cargo sunrise-mod run --game "$GAME" --resources "$RESOURCES" -- "$@"
  )
}

conf() {
  local dir="$SCRIPT_DIR/target/sunrise-mod/run/game/config"
  mkdir -p "$dir"
  xdg-open "$dir" >/dev/null 2>&1 &
}
