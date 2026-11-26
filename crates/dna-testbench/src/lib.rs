//! Banco de pruebas con genomas públicos de 1000 Genomes (fase 3, consentimiento abierto).
//!
//! 1. `prepare`: descarga lo mínimo de 1000 Genomes (lista de muestras, cromosomas Y y
//!    mitocondrial enteros, unos tramos del X por rangos con su índice tabix) y, con el panel
//!    de imputación ya instalado (los mismos haplotipos de la fase 3), escribe para cada
//!    persona un fichero en cada formato de chip con las posiciones de un chip real de
//!    23andMe (el genoma público CC0 de Manu Sporny: solo se toman sus rsid y posiciones).
//! 2. `run`: pasa cada fichero por todos los apartados con las bases instaladas, que se leen
//!    a través de una vista propia de solo lectura (`paths::store_view`).
//! 3. `checks` y `report`: lo que se puede comprobar (sexo, ensamblaje, ascendencia,
//!    haplogrupos, grupos sanguíneos, errores, claves de traducción) y el informe.
//!
//! Todo lo descargado y generado queda en `testdata/public/testbench/`, fuera del git.

pub mod accuracy;
pub mod checks;
pub mod formats;
pub mod i18n;
pub mod paths;
pub mod people;
pub mod prepare;
pub mod report;
pub mod run;
pub mod tabix;
pub mod truth;
