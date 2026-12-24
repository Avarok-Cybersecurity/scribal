#!/usr/bin/env bash
# Run html2text 2025.4.15's own test suite (GPL-3.0-or-later) against scribal.
#
# The suite is downloaded at a pinned tag and checksum into a scratch directory, run there
# through a throwaway `html2text` shim that re-exports scribal, and deleted. It is never
# committed to this repository, and nobody working on scribal reads it.
#
# Usage: compat/run-upstream-suite.sh [PYTEST ARGS]   (uses `python` on PATH)
#        PYTHON=/path/to/python compat/run-upstream-suite.sh
# The interpreter must have scribal and pytest installed, and not the original html2text.
set -euo pipefail

PY="${PYTHON:-python}"
TAG="2025.4.15"
URL="https://codeload.github.com/Alir3z4/html2text/tar.gz/refs/tags/${TAG}"
SHA256="6c76f207d25fd2fe2d9d7f18f2d3d3a35b19bcc931595221a9c3e4491d5c2802"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

curl -fsSL --retry 3 "$URL" -o "$work/src.tar.gz"
actual="$("$PY" -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$work/src.tar.gz")"
if [ "$actual" != "$SHA256" ]; then
  echo "checksum mismatch for $URL: got $actual" >&2
  exit 1
fi
tar -xzf "$work/src.tar.gz" -C "$work" "html2text-${TAG}/test"

shim="$work/shim/html2text"
mkdir -p "$shim"
cat > "$shim/__init__.py" <<'PY'
import sys

import scribal
from scribal import *  # noqa: F401,F403
from scribal import HTML2Text, html2text, config, utils, elements, _typing, _version  # noqa: F401
from scribal import __version__, __version_tuple__  # noqa: F401

for _name in ("config", "utils", "elements", "cli", "_typing", "_version"):
    __import__("scribal." + _name)
    sys.modules["html2text." + _name] = sys.modules["scribal." + _name]
PY
cat > "$shim/__main__.py" <<'PY'
from scribal.cli import main

main()
PY

export PYTHONPATH="$work/shim${PYTHONPATH:+:$PYTHONPATH}"
resolved="$("$PY" -c 'import html2text, scribal; print(html2text.HTML2Text is scribal.HTML2Text)')"
if [ "$resolved" != "True" ]; then
  echo "html2text does not resolve to the scribal shim" >&2
  exit 1
fi

cd "$work/html2text-${TAG}"
"$PY" -m pytest -q -p no:cacheprovider test "$@"
