//! Principal components of the AADR, computed once when it is imported, so that any genome
//! (yours or an ancient one) can be placed in the same space and compared by distance.
//!
//! * Reference people: present-day, both alleles called, at most `PER_GROUP` per group (so
//!   no population dominates), as in the "West Eurasian" and worldwide PCAs of the papers
//!   but with every present-day population of the 1240K set (Patterson et al. 2006, PLoS
//!   Genetics 2:e190).
//! * Positions for the components: one in `THIN` of the unambiguous autosomal ones with a
//!   reference frequency between 5 and 95 %, genotypes standardised by `sqrt(2p(1-p))`.
//! * The `K` leading components by subspace iteration on the people-by-people matrix; then
//!   weights for every usable position (the regression of the standardised genotypes on the
//!   components), so a genome read on any subset of positions is placed by least squares on
//!   the positions it has ("lsqproject" in smartpca). One-read (pseudo-haploid) genomes are
//!   placed with their read allele counted twice, as smartpca does.
//!
//! Files in the dataset folder: `pca.bin` (header `AADRPCA1`, K, positions, then per
//! position: 2p, 1/sd (0 = not used) and K weights, all f32 LE) and `coords.bin` (header
//! `AADRCRD1`, K, people, then per person: positions used (u32) and K coordinates).

use crate::aadr::{genotype, Snp};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

pub const K: usize = 20;
const PER_GROUP: usize = 20;
const THIN: usize = 6;
pub const PCA_FILE: &str = "pca.bin";
pub const COORDS_FILE: &str = "coords.bin";
const HEADER: u64 = 48;

/// Weights to place a genome among the components.
pub struct Pca {
    /// Per position: 2p (expected allele-1 copies) and 1/sd; 0 = position not used.
    pub mean: Vec<f32>,
    pub inv_sd: Vec<f32>,
    /// Per position, K weights.
    pub w: Vec<[f32; K]>,
}

/// Where a genome falls, and on how many positions.
#[derive(Clone, Copy, Debug)]
pub struct Coords {
    pub positions: u32,
    pub pc: [f32; K],
}

impl Pca {
    /// Place a genome: `(position index, allele-1 copies 0..=2)` pairs. Least squares on the
    /// positions given; the K × K matrix of the normal equations is summed over one position
    /// in `A_STRIDE` and scaled (it changes slowly; the right-hand side uses them all).
    pub fn place(&self, calls: impl Iterator<Item = (usize, u8)>) -> Coords {
        const A_STRIDE: u32 = 4;
        let mut a = [[0f64; K]; K];
        let mut b = [0f64; K];
        let mut n = 0u32;
        for (j, copies) in calls {
            let s = self.inv_sd[j];
            if s == 0.0 {
                continue;
            }
            let y = (copies as f32 - self.mean[j]) * s;
            let w = &self.w[j];
            for k in 0..K {
                b[k] += (w[k] * y) as f64;
            }
            if n % A_STRIDE == 0 {
                for k in 0..K {
                    let wk = w[k];
                    for l in 0..=k {
                        a[k][l] += (wk * w[l]) as f64;
                    }
                }
            }
            n += 1;
        }
        for (k, row) in a.iter_mut().enumerate() {
            for x in row.iter_mut() {
                *x *= A_STRIDE as f64;
            }
            // A component without weights (fewer reference people than components) stays 0.
            row[k] += 1e-6;
        }
        let mut pc = [0f32; K];
        if n as usize > K * 4 {
            if let Some(x) = solve(a, b) {
                for k in 0..K {
                    pc[k] = x[k] as f32;
                }
            }
        }
        Coords { positions: n, pc }
    }

    pub fn read(path: &Path) -> std::io::Result<Pca> {
        let bytes = std::fs::read(path)?;
        let bad = || std::io::Error::other("damaged PCA file");
        if bytes.len() < 20 || &bytes[..8] != b"AADRPCA1" {
            return Err(bad());
        }
        let k = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
        let n = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let rec = 4 * (2 + K);
        if k != K || bytes.len() != 16 + n * rec {
            return Err(bad());
        }
        let f = |b: &[u8]| f32::from_le_bytes(b.try_into().unwrap());
        let mut p = Pca { mean: Vec::with_capacity(n), inv_sd: Vec::with_capacity(n), w: Vec::with_capacity(n) };
        for r in bytes[16..].chunks_exact(rec) {
            p.mean.push(f(&r[0..4]));
            p.inv_sd.push(f(&r[4..8]));
            p.w.push(std::array::from_fn(|k| f(&r[8 + 4 * k..12 + 4 * k])));
        }
        Ok(p)
    }

