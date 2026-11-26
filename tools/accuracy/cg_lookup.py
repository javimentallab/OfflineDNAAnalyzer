"""Genotypes of a Complete Genomics whole genome (var-*.tsv.bz2, NCBI build 37) at given
positions: the truth for a chip file of the same person.

The var file lists the whole genome as intervals per allele (0-based, half open): `ref`
(the reference), `snp`/`sub` (with the sequence), `del`, `ins`, `no-call*` / `no-ref` (not
read). For each position the two alleles come out as a base, `-` (deleted), `?` (not read) or
`*` (inside a longer change). VQLOW calls are marked.

Uso (como módulo): lookup(var_path, {(chrom, pos37), ...}) -> {(chrom, pos37): (a1, a2, low, ploidy)}
where `ref` alleles come out as `=` (the caller knows the reference base).
"""
import bz2
import bisect

CHROMS = {f"chr{i}": i for i in range(1, 23)} | {"chrX": 23, "chrY": 24, "chrM": 25}


def lookup(var_path, wanted):
    by_chrom = {}
    for c, p in wanted:
        by_chrom.setdefault(c, []).append(p)
    for v in by_chrom.values():
        v.sort()
    out = {}
    # locus -> list of (allele index, begin, end, type, ref, seq, quality)
    cur_locus, rows = None, []

    def flush():
        if not rows:
            return
        chrom = CHROMS.get(rows[0][1])
        ps = by_chrom.get(chrom)
        if not ps:
            return
        begin = min(r[2] for r in rows)
        end = max(r[3] for r in rows)
        i = bisect.bisect_right(ps, begin)  # 1-based pos > begin  <=> 0-based >= begin
        ploidy = rows[0][0]
        while i < len(ps) and ps[i] <= end:
            p0 = ps[i] - 1
            alleles, low = {}, False
            for (pl, _c, b, e, t, ref, seq, q, al) in rows:
                if not (b <= p0 < e) and not (b == e == p0):
                    continue
                if b == e:  # insertion before this base: the base itself is untouched
                    continue
                if t == "ref":
                    a = "="
                elif t in ("snp", "sub") and len(seq) == len(ref) and seq != "?":
                    a = seq[p0 - b]
                elif t == "del" or (t == "sub" and seq == ""):
                    a = "-"
                elif t.startswith("no-call") or t == "no-ref" or seq == "?" or "?" in seq:
                    a = "?"
                else:
                    a = "*"
                if q == "VQLOW":
                    low = True
                for k in ([1, 2] if al == "all" else [int(al)] if al.isdigit() else [1]):
                    alleles[k] = a
            if ploidy == 1:
                out[(chrom, ps[i])] = (alleles.get(1, "?"), "", low, 1)
            else:
                out[(chrom, ps[i])] = (alleles.get(1, "?"), alleles.get(2, "?"), low, 2)
            i += 1

    with bz2.open(var_path, "rt", encoding="ascii", errors="replace") as f:
        for line in f:
            if not line or line[0] in "#>\n":
                continue
            c = line.rstrip("\n").split("\t")
            if len(c) < 9:
                continue
            locus = c[0]
            if locus != cur_locus:
                flush()
                cur_locus, rows = locus, []
            ref = "" if c[7] == "=" else c[7]
            seq = c[8]
            q = c[11] if len(c) > 11 else ""
            rows.append((int(c[1]), c[3], int(c[4]), int(c[5]), c[6], ref, seq, q, c[2]))
        flush()
    return out
