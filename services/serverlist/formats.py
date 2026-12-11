#!/usr/bin/env python3
# Strict format checks for the files in a community package (community.py runs them on the
# server before listing). Each check reads only what it needs - headers, directories, lump and
# table entries - through seek+read on a file, never the whole file, and never decompresses
# anything. A file that doesn't check out raises FormatError with a plain reason.
#
# What's checked, per kind (the game folder path decides which):
#   .bsp  version 30; every lump inside the file and a whole number of records; counts within
#         the engine's own index types (16-bit node/leaf/clipnode/face/vertex indices...); every
#         index between lumps in range; embedded textures inside the textures lump, 16-aligned
#   .wad  WAD3; directory and every entry inside the file; known entry types, no compression;
#         texture entries' sizes and mip offsets inside the entry
#   .mdl  IDST version 10 (IDSQ for sequence group files); every table inside the file; bodypart
#         models, meshes, vertices and textures inside the file; sequence groups and events
#   .spr  IDSP version 2; palette; every frame (and frame group) inside the file
#   .wav  RIFF/WAVE, PCM 8/16-bit mono/stereo, fmt and data chunks inside the file
#   .mp3, .png, .jpg  the right signature; .bmp / .tga  header, size and pixel data inside
#   .nav  the nav magic and a version the game reads; .lsv  the bot brain's magic and version
#   .res .txt .ini .json .map  text without NUL bytes (JSON must parse)
# Limits are the engine's (index types, MAXSTUDIO*), kept wide enough for real maps: checked on
# every map, model, sprite, sound and texture of the installed CS 1.6, CZ and Half-Life, the
# downloads folder, our nav pack and real GameBanana packages without one false refusal
# (docs/COMMUNITY-SERVER.md, "Format checks").
import hashlib
import json
import re
import struct
import time

MAX_TRAILING = 1 << 20      # bytes after a file's last structure (padding some tools leave)
MAX_WAV_CHUNKS = 4096
MAX_PIXELS = 4096 * 4096    # the biggest picture looked at (RLE packets are walked one by one)
MAX_MESHES = 1 << 16        # meshes in a whole model

_deadline = None


class FormatError(Exception):
    pass


def set_deadline(t):
    """A time.monotonic() after which every check stops with "took too long" (None: no limit).
    The runner's CPU limit and the service's kill are the real limits; this is a third."""
    global _deadline
    _deadline = t


def tick():
    if _deadline is not None and time.monotonic() > _deadline:
        raise FormatError("it took too long to check")


class Reader:
    """Reads exact byte ranges of a file (seek + read), refusing anything outside it."""

    def __init__(self, f, size):
        self.f, self.size = f, size

    def at(self, off, n):
        tick()
        if off < 0 or n < 0 or off + n > self.size:
            raise FormatError("a part of it points past the end of the file")
        self.f.seek(off)
        b = self.f.read(n)
        if len(b) != n:
            raise FormatError("it ends early")
        return b

    def ints(self, off, fmt):
        return struct.unpack("<" + fmt, self.at(off, struct.calcsize("<" + fmt)))

    def inside(self, off, n, what):
        if off < 0 or n < 0 or off + n > self.size:
            raise FormatError(f"its {what} goes past the end of the file")


def _need(cond, why):
    if not cond:
        raise FormatError(why)


# ---- BSP (version 30) -------------------------------------------------------------------------

BSP_LUMPS = ("entities", "planes", "textures", "vertices", "visibility", "nodes", "texinfo", "faces",
             "lighting", "clipnodes", "leaves", "mark surfaces", "edges", "surface edges", "models")
# record size and the most the engine can index, per lump
BSP_RECORDS = {1: (20, 65536), 3: (12, 65536), 5: (24, 32768), 6: (40, 32768), 7: (20, 65536), 9: (8, 32768),
               10: (28, 32768), 11: (2, 65536), 12: (4, 1 << 21), 13: (4, 1 << 22), 14: (64, 512)}
CHUNK = 1 << 16


