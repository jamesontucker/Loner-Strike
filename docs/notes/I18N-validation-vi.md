# vi validation: what was applied

Inputs: two independent reviews of all Vietnamese text, app, Studio node catalog and the game
dictionary (A: 206 findings, B: 192). Many blocks group several keys; about 40 strings were
named by both. Where both flagged the same string, the better wording won, or the two were merged.

- **Applied: 394** (A 205, B 189). This counts findings applied as proposed, the better of A and
  B, a merge of both, or small wording changes to fit the sweeps below.
- **Rejected as written: 4** (A 1, B 3), listed below. Each of those keys still got a fix.

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| B friends server.namePlaceholder | "VD: Bắn đêm thứ Sáu" | Goes the wrong way. "Bắn đêm thứ Sáu" reads like a news headline about a shooting, and players say frag | "Frag tối thứ Sáu" in all five places it appears (friends, servers, backup, serverExtras, misc) |
| A servers newServer.likeFridayNightFrags | "VD: CS đêm thứ Sáu" | One sample name should be used everywhere | "VD: Frag tối thứ Sáu" |
| B toolsCommon/common exitFocus… showAllMaps | Use the common wording (hint, ảnh) | Nav fixer and toolsCommon say "gợi ý" and "hình" in about 30 strings, against 4 in common | common now uses gợi ý and hình. toolsCommon takes common's "Thoát chế độ tập trung", "Hoàn tất đường đi" and "Hiện tất cả map" |
| B toolsCommon orbitCameraDragTurn / turnAround3dPan, B editor pan rows | pan = "lia" | "Lia" is a camera-operator word. The editor and Nav fixer already said "kéo/di chuyển khung nhìn" | "kéo khung nhìn". B's "thu phóng" for zoom was kept |

## Picks between A and B (and small changes)

- **Rock the vote:** A's "rtv" won over B's "vote đổi map" for the chat verbs, because rtv can start a mode vote as well. The lines read "gõ rtv". The setting and the "turned off" line say "Vote đổi map (rtv)".
- **GM_AUTODIFF_UP:** A's "Đang lên tay" plus "ở mức %s" from both.
- **SC_GOING_LIVE(_OT):** A's "round" plus B's "đấu hiệp phụ".
- **CP_X_CLICK_TO_USE:** B's "bấm lại 5".
- **JB_RULES_2:** A's short form. With the [Jailbreak] tag it is 190 bytes, and ls_chat_split handles anything longer.
- **People who can run it:** B's "Người cùng quản lý" won over A's "Người có quyền quản lý". It matches the helpers term and the tab name.
- **caps.\*:** B's "Dung lượng {{what}} …" won over A's colon form.
- **yoursChangeRemix:** B's "Bạn có thể tùy ý sửa {{name}}".
- **showOffMadeFind:** A's "góp ý xem Cộng đồng còn thiếu gì", which avoids naming a team.
- **overview installedNow:** "Bản đang dùng trong game", merging A and B.
- **Not solid:** B's "Không đặc", to match the editor. A's "Đi xuyên được" was not used.
- **spray planted:** A's "Bom đã cài ở đây".
- **Split view (S) in the Nav fixer:** B's "nhìn cạnh nhau".
- **spotHoldCoverBots:** A's "giữ góc".
- **letterDesc.X:** A's "Game thủ “xXx” đời 2000".
- **Lan rat:** "Mọt quán net", merging A's "quán net" and B's "mọt".
- **Studio nodes:**
  - **Downed:** "Bị gục" (B).
  - **Viewer pin:** "Người nhìn thấy".
  - **Remove Weapon:** "Thu vũ khí". B's "Lấy" would read like picking a gun up.
  - **Ability (cooldown):** "chiêu", because perks are now "kỹ năng".

## Patterns swept across all of vi (app, nodes.json, loner_vi.txt)

- **Game Mode Menu:** "Menu chế độ" in every app string that still had the English: admins, backup, server and servers.
- **Settings:**
  - "thiết lập" became "cài đặt" in playercfg (9 strings), spray, plugins snippets, creatures, the editor, and about 300 studio/nodes keys.
  - "Set up" senses keep "thiết lập".
- **Helpers:** "người giúp" became "người cùng quản lý" in sharing, settings, backup, hostingGuide, server, servers and webStatus (17 strings).
- **Your own game:** "trận của bạn/tôi" became "game của bạn/tôi" where it means the install, in servers and hostingGuide (7 strings). Hosting and friends lines keep "trận".
- **Nav area vs place:** area = vùng, place = khu vực. This covers panels (12 strings), health, doctor, and the callouts and navfix backend messages in server (16 strings).
- **Pan:** "cuộn" became "kéo/di chuyển khung nhìn" in navfix, toolsCommon, the editor and the studio tour.
- **Opacity:** "Độ mờ" became "Độ đục" in spray (4 strings).
- **Get:** "Lấy" became "Tải" in getMore, maps, play, sounds and community (14 strings).
- **Build:** "build" became "biên dịch" in community and plugins (7 strings).
- **Other consistency fixes:**
  - "CrossOver bottle" became "bottle CrossOver" in 14 strings.
  - Favorites removal is now "Bỏ khỏi yêu thích".
  - Perks are Lì đòn / Nhẹ chân, and double jump is "nhảy đôi", in admins and nodes.
  - Entity "khóa" became "key" in about 30 editor and studio strings.
- **Hãy:** removed as an opener from 213 strings, mostly "X first" toasts in server. Mid-sentence "Hãy" in server was dropped too.
- **App voice:** "tụi mình" and "chúng tôi" for the app are gone (settings, setup, community, server).
- **Game file:**
  - Inserted map names now have "map" in front: GM_SWITCHING_MODE, NAV_REBUILDING, HINT_CRASH, MAIN_CRASH, MAP_HIDDEN/UNHIDDEN and FAV_ADDED/REMOVED.
  - "lái trên không" became "điều khiển trên không" in the setting and three descriptions.
  - "lớp" became "class" in 3 lines.
  - "người xem" became "spec" in the 2 AFK lines.
  - All 8 rock-the-vote lines changed.
  - `scripts/i18n-game-to-app.py` regenerated vi modeSettings.json and gameText.json.
