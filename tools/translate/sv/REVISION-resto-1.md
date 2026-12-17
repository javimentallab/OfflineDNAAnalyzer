# Revisión del resto (sueco, mitad 1)

Filas leídas una a una frente al inglés: 350 (todas de la tabla `cpic`, filas 1-350 de `resto-fase2-1.tsv`).
Filas corregidas: 0. No se ha tocado `crates/dna-health/data/cpic/sv.tsv`.

Se comprobó en cada fila: términos médicos y nombres de fármaco, palabras que cambian el sentido (very, low, not, only,
at least, if possible), subida/bajada y riesgo mayor/menor, posibilidad frente a hecho, números, dosis, unidades y alelos,
y que «Avoid» siga siendo «Undvik» (no rebajado) y «Consider» / «Choose an alternative» conserven su fuerza.

Sin cambios. Observaciones que no son fallos (no se tocan):
- Duplicaciones de frase presentes ya en el inglés (p. ej. cpic9, cpic265, cpic160/161): el sueco las reproduce igual.
- Erratas del inglés (NUDT16 en cpic136, «anitbiotics», «mecaptopurine»): el sueco usa el término correcto o copia el original sin alterar el sentido.
