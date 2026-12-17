# Estado fr (francés)
Todo hecho y validado (fase 1):
- ui/src/i18n/locales/fr.json: 4619 claves de en.json (4608 + credits.* y family.files.consent_* nuevas). Regenerar con tools/translate/fr/assemble_ui.py --write; si en.json cambia, delta_ui.py lista lo nuevo/cambiado, se traduce en ui_delta_out.txt (clave|texto) y se vuelve a ejecutar assemble. Plurales fr: _one/_other (como pide el encargo).
- ui/src/i18n/populations/fr.json (278), places/fr.json (3453 claves de es.json; sin la AADR no se pueden detectar lugares que cambien en francés y no en castellano; tablas y script en tools/translate/fr/places_fr.py y places/).
- crates: conditions/fr.tsv (7771), fda/fr.tsv (328), polygenic traits (50), gwas (43), archaic effects (7), defences (8), history texts (12), haplo origins/fr.tsv (83).
- README.fr.md (rutas ui\node_modules\.bin\tauri.cmd bien escritas).
Falta: nada de la fase 1. Fase 2 (clinpgx, cpic, dpwg, medlineplus) no tocada.
Dudas: nombres propios de bases en inglés; "Un doute" como nivel «Some doubt»; «Origines» = Ancestry; lugares poco habituales quedan como los escribe la AADR.
