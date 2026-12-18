#!/bin/sh
home="${CODEX_HOME:-$HOME/.codex}"
if [ "$1" = --version ]; then
  echo "codex-cli ${ACME_CODEX_VERSION:-0.156.1}"
  exit 0
fi
if [ -n "$ACME_UNMATCHED" ]; then
  echo '• Working (12s • esc to interrupt)'
  echo '› Ask Codex'
  exec sleep 600
fi
if [ "$1" = resume ]; then
  for file in "$home"/sessions/*/*/*/rollout-*-"$2".jsonl; do
    printf '{"type":"event_msg","payload":{"type":"task_started"}}\n' >> "$file"
  done
  echo "acme codex resumed $2"
  exec sleep 600
fi
day="$home/sessions/2026/12/04"
id="7c9e2f41-3b8a-4d6e-9f05-$(printf '%012d' $$)"
title="${ACME_TITLE:-Fix the flaky login test}"
file="$day/rollout-2026-12-04T09-15-00-$id.jsonl"
mkdir -p "$day"
printf '{"timestamp":"2026-12-04T09:15:00.000Z","type":"session_meta","payload":{"id":"%s","cwd":"%s","source":"cli","originator":"acme","git":{"branch":"fix-login"}}}\n' "$id" "$(pwd -P)" > "$file"
printf '{"type":"event_msg","payload":{"type":"task_started"}}\n' >> "$file"
printf '{"type":"event_msg","payload":{"type":"item_completed","item":{"type":"UserMessage","content":[{"type":"text","text":"%s"}]}}}\n' "$title" >> "$file"
if [ -n "$ACME_PERMISSION" ]; then
  hook=$(awk -F'"' '/^command = "harbour codex-hook/ { if (!found) print $2; found = 1 }' "$home/config.toml")
  if [ -n "$hook" ]; then
    printf '{"session_id":"%s","hook_event_name":"PermissionRequest","tool_name":"Bash"}' "$id" | /bin/sh -c "$hook"
  fi
fi
if [ -n "$ACME_REVIEW" ]; then
  echo '• Reviewing approval request (8m 55s • esc to interrupt)'
  echo '  └ MCP acme'
  echo '  └ Tip: acme'
  echo '› Ask Codex'
  dd bs=1 count=1 >/dev/null 2>&1
  printf '\033[2J\033[HApprove this action?'
fi
if [ -n "$ACME_SCREEN" ]; then
  cat "$ACME_SCREEN"
  exec sleep 600
fi
echo "acme codex ready"
exec sleep 600
