#!/usr/bin/env bash
# Runs the desktop app with hot reload. FINANZAS_DB=<path> points it at another database.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
pnpm --dir desktop install
# Its own identifier lets it run next to the installed app, which only allows one instance.
config='{"identifier":"io.github.leoglez10.finanzas.dev"}'
# A dev server already on the port (left by QA, say) is reused.
if curl -sf -o /dev/null http://localhost:1420; then config='{"identifier":"io.github.leoglez10.finanzas.dev","build":{"beforeDevCommand":""}}'; fi
pnpm --dir desktop tauri dev --config "$config"
