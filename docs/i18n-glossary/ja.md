# Japanese (ja) glossary

AMX Mod X code: `jp`. Readers: Japanese CS 1.6 / CZ players (old 漫画喫茶 and LAN-party veterans,
CS:GO/CS2 players trying the classic, private-server hosts). Write what they read in Japanese
PC games and say in Discord, not textbook Japanese. Started 2026-12-05 (batch 2 prep); the first
translator settles open terms and adds to it.

## Notes for translators

- **Politeness: です/ます, plain and friendly.** System messages and explanations use です/ます
  ("サーバーを起動しました。", "もう一度お試しください" → prefer "もう一度試してください").
  No keigo beyond that (no いたします, ございます, させていただきます): it reads like a bank,
  not a teammate. No タメ口 (だ/である) in UI sentences either.
- **Buttons, tabs, menu items: nouns or short verbs** as Japanese software does: 保存, キャンセル,
  削除, 再起動, 参加, 開始. Busy labels: 保存中…, 読み込み中…, 起動中…
- Address the user without a pronoun (あなた sounds cold): "マップを選んでください".
- **Katakana vs kanji**: CS terms Japanese players use in katakana stay katakana (ラウンド,
  マップ, ボット, ヘッドショット); app words follow Windows/macOS Japanese (設定, 保存, 更新,
  削除, フォルダー). Long vowel mark on -er/-or words as current Microsoft style: サーバー,
  プレイヤー, フォルダー, ユーザー.
- **Typography**: full-width 。、「」（）！？ in Japanese text; half-width for Latin, numbers
  and placeholders. No spaces between Japanese words; no extra spaces around Latin words or
  numbers either ("de_dust2で起動しました", "ボット{{count}}体"). Quotes 「」, nested 『』.
- **Counters** with {{count}}: 人 (players, people), 体 (bots), 個 (things, add-ons), 枚 (pictures,
  sprays), 曲 (tracks), 回 (times), 秒/分/時間, ラウンド. Maps: マップ{{count}}個
  or {{count}}マップ; pick one and keep it.
- **Plurals**: Japanese has none: write `_other` only (and `_ordinal_other`: 第{{count}} / {{count}}番目).
- Names stay: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver, AMX Mod X,
  ReGameDLL, GameBanana, Discord, map names, cvars, console commands, file names.
