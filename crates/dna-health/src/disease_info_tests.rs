//! MedlinePlus Genetics and HPO in a whole Health analysis.

use crate::classic::Reliability;
use dna_core::{reader::read_text, Genome};
use std::io::{Cursor, Write};

fn import(store: &dna_db::Store, dir: &std::path::Path, id: &str, files: &[(&str, &str)]) {
    let paths: Vec<_> = files
        .iter()
        .map(|(n, t)| {
            let p = dir.join(n);
            std::fs::write(&p, t).unwrap();
            p
        })
        .collect();
    dna_db::import::import(store, dna_db::catalog::source(id).unwrap(), &paths, "test", &mut |_| {}, &|| false).unwrap();
}

const CV: &str = "##fileformat=VCFv4.1\n##source=ClinVar\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\n\
7\t1000\t1\tG\tA\t.\t.\tCLNSIG=Pathogenic;CLNREVSTAT=reviewed_by_expert_panel;CLNDN=Cystic_fibrosis;CLNDISDB=MONDO:MONDO:0009061,MedGen:C0010674,OMIM:219700,Orphanet:586;GENEINFO=CFTR:1080;RS=111;AF_EXAC=0.01\n\
17\t3000\t3\tG\tT\t.\t.\tCLNSIG=Pathogenic;CLNREVSTAT=criteria_provided,_single_submitter;CLNDN=Hereditary_cancer;CLNDISDB=MedGen:C0027672;GENEINFO=BRCA1:672;RS=333\n";

const XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<summaries xmlns:html="http://www.w3.org/1999/xhtml">
<health-condition-summary><name>Cystic fibrosis</name><ghr-page>https://medlineplus.gov/genetics/condition/cystic-fibrosis</ghr-page>
<text-list><text><text-role>description</text-role><html><html:p>A disease of the lungs.</html:p></html></text></text-list>
<inheritance-pattern-list><inheritance-pattern><code>ar</code><memo>Autosomal recessive</memo></inheritance-pattern></inheritance-pattern-list>
<related-gene-list><related-gene><gene-symbol>CFTR</gene-symbol></related-gene></related-gene-list>
<db-key-list><db-key><db>OMIM</db><key>219700</key></db-key></db-key-list><reviewed>2017-08</reviewed><published>2020-08-18</published>
</health-condition-summary>
<health-condition-summary><name>Congenital bilateral absence of the vas deferens</name><ghr-page>https://medlineplus.gov/genetics/condition/cbavd</ghr-page>
<text-list><text><text-role>description</text-role><html><html:p>Infertility in men.</html:p></html></text></text-list>
<related-gene-list><related-gene><gene-symbol>CFTR</gene-symbol></related-gene></related-gene-list>
<db-key-list><db-key><db>OMIM</db><key>277180</key></db-key></db-key-list><reviewed>2019-01</reviewed><published>2020-08-18</published>
</health-condition-summary>
<gene-summary><gene-symbol>CFTR</gene-symbol><name>CF transmembrane conductance regulator</name><ghr-page>https://medlineplus.gov/genetics/gene/cftr</ghr-page>
<text-list><text><text-role>function</text-role><html><html:p>Makes a channel.</html:p></html></text></text-list><reviewed>2023-02</reviewed><published>2026-11-16</published>
</gene-summary>
</summaries>"#;

const OBO: &str = "format-version: 1.2\ndata-version: hp/releases/2099-01-01\n\n\
[Term]\nid: HP:0000118\nname: Phenotypic abnormality\n\n\
[Term]\nid: HP:0002086\nname: Abnormality of the respiratory system\nis_a: HP:0000118 ! x\n\n\
[Term]\nid: HP:0006528\nname: Chronic lung disease\nis_a: HP:0002086 ! x\n\n\
[Term]\nid: HP:0002110\nname: Bronchiectasis\nis_a: HP:0002086 ! x\n\n\
[Term]\nid: HP:0012236\nname: Elevated sweat chloride\nis_a: HP:0000118 ! x\n\n\
[Term]\nid: HP:0003002\nname: Breast carcinoma\nis_a: HP:0000118 ! x\n\n\
[Term]\nid: HP:0040281\nname: Very frequent\n";

const HPOA: &str = "#version: 2099-01-02\n\
database_id\tdisease_name\tqualifier\thpo_id\treference\tevidence\tonset\tfrequency\tsex\tmodifier\taspect\tbiocuration\n\
OMIM:219700\tCystic fibrosis\t\tHP:0006528\tPMID:1\tPCS\t\t12/13\t\t\tP\tx\n\
OMIM:219700\tCystic fibrosis\t\tHP:0002110\tOMIM:219700\tTAS\t\tHP:0040281\t\t\tP\tx\n\
ORPHA:586\tCystic fibrosis\t\tHP:0012236\tORPHA:586\tIEA\t\t\t\t\tP\tx\n\
OMIM:604370\tBreast-ovarian cancer, familial, 1\t\tHP:0003002\tPMID:3\tPCS\t\t\tFEMALE\t\tP\tx\n\
OMIM:999999\tHereditary cancer\t\tHP:0003002\tPMID:4\tTAS\t\t\tFEMALE\t\tP\tx\n";

