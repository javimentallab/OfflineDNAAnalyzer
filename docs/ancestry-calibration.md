# Calibración de la fiabilidad de Ascendencia

Los niveles de fiabilidad de los componentes (Fiable, Con dudas, Poco fiable) se fijaron al principio por
razonamiento (10 % de peso, intervalo estrecho, 10 personas de referencia, 10.000 posiciones). Este documento
recoge la medida con la que se han sustituido por umbrales calibrados, y cómo repetirla. Las tablas completas
están en [`ancestry-calibration-tables.md`](ancestry-calibration-tables.md).

La medida se hizo el 21-nov-2026 y se repitió el 25-nov-2026, cuando los ajustes de la mezcla pasaron del EM al
método de Newton (más abajo, «Repetición del 25-nov»). Las cifras de este documento y las tablas son las del 25-nov.

## Método

Para cada base que usa Ascendencia se apartan personas de origen conocido, se leen solo en las posiciones de un
chip típico (el fichero público CC0 de 23andMe de `testdata/public/sporny-23andme.txt`, GRCh36 pasado a GRCh37:
unas 100.000 posiciones útiles en 1000 Genomes, HGDP y SGDP, y unas 64.000 en las bases por países) y se analizan
con el resto de la base. Se mide cuántas veces el componente encontrado es cierto.

| Base | Cómo se aparta a la gente |
|---|---|
| 1000 Genomes | Personas reales (sus genotipos del panel de imputación), quitadas de los recuentos. Se prueban las 22 poblaciones sin mezclar; la nativa americana, deducida de las cuatro latinoamericanas, no se prueba como verdad. |
| HGDP y SGDP | Solo guardan recuentos por población, no personas. Se saca una persona de los recuentos de su población (dos alelos sin reemplazo en cada posición, de forma independiente) y se quita de ellos. No tiene estructura propia, así que estas dos bases salen algo mejor de lo que saldría una persona real. |
| AADR Human Origins | Personas reales, con todas las apartadas fuera de la referencia (`analyse_dataset` con `exclude`). Componentes con 14 personas o más. |
| Estonian Biocentre | Personas reales de las dos bases juntas; la misma persona publicada en ambas se aparta de las dos. |

Casos (`examples/calibrate.rs`, `src/calibrate.rs`):

- `real`: una persona de una población de la referencia. Lo cierto es el 100 % del componente de su población y
  0 % de los demás. Es una vara estricta: un español con algo de ascendencia norteafricana cuenta como error para el
  componente africano.
- `mixed`: dos de esas personas mezcladas como lo haría una mezcla reciente (tramos de 20 Mb de cada haplotipo de un
  progenitor; en cada posición se saca un alelo de ese progenitor) en proporciones del 50, 25, 10 y 5 %. Lo cierto
  es la parte de posiciones sacada de cada uno.
- Se quitan posiciones al azar (se conserva el 100, 50, 20, 8 o 3 % de las del chip) para ver el efecto del número de
  posiciones: de unas 3.000 a unas 100.000.

Una lectura (un componente encontrado, o un país en las bases por países) es un **acierto** cuando el componente
está de verdad en esa persona y el porcentaje mostrado no es más del doble del real (`real >= 0,5 x mostrado`). Es
**exacto** cuando, además, no es menos de la mitad. Un acierto que no es exacto es el caso de las poblaciones
cercanas que se reparten el porcentaje: el componente está en ti, pero se muestra menos de lo que tienes.

## Lo que sale

Aciertos por peso del componente (todas las bases, antes de aplicar ningún umbral; las tablas por base están en el
fichero de tablas):

| Peso | Poblaciones (1000G, HGDP, SGDP) | Países (AADR HO y Estonian Biocentre) |
|---|---|---|
| menos del 2 % | 2 % | 1 % |
| 2 - 5 % | 7 % | 2 % |
| 5 - 10 % | 11 % | 6 % |
| 10 - 20 % | 13 % | 11 % |
| 20 - 40 % | 38 % | 38 % |
| 40 - 70 % | 89 % | 81 % |
| 70 - 100 % | 100 % | 94 % |

- **El peso lo es casi todo.** A igual peso, la anchura del intervalo, el número de posiciones (de 3.000 a 100.000)
  y el número de personas de referencia casi no cambian los aciertos. Dentro de los componentes con peso suficiente y
  intervalo estrecho (más abajo) acierta el 93 % en cada base por poblaciones y el 87-99 % en las de países (el
  77 % en los componentes del Estonian Biocentre, más abajo), con 3.000 o 100.000 posiciones y con 5 o 50 personas de
  referencia.
