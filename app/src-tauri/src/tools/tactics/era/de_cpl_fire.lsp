lsp 1
book t mix
book t pistol name=Era-style: pistol lobby to A
book t pistol name=Era-style: pistol 4-1 short B
book t won name=Era-style: anti-eco slow A
book t lost name=Era-style: force B rush
book t gun name=CSS spread
book t gun name=CSS mid: boost over the fence
book t gun name=CSS 2-3 B split
book t gun name=CSS 2-3 A split
book t gun name=CSS B rush
book t gun name=CSS save: short B, one flash
book t gun name=CSS save: smoke B, walk the tracks
book t slump name=CSS spread
book t last name=CSS mid: boost over the fence
book ct mix
book ct pistol name=Era-style: pistol 2-1-2
book ct won name=Era-style: anti-eco 1-2-2
book ct gun name=CSS default
book ct gun name=Era-style: 3-1-1 A heavy
book ct gun name=Era-style: eco stack B
book ct slump name=CSS default
plan t often=often id=fire-t-spread src=CSS era=all conf=well ref=CSS-cpl_fire name=CSS spread
finish name=CSS 2-3 A split
finish name=CSS 2-3 B split
group 1 name=Tracks
stop 2869 643 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop 300 -1600 -32
stop -300 -1900 -128
stop -750 -2300 -128 do=hold until=55
stop -1100 -2000 0
post -1100 -2000 0
group 1 for=awp name=Mid / short A AWP
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop 275 -600 -48 do=hold until=55
post -125 -600 -64
group 2 name=Sand and short B
stop 2869 643 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop 275 -600 -48
stop -200 -100 -64
stop -200 600 0
stop -600 900 0 do=hold until=55
stop -1000 900 0
post -1000 900 0
group 1 for=lurk name=Short A
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop -300 -1550 -16 do=hold until=55
post -300 -1550 -16
plan t deadline=80 id=fire-t-mid src=CSS era=all conf=well ref=CSS-cpl_fire name=CSS mid: boost over the fence
group 1 for=awp gun=awp name=P5: AWP picks short A
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop -300 -1550 -16 do=hold until=55
stop -900 -1500 -64
stop -1472 -1600 0
post -900 -1500 -64
group 2 for=bomb name=P2, P4: over the fence, up the spiral
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop 275 -600 -48
stop -125 -600 -64 do=wait until=55
stop -650 -1250 -64 throw=flash
stop -900 -1500 -64
stop -1472 -1600 0
post -1472 -1600 0
post -900 -1500 -64
group 1 name=P1: short A
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop -300 -1550 -16 do=wait until=55 throw=flash
stop -900 -1500 -64
stop -1472 -1600 0
post -1472 -1600 0
group 1 name=P3: delays out of the tracks
stop 2869 643 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop 300 -1600 -32
stop -300 -1900 -128
stop -750 -2300 -128 do=hold until=62
stop -1100 -2000 0
stop -1472 -1600 0
post -1100 -2000 0
plan t deadline=80 id=fire-t-2-3b src=CSS era=all conf=well ref=CSS-cpl_fire name=CSS 2-3 B split
group 3 for=bomb name=Lobby to the short B exit first
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 700 -150 0
stop 500 700 1
stop 375 1400 0
stop -400 1450 0
stop -950 1550 0 do=wait until=55
stop -1150 1300 0 throw=flash
stop -1544 1192 32
post -1544 1192 32
post -1150 1300 0
group 2 name=Delay out of sand
stop 2869 643 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop 275 -600 -48
stop -200 -100 -64
stop -200 600 0
stop -600 900 0 do=hold until=60
stop -1000 900 0 throw=flash
stop -1544 1192 32
post -1000 900 0
plan t deadline=80 id=fire-t-2-3a src=CSS era=all conf=well ref=CSS-cpl_fire name=CSS 2-3 A split
group 2 name=Tracks
stop 2869 643 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop 300 -1600 -32
stop -300 -1900 -128
stop -750 -2300 -128 do=wait until=55
stop -1100 -2000 0 throw=flash
stop -1472 -1600 0
post -1100 -2000 0
post -1650 -1900 0
group 1 for=awp gun=awp name=AWP picks mid
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop 275 -600 -48 do=hold until=55
stop -125 -600 -64
post -125 -600 -64
group 2 for=bomb gun=rifle name=AKs through lobby, up short A
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop -300 -1550 -16 do=wait until=55 throw=flash
stop -900 -1500 -64
stop -1472 -1600 0
post -1472 -1600 0
post -900 -1500 -64
plan t id=fire-t-brush src=CSS era=all conf=well ref=CSS-cpl_fire name=CSS B rush
group 5 for=bomb name=All out of short B
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 700 -150 0
stop 500 700 1
stop 375 1400 0
stop -400 1450 0
stop -950 1550 0 do=wait throw=flash
stop -1150 1300 0 throw=flash
stop -1544 1192 32
post -1544 1192 32
post -1150 1300 0
post -1750 1050 32
post -1000 900 0
plan t when=broke buy=save id=fire-t-saves src=CSS era=all conf=well ref=CSS-cpl_fire name=CSS save: short B, one flash
group 5 name=All out short B
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 700 -150 0
stop 500 700 1
stop 375 1400 0
stop -400 1450 0
stop -950 1550 0 do=wait throw=flash
stop -1150 1300 0
stop -1544 1192 32
post -1544 1192 32
post -1150 1300 0
plan t when=broke buy=save id=fire-t-saves2 src=CSS era=all conf=well ref=CSS-cpl_fire name=CSS save: smoke B, walk the tracks
group 1 name=Smoke lower B
stop 2869 643 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop 275 -600 -48
stop -200 -100 -64
stop -200 600 0
stop -600 900 0 throw=smoke
stop -1000 900 0 do=hold on=contact
post -1000 900 0
group 4 move=walk for=bomb name=Walk the tracks
stop 2869 643 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop 300 -1600 -32
stop -300 -1900 -128
stop -750 -2300 -128 do=wait
stop -1100 -2000 0
stop -1472 -1600 0
post -1472 -1600 0
post -1100 -2000 0
plan t when=pistol id=fire-era-pistol src=era-style era=all conf=inferred name=Era-style: pistol lobby to A
group 4 for=bomb name=Lobby, short A
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop -300 -1550 -16 do=wait throw=flash
stop -900 -1500 -64
stop -1472 -1600 0
post -1472 -1600 0
post -900 -1500 -64
post -1650 -1900 0
group 1 name=Tracks watch
stop 2869 643 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop 300 -1600 -32
stop -300 -1900 -128
stop -750 -2300 -128 do=hold until=40
stop -1100 -2000 0
post -1100 -2000 0
plan t when=pistol id=fire-era-pistolb src=era-style era=all conf=inferred name=Era-style: pistol 4-1 short B
group 4 for=bomb name=Short B
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 700 -150 0
stop 500 700 1
stop 375 1400 0
stop -400 1450 0
stop -950 1550 0 do=wait throw=flash
stop -1150 1300 0
stop -1544 1192 32
post -1544 1192 32
post -1150 1300 0
group 1 name=Sand
stop 2869 643 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop 275 -600 -48
stop -200 -100 -64
stop -200 600 0
stop -600 900 0 do=hold until=35
stop -1000 900 0
post -1000 900 0
plan t id=fire-era-antieco src=era-style era=all conf=inferred name=Era-style: anti-eco slow A
group 2 name=Tracks
stop 2869 643 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop 300 -1600 -32
stop -300 -1900 -128
stop -750 -2300 -128 do=hold until=50 on=contact
stop -1100 -2000 0
stop -1472 -1600 0
post -1100 -2000 0
group 2 for=bomb name=Short A
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32 do=hold until=30
stop -300 -1550 -16 do=hold until=50 on=contact
stop -900 -1500 -64
stop -1472 -1600 0
post -1472 -1600 0
group 1 for=lurk name=Mid
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 600 -650 -32
stop 275 -600 -48
stop -125 -600 -64 do=hold on=contact
post -125 -600 -64
plan t buy=force id=fire-era-force src=era-style era=all conf=inferred name=Era-style: force B rush
group 5 for=bomb name=Short B
stop 2700 200 -8
stop 2050 300 0
stop 1000 -500 0
stop 700 -150 0
stop 500 700 1
stop 375 1400 0
stop -400 1450 0
stop -950 1550 0 do=wait throw=flash
stop -1150 1300 0 throw=flash
stop -1544 1192 32
post -1544 1192 32
post -1150 1300 0
post -1000 900 0
plan ct often=often id=fire-ct-default src=CSS era=all conf=well ref=CSS-cpl_fire name=CSS default
group 1 for=awp need=1 name=Best AWP: middle
stop -1925 -800 0
stop -700 -750 0 do=hold on=contact
post -700 -750 0
group 2 for=anchor name=Front of B, sands B
stop -1925 -800 0
stop -1250 200 0
stop -1250 700 0
stop -1000 900 0 do=hold on=contact throw=flash
post -1544 1192 32
post -1000 900 0
group 1 name=A halls / tracks
stop -1925 -800 0
stop -1500 -1150 0
stop -1472 -1600 0
stop -1100 -2000 0 do=hold on=contact
post -1472 -1600 0
group 1 name=Short A / cat A
stop -1925 -800 0
stop -1500 -1150 0
stop -1472 -1600 0
stop -900 -1500 -64 do=hold on=contact throw=flash
post -1472 -1600 0
plan ct when=pistol id=fire-era-ctpistol src=era-style era=all conf=inferred name=Era-style: pistol 2-1-2
group 2 name=A: halls and tracks
stop -1925 -800 0
stop -1500 -1150 0
stop -1472 -1600 0
stop -900 -1500 -64 do=hold on=contact throw=flash
post -1472 -1600 0
post -1100 -2000 0
group 1 for=rotator need=1 name=Middle
stop -1925 -800 0
stop -700 -750 0 do=hold on=contact
group 2 for=anchor name=B: front and sand
stop -1925 -800 0
stop -1250 200 0
stop -1250 700 0
stop -1000 900 0 do=hold on=contact throw=flash
post -1544 1192 32
plan ct id=fire-era-ctantieco src=era-style era=all conf=inferred name=Era-style: anti-eco 1-2-2
group 2 name=A, HEs
stop -1925 -800 0
stop -1500 -1150 0
stop -1472 -1600 0
stop -900 -1500 -64 do=hold on=contact throw=he
post -1472 -1600 0
group 1 for=rotator need=1 name=Middle
stop -1925 -800 0
stop -700 -750 0 do=hold on=contact throw=he
group 2 for=anchor name=B, HEs
stop -1925 -800 0
stop -1250 200 0
stop -1250 700 0
stop -1000 900 0 do=hold on=contact throw=he
post -1544 1192 32
plan ct id=fire-era-ct311 src=era-style era=all conf=inferred name=Era-style: 3-1-1 A heavy
group 3 name=A: halls, tracks, short A
stop -1925 -800 0
stop -1500 -1150 0
stop -1472 -1600 0
stop -900 -1500 -64 do=hold on=contact throw=flash
post -1472 -1600 0
post -1100 -2000 0
post -900 -1500 -64
group 1 for=awp need=1 name=Middle AWP
stop -1925 -800 0
stop -700 -750 0 do=hold on=contact
group 1 for=anchor need=1 name=B
stop -1925 -800 0
stop -1250 200 0
stop -1250 700 0
stop -1000 900 0 do=hold on=contact
post -1544 1192 32
plan ct when=broke buy=save id=fire-era-cteco src=era-style era=all conf=inferred name=Era-style: eco stack B
group 3 gun=save name=B, HEs
stop -1925 -800 0
stop -1250 200 0
stop -1250 700 0
stop -1000 900 0 do=hold on=contact throw=he
post -1544 1192 32
group 1 gun=save name=Middle
stop -1925 -800 0
stop -700 -750 0 do=hold on=contact
group 1 gun=save name=A
stop -1925 -800 0
stop -1500 -1150 0
stop -1472 -1600 0 do=hold on=contact
post -1472 -1600 0
