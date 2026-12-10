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
book t gun name=Eco rush B
book t gun name=Eco rush long
book t slump name=Spread
book t last name=2-3 split A
book ct mix
book ct pistol name=CSS pistol 2-2-1
book ct pistol name=compLexity pistol cat push
book ct won name=compLexity anti-eco 1-2-2
book ct gun name=3-1-1 A heavy
book ct gun name=Cat open
book ct gun name=2-1-2 strong B
book ct gun name=compLexity default
book ct gun name=compLexity aggressive mid
book ct gun name=Eco stack B
book ct slump name=2-1-2 strong B
plan t when=pistol often=often src=CSS era=all conf=well id=d2-t1 name=Pistol long A
group 3 for=bomb name=Long
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait throw=flash,he
stop 1400 1550 2
stop 1350 2250 2
stop 1050 2500 96
post 1150 2440 96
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
group 4 move=walk name=Short
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112
stop -250 1350 16
stop 100 1520 0 do=wait throw=flash
stop 420 2050 -128
stop 1050 2500 96
post 1050 2500 96
post 420 2050 -128
post 1150 2440 96
post 1350 2250 2
group 1 name=Mid watch
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=hold until=40
stop 100 1520 0
post 330 1650 24
plan t deadline=75 src=compLexity era=2005-2007 conf=well id=d2-t3 name=compLexity default split
group 2 name=Tunnels
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112 do=wait until=50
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
stop 800 800 0 do=hold until=55
stop 1400 1550 2
stop 1350 2250 2
post 1350 2250 2
plan t deadline=80 src=SoA era=2008 conf=well id=d2-t4 name=SoA slow mid to A
group 1 name=Long
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=hold until=55
stop 100 1520 0
stop 420 2050 -128 throw=he
stop 1050 2500 96
post 1150 2440 96
group 2 for=bomb name=Mid
stop -650 -750 127
stop -450 0 0
stop -250 450 0 do=wait until=50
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
plan t src=CSS era=all conf=well id=d2-t5 name=Verge: AWPs pick mid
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
plan t deadline=70 src=CSS era=all conf=well id=d2-t6 name=compLexity strat long take
group 1 for=lurk name=B lurk
stop -750 -790 127
stop -1950 450 1
stop -1676 1032 32
stop -927 1339 -112 do=hold until=65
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
stop 1435 420 -91 do=hold until=60
post 1435 420 -91
group 2 for=bomb name=Long
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait throw=flash
stop 1400 1550 2 throw=smoke
stop 1350 2250 2
stop 1050 2500 96
post 1150 2440 96
post 1050 2500 96
plan t deadline=75 src=CSS era=all conf=well id=d2-t7 name=2-3 split A
group 3 for=bomb name=Long
stop -750 -790 127
stop 450 0 0
stop 650 700 0
stop 800 800 0 do=wait throw=flash
stop 1400 1550 2 throw=smoke
stop 1350 2250 2 throw=smoke
stop 1050 2500 96
post 1150 2440 96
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
plan t src=CSS era=all conf=well id=d2-t8 name=Spread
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
post 1150 2440 96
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
post 1150 2440 96
post 1350 2250 2
post 1050 2500 96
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
group 3 name=Cat push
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
post 1350 2250 2
group 2 name=Cat
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128 do=hold on=contact throw=flash
post 1050 2500 96
group 1 for=rotator need=1 name=Mid
stop 0 2250 -128
stop -450 1700 -128 do=hold on=contact
group 1 for=anchor need=1 name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact throw=flash
post -1600 2350 1
plan ct src=CSS era=all conf=well id=d2-ct-catopen name=Cat open
group 2 name=Long
stop 0 2250 -128
stop 600 2300 -97
stop 1350 2250 2
stop 1420 1150 2 do=hold on=contact throw=smoke
post 1350 2250 2
group 1 for=rotator need=1 name=Mid
stop 0 2250 -128
stop -450 1700 -128 do=hold on=contact
group 2 for=anchor name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact throw=flash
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
group 2 for=anchor name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact throw=smoke
post -1600 2350 1
plan ct src=compLexity era=2005-2007 conf=well id=d2-ct-col name=compLexity default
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
group 2 for=anchor name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact throw=flash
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
group 2 for=anchor name=B
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact throw=he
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
group 1 for=anchor name=A
stop 0 2250 -128
stop 600 2300 -97
stop 420 2050 -128 do=hold on=contact
post 1050 2500 96
plan ct when=broke src=inferred era=all conf=inferred id=eco-ct name=Eco stack B
group 5 gun=save name=Stack
stop 0 2250 -128
stop -700 2250 -114
stop -1600 2350 1 do=hold on=contact
post -1600 2350 1
