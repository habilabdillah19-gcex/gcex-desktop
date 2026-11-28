#!/bin/bash
# rect test: $1=INITJS $2=RPAT $3=tag ; plots full + optional
cd /tmp/tut && INITJS="${1:-0}" RPAT=${2:-spiral} PSS=3 timeout 500 python3 trect.py 2>&1 | grep "^pss\|^WARN" | cut -c1-${4:-200}; python3 -c "
import json;d=json.load(open('/tmp/tut/rect_3.json'));json.dump({'S':d},open('/tmp/tut/rectS.json','w'))"; python3 plotj.py rectS.json rect_${3:-x}.png
