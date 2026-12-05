# ja validation: what was applied

Inputs: two independent reviews of all Japanese text, app, Studio node catalog and game file
(A: 170 findings, B: 172), plus one visual QA note (sidebar wrap). Several findings cover many
keys. Where A and B named the same key, the better wording won.

- **A: applied 162, rejected as written 8.**
- **B: applied 154, rejected as written 18** (13 of them are the map-restart direction below).
- QA: sidebar "Rotation & extras" shortened to ローテーション他 (fits one line at 1440) and used
  wherever the page is named.

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A misc addons.* / quick.*, A sounds restart*, B the same (13 rows) | マップをリスタート | Decision: one wording, the one the button and the in-game menu (GM_MAPS_RESTART) use | 再起動 kept, and swept the other way: server, bots, match, plugins, sharing now say マップを再起動 / マップが再起動します; リスタート stays only for a round or match |
| A nav section.extras (+ servers tab, mapCopy), B serverExtras.rotationExtras | ローテーション＆その他; ローテーション＆追加 | Both wrap in the sidebar (QA) | ローテーション他 in nav, servers tab, page heading, mapCopy quote, glossary |
| A studio/nodes game~voice_rules (second row) | 生存者同士と死者同士 | Its own other row and B's are clearer | 死者同士・生存者同士 / 味方同士＋死者同士 |
| A studio/nodes print-form example template | 「X」が発生すると、渡される値を… | Reads odd after 〜した titles | 「X」ノードが渡す値をサーバーコンソールに表示します。 |
| A game GMS_GM_BOTCHAT | ボットのチャット | The setting already sits among bot settings; it is about typed (vs voice) chat | B's 文字チャット |
| A toolsCommon fitFill, B the same | 全面; トリミング | 全面 is vague; トリミング names a separate action | 枠いっぱい (next to 引き伸ばし) |
| A server tools.health.botsDontKnowNo | 「ボットに学習させる」 | The Maps page names it 「ボットにマップを教える」 | quote fixed to the real page name |
| B studio/nodes event~weapon_fired.title | 発砲 | Decision: event titles in 〜した form | 発砲した |
| B studio/nodes kd~revive.help | …未接続なら誰もいません | 誰もいません is the calque both reviews flag elsewhere | …接続がなければ助けた人はなし |
| B studio/nodes msg~radio.params.to | 聞かせる相手 | Long for a pin label | A's 送信先 |
| B mods desc.laststand | 立ち向かいます | Taste: plain-form descriptions read fine on the card | kept |

Small changes to applied rows: col~takes_damage title ダメージを受けるかを設定 (not a 〜か getter,
not A's 有効化); damage kind Crush 押しつぶし (A's 圧迫 reads as pressure); rel~position_of
Forward 前 (matches 右 / 上); health timesRound 回（全ボットのラウンド数中）; EX_LONER_STRIKE_THE_LIST
kept under 190 bytes.

## Patterns swept across the language

- Studio script-built lines rebuilt from the current titles and choices: all 565 example lines now
  use 「X」ノード (…ノードを実行します / ノードの値を読み取り / ノードが渡す値); all "Pick one" lists rebuilt,
  and every choice label is 、-free (・, （）, ＋, ／ inside).
- Event titles in 〜した / 〜された form where they read as actions (拠点が占領された, 拠点を失った,
  ピックアップを取った, ショップで購入した, 発砲した, エンティティが接触した, プレイヤーが蘇生された,
  マップエンティティが起動された, クリーチャーが止まった, アイテムを拾った, 武器を落とした,
  カスタムイベントを受信した); intransitive titles with させる; quoted references to renamed titles updated.
- Shared short labels fixed per key (put never copies them): 要素, 音量, 脱出ポイント, 発言者, 送信先,
  終点, 前, サイズ, マーカー数, 生存者数/生存数, 行数, 命中, 命中箇所, ピッチ, 値の型, Map, 移動先/逃走先,
  プレイヤー (lists), 選んだ番号, 使用可能(か), 遮られた位置, 起動した人.
- "nobody" → なし / 空（なし）; はい/いいえ values quoted; 〜か〜ます pairs; "1 頭" → "1：頭"; 40 % → 40%;
  -180..180 → -180～180.
- 友達 → フレンド; あなた removed (community, game); {{when}}に after たった今 (editor) → （{{when}}）;
  bare 元に戻す → 「元に戻す」1回; server/demo names in 「」 (servers, hltv, webStatus, serverBrowser);
  ASCII quotes → 「」; ・ separators → ·; "X オン" → "X：オン"; 永久BAN/期間付き → 無期限/期限付き;
  BAN中… → BANしています…; 地名 → 場所の名前; 角度 (held angles) → 見張るアングル; 強化台/タフネス/救急キット →
  アップグレード台/頑丈/メディキット; map counts in game マップ%d個.
- misc botCommands.note: dropped （今は英語のみ）, which the English doesn't say.
- Game file GMS_* / GM_MODE_DESC_* changes regenerated into ja modeSettings.json / gameText.json.
