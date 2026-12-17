# Encargo: conectar los 24 idiomas nuevos en OfflineDNAAnalyzer

Trabajas en la raíz del repo (rama `main`, cambios sin commitear de la sesión
principal: selector de idioma, créditos, casilla de permiso; NO deshacerlos). Los textos ya están traducidos en
ficheros por idioma; falta que el programa los cargue.

Idiomas del programa (decidido por el autor el 16-dic): en, es + pt, fr, de, it, nl, pl, ru, uk, zh-CN, ja, ko,
th, hi, nb, sv, da, fi, cs, hu, tr, vi, id, ar, he. **Fuera catalán, gallego y euskera.**

## Qué hay ya (todo creado por subagentes)
- Interfaz: `ui/src/i18n/locales/<c>.json`. Poblaciones: `ui/src/i18n/populations/<c>.json`.
  Lugares AADR: `ui/src/i18n/places/<c>.json` (OJO: chino como `zh.json`, porque `places.ts` usa `lang.split("-")[0]`).
- Rust, tabla por idioma junto a la de `es`: `crates/dna-health/data/{conditions,fda,defences}/<c>.tsv`,
  `crates/dna-polygenic/data/traits/<c>.tsv`, `crates/dna-traits/data/gwas/<c>.tsv`,
  `crates/dna-archaic/data/effects/<c>.tsv`, `crates/dna-history/data/texts/<c>.tsv`.
- Orígenes de haplogrupos, formato NUEVO: `crates/dna-haplo/data/origins/<c>.tsv`, una línea por fila:
  `mt|y TAB nombre TAB lugar TAB historia TAB edad` (en/es siguen en las columnas de `origins_mt.tsv`/`origins_y.tsv`).
- README: `README.<c>.md`.
- Fase 2 (clinpgx, cpic, dpwg, medlineplus) NO está traducida: esos siguen cayendo al inglés. No tocar.

## Qué hacer
1. **Rust:** en cada `match` que hoy solo tiene `"es"` (buscar `include_str!(".../es.tsv")` y `"es" =>` en
   names.rs, fda.rs, defences.rs, traits.rs, gwas.rs, effects.rs, variants.rs), añadir un brazo por idioma. El
   código que llega puede ser `zh-CN` o `zh` (algunos hacen `lang.split('-')`): que los dos lleguen a `zh-CN.tsv`.
   `origins.rs`: cargar `origins/<c>.tsv` para el idioma (lugar, historia y edad) y caer a inglés si falta una fila.
   Añadir pruebas sencillas (p. ej., que cada tabla de cada idioma tiene las mismas claves que la de `es`).
2. **Interfaz:** `ui/src/i18n/index.ts`: lista `LANGUAGES` con los 26, nombres en su propio idioma (Norsk bokmål,
   Svenska, Dansk, Suomi, Čeština, Magyar, Türkçe, Tiếng Việt, Bahasa Indonesia, العربية, עברית), sin ca/gl/eu.
   `populations.ts`: cargar todos los `populations/*.json` (hoy importa solo `es`), con el mismo criterio de
   `zh-CN` → fichero `zh-CN.json` (comprobar nombre real). `relocalize.ts`, `GeneTabs.tsx` (`ORPHA_LANGS`) y
   `Guide.tsx` (abecedario: hoy solo trata `es`; para alfabetos no latinos, agrupar por la primera letra real o
   no mostrar abecedario) — revisar que no asuman solo `es`.
3. **Derecha a izquierda (ar, he):** poner `document.documentElement.dir = "rtl"` para ar/he (y `ltr` el resto)
   donde ya se pone `lang`. Revisar a ojo los sitios con márgenes o flechas fijos a izquierda/derecha
   (`ml-`, `mr-`, `pl-`, `pr-`, `left-`, `right-`, iconos de flecha, el menú lateral) y pasar a propiedades
   lógicas de Tailwind (`ms-`, `me-`, `ps-`, `pe-`, `start-`, `end-`) donde importe. Las gráficas (ECharts) y el
   globo pueden quedarse de izquierda a derecha.
4. **Plurales:** comprobar que i18next usa las formas de cada idioma (ar: zero/one/two/few/many/other; he:
   one/two/other; ru/uk/pl/cs: one/few/many/other; zh/ja/ko/th/vi/id: solo other). Ojo: algunos scripts de
   subagentes descartaban claves acabadas en `_one` que NO son plurales (`archaic.copies_one`,
   `archaic.effect_one`, `history.copies_one`, `history.zyg_one`, `family.car.only_one`, `repeats.allele_one`,
   `defences.copies_one`): si faltan en algún idioma de solo `_other`, añadirlas traducidas.
5. **Comprobaciones:** `npm --prefix ui run check-i18n` (adaptarlo si hace falta a los plurales de cada idioma, sin
   relajar lo demás), `npx --prefix ui tsc --noEmit -p ui`, `npm --prefix ui test`, `cargo test --workspace`.
   🛑 La app puede estar abierta en `tauri dev`: compila en un `--target-dir` aparte
   (p. ej. `target/integrar`) para no romperle el enlazado. Nada de git.
6. **README:** en `README.md` y `README.es.md`, la línea de idiomas con enlace a los 26 README.

Respuesta final en castellano: qué has cambiado (ficheros), resultado de cada comprobación y lo que quede raro.
