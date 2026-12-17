# Estado nl (neerlandés)

Hecho y validado:
- ui/src/i18n/locales/nl.json (4619 claves, mismas que en.json, CRLF; se regenera con build_ui.py --write; traducciones por texto inglés en ui_out_*.txt + extra.tsv para claves nuevas)
- ui/src/i18n/populations/nl.json (278)
- ui/src/i18n/places/nl.json (3453 claves; generado con places_nl.py y tablas en pl_tables/; las 209 sin cambio van idénticas)

Hecho: conditions/nl.tsv (7771 filas, claves y 2 columnas iguales que es.tsv; build_cond.py OK)
Hechas y validadas (claves/columnas iguales): fda (328), traits (50), gwas (43), effects (7), defences (8), texts (8 + cabecera), origins (83), README.nl.md (rutas tauri.cmd bien escritas).
Pendiente: nada de mi parte. Tandas 08-12 escritas en tr_NN.txt y fusionadas con merge_tr.py a cond_out_NN.txt.
