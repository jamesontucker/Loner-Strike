# Persian (fa) glossary

AMX Mod X code: `fa`. Right to left. Readers: Iranian (and Afghan, Tajik-reading) CS 1.6
players; Iran's CS 1.6 scene is large (گیم‌نت generation, many private servers, clan wars).
Iranian CS keeps a lot of English as loanwords in Persian letters (بات، راند، هدشات، اسپاون،
ریسپاون، راش، کمپ، کیک، بن، ادمین، کانفیگ، کراس‌هیر) next to plain Persian words (نقشه، تیم،
گروگان، نارنجک، تنظیمات). Write what they read on Persian forums and in Persian software, not
a dictionary. Started 2026-12-05 (batch 3); terms settled by the first translator.

## Notes for translators

- **Register: standard written Persian, friendly.** Not colloquial spelling (می‌شه, نمی‌دونم)
  and not bureaucratic Arabic-heavy Persian (مذکور, فوق‌الذکر, لذا, می‌باشد). Persian words
  where they're the everyday ones (ذخیره, حذف, تنظیمات), the gamers' loanwords where players
  use them (بات, راند, هدشات). "است" not "می‌باشد".
- **Address**: the informal singular imperative, the teammate voice used for every language
  (انتخاب کن, دوباره امتحان کن, بزن, باز کن). Never کنید / بفرمایید. Buttons and menu items
  are nouns or short verbal nouns as Persian software writes them: ذخیره, لغو, حذف, بستن,
  نصب, شروع, توقف, راه‌اندازی دوباره, پیوستن, افزودن. Instructions inside sentences use the
  singular imperative.
- **Busy labels**: «در حال …» + verbal noun + "…": در حال ذخیره…, در حال بارگذاری…, در حال
  نصب…, در حال اتصال…, در حال خواندن…, در حال ارسال…. Working… = در حال انجام…
  (not «در حال کار…»). Done. = تمام شد. (not «باشه»). OK = باشه / تأیید.
- **Errors**: "X نشد" / "نتوانستیم X" with the reason at the end: «ذخیره نشد ({{reason}}).»,
  «به برنامه دسترسی نداریم.», «فایل اضافه نشد.» Couldn't reach = «… در دسترس نیست».
- **Lost track of X**: «ردِ X را گم کردیم.» (ردِ دانلود را گم کردیم), never «پیگیری نشد».
- **Letters**: Persian ی and ک (U+06CC, U+06A9), never Arabic ي ك (the language check flags
  them); ه not ة. Hamza as standard (رأی, مسئله, ئ). No tashkil except ezafe ـهٔ (below) and
  the occasional kasra that removes a real ambiguity (ردِ).
- **Ezafe after silent ه**: ـهٔ (ه + U+0654): نقشهٔ de_dust2, صفحهٔ تنظیمات, چرخهٔ نقشه‌ها.
  After other endings the ezafe is not written: «بازی جدید», «سرور اختصاصی». Don't write ـه‌ی.
- **نیم‌فاصله (ZWNJ, U+200C)** where Persian needs it: می‌شود, نمی‌توان, بات‌ها, هم‌تیمی,
  به‌روزرسانی, راه‌اندازی, پیش‌فرض, تنظیم‌شده, نقشه‌ها, اسلحه‌ها, ‌ای after ه (نقشه‌ای).
  Not needed after a letter that doesn't join forward: سرورها, کاربران, دورها. Use the real
  character, not a space and not nothing. Verb prefix می/نمی always with ZWNJ.
- **Punctuation**: Persian comma ، and question mark ؟, semicolon ؛, quotes « ». Full stop ".",
  colon ":" and the ellipsis "…" as in English. "!" sparingly.
- **UI names inside sentences** (pages, tabs, buttons, settings, options, pins, nodes): in
  « », as translated: «ذخیره» را بزن، در «تنظیمات»، گزینهٔ «هیچ». Menu paths: «تنظیمات > راهنما»
  (`&gt;` in markup texts: «تنظیمات &gt; راهنما»). ">" and "« »" mirror by themselves in RTL
  (bidi mirrored characters), so write them as in English order. Button = «دکمه».
- **Inserted names** ({{name}} {{map}} {{game}} {{mode}}, %s): Persian doesn't decline, but
  never glue a suffix or plural ـها / ezafe onto a placeholder: put a noun in front
  («نقشهٔ {{map}}», «بازی {{game}}», «حالت {{mode}}») or use a colon form
  («حذف شد: {{name}}»). «را» after a placeholder is a separate word and fine
  («{{name}} را حذف کن»).
- **Digits: 0-9**, like the rest of the app: counts, ports, addresses and the formatted dates
  use Latin digits (`_meta.json` `intl: fa-u-nu-latn`, which keeps the Solar Hijri calendar).
  Don't type ۱۲۳ in strings. Decimal point "." (0.5), thousands ","; `$16,000` as the game
  shows money.
- **Units**: KB, MB, GB, ms, FPS stay Latin. Time words written out: ثانیه, دقیقه, ساعت, روز
  («5 ثانیه», «{{n}} دقیقه پیش»); in compact spots «ث» / «د» only when the English is "s" / "m"
  in a tight label next to a number.
