# Encargo: las dos tablas grandes de un idioma (lugares de la AADR y nombres de enfermedad)

Trabajas en la raíz del repo. Lee antes `tools/translate/ENCARGO-IDIOMAS.md` (reglas,
tono, «solo crear ficheros de tu idioma», nada de git ni de cargo/npm/tauri, sin más subagentes). Mira también
`tools/translate/<código>/ESTADO.md`: otro subagente ya tradujo la interfaz de ese idioma y ahí están sus decisiones
de vocabulario.

Cada subagente hace UNA parte de UNA tabla de UN idioma (te la dice el mensaje que te lanza). Hay muchos a la vez.

## Las partes

Fuente: la tabla de castellano, que tiene todas las claves (1.ª columna o clave JSON = texto inglés original).

- **Nombres de enfermedad** `crates/dna-health/data/conditions/es.tsv` (unas 7.770 filas, clave TAB traducción;
  las líneas que empiezan por `#` son comentarios). Se parte por número de fila de datos (sin contar comentarios):
  - parte 1: filas 1-2600 · parte 2: filas 2601-5200 · parte 3: filas 5201-final.
  - Salida: `tools/translate/<c>/conditions_part<N>.tsv`, mismas claves en el mismo orden, clave TAB traducción, LF,
    UTF-8 sin BOM, sin comentarios. La sesión principal juntará las partes en `conditions/<c>.tsv`.
  - Nombre médico habitual en tu idioma; si no existe, traducción fiel. Siglas, números de tipo, genes y símbolos
    («type 2», «X-linked», «BRCA1-related») como se escriben en tu idioma. Mira cómo lo hizo el castellano.
- **Lugares de la AADR** `ui/src/i18n/places/es.json` (unas 3.455 claves; clave = texto inglés de la AADR). Una sola
  parte. Salida directa: `ui/src/i18n/places/<c>.json`, mismas claves y orden, LF. Palabras genéricas traducidas y en
  el orden de tu idioma («Hajdú-Bihar County» → equivalente de «condado de Hajdú-Bihar»), nombres propios como se
  escriben en tu idioma (en alfabetos no latinos, la forma habitual), paréntesis y comas donde los pone la AADR.
  Mira `ui/src/i18n/places.ts` y `tools/translate/aadr_places/` (cómo se hizo el castellano). Si ves útil un script
  que traduzca primero las palabras genéricas repetidas (County, Province, Cave, Site…), adelante, en tu carpeta.

## Forma de trabajar

- Trocea en tandas de 300-500 filas, escribe cada tanda en tu carpeta según la terminas y apunta en
  `tools/translate/<c>/ESTADO-<tabla>-<parte>.md` qué tandas llevas. Si te cortas, otro sigue desde ahí.
- Junta las tandas al final y valida con un script: mismas claves, mismo orden, ningún valor vacío, sin TAB ni saltos
  de línea dentro de un valor, nada en inglés por descuido.
- Respuesta final corta y EN CASTELLANO (no en el idioma que traduces): fichero escrito, número de filas, y dudas.
- Si ya existe la parte anterior de tu idioma (`conditions_part<N-1>.tsv`), sigue su estilo y vocabulario.