- **In game**: Japanese shows on the Windows client (and probably the Mac's CrossOver one); the
  Linux client shows nothing, so the app sends English there (notes/I18N-SCRIPTS.md). Write the
  full `loner_jp.txt`. A kana or kanji is 3 bytes: chat stops at ~190 bytes (~55 characters with
  the tag), a menu page at 512 bytes. Keep in-game lines short.

## Tone and typography (settled by the first translator, 2026-12-05)

- **です/ます, light.** Sentences end in です/ます ("保存しました。", "見つかりません。"); requests use
  〜してください, never 〜していただけますか / お試しください. Headings, labels and checkboxes are
  noun phrases without です (自動更新, ボットに話しかけられる). Help lines under a setting are short
  です/ます sentences or noun phrases ending in 。 — not a mix inside one text.
- **Descriptions are statements, not orders**: "Starts the server." → サーバーを起動します。
  (not 起動せよ / 起動しろ). Tooltips of buttons too.
- **Buttons**: noun or noun+する stem: 保存, キャンセル, 閉じる, 戻る, 削除, 再試行, 開始, 参加, 適用.
  Two-word buttons: マップを追加, サーバーを起動 (no する).
- **Busy labels** end with "…" (one character U+2026): 保存中…, 読み込み中…, 起動中…, 処理中….
  Where the code adds "…" itself (match `busy.*`), don't.
- **Punctuation**: full-width 。、「」『』（）！？： in Japanese text. A Japanese sentence ending in
  a Latin word or placeholder still ends with 。. Half-width for Latin words, numbers, paths, cvars,
  `{{placeholders}}` and the parentheses around pure Latin/number content inside Latin context
  (`(Ctrl+S)` in a shortcut list stays as the app builds it). `：` (full width) after a Japanese label
  ("理由：{{reason}}"), `:` only between Latin items. Ranges 1〜5 → write "1～5" with ～ (U+FF5E).
- **No spaces** between Japanese and Latin words, numbers or placeholders: "de_dust2で起動しました",
  "ボット{{count}}体", "Loner-Strikeを更新しました", "{{name}}をキックしました". A space only between two
  Latin words (Counter-Strike 1.6).
- **Lists**: `common:listSep` "、", `listLastSep` "、", `sentenceSep` "" (Japanese sentences join
  without a space).
- **UI names and menu paths in sentences** go in 「」: 「設定」を開きます / 「ツール > コミュニティ」で….
  Path separator " > " (half-width with spaces) inside 「」; in markup texts written `&gt;`.
- **Inserted names** ({{name}} {{map}} {{game}} {{mode}}, %s) get a particle straight after them
  (Japanese doesn't decline); names a person typed (players, servers, lists, files) are wrapped in
  「」 when they sit in running text: 「{{name}}」を削除しました. Map names and game names don't need
  quotes (de_dust2で…, {{game}}に…). Prefer a noun before an ambiguous value: マップ{{map}}.
- **Counters** with {{count}}: 人 (players, people), 体 (bots, creatures), 個 (things, add-ons, maps,
  files, items), 件 (results, reports, entries, messages, changes, errors, bans), 枚 (pictures,
  sprays, textures), 曲 (tracks), 回 (times), 行 (lines), 秒/分/時間/日, ラウンド, ウェーブ, 発 (bullets),
  台 (machines/servers). Maps: マップ{{count}}個. Unit abbreviations for sizes: MB, GB, ms, fps.
- **Plurals**: none in Japanese: write `_other` only (`_ordinal_other`: 第{{count}}… / {{count}}番目;
  places {{count}}位). In game `_OTHER` only.
- **Ordinals/dates**: 第3ウェーブ, 3位, 3回目. Times "5分前", "たった今".
- **Katakana** as in current Microsoft/Apple Japanese: サーバー, プレイヤー, フォルダー, ユーザー,
  エディター, ビューアー, パラメーター, コンピューター, ブラウザー (long mark kept). Middle dot ・
  only between katakana words that would otherwise run together (ラスト・スタンド is not needed:
  write ラストスタンド); never as a list separator.
- Address the user without a pronoun. "You" → leave out, or 自分 ("自分のサーバー", "自分だけ");
  "Yours" (tabs) 自分の作品 / マイ〜 where Japanese software says マイ (マイライブラリ).
- Names stay: Loner-Strike, Counter-Strike, Condition Zero, Tour of Duty, Steam, CrossOver,
  AMX Mod X, Metamod, ReHLDS, ReGameDLL, GameBanana, Discord, Cloudflare, map names, cvars, console
  commands, file names, keyboard shortcuts (Mod+Z). Provider and cloud console menu names stay English.
- **Key names** (`common:keyNames.*`): Japanese keyboards print Ctrl, Shift, Alt, Tab, Enter, Esc,
  Delete (Del), Backspace, Home, End, Page Up/Down, F1…: keep them. Space → スペース; arrows ↑↓←→ or
  上/下/左/右矢印; mouse buttons 左クリック / 右クリック / ホイールクリック / マウス4 / マウス5; wheel ホイール.
- **In game** (loner_jp.txt): a kana or kanji is 3 bytes; keep chat lines under ~55 characters, toasts
  ~40, menu items short. Chat tags in 【】? No: keep the plugins' own bracket style ([サーバー]).
- **No gendered or rude register issues** in Japanese, but avoid おまえ/きみ; bot command examples and
  radio lines stay English.

## CS gameplay

| English | 日本語 | Notes |
|---|---|---|
| round | ラウンド | {{count}}ラウンド; restart round ラウンドをリスタート |
| match | 試合 / マッチ | 試合 in sentences; Match mode マッチモード; scrim 練習試合（スクリム） |
| map | マップ | map names untranslated; next map 次のマップ; map vote マップ投票 |
| mode / game mode | モード / ゲームモード | |
| bot | ボット | counter 体; bot style ボットのスタイル; bot brain ボットの頭脳 |
| difficulty | 難易度 | Easy イージー, Normal ノーマル, Hard ハード, Expert エキスパート |
| Terrorists / T | テロリスト / T | official names; short T, CT |
| Counter-Terrorists / CT | カウンターテロリスト / CT | |
| team / side | チーム / 陣営 | pick a side 陣営を選ぶ; swap sides サイド交代 |
| bomb / C4 | 爆弾 / C4 | C4 in casual lines |
| plant / defuse | 設置 / 解除 | 爆弾を設置; defuse kit 解除キット |
| bomb site | 爆弾サイト / Aサイト | |
| hostage / rescue | 人質 / 救出 | |
| kill / frag | キル | killed by ～にキルされた |
| death / K/D | デス / K/D | |
| headshot | ヘッドショット / HS | stats column HS率 |
| accuracy | 命中率 | |
| spawn / respawn | スポーン / リスポーン | spawn point スポーン地点; spawn protection スポーン保護 |
| revive (Last Stand, BR) | 蘇生 | never リスポーン |
| buy / buy menu / buy zone / buy time | 購入 / 購入メニュー / 購入エリア / 購入時間 | |
| money | 所持金 | $16000 kept |
| freeze time | フリーズタイム | |
| round time / time limit | ラウンド時間 / 制限時間 | |
| friendly fire / team kill | フレンドリーファイア / チームキル | |
| knife / knife round | ナイフ / ナイフラウンド | |
| AWP / Scout | AWP / スカウト | |
| Desert Eagle | デザートイーグル | in chat デグル |
| HE / flashbang / smoke | HEグレネード / フラッシュ / スモーク | grenade(s) generic グレネード |
| Kevlar (+helmet) | ケブラー（＋ヘルメット） | armor アーマー |
| primary / pistol | メイン武器 / ピストル | |
| bunnyhop / bhop | バニーホップ / バニホ | |
| camp / camper | 芋る / 芋 | neutral text キャンプ (camp spot 待ち伏せポイント) |
| rush / lurk / roam | ラッシュ / 裏取り / ローム | |
| eco / force buy | エコ / 強制購入 | |
| clutch | クラッチ | |
| spray (logo) | スプレー | spraying bullets 連射 / スプレー |
| warmup / overtime / half-time | ウォームアップ / 延長戦 / ハーフタイム | adding map time = マップ時間を延長 |
| ready / pause | 準備完了 / ポーズ | tactical pause 作戦タイム |
| draw | 引き分け | |
| scoreboard | スコアボード | |
| spectate / spectators | 観戦 / 観戦者 | |
| ping | Ping | ping limit Ping上限 |
| AFK | AFK / 放置 | away players 放置プレイヤー |
| lobby (players on a server) | 部屋のメンバー / 部屋 | |
| regular (player) | 常連 | |
| tilt | 熱くなる / ティルト | |
| teabag | 屈伸煽り | |
| cheater / hacker | チーター | closet 隠れチーター, rage 暴れチーター; aimbot エイムボット, wallhack ウォールハック (ウォーハック in chat), triggerbot トリガーボット, spinbot スピンボット, no recoil ノーリコイル, no spread ノースプレッド, bhop script バニホスクリプト, backtrack バックトラック |
| god mode / noclip | 無敵 / noclip | |
| rock the vote / nominate | マップ投票（rtv） / ノミネート | rtm モード投票 |
| callouts | コールアウト | |
| radio | 無線 | radio lines kept English |
| zombie modes | ゾンビモード | Zombie Plague kept |
| demo | デモ | record demos デモを録画; HLTV demo HLTVデモ |

## The app

| English | 日本語 | Notes |
|---|---|---|
| Play (page / button) | プレイ | start a game ゲーム開始 |
| Rules (page) | ルール | |
| Fun & effects | お楽しみ＆エフェクト | sidebar お楽しみ |
| Add-ons | アドオン | |
| Mods (page) | MOD | everything installed |
| plugin (AMXX) | プラグイン | |
| Get more | もっと探す | |
| Community | コミュニティ | |
| Moderation | モデレーション | reports, bans, mutes |
| Players / Admins | プレイヤー / 管理者 | |
| server / dedicated server | サーバー / 専用サーバー | counter 台 |
| host (person) / hosting | ホスト / ホスティング | "a game you host" 自分がホストするゲーム; a machine's host name ホスト名 |
| machine (rented Linux) | マシン | |
| setup / Run full setup | セットアップ / フルセットアップを実行 | Repair 修復 |
| settings / preset / defaults | 設定 / プリセット / デフォルト | |
| rotation | ローテーション | map rotation マップローテーション |
| Tools / map editor | ツール / マップエディター | |
| Game Mode Menu | ゲームモードメニュー | in game short モードメニュー (F3) |
| Quick bar | クイックバー | |
| nav (file) / learn a map | navファイル / マップを学習 | |
| waypoint | ウェイポイント | |
| sprite | スプライト | |
| skin / player model | スキン / プレイヤーモデル | |
| texture pack / sound pack | テクスチャパック / サウンドパック | |
| round-end music / track | ラウンド終了BGM / 曲 | |
| backup / restore | バックアップ / 復元 | |
| kick / ban / unban / mute / gag | キック / BAN / BAN解除 / ミュート / チャット禁止 | mute kinds: チャット / ボイス / チャットとボイス |
| slay / slap / freeze | 即死 / スラップ / フリーズ | |
| roles: Owner, Admin, Moderator, VIP, helper | オーナー、管理者、モデレーター、VIP、ヘルパー | |
| phone panel | スマホパネル | |
| sign out | サインアウト | |
| update / updates | 更新 / アップデート | "Update available" アップデートあり |
| personality | 性格 | |
| AI Conversation | AI会話 | feature name |
| model (AI) / AI agent | モデル / AIエージェント | |
| token | トークン | |
| port / router / firewall / relay | ポート / ルーター / ファイアウォール / リレー | |
| invite | 招待 | cancel an invite 招待を取り消す |
| player slots / reserved slot | プレイヤー枠 / 予約枠 | |
| Save / Cancel / Close / Back / Apply | 保存 / キャンセル / 閉じる / 戻る / 適用 | |
| Undo / Redo | 元に戻す / やり直す | |
| Try again / Refresh / Reset | 再試行 / 更新 / リセット | Refresh (reload a list) 再読み込み when 更新 would read as "update" |
| Remove / Delete | 外す / 削除 | 外す keeps the files (from a list, a rotation); 削除 deletes. In sentences 〜を外しました / 〜を削除しました |
| Install / Reinstall / Uninstall | インストール / 再インストール / アンインストール | |
| Show / Hide / Sort / Filter | 表示 / 非表示 / 並べ替え / フィルター | |
| Search / Copy / Paste / Open | 検索 / コピー / 貼り付け / 開く | |
| Loading… / Saving… / Working… | 読み込み中… / 保存中… / 処理中… | |
| Leave them (discard changes) | 変更を破棄 | question: 変更を破棄して…しますか？ |
| Lost track of X | Xの進行状況を取得できなくなりました | |
| "Couldn't X ({{reason}})" | Xできませんでした（{{reason}}） | |
| Join password / console password (RCON) | 参加パスワード / コンソールパスワード（RCON） | |
| start options | 起動オプション | |
| listed / unlisted | 公開 / 非公開 | "Listed on Steam" Steamに掲載 |
| public address | 公開アドレス | |
| activity log | アクティビティログ | |
| Shared control | 共同管理 | |
| Who can join | 参加できる人 | |
| Health (tab) | 状態 | |
| Overview | 概要 | |
| My library | マイライブラリ | |
| Find servers | サーバー検索 | the game's own window too |
| report | 通報 | (a generated report/summary: レポート) |
| crash | クラッシュ | |
| tick rate | Tickレート | |
| fast downloads / mirror | 高速ダウンロード / ミラー | |
| tunnel | トンネル | |
| SSH key / private key / public key / fingerprint | SSH鍵 / 秘密鍵 / 公開鍵 / フィンガープリント | |
| stats & ranks | 統計とランキング | |
| donate link | 寄付リンク | supporter サポーター |
| claim (a server) | 所有を登録 | claim token 登録トークン |
| HLTV broadcast | HLTV配信 | delay ディレイ |

## Mode names

クラシック · デスマッチ · 個人戦 · Gun Game（チーム / 個人） · マッチ（5v5） · ナイフアリーナ · ピストルのみ ·
デザートイーグルのみ · AWPのみ · グレネード合戦 · サーフ · かくれんぼ · Kreedz（クライム） · Jailbreak · お楽しみ ·
レース · ラストスタンド · バトルロイヤル（デュオ / スクワッド） · Quake効果音. Kept in English: Scoutz & Knivez,
Zombie Plague (Advanced), Zombie Escape, Gun Game, Deathrun, Base Builder, Paintball, SoccerJam, SuperHero,
Warcraft 3, Nemesis, Survivor, Chameleon. Presets and example modes are translated (Infection 感染 · King of the
Hill キング・オブ・ザ・ヒル · One in the Chamber ワン・イン・ザ・チェンバー · Juggernaut ジャガーノート).

## Bot styles (games:botStyle)

Original オリジナル · Newbie lobby 初心者部屋 · Pub server 野良サーバー · Mixed lobby ごちゃ混ぜ部屋 ·
LAN party LANパーティー · Matchmaking マッチメイキング · Old-timers 古参 · Veterans ベテラン · Locked in 本気モード ·
Gods 神 · Hackers チーター. Occasional hacker たまにチーター.

## Feature names (feature-names.md)

Game Mode Studio ゲームモードスタジオ · Studio スタジオ · Creature Studio クリーチャースタジオ · Plugin Studio
プラグインスタジオ · Game Mode Menu ゲームモードメニュー · Tools ツール · Map viewer マップビューアー · Radar maker
レーダー作成 · Spray maker スプレー作成 · Nav fixer Nav修正 · Callouts コールアウト · Crosshair & config
クロスヘア＆コンフィグ · Replay リプレイ · Demo(s) デモ (tool: デモ) · Timeline タイムライン · Custom Event
カスタムイベント · Community コミュニティ · Add-ons アドオン · Presets プリセット · Kit キット (defuse kit 解除キット,
turret kit タレットキット) · Badges バッジ · Beta ベータ. Katakana loanwords are what Japanese players and software
say for all of these, so nothing stays in Latin letters except Nav.
Other tools: Map doctor マップ診断 · Map simulator マップシミュレーター · Bot people ボットプレイヤー · Textures & models
テクスチャ＆モデル. Tools groups: Create 作る · Map tools マップツール · Personalize カスタマイズ · Watch & inspect
観る・調べる · Share 共有.

## Map editor (Hammer / J.A.C.K. words as Japanese mappers say them)

brush ブラシ · face 面 · entity エンティティ (point / brush entity ポイントエンティティ / ブラシエンティティ, world
brush ワールドブラシ) · key / value キー / 値 · classname, WAD, pointfile kept · texture テクスチャ · prefab
プレハブ · visgroup ビズグループ · grid グリッド · snap スナップ · vertex 頂点 · shear せん断 · extrude 押し出し ·
hollow くり抜き · carve 型抜き · clip クリップ · merge 結合 · Group / Ungroup グループ化 / グループ解除 · Tie to
entity エンティティに結合 · Move to world ワールドに戻す · Isolate 単独表示 · Transform 変形 · Duplicate 複製 ·
Paste special 形式を選択して貼り付け · Top / Front / Side 上面 / 正面 / 側面 · flat views 2Dビュー · pane ペイン ·
dock / float ドッキング / フローティング · Inspector インスペクター · Outline アウトライン · Content browser
コンテンツブラウザー · Checks チェック (Problem 問題 · Warning 警告 · Note メモ) · compile コンパイル · Playtest
テストプレイ · Publish 公開 · leak / leak line リーク / リークライン · cordon コードン · seal 封鎖 · set off (trigger)
起動 (Sets off 起動先 · Set off by 起動元) · texture lock / scale lock テクスチャロック / スケールロック · pick up
(texture) スポイト · paint 塗る · shift / scale / turn ずらし / 拡大縮小 / 回転 · justify / fit 揃え / フィット ·
roll / pitch / yaw ロール / ピッチ / ヨー · tools: Select 選択 · Move 移動 · Rotate 回転 · Scale 拡大縮小 · Vertex
頂点 · Box ボックス · Clip クリップ · Entity エンティティ · Texture テクスチャ · Measure 計測 · render modes Textured
テクスチャ · Flat 単色 · Wireframe ワイヤーフレーム · Collision 当たり判定 · cylinder/cone/sphere/arch/torus 円柱/円錐/
球/アーチ/トーラス · wedge くさび · frame (camera) フレーミング · Fit (zoom) 全体表示 · budget 予算 · precache
プリキャッシュ.

## Game Mode Studio (Blueprint words as the Japanese Unreal docs say them)

node ノード · pin ピン · wire ワイヤー · flow (exec) 実行フロー (実行ピン) · Event Graph イベントグラフ · Function
関数 · Pure Function ピュア関数 · Macro マクロ · Custom Event カスタムイベント · variable / local variable 変数 /
ローカル変数 · struct 構造体 · enum 列挙型 · array 配列 · Map (collection) Map (keep Latin "Map" so it never reads
as a game map: Map検索, Mapに追加) · Set (collection) Set · data table データテーブル · Timeline タイムライン · key
(Timeline) キー · track トラック · tangent 接線 · Ease In/Out イーズイン/イーズアウト · Promote to Variable 変数に昇格 ·
Collapse to Function/Macro 関数に折りたたむ / マクロに折りたたむ · Context Sensitive コンテキスト依存 · reroute
リルートノード · comment コメント · snippet スニペット · breakpoint ブレークポイント · debugger デバッガー · cast キャスト
(As Player プレイヤーにキャスト) · component コンポーネント · scope スコープ · Compile コンパイル · Test run テスト実行 ·
Quick check / Full check クイックチェック / フルチェック · Make it mine 自分用にする · Requirements 必要なもの.
Node titles: events a short statement (Round Started ラウンド開始 · Player Killed プレイヤーがキルされた · Bomb Planted
爆弾設置); actions a verb noun (Set X Xを設定 · Give X Xを与える · Spawn X Xをスポーン · Remove X Xを削除 · Find X
Xを検索); getters a noun (Health Of 体力); questions 〜か (Is Alive 生存中か · Is Bot ボットか · Is Valid 有効か).
Branch ブランチ · Delay ディレイ · Sequence シーケンス · Do Once 一度だけ実行 · Do N N回実行 · Gate ゲート · Flip Flop
フリップフロップ · For Each 〜ごとに繰り返し (For Each Player 全プレイヤーで繰り返し) · For Loop / While Loop Forループ /
Whileループ · Switch on X Xで分岐 · Select 選択 · Compare 比較 · And / Or / Not AND / OR / NOT · Random Number 乱数 ·
Clamp クランプ · Lerp, Alpha, Min, Max, Delta kept · Print String 文字列を出力 · Make / Break Vector ベクトルを作成 /
分解 · Dot / Cross Product 内積 / 外積 · Nearly Equal ほぼ等しい · Map Range 範囲を変換 · On Tick 毎Tick.
Pins: True / False True / False (Branch) · Then 次 · Each 各回 · Break 中断 · Index インデックス · Found 見つかった ·
Not Found 見つからない · None なし · Done / Completed 完了 · Result 結果 · Value 値 · Success 成功 · Failure reason
失敗理由 · Who 対象 · Item (array) 要素 · Loop Body ループ本体 · Default デフォルト. Short labels by sense: Round
(math) 四捨五入 vs ラウンド · Volume (sound) 音量 vs ボリューム (zone) · Pitch (sound) ピッチ（音程） vs ピッチ (angle) ·
Clear クリア · Key キー · Times 回数 · Normal 法線 (vector) vs ノーマル (difficulty).
Stock help: "Runs this node." このノードを実行します。 · "Goes on when it's done." 完了すると次へ進みます。 ·
"Leave it empty to use the setting." 空欄ならノードの設定を使います。 · "A wire into the pin of the same name is used
instead." 同名のピンにワイヤーがあればそちらを使います。 · "Needs a wire." ワイヤーが必要です。 · "Pick one: a, b."
次から1つ選びます：a、b。 Node titles named in help text go in 「」.
Components: capture point 拠点 · safe zone / shrinking zone 安全地帯 / 縮小エリア · loot container 物資箱 · wave
spawner ウェーブスポナー · extraction point 脱出ポイント · knocked down ダウン · bleed out 失血死 · Get Up 起き上がる ·
perk パーク · modifier 倍率 · interactable インタラクト対象 · projectile 弾 / 投射物 · turret タレット.

## Community, creatures, spray, bot people

creation 作品 · Browse / Installed / Publish / Yours 探す / インストール済み / 公開 / 自分の作品 · Try it 試す ·
package パッケージ · list / unlist 掲載 / 掲載を取り下げ · remix リミックス (X のリミックス) · credits / permissions
クレジット / 許可 · cover card カバーカード · badges: Works with bots ボット対応 · Checked with bots ボットで確認済み ·
Featured 注目 · Made with Loner-Strike Loner-Strike製 · Must fix 要修正 · Worth a look 要確認 · moderator (team)
審査担当 · maker 作者 · ported 移植. GameBanana UI words stay English.
Creature Studio: type タイプ · built in 組み込み · template テンプレート · wave ウェーブ (第3ウェーブ) · mix / weight
構成 / 重み · lineup ウェーブ表 · boss ボス · tier ティア (ティア2) · enrage 激怒 · aggression 攻撃性 · Hunt / Guard /
Patrol / Wander / Stand still / Keep away 追跡 / 防衛 / 巡回 / 徘徊 / 待機 / 距離を取る · home range 行動範囲 · tint
色合い · Half-Life creatures: headcrab ヘッドクラブ · houndeye ハウンドアイ · vortigaunt ボーティガント · gargantua
ガルガンチュア · gonarch ゴナーク · snark スナーク · bullsquid ブルスクイッド · templates Zombie ゾンビ · Runner ランナー ·
Brute ブルート · Spitter スピッター · Assassin アサシン · Soldier ソルジャー · Turret タレット.
Spray maker: design デザイン · layer レイヤー · sticker ステッカー · canvas キャンバス · lettering 文字デザイン · one
color / full color 単色 / フルカラー · opacity 不透明度 · YOUR TAG 自分のタグ.
Bot people: kind of people プレイヤータイプ · trait 特徴 · fixed / random 固定 / ランダム · weight 重み · regular 常連 ·
Never together 同時に持たない · Fresh name 新しい名前 · play styles Rusher 突撃型 · Roamer 遊撃型 · Lurker 裏取り型 ·
Careful 慎重型 · Camper 芋 · Knifer ナイフ好き · Nade thrower グレ投げ屋 · Ex-clan pro 元クラン勢.

## Map tools, crosshair, demos

Nav fixer: link リンク (one way / both ways 一方通行 / 双方向) · drop 落差 · area エリア · island 孤立エリア ·
attributes Crouch しゃがみ · Jump ジャンプ · Precise 精密 · No jump ジャンプ禁止. hiding spot 隠れ場所 · camp spot
待ち伏せポイント · sniper spot スナイパーポイント. Callouts: brush ブラシ · Paint / Erase 塗る / 消す · floor (story) 階.
Map doctor: Fix all safe 安全な修正をすべて適用 · download list (.res) ダウンロードリスト. Simulator: fights 交戦 ·
fall 落下 · stuck スタック · choke point チョークポイント · median 中央値. Radar maker: overview オーバービュー（レーダー
画像） · roof 屋根. Crosshair & config: crosshair クロスヘア · sensitivity / zoomed 感度 / ズーム時感度 · raw input
生入力（raw input） · fast weapon switch 高速武器切り替え · walk quietly 静歩き. Demos: Watch 再生 · Cut short 途中まで.
Replay: recording 記録 · bot thoughts ボットの思考 · heat map ヒートマップ · layers レイヤー · camera Orbit / Fly /
Top-down オービット / フライ / 見下ろし.

## In game (loner_jp.txt)

Chat tags: Server サーバー · Game Mode ゲームモード · Match 試合 · Host ホスト · Report 通報 · Squads スクワッド.
On / Off オン / オフ · Quick actions (F4) クイック操作 · Player tools プレイヤーツール · Admin tools 管理ツール · save a spot
/ teleport 位置を保存 / テレポート · gl hf / LIVE / MR15 kept. Race: lap 周 · checkpoint チェックポイント · place %d位.
Jailbreak: warden 看守長 · prisoner 囚人 · guard 看守 · rebel 反逆者 · freeday フリーデイ · freekill フリーキル · last
request ラストリクエスト（LR） · cells 独房 · duel 決闘 · kill on sight 即射殺対象 (a status: 「Xは即射殺対象です」) ·
Simon Says サイモン・セッズ · warday ウォーデイ · special day スペシャルデイ. Last Stand: wave 第%dウェーブ · armory
武器庫 · barricade バリケード · down / out ダウン / 脱落 · revive 蘇生 · overrun 突破された. Battle Royale: zone
安全地帯 · loot up 物資集め · crate 箱 · supply drop 補給物資 · squad スクワッド. Rarity コモン / アンコモン / レア /
エピック / レジェンダリー. Compass 北 北東 東 南東 南 南西 西 北西.
