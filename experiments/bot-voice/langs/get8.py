# get8.py <dir> [--uz]: pack 2g's source voices and models (voices8/README.md has their licenses), into <dir>, each pinned
# to one revision and checked by its sha256 before it's kept (a file that differs is an error, never used):
#   piper/   Piper voices (rhasspy/piper-voices): ro mihai, bg dimitar, cs jirka + kasandra, kk issai (6 speakers)
#   neon/    NeonGecko's Common Voice VITS (Coqui): hr (Croatian; Serbian in Latin letters too), lt
#   uz/      (--uz) UAzimov/Uzbek-tts-chatterbox (the final adapter, its normalizer) and the Chatterbox base it needs
#            (ResembleAI/chatterbox t3_cfg, s3gen, ve, conds, the multilingual grapheme tokenizer)
#   buzz-uz/ (--buzz, alone) BuzzASR/uzbek (MIT), the Uzbek takes' judge
#   mtl/     (--mtl) Resemble AI's Chatterbox Multilingual (MIT)
#   toolkit/ (--uz) gokhaneraslan/chatterbox-finetuning (Apache-2.0: the code that loads the adapter), one commit's zip,
#            checked by sha256 before it's unpacked. v8uz.py puts it last on sys.path. What of it runs (src/chatterbox_
#            tts.py and its models, src/model.py, src/config.py, src/utils.py) loads the local files and does inference:
#            its hub downloads are only in from_pretrained and the Chinese tokenizer (not used; the runs set
#            HF_HUB_OFFLINE=1), its torch.save only in save methods (not called), utils' Silero VAD torch.hub load is
#            never called here.
import os, sys, urllib.request, zipfile, io, hashlib
D = sys.argv[1]
REV = {'rhasspy/piper-voices': '6f75de497640247e030d7607ac2a5fe335b6f8e9',
       'neongeckocom/tts-vits-cv-hr': '7ba17c08ccf1b86f6730e7bd155994ae9b259ee5',
       'neongeckocom/tts-vits-cv-lt': '5c7b52856cd144a3a852e43c272c54030c824b68',
       'UAzimov/Uzbek-tts-chatterbox': '23d08097d80512006065c5e1273e7157abd5cd1f',
       'ResembleAI/chatterbox': '5bb1f6ee58e50c3b8d408bc82a6d3740c2db6e18',
       'BuzzASR/uzbek': '3ab136348f6a02b8a48ffaacfe14cd62e90faa78'}
