# Encargo: re-traducir 18 filas corregidas de la DPWG en tus idiomas

> Nota (21-dic, después del encargo): la columna del original KNMP de `en_propio.tsv` y la 1.ª
> columna de las tablas llevan ahora una huella SHA-256 (16 cifras hexadecimales) del original, no
> su texto; ver `row_key` en `crates/dna-health/src/dpwg.rs`.

Trabajas en `tools/translate/dpwg_propio/` del repo. Nada de git, ni
cargo, npm o tauri, sin más subagentes y sin red. Solo tocas los `<código>.tsv` de TUS idiomas y la carpeta
`<código>/` de cada uno.

## Qué ha pasado
El texto propio en inglés (`en_propio.tsv`, columnas: índice TAB original_KNMP TAB texto_propio) se corrigió en
estas 18 filas DESPUÉS de que empezaran los traductores, y no todos tradujeron la versión final:

**29, 67, 69, 70, 71, 79, 90, 103, 155, 156, 167, 168, 324, 411, 424, 425, 426, 427**

Qué se corrigió y por qué: `revision_sentido.tsv` (y además 167-168: «If a gradual fall in heart rate is wanted»,
es decir, cuando SE DESEA bajar la frecuencia poco a poco; 324: la que cruza mejor la barrera hematoencefálica es la
risperidona, no su metabolito).

## Qué haces, en cada uno de tus idiomas
1. Lee la 3.ª columna ACTUAL de `en_propio.tsv` para esas 18 filas (el índice es la 1.ª columna, empieza en 0; en
   `<código>.tsv` la fila del índice N es la línea N+1).
2. Compara con la traducción actual de esa fila en `<código>.tsv`. Si ya dice exactamente lo mismo que el inglés
   actual, déjala; si no, tradúcela de nuevo desde el inglés actual, con el mismo vocabulario, separador decimal y
   estilo que el resto de ese fichero, y con las reglas de `ENCARGO-TRADUCIR.md` (fidelidad absoluta, números exactos,
   «should» = recomendación).
3. Escribe el cambio con un script: sustituye SOLO la 2.ª columna de esas filas; la 1.ª columna y todas las demás
   filas quedan idénticas byte a byte. LF, UTF-8 sin BOM, 466 filas.
4. Valida: 466 filas, 1.ª columna idéntica a la 2.ª de `en_propio.tsv`, sin vacíos, y en las 18 filas cada número
   del inglés actual aparece en la traducción (ojo: 79, 155 y 156 ahora dicen «6 or higher» / «grade 2 or higher»).
5. Deja en `<código>/parche.tsv` (índice TAB antes TAB después) las filas que hayas cambiado.

Respuesta final corta en castellano: por idioma, qué filas cambiaste y el resultado de la validación.
