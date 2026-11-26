"""Builds crates/dna-pgxseq/data/d6d7.tsv: where the paralogs CYP2D6 and CYP2D7 differ by a
single base, from the public reference genome (UCSC hg38 and hg19 chr22, FASTA gzip).

    python -I d6d7_table.py hg38_chr22.fa.gz hg19_chr22.fa.gz out.tsv

Own implementation: a banded global alignment of the CYP2D6 gene body (plus strand) against
the stretch of CYP2D7 that starts at its homologous 3' end (found with an ungapped k-mer
diagonal: 2D6 42126499 pairs with 2D7 42140203 on hg38). Lines of the output:
  #shift  build  shift_2D6  shift_2D7   add to the hg38 position to get the position in that build
  #d6 / #d7  start and end of each gene body (hg38)
  S  pos6 base6 pos7 base7   single-base difference in a clean stretch (plus strand)
  A  start6 end6 start7 end7 ungapped homologous segment (depths of both genes are summed there)
"""
import gzip
import sys


def read(fn):
    return ''.join(l.strip().upper() for l in gzip.open(fn, 'rt', encoding='ascii') if not l.startswith('>'))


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
    shift6 = 396002
    a19 = g19[s6 - 1 + shift6:e6 + shift6]
    bad6 = {i for i in range(len(a)) if a[i] != a19[i]}
    shift7 = None
    for k in range(200, 3000, 150):
        p19 = g19.find(b[k:k + 40])
        if p19 >= 0:
            shift7 = (p19 + 1) - (s7 + k)
            break
    assert shift7 is not None, "CYP2D7 not found in hg19"
    b19 = g19[s7 - 1 + shift7:s7 - 1 + shift7 + len(b)]
    bad7 = {j for j in range(len(b)) if b[j] != b19[j]}
    cols = nw(a, b)
    last7 = max(j for i, j in cols if j is not None)
    lines = ["# CYP2D6 and CYP2D7 on hg38 (plus strand, 1-based); see tools/pgx/d6d7_table.py",
             f"#shift\tGRCh37\t{shift6}\t{shift7}",
             f"#d6\t{s6}\t{e6}", f"#d7\t{s7}\t{s7 + last7}"]
    ndiff = 0
    # The 3' end (exon 9 and its flank) aligns without gaps but with dense differences, which a
    # global alignment turns into gaps: compare it base by base.
    END9 = 42126700
    for p in range(s6, END9):
        x, y = g38[p - 1], g38[p - 1 + (s7 - s6)]
        if x != y and x in 'ACGT' and y in 'ACGT':
            lines.append(f"S	{p}	{x}	{p + (s7 - s6)}	{y}")
            ndiff += 1
    for k, (i, j) in enumerate(cols):
        if i is None or j is None or s6 + i < END9:
            continue
        if a[i] != b[j] and a[i] in 'ACGT' and b[j] in 'ACGT':
            win = cols[max(0, k - 4):k + 5]
            if len(win) == 9 and all(x is not None and y is not None for x, y in win):
                lines.append(f"S\t{s6 + i}\t{a[i]}\t{s7 + j}\t{b[j]}")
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
    open(out, 'w', newline='\n', encoding='utf-8').write('\n'.join(lines) + '\n')
    print(ndiff, 'differences,', sum(s[1] - s[0] + 1 for s in segs), 'aligned columns,', len(segs), 'segments')


if __name__ == "__main__":
    main()