TOOLKIT = ('2a6aba38365782fce8258a6f51708ac19c8093ce', '560b57c60c291207edff3da76e7d26b5cf7a5253537f245097e0b36362b77abb')
SHA = {
    'piper/hu_HU-anna-medium.onnx': '134086669d0c0565672a4d9db812d8a8578d8dfc8f675a3f730456cf535bd1f2',
    'piper/hu_HU-berta-medium.onnx': 'dfab34c778ca19b3c8aa9a87dc1f542def96810419920f51330567093068478b',
    'piper/hu_HU-imre-medium.onnx': 'bcec8e6e5404baca0fcaf2895da4d02d414d3340b9f80bd94a2112b5c67061ae',
    'buzz-uz/model.safetensors': '3b865a37e87125d7f5de0140f837be6b6f76dcd549c44725b7707e67e2e9793f',
    'mtl/conds.pt': '6552d70568833628ba019c6b03459e77fe71ca197d5c560cef9411bee9d87f4e',
    'mtl/s3gen.pt': '9b9ff07e60b20c136e2b1b3d7563a24604e8d2c4c267888d1ee929dd0151d2a3',
    'mtl/t3_mtl23ls_v2.safetensors': 'b1237586127ce98e7800a68e49938eb5092846862aabcb6e17b2fda7889a6c75',
    'mtl/ve.pt': '4b16d836bc598509860f6fa068165a8bb5e9ac84f05582dfcf278a5a372879f1',
    'neon/hr/config.json': 'cc087a9f5740eca7ddf5c5edbda941ca40eb5a1dd48d22d958c0e6343132cbe5',
    'neon/hr/language_ids.json': 'c8900173946f87b2a49a5c9f7d81598eec9465cbe2e0a08e32c9f3cab715cd81',
    'neon/hr/model_file.pth.tar': '0ea69f52289742b86492efe1efee427b9c4ff0ce3a0c5de475ecc0b0d00f32c5',
    'neon/hr/speaker_ids.json': '655b8833074a454635faf29b81724473971ea2d4d7bcf8cde3070573a5e9f140',
    'neon/lt/config.json': '80fda20241bb7e079ec93c5e695c2167082b1c1d2f6936e6ddb69096172a645a',
    'neon/lt/language_ids.json': '5d036db6b7d4a5ab78f7133fb3c18a12de2333e2c5b3eaef716c163b1f34f7c0',
    'neon/lt/model_file.pth.tar': 'a202345ad7a0c968abb37750e42839c63f70585e5778538bd3516b025c03ba2d',
    'neon/lt/speaker_ids.json': '9bcae62e6970e7d67947f6a7c5062a99e942de51c51dd8014bd58c0ed0e97b1d',
    'piper/bg_BG-dimitar-medium.MODEL_CARD': '88fd2a9181a24bb4dbd21b76e2f8aad9eafb43fd1d78cd1ef4a5bbd0ac2eb6f8',
    'piper/bg_BG-dimitar-medium.onnx': '2305bc55def71c799fbfc866d15415f57a3465097b7bf9be41a14a26574ad6f3',
    'piper/bg_BG-dimitar-medium.onnx.json': '5e604812cfc68864643ae2b76bdfaea24142afb21f1830f099f2362a3280d514',
    'piper/cs_CZ-jirka-medium.MODEL_CARD': 'c78a2da422eef121685d066d7c3b0ad1ce28394ba279dbd7b8c2e02b6e6ac74d',
    'piper/cs_CZ-jirka-medium.onnx': '9bc0b76bb8f26e1d542bf7ed2ce8a6c764605a5f6edcc7663bd637d0b684c5d9',
    'piper/cs_CZ-jirka-medium.onnx.json': '0f3e02a631b1c17b4d6bb2fda7f113d5d52788c6494884f4e376b4b6f50cea1e',
    'piper/cs_CZ-kasandra-medium.MODEL_CARD': '328794737f2a0d0f8111f5c628a9965e9924712e55a0e9f50100f9dd3c34f639',
    'piper/cs_CZ-kasandra-medium.onnx': '09d08aa23691ed2d53fb3db242cfe82b189adf9c1812dd5fe928b5789ed76df7',
    'piper/cs_CZ-kasandra-medium.onnx.json': '5039f9e49def4f4f8438db031868800a13bf4c6246b62afdb0947f4c5478770e',
    'piper/kk_KZ-issai-high.MODEL_CARD': '1b0704348a17a5f84fba84caa20d14a116eea9953bb9bc147ada4234d18687a2',
    'piper/kk_KZ-issai-high.onnx': '4dee767c893e8535da821447d12cb030e3569e11254c14030a1da5d8b2222c16',
    'piper/kk_KZ-issai-high.onnx.json': 'eb145ac8712b87beda9f0266e95b98cad76acce89d4626cd8b1408234e9842f0',
    'piper/ro_RO-mihai-medium.MODEL_CARD': '40fc63296c26be3d826390102a39e6e90b299b6431210c33a368338a3f9f2a8b',
    'piper/ro_RO-mihai-medium.onnx': 'ac9e1be65c059279c53500f11e8c276657c7e48a2d33b733add35dbe75748e29',
    'piper/ro_RO-mihai-medium.onnx.json': '676076b40563fd494fca394265b0a90f9a984f2949b89ed3c83447917b3e8f3a',
    'uz/adapter/README.md': '4b4782a83af2f2daefdc0c48a0b2431f2305e1c18c8b87cd760a7708adb10ec6',
    'uz/adapter/adapter_config.json': 'fe9d0e62cd1e208dd322e72ad0769b6d4fb793d0eb5dc32581a23f22c737927d',
    'uz/adapter/adapter_model.safetensors': '25f840509f5c4b684bfa3cbe4cd3a187a844c1dff41832dc7ee5057218dd8202',
    'uz/adapter/uz_normalize.py': '2c24447b48b1e88f8e39f5dd644245ff4c7a28eefa594aa7e08f1c637dd6b694',
    'uz/base/conds.pt': '6552d70568833628ba019c6b03459e77fe71ca197d5c560cef9411bee9d87f4e',
    'uz/base/s3gen.safetensors': '2b78103c654207393955e4900aac14a12de8ef25f4b09424f1ef91941f161d4e',
    'uz/base/t3_cfg.safetensors': '914cb1696f47527fe8852ca8f1fe1fa63cb34f76f9c715e84e067b744dd0da81',
    'uz/base/tokenizer.json': '69632f47220a788a52ce2661d096453c5655e9bf25289d89a8d832c46ee07dbf',
    'uz/base/ve.safetensors': 'f0921cab452fa278bc25cd23ffd59d36f816d7dc5181dd1bef9751a7fb61f63c',
}
PIPER = {'ro_RO-mihai-medium': 'ro/ro_RO/mihai/medium/', 'bg_BG-dimitar-medium': 'bg/bg_BG/dimitar/medium/',
         'cs_CZ-jirka-medium': 'cs/cs_CZ/jirka/medium/', 'cs_CZ-kasandra-medium': 'cs/cs_CZ/kasandra/medium/',
         'kk_KZ-issai-high': 'kk/kk_KZ/issai/high/'}

