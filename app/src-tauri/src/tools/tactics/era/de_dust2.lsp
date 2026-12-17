lsp 1
book t mix
book t pistol name=Pistol long A
book t pistol name=compLexity pistol short A
book t won name=Anti-eco: start deep
book t lost name=Force long A
book t gun name=compLexity default split
book t gun name=SoA slow mid to A
book t gun name=Verge: AWPs pick mid
book t gun name=compLexity strat long take
book t gun name=2-3 split A
book t gun name=Spread
book t gun name=mousesports spread to mid and cat
book t gun name=Eco rush B
book t gun name=Eco rush long
book t last name=2-3 split A
book t pistol name=Bootman pistol fake to long A
book t pistol name=3D pistol cat
book t gun name=3D 1-3-1
book t gun name=fnatic spread default
book t gun name=SK default
book t gun name=Save fake: fake A, plant B
book t gun name=wNv diversion B to cat
book t gun name=zEx 3 long rush
book t gun name=zEx all cat rush
book t gun name=Demo: mid to cat, A short
book t gun name=Demo: mid to cat, A short
book t gun name=Demo: B through the tunnels
book t gun name=Demo: B through the tunnels
book t gun name=Demo: long A
book t gun name=Demo: long A
book t gun name=Demo: default, collapse A
book t gun name=Demo: default, collapse B
book t gun name=Demo: B rush
book t gun name=Demo: B show, A short
book t gun name=Demo: cat show, B
book t gun name=fnatic 5 long
book t gun name=fnatic 3 long 2 cat blitz
book t gun name=compLexity storm (Derek)
book t gun name=compLexity cat take long A
book t gun name=SK B all five
book t gun name=compLexity taking B
book t gun name=compLexity fake cat hit B
book t gun name=Rival B tunnels creep
book t gun name=fnatic 4 mid, dsn backdoor B
book ct mix
book ct pistol name=CSS pistol 2-2-1
book ct pistol name=compLexity pistol cat push
book ct pistol name=Project_kr pistol mid-heavy
book ct won name=compLexity anti-eco 1-2-2
book ct gun name=3-1-1 A heavy
book ct gun name=Cat open
book ct gun name=2-1-2 strong B
book ct gun name=compLexity default
book ct gun name=compLexity aggressive mid
book ct gun name=Eco stack B
book ct pistol name=Rival pistol cat stack
book ct pistol name=3D pistol 3-2
book ct gun name=Chinese mid control
book ct gun name=EG spawn hugging 2-1-2
book ct gun name=Eco S.W.A.T.
book ct gun name=Eco 2-3 catwalk
book ct gun name=SK save B stack
book ct gun name=Bootman 2-2-1 vs cat
book ct gun name=TEC default
book ct gun name=Team9 conservative, B retake with five
book ct gun name=Demo 3-0-2
book ct gun name=Demo 3-0-2
book ct gun name=Demo 2-1-2
book ct gun name=3-1-1 A heavy
plan t when=pistol often=often src=CSS era=all conf=well id=d2-t1 name=Pistol long A
group 3 for=bomb name=Long
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait throw=flash,he
stop 1400 1550 2
stop 1350 2250 2
stop 1050 2500 96
post 1420 2450 73
post 1350 2250 2
post 1050 2500 96
group 2 job=flank name=Cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop 100 1520 0 do=wait
stop 420 2050 -128
stop 1050 2500 96
post 420 2050 -128
post 330 1650 24
plan t when=pistol src=compLexity era=2005-2007 conf=well id=d2-t2 name=compLexity pistol short A
group 3 move=walk name=Danny Corey Tyler: lower, HE stairs
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112
stop -250 1350 16
stop 100 1520 0 do=wait throw=he,flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
post 1420 2450 73
group 1 for=bomb name=Matt: mid count, then bomb to cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=40
stop 100 1520 0
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
group 1 name=Justin: long sneak
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=hold until=45
stop 1400 1550 2
stop 1350 2250 2
post 1350 2250 2
plan t deadline=65 src=compLexity era=2005-2007 conf=well id=d2-t3 often=often name=compLexity default split
group 2 name=Tunnels
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112 do=wait until=40
stop -250 1350 16 throw=smoke,he
stop 100 1520 0
stop 420 2050 -128
post -400 1665 -128
post 330 1650 24
group 2 for=bomb name=Mid to cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop 100 1520 0 do=wait throw=flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
group 1 for=lurk name=Long lurk
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=hold until=42
stop 1400 1550 2
stop 1350 2250 2
post 1350 2250 2
plan t deadline=70 src=SoA era=2008 conf=well id=d2-t4 often=rarely name=SoA slow mid to A
group 1 name=Long
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=hold until=46
stop 100 1520 0
stop 420 2050 -128 throw=he
stop 1050 2500 96
post 1420 2450 73
group 2 for=bomb name=Mid
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=wait until=44
stop 100 1520 0 do=wait throw=smoke,flash
stop 420 2050 -128 throw=flash
stop 1050 2500 96
post 420 2050 -128
post 1050 2500 96
group 1 for=awp gun=awp name=AWP
stop -650 -750 127
stop -450 0 0 do=hold until=45
stop -250 450 0 do=wait
stop 100 1520 0 do=wait throw=flash
stop 420 2050 -128
post 1350 2250 2
group 1 name=B fake
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait throw=smoke
stop -927 1339 -112
stop -250 1350 16 do=wait throw=flash
stop -400 1665 -128
post -250 1350 16
plan t src=CSS era=all conf=well id=d2-t5 often=rarely name=Verge: AWPs pick mid
finish name=Verge: take B
finish name=Verge: no pick, cat
group 2 for=awp gun=awp name=AWPs
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=40
group 3 gun=rifle name=Rifles
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 do=wait until=40
plan t often=never src=CSS era=all conf=well id=d2-t5b name=Verge: take B
group 3 for=bomb name=Rifles
stop -1676 1032 32
stop -1950 1300 32
stop -1950 1800 8 do=wait throw=flash
stop -1600 2350 1
post -1600 2350 1
post -2050 2700 32
post -1450 2050 0
group 2 gun=awp name=AWPs
stop -250 450 0
stop -927 1339 -112
stop -1950 1800 8 do=wait
stop -2050 2700 32
post -1950 1800 8
plan t often=never src=CSS era=all conf=well id=d2-t5c name=Verge: no pick, cat
group 3 for=bomb name=Cat
stop -250 450 0
stop 100 1520 0 do=wait throw=smoke,flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
group 1 name=Long sneak
stop -1676 1032 32
stop -750 -790 127
stop 650 700 0
stop 800 800 0 do=wait
stop 1400 1550 2
stop 1350 2250 2
post 1350 2250 2
group 1 name=Lower B
stop -1676 1032 32
stop -927 1339 -112 do=hold until=70
post -250 1350 16
plan t deadline=65 src=CSS era=all conf=well id=d2-t6 name=compLexity strat long take
group 1 for=lurk name=B lurk
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112 do=hold until=55
post -250 1350 16
group 1 for=awp gun=awp name=Mid AWP
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=35
stop 100 1520 0
stop 420 2050 -128
stop 1050 2500 96
post 420 2050 -128
group 1 gun=awp name=Pit AWP
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait
stop 1435 420 -91 do=hold until=50
post 1435 420 -91
group 2 for=bomb name=Long
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait throw=flash
stop 1400 1550 2 throw=smoke
stop 1350 2250 2
stop 1050 2500 96
post 1420 2450 73
post 1050 2500 96
plan t deadline=75 src=CSS era=all conf=well id=d2-t7 often=often name=2-3 split A
group 3 for=bomb name=Long
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait throw=flash
stop 1400 1550 2 throw=smoke
stop 1350 2250 2 throw=smoke
stop 1050 2500 96
post 1420 2450 73
post 1350 2250 2
post 1350 2850 127
group 2 name=Cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0 throw=smoke
stop 100 1520 0 do=wait throw=flash
stop 420 2050 -128
stop 1050 2500 96
post 420 2050 -128
post 330 1650 24
plan t src=CSS era=all conf=well id=d2-t8 often=rarely name=Spread
finish name=2-3 split A
finish name=Verge: take B
group 2 name=Long
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=hold until=50
group 2 name=Short
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop 100 1520 0 do=hold until=50
group 1 for=lurk name=B
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=hold until=50
plan t when=broke buy=save src=CSS era=all conf=well id=d2-t9 name=Eco rush B
group 5 name=Everyone
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1800 8 do=wait throw=flash
stop -1600 2350 1
post -1600 2350 1
post -2050 2700 32
plan t when=broke buy=save src=CSS era=all conf=well id=d2-t9b name=Eco rush long
group 5 name=Everyone
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait throw=flash
stop 1400 1550 2
stop 1050 2500 96
post 1050 2500 96
post 1350 2250 2
plan t src=compLexity era=2005-2007 conf=well id=eco-t-antieco name=Anti-eco: start deep
group 2 name=Long
stop -750 -790 127
stop 450 0 0 do=hold until=30
stop 650 700 0
stop 800 800 0 do=wait
stop 1400 1550 2
stop 1050 2500 96
post 1420 2450 73
group 2 for=bomb name=Mid
stop -650 -750 127
stop -450 0 0 do=hold until=30
stop -250 450 0
stop 100 1520 0 do=wait
stop 420 2050 -128
stop 1050 2500 96
post 420 2050 -128
group 1 name=Tunnels
stop -750 -790 127
stop -1950 450 1 do=hold until=30
stop -1676 1032 32
stop -927 1339 -112 do=hold until=70
post -250 1350 16
plan t buy=force src=fnatic era=2006 conf=well id=eco-lost-pistol name=Force long A
group 5 name=Everyone
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait throw=flash,he
stop 1400 1550 2
stop 1350 2250 2
stop 1050 2500 96
post 1420 2450 73
post 1350 2250 2
post 1050 2500 96
post 420 2050 -128
plan t deadline=85 src=mousesports era=2006 conf=well id=p4-d2-mouz ref=GF-PFP-42718 name=mousesports spread to mid and cat
group 1 for=bomb name=gore: long doors, cat bomb
stop -750 -790 127
stop 450 0 0
stop 650 700 0 do=hold until=45
stop -450 0 0
stop -250 450 0 throw=he,smoke
stop 100 1520 0 do=wait until=62
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
group 1 name=PapsT: long peek then mid
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=hold until=30 throw=smoke
stop 650 700 0
stop -250 450 0 do=wait until=62 throw=flash
stop -400 1665 -128 throw=flash
stop 0 2250 -128
post 0 2250 -128
group 1 name=Roman R: lower tunnels
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 throw=smoke
stop -927 1339 -112 do=hold until=50
stop -250 1350 16 throw=he
stop -400 1665 -128 throw=flash
stop 0 2250 -128
stop 600 2300 -97
post 600 2300 -97
group 1 job=entry name=Blizzard: mid doors entry
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112
stop -250 1350 16 do=wait until=62 throw=he
stop -400 1665 -128 throw=smoke,flash
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
post 1350 2250 2
group 1 name=neo: B show then cat
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=hold until=35 throw=flash
stop -927 1339 -112
stop -250 1350 16
stop 100 1520 0 do=wait until=62
stop 420 2050 -128 throw=flash
stop 1050 2500 96
post 420 2050 -128
plan ct when=pistol src=CSS era=all conf=well id=d2-ct-pistol name=CSS pistol 2-2-1
group 2 name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact throw=flash
post -1600 2350 1
group 2 name=Cat
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24 do=hold on=contact throw=flash
post 420 2050 -128
group 1 for=anchor name=Long
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2 do=hold on=contact
post 1050 2500 96
plan ct when=pistol src=compLexity era=2005-2007 conf=well id=d2-ct-colpistol name=compLexity pistol cat push
if contact at=-1600,2350,1 name=compLexity: B retake through tunnels
group 3 name=Corey Matt Danny: cat boost, push
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24 do=hold until=25 throw=flash
stop 420 2050 -128 do=hold on=contact
post 420 2050 -128
group 1 name=Long
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2 do=hold on=contact
post 1050 2500 96
group 1 for=anchor need=1 name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact throw=flash
post -1600 2350 1
plan ct often=often src=CSS era=all conf=well id=d2-ct-311 name=3-1-1 A heavy
group 1 name=Long
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2 do=hold on=contact throw=smoke
post 1400 1550 2
group 2 name=Cat
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128 do=hold on=contact throw=flash
post 420 2050 -128
group 1 for=rotator need=1 name=Mid
stop 0 2250 -128
stop -450 1700 -128 do=hold on=contact
post 0 2250 -128
group 1 for=anchor need=1 name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact throw=flash
post -700 2250 -114
plan ct src=CSS era=all conf=well id=d2-ct-catopen often=rarely name=Cat open
group 2 name=Long
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1420 1150 2 do=hold on=contact throw=smoke
post 1350 2250 2
group 1 for=rotator need=1 name=Mid
stop 0 2250 -128
stop -450 1700 -128 do=hold on=contact
group 1 for=anchor name=B tunnels
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -2016 1943 0 do=hold on=contact throw=flash
post -1600 2350 1
group 1 for=anchor name=B doors
stop 0 2250 -128
stop -700 2250 -114
stop -1100 2300 -24 do=hold on=contact throw=flash
post -1600 2350 1
plan ct often=often src=CSS era=all conf=well id=d2-ct-212 name=2-1-2 strong B
group 1 name=Long
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2 do=hold on=contact
post 1350 2250 2
group 1 name=Cat
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128 do=hold on=contact throw=flash
post 1050 2500 96
group 1 for=rotator need=1 name=Mid
stop 0 2250 -128
stop -450 1700 -128 do=hold on=contact
group 1 for=anchor name=B tunnels
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -2016 1943 0 do=hold on=contact throw=smoke
post -1600 2350 1
group 1 for=anchor name=B doors
stop 0 2250 -128
stop -700 2250 -114
stop -1100 2300 -24 do=hold on=contact throw=flash
post -1600 2350 1
plan ct src=compLexity era=2005-2007 conf=well id=d2-ct-col name=compLexity default
if died=2 at=1050,2500,96 name=compLexity: A retake from CT spawn
group 1 name=Long
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1100 750 0 do=hold until=25 throw=he
stop 1400 1550 2 do=hold on=contact
post 1350 2250 2
group 1 name=Long to cat
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2 do=hold until=20
stop 420 2050 -128 do=hold on=contact
post 1050 2500 96
group 1 name=Cat
stop 0 2250 -128
stop 600 2300 -97
stop 330 1650 24 do=hold on=contact throw=flash
post 420 2050 -128
group 1 for=anchor name=B tunnels
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -2016 1943 0 do=hold on=contact throw=flash
post -1600 2350 1
group 1 for=anchor name=B doors
stop 0 2250 -128
stop -700 2250 -114
stop -1100 2300 -24 do=hold on=contact throw=flash
post -1600 2350 1
plan ct src=compLexity era=2005-2007 conf=well id=d2-ct-col-antieco name=compLexity anti-eco 1-2-2
group 1 name=Long
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1100 750 0 do=hold throw=he
post 1350 2250 2
group 2 name=Mid and cat
stop 0 2250 -128
stop -450 1700 -128 do=hold until=20 throw=he
stop 330 1650 24 do=hold on=contact
post 420 2050 -128
group 1 for=anchor name=B tunnels
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -2016 1943 0 do=hold on=contact throw=he
post -1600 2350 1
group 1 for=anchor name=B doors
stop 0 2250 -128
stop -700 2250 -114
stop -1100 2300 -24 do=hold on=contact throw=flash
post -1600 2350 1
plan ct often=rarely src=compLexity era=2005-2007 conf=well id=d2-ct-colmid name=compLexity aggressive mid
group 2 name=Tunnels push
stop 0 2250 -128
stop -400 1665 -128 throw=smoke
stop -250 1350 16
stop -927 1339 -112 do=hold until=30 on=contact
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact
post -1600 2350 1
group 2 for=rotator name=Mid doors
stop 0 2250 -128
stop -450 1700 -128 do=hold on=contact throw=flash
group 1 for=anchor name=Matt: cat, nade primed
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24 do=hold on=contact throw=he
post 1050 2500 96
plan ct when=broke src=inferred era=all conf=inferred id=eco-ct often=rarely name=Eco stack B
group 5 gun=save name=Stack
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact
post -1600 2350 1
plan ct when=pistol src=Project_kr era=2007 conf=well id=p4-d2-pkr ref=GF-PFP-41770 name=Project_kr pistol mid-heavy
if contact at=1400,1550,2 name=Project_kr: long spotted
if contact at=-1950,1800,8 name=Project_kr: squeeze B
group 1 name=solo: mid then mid box
stop 0 2250 -128
stop -450 1700 -128 do=hold until=20 on=contact
stop -400 1665 -128 do=hold on=contact
post 0 2250 -128
group 1 name=ryu: mid then A cross
stop 0 2250 -128
stop -450 1700 -128 do=hold until=25 on=contact
stop 600 2300 -97 do=hold on=contact
post 0 2250 -128
group 2 name=loki termi: cat
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24 do=hold on=contact
post 420 2050 -128
group 1 for=anchor need=1 name=ssamba: B platform
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -2050 2700 32 do=hold on=contact
post -700 2250 -114
plan ct often=never src=Project_kr era=2007 conf=well id=p4-d2-pkr-r1 name=Project_kr: long spotted
group 2 name=Cat holds
stop 330 1650 24 do=hold on=contact
post 420 2050 -128
group 1 job=flank name=solo flanks long
stop -400 1665 -128
stop -250 1350 16
stop -250 450 0
stop 650 700 0
stop 800 800 0 do=hold on=contact
post 1400 1550 2
group 2 name=Fall to CT spawn
stop 0 2250 -128 do=hold on=contact throw=flash
post 0 2250 -128
plan ct often=never src=Project_kr era=2007 conf=well id=p4-d2-pkr-r2 name=Project_kr: squeeze B
group 1 job=flank name=solo pushes lower B
stop -400 1665 -128
stop -250 1350 16
stop -927 1339 -112 do=hold on=contact
post -927 1339 -112
group 2 name=Cat follows
stop 330 1650 24
stop -450 1700 -128
stop -400 1665 -128
stop -250 1350 16 do=hold on=contact
post -700 2250 -114
group 1 name=ryu helps from mid
stop 600 2300 -97
stop -450 1700 -128 do=hold on=contact
post -700 2250 -114
group 1 name=ssamba holds B
stop -2050 2700 32 do=hold on=contact
post -700 2250 -114
plan t deadline=85 src=Rival era=2004 conf=well id=p5-d2-rival1 ref=GF-5861 name=Rival bait cat
group 3 for=bomb name=Cat bait
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop 100 1520 0 do=hold for=6
stop -250 450 0 do=wait until=60
stop 100 1520 0 throw=flash,flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
post 1420 2450 73
group 2 name=Double doors stack
stop -750 -790 127
stop -450 0 0
stop -250 450 0 throw=smoke,flash
stop -250 1350 16 do=hold until=60
stop 100 1520 0
stop 420 2050 -128
post 330 1650 24
post 420 2050 -128
plan t deadline=80 often=rarely src=Rival era=2004 conf=well id=p5-d2-rival2 ref=GF-5861 name=Rival B tunnels creep
group 2 name=Door smoke
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait until=45
stop -1950 1800 8 throw=smoke
stop -1100 2300 -24
post -1100 2300 -24
post -1450 2050 0
group 3 for=bomb name=Creep
stop -650 -750 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait until=45
stop -1950 1800 8 throw=flash
stop -1600 2350 1
stop -2050 2700 32
post -1600 2350 1
post -2050 2700 32
post -2016 1943 0
plan t src=EG era=2004 conf=well id=p5-d2-eg ref=GF-5870 name=EG 2-2 start
finish name=EG: B
finish name=EG: cat
group 1 for=awp gun=awp name=Lari: AWP mid doors
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=45
group 2 move=walk name=Kolach Tyndale: walk to B
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 do=hold until=45
group 2 name=Stevenson Bechdholt: A side
stop -650 -750 127
stop -450 0 0 do=hold until=45
stop -250 450 0
plan t src=SK era=2004 conf=well id=p5-d2-sk ref=GF-5914 often=rarely name=SK default
finish name=SK: long A
finish name=SK: 1-2-2
group 1 name=B halls watch
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 do=hold until=45
group 1 name=Mid spot
stop -650 -750 127
stop -450 0 0 do=hold until=45
group 1 name=Cat watch
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=45
group 2 name=Long distract
stop -750 -790 127
stop 450 0 0
stop 650 700 0 do=hold until=45 throw=flash
plan t often=never src=SK era=2004 conf=well id=p5-d2-sk-long ref=GF-5914 name=SK: long A
group 4 for=bomb name=Long
stop 650 700 0
stop 800 800 0 do=wait throw=flash
stop 1400 1550 2 throw=smoke,flash
stop 1350 2250 2
stop 1050 2500 96
post 1420 2450 73
post 1350 2250 2
post 1050 2500 96
post 1350 2850 127
group 1 name=Cat
stop -250 450 0
stop 100 1520 0 do=wait
stop 420 2050 -128
stop 1050 2500 96
post 420 2050 -128
plan t often=never src=SK era=2004 conf=well id=p5-d2-sk-122 ref=GF-5914 name=SK: 1-2-2
group 1 job=flank name=B snakes lower halls
stop -1676 1032 32
stop -927 1339 -112 do=hold until=75
post -250 1350 16
group 2 for=bomb name=Cat, bomb
stop -250 450 0
stop 100 1520 0 do=wait throw=he,flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
group 2 name=Long
stop 650 700 0
stop 800 800 0 do=wait throw=flash
stop 1400 1550 2
stop 1350 2250 2
stop 1050 2500 96
post 1420 2450 73
post 1350 2250 2
plan t deadline=75 src=SK era=2004 conf=well id=p5-d2-sk-b ref=GF-5914 often=often name=SK B all five
group 3 for=bomb name=B halls
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1800 8 do=wait throw=smoke,flash
stop -1600 2350 1
stop -2050 2700 32
post -1600 2350 1
post -2050 2700 32
post -2016 1943 0
group 2 name=Doors
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop -250 1350 16
stop -400 1665 -128 do=wait throw=flash
stop -700 2250 -114
stop -1100 2300 -24
stop -1600 2350 1
post -1100 2300 -24
plan t deadline=80 often=normal src=3D era=2005 conf=well id=p5-d2-3d1 ref=GF-29834 name=3D 1-3-1
group 1 name=B fake, mid doors smoke
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 throw=flash
stop -927 1339 -112
stop -250 1350 16 do=hold until=70 throw=smoke
post -250 1350 16
group 2 for=bomb name=Cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop 100 1520 0 do=wait until=50 throw=flash,flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
group 1 name=Rambo: mid for rotators
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop 100 1520 0 do=hold until=75
stop 420 2050 -128
post 330 1650 24
group 1 for=awp gun=awp name=Long dip AWP
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0
stop 1435 420 -91 do=hold until=75
post 1435 420 -91
plan t deadline=80 src=3D era=2005 conf=well id=p5-d2-3d2 ref=GF-29834 name=3D fake B split to B
group 1 name=B fake
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 throw=flash
stop -1950 1300 32 do=hold until=40
stop -1950 1800 8 do=wait
stop -1600 2350 1
post -2050 2700 32
group 2 name=Mid smokes, fake doors split
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop -250 1350 16 do=hold until=40 throw=smoke,smoke
stop -927 1339 -112
stop -1676 1032 32
stop -1950 1800 8 do=wait throw=flash
stop -1600 2350 1
post -2016 1943 0
post -1450 2050 0
group 2 for=bomb name=B halls, bomb
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=hold until=40
stop -1950 1800 8 do=wait throw=flash
stop -1600 2350 1
stop -2050 2700 32
post -1600 2350 1
post -2050 2700 32
plan t deadline=80 src=3D era=2005 conf=well id=p5-d2-3d4 ref=GF-29834 name=3D long A fake to B
group 1 for=awp gun=awp name=shaG: long pit for rotators
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 throw=flash
stop 1435 420 -91 do=hold until=85
post 1435 420 -91
group 1 name=Mid doors smoke
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop -250 1350 16 do=wait until=50 throw=smoke
stop -927 1339 -112
stop -1676 1032 32
stop -1950 1800 8
stop -1600 2350 1
post -1450 2050 0
group 3 for=bomb name=B
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait until=50
stop -1950 1800 8 throw=smoke,flash
stop -1600 2350 1
stop -2050 2700 32
post -1600 2350 1
post -2050 2700 32
post -2016 1943 0
plan t when=pistol src=3D era=2005 conf=well id=p5-d2-3dp ref=GF-29834 name=3D pistol cat
group 1 name=Rambo: B fake
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 do=hold until=35
stop -927 1339 -112
stop -250 1350 16
stop 100 1520 0
stop 420 2050 -128
post 420 2050 -128
group 1 name=Dominator: mid spot
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=35
stop 100 1520 0
stop 420 2050 -128
stop 1050 2500 96
post 1350 2250 2
group 3 move=walk for=bomb name=Slow cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop 100 1520 0 do=wait until=35 throw=flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
post 1420 2450 73
plan t src=fnatic era=2006 conf=well id=p5-d2-fn1 ref=GF-33376 often=rarely name=fnatic spread default
finish name=fnatic 5 long
finish name=fnatic 4 mid, dsn backdoor B
group 1 name=Archi: long
stop -750 -790 127
stop 450 0 0
stop 650 700 0 do=hold until=45
group 2 name=cArn dsn: B
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 do=hold until=45
group 2 name=Tentpole f0rest: mid
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=45
plan t deadline=75 src=fnatic era=2006 conf=well id=p5-d2-fn2 ref=GF-33376 often=often name=fnatic 5 long
group 1 name=Tentpole: mid watch, joins
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=35
stop 450 0 0
stop 650 700 0
stop 800 800 0
stop 1400 1550 2
stop 1350 2250 2
post 1350 2250 2
group 1 job=entry name=Archi: flash over the box
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait throw=flash,smoke
stop 1400 1550 2 throw=flash
stop 1350 2250 2
stop 1050 2500 96
post 1420 2450 73
group 3 for=bomb name=Long
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait throw=smoke
stop 1400 1550 2 throw=flash
stop 1350 2250 2
stop 1050 2500 96 throw=flash
post 1050 2500 96
post 1350 2850 127
plan t deadline=78 src=fnatic era=2006 conf=well id=p5-d2-fn3 ref=GF-33376 name=fnatic 4 mid, dsn backdoor B
group 4 for=bomb name=Mid
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop -250 1350 16 do=wait until=50 throw=smoke
stop -400 1665 -128 throw=flash,flash
stop -700 2250 -114
stop -1100 2300 -24
stop -1600 2350 1
post -1600 2350 1
post -1100 2300 -24
group 1 name=dsn: B halls
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait until=50
stop -1950 1800 8
stop -1600 2350 1
post -2050 2700 32
plan t when=pistol src=fnatic era=2006 conf=well id=p5-d2-fnp ref=GF-33376 name=fnatic pistol slow long
group 3 move=walk for=bomb name=Long, rotate to cat
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=hold until=35
stop 650 700 0
stop -450 0 0
stop -250 450 0
stop 100 1520 0 do=wait until=55 throw=flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
group 1 name=f0rest: flank
stop -650 -750 127
stop -1950 450 1
stop -1676 1032 32 do=hold until=40
stop -927 1339 -112
stop -250 1350 16
stop 100 1520 0 do=wait until=55
stop 420 2050 -128
post 330 1650 24
group 1 name=Mid
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=40
stop 100 1520 0 do=wait until=55
stop 420 2050 -128
post 1350 2250 2
plan t deadline=75 src=WEW era=2005 conf=well id=p5-d2-wew ref=GF-6171 name=WEW 1-2-2 to 4 cat
group 1 name=Long nades
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait until=45
stop 1400 1550 2 throw=smoke,flash
stop 1350 2250 2 throw=flash
stop 1050 2500 96
post 1350 2250 2
group 2 for=bomb name=Mid to cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=wait until=45
stop 100 1520 0 throw=flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
group 2 name=B show to cat
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 do=wait until=45
stop -927 1339 -112
stop -250 1350 16
stop 100 1520 0 throw=flash
stop 420 2050 -128
stop 1050 2500 96
post 330 1650 24
plan t deadline=75 src=GotFrag-Midway era=2004 conf=common id=p5-d2-fake1 ref=GF-5621 name=Fake B, A via cat
group 2 job=bait name=Sell B
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait until=40
stop -1950 1800 8 do=hold for=8 throw=smoke,smoke,flash
post -1950 1800 8
group 3 move=walk for=bomb name=Cat sneak
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop 100 1520 0 do=wait until=40
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
post 1420 2450 73
plan t when=broke buy=save src=GotFrag-Midway era=2004 conf=common id=p5-d2-fake2 ref=GF-5621 often=rarely name=Save fake: fake A, plant B
group 4 job=bait name=Long impact
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait until=35 throw=flash,flash
stop 1400 1550 2 do=hold for=8
post 1400 1550 2
group 1 for=bomb name=B sneak
stop -650 -750 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1800 8 do=wait until=35
stop -1600 2350 1
post -1600 2350 1
plan t when=pistol src=Bootman era=2005 conf=common id=p6-d2-pistolfake ref=GF-29707 name=Bootman pistol fake to long A
group 2 job=bait name=B: survive, force a rotate
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1800 8 throw=flash
stop -1600 2350 1 do=hold for=10
stop -2050 2700 32
post -2050 2700 32
group 1 name=USP flash: mid then cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=30 throw=flash
stop 100 1520 0
stop 420 2050 -128
post 420 2050 -128
post 330 1650 24
group 2 for=bomb name=Long creep
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait until=30
stop 1100 750 0
stop 1400 1550 2
stop 1350 2250 2
stop 1050 2500 96
post 330 1650 24
post 420 2050 -128
plan t deadline=78 often=rarely src=JMC era=2005 conf=well id=p6-d2-jmc ref=GF-31050 name=JMC 4 mid to B backdoor
group 4 for=bomb name=Mid
stop -650 -750 127
stop -450 0 0
stop -250 450 0 throw=smoke
stop -250 1350 16 do=wait throw=flash
stop -400 1665 -128 throw=smoke,flash
stop -700 2250 -114
stop -1100 2300 -24
stop -1600 2350 1
post -1600 2350 1
post -1100 2300 -24
post -2050 2700 32
group 1 name=B halls
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1800 8 do=wait
stop -1600 2350 1
post -2016 1943 0
plan t src=compLexity era=2006 conf=well id=p6-d2-col name=coL spread default
finish name=2-3 split A
finish name=Verge: take B
group 1 for=awp gun=awp name=fRoD: AWP mid
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=45
group 2 name=tr1p Sunman: mid doors and cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop 100 1520 0 do=hold until=45
group 1 for=lurk name=Storm: B flank
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 do=hold until=45
group 1 name=Warden: long flank
stop -750 -790 127
stop 450 0 0
stop 650 700 0 do=hold until=45
plan t often=rarely src=Hacker.GM era=2006 conf=well id=p6-d2-hacker ref=GF-34657 name=Hacker: behind the cat push
group 3 job=flank for=bomb name=Tunnels squeeze
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 do=wait until=35
stop -927 1339 -112 throw=he
stop -250 1350 16
stop 100 1520 0 throw=flash
stop 420 2050 -128
stop 1050 2500 96
post 420 2050 -128
post 1050 2500 96
group 2 name=Long
stop -650 -750 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=hold until=45
stop 1400 1550 2
stop 1350 2250 2
stop 1050 2500 96
post 1420 2450 73
post 1350 2250 2
plan ct when=pistol src=Rival era=2004 conf=well id=p5-d2-rivalct1 ref=GF-5861 name=Rival pistol cat stack
group 3 name=Cat stack
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24 do=hold on=contact throw=flash
post 420 2050 -128
group 2 for=anchor name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact
post -1600 2350 1
plan ct src=Rival era=2004 conf=well id=p5-d2-rivalct2 ref=GF-5861 name=Rival B pair, cat stack
group 2 for=anchor name=hanes masternook: B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -2016 1943 0 do=hold on=contact throw=he,flash
post -1600 2350 1
group 2 name=exodus ph33r: cat
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24 do=hold on=contact throw=flash
post 420 2050 -128
group 1 name=medias: spook long, spot from cat
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2 do=hold until=20 throw=he
stop 420 2050 -128 do=hold on=contact
post 1050 2500 96
plan ct src=EG era=2004 conf=well id=p5-d2-egct1 ref=GF-5870 name=EG spawn hugging 2-1-2
if contact at=1050,2500,96 name=EG: A retake from spawn
group 2 name=Spawn: watch long
stop 0 2250 -128
stop 600 2300 -97 do=hold on=contact
post 600 2300 -97
group 1 for=rotator name=Mid
stop 0 2250 -128
stop -450 1700 -128 do=hold on=contact
group 2 for=anchor name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact throw=flash
post -1600 2350 1
plan ct often=never src=EG era=2004 conf=well id=p5-d2-egrt ref=GF-5870 name=EG: A retake from spawn
group 3 name=Through spawn, bounced flashes
stop 0 2250 -128
stop 600 2300 -97 do=wait throw=flash,flash
stop 800 2650 96
stop 1050 2500 96
post 1050 2500 96
group 2 name=Down cat
stop -450 1700 -128
stop 330 1650 24
stop 420 2050 -128 do=wait throw=flash
stop 1050 2500 96
post 420 2050 -128
plan ct src=EG era=2004 conf=well id=p5-d2-egct2 ref=GF-5870 name=EG B AWP, 3 cat
group 1 for=awp gun=awp name=Lari: B platform AWP
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -2016 1943 0 do=hold on=contact
post -1600 2350 1
group 1 name=Kolach: B doors
stop 0 2250 -128
stop -700 2250 -114
stop -1100 2300 -24 do=hold on=contact throw=he
post -1600 2350 1
group 2 name=Cat
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24 do=hold on=contact throw=flash
post 420 2050 -128
group 1 name=Top of cat, long watch
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128 do=hold on=contact throw=flash
post 1050 2500 96
plan ct src=SK era=2004 conf=well id=p5-d2-skct1 ref=GF-5914 name=SK B colt, A in the site
group 1 name=Fisker: flash the tunnels
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -1950 1800 8 do=hold until=20 throw=flash
stop -1600 2350 1
stop -2016 1943 0 do=hold on=contact
post -1600 2350 1
group 1 name=Potti: window
stop 0 2250 -128
stop -700 2250 -114
stop -1200 2600 133 do=hold on=contact
post -1600 2350 1
group 2 name=Cat spot and flash
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128 do=hold on=contact throw=flash
post 420 2050 -128
group 1 name=Long from the site
stop 0 2250 -128
stop 600 2300 -97
stop 1050 2500 96
stop 1350 2250 2 do=hold on=contact
post 1420 2450 73
plan ct often=rarely src=SK era=2004 conf=well id=p5-d2-skct2 ref=GF-5914 name=SK Titans
group 1 for=awp gun=awp name=AWP: cat ramp, nades
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128 do=hold on=contact throw=he,flash
post 420 2050 -128
group 1 name=Long push, dip
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2
stop 1420 1150 2 do=hold on=contact
post 1350 2250 2
group 1 name=Long push, back to mid
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2 do=hold until=25
stop 0 2250 -128
stop -450 1700 -128 do=hold on=contact
post -450 1700 -128
group 2 for=anchor name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact throw=flash
post -1600 2350 1
plan ct when=pistol src=3D era=2005 conf=well id=p5-d2-3dct1 ref=GF-29834 name=3D pistol 3-2
group 1 name=Volcano: cat
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24 do=hold on=contact
post 420 2050 -128
group 2 name=Method Rambo: long
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2 do=hold on=contact
post 1350 2250 2
group 1 name=shaG: mid
stop 0 2250 -128
stop -450 1700 -128 do=hold on=contact
post -450 1700 -128
group 1 for=anchor name=Dominator: B platform
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -2016 1943 0 do=hold on=contact
post -1600 2350 1
plan ct src=3D era=2005 conf=well id=p5-d2-3dct2 ref=GF-29834 name=3D B pair, solo cat
group 1 for=awp gun=awp name=shaG: B AWP
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -2050 2700 32 do=hold on=contact
post -1600 2350 1
group 1 name=Dominator: B, then close mid
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold until=30 on=contact
stop -450 1700 -128 do=hold on=contact
post -450 1700 -128
group 1 name=Volcano: solo cat pushed up
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24
stop 100 1520 0 do=hold until=25 throw=flash
stop 330 1650 24 do=hold on=contact
post 420 2050 -128
group 2 name=Method Rambo: A ramp, cat backup
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2 do=hold on=contact
post 1050 2500 96
plan ct src=fnatic era=2006 conf=well id=p5-d2-fnct ref=GF-33376 name=fnatic mid-heavy
group 1 name=f0rest: cat
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24 do=hold on=contact
post 420 2050 -128
group 1 name=Archi: long from the ramp
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2 do=hold on=contact
post 1050 2500 96
group 2 for=awp name=dsn Tentpole: AWP mid, first rotator
stop 0 2250 -128
stop -450 1700 -128
stop -400 1665 -128 do=hold on=contact
post -450 1700 -128
group 1 for=anchor need=1 name=cArn: hidden in B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -2050 2700 32 do=hold on=contact
post -1600 2350 1
plan ct src=WEW era=2005 conf=well id=p5-d2-wewct ref=GF-6171 name=WEW passive, aggressive cat
group 1 for=awp gun=awp name=Wilson: B AWP
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -2050 2700 32 do=hold on=contact
post -1600 2350 1
group 1 name=Jout: B doors
stop 0 2250 -128
stop -700 2250 -114
stop -1100 2300 -24 do=hold on=contact
post -1600 2350 1
group 1 gun=awp name=Dias: AWP top of A
stop 0 2250 -128
stop 600 2300 -97
stop 1050 2500 96
stop 1420 2450 73 do=hold on=contact
post 1050 2500 96
group 2 name=Habibi Loh: past the cat stairs
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24
stop 100 1520 0 do=hold until=25 throw=flash
stop 330 1650 24 do=hold on=contact
post 420 2050 -128
plan ct often=rarely src=wNv.GM era=2006 conf=well id=p6-d2-china ref=GF-34657 name=Chinese mid control
group 2 name=Fast cat push
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24
stop 100 1520 0 do=hold until=30 on=contact throw=flash
stop 330 1650 24 do=hold on=contact
post 420 2050 -128
group 1 need=1 name=Best player: mid doors
stop 0 2250 -128
stop -450 1700 -128
stop -400 1665 -128 do=hold on=contact
post -450 1700 -128
group 1 name=Long
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2 do=hold on=contact
post 1050 2500 96
group 1 for=anchor name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact
post -1600 2350 1
plan ct often=rarely src=g3x era=2006 conf=well id=p6-d2-g3x name=g3x long and mid sandwich
group 3 name=Long push
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2 do=hold until=30 throw=flash
stop 800 800 0
stop 650 700 0 do=hold on=contact
post 1400 1550 2
group 2 name=Mid and cat push
stop 0 2250 -128
stop -450 1700 -128 do=hold until=35
stop -400 1665 -128
stop -250 1350 16
stop 100 1520 0 do=hold on=contact throw=flash
post 330 1650 24
plan ct when=broke buy=save src=Rival era=2005 conf=common id=p6-d2-swat ref=GF-29671 often=rarely name=Eco S.W.A.T.
group 4 gun=save name=Cat four, HEs on the peek
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24 do=hold until=25 on=contact throw=he
stop 420 2050 -128 do=hold on=contact
post 420 2050 -128
group 1 gun=save name=Booster: long to T spawn, HE into B
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2
stop 800 800 0
stop 650 700 0
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 throw=he
stop -1950 1800 8 do=hold on=contact
post -1950 1800 8
plan ct when=broke buy=save src=Bootman era=2005 conf=common id=p6-d2-catwalk ref=GF-29671 often=rarely name=Eco 2-3 catwalk
group 3 gun=save name=Mid to cat, HEs
stop 0 2250 -128
stop -450 1700 -128 throw=smoke
stop -400 1665 -128
stop -250 1350 16
stop 100 1520 0 throw=he
stop 330 1650 24 do=hold on=contact
post 420 2050 -128
group 2 gun=save name=Long rush
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2
stop 800 800 0
stop 650 700 0 do=hold on=contact
post 1400 1550 2
plan t often=never src=EG era=2004 conf=well id=p5-d2-eg-b ref=GF-5870 name=EG: B
group 2 for=bomb name=Stevenson Bechdholt: lower tunnel to B
stop -450 0 0
stop -250 450 0
stop -250 1350 16
stop -927 1339 -112
stop -1676 1032 32
stop -1950 1800 8 do=wait throw=smoke,flash
stop -1600 2350 1
post -1600 2350 1
post -2050 2700 32
group 2 name=Kolach Tyndale: B halls
stop -1676 1032 32
stop -1950 1300 32
stop -1950 1800 8 do=wait throw=flash
stop -1600 2350 1
stop -2050 2700 32
post -2016 1943 0
group 1 gun=awp name=Lari: AWP via spawn
stop -250 450 0
stop -450 0 0
stop -1950 450 1
stop -1676 1032 32
stop -1950 1800 8 do=wait
stop -1450 2050 0
post -1950 1800 8
plan t often=never src=EG era=2004 conf=well id=p5-d2-eg-cat ref=GF-5870 name=EG: cat
group 2 for=bomb name=Tyndale Kolach: lower tunnels to cat
stop -1676 1032 32
stop -927 1339 -112
stop -250 1350 16
stop 100 1520 0 do=wait throw=flash,flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
group 2 name=Stevenson Bechdholt: cat
stop -450 0 0
stop -250 450 0
stop 100 1520 0 do=wait throw=flash
stop 420 2050 -128
stop 1050 2500 96
post 1420 2450 73
post 420 2050 -128
group 1 gun=awp name=Lari: follows, watches the doors
stop -250 450 0
stop 100 1520 0 do=wait
stop 330 1650 24 do=hold
post 330 1650 24
plan t deadline=75 src=3D era=2005 conf=well id=p5-d2-3d3 ref=GF-29834 name=3D 1-4 cat
group 4 for=bomb name=Cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0 throw=smoke
stop 100 1520 0 do=wait until=45 throw=flash,flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
post 1420 2450 73
group 1 name=B halls show
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 do=hold until=50
stop -927 1339 -112
stop -250 1350 16
post -250 1350 16
plan t src=fnatic era=2006 conf=well id=p5-d2-fn4 ref=GF-33376 often=often name=fnatic 3 long 2 cat blitz
group 3 name=Long: push the AWP off
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait until=40 throw=smoke
stop 1400 1550 2 throw=flash
stop 1350 2250 2
stop 1050 2500 96
post 1420 2450 73
post 1350 2250 2
group 2 for=bomb name=Cat blitz, bomb
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop 100 1520 0 do=wait until=40 throw=flash,he
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
plan t src=wNv era=2006 conf=well id=p6-d2-wnv ref=GF-34657 name=wNv diversion B to cat
group 2 job=bait name=Draw to B
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1800 8 do=hold for=8 throw=flash
post -1950 1800 8
group 3 for=bomb name=Up cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop 100 1520 0 do=wait until=35 throw=flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
plan ct when=broke buy=save src=SK era=2004 conf=well id=p5-d2-skct0 ref=GF-5914 often=rarely name=SK save B stack
group 4 gun=save name=B stack, mid smoked
stop 0 2250 -128
stop -450 1700 -128 throw=smoke
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact
post -1600 2350 1
group 1 gun=save job=bait name=Doors bait
stop 0 2250 -128
stop -700 2250 -114
stop -1100 2300 -24 do=hold on=contact
post -1600 2350 1
plan ct src=Bootman era=2006 conf=common id=p6-d2-221 ref=GF-32238 often=rarely name=Bootman 2-2-1 vs cat
group 2 name=A
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2 do=hold on=contact
post 1050 2500 96
group 2 name=Mid and cat headstack
stop 0 2250 -128
stop -450 1700 -128
stop -400 1665 -128 do=hold on=contact throw=flash
post -450 1700 -128
group 1 for=anchor name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact
post -1600 2350 1
plan ct often=rarely src=3D era=2006 conf=well id=p6-d2-3danti name=3D anti-strat mid stack
group 3 name=Mid stack
stop 0 2250 -128
stop -450 1700 -128
stop -400 1665 -128 do=hold on=contact
post -450 1700 -128
group 1 name=A
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128 do=hold on=contact
post 1050 2500 96
group 1 for=anchor name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact
post -1600 2350 1
plan ct when=broke buy=save src=3D era=2005 conf=well id=p5-d2-3dct-eco ref=GF-29834 name=3D deagle push B halls
group 3 gun=save name=Push into B halls
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -1950 1800 8 throw=flash
stop -1950 1300 32 do=hold on=contact
post -1950 1800 8
group 2 gun=save name=A
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128 do=hold on=contact
post 1050 2500 96
plan ct often=rarely src=fnatic era=2006 conf=well id=p5-d2-fnct-mix ref=GF-33376 name=fnatic mix: cat and mid push
group 3 name=Push down cat
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24
stop 100 1520 0 do=hold until=30 on=contact throw=flash
stop 330 1650 24 do=hold on=contact
post 420 2050 -128
group 2 name=Up mid
stop 0 2250 -128
stop -450 1700 -128 do=hold until=30
stop -400 1665 -128
stop -250 1350 16 do=hold on=contact throw=flash
post -450 1700 -128
plan t src=zEx era=2003 conf=well id=p4-mp-zex-d2-t ref=GF-5269 often=often name=zEx 3 long rush
group 3 for=bomb name=Long rush
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 throw=flash
stop 1400 1550 2
stop 1350 2250 2
stop 1050 2500 96
post 1050 2500 96
post 1420 2450 73
post 1350 2250 2
group 2 name=Mid
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=30
stop 100 1520 0
stop 420 2050 -128
post 420 2050 -128
plan t src=zEx era=2003 conf=well id=p4-mp-zex-d2-t2 ref=GF-5269 often=rarely name=zEx all cat rush
group 5 for=bomb name=Cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0 throw=smoke
stop 100 1520 0 throw=flash,flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
post 1420 2450 73
plan t when=broke buy=save often=rarely src=TEC era=2003 conf=well id=p4-mp-tec-save ref=GF-5266 name=TEC save: stack in spawn
group 5 gun=save name=Stack in spawn
stop -750 -790 127
stop -650 -750 127 do=hold
post -650 -750 127
plan ct src=GX era=2003 conf=well id=p4-mp-gx-d2-ct ref=GF-5263 name=GX 2 cat, AWP long
group 2 name=Aihama Kim: cat
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24 do=hold on=contact
post 420 2050 -128
group 1 for=awp gun=awp name=Maldonado: AWP long
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2 do=hold on=contact
post 1350 2250 2
group 1 for=rotator name=Mid
stop 0 2250 -128
stop -450 1700 -128 do=hold on=contact
post -450 1700 -128
group 1 for=anchor name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact
post -1600 2350 1
plan ct src=TEC era=2003 conf=well id=p4-mp-tec-d2-ct ref=GF-5266 name=TEC default
if contact at=-1600,2350,1 name=TEC: B retake from outside
group 1 name=Stromberg: mid, double doors
stop 0 2250 -128
stop -450 1700 -128 do=hold on=contact
post -450 1700 -128
group 1 for=anchor name=J.Gilbert: solo B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact
post -700 2250 -114
group 1 gun=rifle name=Mudaly: long, no AWP
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2 do=hold on=contact
post 1350 2250 2
group 2 name=M.Gilbert Moore: cat
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24 do=hold on=contact
post 420 2050 -128
plan ct often=never src=TEC era=2003 conf=well id=p4-mp-tec-d2-rt ref=GF-5266 name=TEC: B retake from outside
group 2 name=Doors, flashes
stop -700 2250 -114
stop -1100 2300 -24 do=wait throw=flash,flash
stop -1600 2350 1
post -1600 2350 1
group 2 job=flank name=Mid, flank through the tunnels
stop -450 1700 -128
stop -400 1665 -128
stop -250 1350 16
stop -927 1339 -112
stop -1676 1032 32
stop -1950 1800 8 do=wait throw=flash
stop -1600 2350 1
post -2050 2700 32
group 1 name=Back off to the window
stop -1200 2600 133 do=wait throw=flash
stop -1600 2350 1
post -1600 2350 1
plan ct src=Team9 era=2003 conf=well id=p4-mp-t9-d2-ct ref=GF-5271 name=Team9 conservative, B retake with five
if contact at=-1600,2350,1 name=Team9: B retake with five
group 1 name=Long: one player
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2 do=hold on=contact
post 1350 2250 2
group 1 name=Vesslan: supports long
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2 do=hold on=contact
post 1050 2500 96
group 3 name=Cat stack, off the stairs
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128 do=hold on=contact throw=flash
post 420 2050 -128
plan ct often=never src=Team9 era=2003 conf=well id=p4-mp-t9-d2-rt ref=GF-5271 name=Team9: B retake with five
group 3 name=Through CT spawn
stop 420 2050 -128
stop 600 2300 -97
stop 0 2250 -128
stop -700 2250 -114 do=wait throw=flash
stop -1100 2300 -24
stop -1600 2350 1
post -1600 2350 1
group 2 name=Mid, through the doors
stop 1350 2250 2
stop 600 2300 -97
stop 0 2250 -128
stop -700 2250 -114 do=wait throw=flash
stop -1600 2350 1
stop -2050 2700 32
post -2050 2700 32
plan t deadline=85 often=rarely src=compLexity era=2006 conf=well id=col06-d2-storm name=compLexity storm (Derek)
group 1 for=lurk name=Tyler: sell a fake, then lurk
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1800 8 do=hold for=5 throw=flash
stop -927 1339 -112
stop -250 1350 16
stop 100 1520 0 do=hold until=70
post 100 1520 0
group 2 job=bait name=Danny Derek: fake B
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 do=wait until=45
stop -1950 1800 8 do=hold for=6 throw=smoke,flash
stop -1676 1032 32
stop -1950 450 1
stop -750 -790 127
stop 450 0 0
stop 650 700 0
post 650 700 0
group 2 for=bomb name=Corey Matt: listen long, then work it
stop -750 -790 127
stop 450 0 0
stop 650 700 0 do=hold until=55
stop 800 800 0 throw=flash
stop 1400 1550 2
stop 1350 2250 2
stop 1050 2500 96
post 1050 2500 96
post 1420 2450 73
plan t deadline=85 src=compLexity era=2006 conf=well id=col06-d2-cat name=compLexity taking catwalk
group 1 name=Matt: long flank
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=hold until=60
stop 1400 1550 2
stop 1350 2250 2
post 1350 2250 2
group 1 for=bomb name=Justin: tunnel-wall smoke, bomb
stop -650 -750 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112 throw=flash,smoke
stop -250 1350 16 do=wait until=45
stop 100 1520 0
stop 420 2050 -128 throw=smoke,flash
stop 1050 2500 96
post 1050 2500 96
group 2 move=walk name=Corey Danny: peek xbox, cat slow
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112
stop -250 1350 16 do=wait until=45 throw=smoke
stop 100 1520 0
stop 330 1650 24
stop 420 2050 -128 throw=flash,he
stop 1050 2500 96
post 1420 2450 73
post 1350 2850 127
group 1 name=Tyler: closet spam, flank, cat flash
stop -650 -750 127
stop -1950 450 1
stop -1676 1032 32 do=hold until=35
stop -927 1339 -112
stop -250 1350 16 do=wait until=45 throw=flash
stop 100 1520 0
post 100 1520 0
plan t deadline=80 often=rarely src=compLexity era=2006 conf=well id=col06-d2-b name=compLexity taking B
group 1 job=entry for=bomb name=Justin: first in, bomb
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait until=50 throw=smoke
stop -1950 1800 8 throw=flash
stop -1600 2350 1
post -1600 2350 1
group 1 job=flank name=Tyler: close flash, closet, flank
stop -650 -750 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait until=50 throw=flash,flash
stop -1676 1032 32 do=hold
post -1676 1032 32
group 1 name=Corey: flash the platform
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait until=50 throw=smoke
stop -1950 1800 8 throw=flash
stop -2016 1943 0
post -2016 1943 0
group 2 name=Matt and smokers: flash over the wall
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait until=50 throw=smoke,smoke
stop -1950 1800 8 throw=flash,flash
stop -2050 2700 32
post -2050 2700 32
post -1450 2050 0
plan t deadline=85 often=rarely src=compLexity era=2006 conf=well id=col06-d2-fakemid name=compLexity fake mid split A
group 1 for=awp gun=awp name=Danny: AWP mid, then long
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=40
stop 450 0 0
stop 650 700 0
stop 800 800 0
stop 1400 1550 2
stop 1350 2250 2
post 1350 2250 2
group 3 for=bomb name=Matt Tyler Corey: smoke CT spawn, cat
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112
stop -250 1350 16 do=wait until=45 throw=smoke,smoke
stop 100 1520 0 throw=flash,he
stop 330 1650 24 throw=flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
group 1 name=Justin: long after the nades
stop -750 -790 127
stop 450 0 0
stop 650 700 0 do=hold until=50
stop 800 800 0 throw=smoke,flash
stop 1400 1550 2
stop 1350 2250 2
stop 1050 2500 96
post 1420 2450 73
plan t deadline=85 often=rarely src=compLexity era=2006 conf=well id=col06-d2-fakecat name=compLexity fake cat hit B
group 1 for=awp gun=awp name=Danny: AWP, B tunnel
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1800 8 do=hold until=55
stop -1600 2350 1
post -2016 1943 0
group 2 for=bomb name=Matt Tyler: B tunnels, bomb
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait until=55 throw=smoke,flash
stop -1950 1800 8 throw=flash
stop -1600 2350 1
stop -2050 2700 32
post -1600 2350 1
post -2050 2700 32
group 1 job=bait name=Corey: lower to cat, xbox smoke
stop -650 -750 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112
stop -250 1350 16 throw=smoke
stop 100 1520 0 do=hold until=50 throw=flash
stop 330 1650 24
stop 420 2050 -128
post 420 2050 -128
group 1 name=Justin: fake long, mid nades, B
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=hold for=5
stop 650 700 0
stop -450 0 0
stop -250 450 0 do=hold until=50 throw=he,flash
stop -927 1339 -112
stop -1676 1032 32
stop -1950 1800 8
stop -1600 2350 1
post -1950 1800 8
plan t deadline=88 often=rarely src=compLexity era=2006 conf=well id=col06-d2-catlong name=compLexity cat take long A
group 2 name=Tyler Corey: lower, xbox smoke, cat
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112
stop -250 1350 16 throw=smoke,he
stop 100 1520 0 do=hold until=55 throw=flash
stop 330 1650 24
stop 420 2050 -128
post 420 2050 -128
group 1 for=awp name=Danny: flash long, corner, pit
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 throw=flash
stop 1100 750 0
stop 1435 420 -91 do=hold
post 1435 420 -91
group 2 for=bomb name=Matt Justin: long, smoke it, to cat
stop -650 -750 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait until=40 throw=flash
stop 1100 750 0 do=hold until=50 throw=smoke
stop 650 700 0
stop -450 0 0
stop -250 450 0
stop 100 1520 0
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 1420 2450 73
plan t deadline=88 often=rarely src=compLexity era=2006 conf=well id=col06-d2-catlongb name=compLexity cat take long A, go B
group 1 for=awp name=Danny: B early, watch pushes
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1800 8 do=hold until=60
stop -1600 2350 1
post -2050 2700 32
group 1 for=bomb name=Tyler: xbox smoke, cat flash, B
stop -650 -750 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112
stop -250 1350 16 throw=smoke,he
stop 100 1520 0 do=hold until=50 throw=flash
stop -927 1339 -112
stop -1676 1032 32
stop -1950 1800 8 do=wait until=60
stop -1600 2350 1
post -1600 2350 1
group 3 job=bait name=Matt Justin Corey: long, cat to A
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 throw=flash
stop 1100 750 0 do=hold until=45 throw=smoke
stop 650 700 0
stop -450 0 0
stop -250 450 0
stop 100 1520 0
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
plan t deadline=88 often=rarely src=compLexity era=2006 conf=well id=col06-d2-dfake name=compLexity cat take double fake
group 2 job=bait name=Justin Corey: cat, ramp smoke, hold
stop -650 -750 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112
stop -250 1350 16
stop 100 1520 0 throw=flash
stop 330 1650 24 do=hold until=55 throw=smoke,flash
stop 100 1520 0 do=hold
post 100 1520 0
group 1 for=bomb name=Danny: flash cat, xbox, bomb to B
stop -750 -790 127
stop -450 0 0
stop -250 450 0 throw=flash
stop -238 905 16 do=hold until=60
stop -250 450 0
stop -450 0 0
stop -1950 450 1
stop -1676 1032 32
stop -1950 1800 8
stop -1600 2350 1
post -1600 2350 1
group 2 name=Tyler Matt: B after the cat boost
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=hold until=55
stop -1950 1800 8 throw=flash,flash
stop -1600 2350 1
stop -2050 2700 32
post -2050 2700 32
post -2016 1943 0
plan ct often=never src=compLexity era=2006 conf=well id=col06-d2-rtb name=compLexity: B retake through tunnels
group 3 job=flank name=Cat trio: flank through the tunnels
stop 420 2050 -128
stop 330 1650 24
stop 100 1520 0
stop -250 1350 16
stop -927 1339 -112
stop -1676 1032 32 throw=flash
stop -1950 1800 8 do=wait
stop -1600 2350 1
post -1600 2350 1
group 1 name=Justin: flashes over the wall
stop 1350 2250 2
stop 600 2300 -97
stop 0 2250 -128
stop -700 2250 -114 do=wait throw=flash,flash
stop -1600 2350 1
post -1100 2300 -24
group 1 name=Tyler: back of B
stop -2050 2700 32 do=wait
stop -1600 2350 1
post -2050 2700 32
plan ct often=never src=compLexity era=2006 conf=well id=col06-d2-rta name=compLexity: A retake from CT spawn
group 2 name=Flash up into the site
stop 330 1650 24
stop 420 2050 -128 do=wait throw=flash,flash
stop 1050 2500 96
post 1050 2500 96
group 3 name=Rush out of spawn, nades on cat
stop 0 2250 -128
stop 600 2300 -97 do=wait throw=he
stop 420 2050 -128
stop 1050 2500 96
post 1350 2250 2
post 1420 2450 73
plan ct often=rarely src=compLexity era=2006 conf=well id=col06-d2-ctmidpush name=compLexity CT mid push
group 2 name=Corey Matt: long take, then mid
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2
stop 800 800 0 do=hold until=35 throw=flash
stop 650 700 0
stop -250 450 0 do=hold on=contact
post -250 450 0
group 2 job=flank name=Justin Tyler: cat, flank T spawn
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24 throw=smoke,flash
stop 100 1520 0 do=hold until=35
stop -250 1350 16
stop -927 1339 -112
stop -1676 1032 32
stop -1950 450 1 do=hold on=contact
post -1950 450 1
group 1 for=awp gun=awp name=Danny: AWP B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -2050 2700 32 do=hold on=contact
post -1600 2350 1
plan ct often=rarely src=compLexity era=2006 conf=well id=col06-d2-cttriple name=compLexity triple boost cat spam
group 1 for=rotator name=Justin: boosts, back to mid
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24 do=hold for=4
stop -450 1700 -128 do=hold on=contact
post -450 1700 -128
group 1 name=Third A player: stays cat
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24
stop 100 1520 0 do=hold until=30 on=contact throw=he
stop 330 1650 24 do=hold on=contact
post 420 2050 -128
group 2 name=Matt Corey: nade, fall back long
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128
stop 330 1650 24
stop 100 1520 0 do=hold until=30 throw=he
stop 420 2050 -128
stop 1350 2250 2
stop 1400 1550 2 do=hold on=contact
post 1350 2250 2
group 1 for=anchor name=Danny: spawn flash, then long
stop 0 2250 -128 throw=flash
stop 600 2300 -97
stop 1350 2250 2 do=hold on=contact
post 1050 2500 96
plan t deadline=65 src=demos-2008 era=all conf=well id=demo-dust2-1 name=Demo: mid to cat, A short
group 4 for=bomb name=Mid to cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop -250 1350 16
stop 100 1520 0 do=wait until=38 throw=flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
post 1420 2450 73
group 1 name=Lower tunnels to cat
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112 do=hold until=28
stop -250 1350 16
stop 100 1520 0 do=wait
stop 420 2050 -128
stop 1050 2500 96
post 420 2050 -128
plan t deadline=60 src=demos-2008 era=all conf=well id=demo-dust2-2 often=often name=Demo: B through the tunnels
group 3 for=bomb name=Tunnels
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait until=33
stop -1950 1800 8 throw=flash
stop -1600 2350 1
post -1600 2350 1
post -2050 2700 32
post -2016 1943 0
group 1 name=Second wave
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait
stop -1950 1800 8
stop -2016 1943 0
post -2016 1943 0
group 1 name=Lower: cut the mid rotation
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=18
stop -250 1350 16
stop -927 1339 -112 do=hold until=40
stop -1676 1032 32
stop -1950 1300 32
stop -1950 1800 8
stop -1600 2350 1
post -1950 1800 8
plan t deadline=55 src=demos-2008 era=all conf=well id=demo-dust2-3 often=often name=Demo: long A
group 4 for=bomb name=Long
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait until=24 throw=flash
stop 1400 1550 2
stop 1350 2250 2
stop 1050 2500 96
post 1420 2450 73
post 1350 2250 2
post 1050 2500 96
group 1 name=Short: hold cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop 100 1520 0 do=hold until=36
stop 420 2050 -128
stop 1050 2500 96
post 420 2050 -128
plan t deadline=65 src=demos-2008 era=all conf=well id=demo-dust2-4 name=Demo: default, collapse A
group 2 name=Long
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait until=38 throw=flash
stop 1400 1550 2
stop 1350 2250 2
stop 1050 2500 96
post 1420 2450 73
post 1350 2250 2
group 2 for=bomb name=Mid
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop -250 1350 16
stop 100 1520 0 do=wait until=38 throw=flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
group 1 name=B show, then lower
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 do=hold until=22
stop -927 1339 -112
stop -250 1350 16
stop 100 1520 0 do=wait
stop 420 2050 -128
post 420 2050 -128
plan t deadline=62 src=demos-2008 era=all conf=well id=demo-dust2-5 often=often name=Demo: default, collapse B
group 2 name=Mid, back through lower
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=18
stop -250 1350 16
stop -927 1339 -112
stop -1676 1032 32
stop -1950 1300 32 do=wait until=36
stop -1950 1800 8 throw=flash
stop -1600 2350 1
post -2050 2700 32
post -2016 1943 0
group 2 for=bomb name=Tunnels
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32 do=hold until=20
stop -1950 1300 32 do=wait until=36
stop -1950 1800 8 throw=flash
stop -1600 2350 1
post -1600 2350 1
post -2050 2700 32
group 1 name=Lower: cut the mid rotation
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=25
stop -250 1350 16
stop -927 1339 -112 do=hold until=45
stop -1676 1032 32
stop -1950 1800 8
post -1950 1800 8
plan t deadline=30 src=demos-2008 era=all conf=well id=demo-dust2-6 often=often name=Demo: B rush
group 5 for=bomb name=Everyone
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait throw=flash
stop -1950 1800 8 throw=flash
stop -1600 2350 1
post -1600 2350 1
post -2050 2700 32
post -2016 1943 0
post -1950 1800 8
plan t deadline=68 src=demos-2008 era=all conf=well id=demo-dust2-7 often=rarely name=Demo: B show, A short
group 2 job=bait name=B fake, back to cat
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 throw=he
stop -1950 1800 8 do=hold for=4
stop -1676 1032 32
stop -927 1339 -112
stop -250 1350 16
stop 100 1520 0 do=wait until=46
stop 420 2050 -128
stop 1050 2500 96
post 420 2050 -128
group 3 for=bomb name=Mid to cat
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop -250 1350 16
stop 100 1520 0 do=wait until=46 throw=flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 1420 2450 73
post 420 2050 -128
plan t deadline=66 src=demos-2008 era=all conf=well id=demo-dust2-8 often=rarely name=Demo: cat show, B
group 2 job=bait name=Cat show, back through lower
stop -650 -750 127
stop -450 0 0
stop -250 450 0
stop -250 1350 16 throw=flash
stop 100 1520 0 do=hold until=24
stop -250 1350 16
stop -927 1339 -112
stop -1676 1032 32
stop -1950 1300 32 do=wait until=42
stop -1950 1800 8 throw=flash
stop -1600 2350 1
post -2050 2700 32
group 3 for=bomb name=Tunnels
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -1950 1300 32 do=wait until=42
stop -1950 1800 8 throw=flash
stop -1600 2350 1
post -1600 2350 1
post -2016 1943 0
post -2050 2700 32
plan ct often=often src=demos-2008 era=all conf=well id=demo-dust2-c1 name=Demo 3-0-2
group 1 name=Long: HE down long
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2
stop 1420 1150 2 do=hold throw=he
post 1350 2250 2
group 1 name=A ramp
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2 do=hold on=contact throw=flash
post 1050 2500 96
group 1 name=Short
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128 do=hold on=contact throw=flash
post 420 2050 -128
group 1 name=B doors: smoke the tunnel
stop 0 2250 -128
stop -700 2250 -114
stop -1100 2300 -24 do=hold throw=smoke
post -1100 2300 -24
group 1 for=anchor name=Back of B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -2050 2700 32 do=hold on=contact throw=flash
post -1600 2350 1
plan ct src=demos-2008 era=all conf=well id=demo-dust2-c2 name=Demo 2-1-2
group 1 name=Long corner: HE
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1400 1550 2 do=hold throw=he
post 1350 2250 2
group 1 name=Short
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128 do=hold on=contact throw=flash
post 420 2050 -128
group 1 for=rotator name=Mid doors
stop 0 2250 -128
stop -450 1700 -128 do=hold on=contact
post -450 1700 -128
group 1 name=B doors: smoke the tunnel
stop 0 2250 -128
stop -700 2250 -114
stop -1100 2300 -24 do=hold throw=smoke
post -1100 2300 -24
group 1 for=anchor name=Back of B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1
stop -2050 2700 32 do=hold on=contact throw=flash
post -1600 2350 1
