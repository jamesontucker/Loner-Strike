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
  (settled; also in game: マップ%d個). Names, entries: 件.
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
turret kit タレットキット) · Badges バッジ. Katakana loanwords are what Japanese players and software
say for all of these, so nothing stays in Latin letters except Nav.
Other tools: Map doctor マップ診断 · Map simulator マップシミュレーター · Bot people ボットプレイヤー · Textures & models
テクスチャ＆モデル. Tools groups (renamed in 1.2, the new ones not translated yet):
Studios · Test & fix · Map extras · Watch · Customize · Share 共有.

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

## Settled while translating (2026-12-05)

Option labels quoted in notes match the game file's GMS_*_V: personality 控えめ / 弱め / ノーマル / 強め / 誇張 · obey まれに / 気まぐれ / だいたい / 常に · mood フレンドリー / ノーマル / 殺伐 · hack level 隠れ / 混合 / 暴れ · bot_quota_mode 固定 / サーバーを埋める / 人数に応じて · bot_chatter 最小限 / 無線のみ · "Bots can be rude" ボットが煽る · Spawn protection スポーン保護 · moderotate プレイヤーの投票 / リストの次 / リストからランダム. The game's own windows (Find Servers, LAN, New Game) stay English in 「」. Studio limits: 1秒あたりのプレイヤーコマンド回数 · 上位プレイヤーの表示数.

