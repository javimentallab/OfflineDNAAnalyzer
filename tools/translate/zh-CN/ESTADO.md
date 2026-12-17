# Estado zh-CN (chino simplificado)

Hecho y validado (claves iguales, marcadores {{…}} iguales, sin vacíos):
- ui/src/i18n/locales/zh-CN.json (4549 claves, CRLF; plurales solo `_other`; incluye credits.* y family.files.consent_*). Regenerable con tools/translate/zh-CN/merge_ui.py
- ui/src/i18n/populations/zh-CN.json (278)
- crates/dna-health/data/fda/zh-CN.tsv (328), dna-polygenic traits (49), dna-traits gwas (43), dna-archaic effects (7), dna-health defences (8), dna-history texts (12)
- crates/dna-haplo/data/origins/zh-CN.tsv (83 filas, 5 columnas)
- README.zh-CN.md

Falta:
- ui/src/i18n/places/zh-CN.json (AADR): no hecho. Plan: tablas zh en tools/translate/zh-CN/places (países por CLDR zh-CN, tipos, nombres, partes) y script adaptado de aadr_places/translate.py; los nombres propios menores quedarían en latino.
- crates/dna-health/data/conditions/zh-CN.tsv (7771 filas): no hecho.

Dudas:
- places.ts usa `lang.split("-")[0]`: cargaría places/zh.json, no zh-CN.json; la sesión principal debe conectarlo.
- Nombres étnicos raros transliterados a mano (p. ej. «Riang 人», «Relli 人», «Khonda Dora 人» se dejaron en latino).
- Algunos nombres de fármacos nuevos sin nombre chino oficial (Deuruxolitinib, Aficamten, Mavacamten, Seladelpar) llevan el original entre paréntesis.