- **Los intervalos del 95 % están muy por debajo de su nombre**: solo contienen el porcentaje real en el 2-14 % de
  los componentes grandes (20 % o más) de una persona apartada. Es el método del jackknife, que mide la incertidumbre por las
  posiciones leídas, no por qué personas de la referencia se parecen a ti. No se tocan aquí; el intervalo se usa
  solo como criterio de anchura relativa.
- La regla anterior (10 %, 10 personas, 10.000 posiciones) clasificaba como Fiable componentes que acertaban el
  41 % de las veces en las bases por poblaciones y el 52 % en las de países, y como Con dudas, el 20 y el 10 %
  (medida del 21-nov).
- Las bases por países (más de cien componentes, vecinos que se reparten el porcentaje) son menos precisas, sobre todo
  la del Estonian Biocentre, que añade muchos pueblos pequeños: a partir del 40 % acierta el 76 % y a partir del
  50 %, el 83 % (77 % en componentes, 87 % en países). Por eso llevan un umbral más alto. Subirlo más no arregla
  el Estonian Biocentre: con el 70 %, los componentes aciertan el 81 % (los países, el 94 %). Sus fallos son de
  personas cuya etiqueta no es su ascendencia (una muestra de Estados Unidos que sale gujarati) o de pueblos
  vecinos dentro de un país (pimas frente a otros pueblos de México, san frente a bantúes en Sudáfrica).

## Umbrales

Buscados en una rejilla sobre las lecturas (`tools/ancestry/calibrate_report.py`): la regla más amplia que clasifica
como Fiable lecturas con al menos el 90 % de aciertos, y después la más amplia para Con dudas entre las demás con
al menos el 60 %.

Los umbrales se buscaron y se midieron con las mismas lecturas: los «aciertos medidos» de esta tabla son, por eso,
algo optimistas. Desde el 26-nov el script separa las lecturas por persona en dos mitades (una para buscar, otra
para medir) y lo dice si no hay bastantes para separarlas; con otra tanda de personas habría que volver a medir
estas cifras. Los umbrales del programa no cambian.

| Nivel | Regla | Aciertos medidos |
|---|---|---|
| Fiable | peso del 40 % o más (50 % en las bases por países) y mitad de la anchura del intervalo no mayor que la mitad del peso | 93 % en 1000 Genomes, HGDP y SGDP (cada una); 96 % en AADR HO y 77 % en Estonian Biocentre (componentes), 99 % y 87 % (países) |
| Con dudas | peso del 30 % hasta el límite anterior, o por encima con intervalo ancho | 57-66 % en las bases por poblaciones; 64 / 53 % (AADR HO / Estonian Biocentre, componentes), 62 / 57 % (países) |
| Poco fiable | peso menor del 30 %, o menos de 3.000 posiciones | 4-10 % |

Agrupadas, las bases por poblaciones dan 93 % (Fiable) y 62 % (Con dudas), y las de países, 91 % y 60 %.

Además, menos de 5 personas de referencia limita a Con dudas (en la medida no hay efecto apreciable; es una
precaución, y las bases por países ya dejan fuera los grupos de menos de 5). Menos de 3.000 posiciones es Poco fiable
porque es lo más bajo que se midió: por debajo, no hay medida. Los topes se eligieron porque en los datos
son los saltos: el 20-40 % acierta el 38 % de las veces y el 40-70 %, el 81-89 %; entre el 30 y el 40 %
(Con dudas) el 53-61 %, y entre el 40 y el 50 % de las bases por países, el 73 %. La búsqueda en rejilla da 40 % para
las bases por poblaciones, 50 % para las de países y 30 % para Con dudas. Para la anchura prefiere el 75 % al 50 %:
con uno u otro cambia menos de un punto (93,0 / 92,7 % en las de poblaciones, 91,3 / 90,6 % en las de países), y se
deja el 50 %.

Los textos (`ancestry.rel_intro`, `ancestry.reason.*`) y el código (`component_reliability` en
`crates/dna-ancestry/src/lib.rs`, con sus constantes `GOOD_SHARE`, `GOOD_SHARE_FINE`, `FAIR_SHARE`, `NARROW`) usan estos números.

## Repetición del 25-nov (método de Newton)