def _records(r, lump, fmt):
    """Yields the records of a lump, reading it in pieces."""
    off, length = lump
    size = struct.calcsize("<" + fmt)
    per = max(1, CHUNK // size)
    for start in range(0, length // size, per):
        tick()
        n = min(per, length // size - start)
        data = r.at(off + start * size, n * size)
        yield from struct.iter_unpack("<" + fmt, data)


def check_bsp(r):
    _need(r.size >= 124, "it's too small to be a map")
    version = r.ints(0, "i")[0]
    # 30 is Half-Life's; the engine also reads Quake's 29 (stock Half-Life ships one)
    _need(version in (29, 30), f"it's a version {version} map; the game reads version 30")
    raw = r.ints(4, "30i")
    lumps = [(raw[2 * i], raw[2 * i + 1]) for i in range(15)]
    end = 124
    for i, (off, length) in enumerate(lumps):
        _need(length >= 0 and (length == 0 or off >= 124), f"its {BSP_LUMPS[i]} are damaged")
        r.inside(off, length, BSP_LUMPS[i])
        if i in BSP_RECORDS:
            size, most = BSP_RECORDS[i]
            _need(length % size == 0, f"its {BSP_LUMPS[i]} are damaged")
            _need(length // size <= most, f"it has more {BSP_LUMPS[i]} than the game allows ({length // size}, at most {most})")
        end = max(end, off + length)
    _need(r.size - end <= MAX_TRAILING, "it has unexplained data after the map")
    n = {i: lumps[i][1] // BSP_RECORDS[i][0] for i in BSP_RECORDS}
    vis_len, light_len = lumps[4][1], lumps[8][1]
    _need(n[14] >= 1, "it has no world model")

    # entities: text, NUL only at the end, balanced braces
    off, length = lumps[0]
    _need(length <= 4 << 20, "its entity list is too big")
    ents = r.at(off, length).rstrip(b"\0")
    _need(b"\0" not in ents, "its entity list is damaged")
    depth, quoted = 0, False
    for c in ents:
        if c == 0x22:
            quoted = not quoted
        elif c == 0x0A:
            quoted = False  # a value never runs past the end of its line
        elif quoted:
            continue
        elif c == 0x7B:
            depth += 1
            _need(depth == 1, "its entity list is damaged")
        elif c == 0x7D:
            depth -= 1
            _need(depth == 0, "its entity list is damaged")
    _need(depth == 0, "its entity list is damaged")

    ntex = check_bsp_textures(r, lumps[2])
    for (planenum, side, firstedge, numedges, texinfo, s0, s1, s2, s3, lightofs) in _records(r, lumps[7], "HHiHh4Bi"):
        _need(planenum < n[1] and 0 <= texinfo < n[6], "a face points at something that isn't there")
        _need(firstedge >= 0 and firstedge + numedges <= n[13], "a face points at edges that aren't there")
        _need(lightofs == -1 or 0 <= lightofs <= light_len, "a face's lighting is outside the lighting data")
    for (e,) in _records(r, lumps[13], "i"):
        _need(-n[12] < e < n[12], "a surface edge points at an edge that isn't there")
    for (v0, v1) in _records(r, lumps[12], "HH"):
        _need(v0 < n[3] and v1 < n[3], "an edge points at a vertex that isn't there")
    for rec in _records(r, lumps[6], "8fii"):
        _need(ntex == 0 or 0 <= rec[8] < ntex, "a texture alignment points at a texture that isn't there")
    for (plane, c0, c1, *box, firstface, numfaces) in _records(r, lumps[5], "ihh6hHH"):
        _need(0 <= plane < n[1], "a node points at a plane that isn't there")
        for c in (c0, c1):
            _need((c >= 0 and c < n[5]) or (c < 0 and -(c + 1) < n[10]), "a node points at something that isn't there")
        _need(firstface + numfaces <= n[7], "a node points at faces that aren't there")
    for (contents, visofs, *box, firstmark, nummark, a0, a1, a2, a3) in _records(r, lumps[10], "ii6hHH4B"):
        _need(visofs == -1 or 0 <= visofs <= vis_len, "a leaf's visibility is outside the visibility data")
        _need(firstmark + nummark <= n[11], "a leaf points at surfaces that aren't there")
    for (m,) in _records(r, lumps[11], "H"):
        _need(m < n[7], "a mark surface points at a face that isn't there")
    for (plane, c0, c1) in _records(r, lumps[9], "ihh"):
        _need(0 <= plane < n[1], "a clip node points at a plane that isn't there")
        for c in (c0, c1):
            _need((0 <= c < n[9]) or -16 <= c < 0, "a clip node points at something that isn't there")
    for rec in _records(r, lumps[14], "9f4iiii"):
        heads, firstface, numfaces = rec[9:13], rec[14], rec[15]
        _need(0 <= heads[0] < max(n[5], 1), "a model points at a node that isn't there")
        # (compilers set an unused hull's head to the clip node count)
        _need(all(h <= n[9] for h in heads[1:]), "a model points at a clip node that isn't there")
        _need(firstface >= 0 and numfaces >= 0 and firstface + numfaces <= n[7], "a model points at faces that aren't there")
    return "map"


def _miptex(r, base, limit, what):
    """Checks one miptex record at base, with its data inside [base, base+limit)."""
    _need(limit >= 40, f"{what} is damaged")
    name = r.at(base, 16)
    w, h, *offs = r.ints(base + 16, "6I")
    _need(0 < w <= 4096 and 0 < h <= 4096, f"{what} has an impossible size ({w}x{h})")
    _need(w % 16 == 0 and h % 16 == 0, f"{what} isn't a multiple of 16 in size ({w}x{h})")
    if offs[0]:
        # the engine reads the four mip levels as one block from the first offset (the other
        # offsets are often junk in real files and aren't used), then the palette after it
        _need(40 <= offs[0] and offs[0] + w * h * 85 // 64 <= limit, f"{what}'s pixels are outside it")
    return name


def check_bsp_textures(r, lump):
    off, length = lump
    if length == 0:
        return 0
    _need(length >= 4, "its textures are damaged")
    count = r.ints(off, "i")[0]
    _need(0 <= count <= 4096 and 4 + 4 * count <= length, "its textures are damaged")
    offs = r.ints(off + 4, f"{count}i") if count else ()
    for i, o in enumerate(offs):
        if o == -1:
            continue
        _need(0 <= o and o + 40 <= length, "a texture is outside the textures")
        _miptex(r, off + o, length - o, f"texture {i}")
    return count


# ---- WAD3 ----------------------------------------------------------------------------------------

WAD_TYPES = {0x40: "decal", 0x42: "picture", 0x43: "texture", 0x46: "font"}


def check_wad(r):
    _need(r.size >= 12, "it's too small to be a texture file")
    magic = r.at(0, 4)
    _need(magic == b"WAD3", "it isn't a WAD3 texture file")
    count, diroff = r.ints(4, "ii")
    _need(0 <= count <= 1 << 16, "its directory is damaged")
    r.inside(diroff, count * 32, "directory")
    end = diroff + count * 32
    for i in range(count):
        filepos, disksize, size, typ, comp, _p, name = struct.unpack("<iiiBBH16s", r.at(diroff + i * 32, 32))
        label = name.split(b"\0")[0].decode("latin-1") or f"entry {i}"
        _need(comp == 0, f"{label} is compressed, which the game doesn't read")
        _need(typ in WAD_TYPES, f"{label} is of an unknown kind")
        _need(filepos >= 12 and disksize >= 0, f"{label} is damaged")
        r.inside(filepos, disksize, label)
        if typ in (0x40, 0x43):
            _miptex(r, filepos, disksize, label)
        end = max(end, filepos + disksize)
    _need(r.size - end <= MAX_TRAILING, "it has unexplained data after the textures")
    return "wad"


# ---- MDL (IDST v10, IDSQ v10) ------------------------------------------------------------------------

MDL_TABLES = (  # (count field, index field, record size, most, what)
    (0, 1, 112, 256, "bones"), (2, 3, 24, 64, "bone controllers"), (4, 5, 32, 1024, "hit boxes"),
    (6, 7, 176, 4096, "sequences"), (8, 9, 104, 64, "sequence groups"), (10, 11, 80, 512, "textures"),
    (16, 17, 76, 64, "body parts"), (18, 19, 88, 512, "attachments"))


def check_mdl(r):
    _need(r.size >= 8, "it's too small to be a model")
    magic, version = r.at(0, 4), r.ints(4, "i")[0]
    _need(magic in (b"IDST", b"IDSQ"), "it isn't a GoldSrc model")
    _need(version == 10, f"it's a version {version} model; the game reads version 10")
    _need(r.size >= 76, "it's too small to be a model")
    # the length the model says it has (real ones are off by a few bytes at most: a palette
    # cut 4 bytes short, 2 bytes of padding)
    length = r.ints(72, "i")[0]
    _need(length <= r.size + 768, "it's shorter than it says: it was cut off")
    _need(r.size - length <= MAX_TRAILING, "it has unexplained data after the model")
    if magic == b"IDSQ":
        return "model"
    _need(r.size >= 244, "it's too small to be a model")
    h = r.ints(140, "26i")
    for c, i, size, most, what in MDL_TABLES:
        _need(0 <= h[c] <= most, f"it has more {what} than the game allows ({h[c]})")
        if h[c]:
            r.inside(h[i], h[c] * size, what)
    numbones, numseq, numgroups, numtex = h[0], h[6], h[8], h[10]
    numskinref, numfamilies, skinindex = h[13], h[14], h[15]
    _need(0 <= numskinref <= 512 and 0 <= numfamilies <= 128, "its skins are damaged")
    if numskinref and numfamilies:
        r.inside(skinindex, numskinref * numfamilies * 2, "skins")
    _need(0 <= h[24] <= 512, "its transitions are damaged")
    if h[24]:
        r.inside(h[25], h[24] * h[24], "transitions")
    # textures and their pixels
    for t in range(numtex):
        flags, w, ht, index = r.ints(h[11] + t * 80 + 64, "4i")
        _need(0 < w <= 4096 and 0 < ht <= 4096, f"texture {t} has an impossible size")
        if index:
            # its pixels (the 768-byte palette after them is sometimes cut a little short in
            # real models, which the game copes with)
            r.inside(index, w * ht, f"texture {t}")
    # body parts -> models -> meshes and vertices
    meshes = 0
    for b in range(h[16]):
        nummodels, base, modelindex = r.ints(h[17] + b * 76 + 64, "3i")
        _need(0 <= nummodels <= 64, "a body part is damaged")
        if nummodels:
            r.inside(modelindex, nummodels * 112, "body part")
        for m in range(nummodels):
            (typ, radius, nummesh, meshindex, numverts, vertinfo, vertindex, numnorms, norminfo, normindex,
             numgroups_, groupindex) = r.ints(modelindex + m * 112 + 64, "ifiiiiiiiiii")
            _need(0 <= nummesh <= 1024 and 0 <= numverts <= 1 << 16 and 0 <= numnorms <= 1 << 16, "a body model is damaged")
            for off, n in ((meshindex, nummesh * 20), (vertindex, numverts * 12), (vertinfo, numverts),
                           (normindex, numnorms * 12), (norminfo, numnorms)):
                if n:
                    r.inside(off, n, "body model")
            meshes += nummesh
            _need(meshes <= MAX_MESHES, "it has more meshes than the game allows")
            for k in range(nummesh):
                numtris, triindex, skinref, mnorms, mnormindex = r.ints(meshindex + k * 20, "5i")
                _need(numtris >= 0 and (numtris == 0 or 0 <= triindex < r.size), "a mesh is damaged")
                # (a model whose textures are in a separate ...T.mdl has no skin table of its own)
                _need(numskinref == 0 or 0 <= skinref < numskinref, "a mesh points at a skin that isn't there")
    # sequences: their group and events, and in-file animations
    for s in range(numseq):
        base = h[7] + s * 176
        numevents, eventindex = r.ints(base + 48, "ii")
        numblends, animindex = r.ints(base + 120, "ii")
        seqgroup = r.ints(base + 156, "i")[0]
        _need(0 <= numevents <= 1024, "a sequence is damaged")
        if numevents:
            r.inside(eventindex, numevents * 76, "sequence events")
        _need(0 <= seqgroup < max(numgroups, 1), "a sequence points at a group that isn't there")
        _need(1 <= numblends <= 16, "a sequence is damaged")
        if seqgroup == 0 and numbones:
            r.inside(animindex, numblends * numbones * 12, "animation")
    return "model"


# ---- SPR (IDSP v2) -------------------------------------------------------------------------------------

def check_spr(r):
    _need(r.size >= 42, "it's too small to be a sprite")
    _need(r.at(0, 4) == b"IDSP", "it isn't a GoldSrc sprite")
    version, typ, fmt, radius, maxw, maxh, frames, beam, sync = r.ints(4, "iiifiiifi")
    _need(version == 2, f"it's a version {version} sprite; the game reads version 2")
    _need(0 <= typ <= 4 and 0 <= fmt <= 3, "its header is damaged")
    _need(0 < frames <= 1000, f"it has an impossible number of frames ({frames})")
    colors = r.ints(40, "H")[0]
    _need(0 < colors <= 256, "its palette is damaged")
    pos = 42 + colors * 3
    r.inside(42, colors * 3, "palette")

    def frame(pos):
        ox, oy, w, h = r.ints(pos, "4i")
        _need(0 < w <= 4096 and 0 < h <= 4096, f"a frame has an impossible size ({w}x{h})")
        r.inside(pos + 16, w * h, "frame")
        return pos + 16 + w * h

    for _ in range(frames):
        kind = r.ints(pos, "i")[0]
        pos += 4
        if kind == 0:
            pos = frame(pos)
        elif kind == 1:
            n = r.ints(pos, "i")[0]
            _need(0 < n <= 1000, "a frame group is damaged")
            r.inside(pos + 4, n * 4, "frame group")
            pos += 4 + n * 4
            for _ in range(n):
                pos = frame(pos)
        else:
            raise FormatError("a frame is of an unknown kind")
    _need(r.size - pos <= MAX_TRAILING, "it has unexplained data after the frames")
    return "sprite"


# ---- sounds --------------------------------------------------------------------------------------------

def check_wav(r):
    _need(r.size >= 12 and r.at(0, 4) == b"RIFF" and r.at(8, 4) == b"WAVE", "it isn't a WAV sound")
    pos, fmt, data, chunks = 12, None, None, 0
    while pos + 8 <= r.size:
        chunks += 1
        _need(chunks <= MAX_WAV_CHUNKS, "it has too many parts")
        cid, size = r.at(pos, 4), r.ints(pos + 4, "I")[0]
        if cid == b"fmt ":
            _need(size >= 16, "its format is damaged")
            fmt = r.ints(pos + 8, "HHIIHH")
        elif cid == b"data":
            r.inside(pos + 8, size, "sound data")
            data = (pos + 8, size)
            if fmt is not None:
                break  # (chunks after the sound are often cut short in real files, the stock ones too)
        _need(size <= r.size, "a part of it claims to be bigger than the file")
        pos += 8 + size + (size & 1)
    _need(fmt is not None, "it has no format")
    _need(data is not None, "it has no sound data")
    tag, channels, rate, _bps, _align, bits = fmt
    # PCM, or 32-bit float (two of the stock radio sounds are)
    _need((tag == 1 and bits in (8, 16, 24)) or (tag == 3 and bits == 32), "it isn't plain PCM sound, which is what the game plays")
    _need(channels in (1, 2) and 1000 <= rate <= 96000, "its format is one the game doesn't play")
    return "sound"


def check_mp3(r):
    # an ID3 tag or an MPEG frame, after any zero padding (the stock music has some)
    head = r.at(0, min(r.size, 64 * 1024)).lstrip(b"\0")
    _need(len(head) >= 3 and (head[:3] == b"ID3" or (head[0] == 0xFF and head[1] & 0xE0 == 0xE0)), "it isn't an MP3")
    return "sound"


# ---- pictures --------------------------------------------------------------------------------------------

def check_bmp(r):
    _need(r.size >= 26 and r.at(0, 2) == b"BM", "it isn't a BMP picture")
    pixels, dib = r.ints(10, "II")
    if dib == 12:
        w, h, planes, bpp = r.ints(18, "HHHH")
        comp = 0
    else:
        _need(dib >= 40, "its header is damaged")
        w, h, planes, bpp, comp = r.ints(18, "iiHHI")
    h = abs(h)
    _need(0 < w <= 8192 and 0 < h <= 8192, f"it has an impossible size ({w}x{h})")
    _need(bpp in (1, 4, 8, 16, 24, 32) and comp in (0, 1, 2, 3), "its format is damaged")
    _need(14 + dib <= pixels < r.size, "its pixels are outside it")
    if comp in (0, 3):
        row = ((w * bpp + 31) // 32) * 4
        _need(pixels + row * h <= r.size, "its pixels go past the end of the file")
    return "picture"


def check_tga(r):
    _need(r.size >= 18, "it's too small to be a TGA picture")
    idlen, cmtype, imtype = r.ints(0, "BBB")
    cmfirst, cmlen, cmbits = r.ints(3, "HHB")
    w, h, bpp = r.ints(12, "HHB")
    _need(cmtype in (0, 1) and imtype in (1, 2, 3, 9, 10, 11), "it isn't a TGA picture the game reads")
    _need(0 < w <= 8192 and 0 < h <= 8192, f"it has an impossible size ({w}x{h})")
    _need(bpp in (8, 15, 16, 24, 32), "its format is damaged")
    start = 18 + idlen + (cmlen * ((cmbits + 7) // 8) if cmtype else 0)
    _need(start <= r.size, "it ends early")
    px = (bpp + 7) // 8
    if imtype in (1, 2, 3):
        _need(start + w * h * px <= r.size, "its pixels go past the end of the file")
    else:
        # run-length packets: walk them until every pixel is accounted for, inside the file
        _need(r.size <= 64 << 20 and w * h <= MAX_PIXELS, "it's too big for a picture")
        data, pos, left, packets = r.at(0, r.size), start, w * h, 0
        while left > 0:
            packets += 1
            if packets & 0xFFFF == 0:
                tick()
            _need(pos < len(data), "its pixels go past the end of the file")
            head = data[pos]
            n = (head & 0x7F) + 1
            pos += 1 + (px if head & 0x80 else n * px)
            left -= n
        _need(pos <= len(data), "its pixels go past the end of the file")
    return "picture"


def check_png(r):
    _need(r.at(0, min(8, r.size)) == b"\x89PNG\r\n\x1a\n", "it isn't a PNG picture")
    return "picture"


def check_jpg(r):
    _need(r.at(0, min(3, r.size)) == b"\xff\xd8\xff", "it isn't a JPEG picture")
    return "picture"


# ---- bot files and text ----------------------------------------------------------------------------------

def check_nav(r):
    _need(r.size >= 8, "it's too small to be a navigation file")
    magic, version = r.ints(0, "II")
    _need(magic == 0xFEEDFACE, "it isn't a navigation file")
    _need(1 <= version <= 5, f"it's a version {version} navigation file; the game reads up to 5")
    _need(r.size <= 32 << 20, "it's too big for a navigation file")
    if version < 5:
        return "nav"  # older files: the bots rebuild what they can't read
    # version 5, as the game's bots read it: places, then every area and what it links to
    b, p = r.at(0, r.size), 12

    calls = 0

    def take(fmt):
        nonlocal p, calls
        calls += 1
        if calls & 0xFFF == 0:
            tick()
        n = struct.calcsize("<" + fmt)
        _need(p + n <= len(b), "it ends early")
        v = struct.unpack_from("<" + fmt, b, p)
        p += n
        return v

    places = take("H")[0]
    for _ in range(places):
        n = take("H")[0]  # (read before adding: take() moves p)
        p += n
    areas = take("I")[0]
    _need(areas <= 200000, "it has an impossible number of areas")
    for _ in range(areas):
        take("IB8f")
        for _d in range(4):
            c = take("I")[0]
            _need(c <= areas, "an area has impossible links")
            p += 4 * c
        for _h in range(take("B")[0]):
            take("I3fB")
        n = take("B")[0]
        p += n * 14
        for _e in range(take("I")[0]):
            take("IBIB")
            n = take("B")[0]
            p += n * 5
        place = take("H")[0]
        _need(place <= places, "an area names a place that isn't there")
    _need(p <= len(b), "it ends early")
    # (some real navs carry data after the areas that the bots ignore; that's allowed)
    return "nav"


# the bot brain's map knowledge (cs_bot_ls.cpp Load(), ls-next3/ls23; the app's goldsrc/lsv.rs):
# a 44-byte head (magic, version, key, count, stage, ci, cj, pairs, bangs, traces, spentMs), then the
# sight bits ((count^2 + 7) / 8 bytes), the pairs and bangs (6 bytes each) and 315 bytes an area
LSV_MAGIC = 0x3256534C
LSV_VERSION = 6
LSV_MAX_AREAS = 10000       # the brain's MAX_AREAS (6000 before ls23; br_valley's nav has 8,723)
LSV_MAX_BYTES = 64 << 20    # br_valley's is 32 MB
LSV_STAGE_DONE = 4          # STAGE_PAIRS, AREAS, ANGLES, EXPOSURE, DONE


def check_lsv(r):
    _need(r.size >= 8, "it's too small to be a map knowledge file")
    magic, version = r.ints(0, "II")
    _need(magic == LSV_MAGIC, "it isn't a map knowledge file")
    _need(1 <= version <= 64, "its version is one the bot brain doesn't read")
    _need(r.size <= LSV_MAX_BYTES, f"it's {r.size >> 20} MB, more than a map knowledge file can be ({LSV_MAX_BYTES >> 20} MB)")
    if version != LSV_VERSION:
        return "knowledge"  # another version: the brain rebuilds it rather than reading it
    # the brain's own checks before it reads a byte by the counts: the length matches them exactly
    _need(r.size >= 44, "it ends early")
    count, stage, ci, cj, pairs, bangs = r.ints(12, "6I")
    _need(count <= LSV_MAX_AREAS, f"it says {count} areas, more than the bot brain reads ({LSV_MAX_AREAS})")
    _need(stage <= LSV_STAGE_DONE, f"its stage ({stage}) is one the bot brain doesn't know")
    _need(pairs <= count * count and bangs <= count * count, "it says more sightlines than its areas can have")
    resume_ok = (ci + 1 >= count or ci < cj < count) if stage == 0 else ci <= count
    _need(resume_ok, "where it would carry on from isn't a real place")
    want = 44 + (count * count + 7) // 8 + pairs * 6 + bangs * 6 + count * 315
    _need(want == r.size, f"it's {r.size} bytes where its counts say {want}")
    return "knowledge"


def check_text(r, as_json=False, limit=16 << 20):
    _need(r.size <= limit, "it's too big for a text file")
    data = r.at(0, r.size)
    if data[:2] in (b"\xff\xfe", b"\xfe\xff"):
        # UTF-16 (the game's own language files)
        try:
            text = data.decode("utf-16")
        except UnicodeDecodeError:
            raise FormatError("it isn't text")
        _need("\0" not in text.rstrip("\0"), "it isn't text")
        return "text"
    _need(b"\0" not in data.rstrip(b"\0"), "it isn't text")
    if as_json:
        text = data.decode("utf-8-sig", "replace").strip()
        try:
            json.loads(text)
        except ValueError:
            # JSON lines (one value a line) count too
            try:
                for line in text.splitlines():
                    if line.strip():
                        json.loads(line)
            except ValueError:
                raise FormatError("it isn't valid JSON")
    return "text"


# ---- custom creatures (keep in step with the app's tools/creatures.rs): a creatures.ini fragment a map, mode,
# prefab or creature package carries ----
# where a package keeps them: one creatures.ini fragment; their models and sounds go in models/ and sound/
CREATURES_FILE = "creatures/creatures.ini"
CREATURES_MAX = 64 << 10      # the fragment's size
CREATURES_TYPES = 32          # the bot brain holds 32 types of its own besides the built-in ones
# the bot brain's built-in types: a package may never define these (it would change everyone's)
BUILTIN_CREATURES = ("zombie", "runner", "brute", "spitter", "hound", "turret", "boss", "headcrab", "vortigaunt",
                     "babygarg", "snark", "babycrab", "miniturret", "assassin", "soldier", "gonarch")
# a shared type's name says who uploaded it: "gb<GameBanana member id>.<name>", 31 characters at most (the brain's)
_CREATURE = re.compile(r"^gb[1-9][0-9]{0,8}\.[a-z0-9_]{1,29}$")
# a model: models/....mdl; a sound: a .wav path relative to sound/ (as the game names sounds)
_CREATURE_MODEL = re.compile(r"^models/[a-z0-9_./-]{1,150}\.mdl$")
_CREATURE_SOUND = re.compile(r"^[a-z0-9_-][a-z0-9_./-]{0,150}\.wav$")
# a sentence group (say_* keys: the game's sentences.txt names, like HG_IDLE)
_CREATURE_SENTENCE = re.compile(r"^!?[a-z0-9_]{1,31}$")
# the bot brain's keys that name files (creature.cpp LsSetTypeKey): models, and sounds relative to sound/
# packs use the app's canonical keys only: these older spellings and short forms are refused
_ALIAS_KEYS = ("ls", "sounds", "models", "display", "health", "detect", "fov", "behavior", "guard_radius")
_SOUND_KEYS = ("snd_idle", "snd_alert", "snd_attack", "snd_hit", "snd_miss", "snd_pain", "snd_die")


def namespace_is(name, member):
    """Is a shared type named after this GameBanana member (gb<id>.<name>)?"""
    return isinstance(name, str) and name.startswith(f"gb{int(member)}.")


def creature_name_ok(n):
    """A shared creature type's name: "gb<member id>.<name>", not all digits after the dot,
    never a built-in type's name."""
    if not isinstance(n, str) or len(n) > 31 or not _CREATURE.match(n):
        return False
    rest = n.split(".", 1)[1]
    return not rest.isdigit() and n not in BUILTIN_CREATURES


_CREATURE_DROPS = re.compile(r"^(?:lsw:)?[a-z0-9_]{1,24} [0-9]{1,3}(?: (?:lsw:)?[a-z0-9_]{1,24} [0-9]{1,3})*$")


def creatures_ini_problem(data):
    """Why a package's creatures.ini can't be installed (None: it can). It must be text, small,
    every [type] namespaced and none a built-in type; `model` lists models/....mdl paths and the
    snd_* keys .wav paths relative to sound/ (several, split by spaces and |); no value may hold
    .., \\ or : (the app writes nothing outside the game's folders); each base is a built-in type
    or one defined in the same file."""
    if len(data) > CREATURES_MAX:
        return "it's too big"
    if b"\0" in data:
        return "it isn't text"
    text = data.decode("latin-1")
    names, bases = [], []
    npc = creatures_ini_npc(data)
    if npc is None:
        return "it lists an NPC file outside models/....mdl or sound/....wav"
    for raw in text.splitlines():
        if len(raw) > 511:
            return "it has a line longer than the game reads"
        line = raw
        for mark in (";", "#", "//"):
            i = line.find(mark)
            if i >= 0:
                line = line[:i]
        line = line.strip()
        if not line:
            continue
        if line.startswith("["):
            name = line[1:].split("]", 1)[0].strip()
            if name.lower() in BUILTIN_CREATURES:
                return f"it changes the built-in type {name.lower()}"
            if not creature_name_ok(name):
                return f"the type {name[:40]!r} isn't named gb<member id>.<name>"
            if name not in names:
                names.append(name)
            continue
        if not names or "=" not in line:
            continue  # (the brain skips keys before the first [type], and lines without =)
        key, value = (x.strip() for x in line.split("=", 1))
        key = key.lower()
        # (drops name custom weapons as lsw:<name> <percent>: the only : a value may hold)
        drops = key == "drops" and _CREATURE_DROPS.match(value.lower())
        if "\\" in value or (":" in value and not drops) or ".." in value:
            return f"[{names[-1]}] names a file outside the game's folders"
        if value.startswith("/") or value.startswith("\\\\"):
            return f"[{names[-1]}] names a file outside the game's folders"
        if key in _ALIAS_KEYS:
            return f"[{names[-1]}] uses {key}, which shared creatures don't take (make it again with Publish)"
        toks = value.replace("|", " ").lower().split()
        if key not in ("name", "display") and any(t.startswith("/") or t.startswith("model=/") for t in toks):
            return f"[{names[-1]}] names a file outside the game's folders"
        if key in ("model", "models"):
            bad = [t for t in toks if not _CREATURE_MODEL.match(t)]
            if bad:
                return f"[{names[-1]}] {key} isn't a models/....mdl path ({bad[0][:60]})"
        elif key in _SOUND_KEYS or key.startswith("snd_"):
            bad = [t for t in toks if not _CREATURE_SOUND.match(t)]
            if bad:
                return f"[{names[-1]}] {key} isn't a .wav path in sound/ ({bad[0][:60]})"
        elif key == "ls":
            # ls = model=<path> anims=<walk> <run> <attack> <die>
            bad = [t for t in toks if t.startswith("model=") and not _CREATURE_MODEL.match(t[6:])]
            if bad:
                return f"[{names[-1]}] ls model isn't a models/....mdl path ({bad[0][:60]})"
            if any("/" in t and not t.startswith("model=") for t in toks):
                return f"[{names[-1]}] ls names a file where it shouldn't"
        elif key.startswith("say_"):
            bad = [t for t in toks if not _CREATURE_SENTENCE.match(t)]
            if bad:
                return f"[{names[-1]}] {key} isn't a sentence name ({bad[0][:40]})"
        elif key == "base":
            bases.append((names[-1], value.lower()))
        elif key not in ("name", "display") and "/" in value:
            # (no other key takes a file)
            return f"[{names[-1]}] {key} names a file where it shouldn't"
    if not names and not npc:
        return "it has no creature types"
    if len(names) > CREATURES_TYPES:
        return f"it has {len(names)} types; the game holds {CREATURES_TYPES} of your own"
    for who, base in bases:
        if base and base not in BUILTIN_CREATURES and base not in names:
            return f"[{who}] starts from {base[:40]}, which isn't a built-in type or in this file"
    return None


def creatures_ini_sections(data):
    """{type: sha256 of its section}: each line with comments cut and spaces trimmed, blank lines
    left out (what the game reads), so the same type packed twice hashes the same."""
    out, cur, lines = {}, None, []

    def done():
        if cur is not None:
            h = hashlib.sha256("\n".join(lines).encode("latin-1")).hexdigest()
            out[cur] = h if cur not in out else hashlib.sha256((out[cur] + h).encode()).hexdigest()

    for raw in data.decode("latin-1").splitlines():
        line = raw.split(";", 1)[0].split("#", 1)[0].split("//", 1)[0].strip()
        if not line:
            continue
        if line.startswith("["):
            done()
            cur, lines = line[1:].split("]", 1)[0].strip(), []
        lines.append(line)
    done()
    return out


def creatures_ini_refs(data):
    """The game paths a creatures.ini names: its model paths, and its sounds as sound/<path>."""
    out, in_type = set(), False
    for raw in data.decode("latin-1").splitlines():
        line = raw.split(";", 1)[0].split("#", 1)[0].split("//", 1)[0].strip()
        if not line:
            continue
        if line.startswith("["):
            in_type = True
            continue
        if not in_type or "=" not in line:
            continue
        key, value = (x.strip() for x in line.split("=", 1))
        key = key.lower()
        toks = value.replace("|", " ").lower().split()
        if key == "model":
            out.update(toks)
        elif key.startswith("snd_"):
            out.update("sound/" + t for t in toks)
    return out


NPC_FILE = re.compile(r"^(models/[a-z0-9_./-]{1,150}\.mdl|sprites/[a-z0-9_./-]{1,150}\.spr|sound/[a-z0-9_-][a-z0-9_./-]{0,150}\.wav)$")


def creatures_ini_npc(data):
    """NPC-editor: the files a pack's `; npc:` lines list (an NPC's or interactable's own model
    and sounds, game paths); None if one isn't a plain models/....mdl or sound/....wav path or
    there are more than 64."""
    out = []
    for raw in data.decode("latin-1").splitlines():
        t = raw.strip()
        if not t.lower().startswith("; npc:"):
            continue
        for w in t[6:].split():
            w = w.lower()
            if ".." in w or "\\" in w or ":" in w or "//" in w or not NPC_FILE.match(w):
                return None
            if w not in out:
                out.append(w)
    return out if len(out) <= 64 else None


def creatures_ini_types(data):
    """The [type] names in a creatures.ini fragment, in order."""
    out = []
    for raw in data.decode("latin-1").splitlines():
        line = raw.split(";", 1)[0].split("#", 1)[0].split("//", 1)[0].strip()
        if line.startswith("["):
            n = line[1:].split("]", 1)[0].strip()
            if n not in out:
                out.append(n)
    return out



def check_creatures(r):
    _need(r.size <= CREATURES_MAX, "it's too big")
    why = creatures_ini_problem(r.at(0, r.size))
    _need(why is None, why or "")
    return "creatures"


def check_bot_text(r, word, limit):
    """The bots' map hints (.lsh) and plans (.lsp): plain text whose first line says which."""
    check_text(r, limit=limit)
    for line in r.at(0, r.size).decode("utf-8", "replace").splitlines():
        line = line.strip()
        if line and not line.startswith("//"):
            _need(line.split()[0] == word, "it isn't what its name says")
            return "text"
    raise FormatError("it's empty")



# Skin Studio's skin file (the app's tools/weaponskins.rs check_skin, the same rules): JSON naming
# the weapon, each model's path and its replaced textures as base64 PNGs of the stated size;
# version 2 adds stickers ("layers": a PNG of at most 1024 a side and its place) and skins of the
# stock player models ("player:<name>", slot "m") and the first-person hands ("hands")
SKIN_SLOTS = ("v", "p", "w", "m")
SKIN_PLAYERS = ("urban", "gsg9", "sas", "gign", "spetsnaz", "terror", "leet", "arctic", "guerilla", "militia", "vip")
# the stock weapons a skin may be for (tools/weaponskins.rs STOCK), or a shared custom weapon
# ("custom:gb<id>_<name>", fetched from Community as the skin's dependency)
SKIN_STOCK = ("ak47", "m4a1", "galil", "famas", "aug", "sg552", "mp5", "p90", "ump45", "mac10", "tmp", "m249", "m3", "xm1014", "awp", "scout",
              "g3sg1", "sg550", "deagle", "usp", "glock18", "p228", "fiveseven", "elite", "knife", "hegrenade", "flashbang", "smokegrenade", "c4")
SKIN_WEAPON_NAME = re.compile(r"^gb[1-9][0-9]{0,8}_[a-z0-9_]{1,22}$")


def skin_weapon_ok(w):
    if not isinstance(w, str):
        return False
    if w in SKIN_STOCK or w == "hands" or (w.startswith("player:") and w[7:] in SKIN_PLAYERS):
        return True
    n = w[7:] if w.startswith("custom:") else ""
    return 0 < len(n) <= 24 and SKIN_WEAPON_NAME.match(n) is not None
_SKIN_MODEL = re.compile(r"^models/(?:[A-Za-z0-9_.-]{1,64}/){0,2}[A-Za-z0-9_.-]{1,60}\.mdl$", re.I)


def _skin_png(png, what):
    import base64
    import binascii
    _need(isinstance(png, str) and len(png) < 16 << 20, f"a skin {what} has no picture")
    b64 = png.split(",", 1)[1] if png.startswith("data:image/png;base64,") else png
    try:
        raw = base64.b64decode(b64.strip(), validate=True)
    except (binascii.Error, ValueError):
        raise FormatError(f"a skin {what}'s picture isn't readable")
    _need(raw[:8] == b"\x89PNG\r\n\x1a\n" and raw[12:16] == b"IHDR", f"a skin {what} isn't a PNG picture")
    return struct.unpack(">II", raw[16:24])


def _num(v, lo, hi):
    return isinstance(v, (int, float)) and not isinstance(v, bool) and v == v and lo <= v <= hi


def check_skin(r):
    _need(r.size <= 16 << 20, "the skin file is too big")
    try:
        d = json.loads(r.at(0, r.size).decode("utf-8"))
    except (UnicodeDecodeError, ValueError):
        raise FormatError("the skin file isn't valid JSON")
    _need(isinstance(d, dict) and d.get("format") == "loner-strike-skin" and d.get("version") in (1, 2), "it isn't a Loner-Strike skin file")
    name = d.get("name")
    _need(isinstance(name, str) and 0 < len(name.strip()) <= 40, "the skin has no name")
    w = d.get("weapon")
    _need(skin_weapon_ok(w), "the skin is for an unknown weapon")
    models = d.get("models")
    _need(isinstance(models, list) and 0 < len(models) <= 3, "the skin has no models")
    n = 0
    for m in models:
        tick()
        _need(isinstance(m, dict) and m.get("slot") in SKIN_SLOTS, "a skin model is in an unknown place")
        p = m.get("path")
        _need(isinstance(p, str) and _SKIN_MODEL.match(p) is not None and ".." not in p, "a skin names a file that isn't a weapon model")
        tex = m.get("textures", [])
        layers = m.get("layers", [])
        _need(isinstance(tex, list) and isinstance(layers, list) and (len(tex) > 0 or len(layers) > 0), "a skin model changes no texture")
        _need(len(layers) <= 16, "a skin model has too many stickers")
        for l in layers:
            tick()
            _need(isinstance(l, dict) and l.get("kind") in ("image", "text", "shape"), "a skin sticker isn't readable")
            pw, ph = _skin_png(l.get("png"), "sticker")
            _need(1 <= pw <= 1024 and 1 <= ph <= 1024, "a skin sticker's picture is too big")
            for k in ("point", "normal"):
                v = l.get(k)
                _need(isinstance(v, list) and len(v) == 3 and all(_num(x, -1e5, 1e5) for x in v), "a skin sticker has no place")
            _need(_num(l.get("width"), 0.01, 1024) and _num(l.get("height"), 0.01, 1024), "a skin sticker has an impossible size")
        for t in tex:
            n += 1
            _need(n <= 64 and isinstance(t, dict), "the skin has too many textures")
            wd, ht = t.get("width"), t.get("height")
            _need(all(isinstance(v, int) and not isinstance(v, bool) and 1 <= v <= 2048 for v in (wd, ht)), "a skin texture has an impossible size")
            pw, ph = _skin_png(t.get("png"), "texture")
            _need((pw, ph) == (wd, ht), "a skin texture's picture isn't its size")
    return "skin"

# Practice drills (the app's practice/drill.rs, tools/drillkind.rs check_shared, the same rules):
# JSON of the keys a drill has and nothing else, at most 256 spots (bot spots, spawns and bomb
# spots), a known kind and a plain map name ("*" for any map)
DRILL_KINDS = ("grenades", "aim", "targets", "dm", "prefire", "retake", "execute", "custom")
DRILL_KEYS = {"schema", "version", "id", "name", "description", "kind", "map", "author", "builtin", "source", "uid", "tools", "loadout",
              "rules", "bots", "spawns", "plants", "site", "plan", "lineups"}
DRILL_PARTS = {
    "loadout": {"primary", "secondary", "flash", "he", "smoke", "armor", "helmet", "money", "infammo", "infnades", "knife"},
    "rules": {"timer", "score", "goal", "reset", "order", "pick", "respawn", "rounds", "hs_only", "bot_armor", "bot_helmet", "bot_weapon", "bot_skill",
              "react_ms", "swap", "pistol_every", "bots", "humans", "phase_aim", "phase_dm", "skip_after", "ct", "t", "dmg_bots", "dmg_you", "refill",
              "challenge", "move", "speed", "fight", "noreload", "row", "dryrun"},
    "plan": {"name", "side"},
}
DRILL_SPOTS = {
    "bots": {"x", "y", "z", "yaw", "pitch", "stance", "move", "fight", "react_ms", "team", "weapon", "order", "name", "site", "width", "armor", "helmet"},
    "spawns": {"x", "y", "z", "yaw", "team", "site", "level"},
    "plants": {"site", "x", "y", "z"},
}
DRILL_MAX_SPOTS = 256
_DRILL_MAP = re.compile(r"^[A-Za-z0-9_.-]{1,31}$")


def drill_map_ok(m):
    return isinstance(m, str) and (m == "*" or (_DRILL_MAP.match(m) is not None and ".." not in m))


def check_drill(r):
    _need(r.size <= 256 << 10, "the drill file is too big")
    try:
        d = json.loads(r.at(0, r.size).decode("utf-8"))
    except (UnicodeDecodeError, ValueError):
        raise FormatError("the drill file isn't valid JSON")
    _need(isinstance(d, dict) and d.get("schema") == "loner-strike/drill", "it isn't a Loner-Strike drill")
    _need(set(d) <= DRILL_KEYS, "the drill has something a drill doesn't")
    _need(d.get("kind") in DRILL_KINDS, "the drill is of an unknown kind")
    _need(drill_map_ok(d.get("map")), "the drill names a map that isn't a map name")
    name = d.get("name")
    _need(isinstance(name, str) and 0 < len(name.strip()) <= 200, "the drill has no name")
    for part, keys in DRILL_PARTS.items():
        v = d.get(part, {})
        _need(isinstance(v, dict) and set(v) <= keys, f"the drill's {part} has something a drill doesn't")
    n = 0
    for part, keys in DRILL_SPOTS.items():
        v = d.get(part, [])
        _need(isinstance(v, list), f"the drill's {part} aren't a list")
        n += len(v)
        _need(n <= DRILL_MAX_SPOTS, f"the drill has more than {DRILL_MAX_SPOTS} spots")
        for s in v:
            _need(isinstance(s, dict) and set(s) <= keys, f"one of the drill's {part} has something a spot doesn't")
            for k in ("x", "y", "z"):
                c = s.get(k, 0)
                _need(isinstance(c, (int, float)) and not isinstance(c, bool) and abs(c) <= 16384, "a spot of the drill is outside the map")
    _need(n == 0 or d.get("map") != "*", "a drill for any map has no spots")
    lu = d.get("lineups", [])
    _need(isinstance(lu, list) and len(lu) <= 1000 and all(isinstance(x, int) and not isinstance(x, bool) and 0 <= x < 1 << 32 for x in lu), "the drill's lineups aren't lineup numbers")
    return "drill"


CHECKS = {".lsh": lambda r: check_bot_text(r, "lsh", 1 << 20), ".lsp": lambda r: check_bot_text(r, "lsp", 256 << 10), ".bsp": check_bsp, ".wad": check_wad, ".mdl": check_mdl, ".spr": check_spr, ".wav": check_wav,
          ".mp3": check_mp3, ".bmp": check_bmp, ".tga": check_tga, ".png": check_png, ".jpg": check_jpg,
          ".jpeg": check_jpg, ".nav": check_nav, ".lsv": check_lsv, ".res": check_text, ".txt": check_text,
          ".ini": check_text, ".map": lambda r: check_text(r, limit=64 << 20), ".json": lambda r: check_text(r, as_json=True),
          # P5: a map's editable source (the editor's project is JSON; big maps run to tens of MB)
          ".lsmap": lambda r: check_text(r, as_json=True, limit=64 << 20),
          # Skin Studio
          ".lsskin": check_skin,
          # Practice
          ".lsdrill": check_drill}


def check(name, f, size):
    """Checks one file (an open binary file of `size` bytes) by its name's extension. Returns
    its kind ("map", "model", ...) or None when there's no check for it; FormatError if bad."""
    low = name.lower()
    ext = low[low.rfind("."):] if "." in low.rsplit("/", 1)[-1] else ""
    fn = check_creatures if low.replace("\\", "/") == CREATURES_FILE else CHECKS.get(ext)
    if fn is None:
        return None
    try:
        return fn(Reader(f, size))
    except struct.error:
        raise FormatError("it ends early")