- **Right to left**: arrows in text point the other way (→ becomes ←, ← becomes →; "Next →" =
  «بعدی ←»); keep `{{placeholders}}` where the sentence needs them; bidi keeps a Latin name or
  number inside Persian text in order. Don't insert direction marks by hand, with one
  exception: a file extension with a leading dot right after Persian text (".zip", "(.sma)")
  shows as "zip." in RTL. Write «فایل zip» / «فایل map» where «فایل» names it; elsewhere put
  one LRM (U+200E) right before the dot. Signs before numbers flip the same way: negative
  numbers in prose are «منفی 90» («عددی از منفی 100 تا 100», «(منفی 1: وسط)»), "+50 %" is
  «50 % … بیشتر», signed axes «(محور Z مثبت)». An arrow between two Latin words (target →
  targetname) stays → (the Latin run keeps its order); flip arrows only in Persian text.
- **Plurals**: one/other (0 and 1 take "one"); Persian uses the singular after numbers
  ("5 بات", "3 نقشه", never "3 نقشه‌ها"), so both forms are usually identical: write both.
  Ordinals: `_ordinal_other` only, «{{count}}مین» / «{{count}}ام» glued to the number
  (a number is not a name): «هر {{count}}مین موج»; ranks «نفر {{count}}» or «{{count}}ام».
- **No gender** in Persian: no issue with the user's or players' gender. Keep "you" singular
  (تو), not ‌شما.
- **Things vs people**: "another one" = یکی دیگر / یک X دیگر (thing); "X's own" = X خودِ:
  «صدای خودِ بازی», never «خودش» for a thing in a label.
- Names stay in Latin: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver, AMX Mod
  X, ReGameDLL, ReHLDS, Metamod, GameBanana, Discord, Cloudflare, map names, cvars, console
  commands, file names, CT/T, AWP, M4, AK, HE.
- **Game and OS menus** keep the names the user sees: CS 1.6 has no Persian UI ("New Game",
  "Find Servers", "Options" stay English in quotes); Windows/macOS menus as the Persian OS shows
  them only when sure; else the English name in quotes.
- **In game**: the game draws Persian backwards and unjoined (notes/I18N-SCRIPTS.md), so Persian
  players get the game in English. `loner_fa.txt` holds only the keys the app reads (`GMS_*` and
  the mode/add-on/preset texts). No bot chat lines. CS radio/announcer lines, Half-Life
  soundtrack names and bot command examples (go b, rush a...) stay English.
- Length: Persian runs about as long as English; keep tabs, sidebar items and buttons to the
  shortest common word.

## CS gameplay

| English | فارسی | Notes |
|---|---|---|
| round | راند | راند بعدی، راند چاقو |
| match | مسابقه / مچ | "مسابقه" in labels, "مچ" fine in chat-like text |
| map | نقشه | players say مپ; the app writes نقشه; map names never translated |
| mode / game mode | حالت / حالت بازی | mods are «ماد» (below), never mix them |
| bot / bots | بات / بات‌ها | «ربات» only in long explanations |
| difficulty | سختی | Easy آسان, Normal معمولی, Hard سخت, Expert حرفه‌ای |
| Terrorists / T | تروریست‌ها / T | |
| Counter-Terrorists / CT | ضدتروریست‌ها / CT | CT in compact labels |
| team / side | تیم / سمت | "switch sides" = عوض کردن سمت |
| bomb / C4 | بمب / C4 | bomb = the C4 only, never a grenade |
| plant / defuse | کاشتن بمب / خنثی کردن بمب | planted = کاشته شد, defused = خنثی شد |
| defuse kit | کیت خنثی‌سازی | |
| bomb site | سایت بمب / سایت A | |
| hostage / rescue | گروگان / نجات دادن | |
| frag | فرگ | in stats «کیل» |
| kill / death | کیل / مرگ | K/D kept; "killed" verb = کشت / کشته شد |
| headshot | هدشات (HS) | |
| health / HP | جان / HP | |
| armor / Kevlar / helmet | زره / جلیقه / کلاه | |
| spawn / respawn | اسپاون / ریسپاون | spawn point = نقطهٔ اسپاون; respawned = ریسپاون شد; Revive (a downed teammate) = زنده کردن, never ریسپاون |
| buy / buy menu / buy time | خرید / منوی خرید / زمان خرید | |
| money | پول | |
| freeze time | زمان فریز | |
| friendly fire | شلیک به هم‌تیمی (FF) | |
| teammate | هم‌تیمی | |
| knife | چاقو | knife round راند چاقو |
| weapons | اسلحه | weapon names as the game shows (AWP, دیگل for Deagle in prose) |
| grenade / HE / flashbang / smoke | نارنجک / نارنجک HE / فلش / اسموک | grenades = نارنجک‌ها |
| bullet / ammo | گلوله / مهمات (تیر) | projectile (Studio) = پرتابه |
| primary / secondary | اسلحهٔ اصلی / کمری | |
| bunnyhop / bhop | بانی‌هاپ / bhop | |
| camp / camper / rush | کمپ کردن / کمپر / راش | |
| eco / clutch / force buy | اکو / کلاچ / فورس‌بای | |
| spray (logo) | اسپری | spraying bullets = اسپری کردن / رگبار |
| warmup / overtime / half-time | گرم کردن / وقت اضافه / پایان نیمه | |
| scoreboard | جدول امتیازات | |
| spectate / spectator | تماشا / تماشاگر | |
| ping / lag / AFK | پینگ / لگ / AFK | |
| clan / clan tag | کلن / تگ کلن | |
| scrim / mix / pub | اسکریم / میکس / سرور پابلیک | |
| cheater / hacker / cheat | چیتر / هکر / چیت | wallhack, aimbot, spinbot kept in Latin |
| God mode / noclip | گادمود / noclip | |
| rock the vote / rtv | رأی‌گیری نقشه (rtv) | keep `rtv`, `/nominate` |
| nominate | نامزد کردن (نقشه) | |
| demo (.dem) | دمو | |
| kill feed | کیل‌فید | |
| radio commands | دستورهای رادیو | radio lines stay English |
| callouts | کال‌اوت‌ها | the place names players call |
| personality | شخصیت | |
| regular (bot/player who keeps coming back) | پای ثابت | |
| ready / not ready | آماده / آماده نیست | `/ready` kept |
| captain | کاپیتان | |
| draw | مساوی | |
| tilt | تیلت شدن / اعصاب‌خوردی | |

