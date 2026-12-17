# Encargo: comprobar que «Avoid» no quedó rebajado (CPIC y DPWG), varios idiomas

Trabajas en la raíz del repo. Reglas de siempre (`tools/translate/ENCARGO-IDIOMAS.md`):
solo tocar ficheros de los idiomas que te tocan, nada de git ni de cargo/npm/tauri, sin más subagentes, sin red.
Ficheros de trabajo SOLO en tu scratchpad y con nombre único.

En las recomendaciones de fármacos, «Avoid X» es una instrucción fuerte. En un idioma ya se encontró «Avoid» traducido
como «no se recomienda», que lo rebaja. Para cada idioma que te toca, la lista está en
`tools/translate/<c>/avoid-fase2.tsv` (tabla, n.º de fila, inglés, traducción): todas las filas cuyo inglés dice «avoid».

Lee cada fila a mano y corrige SOLO si «avoid» quedó más débil («no se recomienda», «se aconseja no», «mejor no»,
«puede evitarse») o más fuerte («está prohibido»). El equivalente es el imperativo o la forma impersonal de «evitar» de
tu idioma («evitar X», «X debe evitarse»). Si ves otro fallo de sentido grave en esas filas, corrígelo también.
No retoques estilo.

Corrige directamente en `crates/dna-health/data/cpic/<c>.tsv` y `.../dpwg/<c>.tsv`, cambiando solo esas líneas
(LF, UTF-8 sin BOM, `clave TAB traducción`); valida con un script. Apunta cada cambio en
`tools/translate/<c>/REVISION-avoid.md` (tabla, fila, antes → después). Respuesta final corta EN CASTELLANO por idioma.
