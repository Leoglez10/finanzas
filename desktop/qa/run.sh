#!/usr/bin/env bash
# Drives the real debug app with a QA script on a throwaway demo database; never touches real data.
#   pnpm --dir desktop dev &            # vite on :1420
#   desktop/qa/run.sh desktop/qa/movimientos.js [screenshot.png]
#   desktop/qa/run.sh --build           # only builds; QA_BUILT=1 then skips it (qa.blood runs every script this way)
# Scripts report PASS/FAIL lines through the debug-only qa_log command; exits 1 on any FAIL or timeout.
set -euo pipefail
QA=$(cd "$(dirname "$0")" && pwd); APP="$QA/../src-tauri"; BIN="$QA/../../target/debug"
# Its own identifier: the installed app allows a single instance, and would swallow this one.
# QA_PORT is for a second checkout with its own vite (pnpm exec vite --port 1421), so two can test at once.
export TAURI_CONFIG="{\"identifier\":\"io.github.leoglez10.finanzas.dev${QA_PORT:-}\",\"build\":{\"devUrl\":\"http://localhost:${QA_PORT:-1420}\"}}"
[[ -n "${QA_BUILT:-}" ]] || (cd "$APP" && cargo build -q --bins --example demo_db && cargo build -q -p finanzas-mcp)
[[ "$1" != --build ]] || exit 0
DB=$(mktemp -d); touch "$DB/app.log"
trap 'kill "${PID:-0}" 2>/dev/null || true; rm -rf "$DB"' EXIT
"$BIN/examples/demo_db" "$DB/finanzas.db" >/dev/null
# __QA__ in a script becomes this folder, so scripts can use desktop/qa/fixtures.
# rendimiento.js measures real frames, so it runs without the prelude.
settle="$QA/fixtures/settle.js"; [[ "$1" != *rendimiento.js ]] || settle=/dev/null
FINANZAS_DB="$DB/finanzas.db" FINANZAS_DEV_EVAL="$(cat "$settle"; sed "s#__QA__#$QA#g" "$1")" "$BIN/finanzas-desktop" >"$DB/app.log" 2>&1 &
PID=$!
# An agent at work, for qa/agente.js: reads the accounts, then records a purchase.
if [[ "$1" == *agente.js ]]; then
  (sleep 6
   echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"claude-code","version":"1"}}}'
   echo '{"jsonrpc":"2.0","method":"notifications/initialized"}'
   echo '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"list_accounts","arguments":{}}}'
   sleep 3
   echo '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"add_transaction","arguments":{"accountId":"Account/p1","date":"2026-12-25","amount":-319,"payee":"Amazon","product":"Philips OneBlade"}}}'
   sleep 1) | FINANZAS_DB="$DB/finanzas.db" "$BIN/finanzas-mcp" >/dev/null &
fi
for _ in $(seq 1 $(( ${QA_TIMEOUT:-120} * 5 ))); do grep -q "^QA DONE" "$DB/app.log" && break; sleep 0.2; done
if [[ -n "${2:-}" ]]; then screencapture -x -o -l"$(swift "$QA/winshot.swift" "$PID")" "$2" || true; fi
grep "^QA " "$DB/app.log" | sed 's/^QA //' || true
grep -iE "panic|error|bandeja" "$DB/app.log" | grep -v "^QA " || true
grep -q "^QA DONE" "$DB/app.log" || { echo "TIMEOUT: the script never finished"; exit 1; }
! grep -q "^QA FAIL" "$DB/app.log"
