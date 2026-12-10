lsp 1
book t mix
book t pistol name=Era-style: pistol A rush
book t pistol name=Era-style: pistol long hall to B
book t won name=Era-style: anti-eco start deep
book t lost name=Era-style: force A rush
book t gun name=Era-style: default, A at 0:45
book t gun name=Era-style: default, B at 0:45
book t gun name=Era-style: fake B, take A
book t gun name=Era-style: A split east and mid
book t gun name=Era-style: spread
book t gun name=Era-style: eco flash rush A
book t slump name=Era-style: spread
book t last name=Era-style: fake B, take A
book ct mix
book ct pistol name=Era-style: pistol 2-1-2
book ct won name=Era-style: anti-eco nade stack
book ct gun name=Era-style: default 2-1-2
book ct gun name=Era-style: 3-1-1 A heavy
book ct gun name=Era-style: eco stack A
book ct slump name=Era-style: default 2-1-2
plan t when=pistol id=pir-era-pistola src=era-style era=all conf=inferred ref=generic-template name=Era-style: pistol A rush
group 4 for=bomb name=East stairs
stop 1900 800 256
stop 1200 775 210
stop 950 550 192
stop 1150 50 160
stop 850 -200 96
stop 450 -300 52 do=wait throw=flash
stop -225 -650 96
post -225 -650 96
post 450 -300 52
post -300 -825 96
group 1 name=Mid watch
stop 2175 1300 268
stop 1300 1300 248
stop 575 1375 64
stop 100 1400 63
stop -50 1050 -13 do=hold until=35
post -50 1050 -13
plan t when=pistol id=pir-era-pistolb src=era-style era=all conf=inferred ref=generic-template name=Era-style: pistol long hall to B
group 4 for=bomb name=Long hall
stop 2175 1300 268
stop 1300 1300 248
stop 575 1375 64
stop 100 1400 63
stop -600 1500 64
stop -725 1900 96 do=wait throw=flash
stop -1100 2000 96
stop -1728 2400 224
post -1728 2400 224
post -1100 2000 96
post -1850 2400 231
group 1 name=A watch
stop 1900 800 256
stop 1200 775 210
stop 950 550 192
stop 1150 50 160
stop 850 -200 96
stop 450 -300 52 do=hold until=35
post 450 -300 52
plan t deadline=80 often=often id=pir-era-defa src=era-style era=all conf=inferred ref=generic-template name=Era-style: default, A at 0:45
group 2 for=bomb name=East stairs
stop 1900 800 256
stop 1200 775 210
stop 950 550 192
stop 1150 50 160
stop 850 -200 96
stop 450 -300 52 do=wait until=60 throw=smoke
stop -225 -650 96
post -225 -650 96
post -300 -825 96
group 2 name=Mid, low door
stop 2175 1300 268
stop 1300 1300 248
stop 575 1375 64
stop 100 1400 63
stop -50 1050 -13 do=wait until=60 throw=flash
stop 0 -500 -64 throw=flash
stop -225 -650 96
post 0 -500 -64
group 1 for=lurk name=Long hall lurk
stop 2175 1300 268
stop 1300 1300 248
stop 575 1375 64
stop 100 1400 63
stop -600 1500 64
stop -725 1900 96 do=hold until=60
post -725 1900 96
plan t deadline=80 id=pir-era-defb src=era-style era=all conf=inferred ref=generic-template name=Era-style: default, B at 0:45
group 3 for=bomb name=Long hall
stop 2175 1300 268
stop 1300 1300 248
stop 575 1375 64
stop 100 1400 63
stop -600 1500 64
stop -725 1900 96 do=wait until=60 throw=smoke
stop -1100 2000 96 throw=flash
stop -1728 2400 224
post -1728 2400 224
post -1100 2000 96
post -1850 2400 231
group 1 name=Mid
stop 2175 1300 268
stop 1300 1300 248
stop 575 1375 64
stop 100 1400 63
stop -50 1050 -13 do=hold until=60
post -50 1050 -13
group 1 for=lurk name=A watch
stop 1900 800 256
stop 1200 775 210
stop 950 550 192
stop 1150 50 160
stop 850 -200 96
stop 450 -300 52 do=hold until=60
post 450 -300 52
plan t deadline=85 limit=1 id=pir-era-fakeb src=era-style era=all conf=inferred ref=generic-template name=Era-style: fake B, take A
group 2 name=Long hall fake
stop 2175 1300 268
stop 1300 1300 248
stop 575 1375 64
stop 100 1400 63
stop -600 1500 64
stop -725 1900 96 do=hold until=45 throw=flash,smoke
stop -1100 2000 96 do=hold until=52 throw=flash
post -1100 2000 96
group 3 for=bomb name=East stairs
stop 1900 800 256
stop 1200 775 210
stop 950 550 192
stop 1150 50 160
stop 850 -200 96
stop 450 -300 52 do=hold until=52
stop -225 -650 96
post -225 -650 96
post 450 -300 52
post -300 -825 96
plan t deadline=75 id=pir-era-asplit src=era-style era=all conf=inferred ref=generic-template name=Era-style: A split east and mid
group 3 for=bomb name=East stairs
stop 1900 800 256
stop 1200 775 210
stop 950 550 192
stop 1150 50 160
stop 850 -200 96
stop 450 -300 52 do=wait until=55 throw=smoke,flash
stop -225 -650 96
post -225 -650 96
post 450 -300 52
post -300 -825 96
group 2 name=Mid, low door
stop 2175 1300 268
stop 1300 1300 248
stop 575 1375 64
stop 100 1400 63
stop -50 1050 -13 do=wait until=55 throw=flash
stop 0 -500 -64
stop -225 -650 96
post 0 -500 -64
plan t id=pir-era-spread src=era-style era=all conf=inferred ref=generic-template name=Era-style: spread
finish name=Era-style: A split east and mid
finish name=Era-style: default, B at 0:45
group 2 name=East
stop 1900 800 256
stop 1200 775 210
stop 950 550 192
stop 1150 50 160
stop 850 -200 96
stop 450 -300 52 do=hold until=50
post 450 -300 52
group 1 name=Mid
stop 2175 1300 268
stop 1300 1300 248
stop 575 1375 64
stop 100 1400 63
stop -50 1050 -13 do=hold until=50
post -50 1050 -13
group 2 name=Long hall
stop 2175 1300 268
stop 1300 1300 248
stop 575 1375 64
stop 100 1400 63
stop -600 1500 64
stop -725 1900 96 do=hold until=50
post -725 1900 96
plan t when=broke buy=save id=pir-era-eco src=era-style era=all conf=inferred ref=generic-template name=Era-style: eco flash rush A
group 5 name=East stairs
stop 1900 800 256
stop 1200 775 210
stop 950 550 192
stop 1150 50 160
stop 850 -200 96
stop 450 -300 52 do=wait throw=flash
stop -225 -650 96
post -225 -650 96
post 450 -300 52
plan t id=pir-era-antieco src=era-style era=all conf=inferred ref=generic-template name=Era-style: anti-eco start deep
group 2 for=bomb name=East
stop 1900 800 256
stop 1200 775 210
stop 950 550 192
stop 1150 50 160
stop 850 -200 96
stop 450 -300 52 do=hold until=55 on=contact
stop -225 -650 96
post -225 -650 96
group 1 name=Mid
stop 2175 1300 268
stop 1300 1300 248
stop 575 1375 64
stop 100 1400 63
stop -50 1050 -13 do=hold until=55 on=contact
post -50 1050 -13
group 2 name=Long hall
stop 2175 1300 268
stop 1300 1300 248
stop 575 1375 64
stop 100 1400 63
stop -600 1500 64
stop -725 1900 96 do=hold until=55 on=contact
post -725 1900 96
plan t buy=force id=pir-era-force src=era-style era=all conf=inferred ref=generic-template name=Era-style: force A rush
group 5 for=bomb name=East stairs
stop 1900 800 256
stop 1200 775 210
stop 950 550 192
stop 1150 50 160
stop 850 -200 96
stop 450 -300 52 do=wait throw=flash,smoke
stop -225 -650 96
post -225 -650 96
post 450 -300 52
post -300 -825 96
post 0 -500 -64
plan ct often=often id=pir-era-ct212 src=era-style era=all conf=inferred ref=generic-template name=Era-style: default 2-1-2
group 2 name=A: east and low door
stop -2618 39 144
stop -1600 -100 148
stop -1000 0 96
stop -600 -300 96
stop -225 -650 96
stop 450 -300 52 do=hold on=contact throw=flash
post -225 -650 96
post 0 -500 -64
group 1 for=rotator need=1 name=Front room
stop -2618 39 144
stop -1450 300 96
stop -1350 700 159
stop -650 950 176
stop -700 450 192 do=hold on=contact
post -600 -300 96
group 2 for=anchor name=B: long hall and ramp
stop -2618 39 144
stop -1450 300 96
stop -1350 700 159
stop -1400 1375 145
stop -1400 1700 96
stop -1728 2400 224
stop -1100 2000 96 do=hold on=contact throw=flash
post -1728 2400 224
post -1400 1700 96
plan ct when=pistol id=pir-era-ctpistol src=era-style era=all conf=inferred ref=generic-template name=Era-style: pistol 2-1-2
group 2 name=A
stop -2618 39 144
stop -1600 -100 148
stop -1000 0 96
stop -600 -300 96
stop -225 -650 96
stop 450 -300 52 do=hold on=contact throw=flash
post -225 -650 96
group 1 for=rotator need=1 name=Mid
stop -2618 39 144
stop -1450 300 96
stop -1350 700 159
stop -650 950 176 do=hold on=contact
group 2 for=anchor name=B
stop -2618 39 144
stop -1450 300 96
stop -1350 700 159
stop -1400 1375 145
stop -1400 1700 96
stop -1728 2400 224
stop -1100 2000 96 do=hold on=contact throw=flash
post -1728 2400 224
plan ct id=pir-era-ct311 src=era-style era=all conf=inferred ref=generic-template name=Era-style: 3-1-1 A heavy
group 3 name=A: east, low door, back
stop -2618 39 144
stop -1600 -100 148
stop -1000 0 96
stop -600 -300 96
stop -225 -650 96
stop 450 -300 52 do=hold on=contact throw=flash
post -225 -650 96
post 0 -500 -64
post -300 -825 96
group 1 for=rotator need=1 name=Mid
stop -2618 39 144
stop -1450 300 96
stop -1350 700 159
stop -650 950 176 do=hold on=contact
group 1 for=anchor need=1 name=B
stop -2618 39 144
stop -1450 300 96
stop -1350 700 159
stop -1400 1375 145
stop -1400 1700 96
stop -1728 2400 224
stop -1100 2000 96 do=hold on=contact
post -1728 2400 224
plan ct id=pir-era-ctantieco src=era-style era=all conf=inferred ref=generic-template name=Era-style: anti-eco nade stack
group 2 name=A, HEs
stop -2618 39 144
stop -1600 -100 148
stop -1000 0 96
stop -600 -300 96
stop -225 -650 96
stop 450 -300 52 do=hold on=contact throw=he
post -225 -650 96
group 1 for=rotator need=1 name=Mid
stop -2618 39 144
stop -1450 300 96
stop -1350 700 159
stop -650 950 176 do=hold on=contact throw=he
group 2 for=anchor name=B, HEs
stop -2618 39 144
stop -1450 300 96
stop -1350 700 159
stop -1400 1375 145
stop -1400 1700 96
stop -1728 2400 224
stop -1100 2000 96 do=hold on=contact throw=he
post -1728 2400 224
plan ct when=broke buy=save id=pir-era-cteco src=era-style era=all conf=inferred ref=generic-template name=Era-style: eco stack A
group 3 gun=save name=A, HEs
stop -2618 39 144
stop -1600 -100 148
stop -1000 0 96
stop -600 -300 96
stop -225 -650 96
stop 450 -300 52 do=hold on=contact throw=he
post -225 -650 96
group 1 gun=save name=Mid
stop -2618 39 144
stop -1450 300 96
stop -1350 700 159
stop -650 950 176 do=hold on=contact
group 1 gun=save name=B
stop -2618 39 144
stop -1450 300 96
stop -1350 700 159
stop -1400 1375 145
stop -1400 1700 96
stop -1728 2400 224 do=hold on=contact
post -1728 2400 224