    fn write(&self, path: &Path) -> std::io::Result<()> {
        let mut w = BufWriter::new(File::create(path)?);
        w.write_all(b"AADRPCA1")?;
        w.write_all(&(K as u32).to_le_bytes())?;
        w.write_all(&(self.mean.len() as u32).to_le_bytes())?;
        for j in 0..self.mean.len() {
            w.write_all(&self.mean[j].to_le_bytes())?;
            w.write_all(&self.inv_sd[j].to_le_bytes())?;
            for x in self.w[j] {
                w.write_all(&x.to_le_bytes())?;
            }
        }
        w.flush()
    }
}

pub fn read_coords(path: &Path) -> std::io::Result<Vec<Coords>> {
    let bytes = std::fs::read(path)?;
    let bad = || std::io::Error::other("damaged coordinates file");
    if bytes.len() < 16 || &bytes[..8] != b"AADRCRD1" {
        return Err(bad());
    }
    let k = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    let n = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let rec = 4 * (1 + K);
    if k != K || bytes.len() != 16 + n * rec {
        return Err(bad());
    }
    let f = |b: &[u8]| f32::from_le_bytes(b.try_into().unwrap());
    Ok(bytes[16..]
        .chunks_exact(rec)
        .map(|r| Coords { positions: u32::from_le_bytes(r[0..4].try_into().unwrap()), pc: std::array::from_fn(|k| f(&r[4 + 4 * k..8 + 4 * k])) })
        .collect())
}

/// Cholesky solve of a symmetric positive matrix given by its lower triangle.
fn solve(a: [[f64; K]; K], b: [f64; K]) -> Option<[f64; K]> {
    let mut l = [[0f64; K]; K];
    for i in 0..K {
        for j in 0..=i {
            let s: f64 = (0..j).map(|m| l[i][m] * l[j][m]).sum();
            if i == j {
                let d = a[i][i] - s;
                if d <= 1e-12 {
                    return None;
                }
                l[i][i] = d.sqrt();
            } else {
                l[i][j] = (a[i][j] - s) / l[j][j];
            }
        }
    }
    let mut y = [0f64; K];
    for i in 0..K {
        y[i] = (b[i] - (0..i).map(|m| l[i][m] * y[m]).sum::<f64>()) / l[i][i];
    }
    let mut x = [0f64; K];
    for i in (0..K).rev() {
        x[i] = (y[i] - (i + 1..K).map(|m| l[m][i] * x[m]).sum::<f64>()) / l[i][i];
    }
    Some(x)
}

fn read_record(f: &mut File, idx: usize, rl: usize, buf: &mut [u8]) -> std::io::Result<()> {
    f.seek(SeekFrom::Start(HEADER + (idx * rl) as u64))?;
    f.read_exact(buf)
}

/// Orthonormalise the columns (modified Gram-Schmidt); `q` is n × K, row-major.
fn orthonormalise(q: &mut [[f64; K]]) {
    for k in 0..K {
        for j in 0..k {
            let d: f64 = q.iter().map(|r| r[k] * r[j]).sum();
            for r in q.iter_mut() {
                r[k] -= d * r[j];
            }
        }
        let norm = q.iter().map(|r| r[k] * r[k]).sum::<f64>().sqrt().max(1e-300);
        for r in q.iter_mut() {
            r[k] /= norm;
        }
    }
}

