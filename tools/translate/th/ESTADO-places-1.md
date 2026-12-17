# Lugares de la AADR en tailandés (th) - hecho
`ui/src/i18n/places/th.json`: 3453 claves (las de es.json, mismo orden), LF, validado (sin vacíos, sin TAB/salto, mismos paréntesis y comas).
Se regenera con `python -I -X utf8 tools/translate/th/places/translate_th.py` (genera auto_th.json; luego volcar a th.json) a partir de
kinds.tsv, countries.tsv, names.tsv, names2.tsv, parts.tsv. Genéricos en tailandés delante del nombre; los yacimientos y pueblos poco conocidos
quedan en alfabeto latino.
