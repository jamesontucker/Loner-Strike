#!/usr/bin/env python3
"""Makes the Career sounds (plugins/game/sound/lonerstrike/career/*.wav).

Original sounds made for Loner-Strike: everything is synthesized here (no samples, no
recordings, nothing from the internet). Voices are additive formant synthesis (harmonics of
a pitch track shaped by vowel resonances), claps, clicks and thumps are shaped noise and
damped resonances, rooms are a synthetic reverb.

    python3 scripts/career-feel-assets/make_sounds.py [out_dir] [name ...]

With names (shutter, cheer, cheer_lan, crowd_loop, clutch_tick) it makes only those. Needs
Python 3 and numpy. Seeded: running it again writes the same bytes.

The files: RIFF WAVE, PCM 16-bit mono 22050 Hz (what GoldSrc plays), peak at most -3 dBFS.
- shutter.wav     ~0.3 s  a mechanical camera shutter: two clicks, a spring, a short whir
- cheer.wav       ~5 s    a crowd of ~60 cheering (whoops, "yeah"s, claps, two whistles)
- cheer_lan.wav   ~7 s    a full LAN hall cheering (denser, more claps and whistles, stamping)
- crowd_loop.wav  16 s    a hall murmuring, keyboards and mice nearby, a far-away PA voice now
                          and then; seamless loop (every event and the reverb wrap around the
                          end into the start), a `cue ` point at sample 0 so the engine loops it;
                          RMS about -30 dBFS
- clutch_tick.wav 1.0 s   a soft low tick with a little click on top, loopable (cue at 0);
                          RMS about -24 dBFS
"""

import math
import os
import struct
import sys

import numpy as np

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = os.path.join(ROOT, "plugins", "game", "sound", "lonerstrike", "career")
SR = 22050
NYQ = SR / 2
PEAK_DB = -3.2  # a little under -3 dBFS, so 16-bit rounding can't cross it

# ---------------------------------------------------------------------------------------
# Basics
# ---------------------------------------------------------------------------------------


def wav_bytes(x, loop=False):
    pcm = np.round(np.clip(x, -1, 1) * 32767).astype("<i2").tobytes()
    fmt = struct.pack("<HHIIHH", 1, 1, SR, SR * 2, 2, 16)
    chunks = b"fmt " + struct.pack("<I", len(fmt)) + fmt
    chunks += b"data" + struct.pack("<I", len(pcm)) + pcm + (b"\0" if len(pcm) & 1 else b"")
    if loop:
        # one cue point at sample 0: GoldSrc loops a sound that has a cue chunk
        cue = struct.pack("<I", 1) + struct.pack("<II4sIII", 1, 0, b"data", 0, 0, 0)
        chunks += b"cue " + struct.pack("<I", len(cue)) + cue
    return b"RIFF" + struct.pack("<I", 4 + len(chunks)) + b"WAVE" + chunks


def peak_normalize(x, db=PEAK_DB):
    return x * (10 ** (db / 20) / np.max(np.abs(x)))


def rms_normalize(x, db):
    y = x * (10 ** (db / 20) / np.sqrt(np.mean(x * x)))
    assert np.max(np.abs(y)) <= 10 ** (PEAK_DB / 20), f"peak {20 * np.log10(np.max(np.abs(y))):.1f} dBFS"
    return y


def secs(n):
    return int(round(n * SR))


def fft_shape(x, gain_fn, n=None):
    """Filters x by a zero-phase gain(f) (circular over n samples; n defaults to len(x))."""
    n = n or len(x)
    f = np.fft.rfftfreq(n, 1 / SR)
    return np.fft.irfft(np.fft.rfft(x, n) * gain_fn(f), n)[: len(x)]


def band(f, lo=None, hi=None, order=2):
    """A smooth band-pass gain (Butterworth-like magnitude)."""
    g = np.ones_like(f)
    if lo:
        g = g / np.sqrt(1 + (lo / np.maximum(f, 1e-3)) ** (2 * order))
    if hi:
        g = g / np.sqrt(1 + (f / hi) ** (2 * order))
    return g


def reso(f, fc, bw):
    """A two-pole resonance's magnitude, 1 at DC, fc/bw at the peak."""
    return fc * fc / np.sqrt((fc * fc - f * f) ** 2 + (bw * f) ** 2)


