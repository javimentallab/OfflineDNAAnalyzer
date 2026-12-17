# Hindi: segunda revisión de sentido, resto, mitad 1 (`resto-fase2-1.tsv`)

Leídas las 341 filas (todas de la tabla cpic), una a una, contra el inglés. 9 filas corregidas, de dos tipos.

## Término médico mal traducido: «contraindication» (5 filas)
«no contraindication» estaba como «कोई प्रतिबंध न हो» («ninguna restricción»), que no transmite contraindicación.
Antes: «कोई प्रतिबंध न हो» → después: «कोई वर्जना (contraindication) न हो».
- cpic 7, 158, 162, 187, 313.

## Término médico mal traducido: «malignancy / nonmalignancy» (4 filas)
«घातक रोग» / «गैर-घातक रोग» se lee como «enfermedad mortal / no mortal», no «cáncer / no cáncer».
- cpic 230, 322, 326 (mercaptopurina): «जैसे घातक रोग के लिए 75 mg/m2/day या गैर-घातक रोग के लिए 1.5» →
  «जैसे कैंसर (malignancy) के लिए 75 mg/m2/day या गैर-कैंसर रोग के लिए 1.5».
- cpic 381 (tioguanina): «घातक रोग के लिए 40» → «कैंसर (malignancy) के लिए 40».

## Fuera de mi lista
En `cpic/hi.tsv` hay otra fila (línea 225, «≥75 mg/m2/day (for malignancy) or ≥1.5 mg/kg/day (for nonmalignancy)») con el
mismo «गैर-घातक»; no está en `resto-fase2-1.tsv`, así que no la he tocado.
- Sesión principal: cpic 225, mismo cambio (घातक/गैर-घातक रोग → कैंसर/गैर-कैंसर).
