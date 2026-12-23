# Vietnamese (vi) glossary

AMX Mod X code `vi` (file `loner_vi.txt`). Readers are Vietnamese CS 1.6 / CZ players: the
quán net generation that grew up on LAN and Garena-era servers, today's public servers, mix teams,
Facebook groups ("Hội CS 1.6"), Discord and YouTube. They write Vietnamese with a lot of English CS
words left as they are: bot, map, round, kill, frag, headshot, respawn, spawn, camp, rush, clutch,
eco, AWP, server, ping, admin, kick, ban, config, mod, plugin. We write the UI in plain Vietnamese
(grammar, verbs, everyday words) and keep those words in English where players really say them,
never a word-for-word translation from English.

## Spelling

- Full tone marks, Unicode NFC (precomposed: "ế" is U+1EBF, never e + combining marks).
- Tone placement: the common modern-software style **hòa, hóa, hủy, thủy, khỏe, lũy** (as Facebook,
  Google and Windows in Vietnamese write "Hủy"), never "hoà/huỷ". Same in every file.
- Latin loanwords keep their English spelling (server, map, bot, plugin, config, file); no
  Vietnamized respellings (never "sơ-vơ", "mát").

## Tone and address

- **"bạn" only where a sentence needs a subject or owner; most sentences have no pronoun.**
  Instructions are bare imperatives ("Chọn map.", "Nhấn F3.", "Thử lại sau."). Possessives use
  "của bạn" ("server của bạn"). Never "anh/chị/em", "quý khách", "ông/bà", "mày/tao": "bạn" is
  what Vietnamese games, Steam and Facebook say to players, and "anh/em" would gender the reader.
  The app never says "tôi/mình" about itself: "Loner-Strike sẽ…", or no subject.
- Casual, short, friendly, like a teammate: "Xong.", "Chưa có gì ở đây.", "Có lỗi rồi." No
  "Vui lòng" in short UI text (it reads like a bank); use it only in rare formal requests. "Hãy"
  sparingly, for emphasis.
- **Buttons and menu items: a verb or verb phrase, no subject, sentence case**: Lưu, Hủy, Đóng,
  Quay lại, Thử lại, Cài, Gỡ, Xóa, Mở, Bắt đầu, Dừng, Chơi.
- **Busy labels: "Đang" + verb + "…"**: Đang lưu…, Đang tải…, Đang đọc…, Đang xử lý… (Working…),
  Đang cài…, Đang kiểm tra…. Where the code adds "…" itself, don't add it.
- **Errors**: "Không thể …" or "Không … được", no first person: "Không kết nối được với app.",
  "Không thể mở link ({{reason}})." The reason in parentheses stays as the system gave it.