def smooth_noise(rng, n, rate_hz):
    """Slow random wobble around 0 (about +-1), changing about rate_hz times a second."""
    k = max(2, int(n / SR * rate_hz) + 2)
    pts = rng.standard_normal(k)
    return np.interp(np.linspace(0, k - 1, n), np.arange(k), pts)


def decay(n, tau, attack=0.0005):
    t = np.arange(n) / SR
    a = np.minimum(1, t / attack) if attack > 0 else 1
    return a * np.exp(-t / tau)


def add_at(buf, x, at, wrap=False):
    """Adds x into buf at sample `at` (wrapping around the end when wrap is set)."""
    if wrap:
        n = len(buf)
        at %= n
        while len(x):
            take = min(len(x), n - at)
            buf[at : at + take] += x[:take]
            x, at = x[take:], 0
        return
    if at >= len(buf):
        return
    end = min(len(buf), at + len(x))
    if at < 0:
        x, at = x[-at:], 0
    buf[at:end] += x[: end - at]


def reverb_ir(rng, rt60, hf_rt60, length, predelay=0.012, early=6):
    n = secs(length)
    t = np.arange(n) / SR
    lo = fft_shape(rng.standard_normal(n), lambda f: band(f, hi=1800)) * np.exp(-6.9 * t / rt60)
    hi = fft_shape(rng.standard_normal(n), lambda f: band(f, lo=1800)) * np.exp(-6.9 * t / hf_rt60)
    ir = lo + hi
    ir *= np.minimum(1, t / 0.02)  # the diffuse tail builds up
    ir = np.concatenate([np.zeros(secs(predelay)), ir])
    for k in range(early):
        at = secs(predelay * 0.3 + rng.uniform(0.004, 0.045))
        ir[at] += rng.uniform(0.6, 1.4) * (1 if rng.random() < 0.5 else -1) * 3
    return ir / np.sqrt(np.sum(ir * ir))


def convolve(x, ir, circular=False):
    if circular:
        n = len(x)
        assert len(ir) < n
        return np.fft.irfft(np.fft.rfft(x) * np.fft.rfft(ir, n), n)
    n = len(x) + len(ir) - 1
    m = 1 << (n - 1).bit_length()
    return np.fft.irfft(np.fft.rfft(x, m) * np.fft.rfft(ir, m), m)[: len(x)]


def room(x, ir, wet, circular=False):
    return x + wet * convolve(x, ir, circular) * np.sqrt(np.mean(x * x)) / max(1e-12, np.sqrt(np.mean(convolve(x, ir, circular) ** 2)))


# ---------------------------------------------------------------------------------------
# Voices: harmonics of a pitch track through vowel resonances
# ---------------------------------------------------------------------------------------

VOWELS = {  # F1, F2, F3 (adult male; women and higher voices scale them up)
    "i": (270, 2290, 3010), "I": (390, 1990, 2550), "e": (530, 1840, 2480), "ae": (660, 1720, 2410),
    "a": (730, 1090, 2440), "o": (570, 840, 2410), "U": (440, 1020, 2240), "u": (300, 870, 2240),
    "A": (640, 1190, 2390), "er": (490, 1350, 1690), "oh": (460, 800, 2350),
}
BW = (90, 120, 180, 260)
HOP = 32  # control rate for pitch, formants and harmonic levels


