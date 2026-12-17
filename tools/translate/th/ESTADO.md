# Estado de la traducción al tailandés (th), fase 1

Última actualización: 2026-12-16.

## Hecho (validado con scripts de esta carpeta)
- `README.th.md`: completo. Corregidos los dos bloques de PowerShell de `tauri.cmd` (el README.md original los lleva
  rotos: `ui\node_modules\.bin\tauri.cmd` aparece con un salto de línea y un tabulador dentro).
- `ui/src/i18n/populations/th.json`: 278 de 278 claves.
- `crates/dna-health/data/fda/th.tsv`: 328 de 328.
- `crates/dna-polygenic/data/traits/th.tsv`: 50 de 50 (columna 3 y 4 conservadas, incluido `official` + código).
- `crates/dna-traits/data/gwas/th.tsv`: 43 de 43 (cabecera traducida).
- `crates/dna-archaic/data/effects/th.tsv`: 7 de 7 (desde `en.tsv`).
- `crates/dna-health/data/defences/th.tsv`: 8 de 8 (desde `en.tsv`, 10 columnas).
- `crates/dna-history/data/texts/th.tsv`: 12 de 12 (desde `en.tsv`).
- `crates/dna-haplo/data/origins/th.tsv`: 29 mt + 54 y = 83 filas (5 columnas).

## Hecho a medias
- `ui/src/i18n/locales/th.json`: **completo** (2026-12-17): 4549 claves = las de `en.json` sin los `_one` plurales (solo `_other`); mismo orden, CRLF, sin BOM, `{{…}}` y etiquetas validados con `build_ui.py`. Quedan 92 valores idénticos al inglés, todos nombres propios, códigos o siglas (CADD, AUC, OR, XX/XY, nombres de bases, etc.). Se genera con `python -I -X utf8 tools/translate/th/build_ui.py` desde los trozos `u_*.txt` (1-5581). `build_ui.py` solo quita un `_one` si tiene hermano `_other` (hay claves no plurales acabadas en `_one`).

## Sin hacer
- `ui/src/i18n/places/th.json` (3455 claves, 384 KB): sin empezar.
- `crates/dna-health/data/conditions/th.tsv` (7771 filas, 590 KB): sin empezar.
- Fase 2 (`clinpgx`, `cpic`, `dpwg`, `medlineplus`): no tocada, como se pidió.

## Scripts
- `build_ui.py`: monta y valida `th.json` de la interfaz.
- `check_tsv.py`: valida las tablas pequeñas, los orígenes de haplogrupos y las poblaciones contra las de referencia.
- `pad_tsv.py`: repone columnas vacías finales (el editor se come los tabuladores del final de línea).
- `populations.json`: copia de trabajo de las poblaciones.

## Dudas de traducción para el autor
- Nombres de fármacos en `fda/th.tsv`: transliterados al tailandés (como en los prospectos tailandeses). Si se prefiere
  dejar el nombre genérico en alfabeto latino, es un cambio mecánico.
- Poblaciones: gentilicios tailandeses habituales («ชาว…»); los pueblos poco conocidos (p. ej. Bhunjia, Dusadh, Kamboj)
  van transliterados sin fuente oficial; revisar con un hablante si se quiere pulir.
- `traits/th.tsv`: se conservó `official` + código en las filas que lo llevan en `es.tsv`, pero los nombres tailandeses son
  traducción propia, no los de una fuente oficial; el autor decide si esas filas deben pasar a `automatic`.
- `README.th.md` mantiene la frase «La interfaz está en inglés y en castellano» (fiel al original); actualizarla cuando
  `th` esté activo. Los enlaces entre idiomas del README solo cubren en/es/th; el resto los añade la sesión principal.
- Términos elegidos: ดีเอ็นเอ (DNA), ยีน, แอลลีล, จีโนไทป์, แฮพโพลกรุ๊ป, การอนุมานจีโนไทป์ (imputation),
  ความเสี่ยงจากหลายยีน (polygenic risk), «Reliable / Some doubt / Unreliable» = น่าเชื่อถือ / มีข้อสงสัย / ไม่น่าเชื่อถือ.

- build_ui.py corregido: solo se quitan `_one` que tienen hermano `_other` (hay claves no plurales acabadas en `_one`: archaic.copies_one, effect_one, history.copies_one/zyg_one, family.car.only_one, repeats.allele_one, defences.copies_one; hay que traducirlas y conservarlas).
