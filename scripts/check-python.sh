#!/bin/sh
set -eu
python3 -m compileall -q upstream/wildos-winmode/winmode
python3 -m py_compile upstream/wildos-winmode/guest/check-api.py
echo "Python syntax checks passed. This does not validate TomOS integration."
