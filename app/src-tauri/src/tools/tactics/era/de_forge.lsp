lsp 1
book t mix
book t pistol name=Era-style: pistol 4-1 B main
book t pistol name=Era-style: pistol mid to A
book t won name=Era-style: anti-eco start deep
book t lost name=Era-style: force B main
book t gun name=Era-style: early mid, then A
book t gun name=Era-style: strong A halls
book t gun name=Era-style: fake A, take B back
book t gun name=FORGE-06: B split rush
book t gun name=Era-style: B rush through the back
book t gun name=Era-style: spread
book t gun name=Era-style: eco rush the back
book t last name=Era-style: fake A, take B back
book t gun name=Era-style: B rush through the back
book ct mix
book ct pistol name=Era-style: pistol 2-1-2
book ct won name=Era-style: anti-eco nade stack
book ct gun name=Era-style: B setup, man on the back
book ct gun name=FORGE-06: 3 B (2 on the back), 2 A
book ct gun name=Era-style: A setup
book ct gun name=Era-style: early mid contest
book ct gun name=Era-style: eco stack B
plan t when=pistol id=forge-era-pistolb src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble name=Era-style: pistol 4-1 B main
group 4 for=bomb name=B main
stop 1800 -500 64
stop 900 -450 64
stop 300 -50 64
stop -300 -200 64
stop -425 -650 75 do=wait throw=flash
stop -950 -850 -64
stop -1008 -1384 -64
post -1008 -1384 -64
post -950 -850 -64
post -650 -1480 -64
group 1 name=Mid watch
stop 1650 -200 64
stop 1450 1100 64
stop 1000 1050 -61
stop 300 1050 -192
stop -300 1050 -65 do=hold until=35
post -300 1050 -65
plan t when=pistol id=forge-era-pistola src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble name=Era-style: pistol mid to A
group 4 for=bomb name=Mid fast
stop 1650 -200 64
stop 1450 1100 64
stop 1000 1050 -61
stop 300 1050 -192
stop -300 1050 -65 do=wait throw=flash
stop -800 1050 62
stop -1576 1500 112
post -1576 1500 112
post -1675 950 128
post -1900 1500 112
group 1 name=B main watch
stop 1800 -500 64
stop 900 -450 64
stop 300 -50 64
stop -300 -200 64
stop -425 -650 75 do=hold until=35
post -425 -650 75
plan t deadline=80 often=normal id=forge-era-defa src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble name=Era-style: early mid, then A
group 2 name=Mid contest
stop 1650 -200 64
stop 1450 1100 64
stop 1000 1050 -61
stop 300 1050 -192
stop -300 1050 -65 do=hold until=50 throw=flash
stop -800 1050 62 throw=flash
stop -1576 1500 112
post -1675 950 128
post -800 1050 62
group 2 for=bomb name=A halls
stop 1650 -200 64
stop 1450 1100 64
stop 1100 1550 64
stop 550 1500 64
stop 550 1950 64
stop 0 2050 64
stop -450 1950 64
stop -750 1700 65 do=wait until=55
stop -950 1450 64 throw=flash
stop -1576 1500 112
post -1576 1500 112
post -1900 1500 112
group 1 for=lurk name=B main lurk
stop 1800 -500 64
stop 900 -450 64
stop 300 -50 64
stop -300 -200 64
stop -425 -650 75 do=hold until=60
post -425 -650 75
plan t deadline=75 id=forge-era-ahalls src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble often=often name=Era-style: strong A halls
group 4 for=bomb name=A halls
stop 1650 -200 64
stop 1450 1100 64
stop 1100 1550 64
stop 550 1500 64
stop 550 1950 64
stop 0 2050 64
stop -450 1950 64
stop -750 1700 65 do=wait until=50 throw=smoke
stop -950 1450 64 throw=flash,flash
stop -1576 1500 112
post -1576 1500 112
post -1900 1500 112
post -950 1450 64
post -1675 950 128
group 1 name=Mid
stop 1650 -200 64
stop 1450 1100 64
stop 1000 1050 -61
stop 300 1050 -192
stop -300 1050 -65 do=hold until=55
stop -800 1050 62
post -800 1050 62
plan t deadline=80 limit=1 id=forge-era-fakeab src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble often=rarely name=Era-style: fake A, take B back
group 2 name=Mid fake A
stop 1650 -200 64
stop 1450 1100 64
stop 1000 1050 -61
stop 300 1050 -192
stop -300 1050 -65 do=hold until=45 throw=flash,smoke
stop -800 1050 62 do=hold until=52 throw=flash
post -300 1050 -65
group 3 for=bomb name=B back entrance
stop 1800 -500 64
stop 850 -1100 73
stop 600 -1750 -32
stop -50 -1750 -124
stop -150 -1750 -144
stop -600 -1750 -144 do=hold until=52
stop -650 -1480 -64 throw=flash
stop -1008 -1384 -64
post -1008 -1384 -64
post -650 -1480 -64
post -950 -850 -64
plan t deadline=75 src=FORGE-06 era=2006-2007 conf=common id=p5-forge ref=FORGE-06 name=FORGE-06: B split rush
group 3 for=bomb name=B main
stop 1800 -500 64
stop 900 -450 64
stop 300 -50 64
stop -300 -200 64
stop -425 -650 75 do=wait until=55 throw=smoke
stop -950 -850 -64 throw=flash
stop -1008 -1384 -64
post -1008 -1384 -64
post -950 -850 -64
group 2 name=Back entrance
stop 1800 -500 64
stop 850 -1100 73
stop 600 -1750 -32
stop -50 -1750 -124
stop -150 -1750 -144
stop -600 -1750 -144 do=wait until=55
stop -650 -1480 -64 throw=flash
stop -1008 -1384 -64
post -650 -1480 -64
plan t id=forge-era-brush src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble often=often name=Era-style: B rush through the back
group 4 for=bomb name=Back entrance
stop 1800 -500 64
stop 850 -1100 73
stop 600 -1750 -32
stop -50 -1750 -124
stop -150 -1750 -144
stop -600 -1750 -144 do=wait throw=flash
stop -650 -1480 -64 throw=flash
stop -1008 -1384 -64
post -1008 -1384 -64
post -650 -1480 -64
post -950 -850 -64
group 1 name=Main
stop 1800 -500 64
stop 900 -450 64
stop 300 -50 64
stop -300 -200 64
stop -425 -650 75 do=wait
stop -950 -850 -64
stop -1008 -1384 -64
post -950 -850 -64
plan t id=forge-era-spread src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble name=Era-style: spread
finish name=FORGE-06: B split rush
finish name=Era-style: early mid, then A
group 2 name=Mid
stop 1650 -200 64
stop 1450 1100 64
stop 1000 1050 -61
stop 300 1050 -192
stop -300 1050 -65 do=hold until=50
post -300 1050 -65
group 2 name=B main
stop 1800 -500 64
stop 900 -450 64
stop 300 -50 64
stop -300 -200 64
stop -425 -650 75 do=hold until=50
post -425 -650 75
group 1 for=lurk name=Back tunnel
stop 1800 -500 64
stop 850 -1100 73
stop 600 -1750 -32
stop -50 -1750 -124
stop -150 -1750 -144
stop -600 -1750 -144 do=hold until=50
post -600 -1750 -144
plan t when=broke buy=save id=forge-era-eco src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble often=rarely name=Era-style: eco rush the back
group 5 name=Back entrance
stop 1800 -500 64
stop 850 -1100 73
stop 600 -1750 -32
stop -50 -1750 -124
stop -150 -1750 -144
stop -600 -1750 -144 do=wait throw=flash
stop -650 -1480 -64
stop -1008 -1384 -64
post -1008 -1384 -64
post -650 -1480 -64
plan t id=forge-era-antieco src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble name=Era-style: anti-eco start deep
group 2 name=Mid
stop 1650 -200 64
stop 1450 1100 64
stop 1000 1050 -61
stop 300 1050 -192
stop -300 1050 -65 do=hold until=30
stop -800 1050 62 do=hold until=55 on=contact
stop -1576 1500 112
post -1675 950 128
group 2 for=bomb name=A halls
stop 1650 -200 64
stop 1450 1100 64
stop 1100 1550 64
stop 550 1500 64
stop 550 1950 64
stop 0 2050 64
stop -450 1950 64
stop -750 1700 65 do=hold until=55 on=contact
stop -950 1450 64
stop -1576 1500 112
post -1576 1500 112
group 1 name=B main
stop 1800 -500 64
stop 900 -450 64
stop 300 -50 64
stop -300 -200 64
stop -425 -650 75 do=hold until=55 on=contact
post -425 -650 75
plan t buy=force id=forge-era-force src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble name=Era-style: force B main
group 5 for=bomb name=B main
stop 1800 -500 64
stop 900 -450 64
stop 300 -50 64
stop -300 -200 64
stop -425 -650 75 do=wait throw=flash,smoke
stop -950 -850 -64 throw=flash
stop -1008 -1384 -64
post -1008 -1384 -64
post -950 -850 -64
post -650 -1480 -64
plan ct when=pistol id=forge-era-ctpistol src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble name=Era-style: pistol 2-1-2
group 2 name=A: halls and mid exit
stop -1300 1050 64
stop -1450 1250 64
stop -1576 1500 112
stop -950 1450 64 do=hold on=contact throw=flash
post -1576 1500 112
group 1 for=rotator need=1 name=Mid
stop -1300 1050 64
stop -800 1050 62 do=hold on=contact
group 2 for=anchor name=B: main and back
stop -1300 1050 64
stop -1000 500 64
stop -1000 150 1
stop -900 -200 -64
stop -950 -850 -64 do=hold on=contact throw=flash
post -1008 -1384 -64
post -650 -1480 -64
plan ct src=FORGE-06 era=2006-2007 conf=common id=p5-forge-ct ref=FORGE-06 name=FORGE-06: 3 B (2 on the back), 2 A
group 2 for=anchor need=1 name=B back entrance, riflers close
stop -1300 1050 64
stop -1800 0 64
stop -1700 -1100 64
stop -1008 -1384 -64
stop -650 -1480 -64 do=hold on=contact throw=flash
post -1008 -1384 -64
group 1 for=awp gun=awp name=AWP: platform on B main
stop -1300 1050 64
stop -1000 500 64
stop -1000 150 1
stop -900 -200 -64
stop -950 -850 -64
stop -300 -1050 64 do=hold on=contact
post -950 -850 -64
group 2 name=A: stack mid ramp or halls
stop -1300 1050 64
stop -1450 1250 64
stop -1576 1500 112
stop -950 1450 64 do=hold on=contact throw=flash
post -1576 1500 112
post -800 1050 62
plan ct often=often id=forge-era-ctb src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble name=Era-style: B setup, man on the back
group 1 for=anchor need=1 name=B main
stop -1300 1050 64
stop -1000 500 64
stop -1000 150 1
stop -900 -200 -64
stop -950 -850 -64 do=hold on=contact throw=flash
post -1008 -1384 -64
group 1 for=anchor need=1 name=B back entrance
stop -1300 1050 64
stop -1800 0 64
stop -1700 -1100 64
stop -1008 -1384 -64
stop -650 -1480 -64 do=hold on=contact
post -1008 -1384 -64
group 1 for=rotator need=1 name=Mid
stop -1300 1050 64
stop -800 1050 62 do=hold on=contact
group 2 name=A
stop -1300 1050 64
stop -1450 1250 64
stop -1576 1500 112
stop -950 1450 64 do=hold on=contact throw=flash
post -1576 1500 112
post -1675 950 128
plan ct id=forge-era-cta src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble name=Era-style: A setup
group 2 for=awp name=A halls exit
stop -1300 1050 64
stop -1450 1250 64
stop -1576 1500 112
stop -950 1450 64 do=hold on=contact throw=flash
post -1576 1500 112
group 1 for=rotator need=1 name=Mid exit
stop -1300 1050 64
stop -800 1050 62 do=hold on=contact throw=smoke
post -1675 950 128
group 2 for=anchor name=B: main and back
stop -1300 1050 64
stop -1000 500 64
stop -1000 150 1
stop -900 -200 -64
stop -950 -850 -64 do=hold on=contact
post -1008 -1384 -64
post -650 -1480 -64
plan ct id=forge-era-ctmid src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble name=Era-style: early mid contest
group 2 name=Mid push
stop -1300 1050 64
stop -800 1050 62
stop -300 1050 -65 do=hold until=25 throw=flash,he
stop -800 1050 62 do=hold on=contact
post -800 1050 62
group 1 for=anchor need=1 name=A
stop -1300 1050 64
stop -1450 1250 64
stop -1576 1500 112
stop -950 1450 64 do=hold on=contact
post -1576 1500 112
group 2 for=anchor name=B
stop -1300 1050 64
stop -1000 500 64
stop -1000 150 1
stop -900 -200 -64
stop -950 -850 -64 do=hold on=contact throw=flash
post -1008 -1384 -64
post -650 -1480 -64
plan ct id=forge-era-ctantieco src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble name=Era-style: anti-eco nade stack
group 2 name=A, HEs
stop -1300 1050 64
stop -1450 1250 64
stop -1576 1500 112
stop -950 1450 64 do=hold on=contact throw=he
post -1576 1500 112
group 1 for=rotator need=1 name=Mid
stop -1300 1050 64
stop -800 1050 62 do=hold on=contact throw=he
group 2 for=anchor name=B, HEs
stop -1300 1050 64
stop -1000 500 64
stop -1000 150 1
stop -900 -200 -64
stop -950 -850 -64 do=hold on=contact throw=he
post -1008 -1384 -64
plan ct when=broke buy=save id=forge-era-cteco src=era-style era=2006-2008 conf=inferred ref=HLTV-2006-forge+cbble often=rarely name=Era-style: eco stack B
group 3 gun=save name=B
stop -1300 1050 64
stop -1000 500 64
stop -1000 150 1
stop -900 -200 -64
stop -950 -850 -64 do=hold on=contact throw=he
post -1008 -1384 -64
group 1 gun=save name=Back entrance
stop -1300 1050 64
stop -1800 0 64
stop -1700 -1100 64
stop -1008 -1384 -64
stop -650 -1480 -64 do=hold on=contact
group 1 gun=save name=A
stop -1300 1050 64
stop -1450 1250 64
stop -1576 1500 112 do=hold on=contact
post -1576 1500 112
