"""Builds crates/dna-pgxseq/data/d6d7.tsv: where the paralogs CYP2D6 and CYP2D7 differ by a
single base, from the public reference genome (UCSC hg38 and hg19 chr22, FASTA gzip).

    python -I d6d7_table.py hg38_chr22.fa.gz hg19_chr22.fa.gz out.tsv

Own implementation: a banded global alignment of the CYP2D6 gene body (plus strand) against
the stretch of CYP2D7 that starts at its homologous 3' end (found with an ungapped k-mer
diagonal: 2D6 42126499 pairs with 2D7 42140203 on hg38). Lines of the output:
  #shift  build  shift_2D6  shift_2D7   add to the hg38 position to get the position in that build
  #piece  build  gene  start  end  shift   where the shift of that build is exactly `shift` (hg38
          positions; GRCh37 has small indels against GRCh38 inside CYP2D7, so one constant does
          not fit the whole gene: `#shift` gives the one that places most S sites of CYP2D7)
  #d6 / #d7  start and end of each gene body (hg38)
  S  pos6 base6 pos7 base7   single-base difference in a clean stretch (plus strand)
  A  start6 end6 start7 end7 ungapped homologous segment (depths of both genes are summed there)

The GRCh37 shifts come from 24-mers of hg38 found once, and only once, in a window of hg19
around the shift of CYP2D6: the two genes are 97 % alike, so a search in the whole chromosome
finds CYP2D6 for CYP2D7.
"""
import gzip
import sys

K = 24          # length of the anchors used to find the GRCh37 shift
WINDOW = 5_000  # how far from the expected place an anchor is looked for (CYP2D6 is 14 kb away)


def read(fn):
    return ''.join(l.strip().upper() for l in gzip.open(fn, 'rt', encoding='ascii') if not l.startswith('>'))