## The app

| English | فارسی | Notes |
|---|---|---|
| app | برنامه | |
| game | بازی | |
| Play (page/button) | بازی | the start-a-match button «شروع بازی» where room allows |
| server / dedicated server | سرور / سرور اختصاصی | |
| host / hosting | میزبانی / میزبانی کردن | "a game you host" = بازی‌ای که خودت میزبانش هستی |
| setup / set up | نصب و راه‌اندازی / راه‌اندازی کردن | "Run full setup" = اجرای کامل نصب و راه‌اندازی |
| install / reinstall | نصب / نصب دوباره | |
| Repair | تعمیر | |
| Mods (page) | مادها | a mod = ماد |
| add-on / Add-ons | افزونه / افزونه‌ها | feature name |
| plugin | پلاگین | AMXX plugin; "افزونه" is taken by add-ons |
| Rules (page) | قوانین | match settings |
| Fun & effects | سرگرمی و افکت‌ها; sidebar «سرگرمی» | |
| Settings | تنظیمات | |
| preset / Presets | پیش‌تنظیم / پیش‌تنظیم‌ها | |
| admin / owner / moderator / VIP | ادمین / مالک / ناظر / VIP | role names: مالک، ادمین، ناظر، VIP |
| moderation | مدیریت بازیکنان | page name «مدیریت بازیکنان» |
| kick / ban / mute / gag | کیک / بن / بی‌صدا کردن (میوت) / بستن چت | nouns: کیک، بن، بی‌صدا، بستن چت |
| slay / slap | کشتن (slay) / سیلی (slap) | |
| map rotation | چرخهٔ نقشه‌ها | |
| Tools | ابزارها | |
| editor / map editor | ویرایشگر / ویرایشگر نقشه | |
| built in | داخلی | built-in maps = نقشه‌های داخلی |
| docs | مستندات | |
| bot −/+ buttons | حذف یک بات / افزودن یک بات | |
| Game Mode Menu (in game) | منوی حالت‌ها (F3) | |
| nav / nav file | nav / فایل .nav | |
| learn (a map) | یاد گرفتن | Re-learn = یادگیری دوباره |
| waypoint | ویپوینت | |
| build / compile | کامپایل کردن | "didn't build" = کامپایل نشد |
| Get more | دریافت بیشتر | page name |
| Skins & models | اسکین‌ها و مدل‌ها | |
| player model | مدل بازیکن | |
| sound pack | بستهٔ صدا | |
| pack (maps) | بسته | |
| favorite | علاقه‌مندی‌ها / مورد علاقه | |
| hidden | پنهان | |
| Community | کامیونیتی | feature name; the page of shared creations |
| backup / restore | پشتیبان / بازیابی | "Back up now" = پشتیبان‌گیری الان |
| defaults | پیش‌فرض‌ها | "Restore defaults" = بازگشت به پیش‌فرض‌ها |
| phone / phone panel | گوشی / پنل گوشی | |
| QR code | کد QR | |
| token | توکن | |
| port | پورت | |
| router | مودم (روتر) | Iranian homes call it مودم |
| firewall | فایروال | |
| Find servers | پیدا کردن سرور | |
| player slots | اسلات بازیکن | |
| upload / download | آپلود / دانلود | |
| update | به‌روزرسانی | "Update now" = به‌روزرسانی الان |
| next map | نقشهٔ بعدی | |
| Stats | آمار | |
| Welcome page | صفحهٔ خوش‌آمد | |
| Play with friends | بازی با دوستان | |
| Servers / Maps / Sounds | سرورها / نقشه‌ها / صداها | |
| My library | کتابخانهٔ من | |
| AI agent | ایجنت هوش مصنوعی | not «دستیار» (that is a Shared control helper) |
| AI Conversation | گفت‌وگوی هوش مصنوعی | feature name (feature-names.md); was "Smarter chat" |
| AI & voice (server tab) | هوش مصنوعی و صدا | |
| console | کنسول | |
| cvar | cvar | |
| log | لاگ | "chat log" = لاگ چت |
| version | نسخه | |
| file / folder | فایل / پوشه | |
| link | لینک | |
| crash | کرش | |

## UI verbs

| English | فارسی |
|---|---|
| Save / Saving… / Saved | ذخیره / در حال ذخیره… / ذخیره شد |
| Cancel | لغو |
| Close | بستن |
| Back | بازگشت |
| Next / Previous | بعدی / قبلی |
| Try again | دوباره امتحان کن |
| Delete / Remove | حذف / برداشتن (or حذف when it deletes) |
| Install / Reinstall / Uninstall | نصب / نصب دوباره / حذف نصب |
| Start / Stop | شروع / توقف |
| Restart (server, app) / Restart (round) | راه‌اندازی دوباره / شروع دوبارهٔ راند |
| Open | باز کردن |
| Add | افزودن |
| Edit | ویرایش |
| Copy / Copied | کپی / کپی شد |
| Paste / Cut / Duplicate | جای‌گذاری / برش / تکثیر |
| Undo / Redo | واگرد / انجام دوباره |
| Import / Export | درون‌ریزی / برون‌بری |
| Rename | تغییر نام |
| Search | جستجو |
| Show / Hide | نمایش / پنهان کردن |
| Refresh / Reset | تازه‌سازی / بازنشانی |
| Apply | اعمال |
| Switch (game) | تغییر / رفتن به |
| Got it | فهمیدم |
| Learn more | بیشتر بدان |
| Enable / Disable; On / Off | فعال / غیرفعال؛ روشن / خاموش |
| Couldn't … | … نشد / نتوانستیم … |

