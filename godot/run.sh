#!/usr/bin/env bash
# Builds and starts the optional Godot version on Linux x86-64. Everything it makes goes under stage/godot.
#   bash godot/run.sh                 start
#   bash godot/run.sh --assets DIR    start with this folder of exported assets
#   bash godot/run.sh --build         build only
#   bash godot/run.sh -- ARGS         pass ARGS to Godot
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
work=${FFTA_GODOT_WORK:-$here/../stage/godot}
. "$here/tools/versions.env"
build_only=
while [ $# -gt 0 ]; do
  case $1 in
    --assets) FFTA_ASSETS=$(cd "$2" && pwd); export FFTA_ASSETS; shift 2 ;;
    --build) build_only=1; shift ;;
    --) shift; break ;;
    *) echo "Unknown option $1" >&2; exit 2 ;;
  esac
done
mkdir -p "$work"
work=$(cd "$work" && pwd)
name=Godot_v${GODOT_VERSION}_linux.x86_64
if [ ! -x "$work/$name" ]; then
  echo "Downloading Godot $GODOT_VERSION"
  # The archive stays, so a second run does not download it again.
  curl -fL -o "$work/$name.zip" "https://github.com/godotengine/godot/releases/download/$GODOT_VERSION/$name.zip"
  echo "$GODOT_LINUX_SHA256  $work/$name.zip" | sha256sum -c -
  unzip -oq "$work/$name.zip" -d "$work"
fi
CARGO_TARGET_DIR=$work/target cargo build --release --locked --manifest-path "$here/Cargo.toml"
mkdir -p "$here/project/bin"
# Replace the file atomically: a running Godot process may still have the old library mapped.
bridge_tmp=$(mktemp "$here/project/bin/.libffta_bridge.XXXXXX")
trap 'rm -f -- "$bridge_tmp"' EXIT
cp -- "$work/target/release/libffta_bridge.so" "$bridge_tmp"
chmod --reference="$work/target/release/libffta_bridge.so" "$bridge_tmp"
mv -f -- "$bridge_tmp" "$here/project/bin/libffta_bridge.so"
trap - EXIT
# Keeps the settings of this Godot beside it, apart from any other Godot of the user.
touch "$work/._sc_"
# Registers the extension and the scripts. Godot needs it once for each change of them. On a new copy of the project
# Godot 4.8 does the work and then aborts while it closes, so one failure is followed by a second try.
import() { "$work/$name" --headless --path "$here/project" --import > "$work/import.log" 2>&1; }
import || import || { cat "$work/import.log" >&2; exit 1; }
[ -n "$build_only" ] || exec "$work/$name" --path "$here/project" "$@"
