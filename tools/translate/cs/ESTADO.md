# Estado cs (checo)
Hecho y validado (UTF-8 sin BOM; mismas claves/columnas que es):
- ui/src/i18n/locales/cs.json: 4748 cadenas, CRLF, plurales one/few/many/other, incluye credits.* y family.files.consent_*. Se regenera con build_ui.py (validate_ui.py).
- ui/src/i18n/populations/cs.json: 278.
- ui/src/i18n/places/cs.json: 3453, por reglas (mk_places.py): palabras genéricas y exónimos al checo, nombres propios tal cual (sin traducción a mano).
- crates: traits 50, gwas 43, effects 7, defences 8, history texts 12, fda 328, haplo origins 83 (mt 29 + y 54).
- README.cs.md (rutas tauri.cmd correctas).
Falta: crates/dna-health/data/conditions/cs.tsv (7771 nombres de enfermedad; la IU muestra el inglés mientras no exista).
Dudas: Znaky (Traits), Původ (Ancestry), Mysl a chování; plural "many" (decimales) aproximado; "kraj" para County; places sin revisión humana.
