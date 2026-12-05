# th validation: what was applied

Inputs: two independent reviews of all of Thai (A: 139 findings, B: 146), each covering the app,
the Studio node catalog and the 513 app-read game keys (GMS_*, GM_MODE_*, GM_ADDON_*, GM_PRESET_*)
of loner_th.txt. Many keys were named by both; where they were, the better wording won or the two
were merged. About 540 strings changed in all, counting the sweeps.

- **Applied: A 136, B 145** (as proposed, the better of A/B, merged, or with small wording changes
  so they fit the sweeps below).
- **Rejected: A 3, B 1** (below).

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A players health | เลือด | HP is พลังชีวิต in 113 places (Studio nodes, perks, glossary); one column saying เลือด would stand alone | kept พลังชีวิต |
| A panels world | ตัวแมพ (world) | "the world" is the worldspawn; the editor and glossary call it โลก (บรัชโลก, ย้ายกลับไปเป็นโลก) | kept โลก |
| A game GMS_ZP_NVG_GIVE | ไนท์วิชั่น | Night vision is กล้องมองกลางคืน in every other place (Studio give/take, item lists) | kept; Studio give/take now say กล้องมองกลางคืน in full |
| B toolsCommon compileFullCheckReal | ตัวคอมไพล์ | Taste: คอมไพเลอร์ (35 places) and ตัวคอมไพล์ (26) are both established | kept |

## Picks between A and B (and small changes)

- Pro preset: สายแข่ง (both). "Pro bots bunnyhop" บอทเก่งๆ บันนี่ฮอป; Ex-clan pro อดีตนักแข่งแคลน;
  Esports wannabe อยากเป็นนักกีฬาอีสปอร์ต (no โปร left except "cheats" meanings).
- Studio Get: B's อ่านค่า {{name}} (matches Get Variable อ่านค่าตัวแปร); A's sweep of Latin
  Get/Set/Call/Make/Break in Studio help and toolsCommon then uses the Thai node names.
- Repeat's Each pin: แต่ละครั้ง (B; A had ทุกครั้ง); loops keep แต่ละรอบ.
- Right/left-drag: A's ลากด้วยปุ่มขวา / ลากด้วยปุ่มซ้าย everywhere, including callouts where B
  wanted the old ลากขวา.
- Hint counts: รายการ (as replaceHints) rather than B's อัน.
- Grenade trails: เส้นวิถีระเบิด (B); Map hater สายเกลียดแมพ (B); Shuffle สุ่มลำดับใหม่ (A);
  Old-timers รุ่นเดอะ (A), also for the people archetype Old-timer so style and archetype match.
- Valve Anti-Cheat value: เปิดอยู่ / ไม่ได้เปิด (the row label already says VAC; B proposed มี/ไม่มี VAC).
- Live: LIVE for the match badge, ออนไลน์ for the connection strip, เรียลไทม์ for the status message.
- Backups & defaults title shortened to สำรองและค่าเริ่มต้น so it matches the paths that point to it.

## Patterns swept across all of th (app, nodes.json, loner_th.txt)

- โปร: every "pro" meaning removed (4 strings); โปร now only means cheats.
- set up → ติดตั้ง where it means installing Loner-Strike, a game, a server or a service on a
  server: about 50 strings (setup, nav, play, settings, mods, players, playercfg, sounds, spray,
  mapCopy, friends, hltv, misc, bots, server errors). ตั้งค่า kept for configuring.
- "Never" values → ไม่ + verb (creatures, GMS values, Studio flee choice); rule sentences with
  ไม่เคย → จะไม่ / ไม่ (moderation, serverExtras, doctor, playercfg, server backup/budget, Studio).
- place → จุด / ชื่อจุด (doctor, demos, health, community, server: 16 strings); hint → ฮินต์ (10);
  hidden server → เซิร์ฟเบื้องหลัง (9); รีสตาร์ต → รีสตาร์ท (4); drop → ทางกระโดดลง (13 navfix/tools).
- "X didn't start/stop" errors → เริ่ม X ไม่ได้ (13).
- Calques: ติดธง, สด (status message), ท่วม, ส่วนผสม, โลกเป็นคนฆ่า / จะเป็นไม่มีใคร, SteamID SteamID,
  สักครู่/ไม่กี่ for multi-minute waits.
- Counts: noun + number + classifier ("ปัญหา {{count}} ข้อ", "และอีก {{count}} รายการ", panels links/ladders).
- Spaces around Latin-capable placeholders ({{what}}, {{role}}, {{about}}), "ชม. ที่แล้ว", "40%".
- Map doctor quoted as “ตรวจสุขภาพแมพ” in every sentence; Studio event titles end in แล้ว; quoted
  node names in help/examples updated with every renamed title.
