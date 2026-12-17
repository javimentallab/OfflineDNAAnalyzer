# Estado: lugares de la AADR en indonesio (id)
Hecho: ui/src/i18n/places/id.json (3453 claves = las de es.json, mismo orden, LF). Validado: claves, orden, sin vacíos/TAB/saltos, mismos paréntesis y comas.
Trabajo en tools/translate/id/places/: translate_id.py (adaptado del de), kinds/names/parts/whole/countries/keep/komitat. Regenerar: python -I -X utf8 translate_id.py (escribe auto_id.json) y volcar a places/id.json.
Decisiones: palabra genérica delante (Kabupaten, Provinsi, Gua, Pulau, Sungai...), puntos cardinales detrás («Yorkshire Utara»), Komitat para Hungría, Kabupaten para el resto de County.