/// Compute the components and every person's coordinates; write both files into `dir`.
/// `refs` are the reference people (record numbers), `diploid[i]` whether record `i` has
/// both alleles called. Progress counts records placed.
pub fn build(
    dir: &Path,
    geno: &Path,
    snps: &[Snp],
    people: usize,
    refs: &[usize],
    on_progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> std::io::Result<()> {
    // Threads look at this flag; only this thread asks `cancelled`.
    let stop = std::sync::atomic::AtomicBool::new(false);
    let m = snps.len();
    let rl = m.div_ceil(4);
    let usable: Vec<bool> = snps.iter().map(|s| (1..=22).contains(&s.chrom) && s.a1 < 4 && s.a2 < 4 && s.a1 + s.a2 != 3).collect();
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 16);

    // 1. Reference frequencies, and the references kept in memory (packed).
    let mut packed: Vec<Vec<u8>> = Vec::with_capacity(refs.len());
    let mut copies = vec![0u32; m];
    let mut seen = vec![0u32; m];
    {
        let mut f = File::open(geno)?;
        for &i in refs {
            let mut buf = vec![0u8; rl];
            read_record(&mut f, i, rl, &mut buf)?;
            for j in 0..m {
                let v = genotype(&buf, j);
                if v < 3 {
                    copies[j] += v as u32;
                    seen[j] += 1;
                }
            }
            packed.push(buf);
            if cancelled() {
                return Err(std::io::Error::other("cancelled"));
            }
        }
    }
    let n = packed.len();
    let mut mean = vec![0f32; m];
    let mut inv_sd = vec![0f32; m];
    for j in 0..m {
        if !usable[j] || (seen[j] as f64) < 0.9 * n as f64 {
            continue;
        }
        let p = copies[j] as f64 / (2.0 * seen[j] as f64);
        if !(0.01..=0.99).contains(&p) {
            continue;
        }
        mean[j] = (2.0 * p) as f32;
        inv_sd[j] = (1.0 / (2.0 * p * (1.0 - p)).sqrt()) as f32;
    }
    let pca_snps: Vec<usize> = (0..m)
        .filter(|&j| inv_sd[j] > 0.0 && j % THIN == 0)
        .filter(|&j| {
            let p = mean[j] / 2.0;
            (0.05..=0.95).contains(&p)
        })
        .collect();

    // 2. People-by-people matrix over the component positions, in chunks of positions.
    let mut c = vec![0f64; n * n];
    for chunk in pca_snps.chunks(4096) {
        let x: Vec<Vec<f32>> = packed
            .iter()
            .map(|rec| {
                chunk
                    .iter()
                    .map(|&j| {
                        let v = genotype(rec, j);
                        if v == 3 { 0.0 } else { (v as f32 - mean[j]) * inv_sd[j] }
                    })
                    .collect()
            })
            .collect();
        let rows: Vec<(usize, Vec<f64>)> = std::thread::scope(|s| {
            let x = &x;
            let hs: Vec<_> = (0..threads)
                .map(|t| {
                    s.spawn(move || {
                        let mut out = Vec::new();
                        let mut a = t;
                        while a < n {
                            let xa = &x[a];
                            let row: Vec<f64> = (0..=a).map(|b| xa.iter().zip(&x[b]).map(|(p, q)| p * q).sum::<f32>() as f64).collect();
                            out.push((a, row));
                            a += threads;
                        }
                        out
                    })
                })
                .collect();
            hs.into_iter().flat_map(|h| h.join().expect("PCA thread")).collect()
        });
        for (a, row) in rows {
            for (b, v) in row.into_iter().enumerate() {
                c[a * n + b] += v;
                if a != b {
                    c[b * n + a] += v;
                }
            }
        }
        if cancelled() {
            return Err(std::io::Error::other("cancelled"));
        }
    }

    // 3. Leading components by subspace iteration.
    let mut q: Vec<[f64; K]> = (0..n).map(|i| std::array::from_fn(|k| (((i * 7919 + k * 104729) % 1009) as f64 / 1009.0) - 0.5)).collect();
    orthonormalise(&mut q);
    let mut lambda = [0f64; K];
    for _ in 0..150 {
        let z: Vec<[f64; K]> = (0..n)
            .map(|a| {
                let row = &c[a * n..(a + 1) * n];
                let mut out = [0f64; K];
                for (b, &v) in row.iter().enumerate() {
                    for k in 0..K {
                        out[k] += v * q[b][k];
                    }
                }
                out
            })
            .collect();
        for k in 0..K {
            lambda[k] = (0..n).map(|a| z[a][k] * q[a][k]).sum();
        }
        q = z;
        orthonormalise(&mut q);
    }
    // Columns sorted by eigenvalue.
    let mut order: Vec<usize> = (0..K).collect();
    order.sort_by(|a, b| lambda[*b].total_cmp(&lambda[*a]));
    let u: Vec<[f64; K]> = q.iter().map(|r| std::array::from_fn(|k| r[order[k]])).collect();
    let sv: [f64; K] = std::array::from_fn(|k| lambda[order[k]].max(1e-12).sqrt());
    // Components beyond what the reference people can tell apart get no weight.
    let real: [bool; K] = std::array::from_fn(|k| lambda[order[k]] > 1e-6 * lambda[order[0]].max(1e-12));

    // 4. Weights of every usable position: W_j = U^T x_j / S. Each thread takes a run of
    // positions and goes through the reference people one after the other.
    let mut w = vec![[0f32; K]; m];
    std::thread::scope(|s| {
        let packed = &packed;
        let (u, mean, inv_sd) = (&u, &mean, &inv_sd);
        let part = m.div_ceil(threads);
        for (t, out) in w.chunks_mut(part).enumerate() {
            s.spawn(move || {
                let first = t * part;
                let mut acc = vec![[0f32; K]; out.len()];
                for (i, rec) in packed.iter().enumerate() {
                    let ui: [f32; K] = std::array::from_fn(|k| u[i][k] as f32);
                    for (o, a) in acc.iter_mut().enumerate() {
                        let j = first + o;
                        if inv_sd[j] == 0.0 {
                            continue;
                        }
                        let v = genotype(rec, j);
                        if v == 3 {
                            continue;
                        }
                        let x = (v as f32 - mean[j]) * inv_sd[j];
                        for k in 0..K {
                            a[k] += x * ui[k];
                        }
                    }
                }
                for (wj, a) in out.iter_mut().zip(&acc) {
                    *wj = std::array::from_fn(|k| if real[k] { (a[k] as f64 / sv[k]) as f32 } else { 0.0 });
                }
            });
        }
    });
    let pca = Pca { mean, inv_sd, w };
    pca.write(&dir.join(PCA_FILE))?;
    drop(packed);

    // 5. Every person, placed on the positions they have.
    let coords = std::sync::Mutex::new(vec![Coords { positions: 0, pc: [0.0; K] }; people]);
    let done = std::sync::atomic::AtomicU64::new(0);
    let failed = std::sync::Mutex::new(None);
    let chunk = people.div_ceil(threads).max(1);
    std::thread::scope(|s| {
        for t in 0..threads {
            let (pca, coords, done, failed, stop) = (&pca, &coords, &done, &failed, &stop);
            s.spawn(move || {
                let run = || -> std::io::Result<()> {
                    let mut f = BufReader::with_capacity(rl * 4, File::open(geno)?);
                    let start = t * chunk;
                    let end = ((t + 1) * chunk).min(people);
                    if start >= end {
                        return Ok(());
                    }
                    f.seek(SeekFrom::Start(HEADER + (start * rl) as u64))?;
                    let mut buf = vec![0u8; rl];
                    for i in start..end {
                        f.read_exact(&mut buf)?;
                        let c = pca.place((0..m).filter_map(|j| {
                            let v = genotype(&buf, j);
                            (v < 3).then_some((j, v))
                        }));
                        coords.lock().unwrap()[i] = c;
                        done.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if stop.load(std::sync::atomic::Ordering::Relaxed) {
                            return Ok(());
                        }
                    }
                    Ok(())
                };
                if let Err(e) = run() {
                    *failed.lock().unwrap() = Some(e);
                }
            });
        }
        // Report from this thread while the others work.
        loop {
            let d = done.load(std::sync::atomic::Ordering::Relaxed);
            on_progress(10 + d);
            if cancelled() {
                stop.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            if d as usize >= people || failed.lock().unwrap().is_some() || stop.load(std::sync::atomic::Ordering::Relaxed) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    });
    if let Some(e) = failed.into_inner().unwrap() {
        return Err(e);
    }
    if stop.into_inner() {
        return Err(std::io::Error::other("cancelled"));
    }
    let coords = coords.into_inner().unwrap();
    let mut w = BufWriter::new(File::create(dir.join(COORDS_FILE))?);
    w.write_all(b"AADRCRD1")?;
    w.write_all(&(K as u32).to_le_bytes())?;
    w.write_all(&(coords.len() as u32).to_le_bytes())?;
    for c in &coords {
        w.write_all(&c.positions.to_le_bytes())?;
        for x in c.pc {
            w.write_all(&x.to_le_bytes())?;
        }
    }
    w.flush()
}

/// The reference people for the components: present-day, both alleles called, good quality,
/// at most `PER_GROUP` per group.
pub fn reference_people(samples: &[crate::aadr::Sample]) -> Vec<usize> {
    let mut per: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut out = Vec::new();
    for (i, s) in samples.iter().enumerate() {
        let bad = s.assessment.to_ascii_lowercase();
        if !(s.best && s.present_day() && s.diploid) || bad.contains("critical") || bad.contains("fail") || bad.contains("questionable") {
            continue;
        }
        let l = s.group_id.to_ascii_lowercase();
        if l.contains("chimp") || l.contains("gorilla") || l.contains("href") || l.contains("ancestor") || l.contains("neanderthal") || l.contains("denisova") {
            continue;
        }
        let e = per.entry(s.group_id.as_str()).or_default();
        if *e < PER_GROUP {
            *e += 1;
            out.push(i);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cholesky() {
        let mut a = [[0f64; K]; K];
        let mut b = [0f64; K];
        for i in 0..K {
            a[i][i] = 2.0 + i as f64;
            if i > 0 {
                a[i][i - 1] = 0.5;
            }
            b[i] = 1.0;
        }
        let x = solve(a, b).unwrap();
        // A x = b with the full symmetric matrix.
        for i in 0..K {
            let mut s = a[i][i] * x[i];
            if i > 0 {
                s += 0.5 * x[i - 1];
            }
            if i + 1 < K {
                s += 0.5 * x[i + 1];
            }
            assert!((s - 1.0).abs() < 1e-9);
        }
    }
}
