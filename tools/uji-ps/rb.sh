#!/bin/bash
# rebuild + syntax check
cd /home/claude/gcex-desktop && python3 web-src-ps/bangun_ps.py | tail -1 && cp app-ps/index.html /mnt/user-data/outputs/Pit_Studio.html && python3 -c "
h=open('/home/claude/gcex-desktop/app-ps/index.html').read();open('/tmp/tut/app_chk.js','w').write(h[h.rfind('<script>')+8:h.rfind('</script>')])" && node --check /tmp/tut/app_chk.js && echo SYNTAX_OK
