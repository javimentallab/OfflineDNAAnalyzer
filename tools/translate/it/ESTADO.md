# Estado de la traducción al italiano (it)

Todo el encargo de la fase 1 está hecho y validado (17-dic).

## Hecho
1. `ui/src/i18n/locales/it.json`: 4619 claves (incluidas credits.* y family.files.consent_*), CRLF, marcadores y etiquetas iguales.
   Regenerar: `build_ui.py` (lee `ui_out/out_*.txt` por posición y `ui_extra.tsv` por clave); validar: `validate_ui.py`.
2. `ui/src/i18n/populations/it.json`: 278 entradas.
3. `ui/src/i18n/places/it.json`: 3453 entradas (`aadr_places/translate_it.py`, tablas en esa carpeta).
4. `crates/dna-health/data/conditions/it.tsv`: 7771 filas (a mano + reglas de `cond_rules.py`; `merge_conditions.py`).
5. Tablas pequeñas: fda (328), traits (50), gwas (45), effects (7), defences (8), texts (12), origins (83, mt+y).
6. `README.it.md`.

## Dudas para el autor
- Las reglas de artículos en lugares («nord della Norvegia», «regione dell'Occitania») son automáticas: conviene un repaso.
- Nombres de enfermedad con patrón «X-related disorders» → «Disturbi correlati a X, autosomici dominanti…» (por regla, sin «ad» ante vocal).
- «Tratti» = Traits, «Origini» = Ancestry, «Database» = bases de datos, tuteo.
- Citas de fuentes (base_about.*) traducidas al italiano como en es.json.
