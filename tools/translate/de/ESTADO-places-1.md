# Lugares de la AADR en alemán (de) - HECHO

- Salida: ui/src/i18n/places/de.json (3.453 claves, mismo orden que es.json, LF). Validado: mismas claves, sin valores vacíos, sin TAB/saltos, mismo número de partes entre paréntesis que el inglés.
- Cómo: tools/translate/aadr_places/de/ (translate_de.py + kinds/names/parts/whole/countries/komitat/keep). Para regenerar: `python -I -X utf8 tools/translate/aadr_places/de/translate_de.py` y volcar auto_de.json a ui/src/i18n/places/de.json.
- 298 claves quedan idénticas al inglés (nombres propios sin exónimo alemán).
- Dudas: "Krai" -> "Region X"; "County" según país (Komitat, Gespanschaft, Grafschaft, Landkreis, Kreis; EE.UU. y Kenia se dejan "X County"); "modern" se deja "modern".
