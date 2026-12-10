lsp 1
book t mix
book t pistol name=Pistol flash rush
book t won name=Anti-eco: start deep
book t lost name=Force left site
book t gun name=Tunnel wait, 3 straight 2 gate
book t gun name=Flash rush left site
book t gun name=AWP gallery pick, left ramp
book t gun name=Eco rush underpass
book t slump name=Tunnel wait, 3 straight 2 gate
book t last name=AWP gallery pick, left ramp
book ct mix
book ct pistol name=GameStar pistol (deagle sniper spot)
book ct won name=Anti-eco nade stack
book ct gun name=GameStar five roles
plan t deadline=75 src=GameStar era=2001 conf=well id=dust-gs-t1 name=Tunnel wait, 3 straight 2 gate
group 3 for=bomb name=Underpass
stop 1300 3450 -128
stop -900 2448 -162
stop -1051 2183 -192 do=hold until=25
stop -1100 1300 -192
stop -500 650 -142 throw=flash
stop -133 472 0
stop -86 -355 2
stop 350 -1650 64
post 350 -1650 64
post 650 -1200 65
group 2 name=Wooden gate
stop 1500 3100 -126
stop 700 2600 0
stop 0 2200 0 do=hold until=25
stop 175 1352 32
stop 574 628 0 throw=flash
stop -133 472 0
stop -86 -355 2
post -86 -355 2
plan t src=GameStar era=2001 conf=well id=dust-gs-t2 name=Flash rush left site
group 5 for=bomb name=Rush
stop 1500 3100 -126
stop 700 2600 0
stop 0 2200 0
stop 175 1352 32
stop 1000 1250 32 throw=flash
stop 1500 1050 0 throw=flash
stop 1950 600 0
post 1950 600 0
post 1500 1050 0
plan t deadline=75 src=GameStar era=2001 conf=well id=dust-gs-t3 name=AWP gallery pick, left ramp
group 1 for=awp gun=awp name=AWP
stop 1300 3450 -128
stop -900 2448 -162
stop -1051 2183 -192
stop -1100 1300 -192
stop -500 650 -142 do=hold until=40
stop -133 472 0
post -133 472 0
group 4 for=bomb name=Team
stop 1300 3450 -128
stop -900 2448 -162
stop -1051 2183 -192
stop -1100 1300 -192 do=wait until=40
stop -500 650 -142
stop -133 472 0 throw=flash
stop -86 -355 2
stop 650 -1200 65
stop 350 -1650 64
post 350 -1650 64
post 650 -1200 65
post -86 -355 2
plan t when=pistol src=GameStar era=2001 conf=well id=dust-gs-t2p name=Pistol flash rush
group 5 for=bomb name=Rush
stop 1500 3100 -126
stop 700 2600 0
stop 0 2200 0
stop 175 1352 32
stop 1000 1250 32 throw=flash
stop 1500 1050 0
stop 1950 600 0
post 1950 600 0
post 1500 1050 0
plan t when=broke buy=save src=era era=all conf=well id=eco-t-eco name=Eco rush underpass
group 5 name=Underpass
stop 1300 3450 -128
stop -900 2448 -162
stop -1051 2183 -192
stop -1100 1300 -192
stop -500 650 -142 do=wait throw=flash
stop -133 472 0
stop -86 -355 2
stop 350 -1650 64
post 350 -1650 64
plan t src=era era=all conf=well id=eco-t-antieco name=Anti-eco: start deep
group 3 for=bomb name=Tunnel
stop 1300 3450 -128
stop -900 2448 -162
stop -1051 2183 -192 do=hold until=40
stop -1100 1300 -192
stop -500 650 -142
stop -133 472 0
stop -86 -355 2
stop 350 -1650 64
post 350 -1650 64
group 2 name=Mid
stop 1500 3100 -126
stop 700 2600 0
stop 0 2200 0 do=hold until=40
stop 175 1352 32
post 175 1352 32
plan t buy=force src=era era=all conf=well id=eco-lost-pistol name=Force left site
group 5 for=bomb name=Rush
stop 1500 3100 -126
stop 700 2600 0
stop 0 2200 0
stop 175 1352 32
stop 1000 1250 32 do=wait throw=flash
stop 1500 1050 0
stop 1950 600 0
post 1950 600 0
post 1500 1050 0
plan ct src=GameStar era=2001 conf=well id=dust-gs-ct name=GameStar five roles
group 1 for=awp gun=awp name=Sniper
stop -400 -1700 64
stop -86 -355 2
stop -133 472 0
stop 300 600 0 do=hold on=contact
post -133 472 0
group 1 name=Rotator
stop -400 -1700 64
stop -86 -355 2
stop -133 472 0
stop 574 628 0 do=hold on=contact throw=flash
post 574 628 0
group 1 name=Front HE
stop -400 -1700 64
stop -86 -355 2
stop -133 472 0
stop -500 650 -142 do=hold on=contact throw=he
post -133 472 0
group 2 for=anchor name=Site cover
stop -400 -1700 64
stop -86 -355 2
stop -133 472 0
stop 574 628 0
stop 1950 600 0 do=hold on=contact throw=he
post 1950 600 0
post 1500 1050 0
plan ct when=pistol src=GameStar era=2001 conf=well id=dust-gs-ctp name=GameStar pistol (deagle sniper spot)
group 1 name=Front watch
stop -400 -1700 64
stop -86 -355 2
stop -133 472 0
stop 300 600 0 do=hold on=contact
post -133 472 0
group 1 name=Rotator
stop -400 -1700 64
stop -86 -355 2
stop -133 472 0
stop 574 628 0 do=hold on=contact
post 574 628 0
group 1 name=Front HE
stop -400 -1700 64
stop -86 -355 2
stop -133 472 0
stop -500 650 -142 do=hold on=contact throw=he
post -133 472 0
group 2 for=anchor name=Site cover
stop -400 -1700 64
stop -86 -355 2
stop -133 472 0
stop 574 628 0
stop 1950 600 0 do=hold on=contact
post 1950 600 0
plan ct src=era era=all conf=well id=eco-ct-antieco name=Anti-eco nade stack
group 2 name=Underpass HEs
stop -400 -1700 64
stop -86 -355 2
stop -133 472 0
stop -500 650 -142 do=hold on=contact throw=he
post -133 472 0
group 2 name=Gate HEs
stop -400 -1700 64
stop -86 -355 2
stop -133 472 0
stop 574 628 0
stop 1950 600 0
stop 1500 1050 0 do=hold on=contact throw=he
post 1950 600 0
group 1 name=B
stop -400 -1700 64
stop 350 -1650 64 do=hold on=contact
post 350 -1650 64
