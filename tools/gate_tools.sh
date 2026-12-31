# Shared by tools/gate.sh: one check of the tools that the gate starts.
# missing_tools NAME...: prints "MISSING TOOL: name" for each name that is not on PATH and
# returns 1 when one or more are missing, so a run names all of them at one time.
missing_tools() {
  local name missing=0
  for name in "$@"; do
    if ! command -v "$name" >/dev/null 2>&1; then
      echo "MISSING TOOL: $name"
      missing=1
    fi
  done
  return "$missing"
}
# require_tools NAME...: ends the run with exit code 1 when missing_tools finds a tool missing.
require_tools() {
  missing_tools "$@" || exit 1
}
