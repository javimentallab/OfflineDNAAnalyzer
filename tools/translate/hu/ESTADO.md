# Estado hu (húngaro)
- [x] ui/src/i18n/locales/hu.json (4619 claves, regenerado por claves con tools/translate/hu/build_ui.py desde out_ui_*.txt + extra_ui.json)
- [x] populations/hu.json (278)
- [x] places/hu.json (3453, automatico por reglas: nombres propios sin exónimo quedan como en la AADR; revisar)
- [~] conditions/hu.tsv: PARCIAL, 1124 de 7771 (plantillas «GEN-asszociált …», epónimos «X-szindróma», «X-betegség», «X-hiány»). El resto sin traducir (el programa cae al inglés). Falta traducir a mano ~6650 nombres; patrón: tools/translate/hu/cond_hu.py
- [x] tablas hechas: effects, defences, texts, traits, gwas, fda (nombres de fármacos por regla, revisar)
- [x] origins (82+1 filas, orden como de.tsv)
- [x] README.hu.md

## Dudas
- places/hu.json: automático; nombres propios sin exónimo conocido quedan como en la AADR; frases con paréntesis rotos no se tradujeron aparte.
- fda/hu.tsv: nombres de fármacos por regla (-ine→-in, etc.), revisar.
- Registro: usted/impersonal (magázás).
- Plurales húngaro: _one/_other igual que en.
