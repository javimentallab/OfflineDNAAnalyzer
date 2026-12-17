# Estado de la traducción al portugués (pt, portugués de Brasil) - fase 1 COMPLETA

Hecho y validado (claves/columnas iguales a es o en actuales; marcadores {{}} intactos; UTF-8 sin BOM):
- ui/src/i18n/locales/pt.json: 4619 claves, CRLF (assemble_ui.py + ui/t_*.txt + ui/keys_new.txt; si en.json gana claves, añadirlas a keys_new.txt y relanzar `python -I -X utf8 assemble_ui.py` desde esta carpeta)
- ui/src/i18n/populations/pt.json: 278
- ui/src/i18n/places/pt.json: 3453 (build_places.py + seg_pt.txt: reglas de sufijo + 725 segmentos manuales)
- crates/dna-health/data/conditions/pt.tsv: 7771
- crates/dna-health/data/fda/pt.tsv: 328
- crates/dna-polygenic/data/traits/pt.tsv: 50
- crates/dna-traits/data/gwas/pt.tsv: 43 + 2 comentarios
- crates/dna-archaic/data/effects/pt.tsv: 7
- crates/dna-health/data/defences/pt.tsv: 8
- crates/dna-history/data/texts/pt.tsv: 12
- crates/dna-haplo/data/origins/pt.tsv: 83 (mt 29 + y 54)
- README.pt.md

No hecho: fase 2 (clinpgx, cpic, dpwg, medlineplus), por encargo.

Dudas para el autor:
- "Village" -> "vila de"; "Oblast" y "Krai" se dejan como oblast/krai; "Shell Midden" -> "Sambaqui".
- Traits (3.ª columna): se conservan "automatic"/"official" y los ids, aunque los nombres "official" son mi traducción.
- Nombres de enfermedad: los que venían en MAYÚSCULAS (OMIM) se pasan a minúsculas con inicial mayúscula.
- Nombres de variantes de hemoglobina/HPRT/Pi: se dejan los topónimos sin traducir.
