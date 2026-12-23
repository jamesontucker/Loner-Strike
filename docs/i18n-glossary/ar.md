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
| Badges | الشارات |
| Map editor / Map doctor / Map simulator | محرر الخرائط / طبيب الخرائط / محاكي الخرائط |
| Bot people | شخصيات البوتات |
| Textures & models | الخامات والموديلات |
| Effects / Rotation / Overview / Mods / Skins | المؤثرات / الدورة / صورة الرادار (overview) / المودات / السكنات |

Nothing kept in Latin letters: Arab players write these words in Arabic letters (ديمو،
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

## 2.0 terms

Settled 2026-12-21 for the 2.0 pass (terms-2.0.md). Use these words everywhere: sidebar, tabs,
titles, sentences, server.json, nodes, the in-game dictionary.

- Career → **Career** (Latin, name). Treated as a masculine loanword: "Career جديد"، "Career الخاص بك"; helper noun where grammar needs one: "وضع Career". Never كارير / مسيرة.
- Careers (the list) → قائمة Career (title/menu); in sentences "ملفات Career" (your careers = ملفات Career لديك).
- New career → Career جديد.
- Home (career tab) → الرئيسية.
- The week / Week → الأسبوع.
- Locker room → غرفة الملابس (what Arab sports media call the team's room).
- Team → الفريق.
- League → الدوري.
- Web (in-app browser) → الويب.
- Career settings → إعدادات Career.
- Living world → العالم الحي; presets Focused / Lively / Full = مركّز / حيوي / كامل.
- Custom world → عالم مخصص.
- clan → كلان (كلانات): the word Arab CS players use; never نادي / نقابة.
- clan tag → تاغ الكلان (players say تاغ).
- clan fund → صندوق الكلان.
- night → ليلة (match night ليلة مباراة، scrim night ليلة سكريم، cup night ليلة كأس).
- rest night / free day → ليلة راحة / يوم راحة.
- scrim → سكريم (glossary).
- Play it / Watch / Let bots play → اللعب / المشاهدة / ترك اللعب للبوتات.
- hidden server → الخادم المخفي (glossary).
- Match simulation → محاكاة المباريات; Quick / Light / Balanced / Full = سريعة / خفيفة / متوازنة / كاملة.
- Tryouts → الاختبارات (page); a tryout = اختبار.
- Transfers → الانتقالات (football word).
- roster lock → إغلاق القائمة.
- ringer → لاعب مؤقت (one-night stand-in; البديل stays the bot stand-in).
- bench → الاحتياط; the bench player = لاعب احتياطي.
- Captain / Coach → قائد / مدرب.
- caller / In-game leader (IGL) → الموجّه / قائد داخل اللعبة (IGL).
- Entry, AWPer, Lurker, Support, Anchor → kept in Latin (what players say; like AWP).
- morale / form / nerve → المعنويات / المستوى / الثبات; on fire / steady / a bit cold = في أوج مستواه / ثابت / فاتر قليلًا.
- Played together (chemistry) → لعبا معًا (chemistry = الانسجام).
- Scrim reputation → سمعة السكريم.
- rival / Rival skill → منافس / مستوى المنافسين; Gentle / Normal / Steep = لطيف / عادي / صعب.
- Consequences → العواقب; Relaxed / Standard / Hardcore = متساهلة / عادية / قاسية.
- Pace → الإيقاع; Your own pace / Real time = على راحتك / الوقت الحقيقي.
- Open, Main, Premier, Invite → kept in Latin (division names; league names are built from them).
- playoffs / semifinal / final / table → الأدوار الإقصائية / نصف النهائي / النهائي / جدول الترتيب.
- Weekend cup / Regional cups → كأس نهاية الأسبوع / الكؤوس الإقليمية.
- World Cyber Gathering → kept (name), also every league, cup, clan, handle (career-names.md).
- Hall of Fame / Legacy / finale → قاعة المشاهير / الإرث / الفصل الأخير.
- Trophy cabinet / Scoreboards → خزانة الكؤوس / لوحات النتائج.
- Gear (era hardware) → المعدات (عتاد stays in-game spawn gear).
- Away → الغياب; a player away = غائب.
- Make a player → صنع لاعب.
- Co-op / officer → اللعب التعاوني / مشرف الكلان.
- Practice → التدريب.
- Drills → التمارين; Grenades / Prefire / Retakes / Aim & DM warmup / Executes = القنابل / Prefire / Retakes / إحماء التصويب وDM / تنفيذ الخطط.
- Dry run → بروفة (the five walk the plan; no shooting).
- Practice match / sparring clan → مباراة تدريبية / كلان التدريب.
- Lineup library / Jump throw key → مكتبة رميات القنابل / مفتاح الرمية مع القفز.
- Tactics → التكتيكات.
- plan / Playbook / Saved throws → خطة / كتاب الخطط / الرميات المحفوظة.
- Plan trail → أثر الخطة.
- Quick play → لعب سريع.
- Match reviews / the coach → مراجعات المباريات / المدرب.
- Quick bot test → اختبار سريع بالبوتات.
- test range → ميدان الرماية.
- Weapon Studio / Class Studio / Skin Studio → استوديو الأسلحة / استوديو الفئات / استوديو السكنات (pattern of استوديو المخلوقات).
- Weapons & items → الأسلحة والأغراض.
- base weapon → السلاح الأصلي (السلاح الأساسي is the primary slot).
- class → فئة (فئات).
- power / ability → قوة / قدرة (an ability fires up to 4 powers).
- sticker / recolor → ملصق / إعادة التلوين.
- Mode balance / Bot people / Bot chat → توازن الوضع / شخصيات البوتات / دردشة البوتات.
- AI Conversation → محادثة الذكاء الاصطناعي (fixed name, already shipped).
- Bot voices → أصوات البوتات.
- voice pack / pack lines / live lines → حزمة الأصوات / جمل الحزمة / جمل مباشرة.
- Talk vs type → الكلام أم الكتابة.
- Mic spammers → مزعجو المايك.
- Men and women → الرجال والنساء.
- Memory / Bots remember you → الذاكرة / البوتات تتذكرك.
- Bot friends → البوتات الصديقة.
- looks (Photo, Model, Voice) → المظهر (الصورة، الموديل، الصوت).
- AI & voice (server tab) → الذكاء الاصطناعي والصوت (glossary).
- Overlay / overlay key → الأوفرلاي / مفتاح الأوفرلاي (gamer loanword, like بوت).
- In-game menu → القائمة داخل اللعبة.
- Phone page / Use on your phone → صفحة الهاتف / الاستخدام على الهاتف.
- borderless window → نافذة بلا إطار.
- Share / share card → مشاركة / بطاقة مشاركة.
- Steam Deck controls → تحكم Steam Deck ("Steam Deck" kept).
- Get maps & more (sidebar) → خرائط والمزيد; Create (sidebar) → الإنشاء; Host › New server → الاستضافة › خادم جديد.
- Downloads & features → التنزيلات والميزات; Talk to the bots → التحدث إلى البوتات; CPU threads → مسارات معالجة.
- ready check / off-night → فحص الجاهزية / ليلة خارج المباريات.
- trade (avenging a teammate) → الثأر (trade); traded / not traded = تم الثأر له / لم يُثأر له.
- Bot chat: line / section / condition / flag / thread → جملة / قسم / شرط / علامة / محادثة.
- Career chat voice (guide, IRC lines) — LEAD RULING: casual pan-Arab chat every region reads: simple Arabic + shared gamer words (يلا، شباب، تمام، خلاص، والله، ههههه، gg، noob، نوب، لاغ), no final full stop. No region-marked words: not Gulf (الحين، حقي، أبغى، وش)، not Levantine (هلق، تبعي، بدي، منلعب)، not Egyptian (دلوقتي، عايز، بتاع)، not Maghrebi. Validators even out any file that leans to one dialect.
- derby / grudge → ديربي / ثأر; rivalry levels ودّي / منافسون / محتدم / دم فاسد.
- scouting / scouting report → الاستكشاف / تقرير استكشاف; Recruit → التجنيد; sign a player → التوقيع مع.
- forfeit / no-show → انسحاب / عدم حضور; wild card → بطاقة دعوة; map veto / strike → شطب الخرائط / شطب.
- shoutbox / soundboard → صندوق الدردشة / لوحة الأصوات; reputation (Shady / Unknown / Respected / Famous) = مشبوهة / مجهولة / محترمة / مشهورة.
- winning a cup by placeholder → «بلقب {{cup}}» / «لقب {{cup}} من نصيب {{clan}}» (never بـ{{cup}}).
- invalid solid / Triangulate (editor) → برش غير صالح / تثليث (Edit › تثليث البرشات غير الصالحة).
- Terrain tool: create / sculpt / paint; raise, lower, flatten, smooth, noise, walkable → التضاريس: إنشاء / نحت / تلوين؛ رفع، خفض، تسوية، تنعيم، تشويش، قابل للمشي; heightmap = خريطة ارتفاعات.
- Ramp tool / surf ramp → منحدر / منحدر Surf.
- sky box / texture lights / path corners → السماء (sky box) / أضواء الخامات / زوايا المسار.
- compile profile / switch (compiler option) → ملف التجميع / خيار.
- Quick bot test panel: Timings / hot spot / Weapon test → التوقيتات / نقطة ساخنة / اختبار سلاح.
- Library (sidebar, new name; was My library) → المكتبة.
- Locker room IRC client lines: "* التوبيك تغيّر: \"...\""، "* خروج: {{name}} (reason)"، "* {{name}} الاسم الجديد: {{name}}|tag"; chat voice as the Career line above.
- a career (one save, in sentences) → ملف Career (this career = ملف Career هذا); never الـCareer.
- division / tier (league ladder) → درجة (الدرجات); promotion = الصعود.
- caller's call / to call / overrule / suggest → توجيه / يوجّه / فرض الرأي / اقتراح.
- Graveyard / memorial / Hall of Fame entry → المقبرة / نصب تذكاري / مكان في قاعة المشاهير.
- poaching (transfers) / PUG → خطف اللاعبين / PUG (مباراة بيك أب).
- Starting position / ace → مركز البداية / إيس.
- Named bots / Hobbies (People) → البوتات المسمّاة (بوت مسمّى) / الهوايات.
- drill / lineup (grenade, Practice) → تمرين (تمارين) / رمية (رميات); era demos = ديموهات الحقبة; sparring side = فريق التدريب.
- Mic spam (one bot's setting, Looks/Named bots) → إزعاج المايك (Mic spammers stays مزعجو المايك).
- Get maps (link/button to Get maps & more) → تنزيل الخرائط.
- ammo pack (Zombie Plague currency) → حزمة ذخيرة (حزم الذخيرة).
- Death Race (mode) → Death Race (Latin, like Deathrun); death crates = صناديق الموت; Slipstream = السحب الهوائي (Slipstream); frost grenade = القنبلة الثلجية.
- In-game setting values: "(classic ZE)" = (ZE الكلاسيكي); "(the game's)" default = (قيمة اللعبة); walk through (semiclip) = المرور عبر …; boosting (HNS) = الصعود فوق اللاعبين; Sound spam (mic) = سبام الأصوات.
- Tactics: stop / spot / group → محطة / موقع / مجموعة; template plan names stay Latin (Rush, Execute, Split, Default, Fake, Contact, Pick, Eco rush, Anti-eco, Post plant, Push, Retake, Stack, Eco stack, Blank): players type them in game chat, which can't draw Arabic.
- Weapon Studio stats: power-up / projectile / split child / fuse → معزز / مقذوف / مقذوف متفرع / فتيل; recoil / spread / pellets / ricochet → الارتداد / التشتت / الشظايا / ارتداد عن سطح; fire modes Semi/Auto/Burst/Pump/Bolt → نصف آلي / آلي / دفعات / مضخّي / ترباسي.
- Skin Studio recolor modes Tint / Hue / Color → صبغة / درجة اللون / لون كامل; slots First person / In hands / On the ground → منظور الشخص الأول / في اليدين / على الأرض.
- Chat commands (server) / Export for any server / Color vision / Armory (Last Stand shop) → أوامر الدردشة / تصدير لأي خادم / رؤية الألوان / مستودع الأسلحة.
- transfer file (Hardcore career move) → ملف النقل; scrapbook card → بطاقة الألبوم.
- Ramp tool settings: bank / lip / end cap / clip layer / pieces per curve → الميل الجانبي / الحافة / الغطاء الطرفي / طبقة clip / عدد القطع لكل منحنى.
- Mode list groups: Weapon only / Zombies / Survival / Movement / Party → سلاح واحد / زومبي / البقاء / الحركة / حفلة (Classic كلاسيكي، Deathmatch and RPG kept).
- fence (gamelimits sandbox on a Linux machine) → سياج اللعبة; Play voice → الصوت أثناء اللعب; model sequence → sequence (kept, like hitbox).
- Class Studio powers (nodes, = weapons/classes app): Slow / Poison / Mark (red glow) / Knockback / Heal / Shield / Damage boost / Invisible / Double jump / Wall climb / Jetpack = إبطاء / تسميم / تعليم (توهج أحمر) / دفع للخلف / علاج / درع واقٍ / معزز الضرر / اختفاء / قفزة مزدوجة / تسلّق الجدران / حقيبة نفاثة; Apply Power / Clear Powers = تطبيق قوة / مسح القوى.
- Custom weapon nodes: alt fire = الإطلاق البديل; reload = إعادة التعبئة; muzzle = فوهة السلاح; pocket (carried items) = الجيب; class (player, Class Studio) = الفئة, never الصنف (entity class).
- Hint spot (Studio nodes) = موقع تلميح; Jailbreak: kill on sight (KOS) = مباح القتل (KOS); Freekill kept Latin; Simon Says = سايمون يقول; Hide and seek = الغميضة; ZE first zombie = الزومبي الأول.
- Locker room `mem.*` (what a bot remembers of your answer): written from the bot's side, "you … me": "دعمتني في موضوع باغ الفلاش"، "جعلتني أترك عرسًا من أجل مباراة" (no full stop, like English) (unvoweled ـتَ/ـتِ and ـني show nobody's gender); `otherN` the same way.
- Locker room IRC actions with no gendered verb: away = "* غياب: {{name}} (reason)"; topic set by someone = "* توبيك جديد من {{name}}: \"...\""; /me actions = "* {{name}}: <verbal noun phrase>" ("* {{name}}: طرق على المكتب 3 مرات"); left and rejoined = "* خروج: {{name}} (#clan)... ثم دخول من جديد"; netsplit kept Latin.
- frag movie (chat) → مونتاج (what Arab players call it); smurf → سمرف (سمرفات); force buy → فورس باي; pub (chat) → pub / سيرفر عام; Vent, TeamSpeak, HLTV, mIRC, Xfire, MySpace kept Latin.
- 2.0 node titles (Studio; quote them as written): Bot Say = جعل البوت يكتب; weapon events On Weapon Fire / On Alt Fire / On Weapon Hit / On Projectile Land / Touch / Bounce / On Weapon Reload / Equip / Kill / On Item Used / On Custom Weapon Bought = عند إطلاق السلاح / عند الإطلاق البديل / عند إصابة السلاح / عند هبوط المقذوف / عند لمس المقذوف / عند ارتداد المقذوف / عند إعادة تعبئة السلاح / عند تجهيز السلاح / عند القتل بالسلاح / عند استخدام غرض / عند شراء سلاح مخصص ("On X" events = «عند …», like عند حدث مخصص).
- 2.0 node titles (weapons/classes): Get Held Custom Weapon = قراءة السلاح المخصص في اليد; Is Holding Custom Weapon = يحمل سلاحًا مخصصًا؟; Has Custom Weapon = لديه سلاح مخصص؟; Take Custom Weapon = نزع سلاح مخصص; Open Weapons Menu = فتح قائمة الأسلحة; On Class Chosen = عند اختيار الفئة; On Ability Used = عند استخدام قدرة; Set Class / Get Class / Class Is = تعيين الفئة / قراءة الفئة / الفئة هي؟; Use Ability = استخدام قدرة; Reset Ability Cooldown = إعادة ضبط فترة تهدئة القدرة; Open Class Menu = فتح قائمة الفئات; Has Power = لديه قوة؟; power choices Freeze / Burn / Speed / Gravity = تجميد / حرق / سرعة / جاذبية.
- 2.0 node titles (hints, Jailbreak, race, ZE): Nearest / Random / All Hint Spot(s) = أقرب موقع تلميح / موقع تلميح عشوائي / كل مواقع التلميح; On Became Warden = عند تعيين آمر السجن; On Order Given = عند إصدار أمر; On Rebel = عند التمرّد; On Freekill = عند Freekill; On Last Request Start / End = عند بدء / انتهاء الطلب الأخير; On Cells Open = عند فتح الزنازين; Get Warden = قراءة آمر السجن; Is Rebel = متمرّد؟; Give Order = إعطاء أمر (orders: فتح الزنازين، يوم حرية، البقاء في المكان، اتباع آمر السجن، الذهاب إلى، سباق، ملاكمة، سايمون يقول، ضوء أحمر، ضوء أخضر، آخر من يتفاعل، الغميضة، إلغاء الأمر); On Race Start / On Checkpoint Passed / On Lap Done / On Race Finish / On Race Over = عند بدء السباق / عند عبور نقطة تفتيش / عند إكمال لفّة / عند الوصول إلى خط النهاية / عند انتهاء السباق; Get Race Place = قراءة المركز في السباق; On First Zombie / On Infected / On Human Pressed Button / On Escape Opened / On Escaped / On Escape Round Over = عند اختيار الزومبي الأول / عند الإصابة بالعدوى / عند ضغط إنسان على زر / عند فتح طريق الهروب / عند الهروب / عند انتهاء جولة الهروب; Is Zombie = زومبي؟.
- 2.0 mode settings (GMS_, also the Rules page): Men and women الرجال والنساء (رجال فقط|أغلبهم رجال|بعض النساء|مناصفة|نساء فقط); Bots remember you البوتات تتذكرك; Plan trail أثر الخطة; Talk vs type الكلام أم الكتابة (كتابة دائمًا|كتابة غالبًا|بعض الكلام|مثل خادم عام|كلام غالبًا|كلام دائمًا); Mic spammers مزعجو المايك (How many bots عدد البوتات المزعجة، How often they play تكرار التشغيل، Music on the mic موسيقى على المايك، Sound spam سبام الأصوات); Show what voice heard إظهار ما سمعته البوتات; Bots use tactics البوتات تستخدم التكتيكات; Practice (mode) التدريب; Death Race kept.
- 2.0 mode settings (more): supply drops شحنات الإمدادات; setup / prep time وقت التحضير; bots-only stands / games صمود / مباريات البوتات وحدها (انتظار لاعب حقيقي|البوتات تلعب على أي حال); Bleed-out time وقت الموت نزفًا; Squad lobby لوبي الفرق; seekers' slash ضربة سكين الباحثين; Dead can watch مشاهدة الموتى; All talk التحدث مع الجميع (All talk); Win limit حد الانتصارات; Hostage AI ذكاء الرهائن; Catch-up XP XP اللحاق بالركب; "(the game's)" = (قيمة اللعبة); "(classic ZE)" = (ZE الكلاسيكي); "+N" options get an LRM before the sign.
- Career levels inside sentences (server.json): "ملف Career بعواقب «قاسية» / «متساهلة»"، "ملف Career بإيقاع «الوقت الحقيقي»"; Rest (button) = راحة; cheating claim = اتهام بالغش (also in server.json); crest = الشعار; Graveyard = «المقبرة».
- Weapon/Class Studio checks: weapon logic = منطق السلاح; stock weapon = سلاح من أسلحة اللعبة الأصلية; trigger = مُفعِّل (passive trigger = مُفعِّل تلقائي); behavior = سلوك; effect = مؤثر; Studio mode category = تصنيف الوضع (فئة stays class).
- Creature Studio fields: Moves = «الحركة»; Movement = «نوع الحركة» (Fly = «طيران»).
- Editor (server.json): hole (terrain) = فجوة, Fill holes = «ملء الفجوات», Make it all walkable = «جعل الكل قابلًا للمشي», Walkable (brush) = «قابل للمشي»; Add next corner = «إضافة الزاوية التالية»; menus Edit / View = تحرير / عرض, View › Background pictures = «عرض › صور الخلفية»; portal file (.prt) = ملف البوابات; budget rows = البرشات، الأوجه، المستويات (planes)، Clipnodes (التصادم)، Leaves (الرؤية)، Marksurfaces; info_compile_parameters fields (Map (BSP), Brushes (CSG), Normal) quoted in English.
- Co-op: Reach (section) = «كيف يصل إليك الأصدقاء»; the host (friend hosting) = المضيف; "the host's Loner-Strike" = Loner-Strike لدى المضيف.
- Outside UI labels: Steam's Verify integrity of game files = «التحقق من سلامة ملفات اللعبة»; Windows "Run this program as an administrator" = «تشغيل هذا البرنامج كمسؤول», firewall Allow = «السماح بالوصول»; Linux home folder = مجلد المنزل.
- Weapon Studio form (app weapons.*): clip / spare ammo = المخزن / الذخيرة الاحتياطية; kinds Pistol / SMG / Shotgun / Rifle / Sniper / Machine gun = مسدس / رشاش خفيف / شوتغن / بندقية / قناصة / رشاش ثقيل; spread kinds Laser / Cone / Pattern = ليزر / مخروط / نمط ثابت; tracer = خط مضيء; logic graph = مخطط المنطق; Part only = جزء فقط; Works like (base) = يعمل مثل; Duplicate (button) = تكرار; sprite = سبرايت; power names as the Class Studio line above (+ Lifesteal سرقة الحياة، Homing تتبّع الهدف، Grapple خطّاف، Dash اندفاع، Aura هالة، Scream صرخة; Telefrag kept Latin).
- Tools page groups: Studios / Test & fix / Map extras / Watch / Customize = الاستوديوهات / الاختبار والإصلاح / ملحقات الخرائط / المشاهدة / التخصيص; Bot chat (tool) = دردشة البوتات.
- Tactics (app): roles AWPer, Entry, Support, Lurker, Anchor, Rotator kept Latin; Bomb carrier = حامل القنبلة; Caller = الموجّه; template plan names all Latin (incl. Blank, Pick, Post plant, Push, Retake); group Mid = ميد; Buy anyway = فورس باي; Save (buy) = توفير; Playbook slots: Pistol round = جولة المسدسات, Gun rounds = جولات الأسلحة.
- Settings: Jump to (search) = «الانتقال إلى»; overlay Back to game = «العودة إلى اللعبة»; What it looks like = «كيف يبدو»; Quiet hours = ساعات الهدوء; tray / menu bar = شريط النظام / شريط القوائم; Color vision choices Usual colors = الألوان المعتادة. Note: shipped settings:phone.title is «الاستخدام على الهاتف» (glossary line above says من الهاتف): app-06 quotes the shipped label.
- Skin Studio: recolor parts use the usual Arabic gun words (السبطانة، المنزلق، الترباس، الأخمص، المخزن، واقي اليد، قواعد المنظار); grenade Top and pin / Spoon = الرأس ومسمار الأمان / ذراع الأمان; First person / In hands / On the ground as above.
- Career tables / co-op: W / L / D = ف / خ / ت; P (played) = ل; My player = لاعبي; Lineup = التشكيلة; Get ready (step) = الاستعداد; Scout them = استكشاف الخصم; plan Knows it = الإتقان.
- Bot chat facts: "a person" (human, not a bot) = لاعب حقيقي; "it" (the bot) = البوت, "them" (other side) = الطرف الآخر; kill lines without gender: "قتل {{of}} على يد {{by}}"; Arabic chat examples stay Arabizi in Latin (the game can't draw Arabic): "nice {other} 3ash".
- Weapon classes in creature/class lists: Pistols / SMGs / Shotguns / Rifles / Sniper rifles / Machine guns = المسدسات / الرشاشات الخفيفة / الشوتغن / البنادق / القناصات / الرشاشات الثقيلة; Creature Studio flying: roost = التعلّق بالسقف, flock = السرب, volley = الدفعة, projectile = مقذوف, cruise height = ارتفاع التحليق, hover range = مدى الحوم.
- Map readiness (doctor): Ready for bots = جاهزة للبوتات; map knowledge = معرفة الخريطة ("worked out" = محسوبة); Place names = أسماء الأماكن; Callouts = أسماء المواقع; Map simulator = محاكي الخرائط; Radar maker = صانع الرادار.
- Downloads & features: speech model / order model / live lines voice model = نموذج الكلام / نموذج الأوامر / نموذج صوت الجمل المباشرة; Bot voice pack = حزمة أصوات البوتات; Light / Full / Base / Small / Big = خفيف / كامل / أساسي / صغير / كبير; graphics card = كرت شاشة; phrase matcher = مطابق العبارات.
- Community tab Installed = «المثبّتة»; Remixed = تم الريمكس.
- Career roster → قائمة اللاعبين (site nav Roster = اللاعبون; .lsroster = ملف قائمة اللاعبين); Tonight's five = تشكيلة الليلة; Clan tab = الكلان; Crest & tag = الشعار والتاغ; spray pool = مجموعة السبرايات; boss (chat) = البوس; rematch = ريماتش.
- Career player stats: Aim / Reflexes / Teamwork / Utility / Aggression = التصويب / ردود الفعل / العمل الجماعي / القنابل / العدوانية; form Hot / Steady / Cold = في القمة / ثابت / بارد; buys full buy / save / force = شراء كامل / توفير / فورس باي.
- Career world: regions أمريكا الشمالية، أمريكا الجنوبية، أوروبا الغربية، أوروبا الشرقية، آسيا، أفريقيا والشرق الأوسط، أوقيانوسيا; seasons الربيع / الصيف / الخريف / الشتاء; rivalry scale Friendly / Rivals / Heated / Bad blood = ودّي / منافسون / محتدم / دم فاسد; claim verdicts Cleared / Not proven / Guilty = بريء / غير مثبت / مذنب.
- Career events: Weekend cups = كؤوس نهاية الأسبوع (entry = الاشتراك, runner-up = الوصيف); worn out / tired / fresh = إنهاك / تعب خفيف / نشاط كامل ("worn out" lists written "إنهاك: {{names}}"); map veto / strike = شطب الخرائط / شطب {{map}}; Clan fund chip in = يساهم.
- Editor detail brushes: func_detail / Make detail → detail (تفصيلي للمجمّع) / «جعلها detail»; Background pictures (extras) = «صور الخلفية»; portals = البوابات.
- Quick bot test (health): Test plans / How the plans did = اختبار الخطط / أداء الخطط; Time to kill = زمن القتل; Win share = نسبة الفوز; zero plural forms keep every non-count placeholder ("الفوز: {{won}} من 0 جولة").
- Get maps & more: One class only (player models) = «شخصية واحدة فقط»; slot counts in colon form ("الخانات: {{n}}").
- Locker room: fx.someone = عضو الكلان; mode change = "* تغيير الوضع من {{name}}: ‎+m"; league bot lines keep the "[{{league}}]" prefix; foreign visitors (abroadScrim, Ivan) speak plain, slightly stiff Arabic.
- Career (app-02): timeout = وقت مستقطع; World seed = بذرة العالم; Hardcore badge lost = "سابقًا: {{badge}}"; Practice partner (sparring clan) = شريك التدريب; Gear chips: CRT / headset / speakers / optical / ball mouse = CRT 19 إنش / سماعة رأس / سماعات خارجية / ماوس ضوئي / ماوس بكرة; spare parts box = صندوق قطع احتياطية; jersey patch = رقعة القميص; engraved gun = سلاح محفور; clutch decal = ملصق كلتش; MVP gold trim = حواف MVP الذهبية; Earned (looks) = مكتسب; Game feel = أجواء اللعبة; Highlights = اللقطات المميزة; milestone toasts = إشعارات الإنجازات; Salty bot lines = عبارات البوتات المقهورة; League editor tier = درجة, Strength = القوة; trait Talk / Humor / Warmth / Ego = الكلام / الفكاهة / الود / الغرور.
- Career overlay2.menuLines.* (preview of the in-game AMXX menu) and in-game chat samples stay English: Arabic players see the game in English.
- Battle royale zone → المنطقة (shrink = تقلص, drop in = الهبوط); Duos / Squads in settings notes = الثنائيات / الفرق الرباعية; ultimate (WC3) = القدرة القصوى; trap terrorist (Deathrun) = إرهابي الفخاخ; runner = عدّاء; hider / seeker (HNS) = مختبئ / باحث.
- Named bots import (People): kind (person type) = نوع الشخصية; "from the name" = مستخرج من الاسم; BotProfile.db fields Skill / ReactionTime / Aggression / Teamwork quoted in Latin; level Newbie / Average / Good / Pro = مبتدئ / متوسط / جيد / محترف. Test range layers: Damage numbers / Health bars / Hit marks / Spread circle / Close-up = أرقام الضرر / أشرطة الصحة / علامات الإصابة / دائرة التشتت / لقطة مقرّبة; stock player = اللاعب العادي.
- (top-up app-01/rust-01) Add existing servers: Add one you already run = «إضافة خادم تشغّله بالفعل» (shipped button, nav uses it too); Remove from this computer only = «إزالة من هذا الكمبيوتر فقط»; Look for servers / Look again = البحث عن الخوادم / البحث مجددًا; the Linux machine = الجهاز.
- (career forum) Forum everyday threads: posts in the Career chat voice (pan-Arab casual, no region words, no final full stop), admin posts in MSA with full stops. LF clan = أبحث عن كلان; forum ringer (a player not on the roster) = لاعب مستعار (the Career one-night stand-in stays لاعب مؤقت); forfeit = انسحاب, forfeit win = الفوز بالانسحاب; no-show = عدم حضور; reschedule = تأجيل; map pool = المابول (UI: قائمة الخرائط); playoffs = البلاي أوف; promotion = الصعود; trash talk = كلام استفزازي; the regulars = القدامى; sponsor = راعي
