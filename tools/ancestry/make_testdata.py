"""Small public test data for the ancestry section: chromosome 22 pieces of HGDP and SGDP,
downloaded with HTTP ranges (the whole files are 6 and 3 GB).

python -I make_testdata.py <testdata/public/ancestry> <first MB of the HGDP statphase VCF>

Expects in <dir>/hgdp the tabix index `statphase.tbi` and in <dir>/sgdp `full.bim.zip`
(the 200 MB variant list), both downloaded beforehand.
"""
import gzip
import io
import os
import struct
import sys
import urllib.request
import zipfile
import zlib

UA = {"User-Agent": "Mozilla/5.0"}
HGDP = "https://ngs.sanger.ac.uk/production/hgdp/hgdp_wgs.20190516/statphase/hgdp_wgs.20190516.statphase.autosomes.vcf.gz"
SGDP = "https://sharehost.hms.harvard.edu/genetics/reich_lab/sgdp/"


def get(url, start=None, end=None):
    h = dict(UA)
    if start is not None:
        h["Range"] = f"bytes={start}-{end}"
    with urllib.request.urlopen(urllib.request.Request(url, headers=h), timeout=600) as r:
        return r.read()


def bgzf_blocks(data):
    """Decompress the complete BGZF blocks; stops at a truncated one."""
    out = []
    pos = 0
    while pos + 18 <= len(data):
        if data[pos : pos + 4] != b"\x1f\x8b\x08\x04":
            break
        xlen = struct.unpack("<H", data[pos + 10 : pos + 12])[0]
        bsize = None
        x = pos + 12
        while x < pos + 12 + xlen:
            si1, si2, slen = data[x], data[x + 1], struct.unpack("<H", data[x + 2 : x + 4])[0]
            if si1 == 66 and si2 == 67:
                bsize = struct.unpack("<H", data[x + 4 : x + 6])[0] + 1
            x += 4 + slen
        if bsize is None or pos + bsize > len(data):
            break
        out.append(zlib.decompress(data[pos + 12 + xlen : pos + bsize - 8], -15))
        pos += bsize
    return b"".join(out)


def tbi_offset(tbi_path, name):
    """Virtual offset of the first record of `name` in a tabix index: (block, inside it)."""
    raw = gzip.decompress(open(tbi_path, "rb").read())
    assert raw[:4] == b"TBI\x01"
    n_ref, _fmt, _cs, _cb, _ce, _meta, _skip, l_nm = struct.unpack("<8i", raw[4:36])
    names = raw[36 : 36 + l_nm].split(b"\x00")[:n_ref]
    p = 36 + l_nm
    for r in range(n_ref):
        (n_bin,) = struct.unpack("<i", raw[p : p + 4])
        p += 4
        for _ in range(n_bin):
            _bin, n_chunk = struct.unpack("<Ii", raw[p : p + 8])
            p += 8 + 16 * n_chunk
        (n_intv,) = struct.unpack("<i", raw[p : p + 4])
        ioff = struct.unpack(f"<{n_intv}Q", raw[p + 4 : p + 4 + 8 * n_intv])
        p += 4 + 8 * n_intv
        if names[r].decode() == name:
            v = min(x for x in ioff if x > 0)
            return v >> 16, v & 0xFFFF
    raise SystemExit(f"{name} not in index")


def hgdp(dest, head_gz, mb=14):
    header = []
    data = open(head_gz, "rb").read()
    for line in bgzf_blocks(data).split(b"\n"):
        if not line.startswith(b"#"):
            break
        header.append(line)
    coff, uoff = tbi_offset(os.path.join(dest, "statphase.tbi"), "chr22")
    text = bgzf_blocks(get(HGDP, coff, coff + mb * 1_000_000))[uoff:]
    lines = [l for l in text.split(b"\n")[:-1] if l.startswith(b"chr22\t")]
    path = os.path.join(dest, "chr22.vcf.gz")
    # Written aside and renamed: a run stopped half-way leaves the old file whole.
    with gzip.open(path + ".tmp", "wb") as out:
        out.write(b"\n".join(header) + b"\n")
        out.write(b"\n".join(lines) + b"\n")
    os.replace(path + ".tmp", path)
    meta = get("https://ngs.sanger.ac.uk/production/hgdp/hgdp_wgs.20190516/metadata/hgdp_wgs.20190516.metadata.txt")
    open(os.path.join(dest, "metadata.txt"), "wb").write(meta)
    chain = get("https://hgdownload.soe.ucsc.edu/goldenPath/hg38/liftOver/hg38ToHg19.over.chain.gz")
    open(os.path.join(dest, "hg38ToHg19.over.chain.gz"), "wb").write(chain)
    print("HGDP chr22 lines", len(lines), lines[0][:24], lines[-1][:24])


def sgdp(dest, n_keep=200_000):
    z = zipfile.ZipFile(os.path.join(dest, "full.bim.zip"))
    first = None
    kept = []
    with z.open(z.namelist()[0]) as f:
        for i, line in enumerate(io.TextIOWrapper(f)):
            if line.split()[0] == "22":
                if first is None:
                    first = i
                kept.append(line)
                if len(kept) >= n_keep:
                    break
            elif first is not None:
                break
    fam = get(SGDP + "variant_set/cteam_extended.v4.maf0.1perc.fam")
    open(os.path.join(dest, "x.fam"), "wb").write(fam)
    per = (len(fam.decode().splitlines()) + 3) // 4
    start = 3 + per * first
    body = get(SGDP + "variant_set/cteam_extended.v4.maf0.1perc.bed", start, start + per * len(kept) - 1)
    assert len(body) == per * len(kept), (len(body), per * len(kept))
    open(os.path.join(dest, "chr22.bed"), "wb").write(b"\x6c\x1b\x01" + body)
    with zipfile.ZipFile(os.path.join(dest, "chr22.bim.zip"), "w", zipfile.ZIP_DEFLATED) as out:
        out.writestr("chr22.bim", "".join(kept))
    meta = get(SGDP + "SGDP_metadata.279public.21signedLetter.44Fan.samples.txt")
    open(os.path.join(dest, "metadata.txt"), "wb").write(meta)
    print("SGDP chr22 SNPs", len(kept), "from row", first, kept[0].split()[3], kept[-1].split()[3])


if __name__ == "__main__":
    root, head = sys.argv[1], sys.argv[2]
    # Optional third argument: only HGDP, with that many MB of chromosome 22.
    if len(sys.argv) > 3:
        hgdp(os.path.join(root, "hgdp"), head, int(sys.argv[3]))
    else:
        sgdp(os.path.join(root, "sgdp"))
        hgdp(os.path.join(root, "hgdp"), head)
