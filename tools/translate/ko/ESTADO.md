# Estado de la traducción al coreano (ko), fase 1

Hecho y validado (claves/columnas/marcadores):
- ui/src/i18n/locales/ko.json: completo (4.168 textos únicos + credits.* y family.files.consent_*), solo forma plural `_other`, CRLF. Se regenera con `python -I -X utf8 tools/translate/ko/build_ui.py` (fuente: ui_out_*.txt indexadas sobre ui_needs.json, más ui_keys.tsv para claves nuevas). Si en.json añade claves nuevas, caen en inglés hasta añadirlas a ui_keys.tsv.
- ui/src/i18n/populations/ko.json: 278 claves.
- crates/dna-health/data/fda/ko.tsv (328), dna-polygenic traits (50), dna-traits gwas (45), dna-archaic effects (8), dna-health defences (8 filas, 10 columnas), dna-history texts (12), dna-haplo origins (83 filas, mt y y).
- README.ko.md (rutas de tauri.cmd escritas bien).

Falta:
- ui/src/i18n/places/ko.json (3.455 claves de la AADR).
- crates/dna-health/data/conditions/ko.tsv (7.771 nombres de enfermedad).

Dudas: "Corded Ware" = 끈무늬토기 문화; "Bell Beaker" = 종 모양 토기 문화; nombres de bases y software sin traducir.