- **Done / OK**: "Xong." / "OK".
- **Lost track of X**: "Không còn theo dõi được tiến trình X." ("Không còn theo dõi được tiến
  trình tải."), never a literal "mất dấu".
- Descriptions say what something does ("Thêm bot vào trận."), not orders to the reader.
- No gender: Vietnamese has none in grammar; for other players say "người chơi", "họ" (never
  "anh ấy/cô ấy").

## Placeholders

- Inserted names (`{{name}} {{map}} {{game}} {{mode}}`, `%s`) never take a classifier or
  adjective that would agree with them; put a noun in front: "map {{map}}", "game {{game}}",
  "chế độ {{mode}}", "người chơi {{name}}", or a colon form: "Đã xóa: {{name}}".
- Vietnamese has no case endings, so names drop in as they are.

## Plurals and numbers

- **No plural forms: write `_other` only** (and `_ordinal_other`; in game `_OTHER`). Numbers
  go before the noun with no change: "1 bot", "5 bot", "{{count}} file". Don't add "các" after a
  number. "các" / "những" only for an unspecified group ("các bot", "những người chơi khác").
- English "s" plurals of kept words drop the s: "3 map", "các plugin", "10 round".
- Ordinals: "thứ" + number after the noun: "round thứ 3", "đợt thứ 2"; ranking "hạng %d"
  (`RC_PLACE`); "thứ nhất" for 1st in prose.
- Decimal comma, thousands dot: 1,5 giây; 16.000. Money as the game prints it ($16,000, $800).
- Units: giây, phút, giờ, ngày; "s" / "ms" in tight labels; MB/GB/KB, kHz, FPS kept.
- Times: "5 phút trước", "sau 10 giây".

## Typography

- Quotes **“…”** (U+201C/U+201D), inner ‘…’. UI names inside a sentence are quoted:
  Nhấn “Lưu”. Menu paths as “Cài đặt > App” (written `&gt;` inside markup texts).
- `common:listSep` ", ", `listLastSep` " và ", `sentenceSep` ". ".
- Sentence case everywhere (titles too): "Cài đặt server", not "Cài Đặt Server".
- Colon and question/exclamation marks with no space before them, one after ("Lỗi: …").
- Ellipsis "…" (one character).
- Example text: "ví dụ: …" / "VD: …" only where very tight.

## Key names

Vietnamese keyboards are US layout and print the English labels: Ctrl, Shift, Alt, Tab, Enter,
Esc, Delete, Backspace, Space, Page Up, Page Down, Home, End, Insert, F1–F12. Mouse: "Chuột trái",
"Chuột phải", "Chuột giữa", "Lăn chuột". In sentences: "nhấn Ctrl+Z", "giữ Shift".

## In game (bytes)

- Vietnamese letters: a, d, e… are 1 byte; â ă ê ô ơ ư đ and á à ã é è í ì ó ò õ ú ù ý are 2
  bytes; most toned letters (ạ ả ấ ầ ẩ ẫ ậ ắ ằ ẳ ẵ ặ ẹ ẻ ẽ ế ề ể ễ ệ ỉ ị ọ ỏ ố ồ ổ ỗ ộ ớ ờ ở ỡ ợ ụ ủ ứ ừ
  ử ữ ự ỳ ỵ ỷ ỹ) are 3 bytes. A Vietnamese line is about 1,5–2× the English bytes: be short. Chat
  stops at ~190 bytes, toasts at 128, a menu page at 512.
- Keep `%s %d` order, `^1..^4`, `^n`, `\y \r \w \d`; single line.

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, Tour of Duty, Steam, CrossOver, AMX Mod X, Metamod,
ReHLDS, ReGameDLL, GameBanana, Discord, YaPB, PODBot, map names (de_dust2), console commands,
cvars, file names and extensions, Half-Life soundtrack names, CS radio/announcer lines, bot
command examples (go b, rush a), Mod+Z style shortcuts, Tick.

## CS gameplay

| English | vi | Notes |
|---|---|---|
| round | round | what VN players say ("thắng round", "round súng lục"); "ván" only in casual chat |
| match | trận / trận đấu | Match mode (5v5) = Thi đấu (5v5) |
| game (a running session) | ván / trận | "start a game" = bắt đầu trận; the program is "game" |
| map | map | never "bản đồ" in UI; map names untranslated |
| mode / game mode | chế độ / chế độ chơi | players also say "mod" (mod zombie) for installed mods |
| bot | bot | "các bot" for a group |
| difficulty | độ khó | Easy Dễ · Normal Thường · Hard Khó · Expert Chuyên gia |
| Terrorists / T | Khủng bố / T | team names as the game prints them in VN talk; short "T" |
| Counter-Terrorists / CT | Chống khủng bố / CT | short "CT" |
| team / side | đội / phe | "phe T", "phe CT"; pick a side = chọn phe |
| kill / frag | kill / hạ gục | stats: "kill", "chết", "headshot"; sentences: hạ gục |
| death | chết / lần chết | stats column "Chết" |
| headshot | headshot | HS in tight columns |
| spawn / spawn point | spawn / điểm spawn | spawn protection = bảo vệ khi spawn |
| respawn | hồi sinh | "respawn" in chat lines is fine; UI says hồi sinh |
| revive (team mate up) | cứu dậy | never hồi sinh (that is respawn) |
| knocked down / downed | gục / bị đánh gục | never “hạ gục” (that is a kill); bleed out = mất máu |
| bomb / C4 | bom / C4 | |
| plant | cài bom | |
| defuse | gỡ bom | defuse kit = bộ gỡ bom |
| bomb site | điểm đặt bom / site | "site A", "site B" |
| hostage | con tin | rescue = giải cứu |
| VIP (as_ maps) | VIP | |
| buy / buy menu / buy zone | mua / menu mua đồ / khu mua đồ | buy time = thời gian mua đồ |
| money | tiền | |
| freeze time | freeze time | kept: VN players say it (“từ freeze time kế tiếp”) |
| round time / time limit | thời gian round / giới hạn thời gian | |
| warmup | khởi động | "warmup" heard; UI says khởi động |
| friendly fire | bắn đồng đội | |
| knife | dao | knife round = round dao; knife arena = Đấu dao |
| AWP / Scout / Deagle | AWP / Scout / Deagle | weapon names as in game |
| HE grenade / flashbang / smoke | lựu đạn / flash / khói | nade(s) = lựu đạn |
| Kevlar / helmet | áo giáp / mũ | Kevlar + Helmet = giáp + mũ |
| primary / secondary weapon | súng chính / súng phụ | |
| bunnyhop / bhop | bhop | |
| camp | camp | camper = dân camp |
| rush | rush | |
| eco / force buy | eco / force | |
| clutch | clutch | |
| spray (logo) | spray | spraying bullets = xả đạn |
| half-time / overtime | đổi phe giữa trận / hiệp phụ | overtime only; adding map time = thêm thời gian |
| ready / pause | sẵn sàng / tạm dừng | `/ready` kept |
| scrim / mix | scrim / mix | |
| draw | hòa | |
| scoreboard | bảng điểm | |
| spectate / spectators | xem / người xem | spectator mode = chế độ xem |
| ping / FPS | ping / FPS | |
| AFK | AFK | |
| lobby (players on a server) | phòng | |
| teabag | teabag | |
| tilt | cay / tilt | "cay cú" = tilted |
| hacker / cheater | hack / hacker | wallhack, aimbot, triggerbot kept; closet = hack ngầm, rage = hack lộ |
| God mode / noclip | bất tử (god mode) / noclip | |
| callouts | callout | VN CS players say "callout map Mirage" |
| rock the vote / rtv | vote đổi map (rtv) | rtm = vote đổi chế độ |
| nominate / vote / map vote | đề cử / vote / vote map | next map = map tiếp theo |
| map restart | chơi lại map | |
| demo | demo | record a demo = ghi demo |
| crosshair | tâm ngắm | |
| radar / HUD | radar / HUD | |
| nav / navigation mesh | nav / lưới di chuyển (nav) | the bots' .nav file |
| waypoint | waypoint | other bot programs' path files |
| kick / ban / unban | kick / ban / gỡ ban | |
| mute (voice) / gag (chat) | cấm mic / cấm chat | both = cấm chat và mic |
| slay / slap / freeze | slay / slap / đóng băng | AMXX command names |
| admin / owner / moderator / VIP | admin / chủ server / điều hành viên / VIP | never "mod" for a moderator (Mod = the Mods page) |

## Game modes

Translated: Classic Cổ điển · Free for all Hỗn chiến · (Teams) (Đồng đội) · (Solo) (Cá nhân) ·
Match (5v5) Thi đấu (5v5) · Knife Arena Đấu dao · Pistols Only Chỉ súng lục · Deagle Only Chỉ
Deagle · AWP Only Chỉ AWP · Grenade War Đại chiến lựu đạn · Fun Vui nhộn · Racing Đua · Last Stand
Tử thủ · Hide and Seek Trốn tìm · Duos Đôi · Squads Tổ đội · Kreedz (climb) Kreedz (leo).
Kept (VN players use these names): Deathmatch, Gun Game, Zombie Plague (Advanced), Zombie Escape,
Surf, Warcraft 3, Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero,
Battle Royale, Scoutz & Knivez, Nemesis, Survivor. "zombie modes" = các chế độ zombie.

## App terms

| English | vi | Notes |
|---|---|---|
| app | app | "the app" = app; desktop app = app trên máy tính |
| computer / phone | máy tính / điện thoại | phone panel = bảng điều khiển trên điện thoại |
| Play (page / button) | Chơi | |
| Servers / server | Server / server | VN players say server (sv); never "máy chủ" in game context. A rented Linux box = máy |
| dedicated server | dedicated server / server riêng | |
| host (person) / host a game | chủ phòng / mở server, tổ chức | "your game" = trận bạn mở |
| machine (rented Linux) | máy | |
| Settings | Cài đặt | |
| install / reinstall / uninstall | cài / cài lại / gỡ | "Cài đặt" is Settings, so install is "cài" |
| setup (first run) | thiết lập | Run full setup = Chạy thiết lập đầy đủ |
| update | cập nhật | |
| download / upload | tải về / tải lên | |
| Repair | Sửa lỗi | |
| file / folder | file / thư mục | |
| log | log / nhật ký | game log = log game; activity log = nhật ký hoạt động |
| backup / restore | bản sao lưu, sao lưu / khôi phục | |
| defaults | mặc định | |
| Rules (page) | Luật chơi | |
| Mods (page) | Mod | modes + add-ons installed |
| mode | chế độ | |
| Add-ons | Add-on | kept: VN modders say addon; translated "tiện ích bổ sung" reads like a browser |
| plugin | plugin | |
| preset | preset | kept: VN users say preset (apps, games) |
| rotation | xoay vòng map | Rotation & extras = Xoay vòng & bổ sung |
| Get more | Tải thêm | |
| Community | Cộng đồng | |
| Moderation | Quản lý | reports, bans, mutes |
| Players | Người chơi | |
| Admins | Admin | |
| Tools | Công cụ | |
| editor / map editor | trình sửa / trình sửa map | |
| Studio | Studio | |
| node | node | |
| pin (Studio) | chân | never "pin" (= battery in Vietnamese) |
| wire | dây nối | |
| entity | entity | VN mappers say entity |
| brush | brush | |
| texture | texture | sprite stays sprite |
| skin / player model | skin / model nhân vật | |
| sound pack / texture pack | gói âm thanh / gói texture | |
| track (music) | bài nhạc | |
| personality | tính cách | |
| AI Conversation | Trò chuyện AI | |
| AI agent | AI agent | |
| token | token | |
| port / router / firewall | cổng (port) / router / tường lửa | |
| invite | lời mời / mời | |
| player slots | slot | |
| password | mật khẩu | Join password = mật khẩu vào server |
| Save / Cancel / Close / Back | Lưu / Hủy / Đóng / Quay lại | |
| Undo / Redo | Hoàn tác / Làm lại | |
| Try again | Thử lại | |
| Remove / Delete | Gỡ / Xóa | Remove keeps files elsewhere (gỡ khỏi); Delete deletes (xóa) |
| Reset / Refresh | Đặt lại / Làm mới | |
| Show / Hide / Sort / Search / Copy | Hiện / Ẩn / Sắp xếp / Tìm / Sao chép | |
| Leave them (discard) | Bỏ thay đổi | Leave (a page) = Rời đi |
| Loading… / Saving… / Working… | Đang tải… / Đang lưu… / Đang xử lý… | |

## Feature names

Follows docs/i18n-glossary/feature-names.md.

| English | vi | |
|---|---|---|
| Game Mode Studio | Studio chế độ chơi | |
| Studio (short) | Studio | |
| Creature Studio | Studio sinh vật | |
| Plugin Studio | Studio plugin | |
| Game Mode Menu | Menu chế độ | |
| Tools | Công cụ | |
| Map viewer | Trình xem map | |
| Radar maker | Tạo radar | |
| Spray maker | Tạo spray | |
| Nav fixer | Sửa nav | |
| Callouts | **Callout** (kept) | VN CS talk: "callout", "báo vị trí" in sentences |
| Crosshair & config | Tâm ngắm & config | |
| Replay (tool) | **Replay** (kept) | VN gamers say replay; "xem lại" as a verb |
| Demo / Demos | **demo** (kept) | |
| Timeline (Studio) | **Timeline** (kept) | VN video editors and Unreal users say timeline |
| Custom Event | Sự kiện tùy chỉnh | |
| Community (tool) | Cộng đồng | |
| Add-ons | **Add-on** (kept) | |
| Presets | **Preset** (kept) | |
| Kit | bộ | defuse kit bộ gỡ bom · mode kit bộ chế độ · turret kit bộ súng máy |
| Badges | Huy hiệu | |
| Effects / Rotation / Overview / Mods / Skins | Hiệu ứng / Xoay vòng / Tổng quan / Mod / Skin | |

Why kept: Vietnamese gamers write these words in English in every Facebook group and YouTube
title (demo CS, replay, preset, addon, callout); the Vietnamese forms ("bản ghi", "phát lại",
"thiết lập sẵn", "tiện ích bổ sung") read like a manual.

## Bot styles and options

Bot styles: Original Nguyên bản · Newbie lobby Phòng gà mờ · Pub server Server công cộng · Mixed lobby
Phòng hỗn hợp · LAN party LAN quán net · Matchmaking Đấu xếp hạng · Old-timers Lão làng · Veterans
Cựu binh · Locked in Tập trung cao độ · Gods Thánh · Hackers Hacker.
Mood: Toxic Toxic · Friendly Thân thiện. Personality strength: Plain Nhạt · Mild Nhẹ · Normal Bình
thường · Strong Mạnh · Exaggerated Cường điệu.

## Studio (studio, studio/nodes)

Blueprint words as Vietnamese Unreal users say them: node · chân (pin) · dây nối (wire) · luồng
thực thi (flow; flow pins = chân thực thi) · Event Graph · hàm (function) · hàm thuần (pure function) ·
macro · biến (variable), biến cục bộ · struct · enum · mảng (array) · map (collection) → "bảng ánh
xạ" · bảng dữ liệu (data table) · Timeline · khóa (Timeline key) · biên dịch (compile) · điểm dừng
(breakpoint). Pins: True/False Đúng/Sai · Then Tiếp · Each Mỗi lần · Break Dừng · Index Chỉ số ·
Done Xong · Result Kết quả · Value Giá trị · Item (array) Phần tử. Node titles translated and
short; quoted “…” in running text. Events as statements (Round Started = Round bắt đầu), actions
as verbs (Set X = Đặt X, Give X = Cho X), getters as nouns (Health Of = Máu của), questions as
"Có… không" / "Là…?" short form "Đang sống?" (Is Alive), "Là bot?" (Is Bot), "Hợp lệ?" (Is Valid).
Round (math) = Làm tròn vs round (CS) = round; Volume (sound) Âm lượng vs volume (zone) Khối;
Pitch (sound) Cao độ vs pitch (angle) Góc ngẩng; Dot / Cross product Tích vô hướng / Tích có hướng.

## Map editor

brush · face mặt · entity · texture · prefab · lưới (grid) · đỉnh (vertex) · hollow làm rỗng · carve
khoét · clip cắt · snap bám lưới · leak lỗ hở · compile biên dịch · Playtest Chơi thử · Publish Đăng.

## Settled while translating (2026-12)

App pages and tabs: Health tab Tình trạng · Overview tab Tổng quan · Shared control Cùng quản lý ·
Who can join Ai được vào (This network / Anyone with the address / Listed on Steam = Mạng này / Ai có
địa chỉ / Hiện trên Steam) · Welcome page Trang chào mừng · Stats Thống kê · My library Thư viện của tôi ·
Hosting (group) Mở server · Find servers Tìm server · AI & voice tab AI & giọng nói · Backups & defaults
Sao lưu & mặc định · Rotation & extras Xoay vòng & bổ sung · Fast downloads Tải nhanh · Phone access Truy
cập từ điện thoại · Use on your phone Dùng trên điện thoại. The game's own English UI (New Game, Find
Servers, LAN, Create network) is quoted in English: CS 1.6 has no Vietnamese menus.

