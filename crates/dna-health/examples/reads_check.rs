//! Development tool: runs CYP2D6 and HLA from the reads of a BAM through CPIC and the FDA table,
//! with copies of the installed bases. `reads_check <folder for a temporary store> <cpic.sqlite>
//! <fda_pgx.sqlite> <imgt_hla.sqlite> <bam>`
use dna_core::{Build, Format, Genome, Sex};
use dna_db::{Installed, Store};
use dna_seq::{AlignmentFile, SeqKind};
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let store = Store::new(&a[0]).unwrap();
    for (id, file) in [("cpic", &a[1]), ("fda_pgx", &a[2]), ("imgt_hla", &a[3])] {
        let dest = store.db_path(id);
        std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
        std::fs::copy(file, &dest).unwrap();
        let schema = dna_db::catalog::source(id).unwrap().importer.schema();
        store.mark_installed(id, Installed { version: "test".into(), installed_at: "2026-11-21".into(), disk_bytes: 0, rows: 0, schema }).unwrap();
    }
    let file = AlignmentFile::open(Path::new(&a[4]), SeqKind::Bam, None).unwrap();
    let t0 = std::time::Instant::now();
    let reads = dna_health::pgx_seq::analyse(&file, &store);
    println!("read in {:.1}s; error {:?}; cpic_missing {}; hla_base_missing {}", t0.elapsed().as_secs_f64(), reads.error, reads.cpic_missing, reads.hla_base_missing);
    for c in &reads.calls {
        println!(
            "{} {:?} {:?} AS {:?} lookup {:?} {:?} {:?} notes {:?}",
            c.gene,
            c.diplotype,
            c.phenotype,
            c.activity_score,
            c.lookup_value,
            c.lookup_values,
            c.reliability,
            c.notes
        );
    }
    let g = Genome::from_variants(Format::Bam, if file.build() == Build::GRCh38 { Build::GRCh38 } else { Build::GRCh37 }, Sex::Unknown, vec![]);
    let cpic = dna_health::cpic::analyse_with(&g, &store, "en", &reads.calls);
    println!("CPIC: {} gene calls, {} recommendations", cpic.calls.len(), cpic.recommendations.len());
    for r in &cpic.recommendations {
        if r.genes.iter().any(|x| x == "CYP2D6" || x.starts_with("HLA-")) {
            println!("  {} [{}] {:?} -> {} ({:?})", r.drug, r.classification, r.applies_to, r.recommendation.chars().take(60).collect::<String>(), r.reliability);
        }
    }
    let fda = dna_health::fda::analyse(&g, &store, "en", &cpic.calls);
    println!("FDA: {} findings; unreadable {:?}; not read {:?}", fda.findings.len(), fda.unreadable, fda.not_read);
    for f in fda.findings.iter().filter(|f| f.genes.iter().any(|x| x == "CYP2D6" || x.starts_with("HLA-"))) {
        println!("  {} | {} | {:?}", f.drug, f.subgroup, f.reliability);
    }
}
