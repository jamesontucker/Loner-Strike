lsp 1
book t mix
book t pistol name=Pistol banana
book t won name=Anti-eco: start deep
book t lost name=Force banana
book t gun name=Banana execute
book t gun name=Banana fake to apartments site
book t gun name=Banana split through mid
book t gun name=Apartments site execute
book t gun name=Spread
book t gun name=GSC carpets default
book t gun name=GSC carpets and mid
book t gun name=GSC fast banana
book t gun name=GSC fast apartments site 2-2-1
book t gun name=GSC eco stack apartments
book t gun name=Eco rush banana
book t slump name=Spread
book t last name=Banana execute
book ct mix
book ct pistol name=Pistol 2 banana 3 A
book ct pistol name=Pistol aggressive banana
book ct won name=Anti-eco nade stack
book ct gun name=AWP banana 1-1-1-2
book ct gun name=2 banana 1 apartments 2 mid
book ct gun name=2 banana 1 site 2 right mid
book ct gun name=GSC 3-2
book ct slump name=2 banana 1 apartments 2 mid
plan t when=pistol often=often src=CSS era=all conf=well id=inf-t1 name=Pistol banana
group 3 move=walk for=bomb name=Banana
stop -1450 300 -63
stop 150 700 96 do=wait until=12
stop 150 1300 96
stop 350 1700 120 do=wait throw=flash
stop 650 2000 128 throw=smoke,flash
stop 450 2750 160
post 450 2750 160
post 300 3100 160
post 650 2000 128
group 1 name=Stairs
stop -1450 300 -63
stop 275 750 50 do=hold until=30
stop 150 1300 96
stop 650 2000 128
post 650 2000 128
group 1 job=flank name=Alt mid
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=wait throw=smoke,flash
stop 1400 300 160 do=hold
post 1400 300 160
plan t deadline=70 src=CSS era=all conf=well id=inf-t2 name=Banana execute
group 1 for=awp gun=awp name=AWP
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=25
stop 350 1700 120
stop 650 2000 128
post 650 2000 128
group 2 for=bomb name=Banana
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=55 throw=smoke
stop 650 2000 128 throw=smoke,flash
stop 450 2750 160
post 450 2750 160
post 300 3100 160
group 1 name=Mid then banana
stop -1450 300 -63
stop 900 570 96 do=hold until=45
stop 275 750 50
stop 150 1300 96
stop 650 2000 128
post 900 3200 160
group 1 job=bait name=Fake A
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=wait until=50 throw=smoke
stop 1400 300 160 do=hold throw=flash
post 1400 300 160
plan t deadline=72 src=CSS era=all conf=well id=inf-t3 name=Banana fake to apartments site
group 3 for=bomb name=Banana fake
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=40 throw=flash,smoke
stop 150 1300 96
stop 275 750 50
stop 900 570 96
stop 1400 600 160
stop 1400 300 160 throw=flash
stop 2300 300 160
post 2300 300 160
post 1800 300 160
group 1 name=Mid
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160 do=wait until=52
stop 1400 300 160
stop 1800 300 160
post 2050 900 136
group 1 name=Apartments
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=55
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2600 -300 102
plan t deadline=75 src=CSS era=all conf=well id=inf-t4 name=Banana split through mid
group 2 for=bomb name=Banana
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=55
stop 650 2000 128 throw=flash
stop 450 2750 160
post 450 2750 160
post 300 3100 160
group 2 job=flank name=Mid to CT
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 throw=smoke,flash
stop 1450 1000 160
stop 1300 1225 160 throw=flash
stop 1800 1150 160
stop 1750 1750 160
stop 2200 2450 80 do=wait until=58
stop 900 3200 160 throw=flash
stop 450 2750 160
post 900 3200 160
group 1 name=Balcony
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272
stop 2035 -250 272 do=hold until=60
post 2035 -250 272
plan t deadline=72 src=CSS era=all conf=well id=inf-t5 name=Apartments site execute
group 1 for=lurk name=Flank
stop -1450 300 -63
stop 275 750 50 do=hold until=60
stop 150 1300 96
post 275 750 50
group 1 name=Apartments
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=50
stop 2035 -250 272 throw=flash
stop 2600 -300 102
post 2600 -300 102
group 2 for=bomb name=Balcony
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=55 throw=smoke
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
group 1 name=Mid fake
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160 do=wait until=50 throw=smoke,flash
stop 1400 300 160 throw=flash
stop 1800 300 160
stop 2300 300 160
post 1800 300 160
plan t src=CSS era=all conf=well id=inf-t6 name=Spread
finish name=Banana execute
finish name=Apartments site execute
group 2 name=Banana
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=hold until=50
group 2 name=Mid
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=hold until=50
group 1 for=lurk name=Apartments
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272 do=hold until=50
plan t deadline=72 src=GSC era=2007 conf=well id=inf-t7 name=GSC carpets default
group 2 name=Banana to mid
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=40 throw=flash
stop 275 750 50
stop 900 570 96
stop 1400 600 160
stop 1450 1000 160
stop 1800 1150 160
post 2050 900 136
group 1 name=Mid
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=hold until=50
stop 1450 1000 160
stop 1800 1150 160
post 2250 1000 160
group 1 for=bomb name=Carpets
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112 do=wait until=35
stop 1400 -420 272
stop 1800 -400 272
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2300 300 160
group 1 name=Rear
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160 do=hold until=55
stop 1400 300 160
stop 1800 300 160
post 1800 300 160
plan t deadline=72 src=GSC era=2007 conf=well id=inf-t7b name=GSC carpets and mid
group 2 for=bomb name=Carpets
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=52
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2300 300 160
post 2600 -300 102
group 2 name=Mid
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160 do=wait until=52 throw=flash
stop 1400 300 160
stop 1800 300 160 throw=flash
stop 2300 300 160
post 1800 300 160
post 2050 900 136
group 1 name=Rear
stop -1450 300 -63
stop 275 750 50 do=hold until=50
stop 900 570 96
stop 1400 600 160
stop 1400 300 160
post 1400 300 160
plan t src=GSC era=2007 conf=well id=inf-t8 name=GSC fast banana
group 5 for=bomb name=Everyone
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120
stop 650 2000 128 throw=flash,flash
stop 450 2750 160
post 450 2750 160
post 300 3100 160
post 650 2000 128
plan t src=GSC era=2007 conf=well id=inf-t8b name=GSC fast apartments site 2-2-1
group 2 for=bomb name=Apartments
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2300 300 160
group 2 name=Mid
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160 throw=flash
stop 1400 300 160
stop 1800 300 160
stop 2300 300 160
post 1800 300 160
group 1 name=Banana
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=40
post 275 750 50
plan t when=broke buy=save src=GSC era=2007 conf=well id=inf-t9 name=GSC eco stack apartments
group 5 name=Apartments
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=hold until=70
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
plan t when=broke buy=save src=era era=all conf=well id=eco-t-eco name=Eco rush banana
group 5 name=Everyone
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait throw=flash
stop 650 2000 128
stop 450 2750 160
post 450 2750 160
post 300 3100 160
plan t src=era era=all conf=well id=eco-t-antieco name=Anti-eco: start deep
group 2 for=bomb name=Banana
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=40
stop 350 1700 120
stop 650 2000 128
stop 450 2750 160
post 450 2750 160
group 2 name=Mid
stop -1425 0 -32
stop 900 570 96 do=hold until=40
stop 1400 600 160
stop 1450 1000 160
post 1300 1225 160
group 1 name=Apartments
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112 do=hold until=40
stop 1400 -420 272
post 1400 -420 272
plan t buy=force src=era era=all conf=well id=eco-lost-pistol name=Force banana
group 4 for=bomb name=Banana
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait throw=flash
stop 650 2000 128
stop 450 2750 160
post 450 2750 160
post 300 3100 160
group 1 name=Mid
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=hold until=35
post 275 750 50
plan ct when=pistol often=often src=CSS era=all conf=well id=inf-ct-p1 name=Pistol 2 banana 3 A
group 2 name=Banana
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact
post 900 3200 160
group 2 name=Apartments site
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 2300 300 160 do=hold on=contact
post 2250 1000 160
group 1 name=Sands
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160 do=hold on=contact
post 2050 900 136
plan ct when=pistol src=CSS era=all conf=well id=inf-ct-p2 name=Pistol aggressive banana
group 2 name=Banana push
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128
stop 350 1700 120 do=hold until=25 on=contact
stop 150 1300 96 do=hold on=contact
post 900 3200 160
group 2 name=Apartments site
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 2300 300 160 do=hold on=contact
post 2250 1000 160
group 1 name=Left mid
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold on=contact
post 2050 900 136
plan ct src=CSS era=all conf=well id=inf-ct-g1 name=AWP banana 1-1-1-2
group 1 for=awp gun=awp name=AWP banana
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact
post 900 3200 160
group 1 name=Banana fallback
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold until=40 on=contact
stop 450 2750 160
stop 900 3200 160
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160 do=hold on=contact
post 2250 1000 160
group 1 for=anchor name=Apartments
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 2300 300 160
stop 2600 -300 102 do=hold on=contact
post 2300 300 160
group 1 name=Left mid
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold on=contact
post 2050 900 136
group 1 name=Right mid
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160
stop 1400 300 160 do=hold on=contact
post 1800 300 160
plan ct src=CSS era=all conf=well id=inf-ct-g2 name=2 banana 1 apartments 2 mid
group 2 name=Banana
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact throw=flash
post 900 3200 160
group 1 for=anchor name=Apartments
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 2300 300 160
stop 2600 -300 102 do=hold on=contact
post 2300 300 160
group 1 name=Left mid
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold on=contact
post 2050 900 136
group 1 name=Right mid
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160
stop 1400 300 160 do=hold on=contact
post 1800 300 160
plan ct src=CSS era=all conf=well id=inf-ct-g3 name=2 banana 1 site 2 right mid
group 2 name=Banana
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact
post 900 3200 160
group 1 for=anchor name=Apartments from site
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 2300 300 160 do=hold on=contact
post 2250 1000 160
group 2 name=Right mid
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160
stop 1400 300 160 do=hold on=contact
post 1800 300 160
post 2050 900 136
plan ct src=GSC era=2007 conf=well id=inf-ct-gsc name=GSC 3-2
group 2 name=Banana
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact throw=flash
post 900 3200 160
group 1 name=Small sands
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160 do=hold on=contact
post 1800 300 160
group 1 name=Box facing mid
stop 2200 2450 80
stop 2500 1250 160
stop 2050 900 136 do=hold on=contact
post 2050 900 136
group 1 for=anchor name=Support
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 2300 300 160 do=hold on=contact
post 2250 1000 160
plan ct src=era era=all conf=well id=eco-ct-antieco name=Anti-eco nade stack
group 2 name=Banana
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact throw=he
post 900 3200 160
group 1 name=Left mid
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold on=contact throw=he
post 2050 900 136
group 2 name=Apartments site
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 2300 300 160 do=hold on=contact
post 2250 1000 160
