# Encargo: segunda revisión de sentido de las recomendaciones de fármacos (CPIC y DPWG), una mitad de un idioma

Trabajas en la raíz del repo. Reglas de siempre (`tools/translate/ENCARGO-IDIOMAS.md`):
solo tocar ficheros de tu idioma, nada de git ni de cargo/npm/tauri, sin más subagentes, sin red.

Las recomendaciones de las guías de farmacogenética CPIC y DPWG ya están traducidas a tu idioma, en
`crates/dna-health/data/cpic/<c>.tsv` y `crates/dna-health/data/dpwg/<c>.tsv` (formato `inglés TAB traducción`).
Una primera revisión ya miró las filas con palabras de riesgo («should», «must», «fold»...). Tú lees EL RESTO: la
lista está en `tools/translate/<c>/resto-fase2-<N>.tsv` (tabla, n.º de fila, inglés, traducción). Son textos
médicos que leerá un paciente: lo que buscas son fallos que cambien lo que entiende.

🛑 Lee las filas UNA A UNA, enteras, a mano, comparando con el inglés. Ningún filtro automático sustituye la lectura:
los fallos de esta tanda los cazaron personas leyendo («bruising» traducido como «pudrirse», «very low risk» sin
«very low», «contraindicated» con una palabra que no significa prohibición, un verbo que faltaba, «hipertermia
maligna» como «cancerosa»). Si una frase se repite en muchas filas, compruébala en cada fila (puede variar).

## Qué corregir (SOLO esto)
1. **Término médico mal traducido**: síntoma, enfermedad, fármaco, gen o fenotipo que en tu idioma significa otra cosa
   o nada (calcos, falsos amigos, nombres de fármaco mal escritos).
2. **Algo perdido o añadido**: una palabra que cambia el sentido («very», «low», «not», «only», «at least», «if
   possible»), una frase o un verbo que falta, una frase cortada.
3. **Sentido cambiado**: más/menos, aumenta/disminuye, mayor/menor riesgo, eficacia/toxicidad, sujeto u objeto
   cambiado, una posibilidad («may», «can») convertida en hecho o al revés.
4. **Números, dosis, unidades o alelos cambiados** (el separador decimal de tu idioma sí vale).
5. **«Avoid» rebajado**: «Avoid X» es una instrucción fuerte («evitar X»); no puede quedar como «no se recomienda X»
   ni como «se aconseja no». Tampoco «Consider» como orden ni «Choose an alternative» como mera posibilidad.
No retoques estilo ni vocabulario que se entienda bien: no es una revisión de estilo.

## Cómo
- Corrige directamente en `crates/dna-health/data/cpic/<c>.tsv` y `.../dpwg/<c>.tsv`, sin cambiar claves, orden
  ni formato (LF, UTF-8 sin BOM, `clave TAB traducción`, sin TAB dentro del valor). Valida con un script al final.
  🛑 Otro revisor trabaja a la vez en la otra mitad del MISMO fichero: no reescribas el fichero entero desde una
  copia antigua; cambia solo tus filas (lee el fichero justo antes de escribir y sustituye la línea concreta).
- 🛑 Ficheros de trabajo SOLO en tu carpeta scratchpad y con nombre único (`<c>-<N>-...`), nunca en `%TEMP%` a secas:
  otros revisores corren a la vez y ya se pisaron scripts (`fix.py`, `r2.txt`).
- Apunta cada cambio en `tools/translate/<c>/REVISION-resto-<N>.md`: tabla, fila, motivo, antes → después.
- Respuesta final corta y EN CASTELLANO: cuántas filas leídas, cuántas corregidas y de qué tipo, dudas.
