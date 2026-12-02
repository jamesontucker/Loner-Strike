# zh-CN validation: what was applied

Inputs: two independent reviews of all player-facing text (A: 194 findings, B: 250) and one of
the Studio node catalog (37, several of them covering many keys). 481 findings in all. Many A and
B rows name the same key; where they did, the better wording won.

- **Applied: 475** (as proposed, the better of A/B, or with small wording changes so they fit
  the sweeps below).
- **Rejected as written: 6** (below). Each of those keys still got a fix unless the row says
  "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| B editor prefabPanel.separateThemWithCommas / theyHelpSearch (2) | "用英文逗号（,）分隔" | The tag field only splitting on ASCII "," is a code bug, being fixed for all languages | kept |
| B rules.adding | "加时中…" | 加时 is overtime; the button (Add 10 minutes) now says 延长 10 分钟 | "延长中…" (and addingTime "正在延长 10 分钟…") |
| B creatures tiersEnrage / section.tiersEnrage / modesSpawnTougherTiers (3) | 等阶 | The glossary's tier is 阶 (阶 used on every tier label and node) | A's "阶和狂暴", "更高阶的生物", "选一个阶" |

## Picks between A and B (and small changes)

- "Lost track of X": A's 获取不到 / 暂时拿不到 and B's 查不到 / 无法获取 mixed. Every instance
  (9 keys) now says "获取不到…进度了".
