lsp 1
book t mix
book t pistol name=CSS pistol A at 0:40 (mill)
book t won name=Era-style: anti-eco spread
book t lost name=compLexity early buy kitty (mill)
book t gun name=CSS default A at 0:40 (mill)
book t gun name=CSS strong kitty (mill)
book t gun name=CSS A sewer (mill)
book t gun name=CSS fake A, take B (mill)
book t gun name=compLexity default 2-2-1 (mill)
book t gun name=ESC: A through mid and right ramp
book t gun name=compLexity eco (mill)
book t gun name=TUSCAN-05: fast B over the bridge
book t last name=CSS fake A, take B (mill)
book t gun name=Demo: kitty to A
book t gun name=Demo: kitty to A
book t gun name=Demo: banana to B
book t gun name=Demo: banana to B
book t gun name=Demo: A rush, kitty and mid
book t gun name=Demo: default, collapse A
book t gun name=Demo: kitty show, B
book ct mix
book ct pistol name=compLexity pistol (mill)
book ct won name=compLexity anti-eco 2-1-2 (mill)
book ct gun name=CSS default (mill)
book ct gun name=CSS setup C: sewer man (mill)
book ct gun name=compLexity mid push (mill)
book ct gun name=Community: B banana AWP, link held
book ct gun name=Era-style: eco stack A
book ct gun name=Demo 3-0-2
book ct gun name=Demo 4-0-1
book ct gun name=compLexity standard 2-1-2 (mill)
book ct gun name=Demo 3-0-2
plan t when=pistol src=CSS id=tusc-t1 era=2005-2012 conf=inferred ref=mill-reuse name=CSS pistol A at 0:40 (mill)
group 2 for=bomb name=Kitty pair
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136 do=wait until=30
stop 920 1200 80
stop 920 700 80
stop 1150 450 80 do=hold until=45
stop 1350 150 136 throw=flash
stop 1050 -250 192
stop 576 -420 192
post 576 -420 192
post 1050 -250 192
group 2 name=Mid pair
stop -114 2345 144
stop -450 1450 64
stop -450 950 80
stop 100 700 80 do=wait until=30
stop 100 300 136 do=hold until=45
stop 100 -200 192 throw=flash
stop 150 -450 192
stop 576 -420 192
post 150 -450 192
post 650 -700 192
group 1 job=flank name=West flank
stop -114 2345 144
stop -950 2150 113
stop -850 1700 66
stop -900 750 80 do=hold until=45
stop 100 700 80
stop 100 300 136 do=hold until=45
stop 100 -200 192
post 100 -200 192
plan t deadline=62 often=often src=CSS id=tusc-t2 era=2005-2012 conf=inferred ref=mill-reuse name=CSS default A at 0:40 (mill)
group 2 for=bomb name=Kitty
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136 do=wait until=30
stop 920 1200 80
stop 920 700 80
stop 1150 450 80 do=hold until=42
stop 1350 150 136 throw=flash
stop 1050 -250 192
stop 576 -420 192
post 576 -420 192
post 1050 -250 192
group 1 name=Mid smoke
stop -114 2345 144
stop -450 1450 64
stop -450 950 80
stop 100 700 80 do=wait until=30 throw=smoke
stop 100 300 136 do=hold until=42
stop 100 -200 192 throw=flash
stop 150 -450 192
stop 576 -420 192
post 150 -450 192
group 2 for=awp name=Mid pick and cover
stop 300 2300 192
stop 250 1500 64
stop 100 700 80 do=hold until=42
stop 100 300 136
stop 100 -200 192
stop 576 -420 192
post 650 -700 192
plan t deadline=62 src=CSS id=tusc-t3 era=2005-2012 conf=inferred ref=mill-reuse name=CSS strong kitty (mill)
group 3 for=bomb name=Kitty
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136 do=wait until=30
stop 920 1200 80
stop 920 700 80
stop 1150 450 80 do=hold until=42
stop 1350 150 136 throw=flash,smoke
stop 1050 -250 192
stop 576 -420 192
post 576 -420 192
post 1050 -250 192
post 650 -700 192
group 1 name=Mid
stop -114 2345 144
stop -450 1450 64
stop -450 950 80
stop 100 700 80 do=wait until=30
stop 100 300 136 do=hold until=42
stop 100 -200 192 throw=flash
stop 576 -420 192
post 150 -450 192
group 1 for=lurk name=B watch
stop -114 2345 144
stop -950 2150 113
stop -850 1700 66
stop -900 750 80 do=hold until=45
stop -850 250 143
post -850 250 143
plan t deadline=62 src=CSS id=tusc-t4 era=2005-2012 conf=inferred ref=mill-reuse name=CSS A sewer (mill)
group 1 for=lurk name=Sewer under A
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136
stop 920 1200 80
stop 1300 1000 -96
stop 1325 600 -96 do=hold until=40
stop 1650 -200 -65
stop 1250 -650 32
stop 650 -700 192 throw=flash,smoke
stop 576 -420 192
post 650 -700 192
group 3 for=bomb name=Kitty push
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136 do=wait until=30
stop 920 1200 80
stop 920 700 80
stop 1150 450 80 do=hold until=42
stop 1350 150 136 throw=flash
stop 1050 -250 192
stop 576 -420 192
post 576 -420 192
post 1050 -250 192
group 1 name=Mid
stop -114 2345 144
stop -450 1450 64
stop -450 950 80
stop 100 700 80
stop 100 300 136 do=hold until=42
stop 100 -200 192 throw=flash
stop 150 -450 192
stop 576 -420 192
post 150 -450 192
plan t deadline=66 limit=1 src=CSS id=tusc-t5 era=2005-2012 conf=inferred ref=mill-reuse name=CSS fake A, take B (mill)
group 1 name=Kitty fake
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136 do=wait until=25
stop 920 1200 80
stop 920 700 80
stop 1150 450 80 do=hold until=34 throw=flash,smoke
stop 1350 150 136 do=hold until=40 throw=flash
stop 1050 -250 192 do=hold on=contact
post 1050 -250 192
group 2 name=Mid smoke, cross to the link
stop -114 2345 144
stop -450 1450 64
stop -450 950 80
stop 100 700 80 do=wait until=25
stop 100 300 136 do=hold until=35 throw=smoke,flash
stop 100 700 80
stop -900 750 80
stop -850 250 143 do=wait
stop -550 -150 256
stop -1000 -450 240
stop -1784 -492 240
post -1000 -450 240
post -1784 -492 240
group 2 for=bomb name=Banana with the bomb
stop -114 2345 144
stop -950 2150 113
stop -850 1700 66
stop -900 750 80 do=hold until=38
stop -1450 450 107
stop -1825 125 211 do=wait throw=flash
stop -1800 -150 239
stop -1784 -492 240
post -1784 -492 240
post -1850 -750 240
post -1800 -150 239
plan t when=broke buy=save src=compLexity id=tusc-t6 era=2005-2012 conf=inferred ref=mill-reuse name=compLexity eco (mill)
group 2 for=bomb name=Bomb pair: mid, wait
stop -114 2345 144
stop -450 1450 64
stop -450 950 80
stop 100 700 80 do=hold until=55
stop 100 300 136
stop 100 -200 192 throw=flash
stop 576 -420 192
post 576 -420 192
post 150 -450 192
group 1 job=bait name=Draw at the link
stop -114 2345 144
stop -950 2150 113
stop -850 1700 66
stop -900 750 80
stop -850 250 143 do=hold until=50
post -850 250 143
group 2 name=Kitty storm
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136
stop 920 1200 80
stop 920 700 80
stop 1150 450 80 do=hold until=50
stop 1350 150 136
stop 1050 -250 192
stop 576 -420 192
post 1050 -250 192
plan t buy=force src=compLexity id=tusc-t7 era=2005-2012 conf=inferred ref=mill-reuse name=compLexity early buy kitty (mill)
group 3 for=bomb name=Climb kitty
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136 do=hold until=35
stop 920 1200 80
stop 920 700 80
stop 1150 450 80 do=wait
stop 1350 150 136 throw=flash
stop 1050 -250 192
stop 576 -420 192
post 576 -420 192
post 1050 -250 192
post 650 -700 192
group 2 name=Flash mid, fall back
stop -114 2345 144
stop -450 1450 64
stop -450 950 80
stop 100 700 80 throw=flash
stop 100 300 136 do=hold until=45 throw=smoke
stop 100 700 80
stop 250 1500 64
stop 825 1650 136
stop 920 1200 80
stop 1150 450 80
stop 1050 -250 192
post 1050 -250 192
plan t deadline=80 often=often src=compLexity id=tusc-t8 era=2005-2012 conf=inferred ref=mill-reuse name=compLexity default 2-2-1 (mill)
group 2 name=Centre hold
stop -114 2345 144
stop -450 1450 64
stop -450 950 80
stop 100 700 80 do=hold until=60
stop 100 300 136 throw=flash
stop 100 -200 192
stop 576 -420 192
post 150 -450 192
group 2 for=bomb name=Kitty and mid watch
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136
stop 920 1200 80
stop 920 700 80
stop 1150 450 80 do=hold until=60
stop 1350 150 136 throw=flash
stop 1050 -250 192
stop 576 -420 192
post 576 -420 192
post 1050 -250 192
group 1 for=lurk name=Sewer lurk, read A
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136
stop 920 1200 80
stop 1300 1000 -96
stop 1325 600 -96 do=hold until=55
stop 1650 -200 -65
stop 1250 -650 32
post 650 -700 192
plan t deadline=62 src=ESC era=2012 conf=common id=tusc-esc ref=SK-FreshPots-9-10 name=ESC: A through mid and right ramp
group 3 for=bomb name=Mid to the right ramp
stop -114 2345 144
stop -450 1450 64
stop -450 950 80
stop 100 700 80
stop 100 300 136 do=wait until=40 throw=smoke
stop 100 -200 192 throw=flash
stop 150 -450 192
stop 576 -420 192
post 576 -420 192
post 150 -450 192
post 650 -700 192
group 1 name=Kitty
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136
stop 920 1200 80
stop 920 700 80
stop 1150 450 80 do=hold until=40
stop 1350 150 136 throw=flash
stop 1050 -250 192
stop 576 -420 192
post 1050 -250 192
group 1 job=flank name=NEO: flank through B
stop -114 2345 144
stop -950 2150 113
stop -850 1700 66
stop -900 750 80
stop -1450 450 107
stop -1825 125 211 do=hold until=44
stop -1800 -150 239
stop -1850 -750 240
stop -1300 -1050 241
stop -600 -1050 238
post -600 -1050 238
plan t src=TUSCAN-05 era=2005-2012 conf=common id=p5-tuscan ref=TUSCAN-05 name=TUSCAN-05: fast B over the bridge
group 4 for=bomb name=Stairs, window room, bridge
stop -114 2345 144
stop -950 2150 113
stop -850 1700 66
stop -900 750 80
stop -1450 450 107 do=wait throw=flash
stop -1825 125 211 throw=flash
stop -1800 -150 239
stop -1784 -492 240
post -1784 -492 240
post -1800 -150 239
post -1850 -750 240
group 1 name=Mid-to-B link
stop -114 2345 144
stop -950 2150 113
stop -850 1700 66
stop -900 750 80
stop -850 250 143 do=hold until=25
stop -550 -150 256
stop -1000 -450 240
post -1000 -450 240
plan t src=era-style era=all conf=inferred id=tusc-era-antieco name=Era-style: anti-eco spread
group 2 for=bomb name=Kitty
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136 do=hold until=30
stop 920 1200 80
stop 920 700 80
stop 1150 450 80 do=hold until=55 on=contact
stop 1350 150 136
stop 1050 -250 192
stop 576 -420 192
post 576 -420 192
group 2 name=Mid
stop -114 2345 144
stop -450 1450 64
stop -450 950 80
stop 100 700 80 do=hold until=30
stop 100 300 136 do=hold until=55 on=contact
stop 100 -200 192
stop 576 -420 192
post 150 -450 192
group 1 for=lurk name=B link
stop -114 2345 144
stop -950 2150 113
stop -850 1700 66
stop -900 750 80
stop -850 250 143 do=hold until=55 on=contact
post -850 250 143
plan ct often=rarely src=CSS id=tusc-ct1 era=2005-2012 conf=inferred ref=mill-reuse name=CSS default (mill)
group 2 name=A ramp M4s
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 300 -650 192
stop 576 -420 192
stop 820 -430 192 do=hold on=contact throw=flash
post 576 -420 192
group 1 for=rotator need=1 name=A-side mid
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop -120 -540 192 do=hold on=contact
post 150 -450 192
group 1 name=B-side mid: the link
stop -113 -1689 240
stop 0 -1150 216
stop -600 -1050 238
stop -1000 -450 240
stop -550 -150 256 do=hold on=contact
post -1000 -450 240
group 1 for=awp gun=awp name=B AWP
stop -113 -1689 240
stop 0 -1150 216
stop -600 -1050 238
stop -1300 -1050 241
stop -1784 -492 240
stop -1800 -150 239 do=hold on=contact
post -1784 -492 240
plan ct src=CSS id=tusc-ct2 era=2005-2012 conf=inferred ref=mill-reuse often=rarely name=CSS setup C: sewer man (mill)
group 2 name=A ramp
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 300 -650 192
stop 576 -420 192
stop 820 -430 192 do=hold on=contact throw=flash
post 576 -420 192
group 1 name=Sewers
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 300 -650 192
stop 650 -700 192
stop 1250 -650 32 do=hold on=contact
post 650 -700 192
group 1 for=rotator need=1 name=Mid
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop -120 -540 192 do=hold on=contact
group 1 for=anchor gun=awp name=B AWP
stop -113 -1689 240
stop 0 -1150 216
stop -600 -1050 238
stop -1300 -1050 241
stop -1784 -492 240
stop -1800 -150 239 do=hold on=contact
post -1784 -492 240
plan ct when=pistol src=compLexity id=tusc-ct3 era=2005-2012 conf=inferred ref=mill-reuse name=compLexity pistol (mill)
group 1 name=Sewers
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 300 -650 192
stop 650 -700 192
stop 1250 -650 32 do=hold on=contact
post 650 -700 192
group 1 for=rotator need=1 name=Mid
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop -120 -540 192 do=hold on=contact throw=he
post 576 -420 192
group 2 name=Aggressive B link
stop -113 -1689 240
stop 0 -1150 216
stop -600 -1050 238
stop -1000 -450 240
stop -550 -150 256 do=hold on=contact throw=flash
post -1000 -450 240
group 1 for=anchor name=B
stop -113 -1689 240
stop 0 -1150 216
stop -600 -1050 238
stop -1300 -1050 241
stop -1784 -492 240
stop -1800 -150 239 do=hold on=contact
post -1784 -492 240
plan ct src=compLexity id=tusc-ct4 era=2005-2012 conf=inferred ref=mill-reuse name=compLexity anti-eco 2-1-2 (mill)
group 2 name=B link, passive
stop -113 -1689 240
stop 0 -1150 216
stop -600 -1050 238
stop -1000 -450 240
stop -550 -150 256 do=hold on=contact throw=he
post -1784 -492 240
group 1 for=rotator need=1 name=Mid
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop -120 -540 192 do=hold on=contact throw=he
group 1 for=awp name=AWP on the kitty exit
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 300 -650 192
stop 576 -420 192
stop 820 -430 192 do=hold on=contact
post 576 -420 192
group 1 name=Push the sewers
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 300 -650 192
stop 650 -700 192
stop 1250 -650 32
stop 1650 -200 -65 do=hold on=contact
post 650 -700 192
plan ct src=compLexity id=tusc-ct5 era=2005-2012 conf=inferred ref=mill-reuse often=rarely name=compLexity mid push (mill)
group 1 for=anchor name=B end
stop -113 -1689 240
stop 0 -1150 216
stop -600 -1050 238
stop -1300 -1050 241
stop -1784 -492 240
stop -1800 -150 239 do=hold on=contact
post -1784 -492 240
group 1 for=awp name=A end AWP
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 300 -650 192
stop 576 -420 192
stop 820 -430 192 do=hold on=contact
post 576 -420 192
group 3 name=Press mid
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 100 -200 192 throw=flash
stop 100 300 136 do=hold until=30 on=contact
stop -120 -540 192 do=hold on=contact
post 150 -450 192
plan ct often=normal src=compLexity id=tusc-ct6 era=2005-2012 conf=inferred ref=mill-reuse name=compLexity standard 2-1-2 (mill)
group 2 for=anchor name=B: site and banana
stop -113 -1689 240
stop 0 -1150 216
stop -600 -1050 238
stop -1300 -1050 241
stop -1784 -492 240
stop -1800 -150 239 do=hold on=contact throw=flash
post -1784 -492 240
group 1 for=rotator need=1 name=Mid
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop -120 -540 192 do=hold on=contact
post 150 -450 192
group 2 for=awp name=A: kitty exit, box by mid
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 300 -650 192
stop 576 -420 192
stop 820 -430 192 do=hold on=contact throw=flash
post 576 -420 192
plan ct src=community era=2005-2012 conf=common id=tusc-community ref=M:625 often=often name=Community: B banana AWP, link held
group 1 for=awp gun=awp need=1 name=B AWP on the banana
stop -113 -1689 240
stop 0 -1150 216
stop -600 -1050 238
stop -1300 -1050 241
stop -1784 -492 240
stop -1800 -150 239 do=hold on=contact
post -1784 -492 240
group 1 for=rotator need=1 name=Mid-to-B link
stop -113 -1689 240
stop 0 -1150 216
stop -600 -1050 238
stop -1000 -450 240
stop -550 -150 256 do=hold on=contact throw=flash
post -1000 -450 240
group 1 name=Mid
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop -120 -540 192 do=hold on=contact
post 150 -450 192
group 2 name=A
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 300 -650 192
stop 576 -420 192
stop 820 -430 192 do=hold on=contact throw=flash
post 576 -420 192
plan ct when=broke buy=save src=era-style era=all conf=inferred id=tusc-era-cteco often=rarely name=Era-style: eco stack A
group 3 gun=save name=A, HEs
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 300 -650 192
stop 576 -420 192
stop 820 -430 192 do=hold on=contact throw=he
post 576 -420 192
group 1 gun=save name=Mid
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop -120 -540 192 do=hold on=contact
group 1 gun=save name=B
stop -113 -1689 240
stop 0 -1150 216
stop -600 -1050 238
stop -1300 -1050 241
stop -1784 -492 240 do=hold on=contact
post -1784 -492 240
plan t deadline=50 src=demos-2008 era=all conf=well id=demo-tuscan-1 name=Demo: kitty to A
group 4 for=bomb name=Kitty
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136
stop 920 1200 80
stop 920 700 80
stop 1150 450 80 do=wait until=26
stop 1350 150 136 throw=flash
stop 1050 -250 192
stop 576 -420 192
post 576 -420 192
post 1050 -250 192
group 1 name=Sewers
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136
stop 920 1200 80
stop 1300 1000 -96
stop 1325 600 -96
stop 1650 -200 -65 do=wait until=26
stop 1250 -650 32
stop 576 -420 192
post 650 -700 192
plan t deadline=55 src=demos-2008 era=all conf=well id=demo-tuscan-2 name=Demo: banana to B
group 4 for=bomb name=Banana
stop -114 2345 144
stop -950 2150 113
stop -850 1700 66
stop -450 950 80
stop -900 750 80
stop -1450 450 107 do=wait until=30 throw=flash
stop -1825 125 211 throw=flash
stop -1800 -150 239
stop -1784 -492 240
post -1784 -492 240
post -1850 -750 240
group 1 name=Link watch
stop -114 2345 144
stop -950 2150 113
stop -850 1700 66
stop -900 750 80
stop -850 250 143 do=hold until=32
stop -900 750 80
stop -1450 450 107
stop -1825 125 211
stop -1800 -150 239
post -1800 -150 239
plan t deadline=28 src=demos-2008 era=all conf=well id=demo-tuscan-3 name=Demo: A rush, kitty and mid
group 3 for=bomb name=Kitty
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136
stop 920 1200 80
stop 920 700 80 do=wait
stop 1150 450 80
stop 1350 150 136 throw=flash
stop 1050 -250 192
stop 576 -420 192
post 576 -420 192
post 1050 -250 192
group 2 name=Mid
stop -114 2345 144
stop -450 1450 64
stop -450 950 80
stop 100 700 80 do=wait
stop 100 300 136
stop 100 -200 192 throw=flash
stop 150 -450 192
stop 576 -420 192
post 150 -450 192
plan t deadline=52 src=demos-2008 era=all conf=well id=demo-tuscan-4 name=Demo: default, collapse A
group 2 for=bomb name=Kitty
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136
stop 920 1200 80
stop 920 700 80
stop 1150 450 80 do=wait until=32
stop 1350 150 136 throw=flash
stop 1050 -250 192
stop 576 -420 192
post 576 -420 192
group 2 name=Mid
stop -114 2345 144
stop -450 1450 64
stop -450 950 80
stop 100 700 80 do=wait until=32
stop 100 300 136
stop 100 -200 192 throw=flash
stop 150 -450 192
stop 576 -420 192
post 150 -450 192
post 100 -200 192
group 1 name=Banana show, then mid
stop -114 2345 144
stop -950 2150 113
stop -850 1700 66
stop -900 750 80 do=hold until=18
stop -450 950 80
stop 100 700 80 do=wait
stop 100 300 136
stop 100 -200 192
post 100 -200 192
plan t deadline=60 src=demos-2008 era=all conf=well id=demo-tuscan-5 name=Demo: kitty show, B
group 2 job=bait name=Kitty show, back to banana
stop 300 2300 192
stop 450 2000 192
stop 825 1650 136
stop 920 1200 80
stop 920 700 80 do=hold until=20
stop 825 1650 136
stop -450 1450 64
stop -450 950 80
stop -900 750 80
stop -1450 450 107 do=wait
stop -1825 125 211
stop -1784 -492 240
post -1825 125 211
group 3 for=bomb name=Banana
stop -114 2345 144
stop -950 2150 113
stop -850 1700 66
stop -450 950 80
stop -900 750 80
stop -1450 450 107 do=wait until=38 throw=flash
stop -1825 125 211 throw=flash
stop -1800 -150 239
stop -1784 -492 240
post -1784 -492 240
post -1850 -750 240
post -1800 -150 239
plan ct src=demos-2008 era=all conf=well id=demo-tuscan-c1 name=Demo 4-0-1
group 1 name=A east: kitty exit
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 300 -650 192
stop 576 -420 192
stop 820 -430 192 do=hold on=contact throw=flash
post 1050 -250 192
group 1 name=A site
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 300 -650 192
stop 576 -420 192 do=hold on=contact
post 576 -420 192
group 1 name=Mid top: smoke the slope
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop -120 -540 192 do=hold throw=smoke
post 100 -200 192
group 1 for=rotator name=Junction
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192 do=hold on=contact throw=flash
post -100 -600 192
group 1 for=anchor name=B
stop -113 -1689 240
stop 0 -1150 216
stop -600 -1050 238
stop -1300 -1050 241
stop -1784 -492 240 do=hold on=contact throw=flash
post -1784 -492 240
plan ct src=demos-2008 era=all conf=well id=demo-tuscan-c2 often=often name=Demo 3-0-2
group 1 name=A east: kitty exit
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 300 -650 192
stop 576 -420 192
stop 820 -430 192 do=hold on=contact throw=flash
post 1050 -250 192
group 1 name=A site
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop 300 -650 192
stop 576 -420 192 do=hold on=contact
post 576 -420 192
group 1 name=Mid top: smoke the slope
stop -113 -1689 240
stop 0 -1150 216
stop -100 -600 192
stop -120 -540 192 do=hold throw=smoke
post 100 -200 192
group 1 for=anchor name=B site
stop -113 -1689 240
stop 0 -1150 216
stop -600 -1050 238
stop -1300 -1050 241
stop -1784 -492 240 do=hold on=contact throw=flash
post -1784 -492 240
group 1 name=B cross: watch link
stop -113 -1689 240
stop 0 -1150 216
stop -600 -1050 238
stop -1000 -450 240 do=hold on=contact
post -1000 -450 240
