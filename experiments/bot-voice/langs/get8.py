# get8.py <dir>: pack 2g's source voices and models (voices8/README.md has their licenses), into <dir>:
#   piper/   Piper voices: ro mihai, bg dimitar, cs jirka + kasandra, kk issai (6 speakers)
#   neon/    NeonGecko's Common Voice VITS (Coqui): hr (Croatian; Serbian in Latin letters too), lt
#   uz/      UAzimov/Uzbek-tts-chatterbox (the final adapter, its normalizer) and the Chatterbox base it needs
#            (ResembleAI/chatterbox t3_cfg, s3gen, ve, conds, the multilingual grapheme tokenizer)
#   toolkit/ gokhaneraslan/chatterbox-finetuning (Apache-2.0: the code that loads the adapter)
import os, sys, urllib.request, json, zipfile, io
D = sys.argv[1]
PV = 'https://huggingface.co/rhasspy/piper-voices/resolve/main/'
PIPER = {'ro_RO-mihai-medium': 'ro/ro_RO/mihai/medium/', 'bg_BG-dimitar-medium': 'bg/bg_BG/dimitar/medium/',
         'cs_CZ-jirka-medium': 'cs/cs_CZ/jirka/medium/', 'cs_CZ-kasandra-medium': 'cs/cs_CZ/kasandra/medium/',
         'kk_KZ-issai-high': 'kk/kk_KZ/issai/high/'}
NEON = ['hr', 'lt']
UZ = 'https://huggingface.co/UAzimov/Uzbek-tts-chatterbox/resolve/main/'
CB = 'https://huggingface.co/ResembleAI/chatterbox/resolve/main/'
def get(url, out):
    if os.path.exists(out) and os.path.getsize(out) > 0:
        return
    os.makedirs(os.path.dirname(out), exist_ok=True); tmp = out + '.part'
    with urllib.request.urlopen(url, timeout=600) as r, open(tmp, 'wb') as f:
        while True:
            b = r.read(1 << 20)
            if not b:
                break
            f.write(b)
    os.replace(tmp, out); print('got', os.path.basename(out), os.path.getsize(out), flush=True)
for name, p in PIPER.items():
    for ext in ('.onnx', '.onnx.json'):
        get(PV + p + name + ext, f'{D}/piper/{name}{ext}')
    get(PV + p + 'MODEL_CARD', f'{D}/piper/{name}.MODEL_CARD')
for l in NEON:
    for f in ('config.json', 'model_file.pth.tar', 'speaker_ids.json', 'language_ids.json'):
        get(f'https://huggingface.co/neongeckocom/tts-vits-cv-{l}/resolve/main/{f}', f'{D}/neon/{l}/{f}')
if '--uz' in sys.argv:
    for f in ('adapter_model.safetensors', 'adapter_config.json', 'scripts/uz_normalize.py', 'README.md'):
        get(UZ + f, f'{D}/uz/adapter/{os.path.basename(f)}')
    for f in ('t3_cfg.safetensors', 's3gen.safetensors', 've.safetensors', 'conds.pt'):
        get(CB + f, f'{D}/uz/base/{f}')
    get(CB + 'grapheme_mtl_merged_expanded_v1.json', f'{D}/uz/base/tokenizer.json')
    if not os.path.exists(f'{D}/toolkit/src'):
        z = zipfile.ZipFile(io.BytesIO(urllib.request.urlopen('https://codeload.github.com/gokhaneraslan/chatterbox-finetuning/zip/refs/heads/main', timeout=300).read()))
        root = z.namelist()[0].split('/')[0]
        for n in z.namelist():
            if n.endswith('/'):
                continue
            rel = n[len(root) + 1:]
            os.makedirs(os.path.dirname(f'{D}/toolkit/{rel}') or '.', exist_ok=True)
            open(f'{D}/toolkit/{rel}', 'wb').write(z.read(n))
        print('got toolkit', root)
print('GET DONE')
