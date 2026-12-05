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

## CS gameplay

| English | 日本語 | Notes |
|---|---|---|
| round | ラウンド | |
| match | 試合 / マッチ | Match mode = マッチモード |
| map | マップ | map names untranslated |
| mode / game mode | モード / ゲームモード | |
| bot | ボット | counter 体 |
| difficulty | 難易度 | Easy 簡単, Normal 普通, Hard 難しい, Expert エキスパート |
| Terrorists / T | テロリスト / T | |
| Counter-Terrorists / CT | カウンターテロリスト / CT | |
| team / side | チーム / 陣営 | |
| bomb / C4 | 爆弾 / C4 | |
| plant | 設置 | 爆弾を設置 |
| defuse | 解除 | 爆弾を解除 |
| bomb site | 爆弾設置エリア / サイト | A サイト in callouts |
| hostage | 人質 | |
| kill / frag | キル | |
| death | デス | K/D kept |
| headshot | ヘッドショット / HS | |
| spawn / respawn | スポーン / リスポーン | spawn protection スポーン保護 |
| buy / buy menu | 購入 / 購入メニュー | |
| money | 所持金 / お金 | $16000 kept |
| freeze time | フリーズタイム | |
| round time / time limit | ラウンド時間 / 制限時間 | |
| friendly fire | フレンドリーファイア / FF | |
| knife | ナイフ | knife round ナイフラウンド |
| AWP / Scout | AWP / スカウト | |
| Desert Eagle | デザートイーグル / デグル | |
| HE / flashbang / smoke | グレネード / フラッシュ / スモーク | |
| Kevlar | ケブラー / アーマー | |
| bunnyhop | バニーホップ / バニホ | |
| camp | 芋る / キャンプ | 芋 is the players' word; キャンプ in neutral text |
| rush | ラッシュ | |
| eco | エコ | |
| clutch | クラッチ | |
| spray (logo) | スプレー | |
| warmup | ウォームアップ | |
| overtime | 延長戦 | |
| scoreboard | スコアボード | |
| spectate | 観戦 | |
| ping | Ping / ピング | |
| AFK | AFK / 放置 | |
| cheater / hacker | チーター | wallhack ウォールハック, aimbot エイムボット |
| god mode / noclip | 無敵 / noclip | |
| rock the vote / nominate | マップ投票 (rtv) / 推薦 | |
| demo | デモ | record デモを録画 |

## The app

| English | 日本語 | Notes |
|---|---|---|
| Play | プレイ | |
| Settings | 設定 | |
| server / dedicated server | サーバー / 専用サーバー | |
| host (a game) | ホスト | |
| setup | セットアップ | Repair 修復 |
| preset | プリセット | |
| rotation | ローテーション | |
| add-on / plugin / mod | アドオン / プラグイン / MOD | |
| Tools / map editor | ツール / マップエディター | |
| Game Mode Studio | ゲームモードスタジオ | Creature Studio クリーチャースタジオ |
| Get more / Community | もっと入手 / コミュニティ | |
| Moderation / Admins | モデレーション / 管理者 | |
| kick / ban / mute | キック / BAN / ミュート | |
| update / backup / restore | 更新 / バックアップ / 復元 | |
| skin / player model | スキン / プレイヤーモデル | |
| AI Conversation | AI会話 | feature name (feature-names.md) |