def sha256(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for b in iter(lambda: f.read(1 << 20), b''):
            h.update(b)
    return h.hexdigest()

def get(repo, remote, local):
    out = f'{D}/{local}'
    if os.path.exists(out) and (SHA[local] is None or sha256(out) == SHA[local]):
        return
    os.makedirs(os.path.dirname(out), exist_ok=True); tmp = out + '.part'
    with urllib.request.urlopen(f'https://huggingface.co/{repo}/resolve/{REV[repo]}/{remote}', timeout=600) as r, open(tmp, 'wb') as f:
        while True:
            b = r.read(1 << 20)
            if not b:
                break
            f.write(b)
    got = sha256(tmp)
    if SHA[local] is not None and got != SHA[local]:
        os.remove(tmp); sys.exit(f'{local}: sha256 {got}, not the pinned {SHA[local]}')
    os.replace(tmp, out); print('got', local, os.path.getsize(out), flush=True)

if '--buzz' in sys.argv:
    # (BuzzASR/uzbek, MIT: Whisper large-v3 fine-tuned for Uzbek, the ear that judges the Uzbek takes (Whisper's own Uzbek is
    # too poor to tell a good take from a bad one). The weights by sha256; the small text files by the pinned revision)
    for f in ('config.json', 'generation_config.json', 'preprocessor_config.json', 'tokenizer.json', 'tokenizer_config.json',
              'special_tokens_map.json', 'added_tokens.json', 'vocab.json', 'merges.txt', 'normalizer.json', 'model.safetensors'):
        SHA.setdefault(f'buzz-uz/{f}', None)
        get('BuzzASR/uzbek', f, f'buzz-uz/{f}')
    print('GET DONE'); sys.exit(0)

if '--hu' in sys.argv:
    # (Hungarian, added 2026-12-25: Piper's hu_HU voices, CC0 data; imre from the rdh base (CC0), anna and berta from
    # hifi_tts_92 (CC BY 4.0). The weights by sha256, the json and model cards by the pinned revision)
    PIPER = {f'hu_HU-{n}-medium': f'hu/hu_HU/{n}/medium/' for n in ('imre', 'anna', 'berta')}
    for name, p in PIPER.items():
        SHA.setdefault(f'piper/{name}.onnx.json', None); SHA.setdefault(f'piper/{name}.MODEL_CARD', None)
for name, p in PIPER.items():
    for ext in ('.onnx', '.onnx.json'):
        get('rhasspy/piper-voices', p + name + ext, f'piper/{name}{ext}')
    get('rhasspy/piper-voices', p + 'MODEL_CARD', f'piper/{name}.MODEL_CARD')
for l in ('hr', 'lt'):
    for f in ('config.json', 'model_file.pth.tar', 'speaker_ids.json', 'language_ids.json'):
        get(f'neongeckocom/tts-vits-cv-{l}', f, f'neon/{l}/{f}')
if '--uz' in sys.argv:
    for f in ('adapter_model.safetensors', 'adapter_config.json', 'scripts/uz_normalize.py', 'README.md'):
        get('UAzimov/Uzbek-tts-chatterbox', f, f'uz/adapter/{os.path.basename(f)}')
    for f in ('t3_cfg.safetensors', 's3gen.safetensors', 've.safetensors', 'conds.pt'):
        get('ResembleAI/chatterbox', f, f'uz/base/{f}')
    get('ResembleAI/chatterbox', 'grapheme_mtl_merged_expanded_v1.json', 'uz/base/tokenizer.json')
    mark = f'{D}/toolkit/COMMIT'
    if not (os.path.exists(mark) and open(mark).read().strip() == TOOLKIT[0]):
        b = urllib.request.urlopen(f'https://codeload.github.com/gokhaneraslan/chatterbox-finetuning/zip/{TOOLKIT[0]}', timeout=300).read()
        if hashlib.sha256(b).hexdigest() != TOOLKIT[1]:
            sys.exit('toolkit zip: sha256 differs from the pinned one')
        z = zipfile.ZipFile(io.BytesIO(b)); root = z.namelist()[0].split('/')[0]
        for n in z.namelist():
            rel = n[len(root) + 1:]
            if n.endswith('/') or not rel or '..' in rel.split('/'):
                continue
            os.makedirs(os.path.dirname(f'{D}/toolkit/{rel}') or '.', exist_ok=True)
            open(f'{D}/toolkit/{rel}', 'wb').write(z.read(n))
        open(mark, 'w').write(TOOLKIT[0] + '\n'); print('got toolkit', TOOLKIT[0])
if '--mtl' in sys.argv:
    # (Chatterbox Multilingual, MIT: a candidate for the Serbian, Croatian and Lithuanian lines, read in a related language's
    # letters, when NeonGecko's voices drop their first sounds)
    for f in ('ve.pt', 't3_mtl23ls_v2.safetensors', 's3gen.pt', 'conds.pt'):
        get('ResembleAI/chatterbox', f, f'mtl/{f}')
    SHA['mtl/grapheme_mtl_merged_expanded_v1.json'] = SHA['uz/base/tokenizer.json']
    get('ResembleAI/chatterbox', 'grapheme_mtl_merged_expanded_v1.json', 'mtl/grapheme_mtl_merged_expanded_v1.json')
print('GET DONE')