## Setting option labels (quoted in rules notes)

Fixed = ثابت, Fill server = پر کردن سرور, Per human = به ازای هر آدم, Minimal = کم, Radio =
رادیو, None = هیچ, Remove = برداشتن, Players vote = رأی بازیکنان, Next on the list = بعدی در
لیست, Random from the list = تصادفی از لیست, Toxic = سمی (توکسیک), Friendly = دوستانه, Plain =
ساده, Closet / Mixed / Rage = مخفی / ترکیبی / ریج, Mostly = بیشتر وقت‌ها, Always = همیشه, Their
own way = به روش خودشان, "Bots can be rude" = «بات‌ها می‌توانند بی‌ادب باشند», "Spawn
protection" = «محافظت اسپاون», "Bots answer you" = «بات‌ها جوابت را می‌دهند», "Welcome screen"
= «صفحهٔ خوش‌آمد», Random (spawns) = تصادفی.

## Bot styles

اصلی (Original), لابی تازه‌کارها, سرور پابلیک, لابی ترکیبی, گیم‌نت (LAN party), مچ‌میکینگ,
قدیمی‌ها (Old-timers), کهنه‌کارها (Veterans), تمرکز کامل (Locked in), خدایان (Gods), هکرها
(Hackers). One old-timer = «قدیمی».

## Servers, sharing and moderation

| English | فارسی | Notes |
|---|---|---|
| Join (server button) | ورود; busy «در حال اتصال…» | |
| Who can join (tab) | چه کسی می‌تواند وارد شود | options: همین شبکه، هر کسی که آدرس را دارد، فهرست‌شده در Steam |
| join password | رمز ورود | |
| console password (RCON) | رمز کنسول (RCON) | |
| Overview / Health (tabs) | نمای کلی / سلامت | |
| Rotation & extras | چرخه و امکانات بیشتر | |
| Website, downloads & Discord | سایت، دانلودها و Discord | |
| Spectators & demos | تماشاگرها و دموها | |
| Shared control | کنترل مشترک | "What people changed" = چه کسی چه چیزی را تغییر داد |
| People who can run it | کسانی که می‌توانند اداره‌اش کنند | |
| helper | دستیار | |
| invite | دعوت / دعوت‌نامه | |
| Fast downloads | دانلود سریع | |
| Daily restart | راه‌اندازی دوبارهٔ روزانه | |
| machine (VPS) | ماشین (VPS) | "Linux server" = سرور لینوکس |
| provider (hosting) | ارائه‌دهنده | |
| bot brain | مغز بات | |
| Wipe and rebuild | پاک کردن و ساخت دوباره | |
| tick rate | تیک‌ریت | |
| public address | آدرس عمومی | |
| SSH key / private key / public key | کلید SSH / کلید خصوصی / کلید عمومی | passphrase = عبارت عبور |
| fingerprint | اثر انگشت | |
| service | سرویس | |
| mirror | میرور | |
| report (player) | گزارش / گزارش دادن | `/report` kept |
| swear filter / star it out / don't send | فیلتر فحش / ستاره بزن / ارسال نکن | "don't send" blocks the whole message |
| ban for good | بن دائمی | |
| claim (a server) | تصاحب کردن | official server = سرور رسمی |
| supporter | حامی | supporter VIP = VIP حامی |
| VIP & donations | VIP و حمایت مالی | donate link = لینک حمایت |
| spawn gear | تجهیزات اسپاون | |
| reserved slot | اسلات رزرو | |
| abilities | توانایی‌ها | double jump = پرش دوبل, grappling hook = قلاب (hook) |
| vote kick / vote ban | کیک با رأی‌گیری / بن با رأی‌گیری | |
| timed chat messages | پیام‌های زمان‌دار چت | prefix = پیشوند |
| server browser | لیست سرورها | |
| latency (column) | پینگ | |
| webhook / tunnel | وب‌هوک / تونل | Cloudflare UI names kept in English |
| revoke (access) | لغو دسترسی | «واگرد» is Undo only |

## Backend messages and map editor

| English | فارسی | Notes |
|---|---|---|
| Couldn't X ({{reason}}). | X نشد ({{reason}}). | reason at the end |
| hidden server | سرور پنهان | bot training / test runs |
| simulation | شبیه‌سازی | |
| map knowledge | دانش نقشه | |
| area (nav) / place name | ناحیه / نام مکان | |
| hints (bot) | راهنمایی‌ها (هینت) | camp/sniper spot = جای کمپ / جای اسنایپ, hold point = نقطهٔ نگه‌داشتن, avoid zone = ناحیهٔ دوری, preferred route = مسیر ترجیحی |
| creature / creature type | موجود / نوع موجود | |
| kinds of people (people.ini) | تیپ آدم‌ها | |
| graph (Studio) | گراف | |
| data table | جدول داده | |
| brush, entity, texture, prefab, visgroup, WAD, classname | براش، انتیتی، تکسچر، پریفب، visgroup، WAD، classname | |
| face (brush) / vertex | سطح / رأس | |
| grid / snap | گرید / اسنپ | "Snap to grid" = چسباندن به گرید |
| hollow / carve / shear | توخالی کردن / حکاکی (carve) / برش مایل (shear) | |
| component (ls_ entities) | کامپوننت | |
| compiler | کامپایلر | |
| remix | ریمیکس | |
| screenshot | اسکرین‌شات | |
| catalog | کاتالوگ | |
| checksum | checksum | |
| CrossOver bottle | bottle در CrossOver | |
| picker (file) | انتخابگر | |

