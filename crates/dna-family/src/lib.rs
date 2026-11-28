//! Family and partner: analyses that need several files at once, all of them on this computer.
//!
//! - Carrier compatibility of a couple (`carriers`): genes of recessive diseases (autosomal or
//!   X-linked) where both carry a disease variant, and what that means for each child.
//! - Your two copies separated with the files of your parents (`phase`): which allele came from
//!   each side, chromosome by chromosome, and from which parent each of your disease variants.
//! - DNA shared among several relatives (`shared`): the segments each pair shares, the
//!   relationship that fits them (as in Extras), the side of the family of each segment you
//!   share, and triangulation (segments shared by three people at once).
//!
//! Not a diagnosis: every result says how far it can be trusted.

pub mod align;
pub mod carriers;
pub mod phase;
pub mod shared;

use dna_core::{Build, Genome, Sex};
use dna_db::genetic_map::GeneticMap;
use dna_db::Store;
use dna_extras::place::{self, Placed};
use serde::{Deserialize, Serialize};

/// Who a loaded file belongs to, as the person says.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Partner,
    Father,
    Mother,
    Sibling,
    Child,
    Other,
}

/// A file loaded besides yours.
pub struct Member<'a> {
    pub id: u32,
    pub label: String,
    pub role: Role,
    pub genome: &'a Genome,
}

