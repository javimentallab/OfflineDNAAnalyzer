# Encargo: traducir OfflineDNAAnalyzer a un idioma (fase 1)

Trabajas en la raíz del repo (rama `main`). El programa ya está entero en inglés
y castellano. Cada subagente hace UN idioma y crea SOLO ficheros nuevos de ese idioma. Hay otros 23 subagentes
trabajando a la vez en el mismo árbol con otros idiomas.

## 🛑 Reglas
- **Solo CREAR los ficheros nuevos de tu idioma** listados abajo (y tu carpeta de trabajo `tools/translate/<código>/`).
  NO editar ningún fichero existente (ni `index.ts`, ni `.rs`, ni `en.json`, ni `es.*`). El código que los carga lo
  conecta después la sesión principal.
- **Nada de git** (ni add, ni commit, ni stash, ni checkout). **Nada de `cargo`, `npm run`, `tauri`** ni compilar:
  la app puede estar abierta en `tauri dev`. Para comprobar, scripts propios con `python -I -X utf8` o `node`.
- No lanzar más subagentes. No tocar la red salvo que haga falta consultar un término.
- Scripts y ficheros intermedios en `tools/translate/<código>/` (trocea, traduce por tandas, junta y valida).

## Fuente
- Traduce desde el **inglés** (es el original). Mira la versión en **castellano** para ver decisiones ya tomadas
  (tono, qué se deja en inglés, cómo se explican las cosas, nombres de bases que no se traducen: ClinVar, gnomAD,
  AlphaMissense, CADD, ClinGen, Orphanet, CPIC, DPWG, ClinPGx, AADR, HIrisPlex-S, 1000 Genomes, PhyloTree…).
- Programa para todo el mundo: nada de tomar España (ni ningún país) como referencia del lector.
- Tono claro y llano para un público general, como el castellano. Términos médicos con su nombre habitual en ese
  idioma. Nombres de enfermedad: el nombre médico usado en ese idioma; si no existe, traducción fiel.
- Idiomas con alfabeto propio: nombres de lugares, pueblos y personas como se escriben habitualmente en ese idioma.
- Fidelidad: no añadir ni quitar matices, cifras, cautelas ni avisos («no es un diagnóstico», «poco fiable»…).

## Ficheros que crear (en este orden de prioridad)
`<c>` = tu código (`pt`, `fr`, `de`, `it`, `nl`, `pl`, `ru`, `uk`, `zh-CN`, `ja`, `ko`, `th`, `hi`, `nb`, `sv`,
`da`, `fi`, `cs`, `hu`, `tr`, `vi`, `id`, `ar`, `he`). Usa ese código tal cual en todos los nombres de fichero.

1. **Interfaz:** `ui/src/i18n/locales/<c>.json` desde `en.json` (i18next). Mismas claves y mismo orden y anidado.
   - Conserva EXACTOS los marcadores `{{nombre}}`, las etiquetas `<0>…</0>`, `<1/>`, `\n`, y el HTML que haya.
   - **Plurales según CLDR de tu idioma**: `en.json` tiene `_one`/`_other`. Crea las formas que tu idioma necesita
     y quita las que no: ru/uk/pl/cs → `_one`, `_few`, `_many`, `_other`; ar → `_zero`, `_one`, `_two`, `_few`,
     `_many`, `_other`; he → `_one`, `_two`, `_other`; zh-CN/ja/ko/th/vi/id → solo `_other`; el resto → `_one`, `_other`.
   - Finales de línea **CRLF**, como `en.json` y `es.json`. Sangría y formato iguales que `en.json`.
2. **Poblaciones:** `ui/src/i18n/populations/<c>.json` — mismas claves que `es.json`, nombre del pueblo en tu idioma.
3. **Lugares de la AADR:** `ui/src/i18n/places/<c>.json` — mismas claves que `es.json` (la clave es el texto inglés
   de la AADR). Palabras genéricas traducidas y en el orden de tu idioma («Hajdú-Bihar County» → «condado de
   Hajdú-Bihar»), nombres propios como se escriben en tu idioma, paréntesis y comas donde los pone la AADR para que
   se corten igual. Ver `ui/src/i18n/places.ts` y `tools/translate/aadr_places/`. LF.
4. **Nombres de enfermedad:** `crates/dna-health/data/conditions/<c>.tsv` — mismas claves (1.ª columna, inglés) que
   `es.tsv`; 2.ª columna, tu traducción. Mira cómo se hizo en `tools/translate/es/` y `tools/translate/merge.py`.
5. **Tablas pequeñas** (mismo formato, mismas claves y columnas que `es.tsv`; las que tienen `en.tsv`, traduce
   desde `en.tsv` y copia su cabecera de comentarios traducida):
   - `crates/dna-health/data/fda/<c>.tsv`
   - `crates/dna-polygenic/data/traits/<c>.tsv` (3.ª columna `automatic` se conserva)
   - `crates/dna-traits/data/gwas/<c>.tsv`
   - `crates/dna-archaic/data/effects/<c>.tsv`
   - `crates/dna-health/data/defences/<c>.tsv`
   - `crates/dna-history/data/texts/<c>.tsv`
   - **Orígenes de haplogrupos (formato NUEVO):** `crates/dna-haplo/data/origins/<c>.tsv`, sacado de
     `crates/dna-haplo/data/origins_mt.tsv` y `origins_y.tsv` (columnas: nombre, lat, lon, place en, place es,
     story en, story es, age en, age es, fuentes). Una línea por fila: `mt|y` TAB nombre TAB place TAB story TAB age
     (traducidos desde las columnas en inglés). Sin comentarios.
   LF en todas las tablas. Sin tabuladores ni saltos de línea dentro de un valor.
6. **README:** `README.<c>.md` desde `README.md` (mira `README.es.md` para los enlaces entre idiomas).

**Fase 2 (NO ahora):** `clinpgx`, `cpic`, `dpwg` y `medlineplus` (~8,5 MB). No los toques.

## Antes de acabar, valida con un script
- Los JSON se leen; mismas claves que el original (salvo las formas de plural); mismos `{{…}}` y etiquetas en cada
  valor; ningún valor vacío; nada se quedó en inglés por descuido (salvo nombres propios y de bases).
- Cada TSV: mismas claves y mismo número de columnas que el de castellano; UTF-8 sin BOM.
- Deja `tools/translate/<c>/ESTADO.md` con qué está hecho, qué falta y dudas.

## Respuesta final (corta)
Ficheros creados con número de entradas, lo que falte, y dudas de traducción que deba decidir el autor.