## Map editor UI

| English | فارسی | Notes |
|---|---|---|
| pick / what's picked | انتخاب / انتخاب‌شده | «اول یک چیزی را انتخاب کن.» |
| frame (camera) | قاب گرفتن | «قاب گرفتن انتخاب» |
| pane / view | نما | Top / Front / Side = بالا / جلو / کنار |
| dock / float (panel) | چسباندن / شناور کردن | |
| Outline (panel) | ساختار | |
| Inspect / Inspector | بررسی / مشخصات | |
| Content browser / drawer | مرورگر محتوا / کشوی محتوا | Mine = مال من |
| Budget (panel) | بودجه | Precache kept |
| Checks (panel) | بررسی‌ها | Problem / Warning / Note = مشکل / هشدار / نکته |
| compile / Playtest / Publish | کامپایل / تست بازی / انتشار | |
| leak / pointfile | نشتی (leak) / pointfile | |
| cordon | محدوده (cordon) | |
| key / value (entity) | کلید / مقدار | |
| set off (trigger) | فعال کردن | Sets off / Set off by = فعال می‌کند / فعال‌شده با |
| world brush / point entity / brush entity | براش world / انتیتی نقطه‌ای / انتیتی براشی | |
| Transform (map editor tool) | تبدیل | Studio's Transform struct is «ترنسفورم» |
| texture lock / scale lock | قفل تکسچر / قفل مقیاس | |
| tool names | انتخاب، جابه‌جایی، چرخش، مقیاس، رأس، جعبه، برش (Clip)، انتیتی، تکسچر، اندازه‌گیری، راهنما | |
| shapes | استوانه، گوه، سیخ، کره، قوس، مخروط، حلقه | |
| group / ungroup / merge | گروه کردن / جدا کردن گروه / ادغام | |
| across / down (texture) | افقی / عمودی | shift = جابه‌جایی, fit = جا دادن, justify = تراز |
| orbit / pan / fly | چرخش مداری / جابه‌جایی / پرواز | scroll = اسکرول |
| render modes | با تکسچر، ساده، سیمی، برخورد | |

## Game Mode Studio and Tools

| English | فارسی | Notes |
|---|---|---|
| node / pin | نود / پین | نودها، پین‌ها |
| wire | سیم | "break the wire" = قطع سیم; link = اتصال |
| flow | جریان | flow pins = پین‌های جریان |
| event / Custom Event / Event Graph | رویداد / رویداد سفارشی / گراف رویداد | default name My Event = رویداد من |
| Function / Pure Function / Macro | تابع / تابع خالص (Pure) / ماکرو | |
| variable / local variable | متغیر / متغیر محلی | Promote to Variable = تبدیل به متغیر |
| struct, enum, array, map (collection) | Struct، Enum، آرایه، Map | Map (collection) stays «Map», never نقشه |
| snippet / reroute point / breakpoint | قطعه / نقطهٔ تغییر مسیر / بریک‌پوینت | |
| comment (box) / bookmark / minimap | توضیح / نشانک / مینی‌مپ | |
| canvas | بوم | |
| My mode (panel) / Your modes | حالت من / حالت‌های تو | Details = جزئیات |
| Make it mine | مال خودم کن | |
| Quick check / Full check | بررسی سریع / بررسی کامل | |
| Test run | اجرای آزمایشی | automatic run on a hidden server, not Playtest (تست بازی) |
| debugger / debugging | دیباگر / دیباگ | |
| Timeline / track / key / tangent | تایم‌لاین / ترک / کلید / مماس | keyframe = کی‌فریم |
| map marker / map advice | نشانگر نقشه / توصیهٔ نقشه | |
| Context Sensitive | وابسته به زمینه | |
| crosshair | کراس‌هیر | |
| recording (Replay) | ضبط | |
| History & restore / version | تاریخچه و بازیابی / نسخه | |
| focus mode | حالت تمرکز; button «تمرکز» | |
| frame (sprite) | فریم | |
| layers / heat map / cover / wallbang | لایه‌ها / نقشهٔ حرارتی / پوشش / والبنگ | |
| orbit / fly / top-down (camera) | مداری / پرواز / از بالا | |
| units (game) | واحد | |
| click (in key combos) | کلیک | «B + کلیک»، «Shift+کلیک» |

### Studio node titles (studio/nodes.json)

Node titles are translated, short; in running text a node, pin or choice is named in « » as
translated («سپس»، «هر بار»، «بله»).

- **Events**: short past-tense sentence: Round Started «راند شروع شد», Round Ended «راند تمام
  شد», Player Killed «بازیکن کشته شد», Player Spawned «بازیکن اسپاون شد», Player Joined / Left
  «بازیکن وارد شد / خارج شد», Player Hurt «بازیکن آسیب دید», Bomb Planted / Defused / Exploded
  «بمب کاشته شد / خنثی شد / منفجر شد», Point Captured «نقطه تصرف شد», Wave Started «موج شروع
  شد», Creature Killed «موجود کشته شد», Knocked Down «زمین‌گیر شد», Got Up «بلند شد», Bled Out
  «از خونریزی مرد», Chat Command «دستور چت», Map Started «نقشه شروع شد», New Round «راند جدید».
