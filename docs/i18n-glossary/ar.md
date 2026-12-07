# Arabic (ar) glossary

AMX Mod X code: `ar`. Right to left. Readers: Arab CS 1.6 players across the Gulf, Levant,
Egypt and the Maghreb (internet-café generation, private-server hosts). One Arabic for all of
them: Modern Standard Arabic, kept simple. Started 2026-12-05 (batch 3 prep); full glossary
settled 2026-12-05 with the first translation (all namespaces).

## Notes for translators

- **Register: simple Modern Standard Arabic (فصحى مبسطة)**, friendly and short, as Arabic
  versions of games and apps write it. No dialect (عامية) in UI text; gamers' loanwords where
  players use them (بوت, هيدشوت, راش).
- **Gender without singling anyone out**: imperatives are gendered (اختر / اختاري). Prefer
  - verbal nouns for buttons, tabs and menu items: حفظ, إلغاء, حذف, إعادة التشغيل, انضمام;
  - "يمكنك …" for suggestions (the unvoweled ـك reads for anyone): "يمكنك اختيار خريطة";
  - passive or impersonal results: "تم الحفظ.", "تعذّر الاتصال باللعبة."
  Use the masculine imperative only where nothing else fits.
- Busy labels: جارٍ الحفظ…, جارٍ التحميل…
- **Digits: 0-9** (Western Arabic digits), like the rest of the app (counts, ports, addresses,
  formatted dates); don't type ٠١٢ in strings (the language check flags them).
- **Punctuation**: Arabic comma ، semicolon ؛ question mark ؟; quotes « » or ""; full stop ".".
  No tashkeel except where a word would be misread (جارٍ is fine).
- **Plurals**: six forms; write all of them, naturally: zero "لا توجد خرائط", one "خريطة واحدة",
  two "خريطتان", few (3-10) "{{count}} خرائط", many (11-99) "{{count}} خريطة", other (100, 101,
  102...) "{{count}} خريطة". In game the same: `_ZERO _ONE _TWO _FEW _MANY _OTHER`.
- **Right to left**: arrows in Arabic text point the other way (← for "next", "more"); keep
  `{{placeholders}}` where the sentence needs them; bidi keeps a Latin name or number inside
  Arabic text in order. An arrow or ▸ **between two Latin words** (`target → targetname`,
  `AMX Mod X ▸ Scripting Help`) or two numbers in a left-to-right Tools hint stays as in
  English: bidi lays that run out left to right, so a turned arrow points back. Player names
  are usually Latin, so "{{killer}} → {{victim}}" becomes words: "{{killer}}: قتل {{victim}}".
  English curly quotes “ ” show reversed: use « ». A sign before a Latin letter or number in an
  Arabic line ("(+Z)", "-90") lands on the wrong side: put one LRM (U+200E) right before the
  sign ("(‎+Z)", "‎-90"); otherwise no direction marks by hand.
- **In-game sample text** (sample server names like "Friday night frags", chat/join message
  examples, swear-filter examples) stays English: the game can't draw Arabic.
- Names stay in Latin: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver, AMX Mod
  X, ReGameDLL, GameBanana, Discord, map names, cvars, console commands, file names, CT/T, AWP.
- **In game**: the game draws Arabic backwards and unjoined (notes/I18N-SCRIPTS.md), so Arabic
  players get the game in English. `loner_ar.txt` holds only the keys the app reads (`GMS_*` and
  the mode/add-on/preset texts). No bot chat lines.

## CS gameplay

