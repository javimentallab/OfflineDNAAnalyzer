# Estado de la traducción al danés (da) — FASE 1 TERMINADA (17-dic)

Todo creado y validado (claves y columnas iguales a es/en, UTF-8 sin BOM, sin valores vacíos):
- ui/src/i18n/locales/da.json: 4619 claves (con credits.* y family.files.consent_*), CRLF. Regenerar: `python -X utf8 tools/translate/da/build_ui.py`.
- ui/src/i18n/populations/da.json: 278.
- ui/src/i18n/places/da.json: 3453 (translate_places.py + aadr/*.tsv). 175 partes con inglés, casi todo nombres propios (aadr/left.local.tsv).
- crates/dna-health/data/conditions/da.tsv: 7771 (cin/cout/cauto, auto_cond.py, build_cond.py).
- fda 328, traits 50, gwas 43 (+2 comentarios), effects 7, defences 8, texts 12, haplo origins 83 (mt+y).
- README.da.md.

Dudas: County = «-amt»; «Some doubt» = «Nogen tvivl»; consanguinity = «Blodsslægtskab»; ancestry = «Herkomst»; lugares de la AADR traducidos por reglas (revisar nombres propios sueltos); nombres de enfermedad traducidos a mano, formato de variantes de hemoglobina/G6PD en «Hæmoglobin X» / «G6PD X».
Notas: el servidor tenía las columnas finales vacías de defences; se restauraron. Las plurales de da son _one/_other como en inglés.
