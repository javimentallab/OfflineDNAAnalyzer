# Calibración de la fiabilidad de Ascendencia

Los niveles de fiabilidad de los componentes (Fiable, Con dudas, Poco fiable) se fijaron al principio por
razonamiento (10 % de peso, intervalo estrecho, 10 personas de referencia, 10.000 posiciones). Este documento
recoge la medida con la que se han sustituido por umbrales calibrados, y cómo repetirla. Las tablas completas
están en [`ancestry-calibration-tables.md`](ancestry-calibration-tables.md).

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
| menos del 2 % | 3 % | 1 % |
| 2 - 5 % | 8 % | 2 % |
| 5 - 10 % | 12 % | 7 % |
| 10 - 20 % | 12 % | 11 % |
| 20 - 40 % | 41 % | 38 % |
| 40 - 70 % | 89 % | 79 % |
| 70 - 100 % | 100 % | 98 % |

- **El peso lo es casi todo.** A igual peso, la anchura del intervalo, el número de posiciones (de 3.000 a 100.000)
  y el número de personas de referencia casi no cambian los aciertos. Dentro de los componentes con peso suficiente y
  intervalo estrecho (más abajo) acierta el 93 % en cada base por poblaciones y el 88-97 % en las de países,
  con 3.000 o 100.000 posiciones y con 5 o 50 personas de referencia.
- **Los intervalos del 95 % están muy por debajo de su nombre**: solo contienen el porcentaje real en el 5-20 % de
  los componentes grandes de una persona apartada. Es el método del jackknife, que mide la incertidumbre por las
  posiciones leídas, no por qué personas de la referencia se parecen a ti. No se tocan aquí; el intervalo se usa
  solo como criterio de anchura relativa.
- La regla anterior (10 %, 10 personas, 10.000 posiciones) clasificaba como Fiable componentes que acertaban el
  41 % de las veces en las bases por poblaciones y el 52 % en las de países, y como Con dudas, el 20 y el 10 %.
- Las bases por países (más de cien componentes, vecinos que se reparten el porcentaje) son menos precisas, sobre todo
  la del Estonian Biocentre, que añade muchos pueblos pequeños: a partir del 40 % acierta el 76-79 % y a partir del
  50 %, el 88 %. Por eso llevan un umbral más alto.

## Umbrales

Buscados en una rejilla sobre las lecturas (`tools/ancestry/calibrate_report.py`): la regla más amplia que clasifica
como Fiable lecturas con al menos el 90 % de aciertos, y después la más amplia para Con dudas entre las demás con
al menos el 60 %.

| Nivel | Regla | Aciertos medidos |
|---|---|---|
| Fiable | peso del 40 % o más (50 % en las bases por países) y mitad de la anchura del intervalo no mayor que la mitad del peso | 93 % en 1000 Genomes, HGDP y SGDP (cada una); 94 % en AADR HO y 88 % en Estonian Biocentre (componentes), 97 % y 88 % (países) |
| Con dudas | peso del 30 % hasta el límite anterior, o por encima con intervalo ancho | 56-66 % en las bases por poblaciones; 69 / 48 % (AADR HO / Estonian Biocentre, componentes), 61 / 51 % (países) |
| Poco fiable | peso menor del 30 %, o menos de 3.000 posiciones | 3-12 % |

Agrupadas, las bases por poblaciones dan 93 % (Fiable) y 61 % (Con dudas), y las de países, 93 % y 58 %.

Además, menos de 5 personas de referencia limita a Con dudas (en la medida no hay efecto apreciable; es una
precaución, y las bases por países ya dejan fuera los grupos de menos de 5). Menos de 3.000 posiciones es Poco fiable
porque es lo más bajo que se midió: por debajo, no hay medida. Los topes se eligieron porque en los datos
son los saltos: el 20-40 % acierta el 38-41 % de las veces y el 40-70 %, el 79-89 %; entre el 30 y el 40 %
(Con dudas) el 55-61 %. La búsqueda en rejilla da 40 % para las bases por poblaciones y 50 % para las de países.

Los textos (`ancestry.rel_intro`, `ancestry.reason.*`) y el código (`component_reliability` en
`crates/dna-ancestry/src/lib.rs`, con sus constantes `GOOD_SHARE`, `GOOD_SHARE_FINE`, `FAIR_SHARE`, `NARROW`) usan estos números.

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
carpetas de las bases). Una ejecución completa de las cinco bases tarda unas horas.
