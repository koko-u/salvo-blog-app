#!/usr/bin/env bash
set -euo pipefail

MIGRATIONS_DIR="store/migrations"

if [ "$#" -lt 1 ]; then
  exec sqlx migrate --help
fi

sub="$1"
shift

exec sqlx migrate "$sub" --source "$MIGRATIONS_DIR" "$@"