#[derive(Clone, Debug, Serialize)]
pub struct PersonInfo {
    /// 0 is you.
    pub id: u32,
    pub label: String,
    /// None for you.
    pub role: Option<Role>,
    pub sex: Sex,
    pub build: Build,
    pub chip: bool,
    /// Single-base positions read (deduced ones never count).
    pub markers: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct BaseUse {
    pub id: String,
    pub version: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct FamilyReport {
    pub people: Vec<PersonInfo>,
    /// One per file marked as partner.
    pub carriers: Vec<carriers::CoupleReport>,
    /// ClinVar is not installed: no carrier comparison nor origin of your variants.
    pub clinvar_missing: bool,
    /// With the file of a parent or both.
    pub phase: Option<phase::PhaseReport>,
    pub pairs: Vec<shared::Pair>,
    pub triangles: Vec<shared::Triangle>,
    /// Side of the family of the segments you share with each relative (needs `phase`).
    pub sides: Vec<shared::SegmentSide>,
    pub bases_used: Vec<BaseUse>,
    pub map_real: bool,
    pub on_grch37: bool,
    /// Positions of your file deduced by imputation (they count only for the carriers).
    pub imputed_positions: u64,
}

/// `you`: your file as read; `you_imputed`: the same with deduced positions, when analysed
/// with imputation (only the carrier comparison uses it; the rest compares what was read).
pub fn analyse(you: &Genome, you_imputed: Option<&Genome>, others: &[Member], store: &Store, lang: &str) -> FamilyReport {
    let map = GeneticMap::from_store(store);
    // Every file placed together: a whole genome in VCF gets the reference where it lists
    // nothing and another file lists something (`place::place_all`).
    let genomes: Vec<&Genome> = std::iter::once(you).chain(others.iter().map(|m| m.genome)).collect();
    let mut placed = place::place_all(&genomes, store);
    let placed_you = placed.remove(0);
    let mut people = vec![PersonInfo {
        id: 0,
        label: String::new(),
        role: None,
        sex: you.sex,
        build: you.build,
        chip: you.format.is_chip(),
        markers: placed_you.markers.len() as u64 - placed_you.assumed,
    }];
    for (m, p) in others.iter().zip(&placed) {
        people.push(PersonInfo {
            id: m.id,
            label: m.label.clone(),
            role: Some(m.role),
            sex: m.genome.sex,
            build: m.genome.build,
            chip: m.genome.format.is_chip(),
            markers: p.markers.len() as u64 - p.assumed,
        });
    }

    // Your disease variants and your partner's (Health's ClinVar matching).
    let partners: Vec<&Member> = others.iter().filter(|m| m.role == Role::Partner).collect();
    let mut wanted: Vec<&Genome> = vec![you_imputed.unwrap_or(you)];
    wanted.extend(partners.iter().map(|m| m.genome));
    let found = dna_health::disease_variants::disease_variants(&wanted, store, lang).ok();
    let clinvar_missing = found.is_none();
    let mut carriers_out = Vec::new();
    let mut yours = None;
    if let Some(mut found) = found {
        let mine = found.remove(0);
        for (m, theirs) in partners.iter().zip(found) {
            carriers_out.push(carriers::compare(m.id, you.sex, m.genome.sex, &mine, &theirs));
        }
        yours = Some(mine);
    }

    // Your two copies, with the files of your parents.
    let aligned: Vec<align::Aligned> = others
        .iter()
        .zip(&placed)
        .map(|(m, p)| align::align(&placed_you, p, same_build(you, &placed_you, m.genome, p), you.format == m.genome.format))
        .collect();
    // Files marked as father and mother, checked by their sex (exchanged when both are the
    // wrong way round).
    let marked = |role: Role| others.iter().position(|m| m.role == role).map(|i| (i, others[i].genome.sex));
    let (father, mother, role_reasons) = phase::check_roles(marked(Role::Father), marked(Role::Mother));
    let you_male = you.sex == Sex::Male;
    let phased = (father.is_some() || mother.is_some()).then(|| {
        phase::phase(
            &placed_you,
            father.map(|i| &aligned[i]),
            mother.map(|i| &aligned[i]),
            you_male,
            &map,
        )
    });

    // Every pair, the triangles and the sides.
    let all: Vec<(u32, &Genome, &Placed)> = std::iter::once((0u32, you, &placed_you))
        .chain(others.iter().zip(&placed).map(|(m, p)| (m.id, m.genome, p)))
        .collect();
    let pairs = shared::pairs(&all, &map, store);
    let triangles = shared::triangulate(&pairs, &map);
    let mut sides = Vec::new();
    let mut phase_report = None;
    if let Some(ph) = phased {
        let skip: Vec<u32> = [father, mother].iter().flatten().map(|&i| others[i].id).collect();
        for (k, m) in others.iter().enumerate() {
            if skip.contains(&m.id) {
                continue;
            }
            if let Some(pair) = pairs.iter().find(|p| p.a == 0 && p.b == m.id)
                && let Some(k_rep) = &pair.kinship
            {
                sides.extend(shared::sides(m.id, k_rep, &placed_you, &aligned[k], &ph.alleles, &map));
            }
        }
        let origins = yours.as_ref().map(|y| {
            phase::origins(
                &y.findings,
                y.db_build,
                father.map(|i| others[i].genome),
                mother.map(|i| others[i].genome),
                you_male,
                store,
            )
        });
        let mut r = ph.report;
        r.father = father.map(|i| others[i].id);
        r.mother = mother.map(|i| others[i].id);
        r.origins = origins.unwrap_or_default();
        r.parents_confirmed = [father, mother]
            .iter()
            .flatten()
            .map(|&i| {
                let id = others[i].id;
                let ok = pairs.iter().find(|p| p.a == 0 && p.b == id).and_then(|p| p.kinship.as_ref()).map(|k| k.relationship == dna_extras::kinship::Relationship::ParentChild);
                (id, ok)
            })
            .collect();
        phase::downgrade_unconfirmed(&mut r);
        phase::apply_roles(&mut r, &role_reasons);
        // A variant of yours your parents do not have weakens the carrier comparison too (only
        // when the files marked as parents look like your parents').
        if !r.parents_confirmed.iter().any(|(_, ok)| *ok == Some(false)) {
            for c in &mut carriers_out {
                carriers::apply_origins(c, &r.origins);
            }
        }
        phase_report = Some(r);
    }

    let mut used: Vec<String> = Vec::new();
    if let Some(y) = &yours {
        used.push(y.clinvar_source.to_string());
        used.extend(["clingen_validity".to_string(), "gencc".to_string(), format!("orphanet_{lang}"), "gnomad_exomes".into()]);
    }
    used.extend(["genetic_map".to_string(), "thousand_genomes".to_string()]);
    for g in std::iter::once(you).chain(others.iter().map(|m| m.genome)) {
        match g.build {
            Build::GRCh36 => used.push("liftover_grch36".into()),
            Build::GRCh38 => used.push("liftover_grch38".into()),
            _ => {}
        }
    }
    if you_imputed.is_some() {
        used.push("imputation_panel".into());
    }
    used.sort();
    used.dedup();
    let bases_used = used
        .into_iter()
        .filter(|id| store.is_current(id))
        .map(|id| BaseUse { version: store.installed(&id).map(|i| i.version).unwrap_or_default(), id })
        .collect();
    FamilyReport {
        people,
        carriers: carriers_out,
        clinvar_missing,
        phase: phase_report,
        pairs,
        triangles,
        sides,
        bases_used,
        map_real: map.real,
        on_grch37: placed_you.on_grch37,
        imputed_positions: you_imputed.map(|g| g.imputed_count() as u64).unwrap_or(0),
    }
}

/// Positions of the two files can be compared: both moved to GRCh37, or both on the same build.
pub fn same_build(a: &Genome, pa: &Placed, b: &Genome, pb: &Placed) -> bool {
    pa.on_grch37 == pb.on_grch37 && (pa.on_grch37 || a.build == b.build)
}

/// Your two copies as a table: chromosome, position (GRCh37 when the file could be placed
/// there), the allele from your father and the one from your mother. Only positions where
/// both are known.
pub fn phased_table(you: &Genome, father: Option<&Genome>, mother: Option<&Genome>, store: &Store) -> Vec<(String, u32, char, char)> {
    let map = GeneticMap::from_store(store);
    // The same check of the files' sex as `analyse`: exchanged when both are the wrong way round.
    let given = [father, mother];
    let (f, m, _) = phase::check_roles(father.map(|g| (0, g.sex)), mother.map(|g| (1, g.sex)));
    let (father, mother) = (f.and_then(|i| given[i]), m.and_then(|i| given[i]));
    let genomes: Vec<&Genome> = std::iter::once(you).chain(father).chain(mother).collect();
    let mut placed = place::place_all(&genomes, store).into_iter();
    let pyou = placed.next().expect("your file");
    let mut al = |g: &Genome| {
        let p = placed.next().expect("a parent's file");
        align::align(&pyou, &p, same_build(you, &pyou, g, &p), you.format == g.format)
    };
    let fa = father.map(&mut al);
    let ma = mother.map(&mut al);
    let ph = phase::phase(&pyou, fa.as_ref(), ma.as_ref(), you.sex == Sex::Male, &map);
    let base = |c: u8| ['A', 'C', 'G', 'T'][c as usize];
    pyou.markers
        .iter()
        .zip(&ph.alleles)
        .filter_map(|(m, a)| a.map(|(p, q)| (dna_extras::chrom_label(m.chrom), m.pos, base(p), base(q))))
        .collect()
}