- Host (person): A's 房主 over B's 开服的人 (glossary chat tag and SC_HOST already 房主).
- "The game has X loaded": "游戏当前已加载 X" in callouts, doctor and overview (A's "加载的是"
  and B's "正在使用" / "已载入" dropped for one wording).
- Unsaved-changes "Leave them": both said 放弃修改; the questions say "放弃这些修改并…吗？".
- "Uses" of a file: B's 使用位置 / 用到它的地方 over A's 引用.
- editor dir.*: B's "上（+Z）" (full-width parentheses for all six) with B's "第一个朝{{facing}}";
  angleRound now "偏航（绕 {{axis}}，单位：度）".
- Budget panel "guard reserve": B's 保护机制预留 in all seven strings.
- store.queued: "当前：{{now}}，接下来：{{next}}" (no trailing 。; the code strips "…").
- BR zone start: A's 首次缩圈 over B's 开局多久后缩圈 (label before a duration, short).
- Jailbreak, remix, hook, boss, mute kinds, join password, Replay: both agreed; applied.
- people.ego: B's 傲气; fixedTraitSameBot: B's text. supporter join example: B's word order
  ("Loner-Strike 支持者 <名字> 加入了游戏。"), matching the in-game VP line.
- Players page weapons: A's in-game names (沙鹰, 双枪（Dual Elites）, 连喷（XM1014）, 手雷包) over B's
  自动霰弹枪.
- hltv demos.show: A's 在文件夹中显示; webStatus discordPosts: A's Discord 通知, keepsAMessage: B's.

## Patterns swept across all of zh-CN (app, nodes.json, loner_cn.txt)

- 跟丢 → 获取不到…进度了 (9 keys); 主机 for the person → 房主 (game GM_HOST, admins, serverExtras);
  主机 is left only in "主机名". "共享网页空间" → 虚拟主机（网站空间）.
- 不管它们 → 放弃修改 (3 buttons, 5 questions). Other discard/keep buttons checked: 丢弃, 离开,
  不保存直接关闭, 撤销更改 are fine.
- Glossary drift: 贴图 → 纹理 for textures (server budget, map viewer); 对齐 → 吸附 for snap
  (server, checks panel, prefab placing, cheat sheet); 重制 → 改编; 进服密码 → 加入密码; 阶级 → 阶
  (and loot tier 等级 → 阶); 机器人人设 → 机器人玩家; 钩爪 → 钩锁; 首领 → Boss; 毒圈 → 首次缩圈; 启动选项 →
  启动参数; 想法 → 思路; 重播 → 回放 (the Replay tool; 重播 for a looping sound stays).
- Zoom "Fit" 适配 → 适应窗口 (callouts, overview, toolsCommon, health, timeline); texture Fit
  stays 适配.
- 加时 for "Add 10 minutes" → 延长 (misc, rules); 加时 stays for overtime.
- Menu paths: "›" → ">" and quoted (“工具 > 社区”) in editor, community, mapCopy, moderation,
  server, servers, sharing, game GM_MAP_HIDDEN; hostingGuide's provider console paths kept.
- "X 开 / 关" → "X：开 / 关" (6 commands); "比如 / 例如 X" → "比如：X".
- `{{game}}`, `{{mode}}`, `{{modes}}` spaced next to Chinese (about 30 strings in mods, play,
  rules, callouts, community).
- "一次的X太多了" → "一次选/改的X太多了"; ASCII quotes in parse errors → “”.
- Inserted list names quoted: 共享“{{label}}”列表 (sharing, 13 strings).

## Studio nodes

- Title collisions resolved: Door 定时门 (Gate stays 门), Ping "Ping 值" (Delay stays 延迟), Set
  Velocity 设置速度向量 (Set Speed stays 设置速度), Is Knocked Down 是否被击倒 (Is Downed stays
  是否倒地). No two nodes share a title now.
- "Do" on the seven action pickers: 运算 → 操作; 运算 stays only on the math nodes' op.
- Other titles: 修改游戏设置, 手雷已投出, 开始换弹, 击杀提示行 (br~feed's help already named it),
  是否在冻结时间, and setters 设置小队人数 / 设置存活上限 / 设置回合难度 / 设置射速 / 设置后坐力. Every
  example and help that quotes them follows. studio.json and toolsCommon only name Gate and
  Delay (unchanged); studio limits.trails 拖尾 → 尾迹 to match the Trail node.
- Count outputs (存活人数, 存活数, 炮塔数, 行数), yes/no outputs (是该角色, 拥有), extraction 撤离点,
  open states 开放 / 营业, Spin 自旋, trail's entity pin 对象, help prefixes matching their pins.
- "名为此名的实体" labels → 位于实体（名字） / 实体名 / 目标实体名; vol filter 谁算数 → 触发对象.
- "（俯仰, 偏航, 滚转）" / "（前, 右, 上）" → 、 (about 60 strings); radio lines translated (准备战斗,
  出发, 冲冲冲！); color lists consistent; pin names quoted in the spawn and bot help paragraphs.

## Glossary (docs/i18n-glossary/zh-CN.md)

New section "Validation round (2026-12)": host 房主 vs 主机, lost track, discard, texture/sprite,
snap, remix, join password, tier, Fit, Uses, Checked with bots, overtime vs 延长, 重开中…, "当前已加载",
weapon names, quoting list names; typography (menu paths, 开 / 关, placeholder spacing, 、 in
parentheses); node titles and pin wording above.

## Checks

`i18n-check.py zh-CN`: no PROBLEM lines, 100% (app 12183, nodes 8718, game 1290).
`i18n-langcheck.py zh-CN`: 41 hits, all key names, paths, shortcuts and track names that stay
Latin, none from this round. `i18n-studio-nodes.py --check` and `i18n-game-to-app.py --check`
pass. modeSettings.json was regenerated from loner_cn.txt (only zh-CN's output committed).

## Code issues seen (not fixed here)

- Prefab tags split only on ASCII "," (PrefabPanel.tsx): handled separately for all languages.
- Studio inspector's choices field ("值=标签, …") also splits only on ASCII ","; the zh-CN hint
  now says to use an English comma, but accepting "，" in code would be safer.
- getMore `nameOn` ("{{name}} on") is the switch's accessible label in both states, so English
  "on" is also wrong when it's off; zh-CN now says "启用 {{name}}".
- FlatHandles.tsx passes "Ctrl" / "⌘" with no "+" into `flatHandles.size`; zh-CN adds the "+"
  in the string.
- store.ts strips the trailing "…" when building `store.queued`, so translations can't rely on it.

## QA

- Spray maker › layers: `spray:aa` "汉字 Aa" → "汉字": the text layer's glyph sample wrapped in its
  28 px box and was cut (tools visual QA, I18N-QA-tools.md).

## Delta review (480 keys added or reworded after the main round)

Inputs: A (11 findings) and B (10); 7 keys overlapped. **Applied: 14 of 15 unique keys**,
rejected 1.

- High first: JB_KOS → “已被列为格杀勿论” (both; B high).
- community risk.question / trust.settingsRisky.note → 做的不只是自己的玩法 (A's “作用于”, B's shorter
  clause); risk.questionDiffers (A); trust.content.note 贴图 → 纹理 (B's punctuation).
- JB_TOSS_START / JB_TOSS_WIN Deagle → 沙鹰 (B); JB_WARDAY, JB_HIDE_SEEK (B's wording, A's “搜”),
  rules filter_other “比如：”, studio duplicateNodes_other (A), tables.cell.notYesNo (B), node
  game~amx_command.risk command names back to slap/slay/kick/say (A).
- JB_SPECIAL_LATE: A's “牢门已经开了” rejected as written: the plugin also refuses when a special
  day is already running (gm_jail.sma), so it now says “现在不能开特殊日：只能在牢门打开前开始。”
- Rejected: B studio examples.quest.name “任务发布者”: the other five example names (Infection,
  Gun Game Lite, Juggernaut…) stay English in zh-CN; kept consistent.
- Cross-language: JB_SIMON_START now addresses everyone (大家都原地别动); other JB_SIMON_* lines are
  imperatives with no singular/plural issue; JB_SIMON_LAST_STAND already right. kits.marks is 标记
  (the marker noun) already.

Patterns swept: 被 + 格杀勿论 (no other case; JB_HNSDAY's 被找到的 is fine), 贴图 for textures (none
left: 光照贴图 = lightmap and sprite strings are right), Latin Deagle (none left), 全副武装 (none).
