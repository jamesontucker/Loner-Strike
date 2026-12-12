lsp 1
book t mix
book t pistol name=CSS pistol A at 0:40
book t pistol name=compLexity pistol 5-6 then kitty
book t won name=Era-style: anti-eco spread
book t lost name=compLexity early buy kitty
book t gun name=CSS default A at 0:40
book t gun name=CSS strong kitty
book t gun name=CSS A sewer
book t gun name=CSS B sewer
book t gun name=CSS fake A, take B
book t gun name=compLexity default 2-2-1
book t gun name=compLexity pick: flash mid, hit A
book t gun name=compLexity eco
book t gun name=FAKE-04: blue door fake, B both sides
book t gun name=SK sewer rush to the squeaky door
book t last name=CSS fake A, take B
book t gun name=Demo: kitty to A
book t gun name=Demo: kitty to A
book t gun name=Demo: kitty to A
book t gun name=Demo: kitty and sewers to A
book t gun name=Demo: kitty and sewers to A
book t gun name=Demo: A rush through kitty
book ct mix
book ct pistol name=compLexity pistol left side
book ct pistol name=Rival pistol triple stack mid
book ct won name=compLexity anti-eco 2-1-2
book ct gun name=CSS default
book ct gun name=CSS setup B: kitty AWP
book ct gun name=CSS setup C: sewer man
book ct gun name=compLexity mid push
book ct gun name=compLexity standard 2-1-2
book ct gun name=compLexity 2-1-2 kitty push
book ct gun name=Era-style: eco stack A
book ct gun name=Demo 3-1-1
book ct gun name=Demo 3-1-1
book ct gun name=Demo 3-0-2
plan t when=pistol src=CSS era=all conf=well id=mill-t1 ref=CSS-mill name=CSS pistol A at 0:40
group 2 for=bomb name=Kitty pair
stop 170 -350 0
stop -400 100 0
stop -950 320 -112 do=wait until=30
stop -900 1000 -112
stop -850 1450 -112
stop -1300 1550 -110 do=hold until=45
stop -1430 1850 -54 throw=flash
stop -1250 2250 0
stop -500 2350 0
post -500 2350 0
post -1250 2250 0
group 2 name=Mid pair
stop 170 -350 0
stop -400 100 0
stop -950 320 -112 do=wait until=30
stop -850 1450 -112
stop -300 1550 -112
stop 60 1850 -54 do=hold until=45
stop 0 2250 0 throw=flash
stop -500 2350 0
post 0 2250 0
post -850 2580 0
group 1 job=flank name=SA2 flank
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112 do=hold until=45
stop 60 1150 -112
stop 60 1850 -54 do=hold until=45
stop 0 2250 0
stop -500 2350 0
post 0 2250 0
plan t deadline=62 often=often src=CSS era=all conf=well id=mill-t2 ref=CSS-mill name=CSS default A at 0:40
group 2 for=bomb name=Kitty
stop 170 -350 0
stop -400 100 0
stop -950 320 -112 do=wait until=30
stop -900 1000 -112
stop -850 1450 -112
stop -1300 1550 -110 do=hold until=42
stop -1430 1850 -54 throw=flash
stop -1250 2250 0
stop -500 2350 0
post -500 2350 0
post -1250 2250 0
group 1 name=Mid smoke
stop 170 -350 0
stop -400 100 0
stop -950 320 -112 do=wait until=30
stop -850 1450 -112
stop -300 1550 -112 throw=smoke
stop 60 1850 -54 do=hold until=42
stop 0 2250 0 throw=flash
stop -500 2350 0
post 0 2250 0
group 2 for=awp name=SA2 pick and cover
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112
stop 60 1150 -112 do=hold until=42
stop 60 1850 -54
stop 0 2250 0
stop -500 2350 0
post -850 2580 0
plan t deadline=62 src=CSS era=all conf=well id=mill-t3 ref=CSS-mill name=CSS strong kitty
group 3 for=bomb name=Kitty
stop 170 -350 0
stop -400 100 0
stop -950 320 -112 do=wait until=30
stop -900 1000 -112
stop -850 1450 -112
stop -1300 1550 -110 do=hold until=42
stop -1430 1850 -54 throw=flash,smoke
stop -1250 2250 0
stop -500 2350 0
post -500 2350 0
post -1250 2250 0
post -850 2580 0
group 1 name=Mid
stop 170 -350 0
stop -400 100 0
stop -950 320 -112 do=wait until=30
stop -850 1450 -112
stop -300 1550 -112
stop 60 1850 -54 do=hold until=42
stop 0 2250 0 throw=flash
stop -500 2350 0
post 0 2250 0
group 1 for=lurk name=SA2
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112 do=hold until=45
stop 60 1150 -112
stop 60 1850 -54
post 60 1850 -54
plan t deadline=62 src=CSS era=all conf=well id=mill-t4 ref=CSS-mill name=CSS A sewer
group 1 for=lurk name=Sewer under A
stop 170 -350 0
stop -400 100 0
stop -950 320 -112
stop -1130 800 -270
stop -1130 1800 -270 do=hold until=40
stop -1125 2550 -157
stop -850 2580 0 throw=flash,smoke
stop -500 2350 0
post -850 2580 0
group 3 for=bomb name=Kitty push
stop 170 -350 0
stop -400 100 0
stop -950 320 -112 do=wait until=30
stop -900 1000 -112
stop -850 1450 -112
stop -1300 1550 -110 do=hold until=42
stop -1430 1850 -54 throw=flash
stop -1250 2250 0
stop -500 2350 0
post -500 2350 0
post -1250 2250 0
group 1 name=Mid
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112
stop 60 1150 -112
stop 60 1850 -54 do=hold until=42
stop 0 2250 0 throw=flash
stop -500 2350 0
post 0 2250 0
plan t deadline=66 src=CSS era=all conf=well id=mill-t5 ref=CSS-mill name=CSS B sewer
group 3 for=bomb name=Sewer trio with the bomb
stop 170 -350 0
stop -400 100 0
stop -950 320 -112
stop -1130 800 -270
stop -1130 1800 -270
stop -25 2400 -158
stop 800 2730 -160 do=wait
stop 2300 3020 -160
stop 2420 2830 -128 throw=flash
stop 1850 2850 208
stop 1850 2600 208
post 1850 2600 208
post 1850 2850 208
post 2350 2420 176
group 2 name=Spiral pair
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112 do=hold until=40
stop 950 1250 -112
stop 1000 1550 -78
stop 750 1900 -25
stop 650 2300 0 do=wait throw=flash
stop 650 2600 120
stop 1100 2500 208
stop 1525 2500 208
post 1100 2500 208
post 1525 2500 208
plan t deadline=68 limit=1 src=CSS era=all conf=well id=mill-t6 ref=CSS-mill name=CSS fake A, take B
group 1 name=Kitty fake
stop 170 -350 0
stop -400 100 0
stop -950 320 -112 do=wait until=25
stop -900 1000 -112
stop -850 1450 -112
stop -1300 1550 -110 do=hold until=36 throw=flash,smoke
stop -1430 1850 -54 do=hold until=42 throw=flash
stop -1250 2250 0 do=hold on=contact
post -1250 2250 0
group 2 name=Mid smoke, cross to B
stop 170 -350 0
stop -400 100 0
stop -950 320 -112 do=wait until=25
stop -850 1450 -112
stop -300 1550 -112 throw=smoke
stop 60 1850 -54 do=hold until=40 throw=flash
stop 60 1150 -112
stop 450 1200 -112
stop 950 1250 -112
stop 750 1900 -25 do=wait
stop 650 2300 0
stop 1100 2500 208
post 1100 2500 208
post 1525 2500 208
group 2 for=bomb name=SA2 up the spiral
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112 do=hold until=40
stop 950 1250 -112
stop 1000 1550 -78
stop 750 1900 -25 do=wait throw=flash
stop 650 2300 0
stop 650 2600 120
stop 1100 2500 208
stop 1850 2600 208
post 1850 2600 208
post 1525 2500 208
plan t when=pistol src=compLexity era=2005-2007 conf=well id=mill-t7 ref=PB-col-mill name=compLexity pistol 5-6 then kitty
group 1 name=tr1p: centre, dark room, spiral
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112
stop 950 1250 -112
stop 750 1900 -25 do=hold until=50
stop 950 1250 -112
stop 60 1150 -112
stop 60 1850 -54
stop 0 2250 0
stop -500 2350 0
post 0 2250 0
group 1 name=fRoD: centre, back through 4
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112
stop 950 1250 -112 do=hold until=35
stop 450 1200 -112
stop 60 1150 -112
stop -300 1550 -112
stop -850 1450 -112
stop -1300 1550 -110
stop -1250 2250 0
post -1250 2250 0
group 3 for=bomb name=Rest hold SA1, hit through kitty
stop 170 -350 0
stop -400 100 0
stop -950 320 -112 do=hold until=45
stop -900 1000 -112
stop -850 1450 -112
stop -1300 1550 -110 do=wait
stop -1430 1850 -54 throw=flash
stop -1250 2250 0
stop -500 2350 0
post -500 2350 0
post -850 2580 0
plan t when=broke buy=save src=compLexity era=2005-2007 conf=well id=mill-t8 ref=PB-col-mill name=compLexity eco
group 2 for=bomb name=fRoD, Warden: bomb via 1, wait in 5
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112 do=hold until=55
stop 60 1150 -112
stop 60 1850 -54
stop 0 2250 0 throw=flash
stop -500 2350 0
post -500 2350 0
post 0 2250 0
group 1 job=bait name=tr1p: draw at the spiral
stop 170 -350 0
stop 1000 0 -96
stop 650 520 -128
stop 450 1200 -112
stop 950 1250 -112
stop 750 1900 -25
stop 650 2300 0 do=hold until=50
post 650 2300 0
group 1 name=Storm: kitty
stop 170 -350 0
stop -400 100 0
stop -950 320 -112
stop -900 1000 -112
stop -850 1450 -112
stop -1300 1550 -110 do=hold until=50
stop -1430 1850 -54
stop -1250 2250 0
post -1250 2250 0
group 1 name=exodus: storm mid
stop 170 -350 0
stop -400 100 0
stop -950 320 -112
stop -850 1450 -112
stop -300 1550 -112
stop 60 1850 -54 do=wait until=50
stop 0 2250 0
stop -500 2350 0
post -850 2580 0
plan t buy=force src=compLexity era=2005-2007 conf=well id=mill-t9 ref=PB-col-mill name=compLexity early buy kitty
group 3 for=bomb name=exodus, Warden, Storm: climb kitty
stop 170 -350 0
stop -400 100 0
stop -950 320 -112 do=hold until=35
stop -900 1000 -112
stop -850 1450 -112
stop -1300 1550 -110 do=wait
stop -1430 1850 -54 throw=flash
stop -1250 2250 0
stop -500 2350 0
post -500 2350 0
post -1250 2250 0
post -850 2580 0
group 2 name=fRoD, tr1p: flash mid, fall back
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112
stop 60 1150 -112 throw=flash
stop 60 1850 -54 do=hold until=45 throw=smoke
stop -300 1550 -112
stop -850 1450 -112
stop -1300 1550 -110
stop -1430 1850 -54
stop -1250 2250 0
post -1250 2250 0
plan t deadline=62 often=often src=compLexity era=2005-2007 conf=well id=mill-t10 ref=PB-col-mill name=compLexity default 2-2-1
group 2 name=fRoD, tr1p: hold 5
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112 do=hold until=42
stop 60 1150 -112
stop 60 1850 -54 throw=flash
stop 0 2250 0
stop -500 2350 0
post 0 2250 0
group 2 for=bomb name=exodus, Warden: kitty and mid
stop 170 -350 0
stop -400 100 0
stop -950 320 -112
stop -900 1000 -112
stop -850 1450 -112
stop -1300 1550 -110 do=hold until=42
stop -1430 1850 -54 throw=flash
stop -1250 2250 0
stop -500 2350 0
post -500 2350 0
post -1250 2250 0
group 1 for=lurk name=Storm: sewer lurk, read A
stop 170 -350 0
stop -400 100 0
stop -950 320 -112
stop -1130 800 -270
stop -1130 1800 -270 do=hold until=40
stop -1125 2550 -157
stop -850 2580 0
post -850 2580 0
plan t deadline=62 src=compLexity era=2005-2007 conf=well id=mill-t10b ref=PB-col-mill name=compLexity pick: flash mid, hit A
group 3 for=bomb name=Warden, tr1p, fRoD: flash mid
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112
stop 60 1150 -112 do=hold until=40
stop 60 1850 -54 throw=flash,flash
stop 0 2250 0
stop -500 2350 0
post -500 2350 0
post 0 2250 0
group 2 name=exodus, Storm: kitty
stop 170 -350 0
stop -400 100 0
stop -950 320 -112
stop -900 1000 -112
stop -850 1450 -112
stop -1300 1550 -110 do=hold until=42
stop -1430 1850 -54 throw=flash
stop -1250 2250 0
stop -500 2350 0
post -1250 2250 0
post -850 2580 0
plan t src=era-style era=all conf=inferred id=mill-era-antieco name=Era-style: anti-eco spread
group 2 for=bomb name=Kitty
stop 170 -350 0
stop -400 100 0
stop -950 320 -112 do=hold until=30
stop -900 1000 -112
stop -850 1450 -112
stop -1300 1550 -110 do=hold until=55 on=contact
stop -1250 2250 0
stop -500 2350 0
post -500 2350 0
group 2 name=Mid
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112 do=hold until=30
stop 60 1150 -112
stop 60 1850 -54 do=hold until=55 on=contact
stop 0 2250 0
stop -500 2350 0
post 0 2250 0
group 1 for=lurk name=Right mid
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112
stop 950 1250 -112
stop 1000 1550 -78 do=hold until=55 on=contact
stop 750 1900 -25
post 750 1900 -25
plan t deadline=90 limit=1 src=FAKE-04 era=2004 conf=common id=p5-mill-fake ref=FAKE-04 often=rarely name=FAKE-04: blue door fake, B both sides
group 2 name=Sewer group: blue-door stairs
stop 170 -350 0
stop -400 100 0
stop -950 320 -112
stop -1130 800 -270
stop -1130 1800 -270
stop -25 2400 -158
stop 800 2730 -160
stop 2300 3020 -160
stop 2420 2830 -128 do=wait until=60 throw=flash
stop 1850 2850 208
stop 1850 2600 208
post 1850 2850 208
post 2350 2420 176
group 1 name=Flank watch, then right group
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112
stop 950 1250 -112
stop 1000 1550 -78 do=hold until=45
stop 750 1900 -25
stop 650 2300 0
stop 650 2600 120
stop 1100 2500 208
post 1100 2500 208
group 2 for=bomb name=Right: stairs, smokes and flashes
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112 do=hold until=50
stop 950 1250 -112
stop 1000 1550 -78
stop 750 1900 -25 do=wait until=60 throw=smoke
stop 650 2300 0 throw=flash
stop 650 2600 120
stop 1100 2500 208
stop 1850 2600 208
post 1850 2600 208
post 1525 2500 208
plan t src=SK era=2004 conf=common id=p6-mill ref=TRENDS-04 often=rarely name=SK sewer rush to the squeaky door
group 4 for=bomb name=Sewer rush
stop 170 -350 0
stop -400 100 0
stop -950 320 -112
stop -1130 800 -270
stop -1130 1800 -270
stop -25 2400 -158
stop 800 2730 -160
stop 2300 3020 -160
stop 2420 2830 -128 do=wait throw=flash
stop 1850 2850 208
stop 1850 2600 208
post 1850 2600 208
post 1850 2850 208
post 2350 2420 176
post 1525 2500 208
group 1 name=Spiral
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 625 800 -114
stop 450 1200 -112
stop 950 1250 -112
stop 1000 1550 -78
stop 750 1900 -25
stop 650 2300 0 do=wait
stop 650 2600 120
stop 1100 2500 208
post 1100 2500 208
plan ct often=often src=CSS era=all conf=well id=mill-ct-css ref=CSS-mill name=CSS default
group 2 name=Kitty M4s
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0
stop -500 2350 0
stop -1250 2250 0 do=hold on=contact throw=flash
post -500 2350 0
group 1 for=rotator need=1 name=Right mid
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0 do=hold on=contact
post -500 2350 0
group 1 name=Left mid
stop 100 3650 48
stop 100 2800 0
stop 775 2200 4 do=hold on=contact
post 650 2300 0
group 1 for=awp gun=awp name=B AWP
stop 100 3650 48
stop 800 2980 48
stop 1300 2980 59
stop 1850 2600 208
stop 1525 2500 208 do=hold on=contact
post 1850 2600 208
plan ct src=CSS era=all conf=well id=mill-ct-cssB ref=CSS-mill name=CSS setup B: kitty AWP
group 2 for=awp name=Kitty AWP and M4
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0
stop -500 2350 0
stop -1250 2250 0 do=hold on=contact
post -500 2350 0
group 1 for=rotator need=1 name=Left mid by CT spawn
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0 do=hold on=contact throw=flash
group 1 name=Left mid by the grates
stop 100 3650 48
stop 100 2800 0
stop 650 2300 0
stop 775 2200 4 do=hold on=contact
post 1100 2500 208
group 1 for=anchor gun=awp name=B AWP
stop 100 3650 48
stop 800 2980 48
stop 1300 2980 59
stop 1850 2600 208
stop 1525 2500 208 do=hold on=contact
post 1850 2600 208
plan ct src=CSS era=all conf=well id=mill-ct-cssC ref=CSS-mill name=CSS setup C: sewer man
group 2 name=Kitty
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0
stop -500 2350 0
stop -1250 2250 0 do=hold on=contact throw=flash
post -500 2350 0
group 1 name=Sewers
stop 100 3650 48
stop 100 2800 0
stop -25 2400 -158 do=hold on=contact
post -1125 2550 -157
group 1 for=rotator need=1 name=Right mid
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0 do=hold on=contact
group 1 for=anchor gun=awp name=B AWP
stop 100 3650 48
stop 800 2980 48
stop 1300 2980 59
stop 1850 2600 208
stop 1525 2500 208 do=hold on=contact
post 1850 2600 208
plan ct when=pistol src=compLexity era=2005-2007 conf=well id=mill-ct-colpistol ref=PB-col-mill name=compLexity pistol left side
group 1 name=Warden: drops in the sewers
stop 100 3650 48
stop 100 2800 0
stop -25 2400 -158 do=hold on=contact
post -1125 2550 -157
group 1 for=rotator need=1 name=fRoD: mid
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0 do=hold on=contact throw=he
post -500 2350 0
group 2 name=Storm, tr1p: aggressive spiral
stop 100 3650 48
stop 100 2800 0
stop 650 2300 0
stop 775 2200 4 do=hold on=contact throw=flash
post 650 2300 0
group 1 for=anchor name=exodus: bridge
stop 100 3650 48
stop 800 2980 48
stop 1300 2980 59
stop 1850 2600 208
stop 1100 2500 208 do=hold on=contact
post 1850 2600 208
plan ct src=compLexity era=2005-2007 conf=well id=mill-ct-colantieco ref=PB-col-mill name=compLexity anti-eco 2-1-2
group 2 name=Storm, tr1p: watch the 6 exit
stop 100 3650 48
stop 100 2800 0
stop 650 2300 0
stop 775 2200 4 do=hold on=contact throw=he
post 1100 2500 208
group 1 for=rotator need=1 name=Warden: mid
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0 do=hold on=contact throw=he
group 1 for=awp name=fRoD: AWP on the 2 exit
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0
stop -500 2350 0
stop -1250 2250 0 do=hold on=contact
post -500 2350 0
group 1 name=exodus: push the sewers
stop 100 3650 48
stop 100 2800 0
stop -25 2400 -158
stop -600 2420 -153
stop -1125 2550 -157 do=hold on=contact
post -850 2580 0
plan ct src=compLexity era=2005-2007 conf=well id=mill-ct-colmid ref=PB-col-mill name=compLexity mid push
group 1 for=anchor name=Storm: B end, watches 5
stop 100 3650 48
stop 100 2800 0
stop 650 2300 0
stop 775 2200 4 do=hold on=contact
post 1100 2500 208
group 1 for=awp name=fRoD: A end, watches 2
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0
stop -500 2350 0
stop -1250 2250 0 do=hold on=contact
post -500 2350 0
group 3 name=tr1p, Warden, exodus: press mid
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0 throw=flash
stop 60 1850 -54 do=hold until=30 on=contact
stop 0 2250 0 do=hold on=contact
post 0 2250 0
plan ct often=often src=compLexity era=2005-2007 conf=well id=mill-ct-col212 ref=PB-col-mill name=compLexity standard 2-1-2
group 1 for=anchor name=Storm: behind the boxes
stop 100 3650 48
stop 800 2980 48
stop 1300 2980 59
stop 1850 2600 208
stop 1525 2500 208 do=hold on=contact
post 1850 2600 208
group 1 name=tr1p: from the bridge
stop 100 3650 48
stop 800 2980 48
stop 1300 2980 59
stop 1850 2600 208
stop 1100 2500 208 do=hold on=contact throw=flash
post 1850 2600 208
group 1 for=rotator need=1 name=Warden: mid
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0 do=hold on=contact
group 2 for=awp name=exodus, fRoD: right side, box by mid
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0
stop -500 2350 0
stop -1250 2250 0 do=hold on=contact throw=flash
post -500 2350 0
plan ct src=compLexity era=2005-2007 conf=well id=mill-ct-col212k ref=PB-col-mill name=compLexity 2-1-2 kitty push
group 1 for=anchor name=Storm: behind the boxes
stop 100 3650 48
stop 800 2980 48
stop 1300 2980 59
stop 1850 2600 208
stop 1525 2500 208 do=hold on=contact
post 1850 2600 208
group 2 for=rotator need=1 name=tr1p bridge, Warden mid
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0 do=hold on=contact
post 1100 2500 208
group 1 job=entry name=exodus: drop into 2 under smokes
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0
stop -1250 2250 0 throw=smoke
stop -1430 1850 -54 do=hold until=35 on=contact
stop -1250 2250 0 do=hold on=contact
post -500 2350 0
group 1 for=awp gun=awp name=fRoD: AWP on the 2 exit
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0
stop -500 2350 0
stop -1250 2250 0 do=hold on=contact
post -500 2350 0
plan ct when=pistol src=Rival era=2004 conf=well id=p5-mill-rival ref=BP-Rival name=Rival pistol triple stack mid
group 3 for=rotator name=Triple stack, top of the mid ramp
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0 do=hold on=contact throw=flash
post -500 2350 0
post -850 2580 0
post -1250 2250 0
group 1 for=anchor need=1 name=Left entrance crossfire
stop 100 3650 48
stop 800 2980 48
stop 1300 2980 59
stop 1850 2600 208
stop 1525 2500 208 do=hold on=contact
post 1850 2600 208
group 1 name=Site man, checks the blue door
stop 100 3650 48
stop 800 2980 48
stop 1300 2980 59
stop 1850 2600 208
stop 1850 2850 208 do=hold on=contact
post 1850 2600 208
plan ct when=broke buy=save src=era-style era=all conf=inferred id=mill-era-cteco often=rarely name=Era-style: eco stack A
group 3 gun=save name=Kitty, HEs
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0
stop -500 2350 0
stop -1250 2250 0 do=hold on=contact throw=he
post -500 2350 0
group 1 gun=save name=Mid
stop 100 3650 48
stop 100 2800 0
stop 0 2250 0 do=hold on=contact
group 1 gun=save name=B
stop 100 3650 48
stop 800 2980 48
stop 1300 2980 59
stop 1850 2600 208 do=hold on=contact
post 1850 2600 208
plan t deadline=55 src=demos-2008 era=all conf=well id=demo-cpl_mill-1 name=Demo: kitty to A
group 4 for=bomb name=Kitty
stop 170 -350 0
stop -400 100 0
stop -950 320 -112
stop -900 1000 -112
stop -850 1450 -112
stop -1300 1550 -110 do=wait until=28 throw=flash
stop -1430 1850 -54 throw=flash
stop -1250 2250 0
stop -500 2350 0
post -500 2350 0
post -850 2580 0
post -1250 2250 0
group 1 name=Mid
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 450 1200 -112
stop 60 1150 -112 do=wait until=28
stop 60 1850 -54 throw=flash
stop 0 2250 0
stop -500 2350 0
post 0 2250 0
plan t deadline=58 src=demos-2008 era=all conf=well id=demo-cpl_mill-2 name=Demo: kitty and sewers to A
group 3 for=bomb name=Kitty
stop 170 -350 0
stop -400 100 0
stop -950 320 -112
stop -900 1000 -112
stop -850 1450 -112
stop -1300 1550 -110 do=wait until=30 throw=flash
stop -1430 1850 -54 throw=flash
stop -1250 2250 0
stop -500 2350 0
post -500 2350 0
post -1250 2250 0
group 2 name=Sewers
stop 450 -350 -1
stop -400 100 0
stop -950 320 -112
stop -1130 800 -270
stop -1130 1800 -270 do=wait until=30
stop -25 2400 -158
stop -600 2420 -153
stop -1125 2550 -157
stop -850 2580 0
post -850 2580 0
plan t deadline=28 src=demos-2008 era=all conf=well id=demo-cpl_mill-3 name=Demo: A rush through kitty
group 4 for=bomb name=Kitty
stop 170 -350 0
stop -400 100 0
stop -950 320 -112
stop -900 1000 -112
stop -1300 1550 -110 do=wait throw=flash
stop -1430 1850 -54 throw=flash
stop -1250 2250 0
stop -500 2350 0
post -500 2350 0
post -850 2580 0
post -1250 2250 0
group 1 name=Mid
stop 450 -350 -1
stop 1000 0 -96
stop 650 520 -128
stop 450 1200 -112
stop 60 1150 -112 do=wait
stop 60 1850 -54 throw=flash
stop 0 2250 0
stop -500 2350 0
post 0 2250 0
plan ct src=demos-2008 era=all conf=well id=demo-cpl_mill-c1 name=Demo 3-1-1
group 1 name=A back: HE the kitty exit
stop 100 3650 48
stop 100 2800 0
stop -850 2580 0 do=hold throw=he
post -850 2580 0
group 1 name=A site
stop 100 3650 48
stop 100 2800 0
stop -500 2350 0 do=hold on=contact throw=flash
post -500 2350 0
group 1 name=A west
stop 100 3650 48
stop 100 2800 0
stop -850 2580 0
stop -1250 2250 0 do=hold on=contact throw=flash
post -1250 2250 0
group 1 for=rotator name=CT top
stop 100 3650 48
stop 100 2800 0 do=hold on=contact
post 100 2800 0
group 1 for=anchor name=B hold
stop 100 3650 48
stop 800 2980 48
stop 1300 2980 59
stop 1525 2500 208 do=hold on=contact
post 1850 2600 208
plan ct src=demos-2008 era=all conf=well id=demo-cpl_mill-c2 name=Demo 3-0-2
group 1 name=A back: HE the kitty exit
stop 100 3650 48
stop 100 2800 0
stop -850 2580 0 do=hold throw=he
post -850 2580 0
group 1 name=A site
stop 100 3650 48
stop 100 2800 0
stop -500 2350 0 do=hold on=contact throw=flash
post -500 2350 0
group 1 name=A west
stop 100 3650 48
stop 100 2800 0
stop -850 2580 0
stop -1250 2250 0 do=hold on=contact throw=flash
post -1250 2250 0
group 1 for=anchor name=B hold
stop 100 3650 48
stop 800 2980 48
stop 1300 2980 59
stop 1525 2500 208 do=hold on=contact
post 1850 2600 208
group 1 name=Bridge
stop 100 3650 48
stop 800 2980 48
stop 1100 2500 208 do=hold on=contact
post 1100 2500 208