| English | العربية | Notes |
|---|---|---|
| round | جولة | |
| match | مباراة | |
| map | خريطة | players say ماب; the app writes خريطة |
| mode / game mode | وضع / وضع اللعب | |
| bot | بوت (بوتات) | |
| difficulty | الصعوبة | Easy سهل, Normal عادي, Hard صعب, Expert خبير |
| Terrorists / T | الإرهابيون / T | |
| Counter-Terrorists / CT | مكافحة الإرهاب / CT | |
| team / side | فريق / جهة | |
| bomb / C4 | القنبلة / C4 | |
| plant / defuse | زرع القنبلة / تفكيك القنبلة | |
| bomb site | موقع القنبلة / الموقع A | |
| hostage | رهينة | |
| kill / death | قتل (كيل) / موت | K/D kept |
| headshot | هيدشوت / طلقة في الرأس | |
| spawn / respawn | الظهور / الظهور مجددًا | spawn protection حماية الظهور |
| buy / buy menu | شراء / قائمة الشراء | |
| money | المال | |
| freeze time | وقت التجميد | |
| friendly fire | النيران الصديقة | |
| knife | سكين | knife round جولة السكاكين |
| AWP / Deagle | AWP / ديزرت إيغل (ديغل) | |
| HE / flashbang / smoke | قنبلة يدوية / فلاش / دخان | |
| Kevlar | درع | |
| bunnyhop / camp / rush | باني هوب / تخييم (كامب) / راش | |
| eco / clutch | إيكو / كلتش | |
| spray (logo) | رسم (سبراي) | |
| warmup / overtime | إحماء / وقت إضافي | |
| scoreboard | لوحة النتائج | |
| spectate | مشاهدة | |
| ping / AFK | البينغ / AFK | |
| cheater | غشاش / هاكر | |
| rock the vote | التصويت على الخريطة (rtv) | |
| demo | تسجيل (ديمو) | |

## The app

| English | العربية | Notes |
|---|---|---|
| Play | اللعب | |
| Settings | الإعدادات | |
| server / dedicated server | خادم / خادم مخصص | players also say سيرفر |
| host | استضافة | |
| setup | التثبيت والإعداد | Repair إصلاح |
| preset | إعداد مسبق | |
| add-on / plugin / mod | إضافة / بلجن / مود | add-on (our extras) إضافة (الإضافات); AMX Mod X plugin بلجن (بلجنات), what Arab AMXX hosts write; mod مود (مودات) |
| Tools / map editor | الأدوات / محرر الخرائط | |
| Game Mode Studio | استوديو أوضاع اللعب | |
| Community | المجتمع | |
| kick / ban / mute | طرد / حظر / كتم | |
| update / backup / restore | تحديث / نسخة احتياطية / استعادة | |
| AI Conversation | محادثة الذكاء الاصطناعي | feature name (feature-names.md) |

## Tone and typography (settled with the translation)

- **Buttons, tabs, menu items: verbal noun** (حفظ، إلغاء، إغلاق، رجوع، تثبيت، تشغيل،
  إيقاف، فتح، إضافة، حذف، نسخ). Sentences that tell the user what to do: "يمكنك …", or a
  short masculine imperative where a direct order is natural (اختر خريطة أولًا.): that's the
  default of Arabic gaming UIs and reads for anyone.
- **The user in past tense**: the unvoweled 2nd person (انضممتَ / انضممتِ both "انضممت") is
  neutral; use it. Avoid gendered adjectives about the user (متأكد، وحيد، مستعد): "هل تريد
  المتابعة؟" instead of "هل أنت متأكد؟", "منفردًا" (adverb) instead of "وحيد". Welcome =
  "أهلًا بك" (neutral unvoweled).
- **Busy labels** (spinner next to them): جارٍ + verbal noun + …: جارٍ الحفظ…، جارٍ التحميل…،
  جارٍ التثبيت…، جارٍ الاتصال…، جارٍ القراءة…، جارٍ الاستيراد…، جارٍ المعالجة… (Working…).
- **Done / OK**: Done. = "تم." ; OK (button) = "موافق"; Got it = "فهمت".
- **Errors**: "تعذّر + verbal noun": "تعذّر الاتصال باللعبة."، "تعذّر حفظ الملف ({{reason}})."
  The reason stays at the end in parentheses. "Something went wrong" = "حدث خطأ ما".