def pieces(g38, g19, lo, hi, guess):
    """Stretches of hg38 [lo, hi] (1-based) with one exact shift to hg19, as (start, end, shift),
    end to end over [lo, hi]. Each position starts an anchor of K bases; an anchor counts only
    when it is found exactly once within WINDOW of `guess`."""
    wlo = max(0, lo - 1 + guess - WINDOW)
    w = g19[wlo:hi + guess + WINDOW + K]
    found = []
    for p in range(lo, hi + 1):
        q = g38[p - 1:p - 1 + K]
        if 'N' in q:
            continue
        i = w.find(q)
        if i < 0 or w.find(q, i + 1) >= 0:
            continue
        found.append((p, wlo + i + 1 - p))
    runs = []
    for p, s in found:
        if runs and runs[-1][2] == s:
            runs[-1][1] = p
        else:
            runs.append([p, p, s])
    # A run of a few anchors with another shift is a repeat inside the window, not an indel.
    runs = [r for r in runs if r[1] - r[0] + 1 >= K]
    merged = []
    for r in runs:
        if merged and merged[-1][2] == r[2]:
            merged[-1][1] = r[1]
        else:
            merged.append(r)
    assert merged, "no anchor found in hg19"
    merged[0][0] = lo
    for a, b in zip(merged, merged[1:]):
        assert b[0] > a[1], "overlapping shifts"
        # The last anchor of `a` covers up to a[1] + K - 1: the indel lies after it.
        a[1] = max(a[1], min(b[0] - 1, (a[1] + K - 1 + b[0]) // 2))
        b[0] = a[1] + 1
    merged[-1][1] = hi
    return [tuple(r) for r in merged]


def shift_at(ps, p):
    return next(s for a, b, s in ps if a <= p <= b)


def nw(a, b, band=1700):
    """Global alignment of a against b, free end gap in b. Match +2, mismatch -2, gap -6."""
    n = len(a)
    H = [dict() for _ in range(n + 1)]
    T = [dict() for _ in range(n + 1)]
    for i in range(n + 1):
        for j in range(max(0, i - band), min(len(b), i + band) + 1):
            if i == 0 and j == 0:
                H[0][0] = 0
                T[0][0] = 0
                continue
            best, t = -10**9, 0
            if i > 0 and j > 0 and (j - 1) in H[i - 1]:
                v = H[i - 1][j - 1] + (2 if a[i - 1] == b[j - 1] else -2)
                if v > best:
                    best, t = v, 1
            if i > 0 and j in H[i - 1]:
                v = H[i - 1][j] - 6
                if v > best:
                    best, t = v, 2
            if j > 0 and (j - 1) in H[i]:
                v = H[i][j - 1] - 6
                if v > best:
                    best, t = v, 3
            H[i][j] = best
            T[i][j] = t
    i = n
    j = max(H[n], key=lambda x: H[n][x])
    cols = []
    while i > 0 or j > 0:
        t = T[i][j]
        if t == 1:
            cols.append((i - 1, j - 1)); i -= 1; j -= 1
        elif t == 2:
            cols.append((i - 1, None)); i -= 1
        else:
            cols.append((None, j - 1)); j -= 1
    return cols[::-1]


def main():
    f38, f19, out = sys.argv[1:4]
    g38 = read(f38)
    g19 = read(f19)
    s6, e6 = 42126499, 42130810          # CYP2D6 body, hg38, 1-based
    s7 = 42140203                          # CYP2D7 homologous 3' end
    a = g38[s6 - 1:e6]
    b = g38[s7 - 1:s7 - 1 + len(a) + 1800]
    shift6 = 396002                        # CYP2D6 starts at 42522501 on hg19
    cols = nw(a, b)
    last7 = max(j for i, j in cols if j is not None)
    e7 = s7 + last7
    # The program reads each gene 300 bases beyond its ends.
    pc6 = pieces(g38, g19, s6 - 300, e6 + 300, shift6)
    assert len(pc6) == 1 and pc6[0][2] == shift6, f"CYP2D6 does not move by {shift6} on hg19: {pc6}"
    pc7 = pieces(g38, g19, s7 - 300, e7 + 300, shift6)
    lines = ["# CYP2D6 and CYP2D7 on hg38 (plus strand, 1-based); see tools/pgx/d6d7_table.py",
             "",  # #shift, once the S sites are known
             f"#d6\t{s6}\t{e6}", f"#d7\t{s7}\t{e7}"]
    for gene, ps in (("d6", pc6), ("d7", pc7)):
        lines += [f"#piece\tGRCh37\t{gene}\t{lo}\t{hi}\t{s}" for lo, hi, s in ps]
    ndiff = 0
    sites7 = []
    # The 3' end (exon 9 and its flank) aligns without gaps but with dense differences, which a
    # global alignment turns into gaps: compare it base by base.
    END9 = 42126700
    for p in range(s6, END9):
        x, y = g38[p - 1], g38[p - 1 + (s7 - s6)]
        if x != y and x in 'ACGT' and y in 'ACGT':
            lines.append(f"S	{p}	{x}	{p + (s7 - s6)}	{y}")
            sites7.append(p + (s7 - s6))
            ndiff += 1
    for k, (i, j) in enumerate(cols):
        if i is None or j is None or s6 + i < END9:
            continue
        if a[i] != b[j] and a[i] in 'ACGT' and b[j] in 'ACGT':
            win = cols[max(0, k - 4):k + 5]
            if len(win) == 9 and all(x is not None and y is not None for x, y in win):
                lines.append(f"S\t{s6 + i}\t{a[i]}\t{s7 + j}\t{b[j]}")
                sites7.append(s7 + j)
                ndiff += 1
    segs = []
    cur = None
    for i, j in cols:
        if i is not None and j is not None:
            p6, p7 = s6 + i, s7 + j
            if cur and p6 == cur[1] + 1 and p7 == cur[3] + 1:
                cur[1], cur[3] = p6, p7
            else:
                cur = [p6, p6, p7, p7]
                segs.append(cur)
    segs = [s for s in segs if s[1] - s[0] + 1 >= 25 and s[0] >= END9]
    segs.insert(0, [s6, END9 - 1, s7, s7 + (END9 - 1 - s6)])
    for s in segs:
        lines.append("A\t%d\t%d\t%d\t%d" % tuple(s))
    # One shift for all of CYP2D7: the one of the piece that holds most of its S sites.
    by_shift = {}
    for q in sites7:
        s = shift_at(pc7, q)
        by_shift[s] = by_shift.get(s, 0) + 1
    shift7 = max(by_shift, key=by_shift.get)
    lines[1] = f"#shift\tGRCh37\t{shift6}\t{shift7}"
    # Inside each piece the bases of both builds agree but for a few differences of the
    # references: an exact place, checked base by base, not a k-mer that happens to match.
    for gene, ps in (("CYP2D6", pc6), ("CYP2D7", pc7)):
        for lo, hi, s in ps:
            diff = sum(g38[p - 1] != g19[p - 1 + s] for p in range(lo, hi + 1))
            assert diff <= 0.02 * (hi - lo + 1), f"{gene} {lo}-{hi} +{s}: {diff} bases differ"
    print(f"GRCh37: CYP2D6 +{shift6}, CYP2D7 +{shift7} (hg19 {s7 + shift7}-{e7 + shift7});",
          by_shift[shift7], 'of', len(sites7), 'S sites of CYP2D7 at that shift; pieces of CYP2D7:', pc7)
    open(out, 'w', newline='\n', encoding='utf-8').write('\n'.join(lines) + '\n')
    print(ndiff, 'differences,', sum(s[1] - s[0] + 1 for s in segs), 'aligned columns,', len(segs), 'segments')


if __name__ == "__main__":
    main()
