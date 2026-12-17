# Encargo: recomendaciones de CPIC y DPWG en un idioma (fase 2 reducida)

Trabajas en la raíz del repo. Lee antes `tools/translate/ENCARGO-IDIOMAS.md`
(reglas: solo crear ficheros de tu idioma, nada de git ni de cargo/npm/tauri, sin más subagentes, sin red) y el
`tools/translate/<código>/ESTADO.md` de tu idioma (vocabulario ya fijado: fiable/con dudas…, metabolizador, etc.).
Decidido por el autor el 17-dic: se traducen SOLO las recomendaciones de las guías de fármacos CPIC y DPWG.

## Qué son
Textos de las guías clínicas de farmacogenética: qué hacer con la dosis de un medicamento según los genes.
Fuente: la tabla de castellano, `english TAB traducción` (la 1.ª columna es el original inglés, que es la clave;
la 2.ª, la versión en castellano, mírala para ver decisiones ya tomadas). Traduce desde el INGLÉS.

- **CPIC** `crates/dna-health/data/cpic/es.tsv` (928 filas). Dos partes por número de fila:
  parte 1 = filas 1-464, parte 2 = filas 465-928. Salida: `tools/translate/<c>/cpic_part<N>.tsv`.
- **DPWG** `crates/dna-health/data/dpwg/es.tsv` (466 filas). Una sola parte, toda la tabla. Salida:
  `tools/translate/<c>/dpwg.tsv`.

Formato de salida: `clave TAB traducción`, las mismas claves en el mismo orden que la fuente, LF, UTF-8 sin BOM,
sin comentarios, sin TAB ni saltos de línea dentro de un valor. La sesión principal junta y conecta.

## 🛑 Cuidado: son instrucciones médicas
- Fidelidad absoluta: ni añadir ni quitar matices, cautelas, condiciones («si…», «salvo…», «considerar»), ni
  cambiar la fuerza de la recomendación («should» ≠ «may»; «avoid» ≠ «use with caution»). 🛑 «should» se
  traduce con la forma de recomendación (condicional: «debería», «dovrebbe», «sollte», «devrait»…), NUNCA con la
  de obligación («deve», «muss», «doit»…); «must» sí es obligación.
- **Números, dosis, unidades, porcentajes, rangos, intervalos y umbrales EXACTAMENTE como en el original**
  (1000-4000 ng/ml, 400 mg/day, 50 %, ≥ 25…). Solo cambia el separador decimal/de miles si tu idioma lo exige.
- Genes, alelos y fenotipos tal cual: CYP2C19, *1/*17, rs4149056, HLA-B*57:01, «poor metabolizer» con el término
  fijado en tu ESTADO.md. URLs y referencias tal cual.
- Medicamentos con su nombre genérico habitual en tu idioma (DCI/INN); si dudas, el nombre inglés.
- Si una clave del original trae el texto pegado o numerado raro («dose2. if», «1. The…»), conserva la
  estructura y la numeración; no reordenes.
- Filas cuya clave es solo «-» o un código: igual que la clave.

## Forma de trabajar
- Tandas de 100-150 filas, cada una escrita en `tools/translate/<c>/fase2-<tabla><N>/` según la terminas, y el
  avance en `tools/translate/<c>/ESTADO-fase2-<tabla><N>.md`, por si te cortas.
- Al final junta y valida con un script: mismas claves y orden que la fuente, sin vacíos, y que **cada número de
  la clave aparece en la traducción** (avisa de los que no y revísalos uno a uno).
- Respuesta final corta y EN CASTELLANO: fichero, filas, dudas.
