@echo off
cd /d F:\ls-dev\voices8
F:\ls-dev\voices8\nv\Scripts\python.exe -u F:\ls-dev\voices8\v8chain.py "2026-12-26 18:00" "uzv v8uz.py lines F:/ls-dev/voices8/jobs_uz.json F:/ls-dev/voices8/res_uz.json" "nv v8mtl.py lines F:/ls-dev/voices8/jobs_full.json F:/ls-dev/voices8/res_mtl.json" "nv v8vc.py bake ro,bg,cs,sr,hr,lt,kk" "vx v8vox.py bake ro,bg,cs,sr,hr,lt,kk" "nv v8mtl.py bake" "uzv v8uz.py bake" "cputts v8spk.py" "cpu pack2g.py S:/ls-agents/voices8/pack/gm_botvoice-2g.zip"
