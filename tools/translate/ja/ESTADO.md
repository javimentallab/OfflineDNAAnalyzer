# Estado de la traducción al japonés (ja)

Validado tras el reinicio de las 17:02: todos los ficheros listados abajo existen completos (claves iguales al original, mismas columnas, LF/CRLF correcto, sin BOM).

## Hecho
- `ui/src/i18n/locales/ja.json`: 4549 claves (4619 de en.json menos 70 `_one`, el japonés solo usa `_other`). Incluye `credits.*` y `family.files.consent_*`. CRLF. Marcadores `{{…}}` y etiquetas verificados. Se genera con `tools/translate/ja/merge_ui.py` (traducciones en `ui_out_*.txt` y `newkeys.json`, emparejadas por RUTA de clave, no por posición; `ui_paths.json` es el orden original).
- `ui/src/i18n/populations/ja.json`: 278 entradas.
- `crates/dna-health/data/fda/ja.tsv`: 328.
- `crates/dna-polygenic/data/traits/ja.tsv`: 50.
- `crates/dna-traits/data/gwas/ja.tsv`: 43 (+2 líneas de cabecera).
- `crates/dna-archaic/data/effects/ja.tsv`: 7.
- `crates/dna-health/data/defences/ja.tsv`: 8.
- `crates/dna-history/data/texts/ja.tsv`: 12.
- `crates/dna-haplo/data/origins/ja.tsv`: 83 (29 mt + 54 y).
- `README.ja.md`.

## Falta
- `ui/src/i18n/places/ja.json` (3455 entradas, nombres de lugares de la AADR).
- `crates/dna-health/data/conditions/ja.tsv` (7771 nombres de enfermedad).
Son los dos ficheros grandes; no se han empezado.

## Dudas
- Términos fijados: Reliable/Some doubt/Unreliable/Unrated = 信頼できる/やや疑わしい/信頼できない/未評価; deduced = 推定; Measured accuracy = 実測精度; dominant/recessive = 顕性(優性)/潜性(劣性).
- La fecha de la cabecera de gwas/ja.tsv (2026-12-16) es la de hoy; el español dice 17-nov.
- Nombres de pueblos y enfermedades en katakana/kanji a criterio propio, sin revisión de hablante nativo.
