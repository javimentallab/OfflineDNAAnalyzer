# Calibracion de la fiabilidad de Ascendencia (medida)

Medida del 25-nov-2026, con el ajuste por el metodo de Newton (ver `ancestry-calibration.md`).

Lecturas: 21821 (componentes y paises encontrados en personas apartadas de su referencia).

## Resumen por base

| Base | Nivel | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|---|
| aadr_ho | component | 5185 | 7 % | 2 % | 8.6 |
| aadr_ho | country | 3716 | 10 % | 4 % | 9.6 |
| estonian_biocentre | component | 5812 | 5 % | 1 % | 8.1 |
| estonian_biocentre | country | 4521 | 8 % | 2 % | 9.6 |
| hgdp | component | 870 | 20 % | 11 % | 12.3 |
| imputation_panel | component | 523 | 28 % | 22 % | 13.8 |
| sgdp | component | 1194 | 15 % | 3 % | 13.9 |

## Bases por poblaciones (1000 Genomes, HGDP, SGDP)

#### Por peso del componente

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2 % | 502 | 2 % | 0 % | 1.7 |
| 2 - 5 % | 566 | 7 % | 2 % | 4.5 |
| 5 - 10 % | 495 | 11 % | 4 % | 10.2 |
| 10 - 20 % | 469 | 13 % | 3 % | 17.6 |
| 20 - 40 % | 336 | 38 % | 11 % | 33.8 |
| 40 - 70 % | 143 | 89 % | 66 % | 36.5 |
| 70 - 100 % | 76 | 100 % | 100 % | 17.4 |

#### Por anchura relativa del intervalo (mitad de la anchura / peso)

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| hasta 15 % | 314 | 67 % | 43 % | 31.7 |
| 15 - 25 % | 282 | 30 % | 16 % | 24.8 |
| 25 - 35 % | 235 | 25 % | 9 % | 20.8 |
| 35 - 50 % | 275 | 17 % | 7 % | 15.1 |
| 50 - 75 % | 326 | 11 % | 5 % | 10.9 |
| 75 - 100 % | 207 | 11 % | 5 % | 7.8 |
| mas de 100 % | 446 | 6 % | 2 % | 5.9 |

#### Por numero de posiciones usadas

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2.000 | 0 | nan % | nan % | nan |
| 2.000 - 5.000 | 151 | 19 % | 12 % | 13.8 |
| 5.000 - 10.000 | 375 | 19 % | 10 % | 14.6 |
| 10.000 - 20.000 | 0 | nan % | nan % | nan |
| 20.000 - 40.000 | 458 | 17 % | 8 % | 13.1 |
| mas de 40.000 | 1603 | 20 % | 10 % | 13.1 |

#### Por personas de referencia detras del componente

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 5 | 155 | 19 % | 0 % | 16.8 |
| 5 - 9 | 215 | 25 % | 10 % | 14.5 |
| 10 - 19 | 889 | 14 % | 3 % | 14.0 |
| 20 - 49 | 620 | 18 % | 10 % | 11.2 |
| 50 o mas | 708 | 26 % | 21 % | 13.4 |

#### Por peso, solo personas de una sola poblacion (lo real: 100 % de su componente)

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2 % | 199 | 1 % | 0 % | 1.8 |
| 2 - 5 % | 232 | 1 % | 0 % | 4.6 |
| 5 - 10 % | 204 | 4 % | 0 % | 10.3 |
| 10 - 20 % | 214 | 6 % | 0 % | 18.2 |
| 20 - 40 % | 166 | 27 % | 0 % | 37.8 |
| 40 - 70 % | 71 | 82 % | 44 % | 47.0 |
| 70 - 100 % | 52 | 100 % | 100 % | 19.6 |

#### Por peso, solo mezclas simuladas de dos personas (lo real: lo que se mezclo)

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2 % | 303 | 3 % | 0 % | 1.7 |
| 2 - 5 % | 334 | 11 % | 4 % | 4.5 |
| 5 - 10 % | 291 | 16 % | 7 % | 10.1 |
| 10 - 20 % | 255 | 19 % | 6 % | 17.2 |
| 20 - 40 % | 170 | 49 % | 21 % | 29.8 |
| 40 - 70 % | 72 | 96 % | 89 % | 26.2 |
| 70 - 100 % | 24 | 100 % | 100 % | 12.7 |

