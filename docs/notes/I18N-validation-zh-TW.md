# zh-TW validation: what was applied

Inputs: two independent reviews of all zh-TW text (app, Studio node catalog, loner_tw.txt):
A 166 findings, B 126. About 70 keys were named by both; where they differed, the better wording
won or the two were merged.

- **Applied: A 163, B 121** (as proposed, the better of A/B, merged, or adjusted to fit the
  sweeps below).
- **Rejected as written: A 3, B 5** (below). Each of those keys still got a fix unless the row
  says "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A panels notSolid | 可穿過 | The editor already says 非實心 for the same idea (renderModes, func_illusionary) | B's 非實心 |
| A glossary Rotation & extras (part 2) | 地圖輪替與額外功能 | Settled on the shorter tab name | 地圖輪替與其他 everywhere (nav, servers, serverExtras, mapCopy path, glossary) |
| A mapCopy copyNote.playersDownloadEachMapThe, B the same | path 「地圖輪替與額外 > 快速下載」 | The tab was renamed | 「地圖輪替與其他 > 快速下載」 |
| B game GM_GIVE_XM1014 | 散彈槍 everywhere | 霰彈槍 is used in 19 strings (game and app), 散彈槍 in 3 | 霰彈槍 everywhere (players autoShotgun, people shotgun strings swept) |
| B servers tabs.sounds | 聲音 | Glossary sound effects = 音效; the page's own items say 音效 | Sidebar, page title and sections label now 音效 |
| B studio/nodes player~gag.title | 禁止聊天 | Taiwan admins say 禁言 for a chat gag | A's 禁言 (Mute Voice = 禁語音) |
| B studio/nodes aim~point.out.hit | 有命中 | Glossary: yes/no questions are 是否… | A's 是否命中 |

## Picks between A and B (and small changes)

- event~player_left.more: B's 名額 (glossary player slots 玩家名額) over A's 位子.
- eng~view_model.title: B's 設定武器第一人稱模型.
- player~voice_override: B's 該玩家 (clearer than 對方 in a bare choice label).
- examples.juggernaut.blurb: 殺掉大傢伙就能取而代之 (keeps the English joke, no 他).
- servers newServer.likeFridayNightFrags / the sample server name: one name in all five places,
  週五晚上殺好殺滿 (already used by backup, friends, misc).
- backup keptDir: B's 想撤銷這次還原，從那裡開啟副本即可。
- rel~position_of forward: 前方 (siblings 右 / 上 read fine next to it).
- event~chat_command.help: 「/give 5」的參數是 5.
- misc botCommands.note: the added sentence about English-only bots removed (decision for all languages).

## Patterns swept across all of zh-TW (app, nodes.json, loner_tw.txt)

- One term, one word: 霰彈槍, 鉤索, 準星, 重生 (never 復活), 救起 / 救起時間 / 快速救起, 架槍, 收藏 for
  favorite maps (game menus too; server browser and file browsers keep 我的最愛), 副本 (copies),
  隔離區方框, 拉伸, 推移, 提示點 / 提示點檔, 錄製檔 for simulator recordings (health, server replay,
  panels), 影格 for sprite frames and FPS for frame rate, 藏身點, 掩護, 推力區, 救回 for recovering
  unsaved work (復原 stays Undo), Double tap perk 連發 (game and Studio).
- Mainland words: 列表 → 清單 (all 11 community strings), 在線 → 在玩, 重啟, 點擊, 搜索 / 查找,
  3D 視圖 in the creature viewer, 熱圖, 開黑 → 揪團 (bot style in app and game), 話癆 / 吃貨 / 小伙子 /
  丟雷狂, 保存 for XP and camera bookmarks (記住視角 now in toolsCommon and Studio).
- 他 / 牠 for players and bots: all singular uses fixed (對方, 該玩家, 倒地者, 玩家, 機器人); 他們 for
  players on a server → 玩家. 牠 remains only for creatures; a quest NPC keeps 他.
- Studio short labels shared across nodes, fixed per key: Volume 體積 → 音量 (12 keys), Pitch 音高 →
  俯仰 (Rotate Vector), Item 物品 → 項目 (array nodes), Players 玩家數 → 玩家 (list pins), Point 據點
  → 撤離點 (extraction nodes), Slot 欄位 → 編號, Count 次數 → 數量, Forward, Hit, weapon respawn
  重生時間 → 重新出現時間; 實體欄位用完 → 實體數量已滿 in every spawn node; Win Limit → 勝利回合上限.
- Untranslated community badges quoted in node help (Runs server commands…) now match the badges.
- Lists where a choice contains ， now use （） or 「」 so the 、 list keeps its count.
- Glossary updated: mute / gag, Rotation & extras, LAN party, and a block of settled terms.
