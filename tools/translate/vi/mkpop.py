import json, os
base = r'<repo>'
es = json.load(open(base + r'\ui\src\i18n\populations\es.json', encoding='utf8'))
tr = {}
for l in open(base + r'\tools\translate\vi\pop.txt', encoding='utf8'):
    l = l.rstrip('\n')
    if l:
        k, v = l.split('=', 1)
        tr[k] = v
miss = [k for k in es if k not in tr]
extra = [k for k in tr if k not in es]
print('missing', miss, 'extra', extra)
out = {k: tr[k] for k in es}
# es.json style: check line endings
raw = open(base + r'\ui\src\i18n\populations\es.json', 'rb').read()
crlf = b'\r\n' in raw
s = json.dumps(out, ensure_ascii=False, indent=2)
if crlf: s = s.replace('\n', '\r\n')
if raw.endswith(b'\n'): s += '\r\n' if crlf else '\n'
open(base + r'\ui\src\i18n\populations\vi.json', 'wb').write(s.encode('utf8'))
print(len(out), 'crlf', crlf)
