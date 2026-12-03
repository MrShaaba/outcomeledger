#!/bin/sh
set -eu
cd "$(dirname "$0")"
./build.sh
exec python3 server.py
