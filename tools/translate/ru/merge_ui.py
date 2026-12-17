"""Une ui_out_*.txt (idx|ruso) + ui_new.json (claves nuevas) en ui/src/i18n/locales/ru.json.
Uso: python -I -X utf8 merge_ui.py [--partial]
--partial: lo no traducido queda en ingles y el resultado va a ru.partial.json (no a la app)."""
import json, re, glob, sys, os

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, '..', '..', '..'))
units = json.load(open(os.path.join(here, 'units.json'), encoding='utf-8'))
en = json.load(open(os.path.join(root, 'ui/src/i18n/locales/en.json'), encoding='utf-8'))
extra = {}
p_new = os.path.join(here, 'ui_new.json')
if os.path.exists(p_new):
    extra = json.load(open(p_new, encoding='utf-8'))
tr = {}
for f in sorted(glob.glob(os.path.join(here, 'ui_out_*.txt'))):
    for line in open(f, encoding='utf-8'):
        line = line.rstrip('\n')
        if not line:
            continue
        i, rest = line.split('|', 1)
        tr[int(i)] = rest
partial = '--partial' in sys.argv


def un(s):
    return json.loads('"' + s.replace('\\', '\\\\').replace('\\\\n', '\\n').replace('"', '\\"') + '"') if False else json.loads('"' + s + '"')


def ph(s):
    return sorted(re.findall(r'\{\{[^}]+\}\}|</?\d+/?>', s))


flat = {}
missing = []
errs = []
for n, (k, t, p) in enumerate(units):
    if n not in tr:
        missing.append(n)
        if t == 'P':
            flat[k + '_one'] = p[0]
            flat[k + '_few'] = p[1]
            flat[k + '_many'] = p[1]
            flat[k + '_other'] = p[1]
        else:
            flat[k] = p[0]
        continue
    if t == 'S':
        raw = tr[n]
        try:
            v = un(raw)
        except Exception:
            # el texto trae comillas sin escapar: se escapan aqui
            v = raw.replace('\\n', '\n')
        flat[k] = v
        if ph(v) != ph(p[0]):
            errs.append((n, k, 'marcadores', ph(p[0]), ph(v)))
        if not v.strip():
            errs.append((n, k, 'vacio'))
    else:
        parts = tr[n].split('|')
        if len(parts) != 4:
            errs.append((n, k, 'plural: %d formas' % len(parts)))
            continue
        for suf, x in zip(['one', 'few', 'many', 'other'], parts):
            try:
                v = un(x)
            except Exception:
                v = x.replace('\\n', '\n')
            flat[k + '_' + suf] = v
            if not v.strip():
                errs.append((n, k, 'vacio'))
            for pl in ph(p[0]):
                if pl not in v and pl not in ph(v):
                    errs.append((n, k, 'plural sin ' + pl))
            if set(ph(v)) != set(ph(p[0])) | set(ph(p[1])):
                errs.append((n, k, 'plural marcadores', suf, ph(v)))

PB = {k for k, t, p in units if t == 'P'}
NEW = []


def build(o, pth):
    out = {}
    for k, v in o.items():
        if isinstance(v, dict):
            out[k] = build(v, pth + [k])
        else:
            key = '.'.join(pth + [k])
            if key.endswith('_one') and key[:-4] in PB:
                for suf in ['one', 'few', 'many', 'other']:
                    out[k[:-4] + '_' + suf] = flat[key[:-4] + '_' + suf]
            elif key.endswith('_other') and key[:-6] in PB:
                continue
            elif key in flat:
                out[k] = flat[key]
            elif key in extra:
                out[k] = extra[key]
                if ph(extra[key]) != ph(v):
                    errs.append((key, 'marcadores nuevos'))
            else:
                NEW.append(key)
                out[k] = v
    return out


res = build(en, [])
print('traducidas', len(tr), 'de', len(units), '| faltan', len(missing), '| errores', len(errs))
print('claves de en.json sin traducir (nuevas):', len(NEW), NEW[:30])
for e in errs[:60]:
    print(e)
if (missing or NEW) and not partial:
    print('faltan; usa --partial')
    sys.exit(1)

NL = chr(10)
CR = chr(13)
txt = json.dumps(res, ensure_ascii=False, indent=2).replace(NL, CR + NL) + CR + NL
outp = os.path.join(here, 'ru.partial.json') if partial else os.path.join(root, 'ui/src/i18n/locales/ru.json')
open(outp, 'w', encoding='utf-8', newline='').write(txt)
print('escrito', outp)
