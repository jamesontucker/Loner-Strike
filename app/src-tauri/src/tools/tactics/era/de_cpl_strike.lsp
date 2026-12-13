lsp 1
book t mix
book t pistol name=Fnatic pistol: mid to 10, B on call
book t won name=Era-style: anti-eco spread
book t lost name=Era-style: force pit rush A
book t gun name=Fnatic default 4-1
book t gun name=Fnatic A split 2-3
book t gun name=CSS default
book t gun name=CSS secondary A
book t gun name=CSS spread
book t gun name=CSS primary B
book t gun name=CSS fake B, take A
book t gun name=Fnatic eco: hunt the mid CT
book t last name=Fnatic A split 2-3
book t gun name=CSS secondary A
book ct mix
book ct pistol name=Fnatic pistol A crossfire
book ct won name=Fnatic anti-eco
book ct lost name=Fnatic force-buy
book ct gun name=Fnatic default: site-heavy
book ct gun name=Fnatic aggressive mid
book ct gun name=CSS 3-1-1
book ct gun name=CSS 2-1-2
book ct gun name=CSS detailed: preflash the ramp
book ct gun name=Era-style: eco stack A
plan t when=pistol id=strike-t1 src=Fnatic era=2006 conf=well ref=PB-fnatic-strike name=Fnatic pistol: mid to 10, B on call
group 1 job=bait name=cArn: fake A, back over the parapet
stop 1150 700 0
stop 1100 0 0
stop 700 -150 -96
stop 450 -650 -96 do=hold until=25 throw=flash
stop 700 -150 -96
stop 275 550 0
stop -300 550 0 do=hold on=contact
post -300 550 0
group 4 for=bomb name=Rush mid toward 10, then B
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
plan t when=broke buy=save id=strike-t2 src=Fnatic era=2006 conf=well ref=PB-fnatic-strike often=rarely name=Fnatic eco: hunt the mid CT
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
plan t deadline=62 often=rarely id=strike-t3 src=Fnatic era=2006 conf=well ref=PB-fnatic-strike name=Fnatic default 4-1
group 2 for=bomb name=dsn, Tentpole: take the pit, wallbang A
stop 1150 700 0
stop 1100 0 0
stop 700 -150 -96
stop 450 -650 -96 do=wait until=38
stop 150 -600 -51 throw=flash
stop -300 -1000 0
stop -700 -1170 0
post -700 -1170 0
post -300 -1000 0
group 2 move=walk name=Archi, f0rest: carpets, silent
stop 1150 700 0
stop 1100 0 0
stop 825 -750 96
stop 550 -1175 128 do=wait until=38
stop 0 -1075 128 throw=flash
stop -150 -950 0
stop -700 -1170 0
post -150 -950 0
post -950 -900 0
group 1 for=lurk name=cArn: corridors, A through 10
stop 1000 900 0
stop 275 550 0
stop -300 550 0
stop -600 350 -95
stop -600 350 -95 do=hold until=42
stop -900 -150 -25
stop -800 -650 0
stop -700 -1170 0
post -800 -650 0
plan t deadline=55 limit=2 id=strike-t4 src=Fnatic era=2006 conf=well ref=PB-fnatic-strike often=rarely name=Fnatic A split 2-3
group 2 move=walk name=Carpets, quiet
stop 1150 700 0
stop 1100 0 0
stop 825 -750 96
stop 550 -1175 128 do=wait until=32
stop 0 -1075 128 throw=flash
stop -150 -950 0
stop -700 -1170 0
post -150 -950 0
group 3 for=bomb name=Fast pit, spam and flash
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
plan t deadline=60 often=rarely id=strike-t5 src=CSS era=all conf=well ref=CSS-strike name=CSS default
group 2 name=P1, P2: upper A halls
stop 1150 700 0
stop 1100 0 0
stop 825 -750 96
stop 550 -1175 128 do=wait until=40
stop 0 -1075 128 throw=flash
stop -150 -950 0
stop -700 -1170 0
post -150 -950 0
group 2 for=bomb name=P3, P5: A ramp, smoke over
stop 1150 700 0
stop 1100 0 0
stop 700 -150 -96
stop 450 -650 -96 do=wait until=40 throw=smoke
stop 150 -600 -51 throw=flash
stop -300 -1000 0
stop -700 -1170 0
post -700 -1170 0
post -300 -1000 0
group 1 for=lurk name=P4: B halls, then mid
stop 1000 900 0
stop 1100 1350 -96
stop 500 1550 -96
stop 300 1800 24
stop -1000 1550 88 do=hold until=30
stop -950 1450 -104
stop -900 650 0
stop -300 550 0
stop -600 350 -95
stop -900 -150 -25 do=hold on=contact
post -800 -650 0
plan t deadline=75 id=strike-t6 src=CSS era=all conf=well ref=CSS-strike often=often name=CSS secondary A
group 3 for=bomb name=A halls
stop 1150 700 0
stop 1100 0 0
stop 825 -750 96
stop 550 -1175 128 do=wait until=55 throw=smoke,flash
stop 0 -1075 128 throw=flash
stop -150 -950 0
stop -700 -1170 0
post -700 -1170 0
post -150 -950 0
post -950 -900 0
group 2 name=Up the ramp
stop 1150 700 0
stop 1100 0 0
stop 700 -150 -96
stop 450 -650 -96 do=wait until=55 throw=smoke
stop 150 -600 -51 throw=flash
stop -300 -1000 0
stop -700 -1170 0
post -300 -1000 0
plan t id=strike-t7 src=CSS era=all conf=well ref=CSS-strike name=CSS spread
finish name=CSS secondary A
finish name=CSS primary B
group 2 for=bomb name=Slow A
stop 1150 700 0
stop 1100 0 0
stop 700 -150 -96
stop 450 -650 -96 do=hold until=55
stop 150 -600 -51 throw=flash
stop -300 -1000 0
stop -700 -1170 0
post -700 -1170 0
group 2 name=B through mid
stop 1000 900 0
stop 275 550 0
stop -300 550 0
stop -900 650 0 do=hold until=55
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
plan t deadline=80 id=strike-t8 src=CSS era=all conf=well ref=CSS-strike often=rarely name=CSS primary B
group 4 for=bomb name=Mid to B, smoke connector and short B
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
stop -1800 2150 -104
stop -2000 1675 2 do=hold until=55
stop -2300 1290 0
post -2000 1675 2
plan t deadline=90 limit=1 id=strike-t9 src=CSS era=all conf=well ref=CSS-strike often=often name=CSS fake B, take A
group 1 name=P3: show B halls
stop 1000 900 0
stop 1100 1350 -96
stop 500 1550 -96
stop 300 1800 24
stop -1000 1550 88 do=hold until=45 throw=flash
stop -1550 1800 88 do=hold on=contact
post -1550 1800 88
group 2 name=P4, P5: smoke mid, back to the ramp
stop 1000 900 0
stop 275 550 0
stop -300 550 0 do=hold until=40 throw=smoke,smoke
stop 275 550 0
stop 1100 0 0
stop 700 -150 -96
stop 450 -650 -96 do=wait
stop 150 -600 -51 throw=flash
stop -700 -1170 0
post -300 -1000 0
group 2 for=bomb name=P1, P2: hide in A halls
stop 1150 700 0
stop 1100 0 0
stop 825 -750 96
stop 550 -1175 128 do=hold until=55
stop 0 -1075 128 throw=flash
stop -150 -950 0
stop -700 -1170 0
post -700 -1170 0
post -150 -950 0
plan t buy=force src=era-style era=all conf=inferred id=strike-era-force name=Era-style: force pit rush A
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
stop 0 -1075 128
stop -150 -950 0
stop -700 -1170 0
post -150 -950 0
plan t src=era-style era=all conf=inferred id=strike-era-antieco name=Era-style: anti-eco spread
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
stop 0 -1075 128
stop -150 -950 0
post -150 -950 0
plan ct when=pistol id=strike-ct-fpistol src=Fnatic era=2006 conf=well ref=PB-fnatic-strike name=Fnatic pistol A crossfire
group 1 name=f0rest: balcony
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop -150 -950 0
stop 0 -1075 128 do=hold on=contact
post -150 -950 0
group 1 name=Partner: pit, watching the A entrance
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop 150 -600 -51 do=hold on=contact throw=flash
post -300 -1000 0
group 1 for=rotator need=1 name=Tentpole: windows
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
plan ct id=strike-ct-fantieco src=Fnatic era=2006 conf=well ref=PB-fnatic-strike name=Fnatic anti-eco
group 1 for=rotator name=cArn: walks the parapet
stop -2146 -950 -96
stop -1750 -150 -83
stop -1075 0 0
stop -1100 525 0
stop -900 650 0
stop -300 550 0 do=hold on=contact throw=he
post -900 650 0
group 1 for=anchor need=1 name=Tentpole: basement exit
stop -2146 -950 -96
stop -1750 -150 -83
stop -1950 550 0
stop -2250 775 0
stop -2300 1290 0
stop -1250 1250 0 do=hold on=contact
post -2300 1290 0
group 2 name=f0rest, dsn: passive A, pit and balcony
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop -300 -1000 0 do=hold on=contact throw=he
post -700 -1170 0
group 1 name=Archi: checks the windows
stop -2146 -950 -96
stop -1750 -150 -83
stop -1075 0 0
stop -1100 525 0 do=hold until=30
stop -900 -150 -25
stop -800 -650 0 do=hold on=contact
post -800 -650 0
plan ct often=often id=strike-ct-fdefault src=Fnatic era=2006 conf=well ref=PB-fnatic-strike name=Fnatic default: site-heavy
group 1 name=dsn: meets them in the smoke at the pit
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop 150 -600 -51 do=hold on=contact throw=smoke
post -300 -1000 0
group 2 name=Archi in 3, f0rest at the ladder
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop -150 -950 0 do=hold on=contact throw=flash
post -950 -900 0
post -150 -950 0
group 1 name=cArn: aggressive B
stop -2146 -950 -96
stop -1750 -150 -83
stop -1950 550 0
stop -2250 775 0
stop -2300 1290 0
stop -2000 1675 2 do=hold on=contact throw=flash
post -2300 1290 0
group 1 for=anchor need=1 name=Tentpole: 8, basement exit
stop -2146 -950 -96
stop -1750 -150 -83
stop -1950 550 0
stop -2250 775 0
stop -2600 1000 0 do=hold on=contact
post -2700 1200 0
plan ct buy=force id=strike-ct-fforce src=Fnatic era=2006 conf=well ref=PB-fnatic-strike name=Fnatic force-buy
group 1 for=rotator need=1 name=Archi: A-to-mid link
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop -800 -650 0 do=hold on=contact
post -700 -1170 0
group 1 name=cArn: parapet, B approach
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
plan ct id=strike-ct-fmid src=Fnatic era=2006 conf=well ref=PB-fnatic-strike name=Fnatic aggressive mid
group 2 name=cArn, Archi: HE into mid, hold it
stop -2146 -950 -96
stop -1750 -150 -83
stop -1075 0 0
stop -1100 525 0 throw=he
stop -600 350 -95 do=hold on=contact throw=he
post -900 -150 -25
group 1 for=rotator need=1 name=dsn: 2, the link
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop -800 -650 0
stop -900 -150 -25 do=hold on=contact
post -800 -650 0
group 1 name=f0rest: balcony
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop -150 -950 0
stop 0 -1075 128 do=hold on=contact
post -150 -950 0
group 1 for=anchor need=1 name=Tentpole: basement
stop -2146 -950 -96
stop -1750 -150 -83
stop -1950 550 0
stop -2250 775 0
stop -2300 1290 0
stop -1250 1250 0 do=hold on=contact
post -2300 1290 0
plan ct id=strike-ct-css src=CSS era=all conf=well ref=CSS-strike name=CSS 3-1-1
group 3 name=A: pit, ladder, 10
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop 150 -600 -51 do=hold on=contact throw=flash
post -700 -1170 0
post -300 -1000 0
post -800 -650 0
group 1 for=rotator need=1 name=Mid
stop -2146 -950 -96
stop -1750 -150 -83
stop -1075 0 0
stop -1100 525 0 do=hold on=contact
group 1 for=anchor need=1 name=B
stop -2146 -950 -96
stop -1750 -150 -83
stop -1950 550 0
stop -2250 775 0
stop -2300 1290 0
stop -1550 1200 0 do=hold on=contact
post -2300 1290 0
plan ct id=strike-ct-css212 src=CSS era=all conf=well ref=CSS-strike name=CSS 2-1-2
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
post -2000 1675 2
plan ct id=strike-ct-cssdet ref=CSS-strike-detailed src=CSS era=all conf=well name=CSS detailed: preflash the ramp
group 2 name=A ramp (preflash) and apartments
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop -150 -450 0
stop 150 -600 -51 do=hold on=contact throw=flash
post -700 -1170 0
post -150 -450 0
group 1 for=rotator need=1 name=Connector: mid and A
stop -2146 -950 -96
stop -1300 -1200 0
stop -700 -1170 0
stop -800 -650 0 do=hold on=contact
post -800 -650 0
group 1 name=Mid
stop -2146 -950 -96
stop -1750 -150 -83
stop -1075 0 0
stop -1100 525 0 do=hold on=contact
post -900 -150 -25
group 1 for=anchor need=1 name=B
stop -2146 -950 -96
stop -1750 -150 -83
stop -1950 550 0
stop -2250 775 0
stop -2300 1290 0 do=hold on=contact
post -2300 1290 0
plan ct when=broke buy=save src=era-style era=all conf=inferred id=strike-era-cteco name=Era-style: eco stack A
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
