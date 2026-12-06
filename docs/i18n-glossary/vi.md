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
| Beta | **Beta** (kept) | |
| Effects / Rotation / Overview / Mods / Skins | Hiệu ứng / Xoay vòng / Tổng quan / Mod / Skin | |

Why kept: Vietnamese gamers write these words in English in every Facebook group and YouTube
title (demo CS, replay, preset, addon, callout, beta); the Vietnamese forms ("bản ghi", "phát lại",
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