Actions: Repair Sửa lỗi · Run full setup Chạy thiết lập đầy đủ · Remove everything Gỡ toàn bộ · Forget (a
folder) Bỏ khỏi danh sách · Look again Tìm lại · Kill all / Kick all Giết hết / Kick hết · Restart round
Chơi lại round · Restart map Chơi lại map (restart game/server/app = khởi động lại) · Make room Dọn chỗ ·
Bring to me Kéo về chỗ tôi · Wipe and rebuild Xóa sạch và dựng lại · Publish Đăng · unlist / list again Ẩn
khỏi danh sách / Hiện lại · Lost track of X: Không còn theo dõi được tiến trình X.

People and roles: Owner chủ server · Moderator điều hành viên · Host (person) chủ phòng · supporter người
ủng hộ · regular bots / regulars bot quen mặt · Loner-Strike moderators người kiểm duyệt.

Bots: personality Nhạt · Nhẹ · Bình thường · Mạnh · Cường điệu · AI Conversation Trò chuyện AI · model
(AI) model · bot brain bộ não bot · server code (ReGameDLL) server code · learn a map học map · Teach bots
maps Dạy bot học map · Re-learn Học lại · bot map knowledge kiến thức map của bot · nav for bots nav cho
bot · bot people / kinds of people nhân vật bot / kiểu người (trait đặc điểm, weight trọng số).

