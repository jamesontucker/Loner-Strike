lsp 1
book t mix
book t pistol name=CSS pistol 4-1 B
book t pistol name=CSS pistol 2-3 A
book t won name=Era-style: anti-eco start deep
book t lost name=Era-style: force B ramp
book t gun name=CSS spread
book t gun name=CSS 2-3 split A
book t gun name=CSS fake A, take B
book t gun name=CSS 2-3 B split
book t gun name=CSS B rush
book t gun name=CSS mid vent
book t gun name=Era-style: default, then fake B
book t gun name=Era-style: eco flash rush B
book t last name=CSS fake A, take B
book ct mix
book ct pistol name=Era-style: pistol 2-1-2
book ct won name=Era-style: anti-eco nade stack
book ct gun name=CSS A setup
book ct gun name=CSS B setup: two mid
book ct gun name=CSS C setup: mid on the B side
book ct gun name=Era-style: eco stack A
book ct gun name=CSS A setup
plan t when=pistol id=p4-russka-t-pistol src=CSS era=2005-2006 conf=well ref=CSS-russka name=CSS pistol 4-1 B
group 4 for=bomb name=B ramp
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 1000 -650 -512
stop 950 -900 -450 do=wait throw=flash
stop 1000 -1150 -386
stop 1144 -1600 -360
post 1144 -1600 -360
post 1000 -1150 -386
post 1325 -1600 -256
group 1 name=Mid: shoot the vent
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 900 -650 -320
stop 600 250 -239
stop -100 200 -160 do=hold until=35
stop -300 -600 -144
post -300 -600 -144
plan t when=pistol id=p4-russka-t-pistol2 src=CSS era=2005-2006 conf=well ref=CSS-russka name=CSS pistol 2-3 A
group 3 for=bomb name=Valley
stop 1300 1350 -384
stop 1050 850 -448
stop 250 850 -361
stop -650 850 -225
stop -1350 850 -176
stop -1250 300 -192
stop -1325 -800 -192
stop -1600 -1300 -254 do=wait throw=flash
stop -1454 -1700 -256
post -1454 -1700 -256
post -1800 -1900 -256
post -1550 -1625 -256
group 2 name=Mid to A
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 900 -650 -320
stop 600 250 -239
stop -100 200 -160
stop -300 -600 -144
stop -450 -1050 -144 do=wait
stop -1050 -1050 -224
stop -1150 -1625 -224
stop -1454 -1700 -256
post -1150 -1625 -224
plan t often=often id=p4-russka-t-spread src=CSS era=2005-2006 conf=well ref=CSS-russka name=CSS spread
finish name=CSS 2-3 split A
finish name=CSS 2-3 B split
group 2 name=B
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 1000 -650 -512
stop 950 -900 -450 do=hold until=50
post 950 -900 -450
group 1 for=bomb name=Mid, passive, with the bomb
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 900 -650 -320
stop 600 250 -239
stop -100 200 -160 do=hold until=50
stop -300 -600 -144
post -300 -600 -144
group 2 name=Valley
stop 1300 1350 -384
stop 1050 850 -448
stop 250 850 -361
stop -650 850 -225
stop -1350 850 -176
stop -1250 300 -192
stop -1325 -800 -192
stop -1600 -1300 -254 do=hold until=50
post -1600 -1300 -254
plan t deadline=80 id=p4-russka-t-23a src=CSS era=2005-2006 conf=well ref=CSS-russka name=CSS 2-3 split A
group 3 for=bomb name=Valley starts the hit
stop 1300 1350 -384
stop 1050 850 -448
stop 250 850 -361
stop -650 850 -225
stop -1350 850 -176
stop -1250 300 -192
stop -1325 -800 -192
stop -1600 -1300 -254 do=wait until=55 throw=smoke,flash
stop -1550 -1625 -256 throw=flash
stop -1454 -1700 -256
post -1454 -1700 -256
post -1800 -1900 -256
post -1550 -1625 -256
group 2 name=Hidden mid, up to A
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 900 -650 -320
stop 600 250 -239
stop -100 200 -160
stop -300 -600 -144 do=wait until=55
stop -450 -1050 -144
stop -1050 -1050 -224
stop -1150 -1625 -224
stop -1454 -1700 -256
post -1150 -1625 -224
post -1050 -1050 -224
plan t deadline=85 limit=1 id=p4-russka-t-fake src=CSS era=2005-2006 conf=well ref=CSS-russka name=CSS fake A, take B
group 1 job=bait name=P2: valley fake
stop 1300 1350 -384
stop 1050 850 -448
stop 250 850 -361
stop -650 850 -225
stop -1350 850 -176
stop -1250 300 -192
stop -1325 -800 -192
stop -1600 -1300 -254 do=hold until=52 throw=flash,flash
post -1600 -1300 -254
group 1 name=P5: hidden mid, fakes to A
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 900 -650 -320
stop 600 250 -239
stop -100 200 -160
stop -300 -600 -144 do=hold until=52
stop -450 -1050 -144 throw=flash
stop -1050 -1050 -224 do=hold on=contact
post -1050 -1050 -224
group 3 for=bomb name=P1, P3, P4: up the B ramp together
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 1000 -650 -512
stop 950 -900 -450 do=hold until=56
stop 1000 -1150 -386 throw=flash
stop 1144 -1600 -360
post 1144 -1600 -360
post 1000 -1150 -386
post 1325 -1600 -256
plan t deadline=75 id=p4-russka-t-23b src=CSS era=2005-2006 conf=well ref=CSS-russka name=CSS 2-3 B split
group 3 for=bomb name=Ramp
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 1000 -650 -512
stop 950 -900 -450 do=wait until=55 throw=smoke
stop 1000 -1150 -386 throw=flash
stop 1144 -1600 -360
post 1144 -1600 -360
post 1000 -1150 -386
group 2 name=B halls, smoke the rotators
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 1000 -650 -512
stop 1300 -700 -320
stop 1425 -1100 -256 do=wait until=55 throw=smoke
stop 1325 -1600 -256 throw=flash
stop 1144 -1600 -360
post 1325 -1600 -256
post 1425 -1100 -256
plan t id=p4-russka-t-rush src=CSS era=2005-2006 conf=well ref=CSS-russka name=CSS B rush
group 4 for=bomb name=All up the ramp
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 1000 -650 -512
stop 950 -900 -450 do=wait throw=smoke,flash
stop 1000 -1150 -386 throw=flash
stop 1144 -1600 -360
post 1144 -1600 -360
post 1000 -1150 -386
post 1325 -1600 -256
group 1 job=flank name=B halls flank, delayed
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 1000 -650 -512
stop 1300 -700 -320
stop 1425 -1100 -256 do=hold until=25
stop 1325 -1600 -256
stop 1144 -1600 -360
post 1325 -1600 -256
plan t deadline=85 id=p4-russka-t-vent src=CSS era=2005-2006 conf=well ref=CSS-russka name=CSS mid vent
group 2 for=bomb name=Valley
stop 1300 1350 -384
stop 1050 850 -448
stop 250 850 -361
stop -650 850 -225
stop -1350 850 -176
stop -1250 300 -192
stop -1325 -800 -192
stop -1600 -1300 -254 do=wait until=60 throw=flash
stop -1454 -1700 -256
post -1454 -1700 -256
post -1550 -1625 -256
group 2 name=Mid to A
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 900 -650 -320
stop 600 250 -239
stop -100 200 -160
stop -300 -600 -144
stop -450 -1050 -144 do=wait until=60 throw=flash
stop -1050 -1050 -224
stop -1150 -1625 -224
stop -1454 -1700 -256
post -1150 -1625 -224
group 1 job=flank name=P3: hides in the vent, flanks
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 900 -650 -320
stop 600 250 -239
stop -100 200 -160
stop -300 -600 -144 do=hold until=70
stop -450 -1050 -144
stop -1050 -1050 -224
stop -1075 -1300 -224
post -1075 -1300 -224
plan t deadline=85 limit=1 id=russka-era-default-fake src=era-style era=2005-2006 conf=inferred name=Era-style: default, then fake B
group 2 name=Valley show
stop 1300 1350 -384
stop 1050 850 -448
stop 250 850 -361
stop -650 850 -225
stop -1350 850 -176
stop -1250 300 -192
stop -1325 -800 -192
stop -1600 -1300 -254 do=hold until=45 throw=flash
stop -1550 -1625 -256 do=hold until=50 throw=flash
post -1600 -1300 -254
group 3 for=bomb name=Ramp, after the fake
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 1000 -650 -512
stop 950 -900 -450 do=hold until=52
stop 1000 -1150 -386 throw=flash,smoke
stop 1144 -1600 -360
post 1144 -1600 -360
post 1000 -1150 -386
post 1325 -1600 -256
plan t when=broke buy=save id=russka-era-eco src=era-style era=2005-2006 conf=inferred name=Era-style: eco flash rush B
group 5 name=B ramp
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 1000 -650 -512
stop 950 -900 -450 do=wait throw=flash
stop 1000 -1150 -386
stop 1144 -1600 -360
post 1144 -1600 -360
post 1000 -1150 -386
plan t id=russka-era-antieco src=era-style era=2005-2006 conf=inferred name=Era-style: anti-eco start deep
group 2 for=bomb name=Valley
stop 1300 1350 -384
stop 1050 850 -448
stop 250 850 -361
stop -650 850 -225
stop -1350 850 -176
stop -1250 300 -192
stop -1325 -800 -192
stop -1600 -1300 -254 do=hold until=55 on=contact
stop -1454 -1700 -256
post -1454 -1700 -256
group 1 name=Mid
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 900 -650 -320
stop 600 250 -239
stop -100 200 -160 do=hold until=30
stop -300 -600 -144 do=hold until=55 on=contact
post -300 -600 -144
group 2 name=Ramp
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 1000 -650 -512
stop 950 -900 -450 do=hold until=55 on=contact
stop 1000 -1150 -386
post 1000 -1150 -386
plan t buy=force id=russka-era-force src=era-style era=2005-2006 conf=inferred name=Era-style: force B ramp
group 5 for=bomb name=B ramp
stop 1550 1450 -384
stop 1600 700 -475
stop 1750 -50 -578
stop 1350 -450 -512
stop 1000 -650 -512
stop 950 -900 -450 do=wait throw=flash,smoke
stop 1000 -1150 -386 throw=flash
stop 1144 -1600 -360
post 1144 -1600 -360
post 1000 -1150 -386
post 1325 -1600 -256
plan ct often=often id=p4-russka-ct-a src=CSS era=2005-2006 conf=well ref=CSS-russka name=CSS A setup
group 2 name=A: valley entrance
stop -750 -1300 -384
stop -1075 -1300 -224
stop -1454 -1700 -256
stop -1550 -1625 -256 do=hold on=contact throw=flash
post -1454 -1700 -256
group 1 for=rotator need=1 name=Mid entrance to A
stop -750 -1300 -384
stop -1075 -1300 -224
stop -1150 -1625 -224
stop -1050 -1050 -224 do=hold on=contact
post -1150 -1625 -224
group 2 for=anchor name=B
stop -750 -1300 -384
stop -100 -1300 -384
stop 550 -1350 -384
stop 900 -1350 -378
stop 1144 -1600 -360
stop 1200 -1250 -378 do=hold on=contact throw=flash
post 1144 -1600 -360
post 1325 -1600 -256
plan ct id=p4-russka-ct-b src=CSS era=2005-2006 conf=well ref=CSS-russka often=rarely name=CSS B setup: two mid
group 1 for=anchor need=1 name=A: valley
stop -750 -1300 -384
stop -1075 -1300 -224
stop -1454 -1700 -256
stop -1550 -1625 -256 do=hold on=contact
post -1454 -1700 -256
group 2 for=rotator name=Mid entrance to A
stop -750 -1300 -384
stop -1075 -1300 -224
stop -1150 -1625 -224
stop -1050 -1050 -224
stop -450 -1050 -144 do=hold on=contact throw=flash
post -1050 -1050 -224
group 2 for=anchor name=B
stop -750 -1300 -384
stop -100 -1300 -384
stop 550 -1350 -384
stop 900 -1350 -378
stop 1144 -1600 -360
stop 1200 -1250 -378 do=hold on=contact throw=flash
post 1144 -1600 -360
post 1325 -1600 -256
plan ct id=p4-russka-ct-c src=CSS era=2005-2006 conf=well ref=CSS-russka often=rarely name=CSS C setup: mid on the B side
group 2 name=A: valley
stop -750 -1300 -384
stop -1075 -1300 -224
stop -1454 -1700 -256
stop -1550 -1625 -256 do=hold on=contact throw=flash
post -1454 -1700 -256
group 2 for=anchor name=B, flash down the ramp
stop -750 -1300 -384
stop -100 -1300 -384
stop 550 -1350 -384
stop 900 -1350 -378
stop 1144 -1600 -360
stop 1200 -1250 -378 do=hold on=contact throw=flash
post 1144 -1600 -360
post 1325 -1600 -256
group 1 for=rotator need=1 name=Mid, B side: fast
stop -750 -1300 -384
stop -100 -1300 -384
stop 550 -1350 -384
stop 900 -1350 -378
stop 1000 -1150 -386
stop 950 -900 -450
stop 900 -650 -320 do=hold on=contact
post 950 -900 -450
plan ct when=pistol id=russka-era-ctpistol src=era-style era=2005-2006 conf=inferred name=Era-style: pistol 2-1-2
group 2 name=A
stop -750 -1300 -384
stop -1075 -1300 -224
stop -1454 -1700 -256
stop -1550 -1625 -256 do=hold on=contact throw=flash
post -1454 -1700 -256
group 1 for=rotator need=1 name=Mid
stop -750 -1300 -384
stop -1075 -1300 -224
stop -1150 -1625 -224
stop -1050 -1050 -224 do=hold on=contact
group 2 for=anchor name=B
stop -750 -1300 -384
stop -100 -1300 -384
stop 550 -1350 -384
stop 900 -1350 -378
stop 1144 -1600 -360
stop 1200 -1250 -378 do=hold on=contact throw=flash
post 1144 -1600 -360
plan ct id=russka-era-ctantieco src=era-style era=2005-2006 conf=inferred name=Era-style: anti-eco nade stack
group 2 name=A, HEs
stop -750 -1300 -384
stop -1075 -1300 -224
stop -1454 -1700 -256
stop -1550 -1625 -256 do=hold on=contact throw=he
post -1454 -1700 -256
group 1 for=rotator need=1 name=Mid
stop -750 -1300 -384
stop -1075 -1300 -224
stop -1150 -1625 -224
stop -1050 -1050 -224 do=hold on=contact throw=he
group 2 for=anchor name=B, HEs
stop -750 -1300 -384
stop -100 -1300 -384
stop 550 -1350 -384
stop 900 -1350 -378
stop 1144 -1600 -360
stop 1200 -1250 -378 do=hold on=contact throw=he
post 1144 -1600 -360
plan ct when=broke buy=save id=russka-era-cteco src=era-style era=2005-2006 conf=inferred often=rarely name=Era-style: eco stack A
group 3 gun=save name=A, HEs
stop -750 -1300 -384
stop -1075 -1300 -224
stop -1454 -1700 -256
stop -1550 -1625 -256 do=hold on=contact throw=he
post -1454 -1700 -256
group 1 gun=save name=Mid
stop -750 -1300 -384
stop -1075 -1300 -224
stop -1150 -1625 -224
stop -1050 -1050 -224 do=hold on=contact
group 1 gun=save name=B
stop -750 -1300 -384
stop -100 -1300 -384
stop 550 -1350 -384
stop 900 -1350 -378
stop 1144 -1600 -360 do=hold on=contact
post 1144 -1600 -360