def voice(rng, dur, f0_keys, vowel_keys, *, env=None, fscale=1.0, tilt=0.9, cutoff=5000,
          jitter=0.02, vibrato=0.0, breath=0.08, attack=0.05, release=0.15):
    """One voiced sound, RMS ~1 while sounding.
    f0_keys: [(t, hz)]; vowel_keys: [(t, vowel name or (F1, F2, F3))]; env: optional
    [(t, level)] (else attack/sustain/release)."""
    n = secs(dur)
    m = n // HOP + 2
    tc = np.arange(m) * HOP / SR
    kt, kf = zip(*f0_keys)
    f0 = np.interp(tc, kt, kf)
    f0 *= 1 + jitter * smooth_noise(rng, m, 7) + 0.4 * jitter * smooth_noise(rng, m, 25)
    if vibrato:
        f0 *= 1 + vibrato * np.sin(2 * np.pi * rng.uniform(4.8, 6.2) * tc + rng.uniform(0, 6.3))
    vt = [t for t, _ in vowel_keys]
    vf = [VOWELS[v] if isinstance(v, str) else v for _, v in vowel_keys]
    F = [np.interp(tc, vt, [f[k] * fscale for f in vf]) for k in range(3)]
    F.append(np.full(m, 3500 * fscale))
    bws = [b * (0.8 + 0.2 * fscale) for b in BW]
    # sample-rate pitch and phase
    fa = np.interp(np.arange(n), np.arange(m) * HOP, f0)
    phase = 2 * np.pi * np.cumsum(fa) / SR
    top = min(cutoff * 1.6, 5600)
    hmax = int(top / max(60, f0.min()))
    out = np.zeros(n)
    lp = lambda f: 1 / np.sqrt(1 + (f / cutoff) ** 4)
    for h in range(1, hmax + 1):
        fh = h * f0
        a = h ** -tilt * lp(fh) * (fh < top)
        for k in range(4):
            a = a * reso(fh, F[k], bws[k])
        if not a.any():
            continue
        out += np.interp(np.arange(n), np.arange(m) * HOP, a) * np.sin(h * phase + rng.uniform(0, 2 * np.pi))
    # breath: noise shaped like the vowel (its middle), under the harmonics
    mid = m // 2
    def shape(f):
        g = np.ones_like(f)
        for k in range(4):
            g = g * reso(f, F[k][mid], bws[k] * 1.6)
        return g * lp(f) / (1 + (300 / np.maximum(f, 1)) ** 2)
    noise = fft_shape(rng.standard_normal(n), shape)
    out /= np.sqrt(np.mean(out * out)) + 1e-12
    noise /= np.sqrt(np.mean(noise * noise)) + 1e-12
    out += breath * noise
    # loudness: the envelope, a little shimmer
    t = np.arange(n) / SR
    if env is not None:
        et, el = zip(*env)
        e = np.interp(t, et, el)
    else:
        e = np.minimum(1, t / attack) * np.clip((dur - t) / release, 0, 1)
        e = e * e * (3 - 2 * e)
    e *= 1 + 0.12 * smooth_noise(rng, n, 9)
    return out * np.clip(e, 0, None)


def shout(rng, kind, female, gain, cutoff):
    """One cheering call: (samples, length)."""
    base = rng.uniform(270, 460) if female else rng.uniform(150, 290)
    fs = rng.uniform(1.12, 1.22) if female else rng.uniform(0.96, 1.06)
    if kind == "whoo":
        d = rng.uniform(0.5, 1.3)
        f0 = [(0, base * 0.9), (0.15 * d, base * 1.35), (0.55 * d, base * rng.uniform(1.5, 1.8)), (d, base * 1.1)]
        vw = [(0, "u"), (0.2 * d, "u"), (d, "oh")]
        kw = dict(tilt=0.55, vibrato=0.012, release=0.2)
    elif kind == "yeah":
        d = rng.uniform(0.4, 0.95)
        f0 = [(0, base), (0.3 * d, base * rng.uniform(1.2, 1.35)), (d, base * 0.85)]
        vw = [(0, "i"), (0.12 * d, "i"), (0.35 * d, "e"), (0.6 * d, "ae"), (d, "ae")]
        kw = dict(tilt=0.45, release=0.18)
    elif kind == "hey":
        d = rng.uniform(0.25, 0.45)
        f0 = [(0, base * 1.15), (d, base * 0.9)]
        vw = [(0, "e"), (0.6 * d, "e"), (d, "I")]
        kw = dict(tilt=0.45, release=0.1, attack=0.03)
    elif kind == "aah":
        d = rng.uniform(0.8, 1.7)
        f0 = [(0, base), (0.2 * d, base * 1.12), (d, base * 0.92)]
        vw = [(0, "a"), (d, rng.choice(["a", "A"]))]
        kw = dict(tilt=0.5, vibrato=0.018, release=0.35)
    else:  # "oh"
        d = rng.uniform(0.5, 1.0)
        f0 = [(0, base * 0.95), (0.4 * d, base * 1.25), (d, base * 0.9)]
        vw = [(0, "oh"), (d, "o")]
        kw = dict(tilt=0.5, release=0.2)
    return voice(rng, d, f0, vw, fscale=fs, cutoff=cutoff, breath=0.12, **kw) * gain, d


