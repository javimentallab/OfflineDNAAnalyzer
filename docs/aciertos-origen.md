# Cuántas veces acierta cada apartado de origen

Medida del 26-nov-2026 (AADR v66.p1, bases instaladas el 25-nov) de **Ascendencia**, **Poblaciones antiguas**, **Neandertal y
denisovano** y **Haplogrupos**, con personas públicas cuyo origen se conoce: 1000 Genomes (fase 3, consentimiento abierto) y la AADR.
Es la parte 1 de 3; Salud, Fármacos y Rasgos, y Extras, Familia, Poligénicos e Historia van aparte.

Se mide, no se cambia nada del análisis. Cada persona se aparta de todas las referencias en las que está (si no, el resultado sale
inflado: la persona se parece a sí misma). Las tablas completas, con los recuentos, se rehacen con el resumen del final («Cómo repetirlo»);
los resultados crudos (una línea JSON por caso) están en `testdata/public/testbench/accuracy/` (fuera del git).

{{RESUMEN}}

## Cómo se ha medido

**Personas.** De 1000 Genomes, solo las que no tienen ningún pariente en la fase 3 (lista publicada `20140625_related_individuals.txt`),
elegidas al azar con una semilla fija dentro de cada una de las 26 poblaciones (siempre las mismas). De la AADR, personas antiguas de
calidad «Pass» elegidas al azar por periodo y región del mundo, o por pueblo y época.

**Posiciones.** Tres juegos:

- **chip**: las posiciones de un chip de 23andMe real (el fichero público CC0 del banco, build 36 pasado a GRCh37, el mismo de
  `dna-testbench prepare`): unas 900.000 posiciones autosómicas que tiene el panel de 1000 Genomes.
- **completo**: todas las posiciones de la referencia (el panel de 1000 Genomes, la AADR de esa persona, todo el VCF del Y), la cota de
  arriba de lo que se puede esperar.
- **formatos**: los 12 ficheros del banco (`prepare`) de cada formato (23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA, LivingDNA, VCF
  GRCh37 y GRCh38). El banco solo tiene un juego de posiciones (el del 23andMe) escrito en cada formato: no hay otro chip con posiciones
  distintas, así que lo que cambia entre formatos es la lectura del fichero (columnas, cromosomas, cambio de ensamblaje del VCF GRCh38,
  FamilyTreeDNA sin Y ni mitocondria), no el chip.

**Acierto.** Lo que el apartado enseña primero (la parte más grande de la mezcla, la población o el grupo más parecido, el haplogrupo) es
el de la persona. Se cuenta por el nivel de fiabilidad (Fiable, Con dudas, Poco fiable) con el que el apartado lo enseña. Los detalles de
cada apartado van en su sección.

{{SECCIONES}}

## Cómo repetirlo

Todo en solo lectura sobre las bases instaladas (vista propia del banco en `testdata/public/testbench/store-view`), sin escribir en la
carpeta de datos del programa ni en `D:\dna-bbdd`. Con `DNA_TESTBENCH_DIR` apuntando a la carpeta del banco del checkout principal:

```text
set DNA_TESTBENCH_DIR=<repo>\testdata\public\testbench
set CARGO_PROFILE_RELEASE_LTO=false
set CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
cargo build -p dna-testbench --release
dna-testbench prepare                                   # los ficheros del banco (si no están)
dna-testbench accuracy ancestry --per-pop 3 --full-per-pop 1
dna-testbench accuracy ancestry-formats
dna-testbench accuracy ancient near --per-cell 4
dna-testbench accuracy ancient peoples --per-people 1 --two-from 30
dna-testbench accuracy ancient kg --per-pop 4 --others 1
dna-testbench accuracy archaic --per-pop 3 --full-per-pop 1
dna-testbench accuracy haplo kg --per-pop 20 --full-per-pop 2
dna-testbench accuracy haplo aadr --n 200
dna-testbench run --sections haplogroups,archaic        # formatos: 12 personas x 7 formatos
dna-testbench run --formats 23andme,ancestrydna,vcf38 --sections ancient
python -I tools/accuracy/resumen.py %DNA_TESTBENCH_DIR%  # tablas: accuracy/resumen.md y resumen_*.tsv
```

Cada orden sigue donde se quedó si se corta (salvo `ancient near` y `haplo`, que son rápidas y empiezan de cero); `--fresh` empieza de
nuevo. El código está en `crates/dna-testbench/src/accuracy/` y, para apartar a la persona dentro del análisis sin tocarlo, en
`crates/dna-ancestry/src/leave_out.rs` y `crates/dna-ancient/src/leave_out.rs` (solo herramientas de desarrollo: usan las funciones del
apartado tal cual).
