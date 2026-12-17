# Estado: lugares de la AADR en ruso (ui/src/i18n/places/ru.json)
Carpeta de trabajo: tools/translate/ru/places/
- [hecho] translit.py: transcripción latín->cirílico por idioma del lugar (hu, pl, cs, hr, ro, de, fr, es, pt, it, tr, et, nd, ar, zh(pinyin/Palladius), ru, uk, kk, gen).
- [en curso] translate_ru.py + tablas (kinds.tsv, names.tsv, parts.tsv, whole.tsv, county.tsv): palabras genéricas a mano, nombres propios por transcripción.
- [falta] generar ui/src/i18n/places/ru.json y validar (claves = es.json, mismo orden, sin vacíos).
- [hecho 17-dic] translate_ru.py + data_ru.py + names.tsv + parts.tsv funcionan (auto_ru.json con las 3453 claves). Falta revisar a mano nombres frecuentes (python -X utf8 rv.local.py MIN MAX) y copiar a ui/src/i18n/places/ru.json.
- [HECHO 17-dic] ui/src/i18n/places/ru.json escrito y validado: 3453 claves, mismo orden que es.json, sin vacíos, mismos cortes por comas dentro del paréntesis. Se regenera con `python -I -X utf8 tools/translate/ru/places/translate_ru.py` + volcado (auto_ru.json).
- Calidad: genéricas, regiones, países y ~700 nombres a mano (names.tsv, parts.tsv); el resto (nombres de yacimientos y pueblos) por transcripción automática según el idioma del lugar (translit.py), sin revisión por nativo.
