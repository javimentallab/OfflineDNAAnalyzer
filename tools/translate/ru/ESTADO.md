# Estado de la traducción al ruso (ru)

Validado tras el reinicio de las 17:02: todos los ficheros listados existen, completos y se leen bien.

## Hecho
- Interfaz: `ui/src/i18n/locales/ru.json` — 4619 claves de en.json (todas, incl. credits.* y family.files.consent_*), plurales con _one/_few/_many/_other, CRLF. Fuente: `ui_out_*.txt` + `ui_new.json`; se regenera con `python -I -X utf8 tools/translate/ru/merge_ui.py` (avisa de claves nuevas de en.json sin traducir; las nuevas se añaden a `ui_new.json`). Marcadores {{}} y <n> comprobados.
- Poblaciones: `ui/src/i18n/populations/ru.json` (278, LF; `mk_pop.py`).
- FDA: `crates/dna-health/data/fda/ru.tsv` (328 filas).
- Rasgos polygenic: `crates/dna-polygenic/data/traits/ru.tsv` (50).
- GWAS: `crates/dna-traits/data/gwas/ru.tsv` (45 con cabecera).
- Efectos arcaicos: `crates/dna-archaic/data/effects/ru.tsv` (8).
- Defensas: `crates/dna-health/data/defences/ru.tsv` (9).
- Textos de historia: `crates/dna-history/data/texts/ru.tsv` (13).
- Orígenes de haplogrupos: `crates/dna-haplo/data/origins/ru.tsv` (83: 29 mt + 54 y).
- README: `README.ru.md`.

## Falta (lugares de la AADR ya hecho, ver ESTADO-places.md)
- Lugares de la AADR: `ui/src/i18n/places/ru.json` (3455 líneas; ver `tools/translate/aadr_places/`).
- Nombres de enfermedad: `crates/dna-health/data/conditions/ru.tsv` (7771 filas; método de `tools/translate/es/` y `merge.py`).

## Dudas
- Etiquetas de nivel traducidas: Надёжно / Есть сомнения / Ненадёжно (en ClinVar «Сомнительно» aparece en algunos textos de polígenos para «Doubtful»).
- Orfanet/HPO: «base_name.*» de otros idiomas solo enumerados hasta los que tiene en.json; no hay ru.
- Los textos de la guía y la FDA son traducción propia, sin revisión por nativo.
