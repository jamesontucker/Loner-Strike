lsp 1
book t mix
book t pistol name=Pistol fake inside, out ladder
book t pistol name=Pistol ivy rush
book t pistol name=VP pistol 3-1-1
book t won name=VP anti-eco
book t lost name=Force ivy
book t gun name=Default 2-1-2
book t gun name=Fake A to B
book t gun name=B execute
book t gun name=Mid rush
book t gun name=VP default A
book t gun name=VP inside fake 1-1-3
book t gun name=VP default 2-2-1
book t gun name=VP inside slow B
book t gun name=VP outside 1-2-2
book t gun name=fnatic 1-2-2 outside split
book t gun name=Hacker slow inner fake to outside
book t gun name=EG fast outside split
book t gun name=Eco rush ivy
book t last name=Default 2-1-2
book t pistol name=NiP pistol fast ladder
book t pistol name=fnatic pistol ivy
book t gun name=NiP 1 ivy 2 mid 2 ladder
book t gun name=SK 2-1-2 outside
book t gun name=mousesports fake outside to inner
book t gun name=fnatic 4 ivy 1 mid
book t gun name=NiP save 4-1 alley
book t gun name=3D 2-1-2
book t gun name=wNv save
book t gun name=SK save full alley
book t gun name=4K 2-1-2 outer plants
book t gun name=zEx inner hard
book t gun name=Demo: B down the stairs
book t gun name=Demo: B down the stairs
book t gun name=Demo: B down the stairs
book t gun name=Demo: ivy and T conn to A
book t gun name=Demo: ivy and T conn to A
book t gun name=Demo: default, collapse A
book t gun name=Demo: default, collapse A
book t gun name=Demo: default, collapse B
book t gun name=Demo: default, collapse B
book t gun name=Demo: ivy show, B
book t gun name=Rival 5 white halls inner
book t gun name=wNv inner rush
book t gun name=fnatic mid rush outer, then inner
book t gun name=Fake outer to inner via low ramp
book t gun name=fnatic 2 mid 3 inside fake
book t gun name=compLexity fake 3-1-1
book t gun name=compLexity NoA
book t gun name=SK inside, alley flank through CT spawn
book ct mix
book ct pistol name=CSS pistol 2 out 3 in
book ct pistol name=VP pistol 3 A 1 link 1 B
book ct won name=Anti-eco nade stack
book ct gun name=CSS setup A
book ct gun name=CSS setup B
book ct gun name=CSS setup C
book ct gun name=VP default 3-1-1
book ct gun name=VP default aggressive
book ct gun name=VP variant 1
book ct gun name=VP variant 2
book ct gun name=Pentagram 4-1 outside
book ct gun name=VP eco
book ct pistol name=NiP 1-4 pistol
book ct gun name=SK inner pair, bomb-train AWP
book ct gun name=fnatic fixed outside
book ct gun name=wNv spawn 4-1
book ct gun name=wNv eco all inner
book ct pistol name=fnatic 1-4 pistol
book ct gun name=wNv 3-2
book ct gun name=3D deagle save outer stack
book ct gun name=Team9 alley, two lower inner
book ct gun name=Demo 3-0-2
book ct gun name=Demo 3-1-1
plan t when=pistol often=often src=CSS era=all conf=well id=train-t1 name=Pistol fake inside, out ladder
group 2 for=bomb name=Bomb mid
stop -1760 1568 -224
stop -300 720 -224 do=hold until=30
stop 250 250 -224
stop 1050 -100 -224
post 1050 -100 -224
post 700 100 -224
group 2 name=Inside fake
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 throw=smoke,smoke
stop -898 -598 -80
stop -550 -395 16
stop -600 -425 -224
stop -450 -275 -224
stop 1050 -100 -224
post -450 -275 -224
group 1 name=Ladder room
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80 throw=smoke
stop -550 -395 16 do=hold
post -550 -395 16
plan t when=pistol src=CSS era=all conf=well id=train-t2 name=Pistol ivy rush
group 1 job=bait name=Mid distraction
stop -1760 1568 -224
stop -300 720 -224 throw=flash,smoke
stop 250 250 -224 do=hold
post 250 250 -224
group 4 for=bomb name=Ivy
stop -1700 1350 -224
stop 200 1550 -224
stop 1250 900 -224
stop 1000 450 -224 throw=flash
stop 1600 -250 -224
post 1600 -250 -224
post 1300 -160 -224
post 1000 450 -224
plan t deadline=55 src=CSS era=all conf=well id=train-t3 name=Default 2-1-2
group 2 name=Ivy
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=38 throw=smoke
stop 1000 450 -224
stop 1300 -160 -224
post 1000 450 -224
post 1600 -250 -224
group 1 name=Mid
stop -1700 1350 -224
stop -300 720 -224 do=wait until=35
stop 250 250 -224
stop 700 100 -224
post 700 100 -224
group 1 for=bomb name=Ladder
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16 do=wait until=32 throw=smoke
stop -600 -425 -224
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
group 1 name=Ladder room
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16 do=hold until=36
stop -600 -425 -224
post -550 -395 16
plan t deadline=58 src=CSS era=all conf=well id=train-t4 name=Fake A to B
group 1 for=awp gun=awp name=Ivy pick
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold until=30
post 1250 900 -224
group 1 job=bait name=Mid late fake
stop -1700 1350 -224
stop -300 720 -224 do=wait until=34 throw=smoke
stop 250 250 -224 throw=flash
post 250 250 -224
group 1 name=Ladder show
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 throw=smoke
stop -550 -395 16
stop -898 -598 -80
stop -388 -875 -324
stop 260 -1280 -360
post -388 -875 -324
group 2 for=bomb name=Bathroom
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144 do=wait until=38
stop 200 -1750 -106 throw=smoke
stop 260 -1280 -360
post 260 -1280 -360
post 200 -1750 -106
plan t deadline=52 src=CSS era=all conf=well id=train-t5 name=B execute
group 3 for=bomb name=Lower
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=wait until=32 throw=smoke,flash
stop 260 -1280 -360
post 260 -1280 -360
post 900 -1300 -360
group 1 name=Upper
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144
stop 200 -1750 -106 do=wait until=32 throw=smoke,flash
stop 260 -1280 -360
post 200 -1750 -106
group 1 for=lurk name=Ladder flank
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16 do=hold until=40
post -550 -395 16
plan t src=CSS era=all conf=well id=train-t6 name=Mid rush
group 4 for=bomb name=Mid
stop -1760 1568 -224
stop -300 720 -224 throw=smoke
stop 250 250 -224 throw=smoke
stop 700 100 -224
stop 1050 -100 -224
post 1050 -100 -224
post 700 100 -224
post 1300 -160 -224
group 1 name=Ivy
stop -1700 1350 -224
stop 200 1550 -224
stop 1250 900 -224
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
plan t when=pistol src=VP era=2007 conf=well id=train-t7 name=VP pistol 3-1-1
group 3 for=bomb name=Ivy
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224
stop 1000 450 -224 do=wait
stop 1600 -250 -224
post 1600 -250 -224
post 1300 -160 -224
group 1 name=Mid
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 throw=smoke,flash
stop 700 100 -224
post 700 100 -224
group 1 name=Ladder
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224
stop -450 -275 -224
post -450 -275 -224
plan t src=VP era=2007 conf=well id=train-t8 name=VP anti-eco
group 2 for=bomb name=Mid
stop -1760 1568 -224
stop -300 720 -224 throw=he
stop 250 250 -224 throw=he
stop 700 100 -224
stop 1050 -100 -224
post 1050 -100 -224
post 700 100 -224
group 1 name=Ladder down
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224
stop -450 -275 -224
post -450 -275 -224
group 1 name=Lower ledge watch
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=hold
post -388 -875 -324
group 1 name=Zone 8
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80 do=hold
post -898 -598 -80
plan t src=VP era=2007 conf=well id=train-t9 name=VP default A
group 2 for=bomb name=Mid rush
stop -1760 1568 -224
stop -300 720 -224 throw=he,flash
stop 250 250 -224
stop 700 100 -224
stop 1050 -100 -224
post -450 -275 -224
post 1050 -100 -224
group 2 name=Ladder
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 throw=he,flash
stop -450 -275 -224
stop 1300 -160 -224
post 1300 -160 -224
group 1 name=Zone 8 flank
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80 do=hold
post -898 -598 -80
plan t deadline=58 src=VP era=2007 conf=well id=train-t10 name=VP inside fake 1-1-3
group 1 name=Ivy hold
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold until=38 throw=smoke
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
group 1 name=Mid listen
stop -1700 1350 -224
stop -300 720 -224 do=hold until=38 throw=smoke
stop 250 250 -224
stop 700 100 -224
post 700 100 -224
group 3 for=bomb name=Corridor fake
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=wait until=28 throw=flash
stop -898 -598 -80
stop -550 -395 16
stop -600 -425 -224
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
post -450 -275 -224
plan t deadline=72 src=VP era=2007 conf=well id=train-t11 name=VP default 2-2-1
group 2 for=bomb name=Mid
stop -1760 1568 -224
stop -300 720 -224 do=wait until=50 throw=flash,smoke
stop 250 250 -224
stop 700 100 -224
stop 1050 -100 -224
post 1050 -100 -224
post 700 100 -224
group 1 name=Ladder side
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224
stop -450 -275 -224
stop 1300 -160 -224
post -450 -275 -224
group 1 name=Inside B check
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=hold
post -388 -875 -324
group 1 name=Inside
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16 do=hold
post -550 -395 16
plan t deadline=60 src=VP era=2007 conf=well id=train-t12 name=VP inside slow B
group 1 for=awp gun=awp name=Mid AWP
stop -1760 1568 -224
stop -300 720 -224 do=hold until=34
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144
stop 200 -1750 -106
post 200 -1750 -106
group 1 name=Ivy HE
stop -1700 1350 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold until=34 throw=he
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324
post -388 -875 -324
group 1 gun=awp name=Zone 9 AWP
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=hold until=34
stop -550 -395 16
stop -898 -598 -80
stop -388 -875 -324
post 900 -1300 -360
group 2 for=bomb name=Lower ledge
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=wait until=42 throw=smoke
stop 260 -1280 -360
post 260 -1280 -360
plan t deadline=75 src=VP era=2007 conf=well id=train-t13 name=VP outside 1-2-2
group 1 name=Ivy
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=50
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
group 2 for=bomb name=Mid
stop -1700 1350 -224
stop -300 720 -224 do=wait until=50
stop 250 250 -224
stop 700 100 -224
stop 1050 -100 -224
post 1050 -100 -224
post 700 100 -224
group 1 for=awp gun=awp name=Ladder AWP
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=hold until=50
stop -450 -275 -224
post -450 -275 -224
group 1 gun=awp name=Corridor AWP
stop -1700 1350 -224
stop -625 150 16 do=hold until=50
stop -550 -395 16
post -550 -395 16
plan t deadline=75 src=fnatic era=2007-2008 conf=well id=train-t14 ref=GF-PFP-41440 name=fnatic 1-2-2 outside split
group 1 move=walk name=DSN: alley
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=50
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
group 1 job=entry name=f0rest: mid entry
stop -1700 1350 -224
stop -300 720 -224 do=wait until=50 throw=flash,flash
stop 250 250 -224 throw=smoke
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
group 1 for=bomb name=ins: mid second, Z
stop -1700 1350 -224
stop -300 720 -224 do=wait until=50 throw=smoke,flash
stop 250 250 -224 throw=he
stop 700 100 -224
stop 1600 -250 -224
stop 1300 -160 -224
post 1300 -160 -224
post 1600 -250 -224
group 1 name=Archi: aggressive ladder
stop -1760 1568 -224
stop -625 150 16 throw=flash
stop -550 -395 16
stop -600 -425 -224 do=wait until=50 throw=smoke
stop -450 -275 -224
stop 1050 -100 -224
post -450 -275 -224
group 1 for=lurk name=cArn: ladder flank
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16 do=hold until=60 throw=smoke,flash
stop -600 -425 -224
stop -450 -275 -224
post -550 -395 16
plan t deadline=88 src=Hacker.GM era=2006 conf=well id=p4-train-hacker ref=GF-PFP-42648 often=rarely name=Hacker slow inner fake to outside
group 1 name=BB: ladder room, Z smoke
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16 do=hold until=62
stop -600 -425 -224 throw=smoke
stop -450 -275 -224
post -450 -275 -224
group 1 name=forever: sell lower
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80 throw=smoke,flash
stop -388 -875 -324 do=hold until=62
stop -898 -598 -80
stop -550 -395 16
stop -600 -425 -224
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
group 1 for=bomb name=ZY: bomb outside
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=wait until=62 throw=smoke,flash
stop -898 -598 -80
stop -550 -395 16
stop -600 -425 -224
stop -450 -275 -224
stop 250 250 -224
stop 700 100 -224 throw=flash,he
stop 1300 -160 -224
post 1300 -160 -224
group 1 for=awp gun=awp name=K1ngZ: AWP
stop -1700 1350 -224
stop -300 720 -224 do=hold until=30 throw=smoke
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=hold until=62
stop -898 -598 -80
stop -550 -395 16
stop -600 -425 -224
stop -450 -275 -224
post -450 -275 -224
group 1 job=bait name=baeseulki: alley fake, mid
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold until=50 throw=he,flash
stop 200 1550 -224
stop -300 720 -224
stop 250 250 -224
stop 700 100 -224
post 700 100 -224
plan t src=EG era=2008 conf=well id=p4-train-eg ref=GF-PFP-42982 name=EG fast outside split
group 2 job=entry name=Nepo- n0thing: ladder
stop -1760 1568 -224
stop -625 150 16 throw=flash
stop -550 -395 16
stop -600 -425 -224 throw=smoke,smoke,flash
stop -450 -275 -224 throw=he
stop 1050 -100 -224
post 700 100 -224
post 1050 -100 -224
group 2 name=chE stENo: mid
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 throw=smoke,smoke,flash
stop 700 100 -224 throw=flash,he
stop 1600 -250 -224
post 250 250 -224
post 1600 -250 -224
group 1 for=bomb name=NineSpot: bomb, alley
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224
stop 1000 450 -224 do=wait for=3
stop 1300 -160 -224
post 1300 -160 -224
plan t when=broke buy=save src=era era=all conf=well id=eco-t-eco name=Eco rush ivy
group 5 name=Ivy
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224
stop 1000 450 -224 do=wait throw=flash
stop 1600 -250 -224
post 1600 -250 -224
post 1300 -160 -224
plan t src=era era=all conf=well id=eco-t-antieco name=Anti-eco: start deep
group 2 for=bomb name=Mid
stop -1760 1568 -224
stop -300 720 -224 do=hold until=40
stop 250 250 -224
stop 1050 -100 -224
post 1050 -100 -224
group 2 name=Corridor
stop -1700 1350 -224
stop -625 150 16 do=hold until=40
stop -550 -395 16
stop -600 -425 -224
post -450 -275 -224
group 1 name=Ivy
stop -1760 1568 -224
stop 200 1550 -224 do=hold until=40
stop 1250 900 -224
post 1000 450 -224
plan t buy=force src=era era=all conf=well id=eco-lost-pistol name=Force ivy
group 4 for=bomb name=Ivy
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait throw=smoke
stop 1000 450 -224 throw=flash
stop 1600 -250 -224
post 1600 -250 -224
post 1300 -160 -224
group 1 name=Mid
stop -1700 1350 -224
stop -300 720 -224 do=hold until=35
post 250 250 -224
plan ct when=pistol often=often src=CSS era=all conf=well id=train-ct-csspistol name=CSS pistol 2 out 3 in
group 2 name=Outside
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224 do=hold on=contact
post 1600 -250 -224
group 1 name=Upper
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360
stop 200 -1750 -106 do=hold on=contact
post 1300 -925 -324
group 1 for=anchor name=Lower
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
group 1 name=HE on the train
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact throw=he
post 1600 -250 -224
plan ct when=pistol src=VP era=2007 conf=well id=train-ct-vppistol name=VP pistol 3 A 1 link 1 B
group 1 name=Zone 9 watch
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224 do=hold on=contact
post 1050 -100 -224
group 2 name=Ivy flashes
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact throw=flash
post 1600 -250 -224
group 1 name=Link mid
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact throw=flash
post 900 -600 -224
group 1 name=B upper ledge
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360
stop 200 -1750 -106 do=hold on=contact
post 1300 -925 -324
plan ct src=CSS era=all conf=well id=train-ct-cssA name=CSS setup A
group 1 for=anchor name=B
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
group 1 name=CT connector
stop 1750 -1400 -324
stop 1600 -850 -324 do=hold on=contact
post 1600 -850 -324
group 2 name=Ivy
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 1 name=Back of train
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224 do=hold on=contact
post 1300 -160 -224
plan ct src=CSS era=all conf=well id=train-ct-cssB name=CSS setup B
group 1 for=anchor name=B
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
group 1 name=CT connector
stop 1750 -1400 -324
stop 1600 -850 -324 do=hold on=contact
post 1600 -850 -324
group 1 name=Ivy
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact throw=smoke
post 1600 -250 -224
group 1 for=awp gun=awp name=Heaven
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224 do=hold on=contact
post 1600 -250 -224
group 1 name=Back of train
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1300 -160 -224 do=hold on=contact
post 1300 -160 -224
plan ct src=CSS era=all conf=well id=train-ct-cssC often=rarely name=CSS setup C
group 2 for=anchor name=B
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
post 900 -1300 -360
group 1 name=Ivy
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 1 name=Mid
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact
post 900 -600 -224
group 1 name=Ladder train
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224 do=hold on=contact
post 1050 -100 -224
plan ct src=VP era=2007 conf=well id=train-ct-vpd1 name=VP default 3-1-1
group 1 name=Mid flash
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact throw=flash
post 900 -600 -224
group 1 name=Ivy creep
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224
stop 1250 900 -224 do=hold until=30 on=contact
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 1 name=Ladder exit
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224 do=hold on=contact
post 1050 -100 -224
group 1 name=Upper ledge
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360
stop 200 -1750 -106 do=hold on=contact
post 1300 -925 -324
group 1 for=anchor name=Lower ledge
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 900 -1300 -360
plan ct src=VP era=2007 conf=well id=train-ct-vpd2 often=rarely name=VP default aggressive
group 2 name=Mid HEs
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact throw=he,flash
post 900 -600 -224
group 1 name=Ladder push
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224 throw=flash
stop -600 -425 -224 do=hold on=contact
post -450 -275 -224
group 1 for=awp gun=awp name=Ivy AWP
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 1 name=Upper ledge bait
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360
stop 200 -1750 -106 do=hold on=contact
post 1300 -925 -324
plan ct src=VP era=2007 conf=well id=train-ct-vpv1 often=rarely name=VP variant 1
group 1 name=Mid aggressive
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224
stop 250 250 -224 do=hold on=contact
post 700 100 -224
group 1 name=Corridor push
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360
stop -388 -875 -324 do=hold until=30 throw=he,flash
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
group 1 for=awp gun=awp name=Car 2 AWP
stop 1750 -1400 -324
stop 1300 -925 -324
stop 900 -1300 -360 do=hold on=contact
post 900 -1300 -360
group 1 name=Ivy
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 1 name=Back of train
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224 do=hold on=contact
post 1300 -160 -224
plan ct src=VP era=2007 conf=well id=train-ct-vpv2 often=rarely name=VP variant 2
group 1 name=Heaven
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224 do=hold on=contact
post 1600 -250 -224
group 1 for=anchor name=Lower ledge HE
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact throw=he
post 1300 -925 -324
group 1 name=Link mid
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact
post 900 -600 -224
group 1 name=Ivy
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1300 -160 -224
group 1 name=Ladder
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224 do=hold on=contact
post 1050 -100 -224
plan ct when=broke buy=save src=VP era=2007 conf=well id=train-ct-vpeco often=rarely name=VP eco
group 1 name=Car 4 link
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224 do=hold on=contact
post 1050 -100 -224
group 1 name=Car 6
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact
post 900 -600 -224
group 2 name=Ivy push
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224
stop 1250 900 -224 do=hold on=contact
post 1600 -250 -224
group 1 name=Lower ledge
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact throw=flash
post 1300 -925 -324
plan ct src=Pentagram era=2008 conf=well id=train-ct-pgs ref=GF-PFP-42240 often=often name=Pentagram 4-1 outside
group 1 for=awp gun=awp name=LUq: AWP alley
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 1 name=TaZ: ladder room, Z flash
stop 1750 -1400 -324
stop 1600 -850 -324 throw=flash
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224 do=hold on=contact
post -450 -275 -224
group 1 name=Neo: mid
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224 throw=he
stop 700 100 -224 do=hold on=contact throw=flash
post 900 -600 -224
group 1 name=Loord: outside support
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1300 -160 -224 do=hold on=contact throw=flash
post 1600 -250 -224
group 1 for=anchor need=1 job=alive name=kuben: inner alone
stop 1750 -1400 -324
stop 1600 -850 -324 throw=he
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact throw=flash
post 1600 -850 -324
plan ct src=era era=all conf=well id=eco-ct-antieco name=Anti-eco nade stack
group 2 name=Ivy HEs
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact throw=he
post 1600 -250 -224
group 2 name=Mid HEs
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact throw=he
post 900 -600 -224
group 1 name=B
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
plan t src=Rival era=2004 conf=well id=p5-train-rival ref=GF-5861 name=Rival fast 2-1-2
group 2 name=Alley
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=40
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
group 1 name=Mid
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=hold until=40 throw=flash
stop 700 100 -224
post 700 100 -224
group 2 for=bomb name=Ladder pair: smoke Z and the bomb train
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait until=40 throw=smoke,smoke
stop -450 -275 -224 throw=flash
stop 1050 -100 -224
post 1050 -100 -224
post 1300 -160 -224
plan t deadline=75 src=EG era=2004 conf=well id=p5-train-eg1 ref=GF-5870 name=EG 2-1-2 outside
group 1 for=awp gun=awp name=Lari: AWP mid
stop -1700 1350 -224
stop -300 720 -224 do=hold until=45
stop 250 250 -224
post 250 250 -224
group 2 job=bait name=Ladder fast, distract Z
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 throw=smoke
stop -450 -275 -224 do=hold until=45 throw=flash
stop 1050 -100 -224
post -450 -275 -224
group 2 move=walk for=bomb name=Alley slow with the bomb
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=45 throw=smoke,flash
stop 1000 450 -224
stop 1300 -160 -224
post 1300 -160 -224
post 1600 -250 -224
plan t src=EG era=2004 conf=well id=p5-train-eg2 ref=GF-5870 name=EG 1-4 mid
group 1 name=Alley
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold until=40
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
group 4 for=bomb name=Mid: smoke alley and 5 train, out left
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=wait until=40 throw=smoke,flash
stop 700 100 -224 throw=flash
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
post -450 -275 -224
post 700 100 -224
plan t deadline=55 often=often src=SK era=2004 conf=well id=p5-train-sk1 ref=GF-5914 name=SK 2-1-2 outside
group 2 for=bomb name=Alley pair, bomb
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=32 throw=smoke
stop 1000 450 -224
stop 1300 -160 -224
post 1300 -160 -224
post 1600 -250 -224
group 1 job=bait name=Mid distract
stop -1700 1350 -224
stop -300 720 -224 do=hold until=30 throw=flash
stop 250 250 -224
post 250 250 -224
group 2 name=White halls, drop the ladder fast
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait until=32 throw=smoke
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
plan t deadline=85 often=rarely src=SK era=2004 conf=well id=p5-train-sk2 ref=GF-5914 name=SK inside, alley flank through CT spawn
group 2 for=bomb name=White halls, bomb
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80 do=hold until=50
stop -388 -875 -324 do=wait until=58 throw=smoke,flash
stop 260 -1280 -360
post 260 -1280 -360
post 900 -1300 -360
group 1 name=Mid joins
stop -1700 1350 -224
stop -300 720 -224 do=hold until=40 throw=flash
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144
stop 200 -1750 -106 do=wait until=58
stop 260 -1280 -360
post 200 -1750 -106
group 2 job=flank name=Alley distract, through CT spawn
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold until=40 throw=flash
stop 1000 450 -224
stop 1600 -250 -224
stop 1600 -850 -324
stop 1750 -1400 -324
stop 1300 -925 -324 do=wait until=58
stop 260 -1280 -360
post 1300 -925 -324
plan t when=pistol src=3D era=2005 conf=well id=p5-train-3dp ref=GF-29834 name=3D pistol inner
group 1 job=bait name=Rambo: mid smoke
stop -1760 1568 -224
stop -300 720 -224 do=hold until=35 throw=smoke
stop 250 250 -224
post 250 250 -224
group 3 name=Rush the top
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144
stop 200 -1750 -106 throw=flash
stop 260 -1280 -360
post 200 -1750 -106
post 1300 -925 -324
group 1 for=bomb name=Drop with the bomb
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324
stop 260 -1280 -360
post 260 -1280 -360
plan t often=rarely src=3D era=2005 conf=well id=p5-train-3d5 ref=GF-29834 name=3D five alley
group 2 name=Smoke one side
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait throw=smoke,smoke
stop 1000 450 -224 do=hold for=4
post 1000 450 -224
group 3 for=bomb name=Go the other, front of the bomb train
stop -1700 1350 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait throw=flash
stop 1000 450 -224
stop 1300 -160 -224
stop 1050 -100 -224
post 1050 -100 -224
post 1300 -160 -224
plan t deadline=60 src=mousesports era=2005 conf=well id=p5-train-mouz1 ref=GF-30655 name=mousesports fake outside to inner
group 1 job=bait name=Mid
stop -1760 1568 -224
stop -300 720 -224 do=hold until=28 throw=smoke,flash
stop 250 250 -224
post 250 250 -224
group 3 for=bomb name=Ladder trio: fake outside, back to inner
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=hold until=30 throw=smoke,flash
stop -550 -395 16
stop -898 -598 -80
stop -388 -875 -324 do=wait until=40 throw=smoke
stop 260 -1280 -360
post 260 -1280 -360
post 900 -1300 -360
group 1 name=Inside upper
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144 do=hold until=36
stop 200 -1750 -106 do=wait until=40 throw=flash
stop 260 -1280 -360
post 200 -1750 -106
plan t src=mousesports era=2005 conf=well id=p5-train-mouz2 ref=GF-30655 name=mousesports fast outside
group 3 for=bomb name=Ladder
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait
stop -450 -275 -224 throw=he
stop 1050 -100 -224
post 1050 -100 -224
post -450 -275 -224
group 2 name=Mid: smoke and flash the bomb train
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=wait throw=smoke,flash
stop 700 100 -224 throw=flash
stop 1300 -160 -224
post 700 100 -224
post 1300 -160 -224
plan t deadline=72 src=WEW era=2005 conf=well id=p5-train-wew1 ref=GF-6171 name=WEW 2-2-1 timed nades
group 2 for=bomb name=Alley pair plants
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=45
stop 1000 450 -224
stop 1300 -160 -224
post 1300 -160 -224
post 1600 -250 -224
group 2 name=Mid nades
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=wait until=45 throw=smoke,flash
stop 700 100 -224
post 700 100 -224
group 1 name=Ladder nades
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait until=45 throw=smoke,flash
stop -450 -275 -224
post -450 -275 -224
plan t when=pistol src=fnatic era=2006 conf=well id=p5-train-fnp ref=GF-33376 name=fnatic pistol ivy
group 1 name=f0rest: USP mid, flash on signal
stop -1700 1350 -224
stop -300 720 -224 do=hold until=35
stop 250 250 -224 throw=flash
stop 700 100 -224
post 700 100 -224
group 4 move=walk for=bomb name=Walk to ivy, rush out, turn left
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=35
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
post 1300 -160 -224
plan t deadline=75 src=fnatic era=2006 conf=well id=p5-train-fn1 ref=GF-33376 name=fnatic pick default
group 2 job=entry name=Archi Tentpole: mid rush with flashes
stop -1700 1350 -224
stop -300 720 -224 throw=flash
stop 250 250 -224 throw=flash
stop 700 100 -224 do=hold until=45
stop -450 -275 -224
post 700 100 -224
group 1 name=f0rest: ivy rush, hold it
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 throw=flash
stop 1000 450 -224 do=hold until=50
post 1000 450 -224
group 1 name=dsn: ladder fast, electric box
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224
stop -450 -275 -224 do=hold until=50
stop 1050 -100 -224
post 1050 -100 -224
group 1 for=bomb name=cArn: flank, then plants
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16 do=hold until=50
stop -600 -425 -224
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
plan t src=fnatic era=2006 conf=well id=p5-train-fn2 ref=GF-33376 deadline=55 name=fnatic 4 ivy 1 mid
group 1 name=Mid: flash the ivy exit, harass Z
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=wait until=32 throw=flash
stop 700 100 -224 do=hold
post 700 100 -224
group 4 for=bomb name=Ivy: smoke right, go left, back of train
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=32 throw=smoke,flash
stop 1000 450 -224
stop 1600 -250 -224
stop 1300 -160 -224
post 1600 -250 -224
post 1600 -850 -324
post 1300 -160 -224
plan t when=pistol src=NiP era=2006 conf=well id=p5-train-nipp ref=GF-33563 name=NiP pistol fast ladder
group 2 name=RobbaN walle: flash ivy and the trains
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 throw=flash,flash
stop 700 100 -224 throw=flash
post 700 100 -224
group 3 for=bomb name=Ladder room rush, split
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait throw=flash
stop -450 -275 -224
stop 1050 -100 -224
stop 1300 -160 -224
post 1300 -160 -224
post 1050 -100 -224
post 1600 -250 -224
plan t when=broke buy=save src=NiP era=2006 conf=well id=p5-train-nipsave ref=GF-33563 name=NiP save 4-1 alley
group 1 name=Richest: two flashes on ivy from mid
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 throw=flash,flash
stop 700 100 -224
post 700 100 -224
group 4 for=bomb name=Alley rush
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
post 1300 -160 -224
plan t often=normal src=NiP era=2006 conf=well id=p5-train-nip1 ref=GF-33563 name=NiP 1 ivy 2 mid 2 ladder
group 2 job=entry name=RobbaN zet: mid, smoke the 5 train
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 throw=smoke,flash
stop 700 100 -224 throw=flash
stop -450 -275 -224
post 700 100 -224
post -450 -275 -224
group 2 for=bomb name=walle ins: ladder, smoke Z, plant front
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 throw=smoke
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
post 1300 -160 -224
group 1 job=bait name=HeatoN: ivy with full nades
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold until=40 throw=smoke,flash,he
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
plan t src=NiP era=2006 conf=well id=p5-train-nip2 ref=GF-33563 name=NiP 2 ivy 1 mid 2 ladder
group 2 name=Ivy: smoke and flash both sides
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait throw=smoke,flash
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
group 1 name=Mid: shoot CTs looking at ivy
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=hold until=40
stop 700 100 -224
post 700 100 -224
group 2 for=bomb name=Ladder
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait throw=smoke
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
post 1300 -160 -224
plan t when=pistol src=wNv era=2006 conf=well id=p5-train-wnvp ref=GF-34888 name=wNv pistol 3-1-1
group 1 job=bait name=Sakula: harass from the 5 train
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=hold until=40
post 250 250 -224
group 1 name=Jungle: fake inner, down the ladder
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80 do=hold for=5
stop -550 -395 16
stop -600 -425 -224 throw=smoke
stop -450 -275 -224
post -450 -275 -224
group 3 for=bomb name=Alley rush
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=30
stop 1000 450 -224
stop 1600 -250 -224
stop 1300 -160 -224
post 1600 -250 -224
post 1300 -160 -224
plan t deadline=85 src=wNv era=2006 conf=well id=p5-train-wnv1 ref=GF-34888 name=wNv pick and regroup
group 1 for=awp gun=awp name=Jungle: AWP pick over alley
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold until=40
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224
stop -450 -275 -224
post -450 -275 -224
group 2 for=bomb name=Inner, sell a fake
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=hold until=50 throw=smoke
stop -898 -598 -80
stop -550 -395 16
stop -600 -425 -224 do=wait until=60
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
post 1300 -160 -224
group 1 name=Sakula: to the tower
stop -1700 1350 -224
stop -300 720 -224 do=hold until=55
stop 250 250 -224
stop 700 100 -224
post 700 100 -224
group 1 for=lurk name=tK: ladder room flank
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16 do=hold until=65
post -550 -395 16
plan t src=wNv era=2006 conf=well id=p5-train-wnv2 ref=GF-34888 name=wNv inner rush
group 3 for=bomb name=Low ramp
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=wait throw=smoke,flash
stop 260 -1280 -360
post 260 -1280 -360
post 900 -1300 -360
group 1 name=Upper
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144
stop 200 -1750 -106 do=wait throw=flash
stop 260 -1280 -360
post 200 -1750 -106
group 1 for=lurk name=Jungle: nades mid, watch the flank
stop -1700 1350 -224
stop -300 720 -224 throw=smoke,flash
stop -625 150 16
stop -550 -395 16 do=hold
post -550 -395 16
plan t deadline=82 src=GotFrag-Midway era=2004 conf=common id=p5-train-fake ref=GF-5621 name=Fake outer to inner via low ramp
group 2 job=bait name=Alley: smoke and flash outer
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold until=45 throw=smoke,flash
post 1250 900 -224
group 1 name=Ladder: show outer, back up
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=hold until=45 throw=smoke
stop -550 -395 16
stop -898 -598 -80
stop -388 -875 -324 do=wait until=55
stop 260 -1280 -360
post 900 -1300 -360
group 2 for=bomb name=White halls: two low-ramp smokes, plant
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80 do=hold until=45
stop -388 -875 -324 do=wait until=55 throw=smoke,smoke
stop 260 -1280 -360
post 900 -1300 -360
post 1300 -925 -324
plan ct when=pistol src=Rival era=2004 conf=well id=p5-train-rivalct1 ref=GF-5861 name=Rival pistol overload
group 2 name=Bomb train: watch the ladder room
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1300 -160 -224 do=hold on=contact
post 1300 -160 -224
group 2 for=rotator name=CT spawn ramp: alley route, rotate inner
stop 1750 -1400 -324
stop 1300 -925 -324 do=hold on=contact
post 260 -1280 -360
group 1 for=anchor name=Low ramp spotter
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
plan ct src=Rival era=2004 conf=well id=p5-train-rivalct2 ref=GF-5861 name=Rival gun
group 1 name=hanes: ladder room from Z, smoke mid
stop 1750 -1400 -324
stop 1600 -850 -324 throw=smoke,flash
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224 do=hold on=contact
post 1050 -100 -224
group 1 name=exodus: alley, deep flashes
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact throw=flash,flash
post 1600 -250 -224
group 1 name=masternook: mid aggressive
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 throw=flash
stop 250 250 -224 do=hold on=contact
post 700 100 -224
group 2 for=anchor name=medias ph33r: inner AWP, low ramp
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 900 -1300 -360
plan ct src=EG era=2004 conf=well id=p5-train-egct ref=GF-5870 name=EG inner AWP, colts outside
group 2 for=awp name=Lari Bechdholt: inner AWP, upper hall
stop 1750 -1400 -324
stop 1600 -850 -324 do=hold until=15
stop 1300 -925 -324
stop 260 -1280 -360
stop 200 -1750 -106 do=hold on=contact
post 1300 -925 -324
group 1 name=Tyndale: ladder room from the bomb train
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1300 -160 -224
stop 1050 -100 -224 do=hold on=contact
post 1300 -160 -224
group 1 name=Kolach: mid colt, flash
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact throw=flash
post 900 -600 -224
group 1 name=Stevenson: alley
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
plan ct src=SK era=2004 conf=well id=p5-train-skct ref=GF-5914 often=often name=SK inner pair, bomb-train AWP
group 2 for=anchor name=Ahl Fisker: Z spot, back to the low ramp
stop 1750 -1400 -324
stop 1600 -850 -324 do=hold until=15 on=contact
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
post 200 -1750 -106
group 1 for=awp gun=awp name=SpawN: AWP on the ladder train
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1300 -160 -224 do=hold on=contact
post 1300 -160 -224
group 1 name=Heaton: alley right side
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact throw=flash
post 1600 -250 -224
group 1 name=Potti: mid creative
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact
post 900 -600 -224
plan ct src=3D era=2005 conf=well id=p5-train-3dct ref=GF-29834 name=3D gun
group 1 name=Volcano: mid and ladder room
stop 1750 -1400 -324
stop 1600 -850 -324 throw=smoke
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224 do=hold on=contact
post 1050 -100 -224
group 1 for=awp name=shaG: mid, up the big ladder
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact
post 900 -600 -224
group 1 name=Dominator: alley
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 2 for=anchor name=Rambo Method: Z check, low ramp angle
stop 1750 -1400 -324
stop 1600 -850 -324 do=hold until=15 on=contact
stop 1300 -925 -324
stop 260 -1280 -360
stop -388 -875 -324 do=hold on=contact
post 260 -1280 -360
plan ct src=mousesports era=2005 conf=well id=p5-train-mouzct ref=GF-30655 name=mousesports fixed roles
group 2 for=anchor name=Papst Blizzard: inner top and lower
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360
stop 200 -1750 -106 do=hold on=contact
post 1300 -925 -324
group 1 name=Neo: ladder room from the bomb train
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1300 -160 -224
stop 1050 -100 -224 do=hold on=contact
post 1300 -160 -224
group 1 name=Roman: alley right
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 1 name=Gore: mid, new spot each round
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact
post 900 -600 -224
plan ct src=WEW era=2005 conf=well id=p5-train-wewct ref=GF-6171 name=WEW lone inner AWP
group 1 for=awp gun=awp need=1 name=Dias: low ramp AWP
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
group 1 for=rotator name=Wilson: inner colt, floater
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360
stop 200 -1750 -106 do=hold on=contact
post 1300 -925 -324
group 2 name=Loh Habibi: alley and back of outer
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1300 -160 -224
group 1 name=Jout: aggressive outside colt
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224
stop 250 250 -224 do=hold on=contact
post 700 100 -224
plan ct src=fnatic era=2006 conf=well id=p5-train-fnct ref=GF-33376 name=fnatic fixed outside
group 1 name=dsn: bomb train, ladder train
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1300 -160 -224 do=hold on=contact
post 1300 -160 -224
group 1 name=Tentpole: mid flashes, smoke ivy
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224 throw=flash
stop 700 100 -224 do=hold on=contact throw=flash,smoke
post 900 -600 -224
group 1 name=Archi: ivy
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 2 for=anchor name=f0rest cArn: inner stack, HE on contact
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact throw=he
post 1300 -925 -324
post 200 -1750 -106
plan ct when=pistol src=NiP era=2006 conf=well id=p5-train-nipct1 ref=GF-33563 name=NiP 1-4 pistol
group 1 for=anchor need=1 name=HeatoN: inner alone
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
group 2 name=zet ins: out of Z to the ladder room
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224 do=hold on=contact
post 1050 -100 -224
group 1 name=RobbaN: mid spot
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224 do=hold on=contact
post 700 100 -224
group 1 name=walle: alley
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
plan ct often=rarely src=NiP era=2006 conf=well id=p5-train-nipct2 ref=GF-33563 name=NiP ivy stack
group 3 name=Ivy stack, then normal spots
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold until=30 on=contact throw=flash,he
stop 1600 -250 -224 do=hold on=contact
post 1600 -250 -224
post 1300 -160 -224
group 1 for=anchor name=HeatoN: Z support, back inner
stop 1750 -1400 -324
stop 1600 -850 -324 do=hold until=25 on=contact
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
group 1 name=Inner upper
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360
stop 200 -1750 -106 do=hold on=contact
post 1300 -925 -324
plan ct src=wNv era=2006 conf=well id=p5-train-wnvct ref=GF-34888 often=often name=wNv spawn 4-1
group 2 name=Best spawns: connector to the ladder
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224 do=hold on=contact
post 1050 -100 -224
group 1 name=3rd spawn: 5 lane watching mid
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact
post 900 -600 -224
group 1 name=Last spawn: alley
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 1 for=anchor need=1 name=mikk: under the pop-dog train
stop 1750 -1400 -324
stop 1300 -925 -324
stop 900 -1300 -360 do=hold on=contact
post 1300 -925 -324
plan ct when=broke buy=save src=wNv era=2006 conf=well id=p5-train-wnveco ref=GF-34888 often=rarely name=wNv eco all inner
group 1 gun=save name=tK: stall in the connector
stop 1750 -1400 -324
stop 1600 -850 -324 do=hold on=contact
post 1600 -850 -324
group 4 gun=save name=Inner
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
post 900 -1300 -360
plan t src=NiP era=2006 conf=well id=p5-train-nip311 ref=GF-33563 name=NiP 3 ivy 1 mid 1 white walls
group 3 for=bomb name=Ivy, methodical
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=50 throw=smoke,flash
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
post 1300 -160 -224
group 1 name=Mid
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=hold until=50
stop 700 100 -224
post 700 100 -224
group 1 for=lurk name=White walls flank
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80 do=hold until=60
post -898 -598 -80
plan t src=Rival era=2004 conf=well id=p5-train-rival-in ref=GF-5861 name=Rival 5 white halls inner
group 3 for=bomb name=Low ramp, deep oversmoke
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=wait throw=smoke,smoke
stop 260 -1280 -360
post 260 -1280 -360
post 900 -1300 -360
group 2 name=Top, smokes into the site
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144
stop 200 -1750 -106 do=wait throw=smoke,flash
stop 260 -1280 -360
post 200 -1750 -106
plan t src=EG era=2004 conf=well id=p5-train-eg23 ref=GF-5870 name=EG 2-3 ladder rush
group 2 name=Mid: smoke Z and the 5 train
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=wait throw=smoke,flash
stop 700 100 -224
post 700 100 -224
group 3 for=bomb name=Ladder rush, HEs off the ladder train
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait throw=he,he
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
post 1300 -160 -224
plan t when=broke buy=save src=SK era=2004 conf=well id=p5-train-sksave ref=GF-5914 name=SK save full alley
group 5 for=bomb name=Alley rush
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224
stop 1000 450 -224 do=wait throw=flash
stop 1300 -160 -224
post 1300 -160 -224
post 1600 -250 -224
plan t src=3D era=2005 conf=well id=p5-train-3d212 ref=GF-29834 name=3D 2-1-2
group 2 for=bomb name=Alley: smoke one side, go the other
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=45 throw=smoke
stop 1000 450 -224
stop 1300 -160 -224
post 1300 -160 -224
post 1600 -250 -224
group 1 name=Mid: smokes and flashes to the alley
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=wait until=45 throw=smoke,flash
stop 700 100 -224
post 700 100 -224
group 2 for=awp name=Ladder pair: smoke the bomb train
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait until=45 throw=smoke
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
plan t src=3D era=2005 conf=well id=p5-train-3d32 ref=GF-29834 name=3D 3-2
group 3 for=bomb name=Mid
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=wait throw=smoke,flash
stop 700 100 -224
stop 1050 -100 -224
post 1050 -100 -224
post 700 100 -224
group 2 name=Ladder
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait
stop -450 -275 -224
stop 1050 -100 -224
post -450 -275 -224
plan t src=3D era=2005 conf=well id=p5-train-3d14 ref=GF-29834 name=3D 1-4 ladder
group 1 name=Mid: smoke the Z hall
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=hold until=40 throw=smoke
stop 700 100 -224
post 700 100 -224
group 4 for=bomb name=Ladder
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait until=40 throw=flash
stop -450 -275 -224
stop 1050 -100 -224
stop 1300 -160 -224
post 1300 -160 -224
post 1050 -100 -224
plan t src=3D era=2005 conf=well id=p5-train-3d221 ref=GF-29834 name=3D 2-2-1
group 2 name=Alley
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=45 throw=smoke
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
group 2 for=bomb name=Mid
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=wait until=45 throw=flash
stop 700 100 -224
stop 1050 -100 -224
post 1050 -100 -224
group 1 name=Ladder
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait until=45
stop -450 -275 -224
post -450 -275 -224
plan t src=WEW era=2005 conf=well id=p5-train-wewfake ref=GF-6171 name=WEW fake inner, alley to outer
group 3 job=bait name=Distract inner
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=hold until=50 throw=smoke,flash
post -388 -875 -324
group 2 for=bomb name=Alley pair into outer
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=50
stop 1000 450 -224
stop 1300 -160 -224
post 1300 -160 -224
post 1600 -250 -224
plan t src=WEW era=2005 conf=well id=p5-train-wew41 ref=GF-6171 name=WEW 4-1 ladder room watch
group 1 for=lurk name=Ladder room: watch the inner rotation
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16 do=hold
post -550 -395 16
group 4 for=bomb name=Outer
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait throw=smoke,flash
stop 1000 450 -224
stop 1300 -160 -224
post 1300 -160 -224
post 1600 -250 -224
plan t src=fnatic era=2006 conf=well id=p5-train-fn23 ref=GF-33376 name=fnatic 2 mid 3 inside fake
group 2 job=bait name=Best mid spawns: rush mid
stop -1700 1350 -224
stop -300 720 -224 throw=flash
stop 250 250 -224 do=hold until=50 throw=flash
post 250 250 -224
group 2 for=bomb name=White walls: low ramp smokes and HEs
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80 do=wait until=50
stop -388 -875 -324 throw=smoke,he
stop 260 -1280 -360
post 260 -1280 -360
post 900 -1300 -360
group 1 name=Flank the top
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144 do=wait until=50
stop 200 -1750 -106
stop 260 -1280 -360
post 200 -1750 -106
plan t when=broke buy=save src=wNv era=2006 conf=well id=p5-train-wnvsave ref=GF-34888 name=wNv save
group 1 name=Jungle: distract inner, out the ladder
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80 do=hold for=5
stop -550 -395 16
stop -600 -425 -224
stop -450 -275 -224
post -450 -275 -224
group 1 job=bait name=Sakula: show mid
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=hold until=40
post 250 250 -224
group 3 move=walk for=bomb name=Slow alley
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=40
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
post 1300 -160 -224
plan t src=wNv era=2006 conf=well id=p5-train-wnvae ref=GF-34888 name=wNv anti-eco passive
group 1 name=Jungle: spots mid
stop -1700 1350 -224
stop -300 720 -224 do=hold until=45
stop 250 250 -224
post 250 250 -224
group 1 for=lurk name=mikk: inner flank
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80 do=hold until=60
post -898 -598 -80
group 3 move=walk for=bomb name=Slow alley
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=45
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
post 1300 -160 -224
plan t src=wNv era=2006 conf=well id=p5-train-wnv32 ref=GF-34888 name=wNv fast 3-2
group 2 for=bomb name=Ladder
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
group 3 name=Mid, waits for the ladder pair
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=wait throw=smoke,flash
stop 700 100 -224
stop 1050 -100 -224
post 700 100 -224
post 1300 -160 -224
plan t src=wNv era=2006 conf=well id=p5-train-wnvpick ref=GF-34888 name=wNv triple mid pick
group 3 for=bomb name=Triple stack mid, pick the 5 train
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=hold until=45
stop 700 100 -224
stop 1050 -100 -224
post 1050 -100 -224
post 700 100 -224
group 1 name=Sakula: alley distract, pinch
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold until=45
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
group 1 for=lurk name=tK: watches inner
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80 do=hold until=60
post -898 -598 -80
plan t src=fnatic era=2006 conf=well id=p6-train-fn3d name=fnatic mid rush outer, then inner
group 3 name=Mid rush outer
stop -1700 1350 -224
stop -300 720 -224 throw=smoke
stop 250 250 -224 throw=flash
stop 700 100 -224 do=hold until=45
stop -450 -275 -224
stop -600 -425 -224
stop -550 -395 16
stop -898 -598 -80
stop -388 -875 -324
stop 260 -1280 -360
post 900 -1300 -360
group 2 for=bomb name=Inner when its CT pushed up
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80 do=hold until=45
stop -388 -875 -324 do=wait throw=flash
stop 260 -1280 -360
post 260 -1280 -360
plan t src=3D era=2006 conf=well id=p6-train-3djmc name=3D 3 alley 2 leak
group 3 for=bomb name=Alley
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=45 throw=smoke
stop 1000 450 -224
stop 1300 -160 -224
post 1300 -160 -224
post 1600 -250 -224
group 1 name=Leak out mid
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=wait until=45
stop 700 100 -224
post 700 100 -224
group 1 name=Leak out the ladder
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait until=45
stop -450 -275 -224
post -450 -275 -224
plan ct when=pistol src=3D era=2005 conf=well id=p5-train-3dctp ref=GF-29834 name=3D pistol: Z hall pair, solo inner
group 2 name=Z hall, one falls back inner
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224 do=hold until=20 on=contact
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
group 1 name=shaG: bomb train on the ladder
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1300 -160 -224
stop 1050 -100 -224 do=hold on=contact
post 1300 -160 -224
group 1 name=Dominator: alley
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 1 for=anchor name=Method: solo inner top ramp
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360
stop 200 -1750 -106 do=hold on=contact
post 1300 -925 -324
plan ct when=pistol src=mousesports era=2005 conf=well id=p5-train-mouzctp ref=GF-30655 name=mousesports pistol pushes
group 2 for=anchor name=Push the top of inner, fall back
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360
stop 200 -1750 -106
stop -900 -1300 -144 do=hold until=25 on=contact
stop 200 -1750 -106 do=hold on=contact
post 1300 -925 -324
group 2 name=Push the ladder room
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224 do=hold until=30 on=contact
stop 700 100 -224 do=hold on=contact
post 900 -600 -224
group 1 name=Alley right
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
plan ct when=broke buy=save src=wNv era=2006 conf=well id=p5-train-wnveco2 ref=GF-34888 name=wNv eco: scout outside, then inner
group 3 gun=save name=Scout outside, then inner
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold until=25 on=contact
stop 1600 -250 -224
stop 1600 -850 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
group 2 gun=save for=anchor name=Inner
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 900 -1300 -360
plan ct src=wNv era=2006 conf=well id=p5-train-wnvae-ct ref=GF-34888 name=wNv anti-eco 4-1
group 1 for=anchor name=mikk: inner
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
group 1 name=Jungle: close on the ladder
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224
stop -600 -425 -224 do=hold on=contact
post -450 -275 -224
group 1 name=Alley
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 2 name=Mid crossfire
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact throw=he
post 900 -600 -224
plan ct often=rarely src=wNv era=2006 conf=well id=p5-train-wnvstack ref=GF-34888 name=wNv inner stack
group 3 name=Rotate in
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224 do=hold until=30 on=contact
stop 1600 -850 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
group 1 for=anchor name=mikk: spots upper
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360
stop 200 -1750 -106 do=hold on=contact
post 1300 -925 -324
group 1 name=Sakula: alone outside
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224 do=hold on=contact
post 1300 -160 -224
plan ct src=wNv era=2006 conf=well id=p5-train-wnv32ct ref=GF-34888 name=wNv 3-2
group 2 for=anchor name=mikk Jungle: inner
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
group 1 name=alex: alley
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 1 name=Sakula: connector
stop 1750 -1400 -324
stop 1600 -850 -324 do=hold on=contact
post 1600 -850 -324
group 1 name=tK: mid from the back of alley
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1300 -160 -224 do=hold on=contact
post 1300 -160 -224
plan ct when=broke buy=save src=3D era=2006 conf=well id=p6-train-3deco often=rarely name=3D deagle save outer stack
group 4 gun=save name=Outer stack
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1300 -160 -224 do=hold on=contact
post 1300 -160 -224
group 1 gun=save name=Inner
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
plan ct when=pistol src=fnatic era=2006 conf=well id=p5-train-fnctp ref=GF-33376 name=fnatic 1-4 pistol
group 1 for=anchor need=1 name=cArn: inner alone
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
group 1 name=f0rest: mid from Z
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224 do=hold on=contact
post 900 -600 -224
group 1 name=Archi: near the 6 train
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact
post 700 100 -224
group 2 name=dsn Tentpole: bomb train, ladder train
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1300 -160 -224
stop 1050 -100 -224 do=hold on=contact
post 1300 -160 -224
plan t when=pistol src=GG era=2003 conf=well id=p4-mp-gg-train-t ref=GF-5264 name=GG pistol inner to the ladder
group 4 for=bomb name=Rush inner, push to the ladder
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 throw=flash
stop 260 -1280 -360
stop 1300 -925 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224
post 260 -1280 -360
post 900 -1300 -360
group 1 name=Holds outer
stop -1700 1350 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold
stop 1000 450 -224
post 1000 450 -224
plan t src=GG era=2003 conf=well id=p4-mp-gg-train-t2 ref=GF-5264 name=GG mid ladder fake, alley rush
group 1 job=bait name=Mid: fakes up the ladder
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=hold for=6 throw=flash
stop 700 100 -224
post 700 100 -224
group 4 for=bomb name=Alley rush
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224
stop 1000 450 -224 throw=flash
stop 1300 -160 -224
post 1300 -160 -224
post 1600 -250 -224
plan t often=rarely src=4Kings era=2003 conf=well id=p4-mp-4k-train-t ref=GF-5267 name=4K 2-1-2 outer plants
group 1 name=Mangiacapra: mid
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=wait until=45 throw=flash
stop 700 100 -224
post 700 100 -224
group 2 for=bomb name=Alley
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=45 throw=smoke
stop 1000 450 -224
stop 1300 -160 -224
post 1300 -160 -224
post 1600 -250 -224
group 1 name=Ladder
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait until=45
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
group 1 for=lurk name=Migotti: flank from inner
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80 do=hold until=65
post -898 -598 -80
plan t src=zEx era=2003 conf=well id=p4-mp-zex-train-t ref=GF-5269 name=zEx inner hard
group 3 for=bomb name=Low ramp
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 throw=flash,smoke
stop 260 -1280 -360
post 260 -1280 -360
post 900 -1300 -360
group 2 name=Top
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144
stop 200 -1750 -106 throw=flash
stop 260 -1280 -360
post 200 -1750 -106
plan t src=zEx era=2003 conf=well id=p4-mp-zex-train-t2 ref=GF-5269 name=zEx mid rush
group 5 for=bomb name=Mid rush
stop -1700 1350 -224
stop -300 720 -224 throw=smoke
stop 250 250 -224 throw=flash,flash
stop 700 100 -224
stop 1050 -100 -224
post 1050 -100 -224
post 700 100 -224
post 1300 -160 -224
plan t when=pistol often=rarely src=zEx era=2003 conf=well id=p4-mp-zex-train-p ref=GF-5269 name=zEx pistol late rush
group 1 name=Stays in spawn
stop -1760 1568 -224
stop -1700 1350 -224 do=hold
post -1700 1350 -224
group 4 for=bomb name=Hold, rush near the end
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold until=75
stop 1000 450 -224 throw=flash
stop 1300 -160 -224
post 1300 -160 -224
post 1600 -250 -224
plan t when=broke buy=save often=rarely src=TEC era=2003 conf=well id=p4-mp-tec-save ref=GF-5266 name=TEC save: stack in spawn
group 5 gun=save name=Stack in spawn
stop -1760 1568 -224
stop -1700 1350 -224 do=hold
post -1700 1350 -224
plan ct src=GX era=2003 conf=well id=p4-mp-gx-train-ct ref=GF-5263 name=GX stacked outer
group 4 name=Outer stack
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
post 1300 -160 -224
group 1 for=anchor need=1 name=Inner alone
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
plan ct src=zEx era=2003 conf=well id=p4-mp-zex-train-ct ref=GF-5269 name=zEx mid swing, passive
group 2 for=rotator name=Sunman Volcano: mid swing spots
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact
post 900 -600 -224
group 1 name=Alley
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 2 for=anchor name=Inner
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
plan ct src=Team9 era=2003 conf=well id=p4-mp-t9-train-ct ref=GF-5271 often=often name=Team9 alley, two lower inner
group 1 name=XeqtR: alley
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 2 for=anchor name=Vesslan Quick: lower inner
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold on=contact
post 1300 -925 -324
group 2 for=rotator name=Outer, fast rotations
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224 do=hold on=contact
post 900 -600 -224
plan t when=pistol often=rarely src=compLexity era=2006 conf=well id=col06-train-tpistol1 name=compLexity pistol inner walk
group 3 move=walk name=Corey Danny Matt: peek the low ramp
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=wait throw=flash
stop 260 -1280 -360
post -388 -875 -324
post 260 -1280 -360
group 2 for=bomb name=Derek Tyler: follow, nade Z, plant
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80 do=wait
stop -388 -875 -324
stop 260 -1280 -360 throw=he
stop 900 -1300 -360
post 900 -1300 -360
post 260 -1280 -360
plan t deadline=80 often=rarely src=compLexity era=2006 conf=well id=col06-train-311 name=compLexity 3-1-1 modified
group 1 job=bait name=Danny: low ramp smoke and flash
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=hold until=45 throw=smoke,flash
post -388 -875 -324
group 3 for=bomb name=Alley: left smokes, haul to CT spawn
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=50 throw=smoke,smoke,smoke
stop 1000 450 -224 throw=flash,flash
stop 1600 -250 -224
stop 1300 -160 -224
post 1600 -250 -224
post 1300 -160 -224
post 1600 -850 -324
group 1 for=lurk name=Matt: ladder room box
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16 do=hold
post -550 -395 16
plan t deadline=85 often=rarely src=compLexity era=2006 conf=well id=col06-train-fake311 name=compLexity fake 3-1-1
group 2 for=bomb name=Danny Matt: low ramp smoke, upper
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 throw=smoke,flash
stop -898 -598 -80
stop -900 -1300 -144
stop 200 -1750 -106 do=hold until=55
stop 260 -1280 -360
post 260 -1280 -360
post 200 -1750 -106
group 3 job=flank name=Alley: smoke, rush into CT spawn
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=50 throw=smoke
stop 1000 450 -224
stop 1600 -250 -224
stop 1600 -850 -324
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360
post 1300 -925 -324
plan t deadline=85 often=rarely src=compLexity era=2006 conf=well id=col06-train-squeeze name=compLexity squeeze
group 3 job=bait name=Danny Matt Derek: inner to CT spawn
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80 do=wait until=45 throw=flash
stop -388 -875 -324 throw=smoke,smoke
stop 260 -1280 -360 throw=flash
stop 1300 -925 -324 throw=flash
stop 1600 -850 -324
stop 1600 -250 -224
post 1600 -250 -224
group 2 move=walk for=bomb name=Tyler Corey: alley slow, CT spawn
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=45
stop 1000 450 -224
stop 1300 -160 -224
post 1300 -160 -224
post 1600 -250 -224
plan t deadline=82 often=rarely src=compLexity era=2006 conf=well id=col06-train-fakedefault name=compLexity 4th round fake default
group 1 name=Matt: mid flash, smoke, to inner
stop -1700 1350 -224
stop -300 720 -224 throw=flash
stop 250 250 -224 throw=smoke,flash
stop -300 720 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324
stop 260 -1280 -360
post 260 -1280 -360
group 2 job=flank name=Tyler Corey: alley, smoke right
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 throw=smoke,flash
stop 1000 450 -224
stop 1600 -250 -224
stop 1600 -850 -324
stop 1300 -925 -324
post 1300 -925 -324
group 1 for=awp gun=awp name=Danny: AWP on the ramp
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=hold
post -388 -875 -324
group 1 for=bomb name=Derek: bomb, inner
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80 do=wait until=45
stop -388 -875 -324
stop 260 -1280 -360
post 900 -1300 -360
plan t when=pistol often=rarely src=compLexity era=2006 conf=well id=col06-train-tpistol2 name=compLexity pistol top ramp drop
group 4 for=bomb name=Inner, top ramp, drop and plant
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144
stop 200 -1750 -106 do=wait throw=smoke,flash
stop 260 -1280 -360
stop 900 -1300 -360
post 900 -1300 -360
post 260 -1280 -360
group 1 job=bait name=Matt: bait the nades
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=hold for=6
stop -898 -598 -80
stop -900 -1300 -144
stop 200 -1750 -106
stop 260 -1280 -360
post 200 -1750 -106
plan t buy=force src=compLexity era=2006 conf=well id=col06-train-r2 name=compLexity round 2 inner (Galils)
group 2 job=bait name=First spawns: bait the nades
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=hold for=4
stop -898 -598 -80 do=wait
stop -388 -875 -324
stop 260 -1280 -360
post 260 -1280 -360
group 2 for=bomb name=Low smokes, flash, nade Z
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80 do=wait throw=smoke,smoke
stop -388 -875 -324 throw=flash
stop 260 -1280 -360 throw=he
stop 900 -1300 -360
post 900 -1300 -360
post 1300 -925 -324
group 1 job=flank name=Matt: top smoke and nade, flank
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144 throw=smoke
stop 200 -1750 -106 throw=he
stop -900 -1300 -144 do=hold
post -900 -1300 -144
plan t deadline=85 often=rarely src=compLexity era=2006 conf=well id=col06-train-noa name=compLexity NoA
group 3 for=bomb name=Down the ladder, smokes, back inner
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=hold until=45
stop -550 -395 16 throw=smoke,smoke,smoke
stop -898 -598 -80
stop -388 -875 -324 do=wait until=55
stop 260 -1280 -360
post 260 -1280 -360
post 900 -1300 -360
group 1 job=bait name=Tyler: alley flashes, distraction
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=45 throw=flash
stop 1000 450 -224 do=hold
post 1000 450 -224
group 1 name=Matt: inner flank
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80 do=hold until=55
stop -388 -875 -324
stop 260 -1280 -360
post -388 -875 -324
plan t deadline=80 often=rarely src=compLexity era=2006 conf=well id=col06-train-innerhold name=compLexity inner hold
group 4 for=bomb name=Left ramp, push, flash far
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80 do=wait throw=smoke,smoke
stop -388 -875 -324 throw=flash,flash
stop 260 -1280 -360
stop 900 -1300 -360
post 900 -1300 -360
post 260 -1280 -360
post 1300 -925 -324
group 1 name=Danny: top halls peeker
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144
stop 200 -1750 -106 do=hold
post 200 -1750 -106
plan t deadline=82 often=rarely src=compLexity era=2006 conf=well id=col06-train-fakeinner name=compLexity fake inner hold
group 3 job=bait name=Inner: smokes, push into Z
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80 do=wait throw=smoke,smoke
stop -388 -875 -324 throw=flash,flash
stop 260 -1280 -360
stop 1300 -925 -324
stop 1600 -850 -324
post 1600 -850 -324
group 1 for=bomb name=Matt: top smoke, ladder, bomb
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80 do=wait throw=smoke
stop -550 -395 16
stop -600 -425 -224
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
group 1 name=Danny: mid, delayed
stop -1700 1350 -224
stop -300 720 -224 do=hold until=55
stop 250 250 -224
stop 700 100 -224
post 700 100 -224
plan t deadline=85 often=rarely src=compLexity era=2006 conf=well id=col06-train-delaymid name=compLexity delay mid and ladder
group 2 name=Corey Tyler: mid smokes and flashes
stop -1700 1350 -224
stop -300 720 -224
stop 250 250 -224 do=wait until=55 throw=smoke,flash,flash
stop 700 100 -224
post 700 100 -224
group 1 name=Justin: ladder room spam, boost
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16 throw=flash
stop -600 -425 -224 do=wait until=55 throw=flash
stop -450 -275 -224
post -450 -275 -224
group 1 name=Danny: ladder room box
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16 do=hold until=55
stop -600 -425 -224
stop -450 -275 -224
stop 1300 -160 -224
post 1300 -160 -224
group 1 for=bomb name=Matt: under the ladder train, bomb
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=wait until=55
stop -450 -275 -224
stop 1050 -100 -224
stop 1300 -160 -224
post 1050 -100 -224
post 1300 -160 -224
plan ct when=pistol src=compLexity era=2006 conf=well id=col06-train-ctpistol name=compLexity pistol Sunman
group 3 name=First three: nades over the wall
stop 1750 -1400 -324
stop 1600 -850 -324 throw=he
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact
post 1600 -250 -224
group 1 name=Above the ladder: T stairs
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224
stop 700 100 -224
stop -450 -275 -224
stop -600 -425 -224 do=hold on=contact
post -450 -275 -224
group 1 name=Mid
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224 do=hold on=contact
post 900 -600 -224
plan t deadline=45 src=demos-2008 era=all conf=well id=demo-train-1 often=often name=Demo: B down the stairs
group 4 for=bomb name=Inner
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -898 -598 -80 do=wait until=24 throw=flash
stop -388 -875 -324
stop 260 -1280 -360
post 260 -1280 -360
post -388 -875 -324
post 200 -1750 -106
group 1 name=Bathroom
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16
stop -898 -598 -80
stop -900 -1300 -144 do=wait until=24
stop 260 -1280 -360
post -900 -1300 -144
plan t deadline=45 src=demos-2008 era=all conf=well id=demo-train-2 name=Demo: ivy and T conn to A
group 3 for=bomb name=Ivy
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=24 throw=flash
stop 1000 450 -224
stop 1600 -250 -224
stop 1300 -160 -224
post 1300 -160 -224
post 1600 -250 -224
group 2 name=T conn
stop -1700 1350 -224
stop -300 720 -224 do=wait until=24 throw=smoke,flash
stop 250 250 -224
stop 700 100 -224
stop 1050 -100 -224
post 1050 -100 -224
post 700 100 -224
plan t deadline=58 src=demos-2008 era=all conf=well id=demo-train-3 name=Demo: default, collapse A
group 2 name=Ivy
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=38 throw=flash
stop 1000 450 -224
stop 1600 -250 -224
stop 1300 -160 -224
post 1600 -250 -224
group 2 for=bomb name=T conn
stop -1700 1350 -224
stop -300 720 -224 do=wait until=38 throw=smoke,flash
stop 250 250 -224
stop 700 100 -224
stop 1050 -100 -224
stop 1300 -160 -224
post 1300 -160 -224
post 1050 -100 -224
group 1 name=Inner, then the ladder
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16 do=hold until=22
stop -600 -425 -224
stop -450 -275 -224 do=wait
stop 700 100 -224
stop 1050 -100 -224
post 700 100 -224
plan t deadline=56 src=demos-2008 era=all conf=well id=demo-train-4 name=Demo: default, collapse B
group 2 name=T conn, back inner
stop -1700 1350 -224
stop -300 720 -224 do=hold until=18
stop -625 150 16
stop -550 -395 16
stop -898 -598 -80 do=wait until=38
stop -388 -875 -324
stop 260 -1280 -360
post -388 -875 -324
group 2 for=bomb name=Inner
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -898 -598 -80 do=wait until=38 throw=flash
stop -388 -875 -324
stop 260 -1280 -360
post 260 -1280 -360
post 200 -1750 -106
group 1 name=Bathroom
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -898 -598 -80
stop -900 -1300 -144 do=wait until=38
stop 260 -1280 -360
post -900 -1300 -144
plan t deadline=62 src=demos-2008 era=all conf=well id=demo-train-5 name=Demo: ivy show, B
group 2 job=bait name=Ivy show, back inner
stop -1760 1568 -224
stop 200 1550 -224 throw=flash
stop 1250 900 -224 do=hold until=22
stop 200 1550 -224
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -898 -598 -80 do=wait
stop -388 -875 -324
stop 260 -1280 -360
post -388 -875 -324
group 3 for=bomb name=Inner
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16
stop -898 -598 -80 do=wait until=46 throw=flash
stop -388 -875 -324
stop 260 -1280 -360
post 260 -1280 -360
post 200 -1750 -106
post -900 -1300 -144
plan ct src=demos-2008 era=all conf=well id=demo-train-c1 often=rarely name=Demo 3-0-2
group 1 name=Ivy exit
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact throw=flash
post 1600 -250 -224
group 1 name=A back
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224 do=hold on=contact throw=flash
post 1300 -160 -224
group 1 for=rotator name=Mid low: HE the yard
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224 do=hold throw=he
post 900 -600 -224
group 1 for=anchor name=B site: HE the stairs
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold throw=he
post 260 -1280 -360
group 1 name=B upper ledge
stop 1750 -1400 -324
stop 1300 -925 -324
stop 200 -1750 -106 do=hold on=contact throw=flash
post 200 -1750 -106
plan ct src=demos-2008 era=all conf=well id=demo-train-c2 often=often name=Demo 3-1-1
group 1 name=Ivy exit
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224
stop 1000 450 -224 do=hold on=contact throw=flash
post 1600 -250 -224
group 1 name=A back
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1600 -250 -224 do=hold on=contact
post 1300 -160 -224
group 1 name=Between the trains
stop 1750 -1400 -324
stop 1600 -850 -324
stop 1300 -160 -224
stop 700 100 -224 do=hold on=contact throw=flash
post 1050 -100 -224
group 1 for=rotator name=Mid low: HE the yard
stop 1750 -1400 -324
stop 1600 -850 -324
stop 900 -600 -224 do=hold throw=he
post 900 -600 -224
group 1 for=anchor name=B site: HE the stairs
stop 1750 -1400 -324
stop 1300 -925 -324
stop 260 -1280 -360 do=hold throw=he
post 260 -1280 -360