- **Actions**: verbal noun: Set X «تنظیم X» (تنظیم جان، تنظیم متغیر), Give X «دادن X» (دادن
  اسلحه، دادن پول), Spawn/Create/Make X «ساخت X» (ساخت موجود، ساخت رنگ), Remove X «حذف X»,
  Find X «پیدا کردن X», Strip Weapons «گرفتن اسلحه‌ها», Call Function «فراخوانی تابع», Teleport
  «تله‌پورت», Respawn «ریسپاون», Kill «کشتن», Freeze «فریز کردن», End Round «پایان راند»,
  Restart Round «شروع دوبارهٔ راند», Change Map «تغییر نقشه», Break X «جدا کردن X».
- **Getters**: noun phrase: Health Of «جان بازیکن», Team Of «تیم بازیکن», Name Of «نام بازیکن»,
  Money Of «پول بازیکن», Get Variable «گرفتن متغیر». World getters = the setting name (Gravity
  «جاذبه», Round Time «زمان راند», Friction «اصطکاک», Max Speed «حداکثر سرعت»).
- **Questions** end with «؟»: Is Alive «زنده است؟», Is Bot «بات است؟», Is Valid «معتبر است؟»,
  Has Perk «پرک دارد؟».
- **Blueprint nodes**: Branch «انشعاب», Compare «مقایسه», And / Or «و / یا», Not «نقیض (Not)»,
  Math «ریاضی», Random Number «عدد تصادفی», Delay «تأخیر», Repeat «تکرار», Countdown «شمارش
  معکوس», For Each Player «برای هر بازیکن», For Loop / While Loop «حلقهٔ For / حلقهٔ While»,
  Sequence «ترتیب», Do Once «فقط یک‌بار», Gate «دروازه» (Door is «در»), Menu «منو».
- **Pin types**: Flow جریان, Player بازیکن, Entity انتیتی, Team تیم, Number عدد, Yes/No
  بله/خیر, Text متن, Vector بردار, Timer تایمر, Enum, Struct, Anything هر چیزی, Model مدل,
  Sprite اسپرایت, Sound صدا, Decal دیکال, Color رنگ, NPC, Creature موجود, Projectile پرتابه,
  Trigger Volume ناحیهٔ تریگر, Objective Marker نشانگر هدف, Component کامپوننت, Sound Loop
  حلقهٔ صدا, Variable متغیر.
- **Pins**: Then «سپس» · True / False «بله» / «خیر» · Each «هر بار» · Break «خروج از حلقه» ·
  Index «اندیس» · Done «تمام» · Found «پیدا شد» · None «هیچ» · Result «نتیجه» · Value «مقدار» ·
  Condition «شرط» · Who «چه کسی» · Item (array) «عضو» (not «آیتم» of a game item) · Count
  «تعداد» · Kind / Type «نوع» · Attacker «مهاجم» · Victim «قربانی» · Killer «قاتل» · Owner
  «مالک» · Velocity «بردار سرعت» (Speed «سرعت») · Direction «جهت» · Scale «مقیاس» · Rotation
  «چرخش (pitch, yaw, roll)».
- **Word-sense traps**: Round (math) «گرد کردن» vs CS round «راند»; Volume (sound) «بلندی صدا»
  vs trigger volume «ناحیه»; Pitch (sound) «زیر و بمی» vs Pitch (angle) «pitch»; Dot «ضرب
  داخلی», Cross «ضرب خارجی»; Clear (weather) «صاف», Clear (empty) «پاک کردن»; Key (data
  table) «کلید»; Times (multiplier) «ضریب».
- **Stock help phrases**: "Runs this node." «این نود را اجرا می‌کند.» · "Goes on when it's
  done." «وقتی تمام شد ادامه می‌دهد.» · "Runs when the answer is yes/no." «وقتی جواب بله/خیر
  باشد اجرا می‌شود.» · "Leave it empty to use the setting." «خالی بگذار تا مقدار تنظیم استفاده
  شود.» · "A wire into the pin of the same name is used instead." «اگر سیمی به پین هم‌نام وصل
  باشد، مقدار آن استفاده می‌شود.» · "Needs a wire." «باید سیم وصل شود.» · "Optional."
  «اختیاری.» · "On or off." «روشن یا خاموش.» · "Pick one: a, b." «یکی را انتخاب کن: a، b.»
- **Mode words**: capture point «نقطهٔ تصرف» · safe / shrinking / damage zone «منطقهٔ امن /
  منطقهٔ کوچک‌شونده / منطقهٔ آسیب» · loot «لوت» · crate «جعبه» · supply drop «بستهٔ تدارکات» ·
  extraction «خروج (extraction)» · barricade «سنگر» · knocked down «زمین‌گیر» · revive «زنده
  کردن» · squad «اسکواد» · pickup «آیتم» · perk «پرک» · shop «فروشگاه» · turret «برجک» · wave
  «موج» · tier «سطح» · role «نقش» · mystery box «جعبهٔ شانسی».

## Community, creatures, spray, people

