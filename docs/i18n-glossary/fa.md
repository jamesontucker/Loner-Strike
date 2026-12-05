# Persian (fa) glossary

AMX Mod X code: `fa`. Right to left. Readers: Iranian (and Afghan, Tajik-reading) CS 1.6
players; Iran's CS 1.6 scene is large (گیم‌نت generation, many private servers). Started
2026-12-05 (batch 3 prep); the first translator settles open terms.

## Notes for translators

- **Register: standard written Persian, friendly.** Not colloquial spelling (می‌شه, نمی‌دونم)
  and not bureaucratic Arabic-heavy Persian (مذکور, فوق‌الذکر). Persian words where they're the
  everyday ones (ذخیره, حذف, تنظیمات), the gamers' loanwords where players use them (بات, راند,
  هدشات).
- **Address**: the informal singular imperative, the teammate voice used for every language
  (انتخاب کن, دوباره امتحان کن). Buttons are nouns or short infinitive-like forms as Persian
  software writes them: ذخیره, لغو, حذف, راه‌اندازی دوباره, پیوستن. Busy labels: در حال ذخیره…,
  در حال بارگذاری… (A reviewer may prefer the polite plural کنید everywhere; if so, change it in
  one pass and note it here.)
- **Letters**: Persian ی and ک (U+06CC, U+06A9), never Arabic ي ك (the language check flags them);
  ه / ة: Persian uses ه. Hamza forms as standard (ئ, أ only in Arabic loans that keep them).
- **نیم‌فاصله (ZWNJ, U+200C)** where Persian needs it: می‌شود, نمی‌توان, بات‌ها, هم‌تیمی,
  به‌روزرسانی (not needed after a letter that doesn't join forward: سرورها). Use the real
  character, not a space and not nothing.
- **Punctuation**: Persian comma ، and question mark ؟, semicolon ؛, quotes « ». Full stop ".".
- **Digits: 0-9**, like the rest of the app: counts, ports, addresses and the formatted dates
  use Latin digits (`_meta.json` `intl: fa-u-nu-latn`, which keeps the Solar Hijri calendar).
  Don't type ۱۲۳ in strings. (If the reviewers want Persian digits, the switch is the `intl`
  line plus converting digits in the files; decide once.)
- **Right to left**: arrows in text point the other way (← for "next", "more"); keep
  `{{placeholders}}` where the sentence needs them; bidi keeps a Latin name or number inside
  Persian text in order. Don't insert direction marks (RLM/LRM) by hand.
- **Plurals**: one/other (0 and 1 take "one"); Persian uses the singular after numbers ("5 بات"),
  so both forms often match: write both.
- Names stay in Latin: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver, AMX Mod
  X, ReGameDLL, GameBanana, Discord, map names, cvars, console commands, file names, CT/T, AWP.
- **In game**: the game draws Persian backwards and unjoined (notes/I18N-SCRIPTS.md), so Persian
  players get the game in English. `loner_fa.txt` holds only the keys the app reads (`GMS_*` and
  the mode/add-on/preset texts). No bot chat lines.

## CS gameplay

| English | فارسی | Notes |
|---|---|---|
| round | راند | |
| match | مسابقه / مچ | |
| map | نقشه | players say مپ; the app writes نقشه |
| mode / game mode | مود / حالت بازی | settle one with the first namespace |
| bot | بات | ربات in explanations is fine |
| difficulty | سختی | Easy آسان, Normal معمولی, Hard سخت, Expert حرفه‌ای |
| Terrorists / T | تروریست‌ها / T | |
| Counter-Terrorists / CT | ضدتروریست‌ها / CT | players also say پلیس |
| team / side | تیم / سمت | |
| bomb / C4 | بمب / C4 | |
| plant / defuse | کاشتن بمب / خنثی کردن | |
| bomb site | سایت بمب / سایت A | |
| hostage | گروگان | |
| kill / death | کیل / مرگ | K/D kept |
| headshot | هدشات | |
| spawn / respawn | اسپاون / زنده شدن دوباره | |
| buy / buy menu | خرید / منوی خرید | |
| money | پول | |
| freeze time | زمان فریز | |
| friendly fire | شلیک به هم‌تیمی | |
| knife | چاقو | knife round راند چاقو |
| AWP / Deagle | AWP / دیگل | |
| HE / flashbang / smoke | نارنجک / فلش / اسموک | |
| Kevlar | جلیقه ضدگلوله | |
| bunnyhop / camp / rush | بانی‌هاپ / کمپ کردن / راش | |
| eco / clutch | اکو / کلاچ | |
| spray (logo) | اسپری | |
| warmup / overtime | گرم کردن / وقت اضافه | |
| scoreboard | جدول امتیازات | |
| spectate | تماشا | |
| ping / AFK | پینگ / AFK | |
| cheater | چیتر / هکر | |
| rock the vote | رأی‌گیری نقشه (rtv) | |
| demo | دمو | |

## The app

| English | فارسی | Notes |
|---|---|---|
| Play | بازی | |
| Settings | تنظیمات | |
| server / dedicated server | سرور / سرور اختصاصی | |
| host | میزبانی | |
| setup | نصب و راه‌اندازی | Repair تعمیر |
| preset | پیش‌تنظیم | |
| add-on / plugin / mod | افزونه / پلاگین / ماد | |
| Tools / map editor | ابزارها / ویرایشگر نقشه | |
| Game Mode Studio | استودیوی حالت بازی | |
| Community | انجمن / کامیونیتی | |
| kick / ban / mute | کیک / بن / بی‌صدا | |
| update / backup / restore | به‌روزرسانی / پشتیبان / بازیابی | |
| AI Conversation | گفت‌وگوی هوش مصنوعی | feature name (feature-names.md) |