# ---------------------------------------------------------------------------------------
# Claps, whistles, stamps, clicks
# ---------------------------------------------------------------------------------------


def clap_bank(rng, k=16):
    bank = []
    for _ in range(k):
        n = secs(0.045)
        x = rng.standard_normal(n) * decay(n, rng.uniform(0.003, 0.007), 0.0004)
        fc, q = rng.uniform(800, 1900), rng.uniform(1.6, 3.5)
        x = fft_shape(x, lambda f: 0.35 * band(f, lo=500, hi=6000) + reso(f, fc, fc / q) / q * 0.5, n=n * 2)
        bank.append(x / np.max(np.abs(x)))
    return bank


def clapping(rng, buf, bank, start, stop, rate, gain, cutoff=None, wrap=False):
    t = start
    while t < stop:
        x = bank[rng.integers(len(bank))] * gain * rng.uniform(0.7, 1.1)
        if cutoff:
            x = fft_shape(x, lambda f: band(f, hi=cutoff), n=len(x) * 2)
        add_at(buf, x, secs(t), wrap)
        t += (1 / rate) * rng.uniform(0.85, 1.15)


def whistle(rng, dur, gain):
    n = secs(dur)
    t = np.arange(n) / SR
    base = rng.uniform(2300, 3200)
    if rng.random() < 0.5:  # a wolf whistle: up, then a falling one
        half = dur * 0.4
        f = np.where(t < half, base * (0.75 + 0.35 * t / half), base * (1.15 - 0.45 * (t - half) / (dur - half)))
        e = np.where(t < half, np.sin(np.pi * np.clip(t / half, 0, 1)) ** 0.5, np.sin(np.pi * np.clip((t - half - 0.06) / (dur - half - 0.06), 0, 1)) ** 0.5)
    else:  # one long rising whistle
        f = base * (0.85 + 0.25 * np.sqrt(t / dur))
        e = np.minimum(1, t / 0.05) * np.clip((dur - t) / 0.12, 0, 1)
    f *= 1 + 0.008 * np.sin(2 * np.pi * 6 * t)
    ph = 2 * np.pi * np.cumsum(f) / SR
    x = np.sin(ph) + 0.06 * np.sin(2 * ph)
    air = fft_shape(rng.standard_normal(n), lambda fr: reso(fr, base, 900) / 4)
    x = (x + 0.25 * air / (np.std(air) + 1e-9)) * e
    return x * gain / (np.max(np.abs(x)) + 1e-9)


def stamp(rng, gain):
    n = secs(0.25)
    t = np.arange(n) / SR
    f = rng.uniform(55, 85) * (1 + 0.6 * np.exp(-t / 0.02))
    body = np.sin(2 * np.pi * np.cumsum(f) / SR) * decay(n, rng.uniform(0.05, 0.08), 0.002)
    floor = np.sin(2 * np.pi * rng.uniform(120, 180) * t) * decay(n, 0.03, 0.001) * 0.4
    thud = fft_shape(rng.standard_normal(n), lambda fr: band(fr, hi=450)) * decay(n, 0.018, 0.001)
    x = body + floor + 0.5 * thud / (np.std(thud) + 1e-9) * 0.3
    return x * gain / np.max(np.abs(x))


