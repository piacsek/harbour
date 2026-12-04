#!/bin/sh
set -- $(stty size)
rule() {
  i=2
  while [ "$i" -lt "$1" ]; do
    printf '─'
    i=$((i + 1))
  done
}
printf '\n\n╭'
rule "$2"
printf '╮\n│ > acme prompt\n╰'
rule "$2"
printf '╯\n  ? for acme shortcuts'
printf '\033[1;1Hacme answer: the retry waits on its clock'
exec sleep 600
