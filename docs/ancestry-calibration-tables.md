# Calibracion de la fiabilidad de Ascendencia (medida)

Lecturas: 16380 (componentes y paises encontrados en personas apartadas de su referencia).

## Resumen por base

| Base | Nivel | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|---|
| aadr_ho | component | 3991 | 7 % | 2 % | 8.1 |
| aadr_ho | country | 2836 | 10 % | 5 % | 9.3 |
| estonian_biocentre | component | 4064 | 5 % | 1 % | 7.9 |
| estonian_biocentre | country | 3129 | 8 % | 2 % | 9.6 |
| hgdp | component | 879 | 20 % | 11 % | 12.2 |
| imputation_panel | component | 539 | 27 % | 21 % | 13.6 |
| sgdp | component | 942 | 17 % | 4 % | 14.3 |

## Bases por poblaciones (1000 Genomes, HGDP, SGDP)

#### Por peso del componente

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2 % | 490 | 3 % | 0 % | 1.9 |
| 2 - 5 % | 499 | 8 % | 3 % | 4.3 |
| 5 - 10 % | 419 | 12 % | 5 % | 10.0 |
| 10 - 20 % | 425 | 12 % | 3 % | 17.4 |
| 20 - 40 % | 320 | 41 % | 11 % | 33.9 |
| 40 - 70 % | 134 | 89 % | 72 % | 35.0 |
| 70 - 100 % | 73 | 100 % | 100 % | 17.3 |

#### Por anchura relativa del intervalo (mitad de la anchura / peso)

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| hasta 15 % | 284 | 68 % | 45 % | 32.2 |
| 15 - 25 % | 271 | 35 % | 20 % | 24.6 |
| 25 - 35 % | 201 | 19 % | 7 % | 19.4 |
| 35 - 50 % | 263 | 16 % | 9 % | 13.1 |
| 50 - 75 % | 301 | 15 % | 6 % | 11.8 |
| 75 - 100 % | 187 | 12 % | 5 % | 8.3 |
| mas de 100 % | 363 | 9 % | 2 % | 6.3 |

#### Por numero de posiciones usadas

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2.000 | 0 | nan % | nan % | nan |
| 2.000 - 5.000 | 179 | 20 % | 12 % | 15.2 |
| 5.000 - 10.000 | 354 | 20 % | 10 % | 14.4 |
| 10.000 - 20.000 | 0 | nan % | nan % | nan |
| 20.000 - 40.000 | 417 | 19 % | 10 % | 12.3 |
| mas de 40.000 | 1410 | 21 % | 11 % | 13.2 |

#### Por personas de referencia detras del componente

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 5 | 128 | 20 % | 1 % | 15.1 |
| 5 - 9 | 162 | 30 % | 14 % | 13.6 |
| 10 - 19 | 713 | 15 % | 3 % | 15.2 |
| 20 - 49 | 631 | 17 % | 9 % | 11.0 |
| 50 o mas | 726 | 26 % | 21 % | 13.2 |

#### Por peso, solo personas de una sola poblacion (lo real: 100 % de su componente)

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2 % | 168 | 1 % | 0 % | 2.3 |
| 2 - 5 % | 169 | 1 % | 0 % | 3.8 |
| 5 - 10 % | 137 | 5 % | 0 % | 11.5 |
| 10 - 20 % | 180 | 4 % | 0 % | 17.3 |
| 20 - 40 % | 140 | 27 % | 0 % | 37.7 |
| 40 - 70 % | 63 | 81 % | 54 % | 45.1 |
| 70 - 100 % | 49 | 100 % | 100 % | 19.2 |

#### Por peso, solo mezclas simuladas de dos personas (lo real: lo que se mezclo)

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2 % | 322 | 4 % | 0 % | 1.7 |
| 2 - 5 % | 330 | 12 % | 4 % | 4.5 |
| 5 - 10 % | 282 | 16 % | 8 % | 9.3 |
| 10 - 20 % | 245 | 17 % | 5 % | 17.5 |
| 20 - 40 % | 180 | 51 % | 20 % | 31.0 |
| 40 - 70 % | 71 | 96 % | 87 % | 26.0 |
| 70 - 100 % | 24 | 100 % | 100 % | 13.5 |

