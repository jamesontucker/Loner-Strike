lsp 1
book t mix
book t pistol name=Era-style: pistol long hall to B
book t pistol name=Era-style: pistol crates to A
book t won name=Era-style: anti-eco spread
book t lost name=Era-style: force SMGs crates to A
book t gun name=Era-style: smoke the doors, windows to B
book t gun name=Era-style: crates to A, flash first
book t gun name=Era-style: fake B, take A
book t gun name=Era-style: B split long hall and crates
book t gun name=Era-style: eco flash rush B
book t last name=Era-style: fake B, take A
book ct mix
book ct pistol name=Era-style: pistol 2-1-2
book ct won name=Era-style: anti-eco, guard house back
book ct gun name=Era-style: crate AWP, guard the A vents
book ct gun name=Era-style: pipe AWP, B heavy
book ct gun name=Era-style: eco stack B
book ct gun name=Era-style: pipe AWP, B heavy
book ct gun name=Era-style: crate AWP, guard the A vents
plan t when=pistol id=prod-era-pistolb src=era-style era=all conf=inferred ref=Fandom-prodigy name=Era-style: pistol long hall to B
group 4 for=bomb name=Windows, long hall
stop 2100 700 -391
stop 1400 900 -384
stop 950 750 -256
stop 550 450 -287
stop 275 -250 -258
stop 300 -600 -208
stop 525 -850 -384
stop 850 -1200 -384 do=wait throw=flash
stop 1100 -1500 -384
stop 1400 -1450 -456
stop 1660 -1300 -480
post 1660 -1300 -480
post 1400 -1450 -456
post 2050 -1450 -480
group 1 name=Crates watch
stop 2425 625 -384
stop 3150 450 -432
stop 3200 0 -480
stop 3200 -550 -478
stop 2450 -650 -480 do=hold until=35
post 2450 -650 -480
plan t when=pistol id=prod-era-pistola src=era-style era=all conf=inferred ref=Fandom-prodigy name=Era-style: pistol crates to A
group 4 for=bomb name=Crates, A
stop 2425 625 -384
stop 3150 450 -432
stop 3200 0 -480
stop 3200 -550 -478
stop 2450 -650 -480 do=wait throw=flash
stop 2350 -500 -288
stop 2350 -250 -352 throw=flash
stop 1968 -200 -416
post 1968 -200 -416
post 2350 -250 -352
post 1750 -300 -416
group 1 name=Long hall watch
stop 2100 700 -391
stop 1400 900 -384
stop 950 750 -256
stop 550 450 -287
stop 275 -250 -258
stop 300 -600 -208
stop 525 -850 -384 do=hold until=35
post 525 -850 -384
plan t deadline=85 often=often id=prod-era-defb src=era-style era=all conf=inferred ref=Fandom-prodigy name=Era-style: smoke the doors, windows to B
group 3 gun=smg for=bomb name=Through the windows, long hall
stop 2100 700 -391
stop 1400 900 -384
stop 950 750 -256
stop 550 450 -287
stop 275 -250 -258
stop 300 -600 -208
stop 525 -850 -384
stop 850 -1200 -384 do=wait until=60
stop 1100 -1500 -384 throw=flash
stop 1400 -1450 -456
stop 1660 -1300 -480
post 1660 -1300 -480
post 1400 -1450 -456
group 2 name=Crates: smoke the doors, hit B east
stop 2425 625 -384
stop 3150 450 -432
stop 3200 0 -480
stop 3200 -550 -478
stop 2450 -650 -480 throw=smoke
stop 2050 -650 -480 do=hold until=60
stop 2050 -1000 -480 throw=flash
stop 2050 -1250 -480
stop 1660 -1300 -480
post 2050 -1250 -480
post 2050 -1450 -480
plan t deadline=80 id=prod-era-a src=era-style era=all conf=inferred ref=Fandom-prodigy name=Era-style: crates to A, flash first
group 3 for=bomb name=Crates to A
stop 2425 625 -384
stop 3150 450 -432
stop 3200 0 -480
stop 3200 -550 -478
stop 2450 -650 -480 do=wait until=55 throw=smoke
stop 2350 -500 -288
stop 2350 -250 -352 throw=flash,flash
stop 1968 -200 -416
post 1968 -200 -416
post 1750 -300 -416
post 2350 -250 -352
group 1 name=Comp room side
stop 2425 625 -384
stop 3150 450 -432
stop 3200 0 -480
stop 3200 -550 -478
stop 2450 -650 -480
stop 2050 -650 -480
stop 1650 -650 -288 do=hold until=55
stop 1850 -500 -288
stop 1968 -200 -416
post 1850 -500 -288
group 1 for=lurk name=Long hall lurk
stop 2100 700 -391
stop 1400 900 -384
stop 950 750 -256
stop 550 450 -287
stop 275 -250 -258
stop 300 -600 -208
stop 525 -850 -384 do=hold until=60
stop 850 -1200 -384
post 850 -1200 -384
plan t deadline=85 limit=1 id=prod-era-fakeb src=era-style era=all conf=inferred ref=Fandom-prodigy name=Era-style: fake B, take A
group 2 name=Long hall fake
stop 2100 700 -391
stop 1400 900 -384
stop 950 750 -256
stop 550 450 -287
stop 275 -250 -258
stop 300 -600 -208
stop 525 -850 -384
stop 850 -1200 -384 do=hold until=45 throw=flash,smoke
stop 1100 -1500 -384 do=hold until=52 throw=flash
post 1100 -1500 -384
group 3 for=bomb name=Crates to A
stop 2425 625 -384
stop 3150 450 -432
stop 3200 0 -480
stop 3200 -550 -478
stop 2450 -650 -480 do=hold until=52
stop 2350 -500 -288
stop 2350 -250 -352 throw=flash
stop 1968 -200 -416
post 1968 -200 -416
post 2350 -250 -352
post 1750 -300 -416
plan t deadline=75 id=prod-era-bsplit src=era-style era=all conf=inferred ref=Fandom-prodigy name=Era-style: B split long hall and crates
group 2 gun=smg name=Long hall
stop 2100 700 -391
stop 1400 900 -384
stop 950 750 -256
stop 550 450 -287
stop 275 -250 -258
stop 300 -600 -208
stop 525 -850 -384
stop 850 -1200 -384 do=wait until=55
stop 1100 -1500 -384 throw=flash
stop 1400 -1450 -456
stop 1660 -1300 -480
post 1400 -1450 -456
group 3 for=bomb name=Crates down to B
stop 2425 625 -384
stop 3150 450 -432
stop 3200 0 -480
stop 3200 -550 -478
stop 2450 -650 -480
stop 2050 -650 -480 do=wait until=55 throw=smoke
stop 2050 -1000 -480 throw=flash
stop 2050 -1250 -480
stop 1660 -1300 -480
post 1660 -1300 -480
post 2050 -1250 -480
post 2050 -1450 -480
plan t when=broke buy=save id=prod-era-eco src=era-style era=all conf=inferred ref=Fandom-prodigy name=Era-style: eco flash rush B
group 5 name=Crates down to B
stop 2425 625 -384
stop 3150 450 -432
stop 3200 0 -480
stop 3200 -550 -478
stop 2450 -650 -480 do=wait throw=flash
stop 2050 -650 -480
stop 2050 -1000 -480
stop 2050 -1250 -480
stop 1660 -1300 -480
post 1660 -1300 -480
post 2050 -1250 -480
plan t id=prod-era-antieco src=era-style era=all conf=inferred ref=Fandom-prodigy name=Era-style: anti-eco spread
group 2 name=Long hall
stop 2100 700 -391
stop 1400 900 -384
stop 950 750 -256
stop 550 450 -287
stop 275 -250 -258
stop 300 -600 -208
stop 525 -850 -384 do=hold until=55 on=contact
stop 850 -1200 -384
post 850 -1200 -384
group 3 for=bomb name=Crates
stop 2425 625 -384
stop 3150 450 -432
stop 3200 0 -480
stop 3200 -550 -478
stop 2450 -650 -480 do=hold until=55 on=contact
stop 2350 -500 -288
stop 2350 -250 -352
stop 1968 -200 -416
post 1968 -200 -416
post 2350 -250 -352
plan t buy=force id=prod-era-force src=era-style era=all conf=inferred ref=Fandom-prodigy name=Era-style: force SMGs crates to A
group 5 gun=smg for=bomb name=Crates to A
stop 2425 625 -384
stop 3150 450 -432
stop 3200 0 -480
stop 3200 -550 -478
stop 2450 -650 -480 do=wait throw=flash
stop 2350 -500 -288
stop 2350 -250 -352 throw=flash
stop 1968 -200 -416
post 1968 -200 -416
post 2350 -250 -352
post 1750 -300 -416
post 1850 -500 -288
plan ct often=often id=prod-era-ctdef src=era-style era=all conf=inferred ref=Fandom-prodigy name=Era-style: crate AWP, guard the A vents
group 1 for=awp gun=awp name=AWP: crate tunnel
stop 1562 -1420 -480
stop 2050 -1250 -480
stop 2050 -1000 -480
stop 2050 -1000 -480 do=hold on=contact
post 2050 -650 -480
group 2 name=A: guard the vents
stop 1562 -1420 -480
stop 1650 -1000 -288
stop 1650 -650 -288
stop 1850 -500 -288
stop 1968 -200 -416
stop 2350 -250 -352 do=hold on=contact throw=flash
post 1968 -200 -416
post 1750 -300 -416
group 1 for=anchor need=1 name=B pipe
stop 1562 -1420 -480
stop 1660 -1300 -480
stop 2050 -1450 -480 do=hold on=contact
post 1660 -1300 -480
group 1 name=Long hall, guard house side
stop 1562 -1420 -480
stop 1400 -1450 -456
stop 1100 -1500 -384
stop 850 -1200 -384 do=hold on=contact
post 1400 -1450 -456
plan ct id=prod-era-ctb src=era-style era=all conf=inferred ref=Fandom-prodigy often=often name=Era-style: pipe AWP, B heavy
group 1 for=awp gun=awp need=1 name=AWP: pipe by B
stop 1562 -1420 -480
stop 1660 -1300 -480
stop 2050 -1450 -480 do=hold on=contact
post 1660 -1300 -480
group 2 gun=smg name=Long hall
stop 1562 -1420 -480
stop 1400 -1450 -456
stop 1100 -1500 -384
stop 850 -1200 -384 do=hold on=contact throw=flash
post 1400 -1450 -456
group 2 name=A
stop 1562 -1420 -480
stop 1650 -1000 -288
stop 1650 -650 -288
stop 1850 -500 -288
stop 1968 -200 -416
stop 2350 -250 -352 do=hold on=contact throw=flash
post 1968 -200 -416
plan ct when=pistol id=prod-era-ctpistol src=era-style era=all conf=inferred ref=Fandom-prodigy name=Era-style: pistol 2-1-2
group 2 name=A
stop 1562 -1420 -480
stop 1650 -1000 -288
stop 1650 -650 -288
stop 1850 -500 -288
stop 1968 -200 -416
stop 2350 -250 -352 do=hold on=contact throw=flash
post 1968 -200 -416
group 1 for=rotator need=1 name=Computer room
stop 1562 -1420 -480
stop 1650 -1000 -288
stop 1650 -650 -288 do=hold on=contact
group 2 for=anchor name=B
stop 1562 -1420 -480
stop 1660 -1300 -480
stop 2050 -1250 -480 do=hold on=contact throw=flash
post 1660 -1300 -480
post 1400 -1450 -456
plan ct id=prod-era-ctantieco src=era-style era=all conf=inferred ref=Fandom-prodigy name=Era-style: anti-eco, guard house back
group 2 name=A, HEs
stop 1562 -1420 -480
stop 1650 -1000 -288
stop 1650 -650 -288
stop 1850 -500 -288
stop 1968 -200 -416
stop 2350 -250 -352 do=hold on=contact throw=he
post 1968 -200 -416
group 1 name=Guard house
stop 1562 -1420 -480
stop 1400 -1450 -456
stop 1100 -1500 -384
stop 850 -1200 -384
stop 525 -850 -384
stop 650 -750 -208
stop 300 -600 -208 do=hold on=contact
post 300 -600 -208
group 2 for=anchor name=B, HEs
stop 1562 -1420 -480
stop 1660 -1300 -480
stop 2050 -1250 -480 do=hold on=contact throw=he
post 1660 -1300 -480
plan ct when=broke buy=save id=prod-era-cteco src=era-style era=all conf=inferred ref=Fandom-prodigy often=rarely name=Era-style: eco stack B
group 3 gun=save name=B, HEs
stop 1562 -1420 -480
stop 1660 -1300 -480
stop 2050 -1250 -480 do=hold on=contact throw=he
post 1660 -1300 -480
group 1 gun=save name=Long hall
stop 1562 -1420 -480
stop 1400 -1450 -456
stop 1100 -1500 -384 do=hold on=contact
group 1 gun=save name=A
stop 1562 -1420 -480
stop 1650 -1000 -288
stop 1650 -650 -288
stop 1850 -500 -288
stop 1968 -200 -416 do=hold on=contact
post 1968 -200 -416