Option labels (must match the game's GMS_* values): Fixed Cố định · Fill server Lấp đầy server · Per human
Theo mỗi người · Normal / Minimal / Radio only / Off Thường / Tối thiểu / Chỉ radio / Tắt · Players vote
Người chơi vote · Next on the list Tiếp theo trong danh sách · Random from the list Ngẫu nhiên trong danh
sách · Toxic / Normal / Friendly Toxic / Bình thường / Thân thiện · Bots can be rude Bot được phép thô lỗ ·
Spawn protection Bảo vệ khi spawn · Rarely / Their own way / Mostly / Always Hiếm khi / Tùy bot / Phần lớn /
Luôn luôn · Closet / Mixed / Rage Hack ngầm / Lẫn lộn / Hack lộ · Welcome screen Màn hình chào.

Match: Match mode chế độ thi đấu · knife round round dao · first half / second half hiệp một / hiệp hai ·
half-time đổi phe giữa trận · overtime hiệp phụ · captain đội trưởng · tactical pause tạm dừng chiến thuật ·
LIVE, gl hf kept.

Jailbreak: prisoner tù nhân · guard cai ngục · warden quản ngục · cells buồng giam · the ring võ đài ·
rebel kẻ nổi loạn · kill on sight KOS (rules line explains “giết ngay khi thấy”; “X bị KOS” is a status) ·
freeday, freekill, last request, warday kept · Simon Says Simon bảo (every JB_SIMON_* starts with “Simon
bảo”) · Red light, green light Đèn đỏ, đèn xanh · armory kho vũ khí · control room phòng điều khiển · vent
lỗ thông gió · duels: Bắn lần lượt · Ném súng · No-scope · Né bóng (HE) · Cò quay Nga · Chạy đua.

Last Stand / Battle Royale / components: wave đợt · boss boss · armory kho vũ khí · barricade rào chắn ·
overrun thất thủ · turret súng máy (turret kit bộ súng máy) · perk kỹ năng (Lì đòn, Tay nhanh, Bắn kép, Cứu
nhanh, Nhẹ chân) · zone / safe zone vùng / vùng an toàn · loot up nhặt đồ · crate thùng · supply drop thùng
tiếp tế · squad tổ đội (Solo / Duos / Squads of 4 = Một mình / Đôi / Tổ đội 4) · extraction điểm thoát ·
capture point điểm (chiếm đóng) · meeting họp · rarity Phổ thông / Tốt / Hiếm / Sử thi / Huyền thoại · compass
B ĐB Đ ĐN N TN T TB · grappling hook móc kéo · parachute dù · double jump nhảy đôi · USE key kept · race
place “hạng %d”.

Tools: Map editor Trình sửa map · Map doctor Bác sĩ map · Map simulator Mô phỏng map · Map viewer Trình xem
map · Radar maker Tạo radar · Nav fixer Sửa nav · Callouts Callout · Bot people Nhân vật bot · Spray maker
Tạo spray · Textures & models Texture & model · overview overview (players say radar; “ảnh radar” for the
picture) · place (nav) khu vực · area (nav) vùng · creation tác phẩm · package gói · credits ghi công ·
Must fix Phải sửa · Works with bots Chơi được với bot · Checked with bots Đã kiểm tra với bot · Featured Nổi
bật · prefab, decal, WAD, entity, brush, texture kept.

Studio: node · chân (pin) · dây nối · hàm / hàm thuần · biến · mảng · struct / enum / macro / graph / Event
Graph / snippet kept · Branch Rẽ nhánh · Switch on X Phân nhánh theo X · Sequence Tuần tự · Delay Chờ ·
casting ép kiểu · Quick check / Full check Kiểm tra nhanh / Kiểm tra đầy đủ · Test run Chạy thử · Playtest
Chơi thử · breakpoint điểm dừng · debugger trình gỡ lỗi · tier bậc · modifier hệ số · projectile vật thể bay ·
stock help: “Runs this node.” Chạy node này. · “Goes on when it's done.” Chạy tiếp khi xong. · “Needs a
wire.” Cần nối dây. Example modes: Infection Lây nhiễm · King of the Hill Vua ngọn đồi · One in the Chamber
Một viên trong nòng · Juggernaut kept.

## Settled by the validation (2026-12)

- **Game Mode Menu = Menu chế độ** everywhere (app, game, Studio); never left in English.
- **Settings = Cài đặt**, setting = cài đặt; "thiết lập" only for setting up / first-run setup; a
  layer's or tool's options panel = Tùy chỉnh. Saving the current setup as a preset keeps "thiết lập".
- **Shared control helpers = người cùng quản lý** (tab “Cùng quản lý”; People who can run it =
  “Người cùng quản lý”); never "người giúp".
- **your own game** (the player's CS install / listen game) = game của bạn, "My game" = Game của tôi;
  "trận của bạn" only for the match you host and friends join.
- **nav area = vùng** (Vùng nav {{id}}, {{count}} vùng), **place = khu vực** (Tên khu vực), never
  "vị trí" for a nav place. A map of areas = sơ đồ.
- Pan (move the view) = kéo khung nhìn / di chuyển khung nhìn, never "cuộn" (scroll); zoom = thu
  phóng; side view = bên.
- Opacity = Độ đục (never "Độ mờ"). Paint tools: Cọ / Tẩy.
- Downed / knocked down = gục, “Bị gục”. Double jump = nhảy đôi. Perk = kỹ năng (Lì đòn, Tay nhanh,
  Bắn kép, Cứu nhanh, Nhẹ chân); ability with a cooldown = chiêu; bot Skill = Trình độ.
- Component (Studio, editor, Community) = component; map project = dự án; editable source = bản
  nguồn sửa được (never "mã nguồn" for a map); compile/build = biên dịch.
- Get (download from GameBanana / Community) = Tải / Tải về (“Tải map”, “Tải âm thanh”, “Tải
  {{name}}”, busy “Đang tải {{name}}…”); "Lấy" only for getting a code/value.
- Download onto a server (the server fetches it) = tải về server, never "tải lên server".
- Installed now (the version the game has) = Bản đang dùng; "Đang cài" is only the busy label.
- Sort options put a group first: “Map đã tải về lên đầu”, “Đã cài xếp trước”.
- File size = Dung lượng; Kích thước = dimensions. Keypad = Numpad. Acc column = Acc.
- Entity key = key ("khóa" only for a lock, a Timeline key and data-table/map keys).
- Remove from favorites = Bỏ khỏi yêu thích. Hints (Nav fixer) = gợi ý; pictures (tools) = hình.
- "the world" (paused, in the world) = game / map; "world space" stays không gian thế giới.
- Spectators in chat lines = spec (“bị chuyển sang spec”); in the UI người xem / chế độ xem.
  Spectators and HLTV viewers = người xem trong game và qua HLTV.
- rock the vote in chat = rtv (“gõ rtv”, “Bạn đã gõ rtv rồi”); the setting = Vote đổi map (rtv).
- Class (ZP, BB, Jailbreak) = class. Buy time = thời gian mua đồ. Air control = điều khiển trên không.
- Difficulty after "Bot giờ": “ở mức %s”. Inserted map names in game lines: “trên map %s”.
- Sample server name: Frag tối thứ Sáu (every placeholder and sample).
- "Hãy" is not a toast opener: "X first." toasts are bare imperatives (“Dừng server trước.”).
- The app never says "tụi mình / chúng tôi": “Discord của Loner-Strike”.
- Bot people kinds: Mọt quán net (Lan rat), Thánh chỉ đạo (Backseat gamer), Thánh bắt bẻ luật (Rule
  lawyer), Dân đánh mix (PUG player).
- Studio: overlap chồng lấp · parent vật cha · interval chu kỳ · Viewer pin Người nhìn thấy · Make it
  mine Tạo bản riêng · orphaned thừa · Remove Weapon Thu vũ khí · Draw distance Tầm nhìn xa · Flinch
  Khựng lại · Wind-up Thời gian vung đòn · ≥ / ≤ lớn hơn hoặc bằng / nhỏ hơn hoặc bằng · medic lính
  cứu thương · creature home vị trí gốc.

## Settled in the 1.2 tools graduation batch (2026-12-06)

- Quit guard: Unsaved changes Thay đổi chưa lưu · Don't save Không lưu · Quit/Update/Restart without saving Thoát /
  Cập nhật / Khởi động lại không lưu. Drafts: recovery copy bản khôi phục · draft bản nháp · Recover Khôi phục · Discard Bỏ ·
  Untitled Chưa đặt tên.
- Studio checks: bad or repeated id id sai hoặc bị trùng · plain punctuation dấu câu thông thường · hidden copy bản sao ẩn ·
  run-time error lỗi khi chạy · crash bị crash · stock maps map gốc · test run (a run) lượt chạy thử.
- Compiler explanations (plugins.diag): deprecated đã lỗi thời (deprecated) · tag tag · nesting lồng nhau · stray char ký tự
  lạc · forward/native/public/const/case/switch/default kept.
- Waves: “Đợt {{from}} trở đi”, “Đợt {{from}}-{{to}}”; overlap chồng lấp.

## 2.0 terms

(Started by the app-02 translator; append one line per settled term, never rewrite rows.)

- Career = **Career** (name, never inflected; helper noun "chế độ Career" only where grammar needs it) · Careers = Các Career · New career = Career mới · Career settings = Cài đặt Career · Career menu = Menu Career.
- Career tabs: Home = Trang chủ · Week = Tuần · The week = Tuần này · Locker room = **Phòng thay đồ** (name, capital P) · Team = Đội · League = Giải đấu · Web = Web · Tryouts = Thử việc · Practice = Luyện tập · Result = Kết quả · Scouting = Do thám · Clan = Clan · Overlay = Overlay.
- Locker room memory = **Trí nhớ phòng thay đồ** (one fixed label; path “Cài đặt Career › Trí nhớ phòng thay đồ”).
- clan = clan · clan tag = tag clan · clan fund = quỹ clan (menu Fund = Quỹ) · roster = đội hình · the five / Tonight's five = năm người / Năm người đêm nay (the team's five, not a lineup of throws) · bench = dự bị (on the bench = ngồi dự bị).
- night = đêm · match night = đêm thi đấu · rest night = đêm nghỉ · off-night / practice night = đêm tập (counts for the clan; never đêm nghỉ) · tryout night = đêm thử việc.
- Play it / Watch / Let bots play = Chơi / Xem / Để bot chơi (every quote of the Let-bots-play button = “Để bot chơi”) · hidden server = server ẩn · Match simulation = Mô phỏng trận.
- forfeit = xử thua · no-show = bỏ trận · Graveyard = Nghĩa địa · memorial = bia tưởng niệm · transfer file (.lscareer move) = file chuyển máy.
- Transfers = Chuyển nhượng · roster lock = khóa đội hình · ringer = người đánh thay · Captain / Coach = Đội trưởng / Huấn luyện viên (HLV in tight spots) · caller = caller (calls = gọi chiến thuật) · In-game leader (IGL) = chỉ huy trong trận (IGL).
- Positions Entry, AWPer, Lurker, Support, Anchor kept English · morale = tinh thần · form = phong độ · nerve = bản lĩnh · tired = mệt · Played together = Đã chơi cùng · Scrim reputation = Uy tín scrim.
- rival = kình địch (Rivals = Kình địch); opponent = đối thủ · Rival skill = Trình độ đối thủ: Gentle / Normal / Steep = Dễ thở / Bình thường / Khắc nghiệt.
- Consequences = Hậu quả: Relaxed / Standard / Hardcore = Thoải mái / Tiêu chuẩn / Hardcore · Pace = Nhịp độ: Your own pace / Real time = Nhịp của bạn / Thời gian thực.
- Living world = Thế giới sống (Focused / Lively / Full = Tập trung / Sôi động / Đầy đủ) · Custom world = Thế giới tùy chỉnh.
- table = bảng xếp hạng · playoffs = playoff · semifinal / final = bán kết / chung kết · Weekend cup = Cup cuối tuần · regional cup = cup khu vực · Open, Main, Premier, Invite kept.
- Hall of Fame = Đại sảnh danh vọng · Legacy = Di sản · finale = mùa cuối · Trophy cabinet = Tủ cúp · Scoreboards (was Scrapbook) = Bảng điểm · Gear = Đồ nghề (Gear shop = Cửa hàng đồ nghề) · Away = Vắng mặt · Make a player = Tạo người chơi · Co-op = Co-op · Recordings = Bản ghi trận.
- plan (bot plan) = chiến thuật · Dry run = Tập chay · Practice match = Trận tập · sparring clan = clan tập cùng · Plan trail = Vệt chiến thuật · Quick play = Chơi nhanh.
- Overlay = Overlay · overlay key = phím overlay · In-game menu = Menu trong game · borderless window = cửa sổ không viền · share card = thẻ chia sẻ.
- IRC system lines (full letters, the code adds author/"*"): topic change "topic changed: X" = “đã đổi topic: X” · a topic text "topic: X" = “topic: X” · nick change = “{{old}} giờ là {{new}}” · away = “{{name}} đặt away: ‘…’” · quit/part = “{{name}} đã rời kênh (…)” / “{{name}} đã thoát (…)”. [league] admin lines: formal, full letters, “admin:”/“[league]” prefix kept.
- (app-03) sign a player = tuyển (“Tuyển {{name}}”, “Tuyển thêm {{count}} người chơi”) · match week = tuần thi đấu · W/L/D (form letters) = T/B/H · Knows it (plan) = Thuộc bài · League report = Báo cáo giải (result settled by numbers) · Get ready = Chuẩn bị · first-week guide = hướng dẫn tuần đầu.
- (app-03) Career/Locker room chat lines in the app (irc.*, lockermem.irc.*, coop chat): lowercase, teencode (ko, dc, j, vl, ae, ok, gg), Vietnamese letters with tone marks (the app draws them; only in-game botchat drops them); crude where English is.
- (app-01) Bot friends = **Bạn bot** · bring / Always bring = rủ / Luôn rủ (“Rủ {{name}}”) · Met in a game / Made / After a real player = Gặp trong trận / Tự tạo / Theo người chơi thật · a friend as ringer = người đánh thay (tag “Đánh thay”), Send home = Cho về, Sits out = Ngồi ngoài.
- (app-01) Memory (Bots tab) = **Trí nhớ** · What bots remember = Bot nhớ gì về bạn · Bots remember you = Bot nhớ bạn · a memory = ký ức · moment = khoảnh khắc · bad memory = ký ức xấu · fades = phai · Forget / Forget me / Clear all = Quên / Quên tôi đi / Xóa tất cả · nickname = biệt danh.
- (app-01) Player numbers: Aim / Reflexes / Nerve / Teamwork / Utility / Aggression = Aim / Phản xạ / Bản lĩnh / Phối hợp / Lựu đạn / Máu chiến · form Hot / Steady / Cold = Nóng tay / Ổn định / Lạnh tay · Numbers = Chỉ số.
- (app-01) Bot voices = Giọng bot · voice pack = gói giọng · pack lines = câu trong gói · Live lines = Câu nói trực tiếp · voice model = model giọng nói · Talk vs type = Nói hay gõ · Mic spammers = Spam mic (the bots: bot spam mic) · Soundboard kept · Spray pool = Kho spray · Men and women = Nam và nữ · Understanding what you ask (order files) = Hiểu lời bạn nhờ (Small / Big kept, like misc:voiceChoice).
- (app-01) Grudge = **Thù cũ** (tag THÙ CŨ, label, HLTV reason “Thù cũ: …”) · Derby = Derby · rivalry scale Friendly / Rivals / Heated / Bad blood = Thân thiện / Kình địch / Căng thẳng / Thù hằn · rematch = tái đấu · Cheating claim = Tố hack (verdicts Trong sạch / Không đủ bằng chứng / Có tội) · Reputation = Uy tín (Mờ ám / Vô danh / Được nể / Nổi tiếng).
- (app-01) header.ord = “thứ {{n}}” (sentences put “đứng/xếp” before an ord {{place}}); a bare-number {{place}} in table lines = “thứ {{place}}” · division = hạng (“hạng Open”, “Hạng {{division}}”) · Match simulation levels Quick / Light / Balanced / Every match = Nhanh / Nhẹ / Cân bằng / Mọi trận · seasons = Mùa xuân / Mùa hè / Mùa thu / Mùa đông · cup rounds Tứ kết / Bán kết / Chung kết, entry fee = lệ phí.
- (app-01) IRC system lines, more formats: join = “{{name}} đã vào kênh” (clan join “{{name}} đã gia nhập clan”) · “Now talking in #chan” = “Đang nói chuyện trong #{{chan}}” · away with no message = “{{name}} đặt away” · topic shown on join = “topic: “…”” · “Topic changed to …” = “Đã đổi topic: “…””. In clan chat the player (boss) = “đại ca”; clanmates use tao/m.
- (app-03) Weapon Studio = Studio vũ khí · Class Studio = Studio class · Skin Studio = Studio skin (pattern of Studio sinh vật) · class = class · ability (on a key) = chiêu · power (one effect of an ability/trigger, Weapon Studio bh.* too) = năng lực · Effects (visual) = Hiệu ứng · stock player = người chơi gốc · knockback = bị đẩy lùi (recoil = độ giật, never the same word) · ability menu = menu chiêu.
- (app-03) coach (review feature) = huấn luyện viên (HLV in table heads) · Match reviews = Nhận xét trận · review = nhận xét · co-op host = chủ phòng · officer (co-op) = phó clan · ready check = kiểm tra sẵn sàng · Ready / Can't tonight = Sẵn sàng / Tối nay không được · league table heads P W L +/- = Tr T B +/-.
- (app-03) Bot chat page: line = câu · section = mục · Loner-Strike's lines / your lines = câu của Loner-Strike / câu của bạn · condition = điều kiện · flag = cờ (raise = giương cờ) · regulars = bot quen mặt · a person (human) = người thật · someone = ai đó · team chat = chat đội.
- (app-03) Downloads & features = Tải về & tính năng · order model = model hiểu lệnh · speech model = model giọng nói (shipped) · live-lines voice model = model giọng cho câu nói trực tiếp · threads / memory / graphics card = luồng / RAM / card đồ họa · Talk to the bots = Nói chuyện với bot (shipped) · AI Conversation tiers Light / Full = Nhẹ / Đầy đủ (shipped).
- (app-03, guessed until app-05 settles them) drill = bài tập (Practice drill = bài tập luyện; Build a drill = Tạo bài tập) · Tactics (tool) = Chiến thuật · Get maps & more = “Tải map & thêm” · Create = “Sáng tạo”.
- (app-02) IRC away with a message = “{{name}} đặt away: “…”” (double quotes like the topic lines; replaces the ‘…’ in the first IRC row) · topic changed = “Đã đổi topic: “…”” (app-01's format) · a set topic = “topic: “…””. Chat lines keep tone marks (app-03 rule); the player in clan chat = “đại ca”, clanmates t/m.
- (app-02) Looks (button/dialog) = Ngoại hình · earned looks = ngoại hình giành được · crest = huy hiệu (Crest & tag = Huy hiệu & tag) · jerseys = áo đấu · patch = logo (trên áo) · engraved gun = súng khắc tên · MVP gold trim = viền vàng MVP · clutch decal = decal clutch · clan skin pack = gói skin của clan.
- (app-02) Career badges: Fell / dead = Đã tan rã · Was Hardcore / Was Real time = Từng là Hardcore / Từng là Thời gian thực · The ultimate run = Thử thách tối thượng · Custom badge = TÙY CHỈNH (marked Custom = gắn nhãn Tùy chỉnh).
- (app-02) League editor: tier = hạng đấu (Tier {{n}} = Hạng {{n}}) · Practice partner = Clan tập cùng · map pool = danh sách map · the era's maps = map của thời kỳ · world code / world seed = mã thế giới / Seed thế giới.
- (app-02) Transfers: poach / poaching = lôi kéo · approach = tiếp cận · pull = sức hút · loyalty = lòng trung thành · ask quietly = hỏi nhỏ · signing fee = phí ký hợp đồng · transfer fee = phí chuyển nhượng.
- (app-02) Night stops: counted as leaving = tính là rời trận · benefit of the doubt = châm chước · Go on (button) = “Đánh tiếp: chơi” / “Đánh tiếp: xem” · Game feel = Cảm giác trận đấu · Highlights = Highlight · milestone = cột mốc · coach contracts / goals = mục tiêu của huấn luyện viên · Match report (MOTD) = Báo cáo trận.
- (app-02) Team page buttons: Swap… = Đổi chỗ… · Bench… = Cho ngồi dự bị… · Put in lineup… = Đưa vào đội hình… · chemistry = sự ăn ý · Kick by topic = kick bằng topic · A DM = Nhắn riêng.
- (app-02) {{place}} bare number in Career lines = “hạng {{place}}” (VAL-vi ruling) and “hạng {{place}}/{{clans}}” for “place X of Y”; before header.ord use “Xếp {{place}}” so either form reads.
- (app-04) Map editor: invalid solid = khối không hợp lệ · valid brush = brush hợp lệ · Triangulate = Chia tam giác (menu “Sửa › Chia tam giác khối không hợp lệ”) · Background pictures = Ảnh nền · portal / leaf kept · Sky box kept (sky = bầu trời) · Texture lights = Texture phát sáng · Decal / Decal tool = Decal / công cụ Decal · Path corners = Path corner · compile profile = profile biên dịch · switches = tham số · Focus (layout) = “Tập trung” (shipped).
- (app-04) Terrain tool = **Địa hình** · modes Create / Sculpt / Paint = Tạo / Nặn / Phủ · Raise / Lower / Flatten / Smooth / Noise / Walkable = Nâng / Hạ / San phẳng / Làm mịn / Gồ ghề / Đi được · Brush / Erase / By slope = Cọ / Tẩy / Theo độ dốc · Paint by slope = Phủ theo độ dốc · Radius / Strength / Falloff = Bán kính / Cường độ / Độ mềm · cell = ô · Resample = Lấy mẫu lại · heightmap kept · Engine limits = Giới hạn engine · Ramp tool = Dốc · surf ramp = dốc surf · Make ramp = Tạo dốc.
- (app-04) Map insights: Quick bot test = Test bot nhanh · Timings = Thời gian chạy · heat map = heatmap · hot spot = điểm nóng · stuck spots = Chỗ bị kẹt · Map simulator = Mô phỏng map (shipped). Health weapon test: Weapon test = Test vũ khí · stock weapon = vũ khí gốc · Time to kill = Thời gian hạ gục · Win share = Tỉ lệ thắng · era playbooks = bài đánh kiểu thời đó · Test plans = Test chiến thuật.
- (app-04) Locker room chips: likes you more / less = quý bạn hơn / bớt quý bạn · starter = người đá chính · sits out = ngồi ngoài · the bench plays = người dự bị vào đánh · IRC mode line = “{{name}} đặt mode +m” · IRC action lines “* …” in third person present · quit with reason = “{{name}} đã thoát (Ping timeout)” (IRC reasons like Ping timeout kept) · part a channel = “{{name}} đã rời kênh #chan (…)”.
- (app-06) Weapon Studio form: projectile = vật thể bay · clip / spare ammo = băng đạn / đạn dự trữ · spread = độ tản (Laser / Cone / Pattern = Laser / Hình nón / Mẫu cố định) · pellets = viên chì · fire modes Semi / Auto / Burst / Pump / Bolt = Bán tự động / Tự động / Loạt / Pump / Bolt · alt fire = bắn phụ · fuse = ngòi nổ · ricochet = nảy bật · chain = xuyên chuỗi · split / child = tách / mảnh con · Part only = “Chỉ làm thành phần” (tag Thành phần) · Range tab = Tầm bắn · logic graph kept; logic.open = “Sửa trong Studio chế độ chơi” (every quote of Open logic graph uses it).
- (app-06) Powers (bh.*): Teleport Dịch chuyển · Knockback Đẩy lùi · Self boost Tự đẩy · Pull Kéo · Grapple Móc kéo · Let go Thả móc · Freeze Đóng băng · Slow Làm chậm · Burn Đốt cháy · Poison Độc · Heal Hồi máu · Lifesteal Hút máu · Homing Tự dẫn · Charge up Tụ lực · Steal ammo Cướp đạn · Mark Đánh dấu · Dash Lướt · Invisible Tàng hình · Double jump Nhảy đôi · Wall climb Leo tường · Aura Hào quang · Scream Tiếng hét · Telefrag, Jetpack kept.
- (app-06, guessed until nodes-01 settles them) new node titles: On Weapon Fire = Khi vũ khí bắn · On Weapon Hit = Khi vũ khí trúng · On Projectile Land = Khi vật thể bay chạm đất · Set Class = Đặt class (shipped Weapon Fired = Đã bắn stays distinct).
- (app-06) Tactics: plan = chiến thuật · Playbook kept · Saved throws = Pha ném đã lưu (a throw = pha ném) · group = nhóm · stop = điểm dừng · spot (post-plant) = chỗ · broke = cháy túi · Buy anyway / Save = Force / Save · template names kept as CS slang (Rush, Execute, Split, Default, Fake, Eco rush, Anti-eco, Stack) or short Vietnamese (Pick rồi vào, Cài rồi giữ, Push rồi lùi, Giữ rồi retake) · GMS_BOT_LS_PLANS quoted as “Bot dùng chiến thuật” (guessed until game-01).
- (app-06) Skin Studio: recolor modes Tint / Hue / Color = Phủ màu / Sắc độ / Đổi màu · sticker kept · Mirror = Lật gương · slots First person / In hands / On the ground / Player model = Góc nhìn thứ nhất / Trên tay / Dưới đất / Model nhân vật · Put in my game = Đưa vào game · Take out = Gỡ ra · Earned = Giành được.
- (app-06) Settings: Accessibility = Trợ năng · Color vision = Thị giác màu · Reminders = Lời nhắc · Quiet hours = Giờ yên lặng · Overlay key = Phím overlay · Jump to = “Đi tới” (editor's Go to) · overlay Back to game = “Quay lại game” (guessed until app-05) · server page sections Overview / Game / Players / Library / Advanced = Tổng quan / Game / Người chơi / Thư viện / Nâng cao · Chat commands = Lệnh chat · Export for any server = Xuất cho mọi server · Base spot = Chỗ xây base · Shop prices (GMS_LST_SHOP_SCALE) quoted “Giá cửa hàng” (guessed until game-01).
- (lead 13:18) a bare-number {{place}} is "thứ {{place}}"; this overrides the app-02 "hạng {{place}}" line ("hạng" = division).
- (app-02 v1) correction to the (app-02) {{place}} row: a bare-number {{place}} = “thứ {{place}}” (lead 13:05; “hạng” is the division word), “thứ {{place}}/{{clans}}” for place X of Y; lines that get header.ord keep “Xếp {{place}}”. sign a player = tuyển everywhere (“tuyển thêm”, “trước khi tuyển”); “ký hợp đồng” only in signing fee.
- (lead 13:31) starter = người đánh chính (not đá chính, a football word).
- (app-04 v2) casual "off nights" in era chat (nights with no match, e.g. czRelease) = đêm rảnh (not the Career off-night đêm tập) · the Tactics playbook quoted in Map simulator (health:plans.book) = Playbook · Locker room division talk = hạng (“clan ở hạng trên”).
- (app-06 v1) Saved throws (Tactics) = **Đường ném đã lưu** (a throw = đường ném), the same /savethrow throws Practice ships as “Thư viện đường ném”; replaces “Pha ném đã lưu” in the (app-06) Tactics row. Confirmed: Giá cửa hàng, Bot dùng chiến thuật, Khi vũ khí bắn / Khi vũ khí trúng / Khi vật thể bay chạm đất, Đặt class, Knockback Đẩy lùi vs recoil Độ giật.
- (app-05) nav: Get maps & more = “Tải map & thêm” · Create = “Sáng tạo” (app-03 guesses kept) · hub Host = Mở server · Library hub = Thư viện của tôi · Jump to = Đi tới… · Match reviews = Nhận xét trận · Bot memory page = Trí nhớ của bot · Mic spammers page = Spam mic · Effects = Hiệu ứng · Bot chat = Chat của bot · Quick play = Chơi nhanh. Overview (map picture) = radar (Cài radar / Tạo radar). Named bots = Bot có tên (levels Gà mới / Trung bình / Khá / Pro) · Man / Woman = Nam / Nữ.
- (app-05) Practice: drill = bài tập · Build a drill = Tạo bài tập · Grenades / Prefire / Retakes / Aim & DM warmup / Executes / Review = Lựu đạn / Prefire / Retake / Aim & khởi động DM / Execute / Tổng kết · Lineup library = Thư viện đường ném (lineup = đường ném) · sparring side = đội tập cùng · the Tactics book = Playbook · off-night = đêm tập · active minutes = phút hoạt động · Jump-throw key = Phím nhảy ném · Dry run = Tập chay. Test range (range:*): stock player = người chơi gốc · spread = độ tản · kick = độ giật · units kept as “unit”, s = giây · Telefrag kept. Locker room mem.* lines: “Bạn …”, the remembering bot = “mình”.
- (rust) fence (gamelimits, a Linux sandbox) = lớp giới hạn của game · live lines program = chương trình câu nói trực tiếp · build a mode/weapon logic = biên dịch · put back (update/backup) = trả lại · sent back = gửi lại · scrapbook card = thẻ trong “Bảng điểm” · Ramp form words: bank = độ nghiêng · lip = đỉnh phẳng · end cap = đầu vát · piece(s) per curve = khúc / số khúc mỗi khúc cong · joint = chỗ nối · clip layer = lớp clip.
- (game-01) GMS values (the app's mode settings, app-05 rules:notes match): Men and women = Nam và nữ: Toàn nam / Phần lớn nam / Vài người nữ / Nửa nam nửa nữ / Toàn nữ · Talk vs type = Nói hay gõ: Luôn gõ / Phần lớn gõ / Thỉnh thoảng nói / Như pub / Phần lớn nói / Luôn nói · Mic spammers = Spam mic; How many bots = Bao nhiêu bot: Hiếm / Vừa / Nhiều; How often they play = Bật thường xuyên cỡ nào: Thỉnh thoảng / Thường xuyên / Liên tục · Bots use tactics = Bot dùng chiến thuật: Không bao giờ / Thỉnh thoảng / Luôn luôn · Shop prices = Giá cửa hàng: Một nửa / Thường / 1,5x / Gấp đôi · Wait for a person / Bots play anyway = Chờ người thật / Bot vẫn chơi · Drop in from the sky = Thả dù từ trên trời · Scarce = Khan hiếm · Kept / Removed = Giữ / Bỏ · (the game's) = (game gốc) · (classic ZE) = (ZE cổ điển) · seconds in values = “5 giây”, decimals 1,5x / 0,25x.
- (game-01) Power names (Apply Power, Class Studio) = Weapon Studio bh.* words: Làm chậm · Đóng băng · Đốt cháy · Độc · Đánh dấu (phát sáng đỏ) · Đẩy lùi · Hồi máu · Tốc độ · Khiên · Damage boost = Tăng sát thương · Tàng hình · Trọng lực · Nhảy đôi · Leo tường · Jetpack. ability = chiêu (Ability 1 = Chiêu 1), cooldown = hồi chiêu.
- (game-01) Studio node titles (nodes-01): new On-events use “Khi …” (Khi vũ khí bắn / Khi bắn phụ / Khi vũ khí trúng / Khi vật thể bay chạm đất / Khi vật thể bay đụng người chơi / Khi vật thể bay nảy / Khi vũ khí nạp đạn / Khi rút vũ khí / Khi vũ khí hạ gục / Khi dùng vật phẩm / Khi mua vũ khí tùy chỉnh / Khi nhận class / Khi dùng chiêu) · Set Class = Đặt class · Get Class = Class hiện tại · Use Ability = Dùng chiêu · Reset Ability Cooldown = Làm mới chiêu (shipped Reset Cooldown = Đặt lại hồi chiêu) · Apply Power / Clear Powers / Has Power = Áp năng lực / Gỡ năng lực / Có năng lực? · Bot Say = Bot chat · Take Custom Weapon = Lấy lại vũ khí tùy chỉnh · hint kinds as toolsCommon (Chỗ camp, Chỗ bắn tỉa, Điểm phòng thủ, Nút bấm, Chỗ xây base, Nhảy, Ngồi, Vùng tránh).
- (game-01) In game: Practice lineup = đường ném (a throw, never the team lineup) · Plan trail = Vệt chiến thuật · second %s of PRAC_*EXEC* = “(phe %s)” · Jailbreak Line up = Xếp hàng (vi.ini maps “xếp hàng”), open the cells / freeze / simon says / go stay English · gm_tactics phrases English, marked “(tiếng Anh)” · Practice “Build a drill here” = “Tạo bài tập tại đây” · Career Timeout (F3 menu) = Tạm dừng chiến thuật · knife-round/overtime words as shipped SC_*.
- (botchat-01) Jailbreak bot chat (no tone marks, as shipped botchat/vi): cells = buong giam · ring = vo dai · warden = quan nguc · prisoner = tu nhan · the bot warden says the game order names (simon bao, den do den xanh, tron tim, dam boc); a phrase the player types stays English when orders/vi.ini lacks it (“m chua go simon says”) · KOS, freekill, freeday, last request/lr kept. {said}/{ask}/{job} sit after a colon or in parentheses (“m noi: {said}”, “di lam ({job})”); unknown players/teammates = m, dua, no (never thang/ong/anh).
- (rust v1) correction to the (rust) ramp row: a curve of the ramp = **đoạn cong** as the editor writes it (rampTool.piecesTip “Số khúc trong mỗi đoạn cong”), so pieces per curve = số khúc mỗi đoạn cong (never “khúc cong”: piece is khúc). Windows firewall button = “Cho phép truy cập”.
- (rust v2) correction to the (rust) row: fence (gamelimits) = **sandbox của game** (shipped servers:security.sandbox “Game chạy trong sandbox”), not “lớp giới hạn” · put back: a backup restore = khôi phục (“chưa được khôi phục”), put back as it was = đưa về như cũ / đưa về chỗ cũ (like common:modeGroups.putBack “Đưa về chỗ cũ”), never “trả lại” · sent back = gửi lại (kept) · Weapon Studio behaviors (bh.*) = năng lực in every check line (“Thêm năng lực”).
- (game-01/nodes-01 v1) corrections to the (game-01) rows: Damage boost = **Power-up sát thương** (same power as app-06 weapons:bh.power; LSW_HUD_POWER and the power~ node choices) · Take Custom Weapon = **Thu vũ khí tùy chỉnh** (pairs with shipped Take Weapon “Thu vũ khí”; out pin Taken = Đã thu) · On Human Pressed Button = “Khi phe người bấm nút” (distinct from shipped “Người chơi nhấn nút”).
- (game-01/nodes-01 v2) corrections to the (game-01) rows: Damage boost (Apply Power choices, LSW_HUD_POWER) = **Power-up sát thương** (same power as weapons:bh.power; replaces Tăng sát thương) · in-game Loner-Strike menu lines follow career:overlay2.menuLines: Timeout = Timeout (replaces Tạm dừng chiến thuật), Orders = Lệnh, Game mode = Chế độ chơi, calls hint = Gợi ý hoặc gạt đi trong chat đội; order labels as overlay2.panel.orders (Theo tôi, Drop AWP cho tôi).
- (top-6) Add existing servers: Remove from this computer only = Chỉ gỡ khỏi máy tính này · look for servers (adopt) = Tìm server · Where it runs = Chạy ở đâu · quoted Add one you already run = shipped “Thêm server bạn đang chạy sẵn”