#### Por peso del area (continente) entera, aciertos con la misma vara

| Tramo | Lecturas | Aciertos |
|---|---|---|
| menos de 2 % | 207 | 4 % |
| 2 - 5 % | 195 | 14 % |
| 5 - 10 % | 148 | 22 % |
| 10 - 20 % | 134 | 25 % |
| 20 - 40 % | 111 | 50 % |
| 40 - 70 % | 92 | 86 % |
| 70 - 100 % | 237 | 100 % |

#### Aciertos por peso y anchura del intervalo

| Peso \ anchura | hasta 15 % | 15 - 25 % | 25 - 35 % | 35 - 50 % | 50 - 75 % | 75 - 100 % |
|---|---|---|---|---|---|---|
| 2 - 5 % | (0) | (1) | 0 % (6) | 8 % (37) | 6 % (107) | 11 % (108) |
| 5 - 10 % | (0) | 14 % (29) | 9 % (55) | 16 % (122) | 15 % (110) | 9 % (67) |
| 10 - 20 % | 7 % (29) | 13 % (143) | 18 % (91) | 14 % (70) | 11 % (84) | 10 % (29) |
| 20 - 40 % | 45 % (129) | 40 % (67) | 40 % (75) | 24 % (37) | 14 % (22) | (3) |
| 40 - 70 % | 92 % (85) | 87 % (38) | 86 % (7) | 78 % (9) | (3) | (0) |
| 70 - 100 % | 100 % (71) | (4) | (1) | (0) | (0) | (0) |

#### La regla anterior, medida

| Nivel anterior | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| Fiable | 675 | 39 % | 23 % | 25.4 |
| Con dudas | 964 | 21 % | 10 % | 14.5 |
| Poco fiable | 948 | 4 % | 1 % | 3.7 |

#### La regla nueva, medida

| Nivel nuevo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| Fiable | 215 | 93 % | 79 % | 29.8 |
| Con dudas | 128 | 62 % | 18 % | 41.6 |
| Poco fiable | 2244 | 10 % | 3 % | 10.2 |

#### Umbrales buscados (Fiable >= 90% de aciertos; Con dudas >= 60%)

- Fiable: peso >= 40%, anchura relativa <= 75%, posiciones >= 2000, personas de referencia >= 1: 218 lecturas, 92.7 % de aciertos.
- Con dudas (de las que no son Fiable): peso >= 30%, anchura relativa <= 100%, posiciones >= 2000, personas >= 1: 123 lecturas, 61.8 % de aciertos.

## Bases por paises (AADR Human Origins, Estonian Biocentre)

#### Por peso del componente

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2 % | 7016 | 1 % | 0 % | 1.8 |
| 2 - 5 % | 5751 | 2 % | 0 % | 4.4 |
| 5 - 10 % | 3110 | 6 % | 0 % | 11.7 |
| 10 - 20 % | 1888 | 11 % | 1 % | 20.3 |
| 20 - 40 % | 897 | 38 % | 2 % | 41.4 |
| 40 - 70 % | 371 | 81 % | 52 % | 44.7 |
| 70 - 100 % | 201 | 94 % | 94 % | 20.3 |

#### Por anchura relativa del intervalo (mitad de la anchura / peso)

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| hasta 15 % | 313 | 92 % | 79 % | 30.0 |
| 15 - 25 % | 349 | 65 % | 28 % | 44.4 |
| 25 - 35 % | 390 | 43 % | 8 % | 39.9 |
| 35 - 50 % | 691 | 23 % | 3 % | 28.8 |
| 50 - 75 % | 1371 | 11 % | 0 % | 19.5 |
| 75 - 100 % | 1476 | 8 % | 0 % | 14.1 |
| mas de 100 % | 7628 | 3 % | 0 % | 6.5 |

#### Por numero de posiciones usadas

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2.000 | 0 | nan % | nan % | nan |
| 2.000 - 5.000 | 813 | 8 % | 2 % | 11.0 |
| 5.000 - 10.000 | 350 | 5 % | 1 % | 9.8 |
| 10.000 - 20.000 | 1675 | 7 % | 2 % | 9.1 |
| 20.000 - 40.000 | 3085 | 7 % | 2 % | 8.6 |
| mas de 40.000 | 13311 | 7 % | 2 % | 8.7 |