| English | فارسی | Notes |
|---|---|---|
| creation (Community) | ساخته / ساخته‌ها | |
| credits | سازندگان / اعتبار | |
| publish / unlist / list again | انتشار / حذف از فهرست / فهرست کردن دوباره | |
| package | بسته | |
| Try it / Get / Get everything | امتحان کن / دریافت / دریافت همه | |
| maker / by X | سازنده / «سازنده: X» | |
| ported | پورت‌شده | |
| type (creature) / template | نوع / قالب | |
| wave / weight / lineup | موج / وزن / ترکیب موج‌ها | |
| behaviors | شکار، نگهبانی، گشت‌زنی، پرسه، ثابت ماندن، دوری | |
| creature names | headcrab، garg، gonarch، vortigaunt kept Latin; templates زامبی، دونده، غول، تف‌کن، آدمکش، سرباز، برجک | |
| design / layer / sticker | طرح / لایه / برچسب | |
| kind of people / trait | تیپ آدم / ویژگی | |
| play styles | راشر، گشت‌زن، لورکر، محتاط، کمپر، چاقوکار، نینجا، نارنجک‌انداز، اهل هدف | |

## Feature names

Follows docs/i18n-glossary/feature-names.md, everywhere: sidebar, Tools, page titles,
sentences, Studio nodes, server.json and loner_fa.txt.

| English | فارسی |
|---|---|
| Game Mode Studio / Studio | استودیوی حالت بازی / استودیو |
| Creature Studio / Plugin Studio | استودیوی موجودات / استودیوی پلاگین |
| Game Mode Menu | منوی حالت‌ها |
| Tools | ابزارها |
| Map viewer / Radar maker / Spray maker / Nav fixer | نمایشگر نقشه / سازندهٔ رادار / سازندهٔ اسپری / اصلاح nav |
| Callouts | کال‌اوت‌ها |
| Crosshair & config | کراس‌هیر و کانفیگ |
| Replay | ریپلی |
| Demo / Demos | دمو / دموها |
| Timeline / Custom Event | تایم‌لاین / رویداد سفارشی |
| Community / Add-ons / Presets / Badges | کامیونیتی / افزونه‌ها / پیش‌تنظیم‌ها / نشان‌ها |
| Kit | کیت (کیت خنثی‌سازی، کیت حالت) |
| Beta | بتا |
| Effects, Rotation, Overview, Mods, Skins | افکت‌ها، چرخه، نمای کلی، مادها، اسکین‌ها |

Written in Persian letters as Iranian players say them (no Latin): کال‌اوت، کراس‌هیر،
کانفیگ، ریپلی، دمو، تایم‌لاین، کامیونیتی، بتا.

Mode names: kept Deathmatch, Gun Game, Zombie Plague, Zombie Escape, Surf, Warcraft 3,
Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero, Battle Royale,
Scoutz & Knivez. Translated: کلاسیک, همه علیه همه (Free for all), مسابقه (5v5), میدان چاقو
(Knife Arena), فقط کمری (Pistols Only), فقط دیگل, فقط AWP, جنگ نارنجک, سرگرمی (Fun), مسابقهٔ
سرعت (Racing), آخرین مقاومت (Last Stand), قایم‌باشک (Hide and Seek), دونفره (Duos), اسکوادها
(Squads), (تیمی) / (تکی) for (Teams) / (Solo).

## Settled while translating (2026-12-05)

| English | فارسی | Notes |
|---|---|---|
| aim (noun) | ایم | «ایم و رگبار انسانی», aimbot = ایم‌بات |
| tactical pause (Match) | وقفه (وقفهٔ تاکتیکی) | Pausing… = در حال اعلام وقفه… |
| Match mode | حالت مسابقه | |
| Peaceful bots | بات‌های بی‌آزار | |
| Welcome screen (setting) | صفحهٔ خوش‌آمد | |
| Bots answer you / your chat | بات‌ها جوابت را می‌دهند | GMS name and every mention |
| Same as the app (bot language) | مثل برنامه | |
| LAN party (bot style) | گیم‌نت | |
| Map doctor / Map simulator | عیب‌یاب نقشه / شبیه‌ساز نقشه | |
| Bot people | آدم‌های بات | |
| Add a shared server / Restore a backup (Servers) | افزودن سرور مشترک / بازیابی یک پشتیبان | |
| Backups & defaults (Settings) | پشتیبان‌ها و پیش‌فرض‌ها | |
| push to talk / always on | فشار برای صحبت / همیشه روشن | |
| voice chat | ویس‌چت | |
| net graph | نت‌گراف | |
| quick switch | کوئیک سوییچ | |
| sensitivity / zoomed sensitivity | حساسیت / حساسیت در زوم | |
| Couldn't reach X | X در دسترس نیست / به X دسترسی نداریم | |
| character (text limit) | نویسه / کاراکتر | |
| install record | سابقهٔ نصب | |
| start options | گزینه‌های شروع | |
| track (music) | آهنگ / قطعه | |
| thumbnail | تصویر بندانگشتی | |
| unban / unmute | برداشتن بن / برداشتن بی‌صدایی | |
| Handled (report) | رسیدگی‌شده | |
| badges | باید رفع شود، ارزش نگاه دارد، با بات‌ها کار می‌کند، بررسی‌شده با بات‌ها، ویژه | |
| people archetypes | پای ثابت، تیلتی، شاکی، خونسرد، نوب، ترای‌هارد، ادمین‌نما، مربی مفتی | |
| creatures | باس، سطح، خشمگین، جایگزین (stand-in)، پرخاشگری، موج‌ساز | |
| sticker / design / template | برچسب / طرح / قالب | spray maker |
| one color / full color | تک‌رنگ / تمام‌رنگ | |
| downed (revive wait) vs knocked down | افتاده vs زمین‌گیر | Studio |
| cooldown / ability | کول‌داون / توانایی | |
| Loop (label) / Volume (sound) / Pitch (sound) | تکرار / بلندی صدا / زیر و بمی | per-key overrides in nodes.json: a later `put` of the shared English must not undo them |
| array nodes | افزودن به آرایه، درج در آرایه، حذف عضو، طول آرایه، عضو تصادفی… | |
| Map (collection) nodes | افزودن به Map، پیدا کردن در Map، کلیدهای Map… | never «نقشه» |
| Get Row / Row (Studio) | گرفتن سطر / سطر | table UI rows elsewhere: ردیف |
| nav fixer | پرتگاه (drop)، یک‌طرفه / دوطرفه، بررسی دسترسی، جای قایم شدن | |
| editor seal / cordon / leak | بستن (با آسمان/سیاه) / محدوده / نشتی | |
| example modes | جایزهٔ رایفل، پادشاه تپه، یک گلوله، مأموریت‌دهنده | |