def key_bank(rng, k=20, space=False):
    """Mechanical key strokes: (press, release) pairs."""
    out = []
    for _ in range(k):
        n = secs(0.06)
        t = np.arange(n) / SR
        click = fft_shape(rng.standard_normal(n), lambda f: band(f, lo=2500, hi=7500)) * decay(n, 0.0012, 0.0002)
        click += np.sin(2 * np.pi * rng.uniform(3800, 5600) * t) * decay(n, 0.0025, 0.0002) * 0.5
        lo_f = rng.uniform(170, 240) if space else rng.uniform(280, 460)
        d = secs(rng.uniform(0.003, 0.006))
        thock = np.zeros(n)
        thock[d:] = (np.sin(2 * np.pi * lo_f * t[: n - d]) * decay(n - d, 0.014 if space else 0.009, 0.0005)
                     + 0.6 * fft_shape(rng.standard_normal(n - d), lambda f: band(f, hi=1600)) * decay(n - d, 0.005, 0.0003))
        case = np.sin(2 * np.pi * rng.uniform(1200, 2100) * t) * decay(n, 0.007, 0.0005) * 0.25
        press = click / (np.max(np.abs(click)) + 1e-9) * 0.7 + thock / (np.max(np.abs(thock)) + 1e-9) * (0.9 if space else 0.6) + case
        rel = fft_shape(rng.standard_normal(n), lambda f: band(f, lo=1500, hi=6000)) * decay(n, 0.0015, 0.0002)
        rel += np.sin(2 * np.pi * lo_f * 1.3 * t) * decay(n, 0.006, 0.0004) * 0.3
        out.append((press / np.max(np.abs(press)), 0.4 * rel / np.max(np.abs(rel))))
    return out


def mouse_bank(rng, k=10):
    out = []
    for _ in range(k):
        n = secs(0.03)
        t = np.arange(n) / SR
        x = fft_shape(rng.standard_normal(n), lambda f: band(f, lo=1800, hi=9000)) * decay(n, 0.0008, 0.0001)
        x += np.sin(2 * np.pi * rng.uniform(2400, 3400) * t) * decay(n, 0.002, 0.0001) * 0.7
        x += np.sin(2 * np.pi * rng.uniform(5500, 7000) * t) * decay(n, 0.001, 0.0001) * 0.3
        r = fft_shape(rng.standard_normal(n), lambda f: band(f, lo=2000, hi=8000)) * decay(n, 0.0007, 0.0001)
        r += np.sin(2 * np.pi * rng.uniform(2000, 2800) * t) * decay(n, 0.0015, 0.0001) * 0.5
        out.append((x / np.max(np.abs(x)), 0.45 * r / np.max(np.abs(r))))
    return out


# ---------------------------------------------------------------------------------------
# The sounds
# ---------------------------------------------------------------------------------------


def make_shutter(rng):
    n = secs(0.30)
    out = np.zeros(n)
    t = np.arange(n) / SR

    def click(at, bright, body_hz, gain):
        m = secs(0.06)
        tt = np.arange(m) / SR
        x = fft_shape(rng.standard_normal(m), lambda f: band(f, lo=1800, hi=bright)) * decay(m, 0.0014, 0.0001)
        for fr, tau, g in ((2900, 0.009, 0.5), (4450, 0.007, 0.35), (6300, 0.004, 0.25)):
            x += np.sin(2 * np.pi * fr * rng.uniform(0.97, 1.03) * tt) * decay(m, tau, 0.0001) * g
        x += np.sin(2 * np.pi * body_hz * tt) * decay(m, 0.012, 0.0004) * 0.6
        add_at(out, gain * x / np.max(np.abs(x)), secs(at))

    click(0.004, 8000, 230, 1.0)  # the shutter opens
    # the spring: a short metallic ring with a little chirp after the first click
    m = secs(0.07)
    tt = np.arange(m) / SR
    ring = np.sin(2 * np.pi * np.cumsum(1850 + 500 * np.exp(-tt / 0.01)) / SR) * decay(m, 0.022, 0.001)
    add_at(out, 0.18 * ring, secs(0.012))
    click(0.072, 6500, 190, 0.8)  # and closes
    # the whir: a small motor winding on, gear teeth buzzing, then a stop click
    a, b = secs(0.105), secs(0.262)
    w = b - a
    tw = np.arange(w) / SR
    f = 165 + 60 * np.sin(np.pi * tw / (w / SR)) ** 0.7
    ph = 2 * np.pi * np.cumsum(f) / SR
    saw = sum(np.sin(k * ph) / k for k in range(1, 30) if k * f.max() < NYQ)
    teeth = 0.6 + 0.4 * np.sign(np.sin(2 * np.pi * np.cumsum(f * 0.37) / SR))
    buzz = fft_shape(saw * teeth, lambda fr: band(fr, lo=500, hi=4200) * (1 + reso(fr, 1500, 500) * 0.15))
    grit = fft_shape(rng.standard_normal(w), lambda fr: band(fr, lo=1200, hi=5000)) * 0.15
    e = np.minimum(1, tw / 0.012) * np.clip((w / SR - tw) / 0.02, 0, 1)
    whir = (buzz / np.max(np.abs(buzz)) + grit) * e
    out[a:b] += 0.35 * whir
    click(0.262, 5000, 260, 0.3)
    out *= np.clip((0.30 - t) / 0.012, 0, 1)  # a clean end
    return peak_normalize(out)