const G2P: &str = "ncbi_gene_id\tgene_symbol\thpo_id\thpo_name\tfrequency\tdisease_id\n\
1080\tCFTR\tHP:0006528\tChronic lung disease\t-\tOMIM:219700\n\
672\tBRCA1\tHP:0003002\tBreast carcinoma\t-\tOMIM:604370\n\
672\tBRCA1\tHP:0003002\tBreast carcinoma\t-\tOMIM:999999\n";

const ES: &str = "source_language\ttranslation_language\tsubject_id\tsource_value\tpredicate_id\ttranslation_value\ttranslation_status\n\
en\tes\tHP:0006528\tChronic lung disease\trdfs:label\tEnfermedad pulmonar crónica\tOFFICIAL\n";

#[test]
fn medlineplus_and_hpo_tabs() {
    use flate2::{write::GzEncoder, Compression};
    let dir = tempfile::tempdir().unwrap();
    let store = dna_db::Store::new(dir.path().join("data")).unwrap();
    let gz = dir.path().join("cv.gz");
    let mut e = GzEncoder::new(std::fs::File::create(&gz).unwrap(), Compression::fast());
    e.write_all(CV.as_bytes()).unwrap();
    e.finish().unwrap();
    dna_db::import::import(&store, dna_db::catalog::source("clinvar_grch37").unwrap(), &[gz], "t", &mut |_| {}, &|| false).unwrap();
    let g = Genome::from_parsed(
        read_text(Cursor::new(b"# This data file generated by 23andMe\n# build 37\nrs111\t7\t1000\tAG\nrs333\t17\t3000\tGT\n".to_vec())).unwrap(),
    );
    // Without them: nothing, and the analysis works as before.
    let r = crate::analyse(&g, &store, "es").unwrap();
    assert!(r.medlineplus.is_none() && r.hpo.is_none());

    import(&store, dir.path(), "medlineplus_genetics", &[("ghr.xml", XML)]);
    import(&store, dir.path(), "hpo", &[("hp.obo", OBO), ("phenotype.hpoa", HPOA), ("g2p.txt", G2P)]);
    import(&store, dir.path(), "hpo_es", &[("hp-es.babelon.tsv", ES)]);
    let r = crate::analyse(&g, &store, "es").unwrap();
    let cftr = r.findings.iter().find(|f| f.pos == 1000).unwrap();
    assert_eq!(cftr.reliability, Reliability::Good);
    assert!(r.bases_used.iter().any(|b| b.id == "hpo_es"));

    // MedlinePlus: the disease of the finding takes the level of its ClinVar stars; the other one
    // of the gene, which no ClinVar result names, has no level.
    let m = r.medlineplus.as_ref().unwrap();
    assert_eq!(m.len(), 1, "BRCA1 is not in this MedlinePlus");
    assert_eq!(m[0].summary.as_ref().unwrap().text, "Makes a channel.");
    let c = &m[0].conditions;
    assert_eq!(c.len(), 2);
    assert_eq!((c[0].summary.name.as_str(), c[0].reliability), ("Cystic fibrosis", Some(Reliability::Good)));
    assert!(c[0].matches.is_some() && c[0].inheritance == vec!["Autosomal recessive".to_string()]);
    assert_eq!((c[1].reliability, c[1].matches.is_none()), (None, true));

    // HPO: the disease of the finding by both its codes, each sign with its evidence code.
    let h = r.hpo.as_ref().unwrap();
    assert_eq!(h.translation.as_deref(), Some("hpo_es"));
    assert_eq!(h.release.as_deref(), Some("2099-01-02"));
    let cf = h.genes.iter().find(|g| g.symbol == "CFTR").unwrap();
    let evidence = |term: &str| cf.diseases.iter().flat_map(|d| &d.annotations).find(|a| a.term == term).unwrap().evidence.clone();
    assert_eq!([evidence("HP:0006528"), evidence("HP:0002110"), evidence("HP:0012236")], ["PCS", "TAS", "IEA"]);
    assert_eq!(cf.diseases.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["OMIM:219700", "ORPHA:586"]);
    assert_eq!(cf.more, 0);
    // Official translation, with the English kept; untranslated names stay in English.
    let t = &h.terms["HP:0006528"];
    assert_eq!((t.name.as_str(), t.en.as_deref(), t.system.as_deref()), ("Enfermedad pulmonar crónica", Some("Chronic lung disease"), Some("HP:0002086")));
    assert_eq!(h.terms["HP:0002110"].en, None);
    assert!(h.terms.contains_key("HP:0002086") && h.terms.contains_key("HP:0040281"));
    // BRCA1: its finding has no code HPO knows, but HPO has a disease of the gene with its
    // name; the other disease of the gene, which no result names, is only counted.
    let b = h.genes.iter().find(|g| g.symbol == "BRCA1").unwrap();
    assert_eq!((b.diseases.len(), b.diseases[0].id.as_str(), b.more), (1, "OMIM:999999", 1));
    assert_eq!(b.diseases[0].name.en, "Hereditary cancer");
    assert_eq!(b.diseases[0].annotations[0].sex.as_deref(), Some("female"));
}