## Settled by the validation (2026-12-05)

| English | فارسی | Notes |
|---|---|---|
| crouch / duck / ducking | نشستن / نشسته | everywhere (nav fixer, hints, Studio, playercfg); «خم شدن» is bending over |
| cooldown / knockback | کول‌داون / ناک‌بک | |
| opacity | کدری | «شفافیت» is its opposite (transparency) |
| unlimited / infinite | نامحدود | one word; not «بی‌نهایت» |
| unban | برداشتن بن | never «آن‌بن» |
| Map doctor | عیب‌یاب نقشه | never «دکتر نقشه» |
| Peaceful bots | بات‌های بی‌آزار | never «صلح‌جو» |
| Rotation & extras (tab) | چرخه و امکانات بیشتر | always with «بیشتر» |
| Settings > Backup & restore | «تنظیمات > پشتیبان‌گیری و بازیابی» | Backups & defaults = پشتیبان‌ها و پیش‌فرض‌ها |
| Transform (Studio struct, Get/Set Transform) | ترنسفورم | گرفتن ترنسفورم، تنظیم ترنسفورم انتیتی |
| overview (the map's top-down picture) | رادار | the tool is «سازندهٔ رادار»; the in-game «حالت overview» and «کلید overview» keep the game's word |
| voice commands (bot speech-to-text) / voice chat | دستورهای صوتی / ویس‌چت | «صدا» is game sound only; Voice Rules = قوانین ویس‌چت |
| push to talk | فشار برای صحبت | never Latin |
| right-drag / pan / Look at (camera) | کشیدن با کلیک راست / جابه‌جا کردن نما / نگاه به، بردن دوربین روی | «راست‌کلیک» is fine for a click |
| Isolate / Keys cheat sheet | نمایش تکی / برگهٔ کلیدها | |
| listening (network port) | منتظر اتصال | not «گوش دادن» |
| flood (spam a server or mode) | با اجرای پشت‌سرهم سنگین کردن | not «غرق کردن» |
| baked (light) | ثبت‌شده در نقشه | not «پخته» |
| pass (checks) | گذراندن | «رد شدن» reads as rejected |
| anyway | با این حال | not «در هر حال» |
| see X (pointer to a page) | «X» را ببین | not «نگاه کن به» |
| N to start (a setting's default) | پیش‌فرض N | not «در شروع» |
| update waiting | به‌روزرسانی آماده | |
| Gun Game level / lives | لول / زندگی | «جان» is health |
| tint / idle / spread / friendly (creature) | ته‌رنگ / ساکن / پراکندگی / خودی | |
| Medkit / Planter / secondary fire | مدکیت / بمب‌گذار / شلیک ثانویه | |
| Bold / Italic | پررنگ / ایتالیک | |
| Made by X | ساختهٔ X | not «ساخته‌شده توسط»; avoid passive «توسط» calques |
| Not saved (status) | ذخیره‌نشده / هنوز ذخیره نشده | «ذخیره نشد» means saving failed |
| Latin plurals | فایل‌های WAD، انتیتی‌های func_wall، SteamID | Struct / Enum / Map / NPC headers in the singular; CTها and VIPها are fine |

Also settled:
- In-game text examples the game itself draws (sample chat adverts, the sample server name
  "Friday night frags", the supporter join message, the swear-filter example "fuck catches
  fucking") stay English: the client can't draw Persian. Welcome page HTML
  (shown in the game's browser) is translated.
- Bot command examples (botCommands.lines) and radio/announcer lines stay English.
- Never glue a Persian suffix to a Latin word or a quoted UI name (not «SteamID‌ات», not
  «مادها»ی): «SteamID خودت», «در زبانهٔ «مادها» در صفحهٔ سرور».
- External-link arrow ↗ stays as is; → in prose becomes ←.

## Settled in the 1.2 tools batch (2026-12-06)

| English | فارسی | Notes |
|---|---|---|
| unsaved changes / Don't save / Quit without saving | تغییرات ذخیره‌نشده / ذخیره نکن / خروج بدون ذخیره | quit dialog |
| recovery copy / draft / Recover / Discard | نسخهٔ بازیابی / پیش‌نویس / بازیابی / دور انداختن | |
| test run steps (progress lines) | «در حال …» without "…" | در حال کپی…, در حال بارگذاری حالت |
| run-time error | خطای زمان اجرا | |
| wired / wire in | وصل‌شده / وصل کن، سیم دارند | pins in « »; «پین «بازیکن»», never «بازیکن»ی |
| orphaned (pin) | یتیم | |
| deprecated / tag / declaration | منسوخ / تگ (tag) / اعلان | forward, native, include, case, switch, const stay Latin |
| comment (in code) | کامنت | Studio comment box stays «توضیح» |
| character (limit) | نویسه | |