def crowd(rng, dur, people, calls_until, swell, claps, clap_until, whistles, rt60, wet, stamps=0):
    """A cheering crowd (not looped)."""
    n = secs(dur + 0.5)
    dry = np.zeros(n)
    kinds = ["whoo", "yeah", "yeah", "hey", "aah", "oh", "whoo"]
    for p in range(people):
        female = rng.random() < 0.35
        dist = rng.uniform(1.0, 6.0)
        gain = 1 / dist
        cutoff = 5200 / math.sqrt(dist)
        t = rng.gamma(2.0, swell / 2.0)  # most react at once
        while t < calls_until * rng.uniform(0.6, 1.1):
            x, d = shout(rng, kinds[rng.integers(len(kinds))], female, gain, cutoff)
            # later calls are quieter: the cheer dies down
            add_at(dry, x * max(0.15, 1 - (t / calls_until) ** 1.5), secs(t))
            t += d + rng.uniform(0.08, 0.7)
    bank = clap_bank(rng)
    clap_gain = np.sqrt(np.mean(dry * dry)) * 2.2
    for c in range(claps):
        dist = rng.uniform(1.0, 5.0)
        start = rng.uniform(0.15, 0.9)
        stop = clap_until * rng.uniform(0.6, 1.1)
        seg = np.zeros(n)
        clapping(rng, seg, bank, start, stop, rng.uniform(3.8, 5.6), clap_gain / dist, cutoff=6000 / math.sqrt(dist))
        tt = np.arange(n) / SR
        dry += seg * np.clip(1 - (tt - start) / (stop - start + 1e-9) * 0.7, 0.2, 1)
    for k in range(whistles):
        at = rng.uniform(0.35, dur * 0.45)
        add_at(dry, whistle(rng, rng.uniform(0.6, 1.2), clap_gain * rng.uniform(0.7, 1.4) / rng.uniform(1, 3)), secs(at))
    if stamps:
        # a block of people stamping together, with stragglers
        beat = rng.uniform(0.42, 0.48)
        t0 = rng.uniform(0.6, 1.0)
        for p in range(stamps):
            g = clap_gain * 1.5 / rng.uniform(1, 4)
            t = t0 + rng.uniform(-0.03, 0.03)
            stop = rng.uniform(3.0, 4.8)
            while t < stop:
                add_at(dry, stamp(rng, g), secs(t + rng.normal(0, 0.018)))
                t += beat
    ir = reverb_ir(rng, rt60, rt60 * 0.45, rt60 * 1.3)
    out = room(dry, ir, wet)[: secs(dur)]
    tt = np.arange(len(out)) / SR
    out *= np.minimum(1, tt / 0.02) * np.clip((dur - tt) / (dur * 0.35), 0, 1) ** 1.5
    return peak_normalize(out)


