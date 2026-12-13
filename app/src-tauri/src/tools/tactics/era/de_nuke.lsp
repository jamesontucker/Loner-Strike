lsp 1
book t mix
book t pistol name=NoA pistol upper
book t pistol name=Pentagram pistol upper
book t won name=Anti-eco: start deep
book t won name=Pentagram anti-eco 3-2
book t won name=Pentagram anti-eco: outside then ramp
book t lost name=Force upper
book t lost name=NoA save: fake upper, vent plant
book t gun name=NoA gun upper doors
book t gun name=NoA gun upper outside
book t gun name=NoA ramp to lower
book t gun name=NoA slow lower
book t gun name=Upper rush
book t gun name=Outside to upper
book t gun name=Ramp pick
book t gun name=Squeaky execute to lower
book t gun name=Spread
book t gun name=Lower rush
book t gun name=NoA eco upper
book t gun name=NoA deagle ramp push
book t gun name=Pentagram default
book t gun name=Pentagram ramp delay
book t gun name=Pentagram 3-2 split upper
book t gun name=Pentagram lower via upper
book t gun name=MiBR fast upper
book t gun name=NoA save: fake upper, vent plant
book t gun name=CAL upper front
book t gun name=CAL upper from the rafters
book t gun name=CAL lower from outside
book t last name=NoA gun upper doors
book t gun name=Webster 3/2 fast upper split
book t pistol name=Webster pistol 1-3-1 fast upper
book t gun name=Webster upper rush
book t gun name=mousesports inner tactic
book t gun name=zEx outside man, split upper
book t gun name=GX save ramp rush
book t gun name=Demo: upper through hut and main
book t gun name=Demo: upper through hut and main
book t gun name=Demo: upper through hut and main
book t gun name=Demo: upper with an outside man
book t gun name=Demo: upper with an outside man
book t gun name=Demo: upper show, ramp to lower
book t gun name=Demo: upper show, ramp to lower
book t gun name=Demo: default, collapse lower
book t gun name=Demo: default, collapse upper
book t gun name=Demo: default, collapse upper
book t gun name=TEC outside, vents to lower
book t gun name=4K outside, ramp, then upper
book t gun name=Webster fake upper to ramp
book t gun name=eoL fake ramp to upper
book t gun name=fnatic spam, then lower
book t gun name=GX wait outside for a pick
book t gun name=JMC outside slow
book ct mix
book ct pistol name=NoA pistol 3 ramp
book ct pistol name=CSS pistol
book ct pistol name=Pentagram pistol 3-1-1
book ct won name=NoA anti-eco nade stack
book ct won name=Pentagram anti-eco
book ct gun name=NoA 1-2-2
book ct gun name=NoA 2-1-2
book ct gun name=NoA 1-3-1
book ct gun name=CSS 2-2-1 floater
book ct gun name=Pentagram default 3-1-1
book ct gun name=Pentagram partly aggressive
book ct gun name=CAL 1-5 positions
book ct gun name=WEW upper hold
book ct gun name=AGaming four-man lobby push
book ct gun name=NoA eco 3 upper 2 radio
book ct gun name=NoA ramp stack
book ct gun name=JMC 1-1-3 ramp stack
book ct gun name=fnatic 3 upper 2 ramp
book ct gun name=Eco middle squeeze
book ct pistol name=Webster pistol flexible
book ct gun name=Rival 2 ramp 2 upper outside colt
book ct gun name=Eco outside squeeze
book ct gun name=Eco UK lobby flash
book ct pistol name=zEx pistol: ramp stack, retake upper
book ct gun name=GG rafters AWP watches outside
book ct gun name=Demo 2-2-1
book ct gun name=Demo 3-1-1
book ct gun name=JMC 1-1-3 ramp stack
book ct gun name=Era-style: site centres
plan t when=pistol often=often src=NoA era=2007 conf=well id=nuke-t1 name=NoA pistol upper
group 1 job=flank name=Hut flash then heaven
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408 do=wait throw=flash
stop 680 -775 -416
stop 600 -1150 -416
stop 750 -1600 -416
stop 1100 -1650 -416
stop 1060 -950 -88
post 1060 -950 -88
group 2 for=bomb name=Squeaky
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 do=wait
stop 680 -775 -416
post 680 -775 -416
post 600 -1150 -416
group 2 name=Hut
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408 do=wait
stop 680 -775 -416
post 850 -850 -416
plan t when=broke buy=save src=NoA era=2007 conf=well id=nuke-t2 name=NoA eco upper
group 4 for=bomb name=Doors
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=35
stop 240 -775 -416 do=wait throw=flash
stop 680 -775 -416
post 680 -775 -416
post 600 -1150 -416
post 850 -850 -416
group 1 name=Outside
stop -2700 -650 -416
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416
stop 1100 -1650 -416 do=wait
stop 750 -1600 -416
stop 600 -1150 -416
post 750 -1600 -416
plan t when=broke buy=save src=NoA era=2007 conf=well id=nuke-t3 name=NoA deagle ramp push
group 5 name=Ramp
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=hold until=30
stop 350 250 -417 throw=flash
stop 638 200 -561
stop 525 -250 -641 throw=smoke
stop 450 -650 -768
stop 650 -900 -768
post 650 -900 -768
post 450 -650 -768
post 1225 -980 -752
plan t deadline=55 src=NoA era=2007 conf=well id=nuke-t4 name=NoA gun upper doors
group 3 for=bomb name=Squeaky
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=32 throw=smoke
stop 240 -775 -416 throw=flash,flash
stop 680 -775 -416
post 680 -775 -416
post 600 -1150 -416
group 2 name=Hut
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=32
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 850 -850 -416
plan t deadline=55 src=NoA era=2007 conf=well id=nuke-t4b name=NoA gun upper outside
group 3 for=bomb name=Outside
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 throw=smoke
stop 950 -1900 -416
stop 1100 -1650 -416 do=wait until=32 throw=flash
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416
post 600 -1150 -416
post 750 -1600 -416
group 2 name=Inside
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=32
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
plan t deadline=62 src=NoA era=2007 conf=well id=nuke-t5 name=NoA ramp to lower
group 4 for=bomb name=Ramp
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416
stop 350 250 -417 throw=flash,smoke
stop 638 200 -561 do=wait for=5
stop 525 -250 -641 throw=smoke
stop 450 -650 -768
stop 650 -900 -768
post 1225 -980 -752
post 450 -650 -768
post 525 -250 -641
group 1 name=Lobby
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=40
stop -120 -600 -416
stop 150 -300 -416
post 350 250 -417
plan t deadline=65 src=NoA era=2007 conf=well id=nuke-t5b name=NoA slow lower
group 4 for=bomb name=Ramp
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait until=45
stop 350 250 -417 throw=flash,smoke
stop 638 200 -561
stop 525 -250 -641 throw=smoke
stop 450 -650 -768
stop 650 -900 -768
post 1225 -980 -752
post 450 -650 -768
post 525 -250 -641
group 1 job=bait name=Outside fake
stop -2700 -650 -416
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=wait until=38
stop 950 -1900 -416 throw=smoke
stop 1100 -1650 -416
post 1100 -1650 -416
plan t src=CSS era=all conf=well id=nuke-t6 name=Upper rush
group 1 name=Lobby guard
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=40
stop 240 -950 -408
post -250 -950 -416
group 1 for=bomb name=Straight
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
group 1 name=Forklift
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408
stop 850 -850 -416
post 850 -850 -416
group 1 name=Boxes
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408
stop 600 -1150 -416
post 600 -1150 -416
group 1 name=Squeaky
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416
stop 680 -775 -416
post 750 -1600 -416
plan t deadline=75 src=CSS era=all conf=well id=nuke-t7 name=Outside to upper
group 2 name=Outside rifles
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 throw=smoke
stop 950 -1900 -416 throw=smoke
stop 1100 -1650 -416 do=wait
stop 750 -1600 -416
stop 600 -1150 -416
post 750 -1600 -416
post 600 -1150 -416
group 1 for=awp gun=awp name=Outside AWP
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=hold until=40
stop 950 -1900 -416
post 1100 -1650 -416
group 2 for=bomb name=Lobby roof
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -200 -900 -176 do=hold until=55
stop -250 -950 -416
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
plan t src=CSS era=all conf=well id=nuke-t8 often=rarely name=Ramp pick
finish name=Ramp pick: go lower
finish name=Ramp pick: fake lower, upper
group 3 for=awp gun=awp name=Ramp
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416
stop 350 250 -417 do=hold until=40
group 1 name=Hut
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408 do=hold until=40
group 1 name=Squeaky
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 do=hold until=40
plan t often=never src=CSS era=all conf=well id=nuke-t8b name=Ramp pick: go lower
group 3 for=bomb name=Ramp
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641 throw=flash,smoke
stop 450 -650 -768
stop 650 -900 -768
post 1225 -980 -752
post 450 -650 -768
group 2 name=Doors
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
post 525 -250 -641
plan t often=never src=CSS era=all conf=well id=nuke-t8c name=Ramp pick: fake lower, upper
group 1 job=bait name=Ramp fake
stop 350 250 -417 throw=smoke,flash
stop 638 200 -561 do=hold for=10
post 638 200 -561
group 2 for=bomb name=Ramp to doors
stop 350 250 -417
stop 150 -300 -416
stop -120 -600 -416
stop -250 -950 -416
stop 240 -775 -416 throw=flash
stop 680 -775 -416
post 680 -775 -416
group 2 name=Doors
stop 240 -950 -408 do=wait throw=flash
stop 680 -775 -416
stop 600 -1150 -416
post 850 -850 -416
post 600 -1150 -416
plan t deadline=62 src=CSS era=all conf=well id=nuke-t9 name=Squeaky execute to lower
group 2 for=bomb name=Squeaky
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 do=wait until=36 throw=flash
stop 680 -775 -416
stop 380 -1350 -416
stop 650 -900 -768
post 1225 -980 -752
post 450 -650 -768
group 1 name=Roof flashes
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -200 -900 -176 do=wait until=36 throw=flash,flash
post -200 -900 -176
group 1 name=Garage smoke
stop -2700 -650 -416
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416
stop 1100 -1650 -416 throw=smoke,flash
stop 750 -1600 -416
post 750 -1600 -416
group 1 name=Ramp
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416
stop 350 250 -417 do=wait until=40 throw=flash
stop 638 200 -561
stop 525 -250 -641
post 525 -250 -641
plan t src=CSS era=all conf=well id=nuke-t10 often=rarely name=Spread
finish name=Spread: three-way upper
finish name=Spread: backway and ramp
group 1 for=awp gun=awp name=Outside AWP
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=hold until=50
group 1 name=Outside
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416 do=hold until=50
group 1 name=Radio
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=hold until=50
group 1 name=Hut
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408 do=hold until=50
group 1 name=Squeaky
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 do=hold until=50
plan t often=never src=CSS era=all conf=well id=nuke-t10b name=Spread: three-way upper
group 2 name=Outside
stop 950 -1900 -416
stop 1100 -1650 -416 throw=flash
stop 750 -1600 -416
stop 600 -1150 -416
post 750 -1600 -416
post 600 -1150 -416
group 2 for=bomb name=Doors
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
post 850 -850 -416
group 1 name=Squeaky
stop 240 -775 -416 throw=flash
stop 680 -775 -416
post 680 -775 -416
plan t often=never src=CSS era=all conf=well id=nuke-t10c name=Spread: backway and ramp
group 2 name=Backway
stop 300 -2100 -416
stop 950 -1900 -416
stop 1100 -1650 -416
stop 1700 -1500 -416
stop 2225 -1900 -488
stop 775 -2112 -768
stop 925 -1825 -640
stop 650 -900 -768
post 925 -1825 -640
group 3 for=bomb name=Ramp
stop 150 -300 -416
stop 350 250 -417 throw=flash,smoke
stop 638 200 -561
stop 525 -250 -641
stop 450 -650 -768
stop 650 -900 -768
post 1225 -980 -752
post 525 -250 -641
plan t src=community era=all conf=low id=nuke-t11 often=rarely name=Lower rush
group 4 for=bomb name=Radio to lower
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416
stop 350 250 -417 throw=flash
stop 638 200 -561
stop 525 -250 -641 throw=flash
stop 450 -650 -768
stop 650 -900 -768
post 650 -900 -768
post 1225 -980 -752
post 450 -650 -768
group 1 name=Back
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=40
stop -120 -600 -416
post 150 -300 -416
plan t src=era era=all conf=well id=eco-t-antieco name=Anti-eco: start deep
group 2 for=bomb name=Lobby
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=40
stop 240 -950 -408
stop 680 -775 -416
post 680 -775 -416
group 2 name=Radio
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=hold until=40
post 350 250 -417
group 1 name=Outside
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416 do=hold until=40
stop 300 -2100 -416
post 300 -2100 -416
plan t buy=force src=era era=all conf=well id=eco-lost-pistol name=Force upper
group 5 for=bomb name=Doors
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
post 600 -1150 -416
post 850 -850 -416
plan t when=pistol src=Pentagram era=2006 conf=well id=p4-nuke-pgs1 ref=PB-PGS-nuke name=Pentagram pistol upper
group 1 job=bait name=TaZ: ramp noise
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 throw=he,flash
stop 350 250 -417 do=hold for=3
stop 150 -300 -416
stop -120 -600 -416
stop -250 -950 -416
stop 240 -950 -408
stop 680 -775 -416
post 850 -850 -416
group 2 for=bomb name=Squeaky
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=25
stop 240 -775 -416 throw=flash
stop 680 -775 -416
post 680 -775 -416
post 600 -1150 -416
group 1 name=Hut
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=25
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 850 -850 -416
group 1 name=NEO: then outside entrance
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=25
stop 240 -950 -408
stop 680 -775 -416
stop 600 -1150 -416
stop 750 -1600 -416
post 750 -1600 -416
plan t src=Pentagram era=2006 conf=well id=p4-nuke-pgs2 name=Pentagram anti-eco 3-2
group 1 for=bomb name=Loord: bomb, hut
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=45
stop 240 -950 -408
stop 680 -775 -416
post 680 -775 -416
group 1 name=TaZ: radio
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=hold until=45
stop -120 -600 -416
stop -250 -950 -416
stop 240 -775 -416
stop 680 -775 -416
post 600 -1150 -416
group 1 name=kuben: squeaky
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 do=hold until=45
stop 680 -775 -416
post 850 -850 -416
group 2 name=NEO LUq: outside
stop -2700 -650 -416
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416 do=hold until=45
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
post 750 -1600 -416
plan t src=Pentagram era=2006 conf=well id=p4-nuke-pgs3 name=Pentagram anti-eco: outside then ramp
group 2 name=LUq NEO: clear outside
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416 do=hold until=35 on=contact
stop 1100 -1650 -416
post 1100 -1650 -416
group 3 for=bomb name=Ramp rush
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait until=35
stop 350 250 -417 throw=flash
stop 638 200 -561
stop 525 -250 -641
stop 450 -650 -768
stop 650 -900 -768
post 650 -900 -768
post 450 -650 -768
post 1225 -980 -752
plan t deadline=55 src=Pentagram era=2006 conf=well id=p4-nuke-pgs4 name=Pentagram default
group 2 name=Roof wallbang
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -200 -900 -176 do=hold until=30
stop -250 -950 -416
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 850 -850 -416
group 2 for=bomb name=Inside
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=32
stop 240 -775 -416 throw=flash,flash
stop 680 -775 -416
post 680 -775 -416
post 600 -1150 -416
group 1 name=NEO: outside
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 throw=he
stop 950 -1900 -416 do=wait until=32 throw=flash
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
post 750 -1600 -416
plan t deadline=65 src=Pentagram era=2006 conf=well id=p4-nuke-pgs5 name=Pentagram ramp delay
group 1 name=LUq: red box
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416 do=hold until=40
stop 1100 -1650 -416
stop 750 -1600 -416
post 750 -1600 -416
group 1 name=NEO: outside
stop -2700 -650 -416
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=hold until=40 throw=he
stop 950 -1900 -416
stop 1100 -1650 -416
post 1100 -1650 -416
group 3 for=bomb name=Ramp
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait until=40
stop 350 250 -417 throw=flash,smoke
stop 638 200 -561
stop 525 -250 -641 throw=flash
stop 450 -650 -768
stop 650 -900 -768
post 1225 -980 -752
post 450 -650 -768
post 525 -250 -641
plan t deadline=55 src=Pentagram era=2006 conf=well id=p4-nuke-pgs6 name=Pentagram 3-2 split upper
group 2 job=entry name=Inside: draw fire
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=32
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 850 -850 -416
group 3 for=bomb name=Outside
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416 do=wait until=32 throw=smoke
stop 1100 -1650 -416
stop 750 -1600 -416 throw=flash
stop 600 -1150 -416
stop 680 -775 -416
post 680 -775 -416
post 600 -1150 -416
post 750 -1600 -416
plan t deadline=62 src=Pentagram era=2006 conf=well id=p4-nuke-pgs7 name=Pentagram lower via upper
group 2 name=Upper, drop the vents
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 do=wait until=38 throw=flash
stop 680 -775 -416
stop 380 -1350 -416
stop 650 -900 -768
post 450 -650 -768
group 3 for=bomb name=Ramp
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait until=38
stop 350 250 -417 throw=flash,smoke
stop 638 200 -561
stop 525 -250 -641
stop 450 -650 -768
stop 650 -900 -768
post 650 -900 -768
post 1225 -980 -752
post 525 -250 -641
plan t src=MiBR era=2007 conf=well id=p4-nuke-mibr ref=GF-PFP-42551 name=MiBR fast upper
group 1 job=entry name=bruno: squeaky, tango
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 throw=flash
stop 680 -775 -416
stop 750 -1600 -416
post 750 -1600 -416
post 1060 -950 -88
group 1 for=bomb name=nak: bomb
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 throw=he,flash,flash
stop 680 -775 -416
post 680 -775 -416
group 1 name=fnx: ramp flank
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 throw=flash,smoke
stop -120 -600 -416
stop 150 -300 -416 do=hold on=contact throw=he
post 150 -300 -416
group 1 name=bit: hut, rafters
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408 throw=flash,flash
stop 680 -775 -416
stop 850 -850 -416
post 1060 -950 -88
post 240 -950 -408
group 1 gun=awp name=cogu: AWP outside
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=hold until=40 on=contact throw=smoke,flash
stop 950 -1900 -416
post 950 -1900 -416
plan t when=broke buy=save src=NoA era=2007 conf=well id=p4-nuke-noavent ref=GF-PFP-41263 name=NoA save: fake upper, vent plant
group 1 for=bomb name=ave: bomb to the vent
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 do=wait throw=flash,flash
stop 680 -775 -416
stop 380 -1350 -416
stop 650 -900 -768
post 650 -900 -768
post 450 -650 -768
group 1 name=MJE: squeaky
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 do=wait
stop 680 -775 -416
post 600 -1150 -416
group 2 name=Sunde hpx: hut door
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408 do=wait throw=flash
stop 680 -775 -416
stop 850 -850 -416
post 850 -850 -416
group 1 name=zonic: in the hut
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408 do=wait
stop 680 -775 -416
post 680 -775 -416
plan t deadline=55 src=GotFrag-CAL era=2004-2005 conf=well id=p4-nuke-cal1 ref=GF-6118 name=CAL upper front
group 2 for=bomb name=Hut HE spam
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=32 throw=he
stop 240 -950 -408 throw=he,flash
stop 680 -775 -416
post 680 -775 -416
post 850 -850 -416
group 1 name=Squeaky
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=32
stop 240 -775 -416 throw=flash
stop 680 -775 -416
post 600 -1150 -416
group 1 name=Ramp watch
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=hold on=contact
post 150 -300 -416
group 1 name=Outside to rafters
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416 do=wait until=32
stop 1100 -1650 -416
stop 750 -1600 -416 throw=flash
stop 600 -1150 -416
post 750 -1600 -416
plan t deadline=60 src=GotFrag-CAL era=2004-2005 conf=well id=p4-nuke-cal2 name=CAL upper from the rafters
group 1 for=bomb name=Bomb: spam from the hallways
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=40
stop 240 -950 -408
stop 680 -775 -416
post 680 -775 -416
group 2 name=Up the ladder
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416
stop 350 250 -417 throw=flash,flash
stop 1100 -50 -416
stop 1060 -950 -88 do=hold until=40 on=contact
post 1060 -950 -88
group 1 name=Ladder room guard
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416
stop 350 250 -417 throw=flash
stop 1100 -50 -416 do=hold on=contact
post 1100 -50 -416
group 1 name=Back to the carrier
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=hold until=30
stop -120 -600 -416
stop -250 -950 -416 do=hold until=40
stop 240 -775 -416
stop 680 -775 -416
post 600 -1150 -416
plan t deadline=62 src=GotFrag-CAL era=2004-2005 conf=well id=p4-nuke-cal3 name=CAL lower from outside
group 4 for=bomb name=Outside to lower
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416 throw=smoke
stop 1100 -1650 -416
stop 1700 -1500 -416
stop 2225 -1900 -488 do=wait
stop 775 -2112 -768
stop 925 -1825 -640
stop 650 -900 -768
post 650 -900 -768
post 925 -1825 -640
post 1225 -980 -752
group 1 name=Vents
stop -2700 -650 -416
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 380 -1350 -416
stop 650 -900 -768
post 450 -650 -768
plan ct when=pistol often=often src=NoA era=2007 conf=well id=nuke-ct-pistol name=NoA pistol 3 ramp
group 3 name=Ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
group 1 name=Heaven
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 850 -850 -416
group 1 name=Outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
plan ct when=pistol src=CSS era=all conf=well id=nuke-ct-csspistol name=CSS pistol
group 2 name=A corners
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416 do=hold on=contact
post 600 -1150 -416
group 1 name=A floor
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 do=hold on=contact
post 850 -850 -416
group 1 name=Ramp room
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
group 1 name=Outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
plan ct when=broke buy=save src=NoA era=2007 conf=well id=nuke-ct-eco often=rarely name=NoA eco 3 upper 2 radio
group 3 name=Upper
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 do=hold on=contact
post 850 -850 -416
post 600 -1150 -416
group 2 name=Radio push
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 do=hold until=30 on=contact
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
plan ct when=broke buy=save src=NoA era=2007 conf=well id=nuke-ct-ramp often=rarely name=NoA ramp stack
group 4 name=Ramp boxes
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 638 200 -561 do=hold on=contact
post 525 -250 -641
group 1 name=Podezd to grates
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416 do=hold on=contact
post 600 -1150 -416
plan ct src=NoA era=2007 conf=well id=nuke-ct-antieco name=NoA anti-eco nade stack
group 2 name=Podezd
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416 do=hold on=contact throw=he
post 750 -1600 -416
group 1 name=Heaven
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact throw=he
post 850 -850 -416
group 2 name=Ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact throw=flash,he
post 525 -250 -641
plan ct src=NoA era=2007 conf=well id=nuke-ct-122 often=rarely name=NoA 1-2-2
group 1 name=Podezd
stop 3200 -500 -352
stop 1700 -1500 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
group 1 name=Heaven
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 850 -850 -416
group 1 for=anchor name=Boxes facing hut
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416 do=hold on=contact
post 380 -1350 -416
group 2 name=Ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
plan ct src=NoA era=2007 conf=well id=nuke-ct-212 often=rarely name=NoA 2-1-2
group 1 name=Red box
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
group 1 name=Outside cover
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 720 -1450 -416 do=hold on=contact
post 1700 -1500 -416
group 1 for=anchor name=Heaven
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 850 -850 -416
group 2 name=Ramp aggressive
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 do=hold until=25 on=contact
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
plan ct src=NoA era=2007 conf=well id=nuke-ct-131 often=often name=NoA 1-3-1
group 1 name=Podezd
stop 3200 -500 -352
stop 1700 -1500 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
group 1 name=Upper by hut
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416 do=hold on=contact
post 600 -1150 -416
group 1 name=Heaven
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 850 -850 -416
group 1 for=anchor name=A floor
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 850 -850 -416 do=hold on=contact
post 680 -775 -416
group 1 name=Ramp press
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 do=hold on=contact
post 525 -250 -641
plan ct src=CSS era=all conf=well id=nuke-ct-cssgun name=CSS 2-2-1 floater
group 2 name=Ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
group 1 for=anchor name=Upper
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 do=hold on=contact
post 850 -850 -416
group 1 name=Outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
group 1 name=Floater
stop 3200 -500 -352
stop 1700 -1500 -416 do=hold until=25
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 850 -850 -416 do=hold until=50
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
plan ct when=pistol src=Pentagram era=2006 conf=well id=p4-nuke-pgsct1 name=Pentagram pistol 3-1-1
group 3 name=Upper crossfire
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 do=hold on=contact
post 600 -1150 -416
post 850 -850 -416
post 680 -775 -416
group 1 name=NEO: ramp exit
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact throw=flash,he
post 525 -250 -641
group 1 name=TaZ: heaven
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 1060 -950 -88
plan ct src=Pentagram era=2006 conf=well id=p4-nuke-pgsct2 name=Pentagram anti-eco
group 1 name=Ramp through radio
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 do=hold on=contact
post 350 250 -417
group 1 name=kuben: under heaven
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 850 -850 -416 do=hold on=contact
post 850 -850 -416
group 1 name=Loord: outside entrance
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416 do=hold on=contact
post 750 -1600 -416
group 2 name=TaZ LUq: T exits
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 do=hold on=contact
post 680 -775 -416
plan ct src=Pentagram era=2006 conf=well id=p4-nuke-pgsct3 often=rarely name=Pentagram default 3-1-1
group 1 name=Ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
group 1 name=Heaven
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 1060 -950 -88
group 2 for=anchor name=Upper floor
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 do=hold on=contact
post 600 -1150 -416
post 850 -850 -416
group 1 name=Passive outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 720 -1450 -416 do=hold on=contact
post 750 -1600 -416
plan ct src=Pentagram era=2006 conf=well id=p4-nuke-pgsct4 often=normal name=Pentagram partly aggressive
group 1 name=TaZ: rails into the hut
stop 3200 -500 -352
stop 1060 -950 -88 do=hold until=25 on=contact
stop 850 -850 -416
stop 680 -775 -416 throw=smoke,flash
stop 240 -950 -408 do=hold on=contact
post 1060 -950 -88
group 1 name=NEO: through the door
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416
stop 240 -775 -416 do=hold on=contact
post 600 -1150 -416
group 1 gun=awp name=LUq: AWP outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 720 -1450 -416 do=hold on=contact
post 750 -1600 -416
group 1 name=Outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
group 1 name=Passive ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
plan ct src=GotFrag-CAL era=2004-2005 conf=well id=p4-nuke-calct ref=GF-6118 name=CAL 1-5 positions
group 1 name=#1: ramp room
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 350 250 -417
group 1 name=#2: ramp, flexible
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 do=hold until=30 on=contact
stop 850 80 -416 do=hold on=contact
post 1100 -50 -416
group 1 name=#3: rafters
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact throw=he
post 380 -1350 -416
group 1 for=anchor name=#4: upper by the entrance
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416 do=hold on=contact throw=he
post 380 -1350 -416
group 1 for=awp gun=awp name=#5: AWP outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 720 -1450 -416 do=hold on=contact
post 750 -1600 -416
plan ct src=WEW era=2008 conf=well id=p4-nuke-wew ref=GF-PFP-42058 often=normal name=WEW upper hold
group 1 for=awp gun=awp name=boms: AWP outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 720 -1450 -416 do=hold on=contact
post 750 -1600 -416
group 1 name=loh: rafters
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact throw=flash,flash
post 1060 -950 -88
group 1 for=anchor need=1 name=kEEN: floor, squeaky
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 do=hold on=contact throw=smoke,flash
post 850 -850 -416
group 1 name=org: ramp, first rotator
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact throw=he
post 1060 -950 -88
group 1 name=PaTyoJoN: ramp, radio
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 do=hold on=contact throw=flash
post 150 -300 -416
plan ct often=normal src=AGaming era=2008 conf=well id=p4-nuke-again ref=GF-PFP-42811 name=AGaming four-man lobby push
group 1 name=starix: rafters
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact throw=flash,smoke
post 1060 -950 -88
group 1 name=xaoc: through the hut
stop 3200 -500 -352
stop 1060 -950 -88 do=wait until=25
stop 850 -850 -416
stop 680 -775 -416
stop 240 -950 -408
stop -250 -950 -416 do=hold on=contact
post 240 -950 -408
group 1 name=strike: outside, squeaky
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416 throw=smoke,flash
stop 600 -1150 -416 do=wait until=25
stop 680 -775 -416
stop 240 -775 -416
stop -250 -950 -416 do=hold on=contact
post 240 -775 -416
group 2 name=hooch B1ad3: radio
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 do=hold on=contact throw=flash,flash
post 1100 -50 -416
plan t deadline=85 often=rarely src=Rival era=2004 conf=well id=p5-nuke-rival ref=GF-5861 name=Rival slow roof and rock
group 2 name=Roof boost
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -200 -900 -176 do=hold until=60 throw=flash
stop -250 -950 -416
stop 240 -950 -408
stop 680 -775 -416
post 850 -850 -416
group 1 name=Rock: spam the rafters
stop -2700 -650 -416
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=hold until=60
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416
post 750 -1600 -416
group 1 name=Early ramp-room nades
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=hold until=60 throw=flash,smoke,he
stop -120 -600 -416
stop -250 -950 -416
stop 240 -775 -416
stop 680 -775 -416
post 600 -1150 -416
group 1 for=bomb name=Bomb
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=62
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
plan t deadline=70 src=3D era=2005 conf=well id=p5-nuke-3d ref=GF-29834 name=3D door staging upper
group 2 job=entry name=Open the door, nade the outside entrance
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=30 throw=flash
stop 240 -775 -416 throw=smoke,he,flash
stop 680 -775 -416
stop 600 -1150 -416
post 600 -1150 -416
post 750 -1600 -416
group 2 for=bomb name=Hut
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=30
stop 240 -950 -408 throw=he,flash
stop 680 -775 -416
post 680 -775 -416
group 1 name=Outside
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 throw=smoke
stop 950 -1900 -416
stop 1100 -1650 -416 do=wait
stop 750 -1600 -416
post 750 -1600 -416
plan t src=JMC era=2006 conf=well id=p5-nuke-jmc ref=GF-33550 name=JMC upper rush by spawn
group 1 job=entry name=Best spawn: squeaky with a flash, hut
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 throw=flash
stop 240 -950 -408 throw=flash,he
stop 680 -775 -416
post 850 -850 -416
group 2 name=Next spawns: nades on the main choke
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 throw=flash,smoke
stop 680 -775 -416
stop 600 -1150 -416
post 600 -1150 -416
post 750 -1600 -416
group 1 for=bomb name=Bomb, holds the flank first
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=hold for=6
stop 240 -950 -408
stop 680 -775 -416
post 680 -775 -416
group 1 for=lurk name=Last spawn: flank
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=45
stop -120 -600 -416
post -250 -950 -416
plan t deadline=70 src=GotFrag-Webster era=2007 conf=common id=p5-nuke-tb32 ref=GF-37928 name=Webster 3/2 fast upper split
group 2 job=entry name=#1 #2 outside: smoke the box, into main
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 throw=flash,smoke
stop 950 -1900 -416 throw=flash
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
post 750 -1600 -416
post 600 -1150 -416
group 1 name=#3 outside: smoke the window room
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 throw=smoke
stop 950 -1900 -416 throw=flash
stop 1100 -1650 -416
stop 750 -1600 -416
post 750 -1600 -416
group 1 for=lurk name=#4 lobby: squeaky smoke, then radio
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 throw=smoke,flash
stop -120 -600 -416 do=hold until=45
stop 150 -300 -416 do=hold
post -120 -600 -416
group 1 for=bomb name=#5 last spawn: bomb through squeaky
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=30 throw=flash
stop 240 -775 -416 throw=flash
stop 680 -775 -416
post 680 -775 -416
plan t deadline=72 src=GotFrag-Webster era=2007 conf=common id=p5-nuke-tbfake ref=GF-37928 name=Webster fake upper to ramp
group 1 name=#1: upper opening, then ramp
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=35
stop 240 -775 -416 throw=smoke,flash
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
post 525 -250 -641
group 1 job=bait name=#2: squeaky, vents watch
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=35
stop 240 -775 -416 do=hold until=60 throw=flash
post 240 -775 -416
group 2 name=#3 #4: radio, then down
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait until=40
stop 350 250 -417
stop 638 200 -561 throw=smoke
stop 525 -250 -641
stop 450 -650 -768
post 450 -650 -768
post 1225 -980 -752
group 1 for=bomb name=#5 bomb: double flash the ramp
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait until=40 throw=flash,flash
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
stop 650 -900 -768
post 650 -900 -768
plan t deadline=70 src=eoL era=2007 conf=common id=p5-nuke-eol ref=GF-37928 name=eoL fake ramp to upper
group 2 job=bait name=Ramp runners, four flashes
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 throw=flash,flash
stop 350 250 -417 throw=flash,flash
stop 638 200 -561 do=hold for=6
post 638 200 -561
group 1 name=#3: flash from radio, walk back
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=hold for=4 throw=flash
stop -120 -600 -416
stop -250 -950 -416
stop 240 -950 -408
stop 680 -775 -416
post 850 -850 -416
group 2 for=bomb name=#4 #5: upper on the reload
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=38
stop 240 -775 -416 throw=flash
stop 680 -775 -416
post 680 -775 -416
post 600 -1150 -416
plan t deadline=80 src=Begrip era=2004 conf=common id=p5-nuke-slowfast ref=GF-37928 name=Begrip slow-fast
group 1 name=P1: the nook
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416 do=wait until=36 throw=flash
stop 600 -1150 -416
post 750 -1600 -416
group 1 name=P2: ramp nades, then squeaky
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=hold until=30 throw=he,smoke,flash
stop -120 -600 -416
stop -250 -950 -416
stop 240 -775 -416 do=wait until=36
stop 680 -775 -416
post 600 -1150 -416
group 2 for=bomb name=P3 P5: dark spot, bomb
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416 do=hold until=30
stop -250 -950 -416 do=wait until=36 throw=flash,flash
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
post 850 -850 -416
group 1 name=P4: spam the hut, flash the roof
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=32
stop -250 -950 -416 do=wait until=36 throw=flash
stop 240 -950 -408
stop 680 -775 -416
post 1060 -950 -88
plan t deadline=85 often=rarely src=fnatic era=2006 conf=well id=p5-nuke-fnspam ref=GF-33376 name=fnatic spam, then lower
group 1 name=dsn: roof to rock, spam
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -200 -900 -176 do=hold until=45
stop -250 -950 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 925 -1825 -640
stop 775 -2112 -768
post 775 -2112 -768
group 2 for=bomb name=Outside walk, smoke the lower choke
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=hold until=45
stop 925 -1825 -640 throw=smoke
stop 775 -2112 -768
stop 650 -900 -768
post 650 -900 -768
post 775 -2112 -768
group 2 name=Lobby spam, ramp
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416 do=hold until=45
stop 150 -300 -416
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
post 525 -250 -641
post 450 -650 -768
plan t when=pistol src=GotFrag-Webster era=2007 conf=common id=p5-nuke-tbp ref=GF-37928 name=Webster pistol ramp rush
group 1 job=entry name=Flasher: deep then close, HE the boxes
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 throw=flash,flash
stop 350 250 -417 throw=he
stop 638 200 -561
stop 525 -250 -641
post 525 -250 -641
group 4 for=bomb name=Ramp rush, plant lower
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
stop 450 -650 -768
stop 650 -900 -768
post 650 -900 -768
post 450 -650 -768
post 1225 -980 -752
plan t when=pistol src=fnatic era=2006 conf=well id=p5-nuke-fnp ref=GF-33376 name=fnatic pistol hut walk
group 5 move=walk for=bomb name=All five walk into the hut, rush out
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408 do=wait until=30 throw=flash
stop 680 -775 -416
stop 600 -1150 -416
post 680 -775 -416
post 600 -1150 -416
post 850 -850 -416
plan t when=broke buy=save src=compLexity era=2006 conf=well id=p6-nuke-coleco name=coL deagle eco lower
group 4 for=bomb name=Ramp room, plant lower
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait throw=flash
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
stop 450 -650 -768
stop 650 -900 -768
post 650 -900 -768
post 450 -650 -768
group 1 name=fRoD: behind the glass
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
stop 450 -650 -768
stop 1225 -980 -752
post 1225 -980 -752
plan ct src=JMC era=2006 conf=well id=p5-nuke-jmcct ref=GF-33550 often=often name=JMC 1-1-3 ramp stack
if contact at=600,-1150,-416 name=Ramp trio flanks through the lobby
group 1 name=hostile: outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
group 1 for=anchor name=Des1re: rafters
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact throw=flash
post 1060 -950 -88
group 3 name=exodus hanes Ph33r: ramp-room boxes
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
plan ct often=never src=JMC era=2006 conf=well id=p5-nuke-flank ref=GF-33550 name=Ramp trio flanks through the lobby
group 1 name=Outside holds
stop 720 -1450 -416 do=hold on=contact
post 750 -1600 -416
group 1 name=Rafters
stop 1060 -950 -88 do=hold on=contact throw=flash
post 1060 -950 -88
group 3 job=flank name=Ramp: radio, lobby, hit from behind
stop 350 250 -417
stop 150 -300 -416
stop -120 -600 -416
stop -250 -950 -416 throw=flash
stop 240 -775 -416
stop 680 -775 -416
post 680 -775 -416
plan ct src=SK era=2005 conf=common id=p5-nuke-tbagg ref=GF-37928 name=Webster aggressive (SK)
if contact at=240,-950,-408 name=Ramp trio flanks through the lobby
group 1 for=anchor name=#1 floor: smoke hut corner, hut boxes
stop 3200 -500 -352
stop 750 -1600 -416
stop 600 -1150 -416 throw=smoke
stop 850 -850 -416
stop 680 -775 -416 do=hold on=contact throw=flash,flash
post 600 -1150 -416
group 1 name=#2 main: flash outside, then squeaky
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416 throw=flash
stop 600 -1150 -416 do=hold on=contact throw=flash
post 750 -1600 -416
group 1 name=#3 ladder: flash the hut every round
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact throw=flash,flash
post 1060 -950 -88
group 2 name=Ramp pair: push and spam
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 do=hold on=contact
post 350 250 -417
plan ct src=fnatic era=2006 conf=well id=p5-nuke-fnct ref=GF-33376 often=rarely name=fnatic 3 upper 2 ramp
group 1 name=dsn: lone aggressive ramp peeker
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 do=hold on=contact throw=flash
post 350 250 -417
group 1 for=rotator name=f0rest: deagle, rotator
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact throw=flash
post 380 -1350 -416
group 2 name=Tentpole cArn: floor, nades primed
stop 3200 -500 -352
stop 750 -1600 -416
stop 600 -1150 -416 throw=smoke
stop 850 -850 -416
stop 680 -775 -416 do=hold on=contact throw=flash
post 600 -1150 -416
post 680 -775 -416
group 1 for=anchor name=Archi: passive rafters
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact throw=smoke,flash
post 1060 -950 -88
plan ct often=rarely src=GotFrag-Webster era=2007 conf=common id=p5-nuke-tbpass ref=GF-37928 name=Webster passive: concede upper
group 1 name=Garage behind the pipe
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416 do=hold on=contact
post 750 -1600 -416
group 1 name=Outside bait, spam squeaky
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
group 1 name=Heaven
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 1060 -950 -88
group 2 for=anchor name=Ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
plan ct when=broke buy=save src=Bootman era=2005 conf=common id=p6-nuke-ecomid ref=GF-29671 often=rarely name=Eco middle squeeze
group 3 gun=save name=Best spawns: ramp room to lobby, HEs
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 throw=he
stop -120 -600 -416
stop -250 -950 -416 do=hold on=contact
post -250 -950 -416
group 2 gun=save name=Last two: outside, hut window, squeaky
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 throw=he
stop 240 -775 -416
stop -250 -950 -416 do=hold on=contact
post 240 -950 -408
plan t when=pistol src=GotFrag-Webster era=2007 conf=common id=p5-nuke-tbp-delay ref=GF-37928 name=Webster pistol delayed upper
group 3 for=bomb name=Out of squeaky after the CT nades
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=30
stop 240 -775 -416 throw=flash
stop 680 -775 -416
post 680 -775 -416
post 600 -1150 -416
group 2 name=Out of the hut
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=30
stop 240 -950 -408 throw=flash
stop 680 -775 -416
stop 850 -850 -416
post 850 -850 -416
plan t when=pistol src=GotFrag-Webster era=2007 conf=common id=p5-nuke-tbp-131 ref=GF-37928 name=Webster pistol 1-3-1 fast upper
group 3 for=bomb name=Out of the hut for the rafter CT
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
post 850 -850 -416
group 1 name=#4: delayed ramp vs a radio flank
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=hold until=30
stop 350 250 -417
post 150 -300 -416
group 1 name=#5: USP and flash to the nook
stop -2700 -650 -416
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416 throw=flash
stop 600 -1150 -416
post 750 -1600 -416
plan t when=pistol src=3D era=2005 conf=well id=p5-nuke-3dp ref=GF-29834 name=3D pistol fake ramp, upper
group 1 job=bait name=Fake ramp rush, hold T mid
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 throw=flash
stop 350 250 -417 do=hold for=4
stop 150 -300 -416
stop -120 -600 -416 do=hold until=40
post -120 -600 -416
group 2 name=shaG Method: outside rock
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=hold until=35
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416
post 750 -1600 -416
group 2 for=bomb name=Hut flashes, take upper
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408 do=wait until=35 throw=flash,flash
stop 680 -775 -416
post 680 -775 -416
post 850 -850 -416
plan t src=mousesports era=2005 conf=well id=p5-nuke-mouz ref=GF-30655 name=mousesports inner tactic
group 1 name=Outside
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=hold until=40
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416
post 750 -1600 -416
group 1 name=Hut
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408 do=hold until=40
stop 680 -775 -416
post 850 -850 -416
group 3 for=bomb name=Flash the door, mass flashes out of it
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=40 throw=flash
stop 240 -775 -416 throw=flash,flash,flash
stop 680 -775 -416
stop 600 -1150 -416
post 680 -775 -416
post 600 -1150 -416
plan t when=pistol src=mousesports era=2005 conf=well id=p5-nuke-mouzp ref=GF-30655 name=mousesports pistol slow ramp
group 4 move=walk for=bomb name=Slow ramp
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait until=35 throw=flash
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
stop 650 -900 -768
post 650 -900 -768
post 450 -650 -768
group 1 for=lurk name=Lobby flank
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=55
post -250 -950 -416
plan t src=WEW era=2005 conf=well id=p5-nuke-wew ref=GF-6171 name=WEW 1-3-1 wait then go
group 3 for=bomb name=Inside: hit upper
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=45 throw=flash
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
post 850 -850 -416
group 1 name=Dias: rotator watch
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=hold until=60
post 150 -300 -416
group 1 name=Habibi: outside flank
stop -2700 -650 -416
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=hold until=60
post 300 -2100 -416
plan t often=rarely src=JMC era=2006 conf=well id=p5-nuke-jmc-out ref=GF-33550 name=JMC outside slow
group 1 name=hostile: outer wall
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=hold until=50
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416
post 750 -1600 -416
group 3 for=bomb name=Red rock, outside hut
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=wait until=50 throw=smoke
stop 950 -1900 -416 throw=flash
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
post 600 -1150 -416
post 680 -775 -416
group 1 for=lurk name=Des1re: lobby flank
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=70
post -250 -950 -416
plan t src=fnatic era=2006 conf=well id=p5-nuke-fnae ref=GF-33376 name=fnatic anti-eco: scout ramp
group 1 name=dsn: scouts ramp
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416
stop 350 250 -417 do=hold until=30
post 350 250 -417
group 2 name=cArn Archi: outside
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=wait until=40
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
post 750 -1600 -416
group 2 for=bomb name=Group, hit upper
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=40
stop 240 -775 -416 throw=flash
stop 680 -775 -416
post 680 -775 -416
plan t src=GotFrag-Webster era=2007 conf=common id=p5-nuke-tbup ref=GF-37928 often=rarely name=Webster upper rush
group 1 job=entry name=#1: smoke squeaky, out the hut
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 throw=smoke
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 850 -850 -416
group 2 name=#2 #3: flash main and the vent, in
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 throw=flash,flash
stop 680 -775 -416
stop 600 -1150 -416
post 600 -1150 -416
group 1 for=bomb name=#4 bomb: flash radio, top of ladder
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 throw=flash
stop 240 -775 -416 throw=flash
stop 680 -775 -416
post 680 -775 -416
group 1 name=#5: outside to the nook
stop -2700 -650 -416
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416
post 750 -1600 -416
plan ct when=broke buy=save src=Bootman era=2005 conf=common id=p6-nuke-ecoout ref=GF-29671 often=rarely name=Eco outside squeeze
group 3 gun=save name=Best spawns: outside, HE close outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 950 -1900 -416
stop 300 -2100 -416 throw=he
stop -450 -1700 -416 do=hold on=contact
post 300 -2100 -416
group 2 gun=save name=Last two: fake the hut-window HEs
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 throw=he
stop 240 -775 -416 do=hold on=contact
post 680 -775 -416
plan ct often=rarely src=JMC era=2006 conf=well id=p5-nuke-jmc4 ref=GF-33550 name=JMC 4 upper
group 2 name=Ph33r hanes: enter by main
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 do=hold on=contact
post 600 -1150 -416
group 1 name=exodus: flash the hut, drop
stop 3200 -500 -352
stop 750 -1600 -416
stop 600 -1150 -416 throw=flash
stop 850 -850 -416
stop 680 -775 -416 do=hold on=contact
post 850 -850 -416
group 1 name=Des1re: spot outside from the rafters
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 1060 -950 -88
group 1 for=anchor need=1 name=hostile: alone on ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact throw=flash
post 525 -250 -641
plan ct when=broke buy=save src=Rival era=2004 conf=well id=p5-nuke-rivaleco ref=GF-5861 name=Rival eco deagle rush
group 3 gun=save name=Via squeaky
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416
stop 240 -775 -416
stop -250 -950 -416 do=hold on=contact
post -250 -950 -416
group 1 gun=save name=Via the hut
stop 3200 -500 -352
stop 750 -1600 -416
stop 600 -1150 -416
stop 850 -850 -416
stop 680 -775 -416
stop 240 -950 -408
stop -250 -950 -416 do=hold on=contact
post 240 -950 -408
group 1 gun=save name=Via ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416
stop -120 -600 -416 do=hold on=contact
post 150 -300 -416
plan ct src=Rival era=2004 conf=well id=p5-nuke-rivalct ref=GF-5861 often=often name=Rival 2 ramp 2 upper outside colt
group 2 for=anchor name=masternook hanes: ramp, flash the box
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact throw=flash
post 525 -250 -641
group 1 name=exodus: rafters, spot the shed
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 1060 -950 -88
group 1 name=medias: rafters, flash, drop to boxes
stop 3200 -500 -352
stop 750 -1600 -416
stop 600 -1150 -416 do=hold on=contact throw=flash
post 600 -1150 -416
group 1 name=ph33r: outside colt
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416 throw=flash
stop 720 -1450 -416 do=hold on=contact throw=he
post 1100 -1650 -416
plan ct src=3D era=2005 conf=well id=p5-nuke-3dct ref=GF-29834 name=3D ramp anchor, floating outside
group 2 for=anchor name=Volcano Rambo: ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 do=hold until=20 on=contact throw=flash
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
group 1 name=shaG: outside floater
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
group 1 name=Dominator: inside, spam through squeaky
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416 do=hold on=contact throw=flash
post 600 -1150 -416
group 1 name=Method: rafters floating
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 1060 -950 -88
plan ct src=mousesports era=2005 conf=well id=p5-nuke-mouzct ref=GF-30655 name=mousesports 1 ramp
group 1 for=anchor need=1 name=Roman: solo ramp, flanks fast
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
group 1 name=Gore: top of the hut
stop 3200 -500 -352
stop 750 -1600 -416
stop 600 -1150 -416
stop 850 -850 -416
stop 680 -775 -416
stop 240 -950 -408 do=hold on=contact
post 680 -775 -416
group 1 name=Papst: floor from outside, flash primed
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416 do=hold on=contact throw=flash
post 600 -1150 -416
group 2 name=Blizzard: above the ladder, garage
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 1060 -950 -88
plan ct when=pistol src=mousesports era=2005 conf=well id=p5-nuke-mouzctp ref=GF-30655 name=mousesports pistol 2-1-2
group 2 name=Outside stack
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
group 2 for=anchor name=Ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
group 1 name=Rafters on the hut
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 1060 -950 -88
plan ct src=WEW era=2005 conf=well id=p5-nuke-wewct ref=GF-6171 name=WEW 2005 2 ramp 2 upper 1 out
group 1 name=Wilson: ramp boxes peeking radio
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 do=hold on=contact
post 350 250 -417
group 1 for=anchor name=Habibi: left wall, wall spam
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
group 2 name=Jout Loh: climb, flash the hut first
stop 3200 -500 -352
stop 750 -1600 -416
stop 600 -1150 -416 throw=flash
stop 850 -850 -416
stop 680 -775 -416 do=hold on=contact
post 850 -850 -416
group 1 name=Dias: outside colt
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
plan ct often=rarely src=fnatic era=2006 conf=well id=p5-nuke-fnct-mix ref=GF-33376 name=fnatic mix 3 outside 2 ramp
group 2 name=Tentpole Archi: red box
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
group 1 name=cArn: catwalk
stop 3200 -500 -352
stop 1700 -1500 -416
stop 720 -1450 -416 do=hold on=contact
post 750 -1600 -416
group 1 name=f0rest: lower, waits at the vents
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
stop 450 -650 -768 do=hold on=contact
post 450 -650 -768
group 1 for=anchor name=dsn: ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
plan ct when=pistol src=fnatic era=2006 conf=well id=p5-nuke-fnct-p ref=GF-33376 name=fnatic pistol concede upper
group 1 name=Archi: spots from the rafters
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 1060 -950 -88
group 2 for=anchor name=dsn f0rest: ramp boxes
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
group 2 name=Tentpole cArn: outside crossfire
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
plan ct src=JMC era=2006 conf=well id=p5-nuke-jmcae ref=GF-33550 name=JMC anti-eco 1-2-2
group 1 name=Out
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 720 -1450 -416 do=hold on=contact throw=he
post 1100 -1650 -416
group 2 name=Upper
stop 3200 -500 -352
stop 750 -1600 -416
stop 600 -1150 -416
stop 850 -850 -416
stop 680 -775 -416 do=hold on=contact throw=he
post 850 -850 -416
group 2 for=anchor name=Ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact throw=he
post 525 -250 -641
plan ct when=pistol src=GotFrag-Webster era=2007 conf=common id=p6-nuke-tbpistol ref=GF-37928 name=Webster pistol flexible
group 2 for=anchor name=Ramp: one over, one under
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact throw=he
post 525 -250 -641
group 2 name=Top of the ladder: squeaky, hut door
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 1060 -950 -88
group 1 name=Outside from the spawn boxes
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 720 -1450 -416 do=hold on=contact
post 750 -1600 -416
plan ct when=broke buy=save src=UK era=2007 conf=common id=p6-nuke-ukflash ref=GF-37928 often=rarely name=Eco UK lobby flash
group 1 gun=save name=#1: two flashes into the lobby
stop 3200 -500 -352
stop 750 -1600 -416
stop 600 -1150 -416
stop 850 -850 -416
stop 680 -775 -416 throw=flash,flash
stop 240 -950 -408
stop -250 -950 -416 do=hold on=contact
post 240 -950 -408
group 2 gun=save name=#2 #4: squeaky into the lobby
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416
stop 240 -775 -416
stop -250 -950 -416 do=hold on=contact
post -250 -950 -416
group 2 gun=save name=#3 #5: the lobby via ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416
stop -120 -600 -416 do=hold on=contact
post 150 -300 -416
plan t often=rarely src=GX era=2003 conf=well id=p4-mp-gx-nuke-t ref=GF-5263 name=GX wait outside for a pick
group 3 for=bomb name=Mid choke outside upper
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=hold until=70
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
post 600 -1150 -416
group 2 name=Lobby
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=70
stop 240 -775 -416
stop 680 -775 -416
post 680 -775 -416
plan t when=broke buy=save src=GX era=2003 conf=well id=p4-mp-gx-nuke-save ref=GF-5263 name=GX save ramp rush
group 5 for=bomb name=Quick ramp rush
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 throw=flash
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
stop 650 -900 -768
post 650 -900 -768
post 450 -650 -768
plan t src=TEC era=2003 conf=well id=p4-mp-tec-nuke-t ref=GF-5266 name=TEC outside, vents to lower
group 4 for=bomb name=Rush outside, drop down the vents
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 throw=smoke
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 380 -1350 -416
stop 650 -900 -768
post 650 -900 -768
post 1225 -980 -752
group 1 for=lurk name=Lobby flank
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=50
post -250 -950 -416
plan t deadline=85 src=4Kings era=2003 conf=well id=p4-mp-4k-nuke-t ref=GF-5267 name=4K outside, ramp, then upper
group 2 for=bomb name=Outside first
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=hold until=40
stop 950 -1900 -416
stop 1100 -1650 -416 do=wait until=60
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416
post 680 -775 -416
post 600 -1150 -416
group 3 name=Hard at ramp, then back up
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 throw=flash,he
stop 350 250 -417 do=hold until=45
stop 150 -300 -416
stop -120 -600 -416
stop -250 -950 -416 do=wait until=60
stop 240 -775 -416 throw=flash
stop 680 -775 -416
post 850 -850 -416
plan t often=often src=zEx era=2003 conf=well id=p4-mp-zex-nuke-t ref=GF-5269 name=zEx outside man, split upper
group 1 name=Outside, rushes into the site
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416
stop 1100 -1650 -416 do=wait
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416
post 600 -1150 -416
group 2 for=bomb name=Hut
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait throw=flash
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
group 2 name=Squeaky
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait throw=flash
stop 240 -775 -416 throw=flash
stop 680 -775 -416
post 850 -850 -416
plan t when=broke buy=save often=rarely src=TEC era=2003 conf=well id=p4-mp-tec-save ref=GF-5266 name=TEC save: stack in spawn
group 5 gun=save name=Stack in spawn
stop -2600 -900 -414
stop -2700 -650 -416 do=hold
post -2700 -650 -416
plan ct src=GX era=2003 conf=well id=p4-mp-gx-nuke-ct ref=GF-5263 name=GX ramp hold, AWP outside
group 1 for=anchor need=1 name=Method: ramp room
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
group 1 for=awp gun=awp name=Kye: AWP outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 720 -1450 -416 do=hold on=contact
post 1100 -1650 -416
group 2 name=Upper
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 do=hold on=contact
post 600 -1150 -416
group 1 name=Rafters
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 1060 -950 -88
plan ct src=GG era=2003 conf=well id=p4-mp-gg-nuke-ct ref=GF-5264 often=rarely name=GG rafters AWP watches outside
group 2 for=anchor name=Oligan Orgy: ramp room
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
group 1 for=awp gun=awp name=Sniper: AWP above the ladder
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 1060 -950 -88
group 2 name=Mayers Subaru: upper, hut and doors
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 do=hold on=contact
post 600 -1150 -416
post 850 -850 -416
plan ct src=4Kings era=2003 conf=well id=p4-mp-4k-nuke-ct ref=GF-5267 name=4K rafters, ramp, outside joins upper
group 1 for=anchor name=Mangiacapra: rafters
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact throw=flash
post 1060 -950 -88
group 1 name=Harriman: ramp room
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact throw=he
post 525 -250 -641
group 1 for=rotator name=Migotti: outside, joins upper
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 720 -1450 -416 do=hold until=35 on=contact
stop 600 -1150 -416 do=hold on=contact
post 600 -1150 -416
group 2 name=Upper and ramp support
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 do=hold on=contact
post 680 -775 -416
plan ct when=pistol src=zEx era=2003 conf=well id=p4-mp-zex-nuke-ct ref=GF-5269 name=zEx pistol: ramp stack, retake upper
if contact at=680,-775,-416 name=zEx: retake upper
group 4 name=Stack ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
group 1 name=Outside spot
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 720 -1450 -416 do=hold on=contact
post 750 -1600 -416
plan ct often=never src=zEx era=2003 conf=well id=p4-mp-zex-nuke-rt ref=GF-5269 name=zEx: retake upper
group 3 job=flank name=Ramp up through radio and the lobby
stop 350 250 -417
stop 150 -300 -416
stop -120 -600 -416
stop -250 -950 -416 do=wait throw=flash
stop 240 -775 -416
stop 680 -775 -416
post 680 -775 -416
group 2 name=Up the ladder
stop 350 250 -417
stop 1100 -50 -416
stop 3200 -500 -352
stop 750 -1600 -416
stop 600 -1150 -416 do=wait throw=flash
stop 850 -850 -416
stop 680 -775 -416
post 850 -850 -416
plan ct often=rarely src=Team9 era=2003 conf=well id=p4-mp-t9-nuke-ct ref=GF-5271 name=Team9 four-man ramp rush
group 4 name=Ramp room rush
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 throw=flash,he
stop -120 -600 -416 do=hold until=30 on=contact
stop 150 -300 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
group 1 for=anchor need=1 name=Vesslan: above the ladder
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 1060 -950 -88
plan t when=pistol often=rarely src=compLexity era=2006 conf=well id=col06-nuke-tpistol1 name=compLexity pistol garage pick
group 2 name=Tyler Derek: squeaky room, ramp flank
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=40
stop 240 -775 -416 throw=he
stop 680 -775 -416
post 240 -775 -416
group 2 name=Corey Danny: outside to the garage
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416 do=wait
stop 600 -1150 -416
stop 680 -775 -416
post 600 -1150 -416
group 1 for=bomb name=Matt: bomb
stop -2700 -650 -416
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416 do=wait
stop 680 -775 -416
post 680 -775 -416
plan t deadline=80 often=rarely src=compLexity era=2006 conf=well id=col06-nuke-dz name=compLexity 4th round DZ
group 1 job=bait name=tr1p: fakes ramp
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 throw=flash,flash
stop 350 250 -417 do=hold for=8
post 350 250 -417
group 1 name=First spawn: squeaky, garage smoke
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 throw=flash,smoke
stop 680 -775 -416
post 600 -1150 -416
group 3 for=bomb name=Nade the ramp box, walk out the hut
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 throw=he
stop -120 -600 -416
stop -250 -950 -416 do=wait
stop 240 -950 -408
stop 680 -775 -416
post 680 -775 -416
post 850 -850 -416
post 1060 -950 -88
plan t deadline=82 often=rarely src=compLexity era=2006 conf=well id=col06-nuke-newsqueeze name=compLexity new squeeze
group 1 name=First spawn: squeaky, ramp corner
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 throw=flash
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416
stop 350 250 -417 do=wait throw=flash,flash
stop 638 200 -561
stop 525 -250 -641
stop 650 -900 -768
post 525 -250 -641
group 1 name=Tyler: squeaky spam, anti-drop flash
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait throw=he,flash
stop -120 -600 -416
stop 150 -300 -416 throw=flash
stop 350 250 -417
post 350 250 -417
group 2 job=entry name=Corey Danny: hut, upper, vents
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait throw=he,he
stop 240 -950 -408 throw=flash
stop 680 -775 -416
stop 380 -1350 -416
stop 650 -900 -768
post 650 -900 -768
post 1225 -980 -752
group 1 for=bomb name=Matt: bomb, lower
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait throw=he
stop 240 -950 -408
stop 680 -775 -416
stop 380 -1350 -416
stop 650 -900 -768
post 650 -900 -768
plan t deadline=80 often=rarely src=compLexity era=2006 conf=well id=col06-nuke-antidrop name=compLexity anti-drop spam
group 1 name=Justin: spam the rafters from staging
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=40
stop 240 -950 -408
stop 680 -775 -416
post 850 -850 -416
group 1 name=3rd spawn: flash into the rafters
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 600 -1150 -416
group 3 for=bomb name=Out of the hut and squeaky
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait throw=he
stop 240 -775 -416 throw=flash
stop 680 -775 -416
post 680 -775 -416
plan t when=pistol often=rarely src=compLexity era=2006 conf=well id=col06-nuke-tr1ppistol name=compLexity tr1p pistol
group 3 for=bomb name=First three: squeaky, vents, rafters
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 throw=flash,flash,he
stop 680 -775 -416
stop 380 -1350 -416
stop 650 -900 -768
post 650 -900 -768
post 1225 -980 -752
group 2 name=Rest: out the hut, follow
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait
stop 240 -950 -408
stop 680 -775 -416
stop 380 -1350 -416
stop 650 -900 -768
post 450 -650 -768
plan t when=pistol often=rarely src=compLexity era=2006 conf=well id=col06-nuke-41out name=compLexity pistol 4-1 outside
group 1 for=lurk name=Justin: squeaky smoke, flank
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 do=hold until=40 throw=smoke
stop -250 -950 -416 do=hold
post -250 -950 -416
group 4 for=bomb name=Outside together
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=wait
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416
post 680 -775 -416
post 600 -1150 -416
post 1060 -950 -88
plan t when=pistol often=rarely src=compLexity era=2006 conf=well id=col06-nuke-tpistol3 name=compLexity pistol radio camp
group 1 name=Matt: radio corner all round
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=hold
post 150 -300 -416
group 2 job=bait name=Corey Danny: outside, noise
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=hold until=40 throw=smoke,flash,he
stop 950 -1900 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
post 750 -1600 -416
group 2 move=walk for=bomb name=Justin Tyler: walk, read upper
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=40
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
plan t deadline=78 often=rarely src=compLexity era=2006 conf=well id=col06-nuke-tr1p name=compLexity tr1p strat
group 1 name=Tyler: smoke the radio entrance
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416 throw=smoke
stop 150 -300 -416 do=hold until=45
post 150 -300 -416
group 4 for=bomb name=Out the door, third has the bomb
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait throw=flash
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
post 850 -850 -416
post 600 -1150 -416
plan t deadline=78 often=rarely src=compLexity era=2006 conf=well id=col06-nuke-faketr1p name=compLexity fake tr1p, ramp rush
group 1 name=Best spawn: squeaky flashes, HE
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 throw=flash,flash,he
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416
stop 350 250 -417
stop 638 200 -561
post 638 200 -561
group 1 for=lurk name=Tyler: ramp smoke, radio camp
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=hold until=45 throw=smoke
post 150 -300 -416
group 1 job=entry name=Leader: first in alone
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait throw=flash
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
stop 450 -650 -768
post 450 -650 -768
group 2 for=bomb name=Justin and one: door nade, ramp
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 throw=he
stop -120 -600 -416
stop 150 -300 -416 do=wait throw=flash
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
stop 650 -900 -768
post 650 -900 -768
post 1225 -980 -752
plan ct often=rarely src=compLexity era=2006 conf=well id=col06-nuke-ctstaging name=compLexity staging rush
group 2 name=Upper: drop to the floor, flashes
stop 3200 -500 -352
stop 750 -1600 -416
stop 600 -1150 -416 throw=flash
stop 850 -850 -416
stop 680 -775 -416
stop 240 -950 -408 do=hold on=contact throw=flash,flash
post 680 -775 -416
group 2 for=anchor name=Ramp rush, aluminum stack
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 do=hold on=contact
post 350 250 -417
group 1 name=Worst spawn: watch squeaky
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416
stop -120 -600 -416 do=hold on=contact
post 150 -300 -416
plan ct when=pistol src=compLexity era=2006 conf=well id=col06-nuke-ctpistol name=compLexity pistol vents
if contact at=650,-900,-768 name=compLexity: lower, flank the ramp
group 1 for=anchor need=1 name=Danny: above the ladder, kit
stop 3200 -500 -352
stop 1060 -950 -88 do=hold on=contact
post 1060 -950 -88
group 2 name=Corey Tyler: camp the vents
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 380 -1350 -416 do=hold on=contact
post 380 -1350 -416
group 1 name=Justin: on the hut, outside
stop 3200 -500 -352
stop 750 -1600 -416
stop 600 -1150 -416
stop 850 -850 -416
stop 680 -775 -416
stop 240 -950 -408 do=hold on=contact
post 240 -950 -408
group 1 name=Matt: hut
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 do=hold on=contact
post 680 -775 -416
plan ct often=never src=compLexity era=2006 conf=well id=col06-nuke-ctpistol-rt name=compLexity: lower, flank the ramp
group 2 job=flank name=Matt Justin: flank through ramp
stop 680 -775 -416
stop 600 -1150 -416
stop 750 -1600 -416
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641 do=wait throw=flash
stop 650 -900 -768
post 525 -250 -641
group 2 name=Corey Tyler: down the vents
stop 380 -1350 -416 do=wait throw=flash
stop 650 -900 -768
post 650 -900 -768
group 1 name=Danny: retake lower with the kit
stop 1060 -950 -88
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641 do=wait
stop 450 -650 -768
stop 650 -900 -768
post 450 -650 -768
plan t deadline=45 src=demos-2008 era=all conf=well id=demo-nuke-1 name=Demo: upper through hut and main
group 3 for=bomb name=Hut
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=20
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
post 850 -850 -416
group 2 name=Main
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=20 throw=flash
stop 380 -1350 -416 throw=flash
stop 600 -1150 -416
stop 850 -850 -416
post 600 -1150 -416
post 850 -850 -416
plan t deadline=48 src=demos-2008 era=all conf=well id=demo-nuke-2 name=Demo: upper with an outside man
group 2 for=bomb name=Hut
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=24
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
group 2 name=Main
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=24 throw=flash
stop 380 -1350 -416 throw=flash
stop 600 -1150 -416
stop 850 -850 -416
post 850 -850 -416
group 1 name=Outside to garage
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416 do=wait until=24
stop 750 -1600 -416
stop 600 -1150 -416
post 750 -1600 -416
plan t deadline=62 src=demos-2008 era=all conf=well id=demo-nuke-3 name=Demo: upper show, ramp to lower
group 2 job=bait name=Upper show, back to ramp
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 throw=he
stop 240 -950 -408 do=hold until=24
stop 240 -775 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait until=36
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
post 525 -250 -641
group 3 for=bomb name=Ramp
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait until=36
stop 350 250 -417 throw=flash
stop 638 200 -561
stop 525 -250 -641
stop 650 -900 -768
post 650 -900 -768
post 450 -650 -768
plan t deadline=55 src=demos-2008 era=all conf=well id=demo-nuke-4 name=Demo: default, collapse lower
group 2 name=Upper, then ramp
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 do=hold until=20
stop -120 -600 -416
stop 150 -300 -416 do=wait until=32
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
stop 650 -900 -768
post 450 -650 -768
group 2 for=bomb name=Ramp
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait until=32
stop 350 250 -417 throw=flash
stop 638 200 -561
stop 525 -250 -641
stop 650 -900 -768
post 650 -900 -768
post 525 -250 -641
group 1 for=lurk name=Outside lurk
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 do=hold until=45
post 300 -2100 -416
plan t deadline=45 src=demos-2008 era=all conf=well id=demo-nuke-5 name=Demo: default, collapse upper
group 2 for=bomb name=Hut
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=22
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
group 1 name=Main
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=22 throw=flash
stop 380 -1350 -416
stop 600 -1150 -416
stop 850 -850 -416
post 850 -850 -416
group 1 name=Radio show, then squeaky
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=hold until=15
stop -120 -600 -416
stop 240 -775 -416 do=wait
stop 680 -775 -416
post 600 -1150 -416
group 1 name=Outside to garage
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416
stop 950 -1900 -416 do=wait until=22
stop 750 -1600 -416
stop 600 -1150 -416
post 750 -1600 -416
plan ct src=demos-2008 era=all conf=well id=demo-nuke-c1 often=rarely name=Demo 2-2-1
group 1 for=awp name=Heaven: flash and HE to hut
stop 3200 -500 -352
stop 1060 -950 -88 do=hold throw=flash,he
post 1060 -950 -88
group 1 name=A boxes from garage
stop 3200 -500 -352
stop 1700 -1500 -416
stop 750 -1600 -416 throw=he
stop 600 -1150 -416 do=hold on=contact throw=flash
post 680 -775 -416
group 1 name=North: flash radio
stop 3200 -500 -352
stop 1100 -50 -416 do=hold throw=flash
post 1100 -50 -416
group 1 name=Ramp top
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact throw=he
post 350 250 -417
group 1 for=anchor name=Outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 720 -1450 -416 do=hold on=contact
post 1700 -1500 -416
plan ct src=demos-2008 era=all conf=well id=demo-nuke-c2 often=rarely name=Demo 3-1-1
group 1 for=awp name=Heaven: flash and HE to hut
stop 3200 -500 -352
stop 1060 -950 -88 do=hold throw=flash,he
post 1060 -950 -88
group 1 name=A site
stop 3200 -500 -352
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 do=hold on=contact throw=flash
post 680 -775 -416
group 1 name=A boxes from garage
stop 3200 -500 -352
stop 1700 -1500 -416
stop 750 -1600 -416 throw=he
stop 600 -1150 -416 do=hold on=contact
post 600 -1150 -416
group 1 name=Ramp top: flash radio
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact throw=flash
post 350 250 -417
group 1 for=anchor name=Outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 720 -1450 -416 do=hold on=contact
post 1700 -1500 -416
plan ct often=often src=era-style era=all conf=inferred id=nuke-era-ct-centres name=Era-style: site centres
group 2 for=anchor name=A site centre
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416 do=hold on=contact
post 680 -775 -416
post 600 -1150 -416
group 1 name=Main and vents
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 720 -1450 -416 do=hold on=contact throw=flash
post 600 -1150 -416
group 1 for=rotator name=Ramp room
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416 do=hold on=contact
post 525 -250 -641
group 1 name=Lower B centre
stop 3200 -500 -352
stop 1100 -50 -416
stop 850 80 -416
stop 638 200 -561
stop 525 -250 -641
stop 650 -900 -768 do=hold on=contact
post 650 -900 -768
