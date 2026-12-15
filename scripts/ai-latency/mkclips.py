#!/usr/bin/env python3
"""mkclips.py: recordings -> the voice packets a player's game sends (test only, scripts/ai-latency).

  mkclips.py <ffmpeg.exe> <out dir> <list.tsv> [--no-end-mark]

list.tsv: "<name>\t<source>" a line; source is a WAV (any rate, mono or stereo) or "say:<words>"
(Windows' own speech voice says them: for orders nobody recorded). Each becomes <out>/<name>.pkt:
u16 packets, u16 ms per packet, then u16 length + bytes each: Steam voice packets as the game's
client sends them (SteamID, 0x0B 24000, 0x06 Opus chunks of 20 ms, three to a packet, CRC32; the last
one ends with the decoder reset the encoder writes when a talk ends; --no-end-mark leaves it out, for a
game that doesn't write it). And <out>/clips.tsv:
name, seconds, where the last word ends (seconds from the start, -40 dBFS).
"""
import os
import struct
import subprocess
import sys
import wave
import zlib

STEAMID = (0x01100001 << 32) | 123456


def ogg_packets(path):
    data = open(path, 'rb').read()
    i, out, cur = 0, [], b''
    while i < len(data):
        assert data[i:i + 4] == b'OggS', 'not an ogg page'
        nseg = data[i + 26]
        segs = data[i + 27:i + 27 + nseg]
        j = i + 27 + nseg
        for s in segs:
            cur += data[j:j + s]
            j += s
            if s < 255:
                out.append(cur)
                cur = b''
        i = j
    return [p for p in out if not p.startswith(b'OpusHead') and not p.startswith(b'OpusTags')]


def steam_packets(frames, final=True):
    out, seq = [], 0
    for k in range(0, len(frames), 3):
        chunks = b''
        for f in frames[k:k + 3]:
            chunks += struct.pack('<HH', len(f), seq) + f
            seq = (seq + 1) & 0xFFFF
        if final and k + 3 >= len(frames):
            chunks += struct.pack('<H', 0xFFFF)
        p = struct.pack('<Q', STEAMID) + b'\x0b' + struct.pack('<H', 24000) + b'\x06' + struct.pack('<H', len(chunks)) + chunks
        p += struct.pack('<I', zlib.crc32(p) & 0xFFFFFFFF)
        out.append(p)
    return out


def last_word(wav_path):
    with wave.open(wav_path, 'rb') as w:
        rate, ch, n = w.getframerate(), w.getnchannels(), w.getnframes()
        raw = w.readframes(n)
    s = struct.unpack('<%dh' % (len(raw) // 2), raw)[::ch]
    win = rate // 50
    end = 0
    for i in range(0, len(s) - win, win):
        e = sum(x * x for x in s[i:i + win]) / win
        if e > (32768 * 0.01) ** 2:  # -40 dBFS
            end = i + win
    return len(s) / rate, end / rate


def main():
    ff, out, lst = sys.argv[1:4]
    os.makedirs(out, exist_ok=True)
    rows = []
    for line in open(lst, encoding='utf-8'):
        if not line.strip() or line.startswith('#'):
            continue
        name, src = line.rstrip('\n').split('\t', 1)
        wav = os.path.join(out, name + '.wav')
        if src.startswith('say:'):
            words = src[4:].replace("'", "''")
            ps = ("Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; "
                  "$f = New-Object System.Speech.AudioFormat.SpeechAudioFormatInfo(24000, [System.Speech.AudioFormat.AudioBitsPerSample]::Sixteen, [System.Speech.AudioFormat.AudioChannel]::Mono); "
                  "$s.Rate = 1; $s.SetOutputToWaveFile('%s', $f); $s.Speak('%s'); $s.Dispose()" % (wav, words))
            subprocess.run(['powershell', '-NoProfile', '-Command', ps], check=True)
        else:
            subprocess.run([ff, '-y', '-loglevel', 'error', '-i', src, '-ac', '1', '-ar', '24000', '-sample_fmt', 's16', wav], check=True)
        # recordings keep the key as it was held; the computer voice's lines end 0.3 s after the last word, as
        # people let go of the key
        padded = wav
        if src.startswith('say:'):
            padded = os.path.join(out, name + '-cut.wav')
            subprocess.run([ff, '-y', '-loglevel', 'error', '-i', wav, '-t', '%.2f' % (last_word(wav)[1] + 0.3), padded], check=True)
        ogg = os.path.join(out, name + '.ogg')
        subprocess.run([ff, '-y', '-loglevel', 'error', '-i', padded, '-c:a', 'libopus', '-b:a', '32k', '-application', 'voip',
                        '-frame_duration', '20', '-vbr', 'off', ogg], check=True)
        frames = ogg_packets(ogg)
        pk = steam_packets(frames, final='--no-end-mark' not in sys.argv)
        with open(os.path.join(out, name + '.pkt'), 'wb') as f:
            f.write(struct.pack('<HH', len(pk), 60))
            for p in pk:
                f.write(struct.pack('<H', len(p)) + p)
        secs, end = last_word(padded)
        rows.append('%s\t%.2f\t%.2f\t%d' % (name, secs, end, len(pk)))
        print(rows[-1], flush=True)
    open(os.path.join(out, 'clips.tsv'), 'w').write('\n'.join(rows) + '\n')


if __name__ == '__main__':
    main()
