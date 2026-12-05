# hu validation: what was applied

Inputs: two independent reviews of all Hungarian text, each with a helper for the Studio node
catalog. A: 126 findings (78 in studio/nodes), B: 194 (97 in studio/nodes, 45 in studio, editor
and game). 320 findings in all. Many name groups of keys, and about 60 keys were named by both
A and B. Where both named a key, the better wording won, and some pairs were merged.

- **Applied: 317** (A 124, B 193), as proposed, the better of A/B, merged, or with small wording
  changes so they fit the sweeps below.
- **Rejected: 3** (below).

## Two consistency questions, decided

- **ban, not „kitiltás”.** Hungarian CS players say ban / bannol / kibannoltak. The app already
  said „Ban 1 órára”, „Végleg bannolva”. The game file (vote ban, the amx_banmenu entry) and five
  node helps (the admin flag „Bannolás (d)”, amx_command, kick, notify admins) now say the same.
  The glossary row now says ban/bannol everywhere. Kick stays „Kirúgás”.
- **„Last Stand” stays English.** It's a mode name, like Zombie Escape and Base Builder, which
  the community keeps in English. The game file already said Last Stand (and its 128-byte toasts
  need the short form). The app (setup intro and basics, mods, the Studio example, a node help)
  and the glossary now say Last Stand too, with „Last Standet” for the accusative.

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A game GM_MODE_NAME_LASTSTAND | „Utolsó védvonal” | Decided the other way: the mode name stays English everywhere | App and glossary changed to Last Stand |
| A nav homeHint.ios | „Hozzáadás a Főképernyőhöz” | Couldn't confirm that this is the label iOS shows in Hungarian. „Főképernyőhöz adás” is also in use | Kept. Worth checking on a Hungarian iPhone |
| B players ban, banFor.*, banAsk.*, banned.* (+ admins, moderation) | „Kitiltás”, „Kitiltod” | Decided the other way: players say ban/bannol | Game file and glossary changed to ban |

## Picks between A and B (and small changes)

- Team pin on For Each Player / Pick Player: B's „Csapat (a „Ki” helyett)” (shorter than A's).
- Do Once / Do N, Spectate: „amíg végrehajtás nem érkezik a „Visszaállítás” / „Elengedés” pinre”
  (flow wording from the glossary), not „jelet kap” or „le nem futik”.
- Look at (View From): B's „Erre néz” (matches the sibling „Erre a pozícióra néz”) instead of A's „Ránéz”.
- Count/Health times: written solid, „Darabszámszorzó”, „Életerőszorzó”. Neither word has more
  than six syllables, so the hyphen rule doesn't apply.
- Height above (Marker, Icon Over): „Lebegési magasság” instead of „Magasság felette”, which is
  just as literal.
- NPC Say and Choose: kept the noun „válasz” because the pin is „Válaszok”. Only the echo
  „választ egy választ” and the glued „„Elsétált”-ként” were fixed.
- Shop On Buy: „a @ jellel kezdődő tárgyat” (not „@-cal/@-tal”).
- In game, the alive counter is A's „ÉLŐK %d” and the report line to admins is „%s jelentette ^3%s^1
  játékost: %s”. The report confirmation is „A ^3%s^1 elleni jelentésed elment…”.
- Bots shoot breakables: „Botok szétlövik a törhető tárgyakat” (B's version dropped "breakable").
- misc botCommands.note: the article is fixed. The extra closing sentence („A botok angolul
  értenek…”) is kept: it tells Hungarian players to type the commands in English, which is
  true. It isn't in the English text.
- Carve: B's „Kivonás”. The clipboard Cut keeps „Kivágás”, and the carve help lines now say
  „kivonja / kivonódik”.
- Getter titles: B's owner + possessive („Játékos életereje”, „Entitás fajtája”, „Fájl neve”). The
  examples that quote them were updated.
- Cooldown nodes: B's „cooldown” (gamers say CD/cooldown; „újratöltődés” clashed with reload).
  The palette category is now „Cooldownok”.
- Playtest: „Tesztjáték” everywhere. The Studio said „Játékteszt”, and the editor, tools and
  community said „Tesztjáték”.

## Patterns swept across all of hu (app, nodes.json, loner_hu.txt)

- Shared short Studio labels with the wrong sense, fixed per key (with the `.help` that repeats
  the label): Map → „Map” on 8 map-collection pins, Round → „Kerekítés”, Clear → „Szabad”
  (line of sight) and „Tiszta idő” (weather), Volume → „Hangerő” on 8 sound pins, Item/Items →
  „Elem/Elemek” on 13 array pins, Dot/Cross → „Szorzat”, Pitch → „Pitch” (rotation), Key →
  „Billentyű” (tell bind), On → „Entitás” (trail), By → „Mi alapján” (find all). Also Normal → „Normál” on 7
  choices (not the 2 surface-normal pins), Open → „Nyitás”, Right/Left → „Jobbra/Balra” (5),
  Done → „Sikerült” (4 result pins), From/To → „Feladó/Kinek” (radio), Viewer → „Címzett” (2 + choices),
  Alive → „Élők” (3), Amount → „Összeg” (money) and „Mérték” (color blend). A full listing of
  every remaining shared label found no other wrong senses.
- Case suffix glued to a quoted name or placeholder: all 40 found (35 in nodes, plus servers,
  panels, sounds, editor, serverExtras `{{time}}-kor`, editor `{{count}}-ból`). None are left
  (regex `”-x`, `}}-x`).
- Article before a quoted name: „a „Ö…”/„a „A…”” → „az”, „az „Cooldown…”” → „a”, and „az „NPC…”/„az „N-szer”” for
  names that start with a letter spoken with a vowel. Swept across nodes.
- Nested quotes „„…” …” → „»…« …” (Player Command, Top Players limits).
- „bekötható” → „beköthető” (5), „szín változó” → „színváltozó” (9), „felváltja” → „lecseréli”
  (nodes), „a szöveg után kerül” → „mögé kerül” (4), „Vissza normálba / Nullázás halálkor” →
  „Visszaállítás …” (7 labels + helps), „C4 időzítő” → „C4-időzítő”, beam „Sugár” → „Fénysugár”.
- Slang: szívatás → ugratás / oltogatás, sózós → sós / besóznak, hívó → caller, „Callok” →
  „Callout-ok” (app and the GMS_BOT_CHATTER game setting).
- Calques: „megtelik” for "fills in" (3), „kifordul” (2), „csatlakozva van”, „ellenőrizve lesz”,
  „eltávolítódik”, „osztoztat”, „Maradás itt” (3), „Nézőként vagy bent”, „Melyik + plural” (3),
  „Több mutatása” → „Továbbiak (… maradt)” (5), „0 - 0” → „0:0” (app and game), overview →
  „áttekintő”, debugger → „hibakereső”, spray sticker buttons → „Matrica hozzáadása: …” (29).
- Game file: LST_LAST_STAND_HOLD_THE_2 is down to 125 bytes (was 156, the toast limit is 128). The
  GMS changes were regenerated into modeSettings.json/gameText.json.