- UI names used across servers/sharing: Direct ダイレクト · Website, downloads & Discord ウェブサイト、ダウンロード＆Discord · What people changed 変更の記録 · Daily restart 毎日の再起動 · Backup & restore バックアップと復元 · Keep running after I close Loner-Strike Loner-Strikeを閉じても動かし続ける · Bots play on an empty server 無人のサーバーでボットがプレイ · Update now 今すぐ更新 · Who can join 参加できる人 · Health 状態 · Overview 概要
- visibility: This network このネットワーク · Anyone with the address アドレスを知っている人 · Listed on Steam Steamに掲載
- Phone access スマホからのアクセス · Backups & defaults バックアップとデフォルト · hidden server 非表示サーバー · claim 所有を登録 · Loner-Strike roles Loner-Strikeのロール · Copy to my game 自分のゲームにコピー · Run full setup フルセットアップを実行
- In game: Simon Says サイモン・セッズ (JB_SIMON_* start with exactly "サイモン・セッズ"); Red light, green light → だるまさんがころんだ, calls 青信号 / 赤信号.
- In game: control room 管制室 · vent 通気口 · restricted area 立入禁止エリア · warday ウォーデイ · hide and seek day かくれんぼデー · duels 交互撃ち / 銃投げ / ノースコープ / ドッジボール（HE） / ロシアンルーレット / 競走.
- In game: setting values in seconds "5秒", multipliers "1.5倍"; Lobby mood フレンドリー/ノーマル/殺伐; hack level 隠れ/混合/暴れ.
- In game: perks 頑丈 / 早業 / ダブルタップ / クイック蘇生 / 軽い足取り (HUD tags 頑 早 連 蘇 軽); rarity tags kept C U R E L; compass zone mark 安.
- In game: shopkeeper 店主; power-ups 全員補給 / 報酬2倍 / 一撃必殺 / 空爆; Sentry turret セントリータレット; upgrade bench アップグレード台; mystery box ミステリーボックス; bandage 包帯 · medkit メディキット · energy drink エナジードリンク · vest ベスト.
- In game: meeting 会議 · voted out 追放; extraction 脱出ポイント; point 拠点 (CP_POINT_* "拠点%s").
- Presets: Competitive 5v5 競技5v5 · Arcade chaos アーケード大混戦 · Sniper duel スナイパー対決 · Moon knife fight 月面ナイフバトル · Zombie night ゾンビナイト · Surf session サーフセッション · Chill practice まったり練習.
- Community fragments: by / byAuthorSuffix "（作者：{{author}}）", byAlt " · 作者：{{author}}"; Featured 注目; picked ピックアップ; permission values 可 / 要確認 / 同じ権利を提供する場合のみ / 不可.
- Creatures: stand-in 代役 · wind-up 溜め · home range 行動範囲 · flee 逃走 · Barnacle バーナクル · infected 感染体 · wildlife 野生生物.
- Rules setting names quoted in misc come from the game file: Bots answer your chat 「ボットがチャットに返事」 (GMS_GM_BOTCHAT_HUMANS), Welcome screen 「ウェルカム画面」 (GMS_GM_WELCOME). Rotation & extras ローテーション他 (sidebar, servers tab, page heading, mapCopy quote 「ローテーション他 > 高速ダウンロード」; keep it about 8 full-width characters so the sidebar stays on one line).
- Bot people archetypes use pub slang: AWP厨, 指示厨, ガチ勢, キレ落ち, 飯落ち, 芋, 1.5懐古勢; play styles 突撃型/遊撃型/裏取り型/慎重型.
- Spray: YOUR TAG → 自分のタグ; Noob ヌーブ · Nice try ナイストライ · One tap ワンタップ; font sample "あア".
- Creature summary sentence built as {{who}}{{speed}}。{{mood}}{{attack}}。{{home}}{{flee}}{{respawn}}。 (fragments start with 、).
- Progress counters "ダウンロード中：3／10"; HUD lines keep their column spacing but no space between a Japanese word and its number.
- editor: "Mine" (content browser, user's own imported files) マイファイル · Content drawer コンテンツドロワー · Budget 予算 · compile quality Fast/Normal/Final 高速/標準/最終 · VIS 可視性計算（VIS） · leak line リークライン · teach bots the map ボットにマップを学習させる
- studio: My mode (panel) マイモード · Map advice マップの推奨 · map marker マップマーカー · start value 初期値 · scope keep 保持単位 · game setting (host-changeable) 設定項目 · live values ライブ値 · casting キャスト
- editor: tool modes Fast/Normal/Final compile 高速/標準/最終 · Paste special 形式を選択して貼り付け · pick (select) 選択 · frame (camera) フレーミング · Spread out 均等配置 · Line up 整列 · Bottoms/Tops/Middles 下端/上端/中心 · low/high sides 小さい側の端/大きい側の端 · seal (cordon) 封鎖（黒/空） · Content browser source tree: Everything すべて · Game ゲーム · Downloaded ダウンロード済み · Mine マイファイル
- studio: Quick check / Full check クイックチェック / フルチェック · Test run テスト実行 · Make it mine 自分用にする · example names: Infection 感染, Rifle Reward ライフルリワード, Gun Game Lite kept, The Quest Giver クエストギバー · Collapse 折りたたむ · Then N / Out N pins 次N / 出力N · macro In/Out 入口/出口 · Cost: 負荷： · Take care: 注意：
- tools/navfix: reach check 到達チェック · drop 落差 · hold point 防衛ポイント · avoid zone 回避エリア · preferred route 優先ルート · hiding spot 隠れ場所 · bot knowledge ボットのマップ知識 · sightlines 射線 · wallbangs 壁抜き · cover 遮蔽 · recording (sim) 記録
- doctor/overview/hltv/demos: safe fixes 安全な修正 · Worth a look 要確認 · Passed 合格 · overview オーバービュー（レーダー画像） in headings, オーバービュー elsewhere · Spectators & demos 観戦とデモ · broadcast 配信 · delay ディレイ · Cut short 途中まで · Watch 再生
- keys: standalone Space → スペース; combos keep Latin (Shift+Space, Ctrl+Space)
- pin types: Flow 実行フロー · Yes/No はい/いいえ · Anything 任意 · Decal デカール · Trigger Volume トリガーボリューム · Objective Marker 目標マーカー · Sound Loop ループサウンド · Projectile 投射物
- zone (BR/shrinking) エリア (Safe zone 安全地帯, Shrinking zone 縮小エリア, Damage zone ダメージエリア); zone stage 段階
- Capture point / point 拠点 (Point Captured 拠点が占領された, Point Lost 拠点を失った); extraction Point pins 脱出ポイント
- loot container / crate 物資箱; Roll Loot ルートを抽選; supply drop 補給物資; spawner スポナー
- Strip Weapons 武器を没収; Spare bullets 予備弾; At entity エンティティの位置; At position 座標
- Compare choices: より大きい / 以上 / より小さい / 以下 / 等しい / 等しくない
- Pay (creature kill reward) 報酬; Velocity / Speed both 速度
- Sequence pins "Then 0/1" 次0 / 次1; Multi Gate "Out 0/1" 出力0 / 出力1 (studio pins.thenN / outN should match)
- For Each (array) 各要素で繰り返し; For Each Entity/Creature/Marker/Row 全エンティティで繰り返し / 全クリーチャーで繰り返し / 全マーカーで繰り返し / 各行で繰り返し
- Holds (array element type) 要素の型; Item (array) 要素; Map (collection) nodes: Mapに追加 / Mapから削除 / Mapをクリア / Map検索 / Mapに含まれるか
- Get Transform トランスフォームを取得; Begin/End Overlap オーバーラップ開始 / 終了; Trigger Volume トリガーボリューム
- Knocked down: Knocked Down On ダウンを有効化, Knock Down ダウンさせる, Get Up (action) 起き上がらせる, Got Up (event) 起き上がった, Bleed out 失血死; Downed (Last Stand) ダウン中, out 脱落
- Stock type phrases: "X: a number." X：数値。 · "an entity (a thing in the map)" エンティティ（マップ内の物体） · "a position or direction (X, Y, Z)" 位置または方向（X、Y、Z） · "Optional." 省略可。 · "A number from A to B." A～Bの数値。 · "Pick one … and 6 more" 次から1つ選びます：…、ほか6個。
- Examples (script-built, keep the ノード so verb, か and 〜した titles all read as names): "When a round starts, X runs." ラウンド開始時に「X」ノードを実行します。 · "… is read and printed" ラウンド開始時に「X」ノードの値を読み取り、サーバーコンソールに出力します。 · "X prints what it gives to the server console." 「X」ノードが渡す値をサーバーコンソールに表示します。
- "Pick one" lists join choices with 、, so a choice label never contains 、: use ・, （）, ＋ or ／ inside it (ピストル・アーマー・グレネード, 箱（プレイヤーのみ）, 味方同士＋死者同士).
- Event node titles say what happened (〜した / 〜された: 発砲した, ショップで購入した, エンティティが接触した, プレイヤーが蘇生された) or are short event nouns (ラウンド終了, 爆弾設置); action titles are verbs (〜させる, 〜を取り上げる). Intransitive verbs take させる (ボットを待機させる).
- "nobody" for an empty pin value: なし / 空（なし）になります / 「なし」を返します (never 誰もいません).
- yes/no values mid-sentence are quoted: 「はい」 / 「いいえ」. Number-coded lists "1：頭、2：胸". Ranges -180～180. Percent without space: 40%.
- Short shared labels by sense: Volume (sound) 音量 · Item (array) 要素 · Holds on single-value nodes (Equal, Select, To Text) 値の型 · To (end point) 終点 / (radio) 送信先 / (go to, flee) 移動先・逃走先 · From (radio) 発言者 · Forward (relative position) 前 · Size (gibs, debug) サイズ · Count (markers) マーカー数 · Hit (yes/no) 命中 · Hit zone 命中箇所 · Pitch (angle) ピッチ · Is Ready (cooldown) 使用可能か · Tracer トレーサー · Upgrade bench アップグレード台 · Tough 頑丈 · Medkit メディキット
- Unreal Spawn Collision Handling choice names stay English in parentheses; failure reasons (Blocked, Out of entity slots...) kept English (runtime values)
- Radio lines / announcer lines kept English with 無線： / アナウンサー： prefix; HL soundtrack titles kept English
- Personality influence 性格の影響; bot layer Below/Surface/High 地下/地上/高所; Offer (bots) 提案
- Math: Round 四捨五入, Round down 切り捨て, Round up 切り上げ, Truncate 0方向に切り捨て, Minus 符号反転
- role (Loner-Strike/admin role) ロール; for good (ban/VIP) 無期限; VIP perks VIP特典; spawn gear スポーン装備; reserved slot 予約枠; abilities 能力
- grappling hook グラップリングフック; Save and teleport 位置を保存＆テレポート; noclip kept; god mode 無敵
- swear filter 悪口フィルター; Star it out 伏せ字にする; Don't send it 送らない; handled (report) 対応済み / Reopen 未対応に戻す
- unclaim 登録を解除; apply / application 応募; link (Steam↔Discord) 連携; supporter VIP サポーターVIP; Honor supporters サポーターを優遇
- People who can run it 運営できる人; helper ヘルパー; Take away access アクセスを取り消す; Undo 元に戻す / Undone 元に戻し済み
- activity log lines in noun+verb stem form (サーバーを起動, 「X」を無期限でBAN); cmdWords as labels ending ：
- main rotation メインローテーション; own list 専用リスト; maps made for it 専用マップ; Fill-ins 差し込み項目; Away & ping 放置＆Ping; vote kick/ban 投票キック / 投票BAN
- fast downloads 高速ダウンロード; live status message ライブステータスメッセージ; visit counter 訪問カウンター; public hostname パブリックホスト名
- Light / Everything included (backup) ライト / すべて含む; restore over 上書きで復元; app preferences アプリの設定; version (file history) 版

## Settled by the validation (2026-12-05)

- Map restart is 再起動 everywhere (button 「マップを再起動」, in-game GM_MAPS_RESTART, busy マップを再起動中…, マップが再起動します); リスタート only for a round or match (ラウンドをリスタート, 試合をリスタート).
- friends フレンド everywhere (never 友達).
- held angles 見張るアングル (not 角度); hold angles (bot setting) 置きエイムする; show off 魅せプレイする; Typed chat (bot setting) 文字チャット.
- sky (texture class, skybox) スカイ; texture Alignment 位置合わせ; visgroups ビズグループ; place name (nav) 場所の名前; Double jump ダブルジャンプ.
- Undo named inside a sentence is quoted: 「元に戻す」1回ですべて取り消せます · 変更1つごとに「元に戻す」1回分です.
- {{when}} / {{ago}} can be たった今: put it in （） or after a label (完了（{{when}}）, 初参加：{{ago}}), never {{when}}に.
- Server, demo and file names in sentences go in 「」 (「{{name}}」を起動中…).
- ban for good 無期限BAN / 無期限でBAN; timed 期限付きのBAN; busy BANしています…; accuracy 命中率; recommended maps (Studio) 推奨マップ.
- What's new 更新内容; plugin Take it out ゲームから外す; Spectators & demos 観戦とデモ; Copy to my game 自分のゲームにコピー.
- Key label pairs use ：, not a space: テクスチャロック：オン, F3：メニュー, Z：上.


## 1.2 graduation batch (checks, drafts, quit guard)

Unsaved changes 未保存の変更 · Don't save 保存しない · Quit / Update / Restart without saving 保存せずに終了 / アップデート /
再起動 · recovery copy 復元用コピー · draft 下書き · Recover / Discard 復元 / 破棄 · Untitled 無題 · orphaned 孤立 ·
bad or repeated id IDが不正か重複 · plain punctuation 一般的な記号 · hidden copy 非表示コピー · stock maps 標準マップ ·
run-time error 実行時エラー · Plugin diag: tag タグ · declaration 宣言 · expression 式 · nesting ネスト ·
deprecated 非推奨 · include インクルード · public / forward / native / const kept.
`{{what}}` words for Studio checks are bare nouns (関数、マクロ、構造体、カスタムイベント), glued before 「{{name}}」.

## 2.0 terms

Settled by the ja lead, 2026-12-21, from terms-2.0.md. Use these words everywhere (app, server.json,
nodes, loner_jp.txt, bot chat where it names them). Career and the parody names stay in Latin letters.

Career, the mode and its pages:
- Career → Career (name, never キャリア; with a noun where grammar needs one: Careerモード, Careerを始める)
- Careers (list) → Career一覧
- New career → 新しいCareer (button/wizard title); "your career" in sentences → 自分のCareer / このCareer
- Home (tab) → ホーム
- The week / Week → 今週 (tab) / 週 (第{{n}}週, 来週)
- Locker room → ロッカールーム (the clan's IRC chat)
- Team (tab) → チーム · League → リーグ · Web → Web
- Career settings → Career設定
- Living world → 生きた世界 (presets Focused / Lively / Full → 控えめ / にぎやか / フル)
- Custom world → カスタム世界 (pairs with 生きた世界)

Career concepts:
- clan → クラン · clan tag → クランタグ · clan fund → クラン資金 (chip in 資金を出す; $ before the number)
- night → 夜 (the calendar unit: 今夜, その夜, 次の夜; never 夜間) · match night → 公式戦の夜 (match = 公式戦)
- scrim → スクリム (in Career; keeps it apart from Practice match 実戦練習) · cup match カップ戦
- rest night / free day → 休みの夜 / オフ
- Play it / Watch / Let bots play → プレイする / 観戦する / ボットに任せる (buttons プレイ / 観戦 / ボットに任せる)
- hidden server → 非表示サーバー (same word as the servers page)
- Match simulation → 試合シミュレーション (Quick / Light / Balanced / Full → 高速 / 軽め / バランス / フル)
- Tryouts → トライアウト (what JP esports says) · sign him/her → 加入させる
- Transfers → 移籍 · roster → ロスター · roster lock → 登録締め切り
- ringer → 助っ人 · bench → 控え · the five / Tonight's five → 5人 / 今夜の5人
- Captain / Coach → キャプテン / コーチ · caller / IGL → コーラー / IGL
- positions Entry, AWPer, Lurker, Support, Anchor → エントリー / AWPer / ラーカー / サポート / アンカー
  (JP scene words; bot-people play style Lurker stays 裏取り型)
- morale / form / nerve / tired → 士気 / 調子 / 度胸 / 疲れ (form: on fire / steady / a bit cold → 絶好調 / 安定 / やや不調)
- Played together (chemistry) → 一緒にプレイ（連携） label; chemistry 連携
- Scrim reputation → スクリムの評判
- rival / Rival skill → ライバル / ライバルの強さ (Gentle / Normal / Steep → やさしめ / ノーマル / 手強い)
- Consequences → 負けの代償 (badge 代償; Relaxed / Standard / Hardcore → ゆるめ / 標準 / ハードコア)
- Pace → ペース (Your own pace / Real time → 自分のペース / リアルタイム)
- Open, Main, Premier, Invite → kept English (division names; league names built from them)
- playoffs / semifinal / final / table → プレーオフ / 準決勝 / 決勝 / 順位表
- Weekend cup / Regional cups → 週末カップ / 地域カップ · World Cyber Gathering kept
- Hall of Fame / Legacy / finale → 殿堂 / レガシー / 最終章
- Trophy cabinet / Scoreboards → トロフィー棚 / スコアボード集
- Gear → 機材 · Away → 不在 · Make a player → プレイヤーを作成 (.lsplayer kept)
- Co-op / officer → 協力プレイ / 幹部 (clan officer, as JP online-game guilds say)

Practice, tactics, reviews:
- Practice → 練習 · Drills → 練習メニュー (Grenades 投げ物 · Prefire プリファイア · Retakes リテイク ·
  Aim & DM warmup エイム＆DMウォームアップ · Executes エクスキュート)
- Dry run → 動き確認 · Practice match / sparring clan → 実戦練習 / 練習相手クラン
- Lineup library / Jump throw key → 定点ライブラリ / ジャンプスローキー (lineup = 定点, as JP CS players say)
- Tactics (tool) → 戦術 · plan / Playbook / Saved throws → プラン / プレイブック / 保存した投げ物
- Plan trail → プランの道しるべ
- Quick play → クイックプレイ · Match reviews / the coach → 試合レビュー / コーチ
- Quick bot test → ボットでクイックテスト · test range → 試射場

Studios and creation (katakana pattern of クリーチャースタジオ):
- Weapon Studio → ウェポンスタジオ · Class Studio → クラススタジオ · Skin Studio → スキンスタジオ
- Weapons & items → 武器＆アイテム · base weapon → ベース武器 · class → クラス
- power / ability → パワー / アビリティ (an ability fires up to 4 powers)
- sticker / recolor → ステッカー / 色変更
- Mode balance / Bot people / Bot chat → モードバランス / ボットプレイヤー / ボットチャット

Bots, voice, memory:
- AI Conversation → AI会話 (shipped name, always)
- Bot voices → ボットボイス · voice pack / pack lines / live lines → ボイスパック / パックのセリフ / ライブのセリフ
- Talk vs type → 声とチャット (how much bots speak vs type)
- Mic spammers → マイク荒らし
- Men and women → 男女比 (share of women 女性の割合)
- Memory / Bots remember you → 記憶 / ボットが覚えている
- Bot friends → ボットフレンド
- looks (Photo, Model, Voice) → 見た目（写真・モデル・声）
- AI & voice (server tab) → AI＆ボイス (shipped)

Overlay, sharing, devices:
- Overlay / overlay key → オーバーレイ / オーバーレイキー · In-game menu → ゲーム内メニュー
- Phone page / Use on your phone → スマホパネル / スマホで使う (shipped スマホパネル)
- borderless window → ボーダーレスウィンドウ
- Share / share card → 共有 / 共有カード
- Steam Deck controls → Steam Deckの操作
- transfer file (.lscareer, move to another computer) → 移行ファイル (never 移籍, that is player transfers)
- forfeit / no-show → 不戦敗 / 不参加 · Graveyard / memorial → 墓場 / 追悼ページ · dropped by the league → 除名
- World code / World seed → 世界コード / 世界シード · crest → エンブレム · jerseys → ユニフォーム (patch ワッペン)
- the star (best player) → エース · loyalty / pull (transfers) → 忠誠心 / 魅力 · Custom (world badge) → カスタム
- match week → 公式戦の週 · free day → オフ · Tonight's five / starters → 今夜の5人 / 先発（スタメン in chat-like labels）

Added by the app-04 translator (map editor 2.0, insights, Locker room):
- invalid solid → 不正なソリッド · Triangulate → 三角形分割 · Allow invalid solids → 不正なソリッドを許可
- Terrain (tool) → 地形 · Sculpt → スカルプト · Raise / Lower / Flatten / Smooth / Noise / Walkable → 盛り上げ / 掘り下げ / 平ら / なめらか / ノイズ / 歩ける傾斜 · Falloff → 減衰 · cell → セル · heightmap → ハイトマップ · Resample → リサンプル · Paint by slope → 傾斜で塗る
- surf ramp / Ramp tool → サーフランプ / ランプ · Bank → バンク · End caps → 端のキャップ · Flat top → 平らな上端
- sky box → スカイボックス · decal → デカール · texture lights → テクスチャライト · path corner → パスコーナー · portals (.prt) → ポータル · Background pictures → 背景画像
- compile profile → コンパイルプロファイル · switch (compiler option) → スイッチ · built in → 組み込み
- Timings (editor panel) → 所要時間 · Stuck spots → スタック地点 · Hot spots → ホットスポット
- Weapon test → 武器テスト · Time to kill → キルタイム · Win share → 勝率 · Test plans → プランをテスト · given up (plan) → 断念
- Locker room fx chips: likes you more/less → 好感度が上がる/下がる; fx.someone (They) → 相手
- Locker room chat voice: タメ口, short, 2ch/IRC-era slang (ｗ, ｵﾜﾀ, 鯖, ネカフェ, 老害 for "ok grandpa"); captain labels also タメ口; [{{league}}] admin bot stiff です/ます
- IRC client lines keep "* ": topic → 「* トピック変更：「…」」; nick → 「* Aが{{name}}|xに名前を変更しました」; quit → 「* Aが退出しました（理由）」; away → 「* Aが離席に設定しました（…）」; mode → 「* Aがモード +m を設定」
- "sunday" (match day) in chat → 日曜; _off "next season" → 来シーズン

Settled by the app-01 translator (2026-12-21):
- Scouting (tab) / scouting report → 偵察 / 偵察レポート · Recruit → 勧誘 · sits out → 休み (starter: 先発, as above)
- Crest & tag → エンブレムとタグ · transfer file (.lscareer) → 移行ファイル · Player of the match → マン・オブ・ザ・マッチ
- Clan site: shoutbox 一言掲示板 · hit counter アクセスカウンター · forum 掲示板 (thread スレッド, thread starter スレ主) · "Best viewed in 1024x768" 1024x768での閲覧推奨
- Cheating claim → チート疑惑 (filing it 申し立て); verdicts Cleared / Not proven / Guilty → 潔白 / 証拠不十分 / 有罪; league admins 運営
- Reputation 評判 (Shady / Unknown / Respected / Famous → 怪しい / 無名 / 一目置かれる / 有名); rivalry scale Friendly / Rivals / Heated / Bad blood → 友好的 / ライバル / 白熱 / 険悪; DERBY / GRUDGE → ダービー / 因縁
- Map veto / strike → マップBAN / BAN · worn out (tired) → ヘトヘト · Match simulation "Every match" → 全試合
- Mic spammers' soundboard → サウンドボード · Bot friends kinds: Met in a game / Made / After a real player → ゲームで出会った / 自作 / 実在のプレイヤーがモデル

Settled in app-03 (career, chatlines, classes, coach, coop, downloads), 2026-12-21:
- Career: ready check 準備確認 · off-night 自主練 · pickup game 野良試合 · Knows it (plan) 習熟度 · mood 気分 · league table heads P/W/L/+/- 試/勝/敗/± · Build a drill 練習メニューを作る
- Bot chat page: line セリフ · section セクション · condition 条件 · flag フラグ · thread スレッド · Loner-Strike's lines / your lines Loner-Strikeのセリフ / 自分のセリフ
- Coach: trade / not traded トレード / トレードなし · opening duel 初動の撃ち合い · buys フルバイ / エコ / 強制 / ピストル · review レビュー
- Class Studio: cooldown 再使用まで · always on (passive) 常時発動 · stock player 通常プレイヤー · effective health 実質体力 · ability menu アビリティメニュー
- Downloads: speech model 音声認識モデル · order model 指示理解モデル · phrase matcher フレーズ照合 · written line 定型のセリフ · Talk to the bots ボットに話しかける · Downloads & features ダウンロードと機能
- Creatures (flying): roost ぶら下がり · flock 群れ · volley 連射 · cruise height 巡航高度
- Steam Deck (Steam's ja UI): Edit Layout レイアウトを編集 · Radial Menu ラジアルメニュー · View button 表示ボタン · D-pad 十字キー

Sidebar renamed in 2.0 (ja lead, 2026-12-21): use these in menu paths everywhere.
- Create (nav section.tools, was Tools) → 作成 (path 「作成 > …」; the tools themselves are still ツール)
- Get maps & more (nav section.more, was Get more) → マップなどを入手 · Get maps (button) → マップを入手
- Effects (nav funTitle, was Fun & effects) → エフェクト · Practice → 練習 · Match reviews → 試合レビュー · Your game → 自分のゲーム
- nav hub tabs (nav hub.*): Career / Play / Host / Create / Library / Community → Career / プレイ / ホスト / 作成 / ライブラリ / コミュニティ ("Host › New server" → 「ホスト &gt; 新しいサーバー」)
- Weapon Studio's send dialog (weapons:send.*) uses the same wording as Class Studio's (classes:send.*)

Settled in app-06 (weapons, tactics, skins, setup, servers, share), 2026-12-21:
- Jump to (quick search, nav jump.*) → ジャンプ（「ジャンプ」（{{key}}）で…）
- Tools groups 2.0: Studios / Test & fix / Map extras / Watch / Customize → スタジオ / テスト＆修正 / マップ拡張 / 観る / カスタマイズ
- Weapon node titles used in text: On Weapon Fire / On Weapon Hit / On Projectile Land / Set Class → 武器を発砲した / 武器が命中した / 投射物が着弾した / クラスを設定
- Weapon Studio: clip マガジン · spare ammo 予備弾 · spread スプレッド · cone コーン · pellets ペレット · alt fire サブ射撃 · fuse 信管 · split / child 分裂 / 子弾 · Part only パーツ専用 · power パワー · test range 試射場 · Works like / base ベース
- Export for any server → どのサーバーでも使えるようにエクスポート · Base spot (Base Builder hint) → ベース地点 · own copy of the game (non-Steam) → 自分のゲームコピー
- Skin Studio recolor modes Tint / Hue / Color → 色付け / 色相 / 塗り替え · sticker spots 胸 / 背中 / 腕 / 側面 / 反対側

Settled in nodes-01 (weapon/class/power/hint/jail/race/ZE nodes), 2026-12-21:
- Powers (Apply Power choices) → 鈍足 / フリーズ / 炎上 / 毒 / マーク（赤く光る） / ノックバック / 回復 / スピード / シールド / ダメージ強化 / 透明化 / 重力 / ダブルジャンプ / 壁登り / ジェットパック · Strength 強さ · By (who applied it) 付与者
- Node titles: Apply / Clear / Has Power パワーを付与 / パワーを解除 / パワーが有効か · Use Ability アビリティを使用 · Reset Ability Cooldown アビリティのクールダウンをリセット (cooldown in node text クールダウン; the Class Studio field stays 再使用まで) · On Class Chosen クラスが決まった · Bot Say ボットに発言させる
- Custom weapon nodes: On Alt Fire サブ射撃を使った · Get Held / Is Holding / Has / Take Custom Weapon 持っているカスタム武器 / カスタム武器を構えているか / カスタム武器を所持しているか / カスタム武器を取り上げる · Muzzle 銃口 · touch / carried items 接触アイテム / 携帯アイテム · Used from the pocket ポケットから使用
- Hint spot (map hint as a node value) ヒント地点 (Nearest / Random / All 最寄りの / ランダムな / すべてのヒント地点) · Any team チーム問わず
- Jailbreak orders (Give Order) 独房を開ける / フリーデイ / その場で待機 / 看守長について行く / 指定地点へ移動 / 競走 / ボクシング / サイモン・セッズ / だるまさんがころんだ / 最後に反応した人が脱落 / かくれんぼ / 命令を取り消す · Given 発令
- Race / ZE nodes: Checkpoint Passed チェックポイント通過 · Lap Done 周回完了 · Race Finish ゴールした · first zombie 最初のゾンビ · Escape Opened 脱出開始 · Escaped 脱出した

Settled in app-05 (lockerroom, looks, people, practice, range, rules, nav), 2026-12-21:
- Looks → 見た目 (Photo / Model / Voice 写真 / モデル / 声; Automatic 自動; By personality 性格に合わせる) · named bot → 名前付きボット · Hobbies → 趣味
- Locker room mem.* → plain past without subject (結婚式を抜けて試合に出させた), like career:lockermem
- radar (was overview) → レーダー (レーダー（オーバービュー） where English pairs them) · test range → 試射場 · stock player → 通常プレイヤー · Telefrag テレフラグ
- Practice: Review (tab) → レビュー · Era demos → 当時のデモ · rethrow 投げ直し · flash check フラッシュチェック · path preview 軌道プレビュー · sparring side 練習相手
- Game option labels quoted in Rules notes (game file not yet translated; match them there): Like a pub 野良鯖並み · Rare/Some/Lots まれ/そこそこ/多い · Now and then/Often/Constantly ときどき/よく/ひっきりなし · Sometimes/Always ときどき/常に · Classic/Faster/Everything open クラシック/早め/全開放 · Saved/This map only 保存/このマップのみ · Kept 残す · Scarce 少なめ · Auto 自動

Settled in rust-01 (server messages), 2026-12-21:
- Weapon Studio: behavior → パワー (as power) · trigger (When) → 発動条件 · effect (fx) → 効果 · part (split piece) → パーツ · semi / bolt / automatic → セミ / ボルト / フルオート
- Career: approach (transfer offer to another clan's player) → 声かけ · the era (finale) → この時代 · vacation → 休暇 · season length Normal / Short → ノーマル / ショート · update "goes in" → 適用される
- Bot voices: live lines program → ライブのセリフ用のプログラム · voice model → 音声モデル
- Editor budget rows: Planes / Clipnodes / Leaves / Marksurfaces → プレーン / クリップノード / リーフ / マークサーフェス

Settled in game-01 (loner_jp.txt 2.0 lines), 2026-12-21:
- Mode groups (F3 > Game mode): 武器縛り (Weapon only) · ムーブメント (Movement) · パーティー · サバイバル · その他のモード; Death Race kept English (its deadly crates 即死箱)
- Hide and Seek: seekers 鬼 · hiders 隠れ側 · boosting 頭乗り; "(classic ZE)" in ZE values （定番ZE）; "Full" (damage/knockback) 等倍; "(the game's)" （ゲーム標準）
- Death crates (a dead player's gear in one crate) 遺品の箱 · Bleed-out time 失血までの時間 · Mic spammers' "How many bots" 荒らしボットの数 · Sound spam 効果音連打
- Practice in game: Drills 練習メニュー · jump/run throw ジャンプスロー / ランスロー · Stopped shots 止め撃ち · counts 勝ち%d / 負け%d · trail on the floor 床の道しるべ · Kill challenge キルチャレンジ · Target drills ターゲット練習
- Career in game: lo3 lines (LIVE ON %d, LIVE! LIVE! LIVE!, --- MATCH IS LIVE ---, Good luck, have fun) stay English · CHAMPIONS チャンピオン / WORLD CHAMPIONS 世界チャンピオン · Scrapbook スコアボード集
- Tactics route stop (a point on a plan's route) → 地点 (not ストップ), app and server.json alike

Settled in botchat-01 (2026-12-21):
- Jailbreak bot chat: rebel 反乱者 (kos stays kos) · last request ラストリクエスト / lr · freekill フリーキル · cells 独房; paintball hobby lines say サバゲー; mic spam マイクスパム
- Bot chat slots that arrive in English: keep {said} and {ask} where English uses them, framed after a colon or in 「」 so the English quote sits apart (「{said}」って言ってたよな / ircで：{said}); leave only {moment_when} out of ja lines (it would type "yesterday" mid-sentence). {spot} {item} {plan} {nick} {moment_map} {moment_detail} stay
- Mic spam / mic spammers: マイク荒らし everywhere, bot chat too (not マイクスパム)
- (top-6) Add existing servers: Remove from this computer only → このパソコンからだけ外す · look for servers (adopt) → サーバーを探す · Where it runs → 動いている場所 · quoted Add one you already run = shipped 「動かしているサーバーを追加」
