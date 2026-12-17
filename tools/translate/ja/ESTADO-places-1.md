# Lugares AADR (ja)
- tools/translate/ja/places/: translate_ja.py + tablas (countries, kinds, names, parts, komitat, keep). Ejecutar `python -I -X utf8 translate_ja.py` genera auto_ja.json; luego copiar a ui/src/i18n/places/ja.json (final.py).
- names.tsv: ~1400 nombres (A-Z de c1.txt hechos; falta solo revisar). Nombres de yacimientos oscuros se dejan en letras latinas a propósito.
- HECHO: ui/src/i18n/places/ja.json escrito (3453 claves, mismo orden, LF, validado). Pendiente opcional: mas nombres en katakana (left_ja.local.tsv).
