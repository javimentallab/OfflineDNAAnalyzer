p = r'<repo>\README.ko.md'
t = open(p, encoding='utf-8', newline='').read()
bad = 'ui\node_modules\\.bin\tauri.cmd'
good = 'ui\\node_modules\\.bin\\tauri.cmd'
print(t.count(bad))
t = t.replace(bad, good)
open(p, 'w', encoding='utf-8', newline='').write(t)
print(ascii(t[t.index('npm --prefix ui ci') - 20:t.index('## 라이선스')]))