Desde el 25-nov-2026 el ajuste exacto y el jackknife de Ascendencia van por el método de Newton en vez del EM, que no
llegaba al máximo de la verosimilitud: los porcentajes cambiaron hasta 1,3 puntos y los errores típicos hasta 2,4
(más anchos o más estrechos según el caso). Como el criterio de intervalo ancho depende de ellos, se repitió la medida
con los mismos parámetros (3 personas por componente, 60 mezclas, semilla 1, el mismo chip) y, sobre los mismos casos,
con el EM de antes (el ajuste antiguo reproducido exactamente).

En 1000 Genomes y HGDP son los mismos casos del 21-nov: el EM da las mismas 539 y 879 lecturas. En SGDP, AADR HO y
Estonian Biocentre la medida del 21-nov se hizo con otros casos (942, 6.827 y 7.193 lecturas; hoy, con cualquiera de
los dos métodos, unas 1.200, 8.900 y 10.400), así que se comparan los dos métodos sobre los casos de hoy. AADR HO no se
repitió con el EM (llevaba unas 4 horas); en esa base el EM sí convergía, en pocas decenas de pasos.

| Base | Nivel | Fiable: EM / Newton | Con dudas: EM / Newton |
|---|---|---|---|
| 1000 Genomes | componentes | 93,2 % (88) / 93,0 % (86) | 65,6 % (32) / 65,7 % (35) |
| HGDP | componentes | 93,2 % (88) / 93,2 % (88) | 63,0 % (46) / 63,0 % (46) |
| SGDP | componentes | 92,7 % (41) / 92,7 % (41) | 57,4 % (47) / 57,4 % (47) |
| Estonian Biocentre | componentes | 77,0 % (74) / 77,0 % (74) | 53,1 % (96) / 53,1 % (96) |
| Estonian Biocentre | países | 87,0 % (100) / 87,0 % (100) | 57,9 % (126) / 57,1 % (126) |
| AADR HO | componentes | 94 % (21-nov) / 96,2 % (80) | 69 % (21-nov) / 63,9 % (119) |
| AADR HO | países | 97 % (21-nov) / 98,6 % (147) | 61 % (21-nov) / 62,3 % (138) |

Entre paréntesis, las lecturas. Con el método nuevo los aciertos de cada nivel son los mismos: solo cambian de nivel
unas pocas lecturas de 1000 Genomes (de Fiable a Con dudas por intervalo ancho). Los umbrales (`GOOD_SHARE` 40 %,
`GOOD_SHARE_FINE` 50 %, `FAIR_SHARE` 30 %, `NARROW` 50 %) siguen valiendo y no se cambian. Lo único por debajo del
objetivo es el Estonian Biocentre (77 % en componentes con estos casos, 88 % con los del 21-nov), y le pasa igual con
el EM: no viene del método, y subir el umbral no lo arregla (arriba).

Tiempo de la medida con el método nuevo: HGDP 50 s, SGDP 1,5 min, Estonian Biocentre 28 min, AADR HO 34 min y 1000
Genomes 39 min (1 h 44 min en total, con otras medidas en marcha a la vez en el mismo equipo). En AADR HO y Estonian
Biocentre el tiempo se va en leer los genotipos de todas las personas y en el ajuste aproximado de cada caso; en 1000
Genomes, en deducir el componente nativo americano. Con el EM, y también compartiendo el equipo, HGDP tardó unas 2 horas y
SGDP, 1 hora.

## Lo que no dice

- Es el comportamiento con un chip de 23andMe antiguo, con personas de poblaciones de la propia referencia. Una
  persona de un país que la referencia no tiene, o muy mezclada, se medirá peor.
- HGDP y SGDP, por lo dicho arriba, están algo sobreestimadas.
- Que un componente pequeño sea Poco fiable no quiere decir que no tengas nada de ese grupo: quiere decir que el
  método no puede asegurarlo, porque las poblaciones vecinas se reparten el porcentaje.
- La medida de países (AADR HO y Estonian Biocentre) se hizo sobre componentes de 14 personas o más; los demás
  tienen menos referencia todavía.

## Repetir la medida

```
cargo run --release -p dna-ancestry --example calibrate -- <carpeta de datos> <fichero chip> <salida.csv> kg 3 60
                                                          (también hgdp, sgdp, ho y ebc; personas por componente y mezclas)
python tools/ancestry/calibrate_report.py kg.csv hgdp.csv sgdp.csv ho.csv ebc.csv --out tablas.md
```

La carpeta de datos solo se lee (puede ser una carpeta con un `manifest.json` cuyo apartado `folders` apunte a las
carpetas de las bases). Una ejecución completa de las cinco bases tarda menos de 2 horas.