#### Por personas de referencia detras del componente

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 5 | 0 | nan % | nan % | nan |
| 5 - 9 | 1835 | 2 % | 1 % | 3.4 |
| 10 - 19 | 5732 | 6 % | 1 % | 6.5 |
| 20 - 49 | 4377 | 7 % | 1 % | 8.3 |
| 50 o mas | 7290 | 10 % | 4 % | 12.4 |

#### Por peso, solo personas de una sola poblacion (lo real: 100 % de su componente)

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2 % | 5783 | 1 % | 0 % | 1.8 |
| 2 - 5 % | 4806 | 1 % | 0 % | 4.4 |
| 5 - 10 % | 2662 | 6 % | 0 % | 11.9 |
| 10 - 20 % | 1652 | 10 % | 0 % | 20.6 |
| 20 - 40 % | 772 | 36 % | 0 % | 42.5 |
| 40 - 70 % | 326 | 80 % | 48 % | 47.1 |
| 70 - 100 % | 187 | 93 % | 93 % | 21.1 |

#### Por peso, solo mezclas simuladas de dos personas (lo real: lo que se mezclo)

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2 % | 1233 | 2 % | 0 % | 2.0 |
| 2 - 5 % | 945 | 6 % | 0 % | 4.4 |
| 5 - 10 % | 448 | 9 % | 1 % | 10.4 |
| 10 - 20 % | 236 | 18 % | 6 % | 18.5 |
| 20 - 40 % | 125 | 51 % | 13 % | 34.6 |
| 40 - 70 % | 45 | 89 % | 82 % | 27.2 |
| 70 - 100 % | 14 | 100 % | 100 % | 9.5 |

#### Por peso del area (continente) entera, aciertos con la misma vara

| Tramo | Lecturas | Aciertos |
|---|---|---|
| menos de 2 % | 801 | 2 % |
| 2 - 5 % | 479 | 5 % |
| 5 - 10 % | 325 | 10 % |
| 10 - 20 % | 347 | 18 % |
| 20 - 40 % | 358 | 24 % |
| 40 - 70 % | 281 | 75 % |
| 70 - 100 % | 843 | 97 % |

#### Aciertos por peso y anchura del intervalo

| Peso \ anchura | hasta 15 % | 15 - 25 % | 25 - 35 % | 35 - 50 % | 50 - 75 % | 75 - 100 % |
|---|---|---|---|---|---|---|
| 2 - 5 % | (0) | (0) | (0) | 0 % (12) | 1 % (115) | 4 % (302) |
| 5 - 10 % | (0) | (2) | 0 % (13) | 10 % (91) | 11 % (426) | 8 % (718) |
| 10 - 20 % | (0) | 17 % (35) | 25 % (73) | 14 % (333) | 10 % (647) | 8 % (384) |
| 20 - 40 % | 65 % (17) | 61 % (149) | 41 % (241) | 37 % (221) | 23 % (167) | 22 % (72) |
| 40 - 70 % | 93 % (123) | 78 % (141) | 75 % (59) | 72 % (32) | 62 % (16) | (0) |
| 70 - 100 % | 94 % (173) | 91 % (22) | (4) | (2) | (0) | (0) |

#### La regla anterior, medida

| Nivel anterior | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| Fiable | 1558 | 51 % | 23 % | 36.4 |
| Con dudas | 3032 | 11 % | 1 % | 16.9 |
| Poco fiable | 14644 | 2 % | 0 % | 4.3 |

#### La regla nueva, medida

| Nivel nuevo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| Fiable | 401 | 91 % | 91 % | 30.2 |
| Con dudas | 479 | 59 % | 4 % | 49.2 |
| Poco fiable | 18354 | 4 % | 0 % | 7.3 |

#### Umbrales buscados (Fiable >= 90% de aciertos; Con dudas >= 60%)

- Fiable: peso >= 50%, anchura relativa <= 75%, posiciones >= 2000, personas de referencia >= 1: 405 lecturas, 90.6 % de aciertos.
- Con dudas (de las que no son Fiable): peso >= 30%, anchura relativa <= 100%, posiciones >= 2000, personas >= 1: 471 lecturas, 60.1 % de aciertos.

