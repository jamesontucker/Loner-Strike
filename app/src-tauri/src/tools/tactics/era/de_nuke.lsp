lsp 1
book t mix
book t pistol name=NoA pistol upper
book t won name=Anti-eco: start deep
book t lost name=Force upper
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
book t slump name=Spread
book t last name=NoA gun upper doors
book ct order
book ct pistol name=NoA pistol 3 ramp
book ct pistol name=CSS pistol
book ct won name=NoA anti-eco nade stack
book ct gun name=NoA 1-2-2
book ct gun name=NoA 2-1-2
book ct gun name=NoA 1-3-1
book ct gun name=CSS 2-2-1 floater
book ct gun name=NoA eco 3 upper 2 radio
book ct gun name=NoA ramp stack
book ct slump name=NoA 1-3-1
plan t when=pistol often=often src=NoA era=2007 conf=well id=nuke-t1 name=NoA pistol upper
group 1 job=flank name=Hut flash then outside
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -950 -408 do=wait throw=flash
stop 680 -775 -416
stop 600 -1150 -416
stop 750 -1600 -416
stop 1100 -1650 -416
post 1100 -1650 -416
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
plan t deadline=72 src=NoA era=2007 conf=well id=nuke-t4 name=NoA gun upper doors
group 3 for=bomb name=Squeaky
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=50 throw=smoke
stop 240 -775 -416 throw=flash,flash
stop 680 -775 -416
post 680 -775 -416
post 600 -1150 -416
group 2 name=Hut
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=50
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 850 -850 -416
plan t deadline=72 src=NoA era=2007 conf=well id=nuke-t4b name=NoA gun upper outside
group 3 for=bomb name=Outside
stop -2600 -900 -414
stop -1000 -1080 -416
stop -450 -1700 -416
stop 300 -2100 -416 throw=smoke
stop 950 -1900 -416
stop 1100 -1650 -416 do=wait until=52 throw=flash
stop 750 -1600 -416
stop 600 -1150 -416
stop 680 -775 -416
post 600 -1150 -416
post 750 -1600 -416
group 2 name=Inside
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=wait until=52
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
plan t deadline=70 src=NoA era=2007 conf=well id=nuke-t5 name=NoA ramp to lower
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
plan t deadline=75 src=NoA era=2007 conf=well id=nuke-t5b name=NoA slow lower
group 4 for=bomb name=Ramp
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416 do=wait until=55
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
stop 300 -2100 -416 do=wait until=45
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
group 2 for=bomb name=Lobby
stop -2700 -650 -416
stop -1000 -1080 -416
stop -250 -950 -416 do=hold until=55
stop 240 -950 -408 throw=flash
stop 680 -775 -416
post 680 -775 -416
plan t src=CSS era=all conf=well id=nuke-t8 name=Ramp pick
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
plan t deadline=72 src=CSS era=all conf=well id=nuke-t9 name=Squeaky execute to lower
group 3 for=bomb name=Squeaky
stop -2600 -900 -414
stop -1000 -1080 -416
stop -250 -950 -416
stop 240 -775 -416 do=wait until=50 throw=flash
stop -250 -950 -416
stop -120 -600 -416
stop 150 -300 -416
stop 350 250 -417
stop 638 200 -561
stop 525 -250 -641
stop 450 -650 -768
stop 650 -900 -768
post 1225 -980 -752
post 450 -650 -768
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
stop 350 250 -417 do=wait until=55 throw=flash
stop 638 200 -561
stop 525 -250 -641
post 525 -250 -641
plan t src=CSS era=all conf=well id=nuke-t10 name=Spread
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
plan t src=community era=all conf=low id=nuke-t11 name=Lower rush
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
plan ct when=pistol often=often src=NoA era=2007 conf=well id=nuke-ct-pistol name=NoA pistol 3 ramp
group 3 name=Ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417 do=hold on=contact
post 525 -250 -641
group 1 name=Heaven
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 850 -850 -416 do=hold on=contact
post 850 -850 -416
group 1 name=Outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 950 -1900 -416 do=hold on=contact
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
stop 350 250 -417 do=hold on=contact
post 525 -250 -641
group 1 name=Outside
stop 3200 -500 -352
stop 1700 -1500 -416
stop 950 -1900 -416 do=hold on=contact
post 1100 -1650 -416
plan ct when=broke buy=save src=NoA era=2007 conf=well id=nuke-ct-eco name=NoA eco 3 upper 2 radio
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
stop 350 250 -417 do=hold on=contact
post 525 -250 -641
plan ct when=broke buy=save src=NoA era=2007 conf=well id=nuke-ct-ramp name=NoA ramp stack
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
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 850 -850 -416 do=hold on=contact throw=he
post 850 -850 -416
group 2 name=Ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417 do=hold on=contact throw=flash,he
post 525 -250 -641
plan ct src=NoA era=2007 conf=well id=nuke-ct-122 name=NoA 1-2-2
group 1 name=Podezd
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416 do=hold on=contact
post 1100 -1650 -416
group 1 name=Heaven
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 850 -850 -416 do=hold on=contact
post 850 -850 -416
group 1 for=anchor name=Boxes facing hut
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416 do=hold on=contact
post 600 -1150 -416
group 2 name=Ramp
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417 do=hold on=contact
post 525 -250 -641
plan ct src=NoA era=2007 conf=well id=nuke-ct-212 name=NoA 2-1-2
group 1 name=Red box
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 950 -1900 -416 do=hold on=contact
post 1100 -1650 -416
group 1 name=Outside cover
stop 3200 -500 -352
stop 1700 -1500 -416 do=hold on=contact
post 1700 -1500 -416
group 1 for=anchor name=Heaven
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 850 -850 -416 do=hold on=contact
post 850 -850 -416
group 2 name=Ramp aggressive
stop 3200 -500 -352
stop 1100 -50 -416
stop 350 250 -417
stop 150 -300 -416 do=hold until=25 on=contact
stop 350 250 -417 do=hold on=contact
post 525 -250 -641
plan ct src=NoA era=2007 conf=well id=nuke-ct-131 name=NoA 1-3-1
group 1 name=Podezd
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416 do=hold on=contact
post 1100 -1650 -416
group 1 name=Upper by hut
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416 do=hold on=contact
post 600 -1150 -416
group 2 for=anchor name=Heaven
stop 3200 -500 -352
stop 1700 -1500 -416
stop 1100 -1650 -416
stop 750 -1600 -416
stop 600 -1150 -416
stop 850 -850 -416 do=hold on=contact
post 850 -850 -416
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
stop 350 250 -417 do=hold on=contact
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
stop 950 -1900 -416 do=hold on=contact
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
stop 350 250 -417 do=hold on=contact
post 525 -250 -641