def talker_phrase(rng, dur, female, dist, cutoff, excited=False):
    base = rng.uniform(165, 235) if female else rng.uniform(92, 140)
    if excited:
        base *= 1.25
    fs = rng.uniform(1.12, 1.2) if female else rng.uniform(0.95, 1.05)
    syl = []
    t = 0.0
    while t < dur:
        d = rng.uniform(0.11, 0.26)
        syl.append((t, d))
        t += d
    dur = t
    names = list(VOWELS)
    f0k, vk, ek = [], [], [(0, 0.0)]
    for i, (t, d) in enumerate(syl):
        decl = 1.08 - 0.18 * (t / dur)
        accent = rng.uniform(1.08, 1.3 if excited else 1.18) if rng.random() < 0.3 else 1.0
        f0k.append((t + d * 0.4, base * decl * accent))
        v = names[rng.integers(len(names))]
        vk += [(t + d * 0.25, v), (t + d * 0.75, v)]
        lvl = rng.uniform(0.6, 1.0)
        ek += [(t + 0.02, 0.08), (t + d * 0.35, lvl), (t + d * 0.75, lvl * 0.8), (t + d - 0.01, 0.1)]
    f0k = [(0, f0k[0][1])] + f0k + [(dur, base * 0.85)]
    ek.append((dur, 0.0))
    x = voice(rng, dur, f0k, vk, env=ek, fscale=fs, tilt=0.85, cutoff=cutoff, jitter=0.03, breath=0.1)
    # some syllables start with a hiss (s, sh, f)
    for t, d in syl:
        if rng.random() < 0.25:
            m = secs(rng.uniform(0.04, 0.08))
            lo = rng.uniform(2500, 4500)
            h = fft_shape(rng.standard_normal(m), lambda f: band(f, lo=lo, hi=min(cutoff * 1.4, 7000)))
            h *= np.hanning(m) * 0.25 * np.sqrt(np.mean(x * x)) / (np.std(h) + 1e-9)
            add_at(x, h, max(0, secs(t) - m // 2))
    return x / dist, dur


def make_crowd_loop(rng):
    L = secs(16.0)
    babble = np.zeros(L)
    far = np.zeros(L)
    # talkers around you, then the hall behind them
    for count, dist_rng, cut_rng, buf in ((16, (1.5, 4.5), (2800, 4000), babble), (32, (5.0, 10.0), (1300, 2300), far)):
        for _ in range(count):
            female = rng.random() < 0.3
            dist = rng.uniform(*dist_rng)
            cutoff = rng.uniform(*cut_rng)
            t = rng.uniform(0, 16)
            end = t + 16
            while t < end:
                x, d = talker_phrase(rng, rng.uniform(1.0, 3.2), female, dist, cutoff)
                add_at(buf, x, secs(t), wrap=True)
                t += d + rng.uniform(0.4, 2.2)
    # keyboards and mice at nearby desks
    keys = np.zeros(L)
    for gain, cutoff in ((0.55, None), (0.3, 6000), (0.16, 3500)):
        bank = key_bank(rng)
        space = key_bank(rng, 4, space=True)
        t = rng.uniform(0, 3)
        while t < 16:
            if rng.random() < 0.45:  # a burst of typing (chat)
                for _ in range(rng.integers(6, 26)):
                    p, r = space[rng.integers(len(space))] if rng.random() < 0.15 else bank[rng.integers(len(bank))]
                    g = gain * rng.uniform(0.6, 1.0)
                    pp, rr = (p, r) if cutoff is None else (fft_shape(p, lambda f: band(f, hi=cutoff), n=len(p) * 2), fft_shape(r, lambda f: band(f, hi=cutoff), n=len(r) * 2))
                    add_at(keys, pp * g, secs(t), wrap=True)
                    add_at(keys, rr * g, secs(t + rng.uniform(0.05, 0.12)), wrap=True)
                    t += max(0.05, rng.normal(0.13, 0.04))
            else:  # movement keys held and let go
                for _ in range(rng.integers(2, 7)):
                    p, r = bank[rng.integers(len(bank))]
                    g = gain * rng.uniform(0.5, 0.9)
                    add_at(keys, p * g, secs(t), wrap=True)
                    add_at(keys, r * g, secs(t + rng.uniform(0.15, 0.9)), wrap=True)
                    t += rng.uniform(0.12, 0.5)
            t += rng.uniform(0.8, 3.5)
    for gain in (0.4, 0.22, 0.12):
        bank = mouse_bank(rng)
        t = rng.uniform(0, 2)
        while t < 16:
            shots = 1 if rng.random() < 0.6 else rng.integers(2, 5)
            for _ in range(shots):
                p, r = bank[rng.integers(len(bank))]
                add_at(keys, p * gain, secs(t), wrap=True)
                add_at(keys, r * gain, secs(t + rng.uniform(0.04, 0.1)), wrap=True)
                t += rng.uniform(0.11, 0.16)
            t += rng.exponential(1.2) + 0.2
    # the PA, far away: an excited caster, band-limited and a little driven, mostly reverb
    pa = np.zeros(L)
    for at in (2.6, 10.4):
        t = at
        for _ in range(rng.integers(2, 4)):
            x, d = talker_phrase(rng, rng.uniform(1.2, 2.2), False, 1.0, 3400, excited=True)
            add_at(pa, x, secs(t), wrap=True)
            t += d + rng.uniform(0.15, 0.4)
    pa = fft_shape(pa, lambda f: band(f, lo=380, hi=3000, order=3))
    pa = np.tanh(2.2 * pa / (np.max(np.abs(pa)) + 1e-9)) / np.tanh(2.2)
    slap = np.roll(pa, secs(0.13)) * 0.5
    pa_ir = reverb_ir(rng, 2.3, 1.1, 3.0, predelay=0.04)
    pa_wet = convolve(pa + slap, pa_ir, circular=True)
    pa = 0.15 * pa + pa_wet * np.std(pa) / (np.std(pa_wet) + 1e-9)
    # room tone: a soft, low, steady hall noise (periodic by construction)
    tone = fft_shape(rng.standard_normal(L), lambda f: band(f, lo=40, hi=700) / np.sqrt(np.maximum(f, 20) / 20))
    # mix: levels relative to the near babble
    ref = np.std(babble)
    hall_ir = reverb_ir(rng, 1.5, 0.7, 2.2, predelay=0.02)
    babble = room(babble, hall_ir, 0.7, circular=True)
    far = room(far, hall_ir, 1.4, circular=True)
    keys = room(keys, reverb_ir(rng, 0.6, 0.3, 0.9), 0.35, circular=True)
    mix = (babble / np.std(babble) * ref + far / np.std(far) * ref * 0.9
           + keys / np.std(keys) * ref * 0.22 + pa / np.std(pa) * ref * 0.42 + tone / np.std(tone) * ref * 0.12)
    return rms_normalize(mix, -30.0)


def make_clutch_tick(rng):
    n = SR  # exactly 1.0 s
    t = np.arange(n) / SR
    f = 68 + 50 * np.exp(-t / 0.025)
    thump = np.sin(2 * np.pi * np.cumsum(f) / SR) * decay(n, 0.085, 0.003)
    thump += 0.25 * np.sin(2 * 2 * np.pi * np.cumsum(f) / SR) * decay(n, 0.04, 0.003)
    knock = np.sin(2 * np.pi * 720 * t) * decay(n, 0.008, 0.0006) * 0.12
    click = fft_shape(rng.standard_normal(n), lambda fr: band(fr, lo=1500, hi=4500)) * decay(n, 0.0025, 0.0003)
    click *= 0.08 / (np.max(np.abs(click)) + 1e-9)
    x = thump + knock + click
    x[0] = 0.0
    x = room(x, reverb_ir(rng, 0.35, 0.2, 0.5), 0.15, circular=True)
    return rms_normalize(x, -24.0)


MAKERS = {
    "shutter": (lambda: make_shutter(np.random.default_rng(1101)), False),
    "cheer": (lambda: crowd(np.random.default_rng(1102), 5.0, people=60, calls_until=2.8, swell=0.35,
                            claps=24, clap_until=3.6, whistles=2, rt60=0.9, wet=0.35), False),
    "cheer_lan": (lambda: crowd(np.random.default_rng(1103), 7.0, people=170, calls_until=4.2, swell=0.4,
                                claps=70, clap_until=5.4, whistles=7, rt60=1.7, wet=0.6, stamps=40), False),
    "crowd_loop": (lambda: make_crowd_loop(np.random.default_rng(1104)), True),
    "clutch_tick": (lambda: make_clutch_tick(np.random.default_rng(1105)), True),
}


def main():
    out_dir = sys.argv[1] if len(sys.argv) > 1 else OUT
    names = sys.argv[2:] or list(MAKERS)
    os.makedirs(out_dir, exist_ok=True)
    for name in names:
        make, loop = MAKERS[name]
        x = make()
        data = wav_bytes(x, loop)
        path = os.path.join(out_dir, name + ".wav")
        with open(path, "wb") as f:
            f.write(data)
        pk = 20 * math.log10(np.max(np.abs(x)))
        rms = 20 * math.log10(np.sqrt(np.mean(x * x)))
        print(f"{path}: {len(x) / SR:.3f} s, {len(data)} bytes, peak {pk:.1f} dBFS, RMS {rms:.1f} dBFS")


if __name__ == "__main__":
    main()
