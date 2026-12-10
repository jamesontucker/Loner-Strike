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
book t slump name=VP default 2-2-1
book t last name=Default 2-1-2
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
book ct slump name=VP default 3-1-1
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
plan t deadline=75 src=CSS era=all conf=well id=train-t3 name=Default 2-1-2
group 2 name=Ivy
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=wait until=60 throw=smoke
stop 1000 450 -224
stop 1300 -160 -224
post 1000 450 -224
post 1600 -250 -224
group 1 name=Mid
stop -1700 1350 -224
stop -300 720 -224 do=wait until=55
stop 250 250 -224
stop 700 100 -224
post 700 100 -224
group 1 for=bomb name=Ladder
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16 do=wait until=50 throw=smoke
stop -600 -425 -224
stop -450 -275 -224
stop 1050 -100 -224
post 1050 -100 -224
group 1 name=Ladder room
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16 do=hold until=58
stop -600 -425 -224
post -550 -395 16
plan t deadline=75 src=CSS era=all conf=well id=train-t4 name=Fake A to B
group 1 for=awp gun=awp name=Ivy pick
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold until=45
post 1250 900 -224
group 1 job=bait name=Mid late fake
stop -1700 1350 -224
stop -300 720 -224 do=wait until=50 throw=smoke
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
stop -900 -1300 -144 do=wait until=55
stop 200 -1750 -106 throw=smoke
stop 260 -1280 -360
post 260 -1280 -360
post 200 -1750 -106
plan t deadline=72 src=CSS era=all conf=well id=train-t5 name=B execute
group 3 for=bomb name=Lower
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=wait until=52 throw=smoke,flash
stop 260 -1280 -360
post 260 -1280 -360
post 900 -1300 -360
group 1 name=Upper
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144
stop 200 -1750 -106 do=wait until=52 throw=smoke,flash
stop 260 -1280 -360
post 200 -1750 -106
group 1 for=lurk name=Ladder flank
stop -1700 1350 -224
stop -625 150 16
stop -550 -395 16 do=hold until=60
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
plan t deadline=75 src=VP era=2007 conf=well id=train-t10 name=VP inside fake 1-1-3
group 1 name=Ivy hold
stop -1760 1568 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold until=55 throw=smoke
stop 1000 450 -224
stop 1600 -250 -224
post 1600 -250 -224
group 1 name=Mid listen
stop -1700 1350 -224
stop -300 720 -224 do=hold until=55 throw=smoke
stop 250 250 -224
stop 700 100 -224
post 700 100 -224
group 3 for=bomb name=Corridor fake
stop -1760 1568 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=wait until=40 throw=flash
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
plan t deadline=76 src=VP era=2007 conf=well id=train-t12 name=VP inside slow B
group 1 for=awp gun=awp name=Mid AWP
stop -1760 1568 -224
stop -300 720 -224 do=hold until=45
stop -625 150 16
stop -898 -598 -80
stop -900 -1300 -144
stop 200 -1750 -106
post 200 -1750 -106
group 1 name=Ivy HE
stop -1700 1350 -224
stop 200 1550 -224
stop 1250 900 -224 do=hold until=45 throw=he
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324
post -388 -875 -324
group 1 gun=awp name=Zone 9 AWP
stop -1760 1568 -224
stop -625 150 16
stop -550 -395 16
stop -600 -425 -224 do=hold until=45
stop -550 -395 16
stop -898 -598 -80
stop -388 -875 -324
post 900 -1300 -360
group 2 for=bomb name=Lower ledge
stop -1700 1350 -224
stop -625 150 16
stop -898 -598 -80
stop -388 -875 -324 do=wait until=55 throw=smoke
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
plan t deadline=88 src=Hacker.GM era=2006 conf=well id=p4-train-hacker ref=GF-PFP-42648 name=Hacker slow inner fake to outside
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
plan ct src=CSS era=all conf=well id=train-ct-cssC name=CSS setup C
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
plan ct src=VP era=2007 conf=well id=train-ct-vpd2 name=VP default aggressive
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
plan ct src=VP era=2007 conf=well id=train-ct-vpv1 name=VP variant 1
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
plan ct src=VP era=2007 conf=well id=train-ct-vpv2 name=VP variant 2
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
plan ct when=broke buy=save src=VP era=2007 conf=well id=train-ct-vpeco name=VP eco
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
plan ct src=Pentagram era=2008 conf=well id=train-ct-pgs ref=GF-PFP-42240 name=Pentagram 4-1 outside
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
