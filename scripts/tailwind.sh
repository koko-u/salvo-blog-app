#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -lt 1 ]; then
  echo "arguments is either 'watch' or 'build'"
  exit
fi

if [ "$1" == "watch" ]; then
  exec pnpm run watch
  exit
fi

if [ "$1" == "build" ]; then
  exec pnpm run build
  exit
fi

echo "arguments is either 'watch' or 'build'"
