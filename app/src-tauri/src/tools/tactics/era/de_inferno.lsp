lsp 1
book t mix
book t pistol name=Pistol banana
book t pistol name=VP pistol mid and carpets
book t won name=Anti-eco: start deep
book t won name=VP anti-eco probe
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
book t gun name=VP eco up long
book t gun name=VP default 3-2
book t gun name=VP fast switch to banana site
book t gun name=x3o apartments site rush
book t gun name=compLexity banana triple smoke
book t last name=Banana execute
book t pistol name=Bootman pistol sandwich
book t pistol name=3D pistol mid fake to B
book t gun name=compLexity 2-1-2 window to A
book t gun name=H2k B rush
book t gun name=H2k default 1-4
book t gun name=EG 2-1-2 start
book t pistol name=mousesports pistol 4 halls
book t gun name=SK A 1-3-1
book t gun name=compLexity slow B
book t gun name=H2k eco rush A left
book t gun name=GX 1-2-2 to the apartments site
book t gun name=Team9 mid then halls
book t gun name=Demo: banana take, B
book t gun name=Demo: banana take, B
book t gun name=Demo: banana take, B
book t gun name=Demo: apartments and mid, A
book t gun name=Demo: apartments and mid, A
book t gun name=Demo: apartments and mid, A
book t gun name=Demo: apartments show, banana
book t gun name=Demo: apartments show, banana
book t gun name=Demo: default, collapse banana
book t gun name=Demo: default, collapse A
book t gun name=Demo: default, collapse A
book t gun name=Rival slow banana
book t gun name=SK.swe B: two smoke waves
book t gun name=3D default to B
book t gun name=SK B four up banana
book t gun name=WEW patient banana
book t gun name=compLexity wait for counters B
book t gun name=compLexity wrap around B
book t gun name=compLexity mid fake to B
book ct mix
book ct pistol name=Pistol 2 banana 3 A
book ct pistol name=Pistol aggressive banana
book ct pistol name=VP pistol aggressive
book ct won name=Anti-eco nade stack
book ct won name=VP anti-eco passive
book ct gun name=AWP banana 1-1-1-2
book ct gun name=2 banana 1 apartments 2 mid
book ct gun name=2 banana 1 site 2 right mid
book ct gun name=GSC 3-2
book ct gun name=VP default fast frags
book ct gun name=VP default variation
book ct gun name=VP passive
book ct gun name=VP eco
book ct gun name=H2k 3-2 default
book ct gun name=mousesports smoke mid
book ct gun name=fnatic A default
book ct gun name=Eco middle dip squeeze
book ct pistol name=H2k 2-3 pistol
book ct gun name=SK.swe 3 B 2 A passive
book ct gun name=Forze double smoke mid
book ct gun name=Eco 4-1 hall push
book ct gun name=TEC AWP left mid, 2 right mid
book ct gun name=Demo 3-0-2
book ct gun name=Demo 3-0-2
book ct gun name=Demo 3-1-1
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
plan t deadline=65 src=CSS era=all conf=well id=inf-t2 name=Banana execute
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
stop 350 1700 120 do=wait until=42 throw=smoke
stop 650 2000 128 throw=smoke,flash
stop 450 2750 160
post 450 2750 160
post 300 3100 160
group 1 name=Mid then banana
stop -1450 300 -63
stop 900 570 96 do=hold until=38
stop 275 750 50
stop 150 1300 96
stop 650 2000 128
post 900 3200 160
group 1 job=bait name=Fake A
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=wait until=37 throw=smoke
stop 1400 300 160 do=hold throw=flash
post 1400 300 160
plan t deadline=68 src=CSS era=all conf=well id=inf-t3 name=Banana fake to apartments site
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
stop 1400 600 160 do=wait until=45
stop 1400 300 160
stop 1800 300 160
post 2050 900 136
group 1 name=Apartments
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=48
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2600 -300 102
plan t deadline=68 src=CSS era=all conf=well id=inf-t4 name=Banana split through mid
group 2 for=bomb name=Banana
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=45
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
stop 2200 2450 80 do=wait until=47
stop 900 3200 160 throw=flash
stop 450 2750 160
post 900 3200 160
group 1 name=Balcony
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272
stop 2035 -250 272 do=hold until=48
post 2035 -250 272
plan t deadline=66 src=CSS era=all conf=well id=inf-t5 name=Apartments site execute
group 1 for=lurk name=Flank
stop -1450 300 -63
stop 275 750 50 do=hold until=48
stop 150 1300 96
post 275 750 50
group 1 name=Apartments
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=42
stop 2035 -250 272 throw=flash
stop 2600 -300 102
post 2600 -300 102
group 2 for=bomb name=Balcony
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=45 throw=smoke
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
group 1 name=Mid fake
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160 do=wait until=42 throw=smoke,flash
stop 1400 300 160 throw=flash
stop 1800 300 160
stop 2300 300 160
post 1800 300 160
plan t src=CSS era=all conf=well id=inf-t6 often=rarely name=Spread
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
plan t deadline=66 src=GSC era=2007 conf=well id=inf-t7b name=GSC carpets and mid
group 2 for=bomb name=Carpets
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=44
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2300 300 160
post 2600 -300 102
group 2 name=Mid
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160 do=wait until=44 throw=flash
stop 1400 300 160
stop 1800 300 160 throw=flash
stop 2300 300 160
post 1800 300 160
post 2050 900 136
group 1 name=Rear
stop -1450 300 -63
stop 275 750 50 do=hold until=42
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
plan t src=GSC era=2007 conf=well id=inf-t8b often=rarely name=GSC fast apartments site 2-2-1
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
plan t when=pistol src=VP era=2006 conf=well id=p4-inf-vp1 ref=PB-VP-inf name=VP pistol mid and carpets
group 1 name=F_1N: pit then mid
stop -1450 300 -63
stop 900 570 96 do=hold until=30
stop 1400 600 160
stop 1400 300 160
post 1400 300 160
group 3 for=bomb name=Long to carpets
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=45
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2600 -300 102
post 2035 -250 272
group 1 name=hooch: mid nades
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160 do=wait until=45 throw=smoke,flash
stop 1400 300 160 throw=flash
stop 1800 300 160
stop 2300 300 160
post 1400 300 160
plan t src=VP era=2006 conf=well id=p4-inf-vp2 name=VP anti-eco probe
group 2 for=bomb name=Snoop F_1N: long
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=hold until=50
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
group 1 name=hooch: banana check
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=45
stop 150 700 96
stop 275 750 50
stop 900 570 96
stop 1400 600 160
stop 1400 300 160
stop 1800 300 160
post 1800 300 160
group 2 name=Both sides of mid
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160 do=hold until=50
stop 1400 300 160
stop 2300 300 160
post 2050 900 136
plan t when=broke buy=save src=VP era=2006 conf=well id=p4-inf-vp3 name=VP eco up long
group 3 for=bomb name=Long
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=50
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2600 -300 102
group 1 name=Window sneak
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160
stop 1400 300 160 do=hold until=50
stop 1800 300 160
post 1800 300 160
group 1 name=LeX: mid flashes
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160 do=wait until=50 throw=flash
stop 1400 300 160 throw=flash
stop 1800 300 160
stop 2300 300 160
post 2050 900 136
plan t src=VP era=2006 conf=well id=p4-inf-vp4 often=rarely name=VP default 3-2
finish name=VP default: hit A
finish name=VP default: fake A, B
group 2 name=F_1N Snoop: long
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=hold until=45 throw=flash,smoke
group 1 for=awp gun=awp name=Pit AWP
stop -1450 300 -63
stop 900 570 96 do=hold until=45
group 2 name=Banana wallbang fake
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=hold until=45
plan t often=never src=VP era=2006 conf=well id=p4-inf-vp4a name=VP default: hit A
group 2 for=bomb name=Long
stop 1800 -400 272 do=wait throw=flash
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
group 1 gun=awp name=Pit
stop 900 570 96
stop 1400 600 160 throw=smoke
stop 1400 300 160
stop 1800 300 160
post 1400 300 160
group 2 name=Banana to A
stop 350 1700 120
stop 150 1300 96
stop 275 750 50
stop 900 570 96
stop 1400 600 160
stop 1400 300 160 throw=flash
stop 1800 300 160
stop 2300 300 160
post 2050 900 136
post 1800 300 160
plan t often=never src=VP era=2006 conf=well id=p4-inf-vp4b name=VP default: fake A, B
group 2 name=Fake A, follow
stop 1800 -400 272 do=wait throw=flash,smoke
stop 1400 -420 272
stop 900 -450 112
stop 400 -100 74
stop 275 750 50
stop 150 1300 96
stop 650 2000 128
stop 450 2750 160
post 650 2000 128
group 1 gun=awp name=Pit
stop 900 570 96
stop 275 750 50
stop 150 1300 96
stop 350 1700 120
stop 650 2000 128
post 600 2450 176
group 2 for=bomb name=Banana
stop 350 1700 120 do=wait throw=smoke,smoke
stop 650 2000 128 throw=flash
stop 450 2750 160
post 450 2750 160
post 300 3100 160
plan t deadline=68 src=VP era=2006 conf=well id=p4-inf-vp5 name=VP fast switch to banana site
group 1 name=Snoop: window noise
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=wait for=5
stop 900 570 96
stop 275 750 50
stop 150 1300 96
stop 350 1700 120
stop 650 2000 128
post 650 2000 128
group 4 for=bomb name=Banana
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=44 throw=smoke,smoke
stop 650 2000 128 throw=flash,flash
stop 450 2750 160
stop 300 3100 160
post 450 2750 160
post 300 3100 160
post 600 2450 176
plan t src=x3o era=2008 conf=well id=p4-inf-x3o ref=GF-PFP-42406 often=rarely name=x3o apartments site rush
group 1 name=goodfornothing: mid
stop -1450 300 -63
stop 275 750 50
stop 900 570 96
stop 1400 600 160 throw=flash,smoke
stop 1450 1000 160 do=hold until=40 throw=flash,he
post 1450 1000 160
group 1 name=impulsive: right of mid
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160
stop 1400 300 160 do=hold until=40 throw=flash
post 2250 1000 160
group 1 job=entry name=PaTyoJoN: first in
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272 throw=he
stop 1800 -400 272 throw=flash
stop 2035 -250 272
stop 2600 -300 102
post 1450 1000 160
group 1 name=ben: second
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272
stop 2035 -250 272
stop 2300 300 160
post 2500 1250 160
group 1 for=bomb name=mehLer: bomb
stop -1450 300 -63
stop 400 -100 74
stop 900 -450 112 throw=he
stop 1400 -420 272
stop 1800 -400 272
stop 2035 -250 272
stop 2300 300 160 throw=smoke
post 2300 300 160
plan t deadline=66 src=compLexity era=2006 conf=well id=p4-inf-col ref=GF-PFP-41616 name=compLexity banana triple smoke
group 3 job=entry name=Smoke line
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120
stop 650 2000 128 do=wait until=42 throw=smoke,flash
stop 600 2450 176
stop 300 3100 160
stop 450 2750 160
post 900 3200 160
post 650 2000 128
post 300 3100 160
group 1 name=Storm: left
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=42
stop 650 2000 128 throw=flash,flash,he
stop 600 2450 176
stop 450 2750 160
post 650 2000 128
group 1 for=bomb gun=awp name=fRoD: AWP and bomb
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=42
stop 650 2000 128 throw=flash
stop 600 2450 176
stop 450 2750 160
post 600 2450 176
plan ct when=pistol often=often src=CSS era=all conf=well id=inf-ct-p1 name=Pistol 2 banana 3 A
group 2 name=Banana
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact
post 2200 2450 80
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
plan ct when=pistol src=VP era=2006 conf=well id=p4-inf-vpct1 name=VP pistol aggressive
group 1 name=Snoop: mid, window exit
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160
stop 1450 1000 160 do=hold until=25 on=contact
stop 1400 300 160 do=hold on=contact
post 1800 300 160
group 1 name=F_1N: mid, 7 and 8
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold until=25 on=contact
stop 1800 300 160 do=hold on=contact
post 1800 300 160
group 1 name=B then carpets
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold until=25 throw=he
stop 450 2750 160
stop 900 3200 160
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160 do=hold on=contact
post 2250 1000 160
group 2 for=anchor name=hooch HEL1: banana
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact throw=he
post 2200 2450 80
post 900 3200 160
plan ct src=VP era=2006 conf=well id=p4-inf-vpct2 name=VP anti-eco passive
group 2 name=Banana exit nades
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact throw=flash,smoke
post 2200 2450 80
post 900 3200 160
group 3 name=Deep A
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 2300 300 160 do=hold on=contact
post 2250 1000 160
post 2500 1250 160
plan ct when=broke buy=save src=VP era=2006 conf=well id=p4-inf-vpct3 often=rarely name=VP eco
group 1 name=Top of banana
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact
post 900 3200 160
group 1 name=Platform flashes
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160 do=hold on=contact throw=flash
post 900 3200 160
group 3 name=Site front
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 600 2450 176 do=hold on=contact
post 2200 2450 80
plan ct src=VP era=2006 conf=well id=p4-inf-vpct4 often=rarely name=VP default fast frags
group 1 name=LeX: mid push
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160
stop 1450 1000 160 do=hold until=40 on=contact
stop 1400 600 160 do=hold on=contact throw=flash
post 1800 1150 160
group 2 name=Snoop F_1N: zone 8
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160 do=hold until=40 on=contact
stop 1400 300 160 throw=flash
stop 1400 600 160 do=hold on=contact
post 1800 300 160
group 1 name=hooch: banana push
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128
stop 350 1700 120 do=hold until=30 on=contact throw=flash,smoke
stop 650 2000 128 do=hold on=contact
post 2200 2450 80
post 900 3200 160
group 1 name=HEL1: banana then A
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128
stop 350 1700 120 do=hold until=30 throw=flash
stop 650 2000 128
stop 450 2750 160
stop 900 3200 160
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160 do=hold on=contact
post 2250 1000 160
plan ct src=VP era=2006 conf=well id=p4-inf-vpct5 name=VP default variation
group 2 name=Into 10 with nades
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160
stop 1400 300 160 do=hold until=35 on=contact throw=he
stop 1800 300 160 do=hold on=contact
post 1800 300 160
group 1 name=Snoop: carpets exit
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 2300 300 160
stop 2035 -250 272 do=hold on=contact
post 2300 300 160
group 1 for=anchor name=hooch: watch 0
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128
stop 350 1700 120 do=hold on=contact throw=he,flash
post 2200 2450 80
post 900 3200 160
group 1 name=HEL1: B then back
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold until=40 on=contact
stop 450 2750 160
stop 900 3200 160
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160 do=hold on=contact
post 2250 1000 160
plan ct src=VP era=2006 conf=well id=p4-inf-vpct6 name=VP passive
group 1 name=Snoop: left mid
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold on=contact
post 1800 1150 160
group 1 name=F_1N: right mid
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160 do=hold on=contact
post 1800 300 160
group 1 name=LeX: carpets
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 2300 300 160 do=hold on=contact
post 2250 1000 160
group 1 for=anchor name=hooch: platform
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160 do=hold on=contact
post 2200 2450 80
group 1 name=HEL1: sleeve
stop 2200 2450 80
stop 900 3200 160 do=hold on=contact throw=flash
post 900 3200 160
plan t deadline=80 src=Rival era=2004 conf=well id=p5-inf-rival1 ref=GF-5861 often=rarely name=Rival slow banana
group 3 move=walk for=bomb name=Banana
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=50 throw=smoke,smoke
stop 650 2000 128 throw=flash,flash
stop 450 2750 160
stop 300 3100 160
post 450 2750 160
post 300 3100 160
post 900 3200 160
group 2 move=walk name=Roof flashes
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=50 throw=flash
stop 650 2000 128 throw=flash,flash
stop 600 2450 176
post 650 2000 128
post 600 2450 176
plan t src=EG era=2004 conf=well id=p5-inf-eg ref=GF-5870 often=rarely name=EG 2-1-2 start
finish name=EG: mid clump
finish name=EG: 3-2 right side
finish name=Banana execute
group 2 name=Banana spot
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=45
group 2 name=Halls spot
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272 do=hold until=45
group 1 for=awp name=Lari: mid
stop -1425 0 -32
stop 900 570 96 do=hold until=45
plan t often=never src=EG era=2004 conf=well id=p5-inf-eg-mid ref=GF-5870 name=EG: mid clump
group 5 for=bomb name=Clump of five
stop 900 570 96
stop 1400 600 160 do=wait throw=flash
stop 1450 1000 160 throw=flash
stop 1300 1225 160
stop 1800 1150 160
stop 1750 1750 160 throw=flash
stop 2500 1250 160
stop 2300 300 160
post 2300 300 160
post 2500 1250 160
post 2250 1000 160
plan t often=never src=EG era=2004 conf=well id=p5-inf-eg-32 ref=GF-5870 name=EG: 3-2 right side
group 3 for=bomb name=Mid flash, right side
stop 900 570 96
stop 1400 600 160 do=wait throw=flash,flash
stop 1400 300 160
stop 1800 300 160 throw=flash
stop 2300 300 160
post 1800 300 160
post 2300 300 160
group 2 name=Halls
stop 1400 -420 272
stop 1800 -400 272 do=wait
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2035 -250 272
post 2600 -300 102
plan t deadline=78 often=normal src=compLexity era=2005 conf=well id=p6-inf-col1 ref=GF-29494 name=compLexity 2-1-2 window to A
group 2 name=Banana spam, then mid
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=50
stop 275 750 50
stop 900 570 96
stop 1400 600 160 do=wait until=55 throw=flash
stop 1400 300 160
stop 1800 300 160
stop 2300 300 160
post 1800 300 160
post 2050 900 136
group 1 name=Window job (apartments)
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=hold until=30
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=55
stop 2035 -250 272
stop 2600 -300 102
post 2600 -300 102
group 2 for=bomb name=Alt mid boost, then halls
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=hold until=30
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=55 throw=flash
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
plan t when=pistol src=3D era=2005 conf=well id=p5-inf-3dp ref=GF-29834 name=3D pistol mid fake to B
group 1 job=bait name=Dominator: alt mid to mid pick
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160
stop 1400 300 160 do=hold until=35
stop 1400 600 160
stop 1450 1000 160 do=hold until=55
post 1450 1000 160
group 4 move=walk for=bomb name=Walk banana, take B
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=40 throw=flash,smoke
stop 650 2000 128
stop 450 2750 160
post 450 2750 160
post 300 3100 160
post 650 2000 128
plan t src=mousesports era=2005 conf=well id=p5-inf-mouz-32 ref=GF-30655 name=mousesports fast 3-2
group 2 name=Halls
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=40
stop 2035 -250 272 throw=flash
stop 2600 -300 102
post 2600 -300 102
group 3 for=bomb name=Up mid
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160 do=wait until=40 throw=smoke,flash
stop 1400 300 160 throw=flash
stop 1800 300 160
stop 2300 300 160
post 2300 300 160
post 1800 300 160
post 2050 900 136
plan t deadline=80 often=rarely src=mousesports era=2005 conf=well id=p5-inf-mouz-fake ref=GF-30655 name=mousesports B fake
group 3 job=bait name=Really try B
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=45 throw=smoke,flash
stop 650 2000 128 throw=flash
stop 450 2750 160
post 650 2000 128
post 450 2750 160
group 2 for=bomb name=A halls with the bomb
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=hold until=62
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
plan t deadline=78 src=fnatic era=2006 conf=well id=p5-inf-fn1 ref=GF-33376 name=fnatic pick-off, no default
group 1 for=lurk name=cArn: flank on the ladder
stop -1450 300 -63
stop 275 750 50 do=hold until=65
stop 150 1300 96
post 275 750 50
group 1 for=awp name=dsn: T side of mid, then up
stop -1425 0 -32
stop 900 570 96 do=hold until=45
stop 1400 600 160 throw=flash
stop 1450 1000 160
stop 1300 1225 160
post 1800 1150 160
group 1 name=f0rest: window pick, sync flash
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160
stop 1400 300 160 do=hold until=45 throw=flash
stop 1800 300 160
post 1800 300 160
group 2 for=bomb name=Archi Tentpole: halls, bomb
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=50
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
plan t when=pistol src=fnatic era=2006 conf=well id=p5-inf-fnp ref=GF-33376 name=fnatic pistol slow halls
group 1 job=bait name=cArn: mid, then slow B fake
stop -1450 300 -63
stop 900 570 96 do=hold until=30
stop 275 750 50
stop 150 1300 96
stop 350 1700 120 do=hold until=50 throw=flash
post 350 1700 120
group 4 move=walk for=bomb name=Slow halls, rush out
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=52
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
post 2600 -300 102
plan t deadline=68 src=H2k era=2007 conf=well id=p5-inf-h2k1 ref=GF-37804 name=H2k default 1-4
group 1 name=XciteD: T ramp box, listens for rotation
stop -1450 300 -63
stop 275 750 50 do=hold until=46
stop 900 570 96
stop 1400 600 160
stop 1400 300 160
stop 1800 300 160
stop 2300 300 160
post 1800 300 160
group 2 name=KK zone: up mid to A left
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=wait until=45
stop 1400 600 160
stop 1450 1000 160 throw=flash
stop 1300 1225 160
stop 1800 1150 160
stop 2250 1000 160
stop 2300 300 160
post 2250 1000 160
post 2500 1250 160
group 2 for=bomb name=MoRf4r whiMp: apartments, bomb
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=wait until=45
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 throw=flash
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
plan t deadline=75 src=H2k era=2007 conf=well id=p5-inf-h2k2 ref=GF-37804 name=H2k B rush
group 1 name=Mid watch from the T ramp
stop -1425 0 -32
stop 275 750 50 do=hold until=60
stop 150 1300 96
stop 650 2000 128
post 650 2000 128
group 4 for=bomb name=Banana, fake back, full rush
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=hold until=35
stop 150 1300 96 do=wait until=48
stop 350 1700 120
stop 650 2000 128 throw=flash,flash
stop 450 2750 160
post 450 2750 160
post 300 3100 160
post 900 3200 160
plan t when=pistol src=H2k era=2007 conf=well id=p5-inf-h2kp ref=GF-37804 name=H2k pistol window
group 1 for=bomb name=XciteD: mid peek, bomb
stop -1450 300 -63
stop 275 750 50 do=hold until=30
stop 900 570 96
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
group 3 name=Window boost trio
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=hold until=30
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=40 throw=flash
stop 2035 -250 272
stop 2300 300 160
post 2035 -250 272
post 2600 -300 102
group 1 name=KK: apartments with the bomb
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=40
stop 2035 -250 272
stop 2300 300 160
post 1800 300 160
plan t when=pistol src=Bootman era=2005 conf=common id=p6-inf-sandwich ref=GF-29707 name=Bootman pistol sandwich
group 3 job=entry for=bomb name=Best spawns: up mid, through CT spawn
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 throw=flash
stop 1450 1000 160
stop 1300 1225 160
stop 1800 1150 160
stop 1750 1750 160
stop 2200 2450 80
stop 900 3200 160 do=wait throw=flash
stop 450 2750 160
post 450 2750 160
post 900 3200 160
group 2 name=Banana, silent
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=hold until=30
stop 650 2000 128 do=wait throw=flash
stop 450 2750 160
post 650 2000 128
post 300 3100 160
plan t deadline=82 src=SK.swe era=2005 conf=well id=p6-inf-sk-b ref=GF-30719 name=SK.swe B: two smoke waves
group 2 name=Early smokes
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=hold until=55 throw=smoke
stop 650 2000 128 throw=smoke,flash,flash
stop 450 2750 160
post 900 3200 160
post 450 2750 160
group 3 for=bomb name=Delay, re-smoke, flash series
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=55 throw=smoke
stop 650 2000 128 throw=flash,flash,flash
stop 450 2750 160
stop 300 3100 160
post 450 2750 160
post 300 3100 160
plan t deadline=82 src=3D era=2006 conf=well id=p5-inf-3dcgi ref=GF-33579 name=3D default to B
group 1 name=Volcano: window room watch
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=hold until=50
stop 275 750 50
stop 150 1300 96
stop 650 2000 128
post 650 2000 128
group 1 name=Method: mid from the ladder
stop -1450 300 -63
stop 275 750 50 do=hold until=55
stop 150 1300 96
stop 350 1700 120
stop 650 2000 128
post 600 2450 176
group 2 for=bomb name=shaG Rambo: banana flank, hit
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=55 throw=flash,flash
stop 650 2000 128 throw=smoke,flash
stop 450 2750 160
post 450 2750 160
post 900 3200 160
group 1 job=flank name=moto: halls watch, prowl
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272 do=hold until=65
stop 1800 -400 272
post 1800 -400 272
plan t deadline=80 src=GotFrag-Midway era=2004 conf=common id=p5-inf-fake ref=GF-5621 name=Fake banana, hard halls
group 2 job=bait name=Banana pressure, stay alive
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=hold until=50 throw=smoke,smoke
post 350 1700 120
group 3 for=bomb name=Hard halls rush
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272 do=wait until=58
stop 1800 -400 272 throw=flash
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
post 2600 -300 102
plan t deadline=78 src=SK era=2008 conf=well id=p5-inf-skmid ref=GF-43849 name=SK taking mid
group 1 name=SpawN: lob flash from the T side
stop -1425 0 -32
stop 900 570 96 do=wait until=40 throw=flash
stop 1400 600 160
stop 1450 1000 160
stop 1300 1225 160
post 1300 1225 160
group 1 job=entry name=Tentpole: T house, smoke the steps
stop -1450 300 -63
stop -700 300 0
stop 900 570 96 do=wait until=40 throw=smoke
stop 1400 600 160
stop 1450 1000 160 throw=flash
stop 1800 1150 160
post 1800 1150 160
group 1 name=walle: up mid
stop -1425 0 -32
stop 900 570 96 do=wait until=40 throw=flash
stop 1400 600 160
stop 1450 1000 160
stop 1800 1150 160
stop 2250 1000 160
post 2250 1000 160
group 2 for=bomb name=Halls, bomb
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=40
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
plan ct src=Rival era=2004 conf=well id=p5-inf-rivalct ref=GF-5861 name=Rival B pair, A floaters
group 2 for=anchor name=ph33r medias: B, flash over the wall
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 600 2450 176 do=hold on=contact throw=flash,he
post 450 2750 160
group 1 name=hanes: halls from boxes inside A
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160 do=hold on=contact
post 2300 300 160
group 1 name=exodus: right mid passive
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160 do=hold on=contact
post 2250 1000 160
group 1 for=rotator name=masternook: floater
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold until=40 on=contact
stop 2050 900 136 do=hold on=contact
post 2050 900 136
plan ct src=EG era=2004 conf=well id=p5-inf-egct ref=GF-5870 name=EG risky A
group 2 for=anchor name=Bechdholt Stevenson: B crossfire
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 600 2450 176 do=hold on=contact throw=flash
post 450 2750 160
group 2 name=Tyndale Kolach: halls, left of A
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160
stop 2035 -250 272 do=hold on=contact
post 2300 300 160
group 1 for=awp name=Lari: alone right side and spawn
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160 do=hold on=contact throw=flash
post 2500 1250 160
plan ct src=SK era=2004 conf=well id=p5-inf-skct ref=GF-5914 name=SK spot-and-flash B, right mid
group 2 for=anchor name=SpawN Heaton: B peek and flash
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 600 2450 176 do=hold on=contact throw=flash
post 450 2750 160
group 1 need=1 name=Always right mid
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160 do=hold on=contact
post 2250 1000 160
group 1 name=Halls: hidden left of the stairs
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160
stop 2035 -250 272 do=hold on=contact
post 2300 300 160
group 1 name=Halls noise, then the corner
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160
stop 2600 -300 102 do=hold until=30 on=contact
stop 2300 300 160 do=hold on=contact throw=flash
post 2300 300 160
plan ct src=3D era=2005 conf=well id=p5-inf-3dct ref=GF-29834 name=3D gun: B pair, halls crossfire
group 2 for=anchor name=Method Volcano: B, banana colt push
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold until=25 on=contact throw=flash
stop 450 2750 160 do=hold on=contact
post 900 3200 160
group 1 name=shaG: mid, close
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold on=contact
post 1800 1150 160
group 2 name=Rambo Dominator: halls, push for a pick
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160
stop 2035 -250 272
stop 1800 -400 272 do=hold until=30 on=contact throw=he
stop 2035 -250 272 do=hold on=contact
post 2300 300 160
plan ct src=mousesports era=2005 conf=well id=p5-inf-mouzct ref=GF-30655 name=mousesports smoke mid
group 3 name=Mid smokes, cross left
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160
stop 1450 1000 160 throw=smoke,smoke,smoke
stop 1800 1150 160 do=hold on=contact
post 1800 1150 160
post 2050 900 136
group 1 name=Neo: halls from the balcony
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160
stop 2035 -250 272 do=hold on=contact
post 2035 -250 272
group 1 for=rotator name=Papst: spawn side, B backup
stop 2200 2450 80
stop 2500 1250 160 do=hold on=contact
post 900 3200 160
plan ct src=fnatic era=2006 conf=well id=p5-inf-fnct ref=GF-33376 name=fnatic A default
group 1 name=dsn: boost, hide in the pit
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160
stop 2600 -300 102 do=hold on=contact
post 2300 300 160
group 1 name=f0rest: on the box
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 2050 900 136 do=hold on=contact
post 2050 900 136
group 1 name=Archi: halls and right mid
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160 do=hold on=contact
post 1800 300 160
group 2 for=anchor name=cArn Tentpole: B, flash primed
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 600 2450 176 do=hold on=contact throw=flash
post 900 3200 160
plan ct src=H2k era=2007 conf=well id=p5-inf-h2kct ref=GF-37804 name=H2k 3-2 default
if contact at=2300,300,160 name=H2k: delayed flank through apartments
group 3 name=KK whiMp zone: A, open mid with nades
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold until=20 throw=flash,smoke,he
stop 2250 1000 160
stop 2300 300 160 do=hold on=contact
post 2300 300 160
post 2250 1000 160
group 1 for=rotator name=XciteD: banana watch
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact
post 900 3200 160
group 1 for=anchor name=MoRf4r: B, HE on call
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160 do=hold on=contact throw=he
post 450 2750 160
plan ct often=never src=H2k era=2007 conf=well id=p5-inf-h2krt ref=GF-37804 name=H2k: delayed flank through apartments
group 3 name=A holds
stop 2300 300 160 do=hold on=contact throw=flash
post 2300 300 160
group 1 name=XciteD: rotates at once
stop 650 2000 128
stop 450 2750 160
stop 900 3200 160
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160 do=hold on=contact
post 2250 1000 160
group 1 job=flank name=MoRf4r: banana, mid, apartments
stop 450 2750 160
stop 650 2000 128 do=hold for=8
stop 350 1700 120
stop 150 1300 96
stop 275 750 50
stop 900 570 96
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272
stop 2035 -250 272
post 2035 -250 272
plan ct src=Lunatic-Hai era=2005 conf=well id=p6-inf-lunatic ref=GF-30719 name=Lunatic-Hai aggressive banana
group 3 name=Banana push, HEs on the tower
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128
stop 350 1700 120 do=hold until=30 on=contact throw=he,flash
stop 650 2000 128 do=hold on=contact
post 450 2750 160
post 900 3200 160
group 1 name=cliper: back of banana boxes
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact
post 450 2750 160
group 1 for=anchor name=A
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160 do=hold on=contact
post 2300 300 160
plan ct when=broke buy=save src=Bootman era=2005 conf=common id=p6-inf-ecodip ref=GF-29671 often=rarely name=Eco middle dip squeeze
group 2 gun=save name=Best spawns: down mid, HE the dip
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160
stop 1450 1000 160
stop 1400 600 160 throw=he
stop 900 570 96 do=hold on=contact
post 900 570 96
group 3 gun=save name=Banana rush, HE the dip
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128
stop 350 1700 120
stop 150 1300 96 throw=he
stop 150 700 96 do=hold on=contact
post 275 750 50
plan t deadline=80 src=3D era=2005 conf=well id=p5-inf-3dsmoke ref=GF-29834 name=3D smoke spawn side
group 3 for=bomb name=Mid, smoke the spawn side, into B
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 throw=smoke,flash
stop 1450 1000 160 do=wait until=50 throw=smoke
stop 1300 1225 160
stop 1800 1150 160
stop 1750 1750 160
stop 2200 2450 80
stop 900 3200 160 throw=flash
stop 450 2750 160
post 450 2750 160
post 900 3200 160
group 2 name=Mid, wrap to A
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160
stop 1450 1000 160 do=wait until=50
stop 1300 1225 160
stop 1800 1150 160
stop 2250 1000 160
stop 2300 300 160
post 2250 1000 160
post 2500 1250 160
plan t when=broke buy=save src=H2k era=2007 conf=well id=p5-inf-h2keco ref=GF-37804 name=H2k eco rush A left
group 1 name=XciteD: banana flashes and HE
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=25 throw=flash,he
stop 275 750 50
stop 900 570 96
stop 1400 600 160
stop 1400 300 160
post 1400 300 160
group 2 for=bomb name=Nade up mid
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=wait until=30 throw=flash,he
stop 1450 1000 160
stop 1800 1150 160
stop 2250 1000 160
stop 2300 300 160
post 2300 300 160
post 2250 1000 160
group 2 name=Alt mid
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=wait until=30
stop 1800 300 160
stop 2300 300 160
post 1800 300 160
plan t when=broke buy=save src=SK.swe era=2005 conf=well id=p6-inf-sk-eco ref=GF-30719 name=SK.swe eco test A
group 4 for=bomb name=Rush the spawn side of A
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160
stop 1450 1000 160
stop 1300 1225 160
stop 1800 1150 160
stop 2250 1000 160 throw=flash
stop 2300 300 160
post 2300 300 160
post 2250 1000 160
post 2500 1250 160
group 1 job=bait name=Banana show
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=40
post 150 1300 96
plan t when=pistol src=JMC era=2006 conf=well id=p6-inf-jmcp name=JMC pistol fake B to mid
group 4 for=bomb name=Fake B, back to mid
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=hold for=6 throw=flash
stop 150 1300 96
stop 275 750 50
stop 900 570 96
stop 1400 600 160 do=wait throw=flash
stop 1450 1000 160
stop 1800 1150 160
stop 2250 1000 160
stop 2300 300 160
post 2300 300 160
post 2250 1000 160
group 1 name=Mid hold
stop -1425 0 -32
stop 900 570 96 do=hold until=40
stop 1400 600 160
stop 1450 1000 160
post 1800 1150 160
plan t often=rarely src=3D era=2006 conf=well id=p5-inf-3dcgi-fake ref=GF-33579 name=3D default: fake B, A halls
group 3 job=bait name=Method shaG Rambo: fake B
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=hold until=50 throw=smoke,flash
post 350 1700 120
group 2 for=bomb name=moto Volcano: prowl the A halls
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=55 throw=flash
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
plan t src=Rival era=2004 conf=well id=p5-inf-rival2 ref=GF-5861 name=Rival 1-2-2 to A
group 2 name=Mid, go right
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=wait until=50 throw=flash
stop 1400 300 160
stop 1800 300 160
stop 2300 300 160
post 1800 300 160
group 2 for=bomb name=Halls, drop off the balcony
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=50
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
group 1 for=lurk name=Banana flank
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=60
post 150 1300 96
plan t src=SK era=2004 conf=well id=p5-inf-sk-a ref=GF-5914 often=rarely name=SK A 1-3-1
group 1 for=lurk name=Banana flank
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=65
post 150 1300 96
group 1 name=Halls, watch the stairs
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272 do=hold until=55
stop 1800 -400 272
stop 2035 -250 272
stop 2300 300 160
post 2035 -250 272
group 3 move=walk for=bomb name=Slow mid, blind the right, straight in
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=wait until=55 throw=flash,flash
stop 1400 300 160
stop 1800 300 160 throw=flash
stop 2300 300 160
post 2300 300 160
post 1800 300 160
plan t src=SK era=2004 conf=well id=p5-inf-sk-b ref=GF-5914 often=rarely name=SK B four up banana
group 4 for=bomb name=Banana, no fake
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait throw=flash
stop 650 2000 128 throw=flash
stop 450 2750 160
stop 300 3100 160
post 450 2750 160
post 300 3100 160
post 900 3200 160
group 1 name=Mid
stop -1425 0 -32
stop 900 570 96 do=hold until=40
post 275 750 50
plan t src=3D era=2005 conf=well id=p5-inf-3d23 ref=GF-29834 name=3D 2-3
group 2 name=Mid
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160 do=wait until=45 throw=flash
stop 1400 300 160
stop 1800 300 160
stop 2300 300 160
post 1800 300 160
group 3 for=bomb name=Halls, jump into the pit
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=45
stop 2035 -250 272
stop 2600 -300 102
stop 2300 300 160
post 2300 300 160
post 2600 -300 102
plan t when=pistol src=mousesports era=2005 conf=well id=p5-inf-mouzp ref=GF-30655 name=mousesports pistol 4 halls
group 1 name=Alt mid, then joins the halls
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=hold until=25
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=40
stop 2035 -250 272
stop 2300 300 160
post 2035 -250 272
group 1 name=T ramp, watching mid
stop -1450 300 -63
stop 275 750 50 do=hold until=50
stop 900 570 96
post 900 570 96
group 3 for=bomb name=T house to the halls
stop -1450 300 -63
stop -700 300 0
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=40 throw=flash
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2600 -300 102
plan t src=mousesports era=2005 conf=well id=p5-inf-mouzb ref=GF-30655 name=mousesports slow B
group 1 name=Alt mid watcher rotates to mid
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=hold until=40
stop 1400 600 160
stop 1450 1000 160 do=hold until=60
post 1450 1000 160
group 4 move=walk for=bomb name=Slow B, smoke the spawn side
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=55 throw=smoke,flash
stop 650 2000 128 throw=flash
stop 450 2750 160
post 450 2750 160
post 300 3100 160
post 900 3200 160
plan t src=mousesports era=2005 conf=well id=p5-inf-mouz131 ref=GF-30655 name=mousesports 1-3-1
group 1 name=Halls
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=wait until=40
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=hold until=60
stop 2035 -250 272
post 2035 -250 272
group 3 for=bomb name=Take mid
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=wait until=40
stop 1400 600 160 throw=smoke,flash
stop 1450 1000 160
stop 1300 1225 160
stop 1800 1150 160
stop 2250 1000 160
stop 2300 300 160
post 2300 300 160
post 2250 1000 160
group 1 for=lurk name=T ramp: B flank
stop -1450 300 -63
stop 275 750 50 do=hold until=70
post 275 750 50
plan t when=broke buy=save src=fnatic era=2006 conf=well id=p5-inf-fnsave ref=GF-33376 name=fnatic deagle save slow B
group 5 move=walk for=bomb name=Slow B, full nades
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=45 throw=smoke,flash
stop 650 2000 128 throw=flash,he
stop 450 2750 160
post 450 2750 160
post 300 3100 160
plan t src=H2k era=2007 conf=well id=p5-inf-h2kae ref=GF-37804 name=H2k anti-eco
group 1 name=whiMp: stays, covers the mid rotation
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=hold
post 1400 600 160
group 1 name=KK: banana, then A
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=35
stop 275 750 50
stop 900 570 96
stop 1400 600 160
stop 1400 300 160
stop 1800 300 160
stop 2300 300 160
post 1800 300 160
group 2 for=bomb name=Alt mid
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=wait until=45
stop 1800 300 160 throw=flash
stop 2300 300 160
post 2300 300 160
group 1 name=Apartments
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=45
stop 2035 -250 272
stop 2300 300 160
post 2035 -250 272
plan t src=WEW era=2005 conf=well id=p5-inf-wew ref=GF-6171 often=rarely name=WEW patient banana
group 2 name=Scouts
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=hold until=40
stop 275 750 50
stop 150 1300 96
stop 650 2000 128
post 650 2000 128
group 3 for=bomb name=Wait in banana, then rush
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=wait until=45
stop 350 1700 120 throw=smoke,flash
stop 650 2000 128 throw=flash
stop 450 2750 160
post 450 2750 160
post 300 3100 160
plan t src=compLexity era=2005 conf=well id=p6-inf-col2 ref=GF-29494 name=compLexity slow B
group 3 move=walk for=bomb name=Smoke the spawn side
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=50 throw=smoke
stop 650 2000 128 throw=flash,flash
stop 450 2750 160
stop 300 3100 160
post 450 2750 160
post 300 3100 160
group 2 move=walk name=Flurry of flashes
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=50 throw=flash
stop 650 2000 128 throw=flash
stop 600 2450 176
post 600 2450 176
post 900 3200 160
plan t src=compLexity era=2005 conf=well id=p6-inf-col3 ref=GF-29494 name=compLexity anti-eco
group 2 name=Watch mid
stop -1425 0 -32
stop 900 570 96 do=hold until=40
stop 275 750 50
stop 150 1300 96
stop 350 1700 120 do=wait
stop 650 2000 128
stop 450 2750 160
post 650 2000 128
group 3 for=bomb name=Sit back, then banana
stop -1450 300 -63
stop 150 700 96 do=hold until=40
stop 150 1300 96
stop 350 1700 120 do=wait throw=smoke
stop 650 2000 128 throw=flash,flash
stop 450 2750 160
post 450 2750 160
post 300 3100 160
plan t src=Attax era=2006 conf=well id=p6-inf-attax name=Attax mid then halls
group 3 for=bomb name=Out of mid first
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=wait until=45 throw=flash
stop 1400 300 160
stop 1800 300 160
stop 2300 300 160
post 2300 300 160
post 1800 300 160
group 2 name=Then the halls
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=hold until=48
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2035 -250 272
plan ct src=SK.swe era=2005 conf=well id=p6-inf-skpass ref=GF-30719 name=SK.swe 3 B 2 A passive
group 3 for=anchor name=B
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 600 2450 176 do=hold on=contact throw=flash
post 450 2750 160
group 1 for=awp gun=awp rotate=never name=SpawN: library AWP, reads fakes
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160 do=hold on=contact
post 2250 1000 160
group 1 name=A, deep
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160 do=hold on=contact
post 2300 300 160
plan ct when=broke buy=save src=Bootman era=2005 conf=common id=p6-inf-eco41 ref=GF-29671 often=rarely name=Eco 4-1 hall push
group 1 gun=save name=Banana: HEs deep, then spots
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact throw=he
post 900 3200 160
group 4 gun=save move=walk name=Through the halls to the T house
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160
stop 2035 -250 272
stop 1800 -400 272
stop 1400 -420 272 throw=he
stop 900 -450 112
stop 400 -100 74
stop 900 570 96 do=hold on=contact
post 900 570 96
plan ct when=pistol src=fnatic era=2006 conf=well id=p5-inf-fnct-p ref=GF-33376 name=fnatic pistol whole team mid
group 3 name=Up mid, nades primed
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160
stop 1450 1000 160 do=hold until=30 on=contact throw=he
stop 1800 300 160
stop 2300 300 160
stop 2035 -250 272 do=hold on=contact
post 2300 300 160
group 2 name=Up mid, stack at the halls
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160
stop 1450 1000 160 do=hold until=30 on=contact
stop 1800 300 160
stop 2300 300 160 do=hold on=contact
post 900 3200 160
plan ct when=pistol src=H2k era=2007 conf=well id=p5-inf-h2kct-p ref=GF-37804 name=H2k 2-3 pistol
group 2 name=whiMp zone: library and archway
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160 do=hold on=contact
post 2250 1000 160
group 2 for=anchor name=KK XciteD: flash over B into banana
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 600 2450 176 do=hold on=contact throw=flash,flash
post 450 2750 160
group 1 name=MoRf4r: behind the banana box
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128
stop 350 1700 120 do=hold on=contact
post 650 2000 128
plan ct src=Forze era=2005 conf=well id=p6-inf-forze ref=GF-31050 name=Forze double smoke mid
group 2 name=Mid pair: smoke, cross, nade the T ramp
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160 throw=smoke,smoke
stop 1750 1750 160
stop 1800 1150 160 do=hold on=contact throw=he,flash
post 1800 1150 160
group 2 for=anchor name=B
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 600 2450 176 do=hold on=contact throw=flash
post 450 2750 160
group 1 name=A
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160 do=hold on=contact
post 2300 300 160
plan ct when=pistol src=3D era=2005 conf=well id=p5-inf-3dct-p ref=GF-29834 name=3D pistol: banana peek, halls HE
group 1 name=Method: peek banana
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact
post 900 3200 160
group 1 for=anchor name=Volcano: flash ready
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 600 2450 176 do=hold on=contact throw=flash
post 450 2750 160
group 2 name=A mid: aggressive peeks
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160
stop 1450 1000 160 do=hold until=30 on=contact
stop 1800 1150 160 do=hold on=contact
post 1800 1150 160
group 1 name=Rambo: deep halls, HE primed
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160
stop 2035 -250 272
stop 1800 -400 272 do=hold on=contact throw=he
post 2300 300 160
plan ct src=WEW era=2005 conf=well id=p5-inf-wewct ref=GF-6171 name=WEW colt crossfires
group 2 for=anchor name=Loh Dias: hidden behind B boxes
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 300 3100 160 do=hold on=contact throw=flash
post 450 2750 160
group 1 for=awp gun=awp name=Wilson: AWP in the archway
stop 2200 2450 80
stop 2500 1250 160 do=hold on=contact
post 2500 1250 160
group 1 name=Habibi: halls from the site boxes
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160 do=hold on=contact
post 2300 300 160
group 1 name=Jout: sandpit, left mid
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160 do=hold on=contact
post 1800 300 160
plan ct src=3D era=2006 conf=well id=p5-inf-3dcgict ref=GF-33579 name=3D CGI default
group 1 name=Volcano: right mid
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160 do=hold on=contact
post 1800 300 160
group 1 name=Rambo: left mid from the pit
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160
stop 2600 -300 102 do=hold on=contact
post 2300 300 160
group 1 name=shaG: halls
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160
stop 2035 -250 272 do=hold on=contact
post 2035 -250 272
group 2 for=anchor name=Method moto: B stack, AWP down banana
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact
post 900 3200 160
plan t often=rarely src=GX era=2003 conf=well id=p4-mp-gx-inf-t ref=GF-5263 name=GX 1-2-2 to the apartments site
group 1 for=awp gun=awp name=AWP: watches banana
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=60
post 150 1300 96
group 2 for=bomb name=Hallway
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=55
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
group 2 move=walk name=Mid, slow
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=wait until=55 throw=flash
stop 1400 300 160
stop 1800 300 160
stop 2300 300 160
post 1800 300 160
plan t when=pistol src=GG era=2003 conf=well id=p4-mp-gg-inf-t ref=GF-5264 name=GG pistol apartments noise, banana
group 4 for=bomb name=Noise in the halls, regroup, banana
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272 do=hold for=6
stop 900 -450 112
stop 400 -100 74
stop 275 750 50
stop 150 1300 96
stop 350 1700 120 do=wait throw=flash
stop 650 2000 128
stop 450 2750 160
post 450 2750 160
post 300 3100 160
group 1 name=Waits at banana
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait
stop 650 2000 128
stop 450 2750 160
post 650 2000 128
plan t when=broke buy=save often=rarely src=GG era=2003 conf=well id=p4-mp-gg-inf-save ref=GF-5264 name=GG save: sniper nest, hide in B
group 1 gun=save name=Mid rush to the sniper nest, then B
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160
stop 1450 1000 160 do=hold until=60
stop 1300 1225 160
stop 1800 1150 160
stop 1750 1750 160
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160 do=hold
post 450 2750 160
group 4 gun=save name=Spawn
stop -1450 300 -63
stop -700 300 0 do=hold
post -700 300 0
plan t deadline=85 src=TEC era=2003 conf=well id=p4-mp-tec-inf-t ref=GF-5266 name=TEC slow, timed rushes
group 2 job=bait name=Up banana
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=hold until=60
post 350 1700 120
group 2 for=bomb name=Halls, timed rush
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272 do=wait until=62
stop 1800 -400 272 throw=flash
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
group 1 name=Mid, timed rush
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=wait until=62 throw=flash
stop 1400 300 160
stop 1800 300 160
stop 2300 300 160
post 1800 300 160
plan t src=zEx era=2003 conf=well id=p4-mp-zex-inf-t ref=GF-5269 name=zEx halls and mid
finish name=zEx: hit the apartments site
finish name=zEx: pull out to banana
group 3 name=Halls, just above the stairs
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=hold until=50
post 1800 -400 272
group 2 name=Mid
stop -1450 300 -63
stop 900 570 96
stop 1400 600 160 do=hold until=50
post 1400 600 160
plan t often=never src=zEx era=2003 conf=well id=p4-mp-zex-inf-a ref=GF-5269 name=zEx: hit the apartments site
group 3 for=bomb name=Halls
stop 1800 -400 272 do=wait throw=flash
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
group 2 name=Mid
stop 1400 600 160 do=wait throw=flash
stop 1400 300 160
stop 1800 300 160
stop 2300 300 160
post 1800 300 160
plan t often=never src=zEx era=2003 conf=well id=p4-mp-zex-inf-b ref=GF-5269 name=zEx: pull out to banana
group 3 for=bomb name=Halls back to banana
stop 1800 -400 272
stop 1400 -420 272
stop 900 -450 112
stop 400 -100 74
stop 275 750 50
stop 150 1300 96
stop 350 1700 120 do=wait throw=flash
stop 650 2000 128
stop 450 2750 160
post 450 2750 160
post 300 3100 160
group 2 name=Mid to banana
stop 1400 600 160
stop 900 570 96
stop 275 750 50
stop 150 1300 96
stop 350 1700 120 do=wait throw=flash
stop 650 2000 128
stop 450 2750 160
post 650 2000 128
plan t often=rarely src=Team9 era=2003 conf=well id=p4-mp-t9-inf-t ref=GF-5271 name=Team9 mid then halls
group 1 for=lurk name=Vesslan: alone on banana
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=65
post 150 1300 96
group 2 for=bomb name=Mid pair (roof boost: holds alt mid)
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=wait until=50
stop 1400 600 160 throw=flash
stop 1400 300 160
stop 1800 300 160
stop 2300 300 160
post 2300 300 160
post 1800 300 160
group 2 name=Halls, second
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=hold until=53
stop 2035 -250 272 throw=flash
stop 2300 300 160
post 2035 -250 272
plan t often=rarely src=hs-play era=2008-2012 conf=inferred id=p3-inf-boost name=Window boost cover
group 1 for=awp gun=awp name=AWP: watches the blinds
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=hold until=55
stop 1400 300 160
post 1400 300 160
group 1 name=Pit: vs banana and center pushes
stop -1450 300 -63
stop 900 570 96 do=hold until=60
post 900 570 96
group 1 for=lurk name=Flank watch
stop -1450 300 -63
stop 275 750 50 do=hold until=65
post 275 750 50
group 2 for=bomb name=Window job (apartments)
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=55 throw=flash
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
plan ct src=GX era=2003 conf=well id=p4-mp-gx-inf-ct ref=GF-5263 name=GX primary heavy, AWP secondary
group 2 for=anchor name=Aihama Method: apartments site
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160 do=hold on=contact
post 2300 300 160
group 1 name=Kye: library
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160 do=hold on=contact
post 2250 1000 160
group 1 for=rotator name=Kim: swingman
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold on=contact
post 1800 1150 160
group 1 for=awp gun=awp name=Maldonado: AWP banana, flanks
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact
post 900 3200 160
plan ct src=TEC era=2003 conf=well id=p4-mp-tec-inf-ct ref=GF-5266 name=TEC AWP left mid, 2 right mid
group 1 for=awp gun=awp name=Stromberg: AWP left mid / sandpit
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold on=contact
post 1800 1150 160
group 1 name=Mudaly: right mid
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160 do=hold on=contact
post 1800 300 160
group 1 for=rotator name=J.Gilbert: right mid, rotates to halls
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160 do=hold until=40 on=contact
stop 2300 300 160
stop 2035 -250 272 do=hold on=contact
post 2035 -250 272
group 2 for=anchor name=Banana site
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 600 2450 176 do=hold on=contact throw=flash
post 450 2750 160
plan ct src=Team9 era=2003 conf=well id=p4-mp-t9-inf-ct ref=GF-5271 name=Team9 stop mid, sweep the sandpits
group 3 name=Stop the mid rush, then sweep
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160
stop 1450 1000 160 do=hold until=30 on=contact throw=he
stop 1800 1150 160
stop 2250 1000 160
stop 1800 300 160 do=hold on=contact
post 1800 300 160
post 2300 300 160
group 1 name=Halls
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160
stop 2035 -250 272 do=hold on=contact
post 2300 300 160
group 1 for=anchor need=1 name=Banana: one man
stop 2200 2450 80
stop 900 3200 160
stop 450 2750 160
stop 650 2000 128 do=hold on=contact
post 900 3200 160
plan t deadline=85 often=rarely src=compLexity era=2006 conf=well id=col06-inf-squeeze name=compLexity 4th round squeeze
group 2 job=flank name=Matt Tyler: mid, then CT spawn
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160
stop 1450 1000 160 do=hold until=50
stop 1300 1225 160
stop 1800 1150 160
stop 1750 1750 160
stop 2200 2450 80 do=hold
post 2200 2450 80
group 2 name=Corey Danny: slow banana, take B
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=55 throw=he
stop 650 2000 128 throw=smoke,flash,flash
stop 450 2750 160
post 450 2750 160
post 300 3100 160
group 1 for=bomb name=Derek: bomb, spots from banana
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=hold until=60
stop 650 2000 128
stop 450 2750 160
post 450 2750 160
plan t deadline=85 often=rarely src=compLexity era=2006 conf=well id=col06-inf-wrapa name=compLexity wrap around A
group 1 job=entry name=Corey: takes mid alone
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 throw=flash
stop 1450 1000 160
stop 1300 1225 160
stop 1800 1150 160
stop 1750 1750 160
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160
post 2500 1250 160
group 2 for=bomb name=Tyler Matt: under window, mid, wrap
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=wait until=45
stop 1400 600 160
stop 1450 1000 160
stop 1300 1225 160 throw=flash,flash
stop 1800 1150 160
stop 1750 1750 160
stop 2500 1250 160
stop 2300 300 160
post 2300 300 160
post 2250 1000 160
group 1 name=Justin: halls smoke, balcony flash
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=hold until=50 throw=smoke,flash,flash
stop 2035 -250 272
stop 2300 300 160
post 2035 -250 272
group 1 name=Danny: banana check, then mid
stop -1450 300 -63
stop 275 750 50 do=hold until=35 throw=flash
stop 900 570 96
stop 1400 600 160
stop 1450 1000 160
stop 1800 1150 160
stop 2250 1000 160
post 1800 1150 160
plan t deadline=85 often=rarely src=compLexity era=2006 conf=well id=col06-inf-fakewrapa name=compLexity fake wrap A, take B
group 2 name=Danny Matt: take B, smoke, hold
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=hold until=55 throw=smoke
stop 650 2000 128 throw=flash,flash
stop 450 2750 160
post 450 2750 160
post 300 3100 160
group 1 job=bait name=Corey: mid alone, the fake
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 throw=flash
stop 1450 1000 160 do=hold until=50
post 1450 1000 160
group 2 for=bomb name=Justin Tyler: fake, back to B
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=hold until=45 throw=flash
stop 900 570 96
stop 275 750 50
stop 150 1300 96
stop 350 1700 120 do=wait until=58
stop 650 2000 128
stop 450 2750 160
post 450 2750 160
post 900 3200 160
plan t deadline=82 often=rarely src=compLexity era=2006 conf=well id=col06-inf-fireworks name=compLexity fireworks
group 1 name=Danny: ladder, shutter flash, mid
stop -1450 300 -63
stop 275 750 50 do=hold until=30 throw=flash
stop 900 570 96
stop 1400 600 160 throw=flash
stop 1450 1000 160
post 1450 1000 160
group 2 for=bomb name=Justin Tyler: halls stairs, nades
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=50 throw=flash,smoke
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
group 1 name=Matt: nade over halls, box flash
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=hold until=50 throw=he,flash
stop 1800 300 160
stop 2300 300 160
post 1800 300 160
group 1 name=Corey: balcony flash, mid
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=wait until=50 throw=flash
stop 1400 300 160
stop 1800 300 160
stop 2300 300 160
post 2050 900 136
plan t deadline=82 often=rarely src=compLexity era=2006 conf=well id=col06-inf-pitsmokes name=compLexity pit smokes
group 2 for=bomb name=Tyler Justin: halls, nade the wall
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=wait until=55 throw=he,flash
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
group 2 name=Matt Corey: pit smokes
stop -1425 0 -32
stop 900 570 96
stop 1400 300 160 do=wait until=55 throw=smoke,smoke,flash
stop 1800 300 160
stop 2600 -300 102
stop 2300 300 160
post 2600 -300 102
post 1800 300 160
group 1 name=Danny: B flank, then mid
stop -1450 300 -63
stop 275 750 50 do=hold until=45
stop 900 570 96
stop 1400 600 160 do=wait until=55 throw=flash,smoke
stop 1450 1000 160
stop 1800 1150 160
post 1800 1150 160
plan t deadline=85 often=rarely src=compLexity era=2006 conf=well id=col06-inf-waitb name=compLexity wait for counters B
group 2 name=Corey Danny: banana, resmoke spawn
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=hold until=55 throw=smoke
stop 650 2000 128 throw=smoke,flash,flash
stop 450 2750 160
stop 300 3100 160
post 300 3100 160
post 900 3200 160
group 2 for=bomb name=Matt Tyler: wait for the counters
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=hold until=40
stop 350 1700 120 do=wait until=58 throw=smoke,flash
stop 650 2000 128
stop 450 2750 160
post 450 2750 160
group 1 name=Justin: right box, family box flash
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=hold until=55
stop 650 2000 128 throw=flash,flash
stop 600 2450 176
post 600 2450 176
plan t deadline=80 often=rarely src=compLexity era=2006 conf=well id=col06-inf-wrapb name=compLexity wrap around B
group 3 name=Corey Danny Matt: into B, back halls
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait throw=flash
stop 650 2000 128 throw=smoke,flash
stop 450 2750 160
stop 300 3100 160
stop 900 3200 160
post 900 3200 160
post 300 3100 160
group 2 for=bomb name=Derek Tyler: wall flashes, smoke
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait throw=flash,flash
stop 650 2000 128 throw=flash,flash
stop 600 2450 176 throw=smoke
stop 450 2750 160
post 450 2750 160
post 600 2450 176
plan t when=pistol often=rarely src=compLexity era=2006 conf=well id=col06-inf-tpistol1 name=compLexity pistol shutter flash B
group 1 job=entry name=Best spawn: shutter flash, push
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 throw=flash
stop 650 2000 128 do=hold until=30
post 650 2000 128
group 1 name=Justin: smoke right, flash, HE
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=wait until=30 throw=smoke
stop 650 2000 128 throw=flash,he
stop 450 2750 160
post 600 2450 176
group 3 for=bomb name=Rest: stay back, then run in
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96 do=wait until=30
stop 350 1700 120
stop 650 2000 128
stop 450 2750 160
stop 300 3100 160
post 450 2750 160
post 300 3100 160
plan t deadline=85 often=rarely src=compLexity era=2006 conf=well id=col06-inf-midfakeb name=compLexity mid fake to B
group 2 name=Matt Justin: mid fake flashes, B
stop -1425 0 -32
stop 900 570 96
stop 1400 600 160 do=hold until=50 throw=flash,smoke,flash
stop 900 570 96
stop 275 750 50
stop 150 1300 96
stop 350 1700 120 do=wait until=62
stop 650 2000 128
stop 450 2750 160
post 650 2000 128
group 1 name=Tyler: window room, pit, then B
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=hold until=50 throw=flash
stop 1400 -420 272
stop 900 -450 112
stop 400 -100 74
stop 275 750 50
stop 150 1300 96
stop 350 1700 120 do=wait until=62
stop 450 2750 160
post 600 2450 176
group 2 for=bomb name=Danny Corey: banana, the bomb
stop -1450 300 -63
stop 275 750 50
stop 150 1300 96 do=hold until=55
stop 350 1700 120 do=wait until=62 throw=flash
stop 650 2000 128
stop 450 2750 160
post 450 2750 160
post 300 3100 160
plan t when=pistol often=rarely src=compLexity era=2006 conf=well id=col06-inf-tpistol2 name=compLexity pistol fake B, mid
group 3 for=bomb name=Justin Matt Tyler: fake B, to mid
stop -1450 300 -63
stop 150 700 96
stop 150 1300 96
stop 350 1700 120 do=hold for=4 throw=flash
stop 150 1300 96
stop 275 750 50
stop 900 570 96
stop 1400 600 160
stop 1450 1000 160
stop 1800 1150 160
stop 2250 1000 160
stop 2300 300 160
post 2300 300 160
post 2250 1000 160
group 1 name=Danny: window room (apartments)
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=hold until=50
stop 2035 -250 272
stop 2300 300 160
post 2035 -250 272
group 1 for=lurk name=Corey: lurks the halls
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272 do=hold until=60
post 1400 -420 272
plan t when=pistol often=rarely src=compLexity era=2006 conf=well id=col06-inf-tpistol3 name=compLexity pistol ladder box
group 3 for=bomb name=Halls: watch the push-up
stop -1425 0 -32
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272
stop 1800 -400 272 do=hold until=50
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2035 -250 272
group 2 name=Leader Danny: ladder box, B, mid
stop -1450 300 -63
stop 275 750 50 do=hold until=30
stop 150 1300 96
stop 350 1700 120 do=hold until=40
stop 275 750 50
stop 900 570 96
stop 1400 600 160 throw=flash,flash
stop 1450 1000 160
stop 1800 1150 160
stop 2250 1000 160
stop 2300 300 160
post 2250 1000 160
plan ct when=pistol src=compLexity era=2006 conf=well id=col06-inf-ctpistol name=compLexity pistol triple boost left
group 3 name=Triple boost on the left
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold on=contact
post 1800 1150 160
group 1 for=anchor name=Danny: mid from spawn, helps B
stop 2200 2450 80 do=hold until=25 on=contact
stop 900 3200 160
stop 450 2750 160 do=hold on=contact
post 450 2750 160
group 1 name=tr1p: silenced USP under balcony
stop 2200 2450 80
stop 2500 1250 160
stop 2300 300 160
stop 2035 -250 272 do=hold on=contact
post 2300 300 160
plan ct when=broke buy=save src=compLexity era=2006 conf=well id=col06-inf-ctsave name=compLexity save: mid nade stacks
if contact at=450,2750,160 name=compLexity save: B nade trap
group 3 gun=save name=Right mid nade stack
stop 2200 2450 80
stop 2500 1250 160
stop 2250 1000 160
stop 1800 300 160 do=hold on=contact throw=he
post 1800 300 160
group 2 gun=save name=Left mid
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold on=contact throw=he
post 1800 1150 160
plan ct often=never src=compLexity era=2006 conf=well id=col06-inf-ctsave-b name=compLexity save: B nade trap
group 4 gun=save name=Under the ladder, nade before blast
stop 2200 2450 80
stop 900 3200 160 do=hold throw=he
post 900 3200 160
group 1 gun=save name=Peek from CT spawn
stop 2200 2450 80 do=hold on=contact
post 2200 2450 80
plan t deadline=58 src=demos-2008 era=all conf=well id=demo-inferno-1 name=Demo: banana take, B
group 4 for=bomb name=Banana
stop -1450 300 -63
stop -700 300 0
stop 150 700 96
stop 150 1300 96 do=wait until=28 throw=he,flash
stop 350 1700 120
stop 650 2000 128 throw=flash
stop 450 2750 160
post 450 2750 160
post 600 2450 176
post 300 3100 160
group 1 name=Apartments listen, then banana
stop -1425 0 -32
stop -700 300 0
stop 400 -100 74
stop 900 -450 112 do=hold until=20
stop 400 -100 74
stop 275 750 50
stop 150 1300 96 do=wait
stop 350 1700 120
stop 650 2000 128
stop 450 2750 160
post 650 2000 128
plan t deadline=58 src=demos-2008 era=all conf=well id=demo-inferno-2 name=Demo: apartments and mid, A
group 3 for=bomb name=Apartments
stop -1450 300 -63
stop -700 300 0
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272 do=wait until=36 throw=he
stop 1800 -400 272 throw=flash
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2600 -300 102
group 2 name=Mid
stop -1425 0 -32
stop -700 300 0
stop 900 570 96 do=wait until=36 throw=flash
stop 1400 600 160
stop 1400 300 160
stop 1800 300 160
post 1800 300 160
post 1400 300 160
plan t deadline=64 src=demos-2008 era=all conf=well id=demo-inferno-3 name=Demo: apartments show, banana
group 2 job=bait name=Apartments show, back to banana
stop -1425 0 -32
stop -700 300 0
stop 400 -100 74
stop 900 -450 112 throw=he
stop 1400 -420 272 do=hold until=26
stop 900 -450 112
stop 400 -100 74
stop 275 750 50
stop 150 1300 96 do=wait
stop 350 1700 120
stop 650 2000 128
post 650 2000 128
group 3 for=bomb name=Banana
stop -1450 300 -63
stop -700 300 0
stop 150 700 96
stop 150 1300 96 do=wait until=42 throw=flash
stop 350 1700 120
stop 650 2000 128 throw=flash
stop 450 2750 160
post 450 2750 160
post 300 3100 160
post 600 2450 176
plan t deadline=62 src=demos-2008 era=all conf=well id=demo-inferno-4 name=Demo: default, collapse banana
group 2 for=bomb name=Banana
stop -1450 300 -63
stop -700 300 0
stop 150 700 96
stop 150 1300 96 do=wait until=38 throw=flash
stop 350 1700 120
stop 650 2000 128 throw=flash
stop 450 2750 160
post 450 2750 160
post 600 2450 176
group 2 name=Mid, back to banana
stop -1425 0 -32
stop -700 300 0
stop 900 570 96 do=hold until=20
stop 275 750 50
stop 150 1300 96 do=wait until=38
stop 350 1700 120
stop 650 2000 128
stop 450 2750 160
post 300 3100 160
group 1 name=Apartments, back to banana
stop -1425 0 -32
stop -700 300 0
stop 400 -100 74
stop 900 -450 112 do=hold until=18
stop 400 -100 74
stop 275 750 50
stop 150 1300 96 do=wait
stop 350 1700 120
stop 650 2000 128
post 650 2000 128
plan t deadline=66 src=demos-2008 era=all conf=well id=demo-inferno-5 name=Demo: default, collapse A
group 2 job=bait name=Banana show, then mid
stop -1450 300 -63
stop -700 300 0
stop 150 700 96
stop 150 1300 96 do=hold until=24
stop 150 700 96
stop 900 570 96 do=wait until=46
stop 1400 600 160
stop 1400 300 160
stop 1800 300 160
post 1800 300 160
group 2 for=bomb name=Apartments
stop -1425 0 -32
stop -700 300 0
stop 400 -100 74
stop 900 -450 112
stop 1400 -420 272 do=wait until=46 throw=he
stop 1800 -400 272 throw=flash
stop 2035 -250 272
stop 2300 300 160
post 2300 300 160
post 2600 -300 102
group 1 name=Mid
stop -1425 0 -32
stop -700 300 0
stop 900 570 96 do=wait until=46 throw=flash
stop 1400 600 160
stop 1400 300 160
stop 2300 300 160
post 1400 300 160
plan ct src=demos-2008 era=all conf=well id=demo-inferno-c1 name=Demo 3-0-2
group 1 name=Banana top: HE down banana
stop 2200 2450 80
stop 600 2450 176
stop 650 2000 128 do=hold throw=he
post 650 2000 128
group 1 for=anchor name=B front
stop 2200 2450 80
stop 600 2450 176 do=hold on=contact throw=flash
post 450 2750 160
group 1 name=Left mid: smoke T mid
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold throw=smoke
post 1800 1150 160
group 1 name=A short
stop 2200 2450 80
stop 1750 1750 160
stop 2300 300 160
stop 1800 300 160 do=hold on=contact
post 1800 300 160
group 1 name=Pit: watch balcony
stop 2200 2450 80
stop 1750 1750 160
stop 2300 300 160
stop 2600 -300 102 do=hold on=contact throw=flash
post 2300 300 160
plan ct src=demos-2008 era=all conf=well id=demo-inferno-c2 name=Demo 3-1-1
group 1 for=anchor name=Banana top: HE down banana
stop 2200 2450 80
stop 600 2450 176
stop 650 2000 128 do=hold throw=he
post 600 2450 176
group 1 for=rotator name=Left mid: smoke T mid
stop 2200 2450 80
stop 1750 1750 160
stop 1800 1150 160 do=hold throw=smoke
post 1800 1150 160
group 1 name=A short
stop 2200 2450 80
stop 1750 1750 160
stop 2300 300 160
stop 1800 300 160 do=hold on=contact
post 1800 300 160
group 1 name=Pit: watch balcony
stop 2200 2450 80
stop 1750 1750 160
stop 2300 300 160
stop 2600 -300 102 do=hold on=contact throw=flash
post 2600 -300 102
group 1 name=A site
stop 2200 2450 80
stop 1750 1750 160
stop 2300 300 160 do=hold on=contact
post 2300 300 160
