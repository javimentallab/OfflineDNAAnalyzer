import json, os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, '..', '..', '..'))
es = json.load(open(os.path.join(root, 'ui/src/i18n/populations/es.json'), encoding='utf8'))
tr = {}
for line in open(os.path.join(here, 'pop_da.tsv'), encoding='utf8'):
    line = line.rstrip('\n')
    if line:
        k, v = line.split('\t')
        tr[k] = v
miss = [k for k in es if k not in tr]
extra = [k for k in tr if k not in es]
print('missing', miss, 'extra', extra)
out = {k: tr[k] for k in es}
raw = open(os.path.join(root, 'ui/src/i18n/populations/es.json'), 'rb').read()
crlf = b'\r\n' in raw
text = json.dumps(out, ensure_ascii=False, indent=2)
if crlf:
    text = text.replace('\n', '\r\n')
if raw.endswith(b'\n'):
    text += '\r\n' if crlf else '\n'
open(os.path.join(root, 'ui/src/i18n/populations/da.json'), 'w', encoding='utf8', newline='').write(text)
print(len(out), 'crlf', crlf)
