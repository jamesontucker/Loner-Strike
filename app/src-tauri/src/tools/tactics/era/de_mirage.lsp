lsp 1
book t mix
book t pistol name=Era-style: pistol mid, B on call
book t pistol name=Era-style: pistol pit rush A
book t won name=Era-style: anti-eco spread
book t lost name=Era-style: force pit rush A
book t gun name=Era-style: 4-1 lurker default
book t gun name=Era-style: A split 2-3
book t gun name=Era-style: B through mid, smokes
book t gun name=Era-style: fake B, take A
book t gun name=Era-style: spread
book t gun name=Era-style: eco hunt mid
book t last name=Era-style: A split 2-3
book t gun name=Era-style: B through mid, smokes
book ct mix
book ct pistol name=Era-style: pistol A crossfire
book ct won name=Era-style: anti-eco passive
book ct lost name=Era-style: force, A-to-mid link
book ct gun name=Era-style: site-heavy, light mid
book ct gun name=Era-style: aggressive mid
book ct gun name=Era-style: 2-1-2
book ct gun name=Era-style: eco stack A
plan t when=pistol id=mirage-era-pistol src=era-style era=2010-2012 conf=inferred ref=strike-derived name=Era-style: pistol mid, B on call
group 1 job=bait name=Fake A at the pit, back to mid
stop 1150 700 0
stop 1100 0 0
stop 700 -150 -96
stop 450 -650 -96 do=hold until=25 throw=flash
stop 700 -150 -96
stop 275 550 0
stop -300 550 0 do=hold on=contact
post -300 550 0
group 4 for=bomb name=Mid, then B
stop 1000 900 0
stop 275 550 0
stop -300 550 0
stop -600 350 -95
stop -900 -150 -25 do=wait until=30 throw=flash
stop -600 350 -95
stop -900 650 0
stop -1250 1250 0
stop -1550 1200 0 throw=flash
stop -2300 1290 0
post -2300 1290 0
post -1550 1200 0
post -2700 1200 0
plan t when=pistol id=mirage-era-pistola src=era-style era=2010-2012 conf=inferred ref=strike-derived name=Era-style: pistol pit rush A
group 4 for=bomb name=Pit
stop 1150 700 0
stop 1100 0 0
stop 700 -150 -96
stop 450 -650 -96 do=wait throw=flash
stop 150 -600 -51 throw=flash
stop -300 -1000 0
stop -700 -1170 0
post -700 -1170 0
post -300 -1000 0
post -950 -900 0
group 1 name=Mid watch
stop 1000 900 0
stop 275 550 0
stop -300 550 0
stop -600 350 -95 do=hold until=35
post -600 350 -95
plan t deadline=62 often=rarely id=mirage-plan src=era-style era=2010-2012 conf=inferred ref=strike-derived name=Era-style: 4-1 lurker default
group 2 for=bomb name=Pit pair
stop 1150 700 0
stop 1100 0 0
stop 700 -150 -96
stop 450 -650 -96 do=wait until=38
stop 150 -600 -51 throw=flash
stop -300 -1000 0
stop -700 -1170 0
post -700 -1170 0
post -300 -1000 0
group 2 move=walk name=Carpets pair, silent
stop 1150 700 0
stop 1100 0 0
stop 825 -750 96
stop 550 -1175 128 do=wait until=38
stop 0 -1050 128 throw=flash
stop -150 -950 0
stop -700 -1170 0
post -150 -950 0
post -950 -900 0
group 1 for=lurk name=Lurker: mid, A through the corridor
stop 1000 900 0
stop 275 550 0
stop -300 550 0
stop -600 350 -95
stop -600 350 -95 do=hold until=42
stop -900 -150 -25
stop -800 -650 0
stop -700 -1170 0
post -800 -650 0
plan t deadline=55 limit=2 id=mirage-era-asplit src=era-style era=2010-2012 conf=inferred ref=strike-derived often=rarely name=Era-style: A split 2-3
group 2 move=walk name=Carpets, quiet
stop 1150 700 0
stop 1100 0 0
stop 825 -750 96
stop 550 -1175 128 do=wait until=32
stop 0 -1050 128 throw=flash
stop -150 -950 0
stop -700 -1170 0
post -150 -950 0
group 3 for=bomb name=Fast pit
stop 1150 700 0
stop 1100 0 0
stop 700 -150 -96
stop 450 -650 -96 do=wait until=32 throw=flash
stop 150 -600 -51 throw=flash,he
stop -300 -1000 0
stop -700 -1170 0
post -700 -1170 0
post -300 -1000 0
post -950 -900 0
plan t deadline=80 id=mirage-era-bmid src=era-style era=2010-2012 conf=inferred ref=strike-derived often=often name=Era-style: B through mid, smokes
group 4 for=bomb name=Mid to B
stop 1000 900 0
stop 275 550 0
stop -300 550 0
stop -900 650 0 throw=smoke
stop -1250 1250 0 do=wait throw=smoke,flash
stop -1550 1200 0 throw=flash
stop -2300 1290 0
post -2300 1290 0
post -1550 1200 0
post -2600 1000 0
post -2700 1200 0
group 1 name=B halls
stop 1000 900 0
stop 1100 1350 -96
stop 500 1550 -96
stop 300 1800 24
stop -1000 1550 88
stop -1550 1800 88
stop -2050 1800 120
stop -2000 1675 0 do=hold until=55
stop -2300 1290 0
post -2000 1675 0
plan t deadline=65 limit=1 id=mirage-era-fakeb src=era-style era=2010-2012 conf=inferred ref=strike-derived name=Era-style: fake B, take A
group 1 name=Show B halls
stop 1000 900 0
stop 1100 1350 -96
stop 500 1550 -96
stop 300 1800 24
stop -1000 1550 88 do=hold until=30 throw=flash
stop -1550 1800 88 do=hold on=contact
post -1550 1800 88
group 2 name=Smoke mid, back to the pit
stop 1000 900 0
stop 275 550 0
stop -300 550 0 do=hold until=28 throw=smoke,smoke
stop 275 550 0
stop 1100 0 0
stop 700 -150 -96
stop 450 -650 -96 do=wait
stop 150 -600 -51 throw=flash
stop -700 -1170 0
post -300 -1000 0
group 2 for=bomb name=Hide in A halls
stop 1150 700 0
stop 1100 0 0
stop 825 -750 96
stop 550 -1175 128 do=hold until=38
stop 0 -1050 128 throw=flash
stop -150 -950 0
stop -700 -1170 0
post -700 -1170 0
post -150 -950 0
plan t id=mirage-era-spread src=era-style era=2010-2012 conf=inferred ref=strike-derived often=rarely name=Era-style: spread
finish name=Era-style: A split 2-3
finish name=Era-style: B through mid, smokes
group 2 for=bomb name=Slow A
stop 1150 700 0
stop 1100 0 0
stop 700 -150 -96
stop 450 -650 -96 do=hold until=35
stop 150 -600 -51 throw=flash
stop -300 -1000 0
stop -700 -1170 0
post -700 -1170 0
group 2 name=B through mid
stop 1000 900 0
stop 275 550 0
stop -300 550 0
stop -900 650 0 do=hold until=35
stop -1250 1250 0
stop -1550 1200 0
stop -2300 1290 0
post -1550 1200 0
group 1 for=lurk name=Mid: HE the window
stop 1000 900 0
stop 275 550 0
stop -300 550 0
stop -600 350 -95 throw=he
stop -600 350 -95 do=hold on=contact
post -900 -150 -25
plan t when=broke buy=save id=mirage-era-eco src=era-style era=2010-2012 conf=inferred ref=strike-derived often=rarely name=Era-style: eco hunt mid
group 3 for=bomb name=Mid push
stop 1000 900 0
stop 275 550 0
stop -300 550 0
stop -600 350 -95 throw=flash
stop -1100 525 0
stop -900 -150 -25
stop -800 -650 0
stop -700 -1170 0
post -700 -1170 0
post -800 -650 0
group 2 job=trade name=Mid trade
stop 1000 900 0
stop 275 550 0
stop -300 550 0
stop -600 350 -95 do=wait
stop -900 -150 -25
stop -800 -650 0
stop -700 -1170 0
post -950 -900 0
plan t id=mirage-era-antieco src=era-style era=2010-2012 conf=inferred ref=strike-derived name=Era-style: anti-eco spread
group 2 for=bomb name=Pit
stop 1150 700 0
stop 1100 0 0
stop 700 -150 -96
stop 450 -650 -96 do=hold until=30
stop 150 -600 -51 do=hold until=55 on=contact
stop -300 -1000 0
stop -700 -1170 0
post -700 -1170 0
group 2 name=Mid
stop 1000 900 0
stop 275 550 0
stop -300 550 0
stop -600 350 -95 do=hold until=55 on=contact
stop -900 -150 -25
stop -800 -650 0
stop -700 -1170 0
post -800 -650 0
group 1 name=Carpets
stop 1150 700 0
stop 1100 0 0
stop 825 -750 96
stop 550 -1175 128 do=hold until=55 on=contact
stop 0 -1050 128
stop -150 -950 0
post -150 -950 0
plan t buy=force id=mirage-era-force src=era-style era=2010-2012 conf=inferred ref=strike-derived name=Era-style: force pit rush A
group 4 for=bomb name=Pit
stop 1150 700 0
stop 1100 0 0
stop 700 -150 -96
stop 450 -650 -96 do=wait throw=flash
stop 150 -600 -51 throw=flash
stop -300 -1000 0
stop -700 -1170 0
post -700 -1170 0
post -300 -1000 0
post -950 -900 0
group 1 name=Carpets
stop 1150 700 0
stop 1100 0 0
stop 825 -750 96
stop 550 -1175 128 do=wait
stop 0 -1050 128
stop -150 -950 0
stop -700 -1170 0
post -150 -950 0
plan ct often=often id=mirage-plan-ct src=era-style era=2010-2012 conf=inferred ref=strike-derived name=Era-style: site-heavy, light mid
group 1 name=Pit: meet them in the smoke
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop 150 -600 -51 do=hold on=contact throw=smoke
post -300 -1000 0
group 2 name=A: facing balcony, ladder
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop -150 -950 0 do=hold on=contact throw=flash
post -950 -900 0
post -150 -950 0
group 1 name=B, aggressive
stop -2146 -950 -96
stop -1750 -150 -83
stop -1950 550 0
stop -2250 775 0
stop -2300 1290 0
stop -2000 1675 0 do=hold on=contact throw=flash
post -2300 1290 0
group 1 for=anchor need=1 name=B back, basement exit
stop -2146 -950 -96
stop -1750 -150 -83
stop -1950 550 0
stop -2250 775 0
stop -2600 1000 0 do=hold on=contact
post -2700 1200 0
plan ct when=pistol id=mirage-era-ctpistol src=era-style era=2010-2012 conf=inferred ref=strike-derived name=Era-style: pistol A crossfire
group 1 name=Balcony
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop -150 -950 0
stop 0 -1050 128 do=hold on=contact
post -150 -950 0
group 1 name=Pit, watching the A entrance
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop 150 -600 -51 do=hold on=contact throw=flash
post -300 -1000 0
group 1 for=rotator need=1 name=Windows
stop -2146 -950 -96
stop -1750 -150 -83
stop -1075 0 0
stop -1100 525 0 do=hold on=contact
post -800 -650 0
group 2 for=anchor name=B
stop -2146 -950 -96
stop -1750 -150 -83
stop -1950 550 0
stop -2250 775 0
stop -2300 1290 0
stop -1550 1200 0 do=hold on=contact throw=flash
post -2300 1290 0
plan ct id=mirage-era-ctmid src=era-style era=2010-2012 conf=inferred ref=strike-derived name=Era-style: aggressive mid
group 2 name=HE into mid, hold it
stop -2146 -950 -96
stop -1750 -150 -83
stop -1075 0 0
stop -1100 525 0 throw=he
stop -600 350 -95 do=hold on=contact throw=he
post -900 -150 -25
group 1 for=rotator need=1 name=Link: mid to A
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop -800 -650 0
stop -900 -150 -25 do=hold on=contact
post -800 -650 0
group 1 name=Balcony
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop -150 -950 0
stop 0 -1050 128 do=hold on=contact
post -150 -950 0
group 1 for=anchor need=1 name=B, basement exit
stop -2146 -950 -96
stop -1750 -150 -83
stop -1950 550 0
stop -2250 775 0
stop -2300 1290 0
stop -1250 1250 0 do=hold on=contact
post -2300 1290 0
plan ct id=mirage-era-ct212 src=era-style era=2010-2012 conf=inferred ref=strike-derived name=Era-style: 2-1-2
group 2 name=A
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop 150 -600 -51 do=hold on=contact throw=flash
post -700 -1170 0
post -300 -1000 0
group 1 for=rotator need=1 name=Mid
stop -2146 -950 -96
stop -1750 -150 -83
stop -1075 0 0
stop -1100 525 0 do=hold on=contact
group 2 for=anchor name=B
stop -2146 -950 -96
stop -1750 -150 -83
stop -1950 550 0
stop -2250 775 0
stop -2300 1290 0
stop -1550 1200 0 do=hold on=contact throw=flash
post -2300 1290 0
post -2000 1675 0
plan ct id=mirage-era-ctantieco src=era-style era=2010-2012 conf=inferred ref=strike-derived name=Era-style: anti-eco passive
group 1 for=rotator name=Parapet walk
stop -2146 -950 -96
stop -1750 -150 -83
stop -1075 0 0
stop -1100 525 0
stop -900 650 0
stop -300 550 0 do=hold on=contact throw=he
post -900 650 0
group 1 for=anchor need=1 name=Basement exit
stop -2146 -950 -96
stop -1750 -150 -83
stop -1950 550 0
stop -2250 775 0
stop -2300 1290 0
stop -1250 1250 0 do=hold on=contact
post -2300 1290 0
group 2 name=Passive A, pit and balcony
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop -300 -1000 0 do=hold on=contact throw=he
post -700 -1170 0
group 1 name=Windows check
stop -2146 -950 -96
stop -1750 -150 -83
stop -1075 0 0
stop -1100 525 0 do=hold until=30
stop -900 -150 -25
stop -800 -650 0 do=hold on=contact
post -800 -650 0
plan ct buy=force id=mirage-era-ctforce src=era-style era=2010-2012 conf=inferred ref=strike-derived name=Era-style: force, A-to-mid link
group 1 for=rotator need=1 name=A-to-mid link
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop -800 -650 0 do=hold on=contact
post -700 -1170 0
group 1 name=Parapet, B approach
stop -2146 -950 -96
stop -1750 -150 -83
stop -1075 0 0
stop -1100 525 0
stop -900 650 0
stop -300 550 0 do=hold on=contact
post -900 650 0
group 2 name=A: pit and ladder
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop 150 -600 -51 do=hold on=contact throw=flash
post -300 -1000 0
group 1 for=anchor name=B
stop -2146 -950 -96
stop -1750 -150 -83
stop -1950 550 0
stop -2250 775 0
stop -2300 1290 0
stop -1550 1200 0 do=hold on=contact
post -2300 1290 0
plan ct when=broke buy=save id=mirage-era-cteco src=era-style era=2010-2012 conf=inferred ref=strike-derived name=Era-style: eco stack A
group 3 gun=save name=A, HEs
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop 150 -600 -51 do=hold on=contact throw=he
post -700 -1170 0
group 1 gun=save name=Mid
stop -2146 -950 -96
stop -1750 -150 -83
stop -1075 0 0
stop -1100 525 0 do=hold on=contact
group 1 gun=save name=B
stop -2146 -950 -96
stop -1750 -150 -83
stop -1950 550 0
stop -2250 775 0
stop -2300 1290 0 do=hold on=contact
post -2300 1290 0
