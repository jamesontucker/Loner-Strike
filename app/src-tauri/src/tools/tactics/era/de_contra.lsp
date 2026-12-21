lsp 1
book t mix
book t pistol name=Era-style: pistol B rush
book t pistol name=Era-style: pistol A diagonal
book t won name=Era-style: anti-eco start deep
book t lost name=Era-style: force A diagonal
book t gun name=CSS 2-1-2 spread, bomb left mid
book t gun name=Era-style: default, A at 0:45
book t gun name=Era-style: fake B, take A
book t gun name=Era-style: B split west and south
book t gun name=Era-style: A split diagonal and tunnel
book t gun name=CSS B rush, one to the plank
book t gun name=CSS upper A rush
book t gun name=Era-style: eco flash rush B
book t last name=Era-style: fake B, take A
book t gun name=Era-style: default, A at 0:45
book ct mix
book ct pistol name=Era-style: pistol 2-1-2
book ct won name=Era-style: anti-eco nade stack
book ct gun name=CSS upper A, lower A, mid, 2 B
book ct gun name=CONTRA-C: A low and high, B AWP choke
book ct gun name=Era-style: 3-1-1 A heavy
book ct gun name=Era-style: eco stack B
plan t often=rarely id=contra-plan src=CSS era=2005-2007 conf=well ref=CSS-contra name=CSS 2-1-2 spread, bomb left mid
finish name=Era-style: default, A at 0:45
finish name=Era-style: B split west and south
group 2 name=B
stop -1300 -1900 -400
stop -1850 -1500 -292
stop -1850 -900 -292
stop -1850 -300 -292
stop -1300 -550 -364
stop -1450 350 -292 do=hold until=55
stop -1450 600 -232 throw=flash
stop -1486 926 -256
post -1450 600 -232
post -1486 926 -256
group 1 for=bomb name=Left mid with the bomb
stop -700 -1900 -400
stop -500 -1500 -292
stop -450 -1150 -259
stop -250 -600 -230
stop -250 -250 -220
stop -650 -450 -244 do=hold until=55
stop -250 -250 -220
stop -150 250 -214
post -150 250 -214
group 2 name=A
stop -700 -1900 -400
stop 100 -1500 -244
stop 100 -1100 -244
stop 600 -1150 -280
stop 725 -225 -244
stop 1200 250 -244 do=hold until=55
stop 1536 768 -256
post 1200 250 -244
plan t src=CSS era=2005-2007 conf=common id=p5-contra-css ref=CSS-contra-d name=CSS B rush, one to the plank
group 4 for=bomb name=B rush through the box room
stop -1300 -1900 -400
stop -1850 -1500 -292
stop -1850 -900 -292
stop -1850 -300 -292
stop -1300 -550 -364
stop -1450 350 -292 do=wait throw=flash,smoke
stop -1450 600 -232 throw=flash
stop -1486 926 -256
post -1486 926 -256
post -1450 600 -232
post -1650 950 -256
group 1 name=Flash the sand, take the plank
stop -700 -1900 -400
stop -500 -1500 -292
stop -450 -1150 -259
stop -250 -600 -230
stop -250 -250 -220 throw=flash
stop -650 -450 -244
stop -1300 -550 -364
stop -1450 350 -292
stop -1450 600 -232
post -1450 350 -292
plan t src=CSS era=2005-2007 conf=common id=p5-contra-css-a ref=CSS-contra-d name=CSS upper A rush
group 4 for=bomb name=Upper A
stop -700 -1900 -400
stop 100 -1500 -244
stop 100 -1100 -244
stop 600 -1150 -280
stop 725 -225 -244
stop 1200 250 -244 do=wait throw=flash,smoke
stop 1536 768 -256
post 1536 768 -256
post 1200 250 -244
post 1750 850 -268
post 1225 600 -449
group 1 name=Mid smoke from spawn
stop -700 -1900 -400
stop -500 -1500 -292
stop -450 -1150 -259
stop -250 -600 -230
stop -250 -250 -220 throw=smoke
stop -150 250 -214 do=hold on=contact
post -150 250 -214
plan t when=pistol id=contra-era-pistolb src=era-style era=2005-2007 conf=inferred name=Era-style: pistol B rush
group 5 for=bomb name=B
stop -1300 -1900 -400
stop -1850 -1500 -292
stop -1850 -900 -292
stop -1850 -300 -292
stop -1300 -550 -364
stop -1450 350 -292 do=wait throw=flash
stop -1450 600 -232
stop -1486 926 -256
post -1486 926 -256
post -1450 600 -232
post -1650 950 -256
plan t when=pistol id=contra-era-pistola src=era-style era=2005-2007 conf=inferred name=Era-style: pistol A diagonal
group 4 for=bomb name=Diagonal
stop -700 -1900 -400
stop 100 -1500 -244
stop 100 -1100 -244
stop 600 -1150 -280
stop 725 -225 -244
stop 1200 250 -244 do=wait throw=flash
stop 1536 768 -256
post 1536 768 -256
post 1200 250 -244
post 1750 850 -268
group 1 name=Mid
stop -700 -1900 -400
stop -500 -1500 -292
stop -450 -1150 -259
stop -250 -600 -230
stop -250 -250 -220 do=hold until=35
stop -150 250 -214
post -150 250 -214
plan t deadline=80 id=contra-era-default src=era-style era=2005-2007 conf=inferred often=often name=Era-style: default, A at 0:45
group 2 for=bomb name=Diagonal
stop -700 -1900 -400
stop 100 -1500 -244
stop 100 -1100 -244
stop 600 -1150 -280
stop 725 -225 -244
stop 1200 250 -244 do=wait until=60 throw=smoke
stop 1536 768 -256
post 1536 768 -256
post 1200 250 -244
group 1 name=Lower tunnel
stop -700 -1900 -400
stop -500 -1500 -292
stop -450 -1150 -259
stop -250 -600 -230
stop -250 -250 -220
stop -150 250 -214
stop -500 450 -520
stop 500 600 -496
stop 1225 600 -449 do=wait until=60 throw=flash
stop 1536 768 -256
post 1225 600 -449
group 1 name=Upper outside
stop -700 -1900 -400
stop 100 -1500 -244
stop 100 -1100 -244
stop 600 -1150 -280
stop 775 -850 -260
stop 1100 -650 -153
stop 1450 -650 8
stop 1900 -200 8
stop 1900 500 8
stop 1900 900 8 do=wait until=60
stop 1536 768 -256
post 1750 850 -268
group 1 for=lurk name=B lurk
stop -1300 -1900 -400
stop -1850 -1500 -292
stop -1850 -900 -292
stop -1850 -300 -292
stop -1300 -550 -364
stop -1450 350 -292 do=hold until=60
post -1450 350 -292
plan t deadline=85 limit=1 id=contra-era-fakeb src=era-style era=2005-2007 conf=inferred often=rarely name=Era-style: fake B, take A
group 2 name=B fake
stop -1300 -1900 -400
stop -1850 -1500 -292
stop -1850 -900 -292
stop -1850 -300 -292
stop -1300 -550 -364
stop -1450 350 -292 do=hold until=45 throw=flash,smoke
stop -1450 600 -232 do=hold until=52 throw=flash
post -1450 600 -232
group 3 for=bomb name=A diagonal
stop -700 -1900 -400
stop 100 -1500 -244
stop 100 -1100 -244
stop 600 -1150 -280
stop 725 -225 -244
stop 1200 250 -244 do=hold until=52
stop 1536 768 -256
post 1536 768 -256
post 1200 250 -244
post 1225 600 -449
plan t deadline=75 id=contra-era-bsplit src=era-style era=2005-2007 conf=inferred often=often name=Era-style: B split west and south
group 3 for=bomb name=West tunnel route
stop -1300 -1900 -400
stop -1850 -1500 -292
stop -1850 -900 -292
stop -1850 -300 -292
stop -1300 -550 -364
stop -1450 350 -292 do=wait until=55 throw=smoke
stop -1450 600 -232 throw=flash
stop -1486 926 -256
post -1486 926 -256
post -1450 600 -232
post -1650 950 -256
group 2 name=Mid to B
stop -700 -1900 -400
stop -500 -1500 -292
stop -450 -1150 -259
stop -250 -600 -230
stop -250 -250 -220
stop -650 -450 -244
stop -1300 -550 -364
stop -1450 350 -292 do=wait until=55 throw=flash
stop -1450 600 -232
stop -1486 926 -256
post -1450 350 -292
plan t deadline=75 id=contra-era-asplit src=era-style era=2005-2007 conf=inferred name=Era-style: A split diagonal and tunnel
group 3 for=bomb name=Diagonal
stop -700 -1900 -400
stop 100 -1500 -244
stop 100 -1100 -244
stop 600 -1150 -280
stop 725 -225 -244
stop 1200 250 -244 do=wait until=55 throw=smoke,flash
stop 1536 768 -256
post 1536 768 -256
post 1200 250 -244
post 1750 850 -268
group 2 name=Lower tunnel
stop -700 -1900 -400
stop -500 -1500 -292
stop -450 -1150 -259
stop -250 -600 -230
stop -250 -250 -220
stop -150 250 -214
stop -500 450 -520
stop 500 600 -496
stop 1225 600 -449 do=wait until=55 throw=flash
stop 1536 768 -256
post 1225 600 -449
plan t when=broke buy=save id=contra-era-eco src=era-style era=2005-2007 conf=inferred often=rarely name=Era-style: eco flash rush B
group 5 name=B
stop -1300 -1900 -400
stop -1850 -1500 -292
stop -1850 -900 -292
stop -1850 -300 -292
stop -1300 -550 -364
stop -1450 350 -292 do=wait throw=flash
stop -1450 600 -232
stop -1486 926 -256
post -1486 926 -256
post -1450 600 -232
plan t id=contra-era-antieco src=era-style era=2005-2007 conf=inferred name=Era-style: anti-eco start deep
group 2 name=B
stop -1300 -1900 -400
stop -1850 -1500 -292
stop -1850 -900 -292
stop -1850 -300 -292
stop -1300 -550 -364
stop -1450 350 -292 do=hold until=55 on=contact
stop -1450 600 -232
post -1450 600 -232
group 1 name=Mid
stop -700 -1900 -400
stop -500 -1500 -292
stop -450 -1150 -259
stop -250 -600 -230
stop -250 -250 -220 do=hold until=55 on=contact
post -250 -250 -220
group 2 for=bomb name=A
stop -700 -1900 -400
stop 100 -1500 -244
stop 100 -1100 -244
stop 600 -1150 -280
stop 725 -225 -244
stop 1200 250 -244 do=hold until=55 on=contact
stop 1536 768 -256
post 1536 768 -256
plan t buy=force id=contra-era-force src=era-style era=2005-2007 conf=inferred name=Era-style: force A diagonal
group 5 for=bomb name=Diagonal
stop -700 -1900 -400
stop 100 -1500 -244
stop 100 -1100 -244
stop 600 -1150 -280
stop 725 -225 -244
stop 1200 250 -244 do=wait throw=flash,smoke
stop 1536 768 -256
post 1536 768 -256
post 1200 250 -244
post 1225 600 -449
post 1750 850 -268
plan ct often=often ref=CSS-contra src=CSS era=2005-2007 conf=well id=contra-plan-ct name=CSS upper A, lower A, mid, 2 B
group 1 name=Upper A
stop 100 1150 -340
stop 875 1175 -332
stop 1300 1075 -268
stop 1536 768 -256
stop 1200 250 -244 do=hold on=contact throw=flash
post 1536 768 -256
group 1 name=Lower A
stop 100 1150 -340
stop 875 1175 -332
stop 1300 1075 -268
stop 1536 768 -256
stop 1225 600 -449 do=hold on=contact
post 1536 768 -256
group 1 for=rotator need=1 name=Mid
stop 100 1150 -340
stop -100 750 -241 do=hold on=contact
post -150 250 -214
group 2 for=anchor name=B
stop 100 1150 -340
stop -650 1150 -340
stop -1050 1000 -292
stop -1486 926 -256
stop -1450 600 -232 do=hold on=contact throw=flash
post -1486 926 -256
post -1650 950 -256
plan ct src=CONTRA-C era=2005 conf=well id=p5-contra-c ref=CONTRA-C name=CONTRA-C: A low and high, B AWP choke
group 2 name=A: one low, one high crossfire
stop 100 1150 -340
stop 875 1175 -332
stop 1300 1075 -268
stop 1536 768 -256
stop 1225 600 -449 do=hold on=contact throw=flash
post 1536 768 -256
post 1200 250 -244
group 1 for=rotator need=1 name=Mid: window room
stop 100 1150 -340
stop -100 750 -241 do=hold on=contact
post -150 250 -214
group 2 for=awp name=B: AWP on the choke, defensive back
stop 100 1150 -340
stop -650 1150 -340
stop -1050 1000 -292
stop -1486 926 -256
stop -1450 600 -232 do=hold on=contact
post -1486 926 -256
post -1650 950 -256
plan ct when=pistol id=contra-era-ctpistol src=era-style era=2005-2007 conf=inferred name=Era-style: pistol 2-1-2
group 2 name=A
stop 100 1150 -340
stop 875 1175 -332
stop 1300 1075 -268
stop 1536 768 -256
stop 1200 250 -244 do=hold on=contact throw=flash
post 1536 768 -256
post 1225 600 -449
group 1 for=rotator need=1 name=Mid
stop 100 1150 -340
stop -100 750 -241 do=hold on=contact
group 2 for=anchor name=B
stop 100 1150 -340
stop -650 1150 -340
stop -1050 1000 -292
stop -1486 926 -256
stop -1450 600 -232 do=hold on=contact throw=flash
post -1486 926 -256
plan ct id=contra-era-ct311 src=era-style era=2005-2007 conf=inferred name=Era-style: 3-1-1 A heavy
group 3 name=A: upper, lower, outside
stop 100 1150 -340
stop 875 1175 -332
stop 1300 1075 -268
stop 1536 768 -256
stop 1200 250 -244 do=hold on=contact throw=flash
post 1536 768 -256
post 1225 600 -449
post 1750 850 -268
group 1 for=rotator need=1 name=Mid
stop 100 1150 -340
stop -100 750 -241 do=hold on=contact
group 1 for=anchor need=1 name=B
stop 100 1150 -340
stop -650 1150 -340
stop -1050 1000 -292
stop -1486 926 -256
stop -1450 600 -232 do=hold on=contact
post -1486 926 -256
plan ct id=contra-era-ctantieco src=era-style era=2005-2007 conf=inferred name=Era-style: anti-eco nade stack
group 2 name=A, HEs
stop 100 1150 -340
stop 875 1175 -332
stop 1300 1075 -268
stop 1536 768 -256
stop 1200 250 -244 do=hold on=contact throw=he
post 1536 768 -256
group 1 for=rotator need=1 name=Mid
stop 100 1150 -340
stop -100 750 -241 do=hold on=contact throw=he
group 2 for=anchor name=B, HEs
stop 100 1150 -340
stop -650 1150 -340
stop -1050 1000 -292
stop -1486 926 -256
stop -1450 600 -232 do=hold on=contact throw=he
post -1486 926 -256
plan ct when=broke buy=save id=contra-era-cteco src=era-style era=2005-2007 conf=inferred often=rarely name=Era-style: eco stack B
group 3 gun=save name=B, HEs
stop 100 1150 -340
stop -650 1150 -340
stop -1050 1000 -292
stop -1486 926 -256
stop -1450 600 -232 do=hold on=contact throw=he
post -1486 926 -256
group 1 gun=save name=Mid
stop 100 1150 -340
stop -100 750 -241 do=hold on=contact
group 1 gun=save name=A
stop 100 1150 -340
stop 875 1175 -332
stop 1300 1075 -268
stop 1536 768 -256 do=hold on=contact
post 1536 768 -256