#### Por peso del area (continente) entera, aciertos con la misma vara

| Tramo | Lecturas | Aciertos |
|---|---|---|
| menos de 2 % | 193 | 6 % |
| 2 - 5 % | 182 | 16 % |
| 5 - 10 % | 125 | 24 % |
| 10 - 20 % | 116 | 22 % |
| 20 - 40 % | 117 | 46 % |
| 40 - 70 % | 81 | 89 % |
| 70 - 100 % | 232 | 100 % |

#### Aciertos por peso y anchura del intervalo

| Peso \ anchura | hasta 15 % | 15 - 25 % | 25 - 35 % | 35 - 50 % | 50 - 75 % | 75 - 100 % |
|---|---|---|---|---|---|---|
| 2 - 5 % | (0) | (0) | 17 % (6) | 0 % (47) | 8 % (102) | 13 % (94) |
| 5 - 10 % | (0) | 10 % (21) | 7 % (55) | 13 % (99) | 20 % (93) | 11 % (61) |
| 10 - 20 % | 9 % (23) | 12 % (132) | 11 % (73) | 11 % (70) | 12 % (80) | 7 % (27) |
| 20 - 40 % | 46 % (114) | 48 % (77) | 36 % (59) | 30 % (37) | 28 % (25) | 20 % (5) |
| 40 - 70 % | 90 % (79) | 97 % (37) | 43 % (7) | 90 % (10) | (1) | (0) |
| 70 - 100 % | 100 % (68) | (4) | (1) | (0) | (0) | (0) |

#### La regla anterior, medida

| Nivel anterior | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| Fiable | 622 | 41 % | 25 % | 25.8 |
| Con dudas | 885 | 20 % | 10 % | 13.8 |
| Poco fiable | 853 | 6 % | 1 % | 3.8 |

#### La regla nueva, medida

| Nivel nuevo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| Fiable | 206 | 93 % | 82 % | 28.7 |
| Con dudas | 121 | 61 % | 17 % | 41.4 |
| Poco fiable | 2033 | 11 % | 3 % | 10.1 |

#### Umbrales buscados (Fiable >= 90% de aciertos; Con dudas >= 60%)

- Fiable: peso >= 40%, anchura relativa <= 75%, posiciones >= 2000, personas de referencia >= 1: 207 lecturas, 92.8 % de aciertos.
- Con dudas (de las que no son Fiable): peso >= 30%, anchura relativa <= 75%, posiciones >= 2000, personas >= 1: 119 lecturas, 61.3 % de aciertos.

## Bases por paises (AADR Human Origins, Estonian Biocentre)

#### Por peso del componente

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2 % | 5196 | 1 % | 0 % | 1.8 |
| 2 - 5 % | 4272 | 2 % | 0 % | 4.5 |
| 5 - 10 % | 2210 | 7 % | 0 % | 11.8 |
| 10 - 20 % | 1276 | 11 % | 1 % | 19.6 |
| 20 - 40 % | 677 | 38 % | 3 % | 40.4 |
| 40 - 70 % | 262 | 79 % | 48 % | 44.4 |
| 70 - 100 % | 127 | 98 % | 98 % | 17.4 |

#### Por anchura relativa del intervalo (mitad de la anchura / peso)

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| hasta 15 % | 208 | 93 % | 79 % | 28.5 |
| 15 - 25 % | 272 | 67 % | 26 % | 44.3 |
| 25 - 35 % | 274 | 44 % | 12 % | 37.7 |
| 35 - 50 % | 457 | 23 % | 3 % | 29.6 |
| 50 - 75 % | 995 | 12 % | 1 % | 19.3 |
| 75 - 100 % | 1072 | 8 % | 0 % | 13.3 |
| mas de 100 % | 5546 | 3 % | 0 % | 6.5 |

#### Por numero de posiciones usadas

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2.000 | 0 | nan % | nan % | nan |
| 2.000 - 5.000 | 583 | 8 % | 3 % | 10.3 |
| 5.000 - 10.000 | 175 | 7 % | 1 % | 10.2 |
| 10.000 - 20.000 | 1310 | 8 % | 3 % | 9.4 |
| 20.000 - 40.000 | 2046 | 7 % | 2 % | 8.6 |
| mas de 40.000 | 9906 | 7 % | 2 % | 8.4 |

