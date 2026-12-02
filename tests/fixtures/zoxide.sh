#!/bin/sh
[ "$*" = "query --list" ] || exit 2
printf '%s' "$ACME_ZOXIDE"
