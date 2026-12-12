lsp 1
book t mix
book t pistol name=B rush
book t pistol name=GameStar flash rush
book t won name=Anti-eco: start deep
book t lost name=Force B
book t gun name=Default A
book t gun name=Strong A halls
book t gun name=Fake A to B
book t gun name=B rush
book t gun name=Slow B
book t gun name=Fake B to A
book t gun name=Spread
book t gun name=Eco rush A halls
book t last name=Default A
book t gun name=GB split: mid into the connector
book t gun name=Fake mid, B after a pick
book t gun name=Demo: B through the halls
book t gun name=Demo: B through the halls
book t gun name=Demo: B through the halls
book t gun name=Demo: A through mid and the halls
book t gun name=Demo: A through mid and the halls
book t gun name=Demo: A through mid and the halls
book t gun name=Demo: mid show, B
book t gun name=Demo: default, collapse A
book t gun name=x6 4-1 A halls
book t gun name=compLexity cbble default
book t gun name=compLexity cbble fake default
book t gun name=compLexity anti hall stack
book t gun name=compLexity anti middle stack
book t gun name=compLexity storm
book ct mix
book ct pistol name=Pistol 3 B 2 A halls
book ct pistol name=Pistol 2 B 2 connector 1 tower
book ct won name=Anti-eco nade stack
book ct gun name=A setup
book ct gun name=B setup
book ct gun name=Back-of-B AWP, floater
book ct gun name=GameStar five roles
book ct pistol name=GB pistol A overstack
book ct gun name=compLexity cbble
book ct gun name=Demo 2-0-3
book ct gun name=Demo 2-0-3
book ct gun name=Demo 3-0-2
plan t deadline=70 src=CSS era=all conf=well id=cbble-t1 name=Default A
group 2 for=bomb name=A halls
stop 300 2100 30
stop -1500 2150 -89
stop -2031 1749 0
stop -3105 192 0 do=wait until=48 throw=smoke,smoke
stop -2850 -400 0
stop -2800 -1750 48
post -2800 -1750 48
post -2850 -400 0
group 1 for=awp gun=awp name=Mid AWP
stop 464 2256 -256
stop -1500 2150 -89
stop -1900 1200 0 do=hold until=50
stop -2256 276 -256
post -2256 276 -256
group 1 name=Mid
stop 464 2256 -256
stop -1500 2150 -89
stop -1900 1200 0
stop -2256 276 -256 do=wait until=48 throw=smoke
stop -2300 -300 -129
stop -2250 -850 0
post -2250 -850 0
group 1 for=lurk name=B halls flank
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0 do=hold until=48
stop -550 -100 0
post -550 -100 0
plan t deadline=70 src=CSS era=all conf=well id=cbble-t2 name=Strong A halls
group 3 for=bomb name=A halls
stop 300 2100 30
stop -1500 2150 -89
stop -2031 1749 0
stop -3105 192 0 do=wait until=48 throw=smoke,flash
stop -2850 -400 0
stop -2800 -1750 48
post -2800 -1750 48
post -2850 -400 0
group 1 for=awp gun=awp name=Mid AWP
stop 464 2256 -256
stop -1500 2150 -89
stop -1900 1200 0
stop -2256 276 -256 do=hold until=48 throw=smoke
post -2300 -300 -129
group 1 name=Flank then mid
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0 do=hold until=40
stop -300 1500 0
stop -1500 2150 -89
stop -1900 1200 0
stop -2256 276 -256
post -2256 276 -256
plan t deadline=72 src=CSS era=all conf=well id=cbble-t3 name=Fake A to B
group 2 name=A fake
stop 300 2100 30
stop -1500 2150 -89
stop -2031 1749 0
stop -3105 192 0 do=wait until=40 throw=smoke,flash
stop -2031 1749 0
stop -1500 2150 -89
stop -300 1500 0
stop -775 618 0
stop -550 -100 0
stop 1070 -1040 -128
post 1070 -1040 -128
group 1 job=bait name=Mid distract
stop 464 2256 -256
stop -1500 2150 -89
stop -1900 1200 0 do=hold until=48
stop -2256 276 -256
post -2256 276 -256
group 1 name=Mid to B
stop 464 2256 -256
stop -1500 2150 -89
stop -1900 1200 0 do=wait until=40
stop -1500 2150 -89
stop -300 1500 0
stop -775 618 0
stop -150 -300 8
stop 1070 -1040 -128
post 1200 -1300 -128
group 1 for=bomb name=B
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0 do=wait until=46
stop -550 -100 0 throw=flash
stop 1070 -1040 -128
post 1070 -1040 -128
post -550 -100 0
plan t src=CSS era=all conf=well id=cbble-t4 name=B rush
group 3 for=bomb name=Platform
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0
stop -550 -100 0 throw=flash
stop 1070 -1040 -128
stop 1200 -1300 -128
post 1070 -1040 -128
post 1200 -1300 -128
group 2 name=Grass
stop 300 2100 30
stop -300 1500 0
stop -775 618 0
stop -150 -300 8
stop 1070 -1040 -128 throw=smoke
post -600 -1000 -128
plan t deadline=72 src=CSS era=all conf=well id=cbble-t5 name=Slow B
group 4 move=walk for=bomb name=B
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0
stop -550 -100 0 do=wait until=45 throw=smoke
stop -150 -300 8 do=wait until=48 throw=smoke,smoke,flash
stop 1070 -1040 -128
post 1070 -1040 -128
post 1200 -1300 -128
post -600 -1000 -128
group 1 job=bait name=A distract
stop 300 2100 30
stop -1500 2150 -89
stop -2031 1749 0
stop -3105 192 0 do=hold until=50
post -3105 192 0
plan t deadline=78 src=CSS era=all conf=well id=cbble-t6 name=Fake B to A
group 4 for=bomb name=B then mid
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0
stop -550 -100 0 do=wait until=40 throw=flash
stop -775 618 0
stop -300 1500 0
stop -1500 2150 -89
stop -1900 1200 0
stop -2256 276 -256 throw=flash
stop -2300 -300 -129
stop -2250 -850 0 throw=flash
stop -2800 -1750 48
post -2800 -1750 48
post -2250 -850 0
group 1 for=awp gun=awp name=Tower pick
stop 300 2100 30
stop -1091 2550 128 do=hold until=50
stop -1500 2150 -89
stop -2031 1749 0
stop -3105 192 0
stop -2850 -400 0
post -2850 -400 0
plan t src=CSS era=all conf=well id=cbble-t7 often=rarely name=Spread
finish name=Strong A halls
finish name=Slow B
group 2 name=A halls
stop 300 2100 30
stop -1500 2150 -89
stop -2031 1749 0 do=hold until=50
group 1 for=awp gun=awp name=Mid AWP
stop 464 2256 -256
stop -1500 2150 -89
stop -1900 1200 0 do=hold until=50
group 2 name=B
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0 do=hold until=50
plan t src=GameStar era=2001 conf=well id=cbble-gamestar name=GameStar flash rush
group 5 for=bomb name=Rush
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0
stop -550 -100 0 throw=flash,flash
stop 1070 -1040 -128
post 1070 -1040 -128
post 1200 -1300 -128
plan t when=broke buy=save src=era era=all conf=well id=eco-t-eco name=Eco rush A halls
group 5 name=A halls
stop 300 2100 30
stop -1500 2150 -89
stop -2031 1749 0
stop -3105 192 0 do=wait throw=flash
stop -2850 -400 0
stop -2800 -1750 48
post -2800 -1750 48
post -2850 -400 0
plan t src=era era=all conf=well id=eco-t-antieco name=Anti-eco: start deep
group 3 for=bomb name=A halls
stop 300 2100 30
stop -1500 2150 -89 do=hold until=40
stop -2031 1749 0
stop -3105 192 0
stop -2850 -400 0
stop -2800 -1750 48
post -2800 -1750 48
group 2 name=B halls
stop 464 2256 -256
stop -300 1500 0 do=hold until=40
stop -775 618 0
post -775 618 0
plan t buy=force src=era era=all conf=well id=eco-lost-pistol name=Force B
group 5 for=bomb name=B
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0
stop -550 -100 0 do=wait throw=flash
stop 1070 -1040 -128
post 1070 -1040 -128
post 1200 -1300 -128
plan ct when=pistol often=often src=CSS era=all conf=well id=cbble-ct-p1 name=Pistol 3 B 2 A halls
group 2 name=B
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop 1070 -1040 -128 do=hold on=contact
post -600 -1000 -128
group 1 name=B, falls back to A
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop 1070 -1040 -128 do=hold until=35 on=contact
stop -600 -1000 -128
stop -1391 -1051 -64
stop -2350 -1300 0
stop -2800 -1750 48 do=hold on=contact
post -2800 -1750 48
group 2 name=A halls
stop -2350 -1300 0
stop -2800 -1750 48
stop -2850 -400 0 do=hold on=contact
post -2800 -1750 48
plan ct when=pistol src=CSS era=all conf=well id=cbble-ct-p2 name=Pistol 2 B 2 connector 1 tower
group 2 name=B
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop 1070 -1040 -128 do=hold on=contact
post -600 -1000 -128
group 1 name=Connector A side
stop -2350 -1300 0
stop -2250 -850 0 do=hold on=contact
post -2250 -850 0
group 1 name=Connector B side
stop -2350 -1300 0
stop -1391 -1051 -64 do=hold on=contact
post -1391 -1051 -64
group 1 name=Tower spot
stop -2350 -1300 0
stop -2800 -1750 48
stop -2850 -400 0
stop -3105 192 0 do=hold on=contact
post -2800 -1750 48
plan ct src=CSS era=all conf=well id=cbble-ct-A name=A setup
group 1 for=anchor name=A halls
stop -2350 -1300 0
stop -2800 -1750 48
stop -2850 -400 0 do=hold on=contact
post -2800 -1750 48
group 1 name=Mid
stop -2350 -1300 0
stop -2250 -850 0
stop -2300 -300 -129 do=hold on=contact
post -2250 -850 0
group 2 name=B
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop 1070 -1040 -128 do=hold on=contact
post -600 -1000 -128
group 1 name=Connector
stop -2350 -1300 0
stop -1391 -1051 -64 do=hold on=contact
post -1391 -1051 -64
plan ct src=CSS era=all conf=well id=cbble-ct-B name=B setup
group 2 for=anchor name=A halls
stop -2350 -1300 0
stop -2800 -1750 48
stop -2850 -400 0 do=hold on=contact
post -2800 -1750 48
group 1 name=Mid
stop -2350 -1300 0
stop -2250 -850 0
stop -2300 -300 -129 do=hold on=contact
post -2250 -850 0
group 2 name=B
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop 1070 -1040 -128 do=hold on=contact
post -600 -1000 -128
plan ct src=CSS era=all conf=well id=cbble-ct-awp name=Back-of-B AWP, floater
group 1 for=awp gun=awp name=Back of B AWP
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop 1070 -1040 -128
stop 1200 -1300 -128 do=hold on=contact
post 1070 -1040 -128
group 1 name=Floater
stop -2350 -1300 0
stop -1391 -1051 -64 do=hold on=contact
post -1391 -1051 -64
group 2 for=anchor name=A halls
stop -2350 -1300 0
stop -2800 -1750 48
stop -2850 -400 0 do=hold on=contact
post -2800 -1750 48
group 1 name=Mid
stop -2350 -1300 0
stop -2250 -850 0
stop -2300 -300 -129 do=hold on=contact
post -2250 -850 0
plan ct src=GameStar era=2001 conf=well id=cbble-gamestar-ct name=GameStar five roles
group 1 name=Corridor M4 + HE
stop -2350 -1300 0
stop -2800 -1750 48
stop -2850 -400 0 do=hold on=contact throw=he
post -2800 -1750 48
group 1 name=Forward scout
stop -2350 -1300 0
stop -2250 -850 0
stop -2300 -300 -129
stop -2256 276 -256 do=hold until=30 on=contact
stop -2300 -300 -129 do=hold on=contact
post -2250 -850 0
group 2 name=Second site
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop 1070 -1040 -128 do=hold on=contact throw=flash
post -600 -1000 -128
group 1 name=Broken door
stop -2350 -1300 0
stop -1391 -1051 -64 do=hold on=contact
post -1391 -1051 -64
plan ct src=era era=all conf=well id=eco-ct-antieco name=Anti-eco nade stack
group 2 name=A halls HEs
stop -2350 -1300 0
stop -2800 -1750 48
stop -2850 -400 0 do=hold on=contact throw=he
post -2800 -1750 48
group 1 name=Mid
stop -2350 -1300 0
stop -2250 -850 0
stop -2300 -300 -129 do=hold on=contact throw=he
post -2250 -850 0
group 2 name=B HEs
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop 1070 -1040 -128 do=hold on=contact throw=he
post -600 -1000 -128
plan t deadline=80 src=GB era=2005 conf=well id=p6-cb-gb-split ref=GF-29255 often=rarely name=GB split: mid into the connector
group 1 name=B halls hold
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0 do=hold until=55
stop -550 -100 0
stop 1070 -1040 -128
post -550 -100 0
group 2 job=flank name=Mid, turn left into the connector
stop 300 2100 30
stop -1500 2150 -89
stop -1900 1200 0
stop -2256 276 -256 do=wait until=50 throw=flash
stop -2300 -300 -129
stop -2250 -850 0
stop -1391 -1051 -64
stop -600 -1000 -128 throw=flash
stop 1070 -1040 -128
post -600 -1000 -128
post -1391 -1051 -64
group 2 for=bomb name=B halls, bomb
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0 do=wait until=50
stop -550 -100 0 throw=flash
stop 1070 -1040 -128
stop 1200 -1300 -128
post 1070 -1040 -128
post 1200 -1300 -128
plan t deadline=78 src=x6tence era=2005 conf=well id=p6-cb-fakemid ref=GF-29255 often=rarely name=Fake mid, B after a pick
group 2 job=bait name=Mid show
stop 300 2100 30
stop -1500 2150 -89
stop -1900 1200 0 do=hold until=45 throw=smoke,flash
stop -2256 276 -256
post -2256 276 -256
group 3 for=bomb name=B
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0 do=wait until=45
stop -550 -100 0 throw=flash
stop -150 -300 8
stop 1070 -1040 -128
post 1070 -1040 -128
post 1200 -1300 -128
post -600 -1000 -128
plan t deadline=75 src=x6tence era=2005 conf=well id=p6-cb-x6t ref=GF-29255 name=x6 4-1 A halls
group 4 for=bomb name=A halls stack
stop 300 2100 30
stop -1500 2150 -89
stop -2031 1749 0
stop -3105 192 0 do=wait until=50 throw=smoke,smoke,flash
stop -2850 -400 0
stop -2800 -1750 48
post -2800 -1750 48
post -2850 -400 0
post -2250 -850 0
group 1 for=lurk name=B halls watch
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0 do=hold until=55
post -550 -100 0
plan ct often=rarely src=x6tence era=2005 conf=well id=p6-cb-x6ct ref=GF-29255 name=x6 4-1, one in the connector
group 2 for=anchor name=A halls
stop -2350 -1300 0
stop -2800 -1750 48
stop -2850 -400 0 do=hold on=contact
post -2800 -1750 48
group 1 name=Mid
stop -2350 -1300 0
stop -2250 -850 0
stop -2300 -300 -129 do=hold on=contact
post -2250 -850 0
group 1 name=A site
stop -2350 -1300 0
stop -2800 -1750 48 do=hold on=contact
post -2800 -1750 48
group 1 for=rotator need=1 name=Connector
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128 do=hold on=contact
post -600 -1000 -128
plan ct when=pistol src=GB era=2005 conf=well id=p6-cb-gbct ref=GF-29255 name=GB pistol A overstack
group 2 name=A halls
stop -2350 -1300 0
stop -2800 -1750 48
stop -2850 -400 0 do=hold on=contact
post -2800 -1750 48
group 2 for=rotator name=A, near the connector
stop -2350 -1300 0
stop -2250 -850 0 do=hold on=contact
post -2800 -1750 48
group 1 for=anchor name=B from the back
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop 1070 -1040 -128
stop 1200 -1300 -128 do=hold on=contact
post 1070 -1040 -128
plan ct src=compLexity era=2005 conf=well id=p6-cb-colct ref=GF-30700 name=compLexity cbble
group 1 for=awp gun=awp name=Warden: AWP back of the site
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop 1070 -1040 -128
stop 1200 -1300 -128 do=hold on=contact
post 1070 -1040 -128
group 1 name=Sunman: bottom of the ramp
stop -2350 -1300 0
stop -2250 -850 0
stop -2300 -300 -129 do=hold on=contact
post -2250 -850 0
group 1 gun=awp name=fRoD: AWP spot
stop -2350 -1300 0
stop -2800 -1750 48
stop -2850 -400 0 do=hold on=contact
post -2800 -1750 48
group 2 name=Storm tr1p: stacks
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop 1070 -1040 -128 do=hold on=contact
post -600 -1000 -128
plan t when=pistol often=rarely src=compLexity era=2006 conf=well id=col06-cb-tpistol name=compLexity pistol B corner
group 1 name=Matt: B tunnel box, stop the cross
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0 do=hold until=45
stop -550 -100 0
stop 1070 -1040 -128
post -550 -100 0
group 2 for=bomb name=Justin Danny: halls watch, smokes
stop 300 2100 30
stop -300 1500 0 do=hold until=40
stop -775 618 0 do=wait until=50 throw=smoke,smoke
stop -550 -100 0
stop 1070 -1040 -128
stop 1200 -1300 -128
post 1200 -1300 -128
post 1070 -1040 -128
group 2 name=Corey Tyler: mid ramp pick, then B
stop 300 2100 30
stop -1500 2150 -89
stop -1900 1200 0 do=hold until=40
stop -1500 2150 -89
stop -300 1500 0
stop -775 618 0 do=wait until=50
stop -150 -300 8
stop 1070 -1040 -128
post -600 -1000 -128
plan t deadline=80 src=compLexity era=2006 conf=well id=col06-cb-default name=compLexity cbble default
group 2 for=bomb name=Corey Matt: work the halls, bomb
stop 300 2100 30
stop -1500 2150 -89
stop -2031 1749 0
stop -3105 192 0 do=wait until=55 throw=smoke,flash
stop -2850 -400 0
stop -2800 -1750 48
post -2800 -1750 48
post -2850 -400 0
group 1 for=awp gun=awp name=Danny: AWP on the mid box
stop 464 2256 -256
stop -1500 2150 -89
stop -1900 1200 0 throw=he
stop -2256 276 -256 do=hold until=55
post -2256 276 -256
group 1 name=Tyler: mid ramp, preflash
stop 464 2256 -256
stop -1500 2150 -89
stop -1900 1200 0 throw=he,flash
stop -2256 276 -256 do=wait until=55 throw=flash
stop -2300 -300 -129
stop -2250 -850 0
post -2250 -850 0
group 1 for=lurk name=Justin: B flank watch
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0 do=hold until=55
stop -300 1500 0
stop -1500 2150 -89
stop -1900 1200 0
post -1900 1200 0
plan t deadline=82 often=rarely src=compLexity era=2006 conf=well id=col06-cb-fakedefault name=compLexity cbble fake default
group 1 name=Best spawn: B box, close smoke
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0 do=hold until=50 throw=smoke
stop -550 -100 0
stop 1070 -1040 -128
post -550 -100 0
group 1 for=lurk name=Tyler: halls flank from B stairs
stop 464 2256 -256
stop -300 1500 0 do=hold until=55
stop -775 618 0
stop -550 -100 0
post -775 618 0
group 2 name=Danny Corey: mid flashes, to B
stop 300 2100 30
stop -1500 2150 -89
stop -1900 1200 0 do=hold until=45 throw=flash,flash,he
stop -1500 2150 -89
stop -300 1500 0
stop -775 618 0 do=wait until=55
stop -150 -300 8
stop 1070 -1040 -128
post -600 -1000 -128
group 1 for=bomb name=Matt: bomb, flashes over the box
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0 do=wait until=55 throw=flash,flash
stop -550 -100 0
stop 1070 -1040 -128
post 1070 -1040 -128
post 1200 -1300 -128
plan t often=rarely src=compLexity era=2006 conf=well id=col06-cb-antihall name=compLexity anti hall stack
group 4 for=bomb name=Walk up the middle
stop 300 2100 30
stop -1500 2150 -89
stop -1900 1200 0 throw=flash
stop -2256 276 -256
stop -2300 -300 -129 throw=flash
stop -2250 -850 0
stop -2800 -1750 48
post -2800 -1750 48
post -2250 -850 0
group 1 name=Halls watch
stop 464 2256 -256
stop -1500 2150 -89
stop -2031 1749 0
stop -3105 192 0 do=hold until=50
post -3105 192 0
plan t often=rarely src=compLexity era=2006 conf=well id=col06-cb-antimid name=compLexity anti middle stack
group 4 for=bomb name=Fast halls, flashes on the run
stop 300 2100 30
stop -1500 2150 -89 throw=flash
stop -2031 1749 0 throw=flash
stop -3105 192 0 throw=flash
stop -2850 -400 0
stop -2800 -1750 48
post -2800 -1750 48
post -2850 -400 0
group 1 name=Mid watch
stop 464 2256 -256
stop -1500 2150 -89
stop -1900 1200 0 do=hold until=40
post -1900 1200 0
plan t deadline=85 often=rarely src=compLexity era=2006 conf=well id=col06-cb-storm name=compLexity storm
group 1 for=lurk name=First spawn: rush B, listen, lurk
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0 do=hold for=5 throw=flash
stop -300 1500 0
stop -1500 2150 -89
stop -1900 1200 0 do=hold until=70
post -1900 1200 0
group 2 job=bait name=Fake B
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0 do=wait until=45 throw=smoke,flash
stop -550 -100 0 do=hold for=6
stop -775 618 0
post -775 618 0
group 2 for=bomb name=A halls: listen, then work
stop 300 2100 30
stop -1500 2150 -89
stop -2031 1749 0 do=hold until=55
stop -3105 192 0 throw=flash
stop -2850 -400 0
stop -2800 -1750 48
post -2800 -1750 48
plan ct when=pistol src=compLexity era=2006 conf=well id=col06-cb-ctpistol name=compLexity pistol halls push
group 3 name=Corey Matt Danny: push the halls
stop -2350 -1300 0
stop -2800 -1750 48
stop -2850 -400 0
stop -3105 192 0 do=hold on=contact
post -2850 -400 0
post -2800 -1750 48
group 2 for=anchor name=Justin Tyler: back of B
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop 1070 -1040 -128
stop 1200 -1300 -128 do=hold on=contact
post 1070 -1040 -128
plan t deadline=55 src=demos-2008 era=all conf=well id=demo-cbble-1 name=Demo: B through the halls
group 4 for=bomb name=B halls
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0
stop -550 -100 0 do=wait until=28 throw=he,flash
stop -150 -300 8
stop 1070 -1040 -128
post 1070 -1040 -128
post 1200 -1300 -128
post -150 -300 8
group 1 for=lurk name=Mid lurk
stop 300 2100 30
stop -1500 2150 -89
stop -2031 1749 0
stop -1900 1200 0 do=hold until=40
post -1900 1200 0
plan t deadline=62 src=demos-2008 era=all conf=well id=demo-cbble-2 name=Demo: A through mid and the halls
group 3 for=bomb name=Mid to the connector
stop 464 2256 -256
stop -1500 2150 -89
stop -2031 1749 0
stop -1900 1200 0 do=wait until=30 throw=flash
stop -2256 276 -256
stop -2300 -300 -129
stop -2250 -850 0 throw=flash
stop -2800 -1750 48
post -2800 -1750 48
post -2250 -850 0
group 2 name=Long halls
stop 300 2100 30
stop -1500 2150 -89
stop -2031 1749 0
stop -3105 192 0 do=wait until=30
stop -2850 -400 0 throw=flash
stop -2800 -1750 48
post -2850 -400 0
plan t deadline=62 src=demos-2008 era=all conf=well id=demo-cbble-3 name=Demo: mid show, B
group 2 job=bait name=Mid show, back to the halls
stop 300 2100 30
stop -1500 2150 -89
stop -2031 1749 0 throw=he
stop -1900 1200 0 do=hold until=24
stop -775 618 0
stop -550 -100 0 do=wait
stop -150 -300 8
stop 1070 -1040 -128
post -150 -300 8
group 3 for=bomb name=B halls
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0
stop -550 -100 0 do=wait until=36 throw=he,flash
stop -150 -300 8
stop 1070 -1040 -128
post 1070 -1040 -128
post 1200 -1300 -128
plan t deadline=66 src=demos-2008 era=all conf=well id=demo-cbble-4 name=Demo: default, collapse A
group 2 for=bomb name=Mid to the connector
stop 464 2256 -256
stop -1500 2150 -89
stop -2031 1749 0
stop -1900 1200 0 do=wait until=40 throw=flash
stop -2256 276 -256
stop -2300 -300 -129
stop -2250 -850 0 throw=flash
stop -2800 -1750 48
post -2800 -1750 48
group 2 name=Long halls
stop 300 2100 30
stop -1500 2150 -89
stop -2031 1749 0
stop -3105 192 0 do=wait until=40
stop -2850 -400 0 throw=flash
stop -2800 -1750 48
post -2850 -400 0
group 1 name=B halls show, then mid
stop 464 2256 -256
stop -300 1500 0
stop -775 618 0
stop -550 -100 0 do=hold until=22
stop -775 618 0
stop -1900 1200 0 do=wait
stop -2256 276 -256
stop -2300 -300 -129
stop -2250 -850 0
post -2250 -850 0
plan ct src=demos-2008 era=all conf=well id=demo-cbble-c1 name=Demo 2-0-3
group 1 name=Grass: HE the platform
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop -150 -300 8 do=hold throw=he
post -150 -300 8
group 1 for=anchor name=B site
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop 1070 -1040 -128 do=hold on=contact throw=flash
post 1070 -1040 -128
group 1 for=rotator name=B connector
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128 do=hold on=contact
post -600 -1000 -128
group 1 name=Connector door
stop -2350 -1300 0
stop -2250 -850 0 do=hold on=contact throw=flash
post -2250 -850 0
group 1 name=A halls end
stop -2350 -1300 0
stop -2800 -1750 48
stop -2850 -400 0 do=hold on=contact
post -2800 -1750 48
plan ct src=demos-2008 era=all conf=well id=demo-cbble-c2 name=Demo 3-0-2
group 1 name=Grass: HE the platform
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop -150 -300 8 do=hold throw=he
post -150 -300 8
group 1 for=anchor name=B site
stop -2350 -1300 0
stop -1391 -1051 -64
stop -600 -1000 -128
stop 1070 -1040 -128 do=hold on=contact throw=flash
post 1070 -1040 -128
group 1 name=Connector door
stop -2350 -1300 0
stop -2250 -850 0 do=hold on=contact throw=flash
post -2250 -850 0
group 1 name=Mid low
stop -2350 -1300 0
stop -2250 -850 0
stop -2300 -300 -129 do=hold on=contact
post -2300 -300 -129
group 1 name=A halls end
stop -2350 -1300 0
stop -2800 -1750 48
stop -2850 -400 0 do=hold on=contact
post -2800 -1750 48