#### Por personas de referencia detras del componente

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 5 | 0 | nan % | nan % | nan |
| 5 - 9 | 1183 | 0 % | 0 % | 2.2 |
| 10 - 19 | 4103 | 6 % | 1 % | 6.4 |
| 20 - 49 | 3220 | 7 % | 1 % | 8.3 |
| 50 o mas | 5514 | 10 % | 4 % | 11.8 |

#### Por peso, solo personas de una sola poblacion (lo real: 100 % de su componente)

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2 % | 3906 | 1 % | 0 % | 1.8 |
| 2 - 5 % | 3312 | 1 % | 0 % | 4.4 |
| 5 - 10 % | 1757 | 6 % | 0 % | 12.2 |
| 10 - 20 % | 1028 | 9 % | 0 % | 20.1 |
| 20 - 40 % | 548 | 34 % | 0 % | 41.7 |
| 40 - 70 % | 223 | 77 % | 43 % | 46.8 |
| 70 - 100 % | 118 | 98 % | 98 % | 18.2 |

#### Por peso, solo mezclas simuladas de dos personas (lo real: lo que se mezclo)

| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| menos de 2 % | 1290 | 2 % | 0 % | 1.8 |
| 2 - 5 % | 960 | 5 % | 0 % | 4.8 |
| 5 - 10 % | 453 | 9 % | 2 % | 10.2 |
| 10 - 20 % | 248 | 20 % | 8 % | 17.2 |
| 20 - 40 % | 129 | 54 % | 17 % | 34.8 |
| 40 - 70 % | 39 | 92 % | 74 % | 31.1 |
| 70 - 100 % | 9 | 100 % | 100 % | 7.5 |

#### Por peso del area (continente) entera, aciertos con la misma vara

| Tramo | Lecturas | Aciertos |
|---|---|---|
| menos de 2 % | 568 | 1 % |
| 2 - 5 % | 385 | 3 % |
| 5 - 10 % | 278 | 11 % |
| 10 - 20 % | 255 | 16 % |
| 20 - 40 % | 279 | 38 % |
| 40 - 70 % | 227 | 67 % |
| 70 - 100 % | 628 | 97 % |

#### Aciertos por peso y anchura del intervalo

| Peso \ anchura | hasta 15 % | 15 - 25 % | 25 - 35 % | 35 - 50 % | 50 - 75 % | 75 - 100 % |
|---|---|---|---|---|---|---|
| 2 - 5 % | (0) | (0) | (0) | (4) | 1 % (73) | 2 % (251) |
| 5 - 10 % | (2) | (1) | 0 % (7) | 14 % (50) | 11 % (313) | 8 % (507) |
| 10 - 20 % | (2) | 22 % (18) | 33 % (61) | 17 % (205) | 9 % (474) | 8 % (275) |
| 20 - 40 % | 87 % (15) | 62 % (120) | 40 % (161) | 32 % (187) | 25 % (126) | 29 % (38) |
| 40 - 70 % | 89 % (74) | 76 % (122) | 80 % (45) | 50 % (10) | 67 % (9) | (1) |
| 70 - 100 % | 99 % (115) | 100 % (11) | (0) | (1) | (0) | (0) |

#### La regla anterior, medida

| Nivel anterior | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| Fiable | 1109 | 52 % | 24 % | 36.1 |
| Con dudas | 2169 | 10 % | 1 % | 16.3 |
| Poco fiable | 10742 | 2 % | 0 % | 4.2 |

#### La regla nueva, medida

| Nivel nuevo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |
|---|---|---|---|---|
| Fiable | 264 | 93 % | 93 % | 28.7 |
| Con dudas | 378 | 58 % | 4 % | 48.4 |
| Poco fiable | 13378 | 4 % | 0 % | 7.1 |

#### Umbrales buscados (Fiable >= 90% de aciertos; Con dudas >= 60%)

- Fiable: peso >= 50%, anchura relativa <= 75%, posiciones >= 2000, personas de referencia >= 1: 265 lecturas, 92.5 % de aciertos.
- Con dudas (de las que no son Fiable): peso >= 30%, anchura relativa <= 50%, posiciones >= 2000, personas >= 1: 328 lecturas, 60.4 % de aciertos.

