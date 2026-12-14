lsp 1
book t mix
book t pistol name=Pistol water hit
book t won name=Anti-eco: start deep
book t lost name=Force water
book t gun name=Water hit, door lurker
book t gun name=Bridge push
book t gun name=Eco rush water
book t gun name=Eco rush bridge
book t last name=Water hit, door lurker
book t gun name=Era-style: doors and water split
book t gun name=Era-style: default, then collapse
book t gun name=Era-style: fast bridge hit
book t gun name=Water hit, door lurker
book ct mix
book ct pistol name=Standard 2-2-1
book ct won name=Anti-eco nade stack
book ct gun name=Standard 2-2-1
book ct gun name=Bridge in the water
book ct gun name=Bridge hold, doors push
book ct gun name=Bridge courtyard
book ct gun name=1 doors 2 water
book ct gun name=2 doors 1 water
plan t deadline=72 src=Aztec-RU era=all conf=well id=aztec-t1 often=often name=Water hit, door lurker
if died=2 at=-540,-1510,-224 name=Water switch to bridge site
group 3 for=bomb name=Water
stop 2400 -100 -289
stop 157 525 -530
stop -700 -300 -542
stop -450 -900 -528 do=wait
stop -263 -915 -352
stop -540 -1510 -224
post -540 -1510 -224
post -263 -915 -352
group 1 for=lurk name=Door lurker
stop 2300 200 -288
stop 993 171 -224
stop 97 -117 -224 do=hold until=38
stop 0 -700 -224
stop -540 -1510 -224
post 0 -700 -224
group 1 name=Bridge HEs
stop 2300 200 -288
stop 250 -350 -96
stop -300 -450 -224 throw=he,he
stop 97 -117 -224 do=hold
post 0 -700 -224
plan t often=never src=Aztec-RU era=all conf=well id=aztec-t2 name=Water switch to bridge site
group 2 for=bomb name=Bomb by the ladder
stop -450 -900 -528
stop -1125 -596 -408
stop -1250 -350 -224
stop -1843 -216 -224
stop -1600 600 -192
stop -2050 1050 -224
post -2050 1050 -224
post -1600 600 -192
group 3 name=Keep the water site busy
stop -450 -900 -528
stop -263 -915 -352 do=hold until=55
stop -540 -1510 -224
post -263 -915 -352
plan t deadline=72 src=Aztec-RU era=all conf=well id=aztec-t3 name=Bridge push
group 1 name=Under the bridge
stop 2400 -100 -289
stop 157 525 -530
stop -700 -300 -542 do=hold throw=he,flash
post -700 -300 -542
group 1 name=Doors watch
stop 2300 200 -288
stop 993 171 -224
stop 97 -117 -224 do=hold until=55
post 97 -117 -224
group 3 for=bomb name=Bridge
stop 2300 200 -288
stop 250 -350 -96
stop 97 -117 -224 do=wait until=45
stop -300 -450 -224 throw=smoke,flash
stop -1050 -400 -224
stop -1250 -350 -224
stop -1843 -216 -224
stop -1600 600 -192
stop -2050 1050 -224
post -2050 1050 -224
post -1600 600 -192
plan t when=broke buy=save src=inferred era=all conf=low id=aztec-t4 often=rarely name=Eco rush water
group 5 name=Water
stop 2400 -100 -289
stop 157 525 -530
stop -700 -300 -542
stop -450 -900 -528
stop -263 -915 -352 throw=flash
stop -540 -1510 -224
post -540 -1510 -224
post -263 -915 -352
plan t when=broke buy=save src=inferred era=all conf=low id=aztec-t4b often=rarely name=Eco rush bridge
group 5 name=Bridge
stop 2400 -100 -289
stop 250 -350 -96
stop -300 -450 -224 throw=flash
stop -1050 -400 -224
stop -1250 -350 -224
stop -1843 -216 -224
stop -1600 600 -192
stop -2050 1050 -224
post -2050 1050 -224
post -1600 600 -192
plan t when=pistol src=era era=all conf=low id=eco-t-pistol name=Pistol water hit
group 4 for=bomb name=Water
stop 2400 -100 -289
stop 157 525 -530
stop -700 -300 -542
stop -450 -900 -528 do=wait throw=flash
stop -263 -915 -352
stop -540 -1510 -224
post -540 -1510 -224
post -263 -915 -352
group 1 name=Doors
stop 2300 200 -288
stop 993 171 -224
stop 97 -117 -224 do=hold until=40
stop 0 -700 -224
post 0 -700 -224
plan t src=era era=all conf=well id=eco-t-antieco name=Anti-eco: start deep
group 3 for=bomb name=Back
stop 2400 -100 -289
stop 993 171 -224 do=hold until=40
stop 157 525 -530
stop -700 -300 -542
stop -450 -900 -528
stop -263 -915 -352
stop -540 -1510 -224
post -540 -1510 -224
group 2 name=Fork
stop 2300 200 -288
stop 250 -350 -96 do=hold until=40
stop 97 -117 -224
post 97 -117 -224
plan t buy=force src=era era=all conf=well id=eco-lost-pistol name=Force water
group 4 for=bomb name=Water
stop 2400 -100 -289
stop 157 525 -530
stop -700 -300 -542
stop -450 -900 -528 do=wait throw=flash
stop -263 -915 -352
stop -540 -1510 -224
post -540 -1510 -224
post -263 -915 -352
group 1 name=Doors
stop 2300 200 -288
stop 993 171 -224
stop 97 -117 -224 do=hold until=35
post 97 -117 -224
plan t deadline=60 id=aztec-era-split src=era-style era=all conf=inferred often=normal name=Era-style: doors and water split
group 3 for=bomb name=Double doors
stop 2300 200 -288
stop 993 171 -224
stop 97 -117 -224
stop 0 -700 -224 do=wait until=30 throw=smoke,flash
stop -540 -1510 -224
post -540 -1510 -224
post 0 -700 -224
group 2 name=Water to the ramp
stop 2400 -100 -289
stop 157 525 -530
stop -700 -300 -542
stop -450 -900 -528 do=wait until=30
stop -263 -915 -352 throw=flash
stop -540 -1510 -224
post -263 -915 -352
post -800 -1400 -224
plan t id=aztec-era-default src=era-style era=all conf=inferred name=Era-style: default, then collapse
finish name=Era-style: collapse to the water site
finish name=Era-style: collapse to the bridge site
group 2 name=Doors
stop 2300 200 -288
stop 993 171 -224
stop 97 -117 -224 do=hold until=30
post 0 -700 -224
group 2 name=Under the bridge
stop 2400 -100 -289
stop 157 525 -530
stop -700 -300 -542 do=hold until=30
post -263 -915 -352
group 1 name=Fork watch
stop 2300 200 -288
stop 993 171 -224
stop 250 -350 -96 do=hold until=30
post 0 -700 -224
plan t often=never id=aztec-era-default-a src=era-style era=all conf=inferred name=Era-style: collapse to the water site
group 2 for=bomb name=Doors
stop 97 -117 -224
stop 0 -700 -224 do=wait throw=flash
stop -540 -1510 -224
post -540 -1510 -224
post 0 -700 -224
group 2 name=Water
stop -700 -300 -542
stop -450 -900 -528 do=wait
stop -263 -915 -352 throw=flash
stop -540 -1510 -224
post -263 -915 -352
group 1 name=Fork
stop 250 -350 -96
stop 0 -700 -224 do=wait
stop -540 -1510 -224
post -800 -1400 -224
plan t often=never id=aztec-era-default-b src=era-style era=all conf=inferred name=Era-style: collapse to the bridge site
group 2 for=bomb name=Doors over the bridge
stop 97 -117 -224
stop -300 -450 -224 do=wait throw=smoke,flash
stop -1050 -400 -224
stop -1250 -350 -224
stop -1843 -216 -224
stop -1600 600 -192
stop -2050 1050 -224
post -2050 1050 -224
post -1600 600 -192
group 2 name=Water up the ladder
stop -700 -300 -542
stop -1125 -596 -408 do=wait
stop -1250 -350 -224
stop -1843 -216 -224
stop -1600 600 -192
stop -2050 1050 -224
post -2050 1050 -224
group 1 name=Fork, doors watch
stop 250 -350 -96
stop 97 -117 -224 do=hold until=60
stop -300 -450 -224
stop -1050 -400 -224
post -1050 -400 -224
plan t deadline=55 id=aztec-era-fastbridge src=era-style era=all conf=inferred often=rarely name=Era-style: fast bridge hit
group 4 for=bomb name=Over the bridge
stop 2300 200 -288
stop 993 171 -224
stop 97 -117 -224
stop -300 -450 -224 do=wait throw=smoke,flash
stop -1050 -400 -224 throw=flash
stop -1250 -350 -224
stop -1843 -216 -224
stop -1600 600 -192
stop -2050 1050 -224
post -2050 1050 -224
post -1600 600 -192
group 1 name=Under the bridge, HE up
stop 2400 -100 -289
stop 157 525 -530
stop -700 -300 -542 do=wait throw=he
stop -1125 -596 -408
stop -1250 -350 -224
post -1843 -216 -224
plan ct often=never src=hacks-cs era=all conf=low id=aztec-ct-fallback name=Bridge fallback
group 2 name=Bridge players
stop -1843 -216 -224
stop -1125 -596 -408 do=hold on=contact
post -1843 -216 -224
group 3 name=The rest
stop -2900 200 -336
stop -1843 -216 -224 do=hold on=contact
post -1843 -216 -224
plan ct src=Aztec-RU era=all conf=well id=aztec-ct-221 name=Standard 2-2-1
if died=2 at=-1250,-350,-224 name=Bridge fallback
group 1 name=Water watch
stop -2900 200 -336
stop -1671 -1221 -224
stop -540 -1510 -224
stop -263 -915 -352 do=hold on=contact
post -540 -1510 -224
group 1 for=anchor name=Doors
stop -2900 200 -336
stop -1671 -1221 -224
stop -540 -1510 -224
stop 0 -700 -224 do=hold on=contact
post -540 -1510 -224
group 2 name=Bridge room
stop -2900 200 -336
stop -1843 -216 -224
stop -1250 -350 -224 do=hold on=contact
post -1843 -216 -224
group 1 for=awp gun=awp name=Columns AWP
stop -2900 200 -336
stop -1671 -1221 -224
stop -800 -1400 -224 do=hold on=contact
post -800 -1400 -224
plan ct src=Aztec-RU era=all conf=well id=aztec-ct-ba name=Bridge in the water
group 1 name=Under the bridge
stop -2900 200 -336
stop -1843 -216 -224
stop -1250 -350 -224
stop -1125 -596 -408
stop -700 -300 -542 do=hold on=contact
post -1125 -596 -408
group 1 name=Bridge corner
stop -2900 200 -336
stop -1843 -216 -224
stop -1250 -350 -224 do=hold on=contact
post -1843 -216 -224
group 2 for=anchor name=Doors and water
stop -2900 200 -336
stop -1671 -1221 -224
stop -540 -1510 -224
stop 0 -700 -224 do=hold on=contact
post -540 -1510 -224
post -263 -915 -352
group 1 for=awp gun=awp name=Columns AWP
stop -2900 200 -336
stop -1671 -1221 -224
stop -800 -1400 -224 do=hold on=contact
post -800 -1400 -224
plan ct src=Aztec-RU era=all conf=well id=aztec-ct-bb name=Bridge hold, doors push
group 2 name=Bridge
stop -2900 200 -336
stop -1843 -216 -224
stop -1250 -350 -224
stop -1050 -400 -224 do=hold on=contact
post -1843 -216 -224
group 2 name=Doors push
stop -2900 200 -336
stop -1671 -1221 -224
stop -540 -1510 -224
stop 0 -700 -224 do=hold until=25
stop 97 -117 -224
stop 250 -350 -96 do=hold on=contact
post 0 -700 -224
group 1 for=anchor name=Water site
stop -2900 200 -336
stop -1671 -1221 -224
stop -540 -1510 -224 do=hold on=contact
post -540 -1510 -224
plan ct src=Aztec-RU era=all conf=well id=aztec-ct-bc name=Bridge courtyard
group 2 name=Courtyard
stop -2900 200 -336
stop -1843 -216 -224 do=hold on=contact
post -1843 -216 -224
group 2 for=anchor name=Doors and water
stop -2900 200 -336
stop -1671 -1221 -224
stop -540 -1510 -224
stop 0 -700 -224 do=hold on=contact
post -540 -1510 -224
post -263 -915 -352
group 1 for=awp gun=awp name=Columns AWP
stop -2900 200 -336
stop -1671 -1221 -224
stop -800 -1400 -224 do=hold on=contact
post -800 -1400 -224
plan ct src=common era=all conf=well id=aztec-ct-counts name=1 doors 2 water
if died=2 at=-1250,-350,-224 name=Bridge fallback
group 1 name=Doors
stop -2900 200 -336
stop -1671 -1221 -224
stop -540 -1510 -224
stop 0 -700 -224 do=hold on=contact
post -540 -1510 -224
group 2 for=anchor name=Water
stop -2900 200 -336
stop -1671 -1221 -224
stop -540 -1510 -224
stop -263 -915 -352 do=hold on=contact
post -540 -1510 -224
post -800 -1400 -224
group 2 name=Bridge room
stop -2900 200 -336
stop -1843 -216 -224
stop -1250 -350 -224 do=hold on=contact
post -1843 -216 -224
plan ct src=common era=all conf=well id=aztec-ct-counts2 name=2 doors 1 water
if died=2 at=-1250,-350,-224 name=Bridge fallback
group 2 for=anchor name=Doors
stop -2900 200 -336
stop -1671 -1221 -224
stop -540 -1510 -224
stop 0 -700 -224 do=hold on=contact
post -540 -1510 -224
group 1 name=Water
stop -2900 200 -336
stop -1671 -1221 -224
stop -540 -1510 -224
stop -263 -915 -352 do=hold on=contact
post -800 -1400 -224
group 2 name=Bridge room
stop -2900 200 -336
stop -1843 -216 -224
stop -1250 -350 -224 do=hold on=contact
post -1843 -216 -224
plan ct src=era era=all conf=well id=eco-ct-antieco name=Anti-eco nade stack
group 2 name=Doors HEs
stop -2900 200 -336
stop -1671 -1221 -224
stop -540 -1510 -224
stop 0 -700 -224 do=hold on=contact throw=he
post -540 -1510 -224
group 1 name=Water
stop -2900 200 -336
stop -1671 -1221 -224
stop -540 -1510 -224
stop -263 -915 -352 do=hold on=contact throw=he
post -800 -1400 -224
group 2 name=Bridge HEs
stop -2900 200 -336
stop -1843 -216 -224
stop -1250 -350 -224
stop -1050 -400 -224 do=hold on=contact throw=he
post -1843 -216 -224