- **Lost track of X**: "فقدنا تتبّع X." (فقدنا تتبّع التنزيل.), never "تعذّر تتبّع".
- **Inserted names** ({{name}} {{map}} {{game}} {{mode}} {{player}}): never attach a prefix
  (بـ، لـ، الـ) or suffix to them and never make an adjective or verb agree with them. Put a
  noun in front: "الخريطة {{map}}"، "اللعبة {{game}}"، "الوضع {{mode}}"، "الخادم {{name}}"، or
  a colon form: "تمت الإزالة: {{name}}". Separate prepositions are fine ("في {{map}}"، "على
  {{map}}"); never "بـ{{map}}" or "لـ{{name}}" (use "باستخدام"، "مع"، "إلى"، "الخاص بـ" + noun).
- **UI names inside sentences**: in « » as translated: «حفظ»، «الإعدادات». Paths:
  «الإعدادات > التطبيق > اللغة» (written `&gt;` inside markup texts). `>` and `›` are mirrored
  by the bidi algorithm, so they're typed as in English and show pointing left; only arrows
  (→ ← ⇒) are turned by hand: → becomes ←.
- **Quotes**: « » for UI names and quoted words.
- **Numbers without a plural key**: colon or unit form, never a noun that needs number
  agreement: "الخرائط: {{count}}"، "{{n}} ث" (seconds), "{{n}} د" (minutes), "{{n}} س" (hours),
  "{{n}} ي" (days); MB/GB/KB/ms/FPS kept Latin. "{{n}}m ago" = "منذ {{n}} د".
- **Plural forms** (zero/one/two/few/many/other), the noun after the count:
  - zero: a negative without the number: "لا توجد خرائط"، "لا بوتات"، "لا شيء".
  - one: no number: "خريطة واحدة"، "بوت واحد"، "لاعب واحد".
  - two: dual, no number: "خريطتان"، "بوتان"، "لاعبان"؛ the -ين form after a preposition or as
    an object ("مع بوتين"، "منذ دقيقتين").
  - few (3-10): plural: "{{count}} خرائط"، "{{count}} بوتات"، "{{count}} لاعبين"، "{{count}} دقائق".
  - many (11-99): singular (accusative): "{{count}} خريطة"، "{{count}} بوتًا"، "{{count}} لاعبًا".
  - other (100+, fractions): singular: "{{count}} خريطة"، "{{count}} بوت"، "{{count}} لاعب".
  - `_zero`, `_one` and `_two` may drop {{count}} (the word says it). A label that is only a
    counter ("{{count}} selected") keeps the number in every form where it reads better:
    zero "لا شيء محدد", one "عنصر واحد محدد", two "عنصران محددان", few "{{count}} عناصر محددة"...
  - Ordinals: `_ordinal_other` only; no prefix glued to the number: "يقود موجة واحدة من كل {{count}} موجات" (every Nth), "المركز {{count}}" (not "كل موجة رقم {{count}}", which reads as wave N only)،
    "المركز {{count}}".
- **Separators**: listSep "، ", listLastSep " و", sentenceSep ". ".
- **Key names**: Arab keyboards print the English labels: Ctrl, Shift, Alt, Enter, Esc, Tab,
  Delete, Backspace, Page Up kept; Space = "مسافة"; mouse buttons = "زر الفأرة الأيسر / الأيمن
  / الأوسط", wheel = "عجلة الفأرة"; "Ctrl+click" = "Ctrl+نقر".
- **Brand, file, code names stay Latin** inside Arabic sentences; bidi keeps them whole.

## CS gameplay (more)

| English | العربية | Notes |
|---|---|---|
| frag / kills (stats) | قتلة / قتلات (players also say كيل / كيلات) | never فراغ (reads as "void, blank"); frag limit حد القتلات |
| kill feed | شريط القتلات | |
| defuse kit | عدة التفكيك | kit = عدة |
| bomb site A / B | الموقع A / الموقع B | |
| rescue (hostage) | إنقاذ | |
| buy zone / buy time | منطقة الشراء / وقت الشراء | |
| primary / secondary | السلاح الأساسي / المسدس (الثانوي) | |
| grenade / HE | قنبلة يدوية / HE | "القنبلة" alone is the C4 |
| bullet / ammo | رصاصة / ذخيرة | |
| crouch / jump / walk | انحناء / قفز / مشي | |
| wallbang | والبانغ (عبر الجدار) | |
| spray (shooting) | رش الرصاص | not the logo spray |
| lag / ping | لاغ / بينغ | |
| team kill (TK) | قتل زميل (TK) | |
| half-time / switch sides | نهاية الشوط / تبديل الجهات | |
| draw / captain | تعادل / قائد | |
| ready / not ready | جاهز / غير جاهز | `/ready` kept |
| scrim / mix / pub | سكريم / ميكس / خادم عام | |
| noclip / god mode | noclip / وضع الخلود | |
| wallhack / aimbot / spinbot | والهاك / إيمبوت / سبين بوت | |
| camp / camper | تخييم (كامب) / مخيّم (كامبر) | |
| clutch / eco / rush / bhop | كلتش / إيكو / راش / باني هوب (bhop) | |
| teabag / tilt | تي باغ / تيلت (توتر) | |
| radio commands | أوامر الراديو | the radio lines themselves stay English |
| nominate (map) | ترشيح | |
| next map / map restart | الخريطة التالية / إعادة تشغيل الخريطة | |
| personality / skill / aim / reaction time | الشخصية / المهارة / التصويب / سرعة رد الفعل | |
| crosshair | علامة التصويب | |
| regular (comes back) | زائر دائم | |

## Game modes

Names players know stay in Latin (feature-names.md): Deathmatch, Gun Game, Zombie Plague,
Zombie Escape, Surf, Warcraft 3, Paintball, Kreedz, Deathrun, Jailbreak, Base Builder,
SoccerJam, SuperHero, Battle Royale, Scoutz & Knivez. Descriptive names are translated:
Classic كلاسيكي، Free for all الكل ضد الكل، (Teams) (فرق)، (Solo) (فردي)، Match (5v5) مباراة
(5 ضد 5)، Knife Arena ساحة السكاكين، Pistols Only مسدسات فقط، Deagle Only ديغل فقط، AWP Only
AWP فقط، Grenade War حرب القنابل، Fun مرح، Racing سباق، Last Stand الصمود الأخير، Hide and
Seek الغميضة، Duos ثنائيات، Squads فرق رباعية، Infection العدوى.

## App terms (more)

| English | العربية | Notes |
|---|---|---|
| app / game / computer / phone | التطبيق / اللعبة / الكمبيوتر / الهاتف | phone panel = لوحة الهاتف |
| page / tab / panel / card | صفحة / تبويب / لوحة / بطاقة | card (UI) بطاقة, never خريطة |
| Get more | المزيد | sidebar page |
| install / reinstall / uninstall | تثبيت / إعادة التثبيت / إلغاء التثبيت | |
| download / upload | تنزيل / رفع | |
| update / check for updates | تحديث / البحث عن تحديثات | |
| Refresh / Reset / Restore defaults | تحديث العرض (short تحديث) / إعادة الضبط / استعادة الافتراضي | |
| Restart | إعادة التشغيل | |
| Revive / Respawn | إحياء / إعادة الظهور | Revive brings a downed player back |
| Remove / Delete / Rename | إزالة / حذف / إعادة التسمية | |
| Import / Export | استيراد / تصدير | |
| Undo / Redo | تراجع / إعادة | |
| Copy / Copied | نسخ / تم النسخ | |
| Search / Show / Hide / Open / Close | بحث / إظهار / إخفاء / فتح / إغلاق | |
| Start / Stop | تشغيل / إيقاف | a match or test: بدء |
| Join | انضمام | busy "جارٍ الانضمام…" |
| favorite / library / My library | المفضلة / المكتبة / مكتبتي | |
| log / console | السجل / الكونسول | |
| port / address / router / firewall | المنفذ / العنوان / الراوتر / جدار الحماية | |
| password / RCON | كلمة المرور / RCON | console password = كلمة مرور الكونسول |
| token / QR code | رمز (token) / رمز QR | |
| Rules (page) | القواعد | |
| Fun & effects | المرح والمؤثرات | sidebar "المرح" |
| Skins & models / player model | السكنات والموديلات / موديل اللاعب | |
| sound pack / pack | حزمة أصوات / حزمة | |
| Stats / Welcome page | الإحصائيات / صفحة الترحيب | |
| Play with friends | اللعب مع الأصدقاء | |
| Servers / Find servers | الخوادم / البحث عن خوادم | server browser = قائمة الخوادم |
| player slots | خانات اللاعبين | |
| map rotation | دورة الخرائط | |
| built in / defaults | مدمج / الافتراضي | |
| docs / version | الوثائق / الإصدار | |
| AI agent / AI & voice | وكيل الذكاء الاصطناعي / الذكاء الاصطناعي والصوت | |
| backup / History & restore | نسخة احتياطية / السجل والاستعادة | |
| screenshot / catalog | لقطة شاشة / الكتالوج | |
| CrossOver bottle | زجاجة CrossOver | |
| nav / waypoints | nav (ملف nav) / waypoints | |
| learn a map / re-learn | تعلّم الخريطة / إعادة التعلّم | |
| build / compile | تجميع | |
| bot brain / simulation / map knowledge | عقل البوتات / محاكاة / معرفة الخريطة | |
| hidden server | خادم مخفي | |

## Roles, servers, sharing, moderation

| English | العربية | Notes |
|---|---|---|
| owner / admin / moderator / helper / VIP | المالك / أدمن / مشرف / مساعد / VIP | admins = الأدمنية |
| invite | دعوة | |
| Shared control | التحكم المشترك | |
| Who can join | من يمكنه الانضمام | This network / Anyone with the address / Listed on Steam = هذه الشبكة / أي شخص لديه العنوان / مدرج في Steam |
| join password | كلمة مرور الدخول | |
| Overview / Health | نظرة عامة / الحالة | |
| Rotation & extras | الدورة والملحقات | الإضافات is the Add-ons section |
| Spectators & demos | المشاهدون والديمو | |
| Fast downloads / Daily restart | التنزيل السريع / إعادة تشغيل يومية | |
| machine / provider | جهاز / مزوّد | Linux server = خادم Linux |
| SSH key / private / public key | مفتاح SSH / مفتاح خاص / مفتاح عام | fingerprint البصمة |
| service / crash | خدمة / انهيار | |
| report (player) | بلاغ / الإبلاغ | `/report` kept |
| chat / chat log | الدردشة / سجل الدردشة | |
| kick / ban / mute / gag | طرد / حظر / كتم / gag | ban for good = حظر دائم |
| slay / slap | قتل فوري / صفع | |
| swear filter / star it out / don't send | فلتر الشتائم / إخفاء بالنجوم / عدم الإرسال | |
| vote kick / vote ban | طرد بالتصويت / حظر بالتصويت | |
| claim / official server | المطالبة / خادم رسمي | |
| supporter / donate | داعم / تبرّع | |
| spawn gear / reserved slot | عتاد الظهور / خانة محجوزة | |
| abilities | القدرات | double jump قفزة مزدوجة, grappling hook خطّاف |
| webhook / tunnel | webhook / نفق | |
| timed chat messages | رسائل دردشة دورية | |

## Bot styles and setting labels

Bot styles: Original أصلي، Noob lobby لوبي المبتدئين، Public server خادم عام، Mixed lobby
لوبي مختلط، LAN party سهرة LAN، Matchmaking ماتشميكنغ، Old-timers القدامى،
Veterans المخضرمون، Locked in تركيز تام، Gods الأساطير (never "الآلهة")، Hackers الهاكرز.

Off as a state ("is off", "{{name}} off") معطّل / معطّلة (with مفعّل), never متوقف / موقوف (those are Stopped). Setting choices: Off/On إيقاف/تشغيل، Fixed ثابت، Fill server ملء الخادم، Per human لكل لاعب
حقيقي، Minimal الحد الأدنى، Radio الراديو، None لا شيء، Players vote تصويت اللاعبين، Next on
the list التالي في القائمة، Random from the list عشوائي من القائمة، Toxic سامّ، Friendly ودود،
Plain (personality) محايدة، Always دائمًا، Mostly غالبًا.

## Map editor

| English | العربية | Notes |
|---|---|---|
| brush / entity / texture | برش / كيان / خامة | world brush برش العالم; point / brush entity كيان نقطي / كيان برش |
| face / vertex / edge | وجه / رأس / حافة | |
| classname / key / value | classname / مفتاح / قيمة | |
| prefab / visgroup / WAD | قالب جاهز / visgroup / WAD | |
| grid / snap | الشبكة / المحاذاة إلى الشبكة | |
| pick / selection | تحديد / المحدد | |
| frame (camera) | تأطير | |
| views Top / Front / Side | علوي / أمامي / جانبي | |
| dock / float | تثبيت / تعويم | |
| Outline / Inspector / Content browser | المخطط التفصيلي / الفاحص / متصفح المحتوى | |
| Budget / Checks | الميزانية / الفحوصات | Problem / Warning / Note = مشكلة / تحذير / ملاحظة |
| compile / Playtest / Publish | تجميع / تجربة اللعب / نشر | |
| leak / cordon | تسرّب / تطويق | pointfile kept |
| set off (trigger) | تفعيل | |
| Transform: move / rotate / scale | التحويل: نقل / تدوير / تحجيم | |
| texture lock | قفل الخامة | |
| hollow / carve / clip / merge | تجويف / حفر / قص / دمج | |
| group / ungroup | تجميع / فك التجميع | |
| shapes | أسطوانة، إسفين، شوكة، كرة، قوس، مخروط، حلقة | |
| render modes | بالخامات، مسطّح، إطار سلكي، التصادم | |
| orbit / pan / fly | دوران / تحريك / طيران | |
| component | مكوّن | |
| kit (mode map kit) | عدة الخريطة | |

## Game Mode Studio and Tools

| English | العربية | Notes |
|---|---|---|
| node / pin / wire | عقدة / منفذ / سلك | |
| flow / flow pins | التدفق / منافذ التدفق | |
| event / Custom Event / Event Graph | حدث / حدث مخصص / مخطط الأحداث | graph = مخطط |
| Function / Pure Function / Macro | دالة / دالة نقية / ماكرو | Collapse to Function = طي في دالة |
| variable / local variable | متغير / متغير محلي | Promote to Variable = تحويل إلى متغير |
| struct / enum / array / map (collection) | بنية / تعداد / مصفوفة / قاموس | "map" as a collection = قاموس, never خريطة |
| data table | جدول بيانات | |
| Timeline | الخط الزمني | track مسار، key (keyframe) مفتاح زمني، tangent مماس، ease تنعيم |
| snippet / reroute point / breakpoint | مقتطف / نقطة تحويل / نقطة توقف | |
| comment / bookmark / minimap / canvas | تعليق / إشارة مرجعية / خريطة مصغّرة / اللوحة | |
| Quick check / Full check | فحص سريع / فحص كامل | |
| Compile / Test run / Playtest / Install | تجميع / تشغيل تجريبي / تجربة اللعب / تثبيت | |
| debugger | مصحح الأخطاء | |
| map marker / map advice | علامة خريطة / نصيحة الخريطة | |
| game setting / mode setting | إعداد اللعبة / إعداد الوضع | |
| Make it mine | اجعله لي | |
| Your modes / My mode | أوضاعك / وضعي | |
| Context Sensitive | حسب السياق | |
| Starter library | مكتبة البداية | |
| types | عدد صحيح، عدد عشري، منطقي، نص، متجه، لاعب، كيان | |

Node titles are short. Events as a past-tense sentence: Round Started "بدأت الجولة", Round
Ended "انتهت الجولة", Player Killed "قُتل لاعب", Player Spawned "ظهر لاعب", Player Joined / Left
"انضم لاعب / غادر لاعب", Bomb Planted / Defused / Exploded "زُرعت القنبلة / فُكّكت القنبلة /
انفجرت القنبلة". Actions as verbal nouns: Set Health "تعيين الصحة", Give Weapon "إعطاء سلاح",
Spawn Creature "إنشاء مخلوق", Kill "قتل", Teleport "نقل فوري", Respawn "إعادة الظهور", Revive
"إحياء". Getters as noun phrases: Health Of "صحة اللاعب". Questions end in ؟: Is Alive "حي؟",
Is Bot "بوت؟". Branch "تفرّع", Sequence "تسلسل", Delay "تأخير", Gate "بوابة" (Door "باب"),
For Each Player "لكل لاعب". Short labels by their sense: Round (math) "تقريب" vs CS round
"جولة"; Volume (sound) "مستوى الصوت" vs a zone "حجم"; Pitch (rotation) "الميل" vs sound
"حدة الصوت"; Dot (product) "الضرب النقطي"; Item (array) "عنصر" vs game item "غرض"; Clear
"مسح"; Times "مرات"; Normal (vector) "المتجه العمودي" vs difficulty "عادي".

## Feature names (feature-names.md)

| English | العربية |
|---|---|
| Game Mode Studio / Studio | استوديو أوضاع اللعب / الاستوديو |
| Creature Studio / Plugin Studio | استوديو المخلوقات / استوديو البلجنات |
| Game Mode Menu (in game) | قائمة الأوضاع |
| Tools | الأدوات |
| Map viewer / Radar maker / Spray maker / Nav fixer | عارض الخرائط / صانع الرادار / صانع السبراي / مصلح nav |
| Callouts | أسماء المواقع |
| Crosshair & config | التصويب والكونفيغ |
| Replay (tool) | الإعادة |
| Demo / Demos | ديمو / الديمو |
| Timeline / Custom Event | الخط الزمني / حدث مخصص |
| Community (tool) | المجتمع |
| Add-ons / Presets / Kit | الإضافات / الإعدادات المسبقة / عدة |
| Badges / Beta | الشارات / بيتا |
| Map editor / Map doctor / Map simulator | محرر الخرائط / طبيب الخرائط / محاكي الخرائط |
| Bot people | شخصيات البوتات |
| Textures & models | الخامات والموديلات |
| Effects / Rotation / Overview / Mods / Skins | المؤثرات / الدورة / صورة الرادار (overview) / المودات / السكنات |

Nothing kept in Latin letters: Arab players write these words in Arabic letters (ديمو، بيتا،
كونفيغ); "Callouts" is described (أسماء المواقع) since there's no settled Arabic loanword.

## Community, creatures, spray, people

| English | العربية | Notes |
|---|---|---|
| creation | إبداع (إبداعات) | |
| credits | المساهمون | |
| publish / unlist | نشر / إلغاء الإدراج | |
| package | حزمة | |
| Try it / Get / Get everything | تجربة / تنزيل / تنزيل الكل | |
| maker / by X | الصانع / "· بواسطة X" | |
| cover card | بطاقة الغلاف | |
| creature / type / template | مخلوق / نوع / قالب | |
| wave / mix / weight | موجة / مزيج / وزن | |
| tier / enrage | مستوى / هياج | |
| boss | زعيم | |
| creature names | headcrab, garg, gonarch, vortigaunt, hound, snark kept; Zombie زومبي، Runner عدّاء، Brute عملاق، Spitter باصق، Assassin قاتل، Soldier جندي، Turret برج مدفعي | |
| spray (logo) | سبراي (سبرايات) | design تصميم، layer طبقة، sticker ملصق |
| one color / full color | لون واحد / ألوان كاملة | |
| kind of people / trait | نوع من الناس / سمة | |
| play styles | راشر، متجوّل، متسلّل، حذِر، مخيّم، صاحب السكين، نينجا، رامي القنابل، لاعب المهمة | |
| talk: quiet / chatty / spammer | هادئ / ثرثار / سبامر | |

## Map tools, config, plugins, demos

| English | العربية | Notes |
|---|---|---|
| hint (map hints) | تلميح | camp / sniper spot = موقع تخييم / موقع قنص |
| reach check | فحص الوصول | |
| link / unlink (nav) | ربط / فك الربط | both ways / one way = بالاتجاهين / باتجاه واحد |
| hiding spot | مكان اختباء | |
| place (callout) | مكان | place name = اسم المكان (أسماء الأماكن); منطقة stays the nav area |
| paint / erase / brush (Callouts) | رسم / مسح / فرشاة | |
| choke point | نقطة اختناق | |
| sensitivity | الحساسية | |
| include / native / forward / stock | include / native / forward / stock | |
| read only | للقراءة فقط | |
| Try it in my game | تجربة في لعبتي | |
| decal | ملصق (decal) | |
| Cut short (demo) | مقطوع | |
| heat map / layers | خريطة حرارية / طبقات | |
| fell / dropped height (replay) | ارتفاع السقوط | |

## Settled during the translation (2026-12-05)

| English | العربية | Notes |
|---|---|---|
| Plain (personality level) | محايدة | levels: محايدة / خفيفة / عادية / قوية / مبالغ فيها |
| LAN party (bot style) | سهرة LAN | Newbie lobby لوبي المبتدئين, Pub server خادم عام |
| Closet / Mixed / Rage (hackers) | متخفٍّ / مختلط / صريح | |
| Their own way / Mostly / Always | على طريقتهم / غالبًا / دائمًا | |
| Same as the app / Any (bot language) | مثل التطبيق / أي لغة | |
| remix | ريمكس | everywhere (maps, editor, creatures) |
| track (music) | مقطوعة | round-end music موسيقى نهاية الجولة |
| announcer | المذيع | Quake / radio lines stay English |
| warden / guards / prisoners | آمر السجن / الحراس / السجناء | freeday يوم حرية |
| killer → victim (kill feed) | {{killer}} ← {{victim}} | no verb agreeing with a name |
| Flow (pin type) / True / False | تدفق / صحيح / خطأ | |
| Then / Completed / Loop Body | ثم / اكتمل / جسم الحلقة | |
| Get X / Set X (nodes) | قراءة X / تعيين X | Make / Break Struct = صنع بنية / تفكيك بنية |
| Do Once / Do N | مرة واحدة / N مرات | quick-add and help texts use the same titles |
| For Loop / While Loop / Print String | حلقة For / حلقة While / طباعة نص | |
| handle (entity) | مرجع | |
| prop / interactable / trigger (map) | مجسّم / عنصر تفاعلي / مُفعِّل | Trigger Volume = حجم تفعيل |
| perk / ability / cooldown | قدرة / القدرة / فترة التهدئة | |
| knocked down / bleed out | مطروح أرضًا / الموت نزفًا | |
| loot / crate / supply drop | غنيمة / صندوق / شحنة إمدادات | |
| spawner / barricade / turret | مُظهِر / حاجز / برج | |
| tick / On Tick | نبضة / كل نبضة | |
| pitch / yaw / roll (rotation) | الميل / الانعراج / الالتفاف | editor inspector keeps Latin Pitch/Yaw/Roll |
| interpolation / ease in-out | استيفاء / تنعيم البداية والنهاية | |
| stand-in / home range / tier | البديل / مدى الموطن / المستوى | |
| extrude / shear / gap | بثق / إمالة / ثغرة | |
| Precache / Content drawer / Mine | التحميل المسبق / درج المحتوى / ملفاتي | |
| drop (nav one-way) | نزول | |
| arrows | → ← and ↗ ↖ are turned for RTL | `>` and `›` mirror by themselves |
| Example modes | العدوى، ملك التل، رصاصة في المخزن، الجبّار، صاحب المهمة، مكافأة البندقية | |

## Settled by the validation (2026-12-05)

| English | العربية | Notes |
|---|---|---|
| Kevlar | درع | also in game choices (درع + خوذة) |
| grenade (setting labels) | قنبلة يدوية | القنبلة alone is the C4 |
| machine guns vs SMGs | الرشاشات الثقيلة / الرشاشات الخفيفة | |
| map restart / map reload | إعادة تشغيل الخريطة / إعادة تحميل الخريطة | never تُعاد الخريطة |
| updates (server, by itself) | يُحدَّث | يتحدّث means "talks" |
| Needs a look / to look at | يحتاج إلى مراجعة / للمراجعة | "worth a look" يستحق نظرة is fine |
| Start value (Studio) | القيمة الأولية | never بدائية (primitive) |
| Number (type) | عدد | not رقم |
| downed / Make Downed | مطروح أرضًا / طرح اللاعب أرضًا | never ساقط |
| Mystery box | الصندوق الغامض | Roll = سحب |
| Scale (spawn pins) / Size | المقياس / الحجم | |
| Hue | درجة اللون | التدرّج is gradient |
| Holds (array type) | نوع العناصر | |
| action node titles | verbal nouns: إرسال البوت إلى، تمركز المخلوق | not "البوت يذهب إلى" |
| event node titles | verb first, past: وصل لاعب إلى نقطة تفتيش، أظهرت الموجة عدوًا | |
| instrumental (music) | بلا غناء | آلي is mechanical |
| Extreme (persona) | حتى النخاع | never متطرف |
| Yours (tab, tag) | أعمالك / من صنعك | not a bare لك or خاصتك |
| Stuck (heat map, sim) | مواضع الانحشار / الانحشار | |
| internet attack bots | برامج آلية | البوتات are the game bots |


## Settled in the 1.2 tools batch (2026-12-06)

| English | العربية | Notes |
|---|---|---|
| unsaved changes / Don't save / Quit without saving | تغييرات غير محفوظة / عدم الحفظ / الخروج دون حفظ | quit dialog |
| recovery copy / draft / Recover / Discard | نسخة استعادة / مسودة / استعادة / تجاهل | |
| compiler / run-time error | المجمّع / خطأ أثناء التشغيل | |
| wired / wire in | موصول / صِل | pins in « »: «المنفذ «اللاعب» غير موصول» |
| orphaned (pin) | يتيم | |
| deprecated / tag / declaration / parameter | مهمل (deprecated) / وسم (tag) / تصريح / معامل | forward, native, include, case, switch, const stay Latin |
| N characters (limit with a placeholder) | «{{max}} من الأحرف» | avoids number agreement; literal numbers agree normally (31 حرفًا) |
| {{node}} in checks | «العقدة {{node}}» + verb | never a verb agreeing with the bare title |
