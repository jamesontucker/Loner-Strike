# v8spk.py: v4spk.py for pack 2g's voices (cast8.json, design8.json -> voices8/<voice>/). v4spk.py's notes:
# v4spk.py: each pack 2f voice's fingerprint for ls-tts (voice.spk: 2048 little-endian floats; voice.txt: "hz <pitch>"), as
# design.py makes them: Qwen3-TTS Base's x-vector, here of the voice as it speaks its own language (Polish and Turkish:
# the designed reference; Latvian and Ukrainian: its preview, Piper's words in the converted voice). ls-tts never says
# these languages; the fingerprint is for the pack's checks and an English line the voice might get. On the processor
# (F:/ls-tts/venv). Out: voices4/<voice>/voice.spk, voice.txt.
import os, sys, json
sys.path.insert(0, 'F:/ls-tts'); sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ.setdefault('V4_W', 'F:/ls-dev/voices8')
import numpy as np, torch, soundfile as sf
W = os.environ['V4_W']; torch.set_num_threads(int(os.environ.get('V4_THREADS', '3')))
import goofy
C = json.load(open(W + '/cast8.json', encoding='utf-8')); st = json.load(open(W + '/design8.json', encoding='utf-8'))
from qwen_tts import Qwen3TTSModel
base = Qwen3TTSModel.from_pretrained('F:/ls-tts/models/1.7B-Base', device_map='cpu', dtype=torch.float32)
n = 0
for code, L in C['langs'].items():
    for v in L['voices']:
        name = v['name']; d = f'{W}/voices8/{name}'
        src = f'{W}/preview/{name}.wav'
        if not src or not os.path.exists(src) or os.path.exists(f'{d}/voice.spk'):
            continue
        e = base.create_voice_clone_prompt(ref_audio=src, x_vector_only_mode=True)[0].ref_spk_embedding.float().cpu().numpy().reshape(-1).astype('<f4')
        assert e.size == 2048 and np.isfinite(e).all(), (name, e.size)
        a, sr = sf.read(src); ft = goofy.feats(a, sr)
        os.makedirs(d, exist_ok=True); e.tofile(f'{d}/voice.spk'); open(f'{d}/voice.txt', 'w').write(f"hz {ft['hz'] if ft else 0:.1f}\n"); n += 1
print('SPK DONE', n, 'fingerprints')
