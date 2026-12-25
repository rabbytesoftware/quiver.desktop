#!/usr/bin/env bash
set -uo pipefail
MODE=${1:-both}
OUT=${OUT:-docker/native/evidence}
MC=github.com/rabbyte/minecraft
SCREENS=(
  "home||"
  "home-scrolled||:scroll=800"
  "palette||:click=130,17"
  "row-menu||:rclick=110,298"
  "recommended|recommended|"
  "search|search:server|"
  "library|library|"
  "collections|collections|"
  "collection|collection:github.com/rabbyte/game-servers|"
  "remote|remote|"
  "settings-general|settings|"
  "settings-engine|settings:engine|"
  "arrow-running|arrow:$MC|"
  "arrow-activity|arrow:github.com/rabbyte/caddy|"
  "arrow-nobanner|arrow:github.com/rabbyte/terraria|"
  "arrow-narrow|arrow:$MC|:resize=1000,800"
  "arrow-settings|arrow:$MC:settings|"
  "arrow-variables|arrow:$MC:variables|"
  "arrow-inspect|arrow:$MC:inspect|"
  "arrow-404|arrow:github.com/none/missing|"
  "arrow-error|arrow:error|"
)
run_mode() {
  local mode=$1
  for entry in "${SCREENS[@]}"; do
    IFS='|' read -r name route actions <<<"$entry"
    QUIVER_DEMO_ROUTE=$route QUIVER_DEMO_THEME=$mode CAPTURE_WAIT=${CAPTURE_WAIT:-9} \
      bash crates/quiver-app/capture.sh "boards-$mode/$name$actions" || echo "capture failed: $name ($mode)"
  done
}
[[ $MODE != dark ]] && run_mode light
[[ $MODE != light ]] && run_mode dark
