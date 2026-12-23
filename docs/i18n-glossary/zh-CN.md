# Simplified Chinese (zh-CN) glossary

AMX Mod X code: `cn`. Readers: Chinese CS 1.6 / CZ players (网吧 generation, 5E/完美 old-timers,
private-server hosts). Write what they say in game and on forums, not textbook Chinese.

## Tone and typography

- Address the user as **你** (never 您). Short, plain, friendly; a button is a verb, 2-4 characters
  when possible (保存, 取消, 开始游戏).
- Full-width punctuation in Chinese text: ，。：；？！（）“”、. Lists use 、 between short items
  (`common:listSep` is "、", `listLastSep` is "和"). `sentenceSep` is "。".
- Put a half-width space between Chinese and Latin words or numbers (`在 de_dust2 上`, `5 分钟`,
  `Loner-Strike 已更新`), but not next to full-width punctuation. Placeholders follow the same
  rule (`{{n}} 个机器人`).
- Busy labels end with "…" (保存中…). Where the code adds "…" itself (match `busy.*`), don't.
- No plural forms: write `_other` only (and `_ordinal_other`). Measure words: 个 (bots, players,
  files), 张 (maps), 局 (rounds/matches), 条 (lines, messages), 首 (tracks).
- Ordinals: 第 {{count}} (第 3 波).
- Names stay as they are: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver,
  AMX Mod X, ReGameDLL, GameBanana, Discord, map names, console commands, cvars, file names.
- In game: a CJK character is 3 bytes in UTF-8; chat lines stop at ~190 bytes (~55 characters).

## CS gameplay

| English | 中文 | Notes |
|---|---|---|
| round | 回合 / 局 | 回合 in settings; 局 in counts (“第 5 局”) and casual lines |
| match | 比赛 | a single game; Match mode = 比赛模式 |
| map | 地图 | map names untranslated |
| mode / game mode | 模式 / 游戏模式 | |
| bot | 机器人 | players also say 电脑/BOT; the app uses 机器人 |
| bot style | 机器人风格 | |
| difficulty | 难度 | Easy 简单, Normal 普通, Hard 困难, Expert 专家 |
| Terrorists / T | 恐怖分子 / T（匪） | official CS name; short form T |
| Counter-Terrorists / CT | 反恐精英 / CT（警） | official CS name; short form CT |
| team | 队伍 / 阵营 | 阵营 for T/CT sides |
| side | 阵营 / 边 | “选边” = pick a side |
| bomb | C4 / 炸弹 | C4 in casual text |
| plant | 下包 | |
| defuse | 拆包 | 拆弹 in formal sentences |
| bomb site | 包点 | A 点 / B 点 |
| hostage | 人质 | |
| frag / kill | 击杀 | “杀了”, “人头” in casual chat |
| death | 死亡 | |
| headshot | 爆头 | |
| spawn / respawn | 出生 / 复活 | spawn point 出生点; spawn protection 出生保护 |
| buy / buy time | 购买 / 购买时间 | buy menu 购买菜单 |
| money | 金钱 | $16,000 kept |
| freeze time | 冻结时间 | |
| round time / time limit | 回合时间 / 时间限制 | |
| friendly fire | 友军伤害 | “队友伤害” is also understood |
| knife | 刀 | knife round 刀局; knife arena 刀战 |
| AWP | AWP / 大狙 | AWP in names and weapon lists |
| Scout | 鸟狙 | Scoutz & Knivez kept as mode name |
| Deagle / Desert Eagle | 沙鹰 | game shows Desert Eagle |
| HE grenade / flashbang / smoke | 手雷 / 闪光弹 / 烟雾弹 | |
| Kevlar | 防弹衣 | Kevlar + helmet 防弹衣 + 头盔 |
| primary weapons | 主武器 | |
| bunnyhop / bhop | 连跳 | |
| camp | 蹲点 | |
| rush | 冲 / rush | “rush b” kept as typed |
| eco | ECO / 经济局 | |
| clutch | 残局 | |
| spray (logo) | 喷漆 | spraying bullets: 扫射 |
| warmup | 热身 | |
| half-time / overtime | 半场 / 加时 | |
| ready | 准备 | `/ready` kept |
| pause / tactical pause | 暂停 / 战术暂停 | |
| scrim | 约战 | |
| draw | 平局 | |
| scoreboard | 计分板 | |
| spectate / spectators | 观战 / 观察者 | |
| ping | 延迟 / ping | |
| AFK | 挂机 | |
| lobby | 房间里的人 / 对局 | the players on a server |
| regular (player) | 常客 | |
| teabagging | 蹲尸 | |
| tilt | 上头 | playing worse after a bad run |
| hacker / cheater | 挂 / 开挂的 | closet 暗挂, rage 暴力挂; aimbot 自瞄, wallhack 透视 |
| God mode | 无敌模式 | |
| noclip | 穿墙（noclip） | |
| callouts | 报点 | |
| rock the vote / rtv | 投票换图（rtv） | rtm 投票换模式 |
| nominate | 提名 | |
| map vote | 地图投票 | |
| next map | 下一张地图 | |
| map restart | 重启地图 | |
| zombie modes | 僵尸模式 | Zombie Plague kept |
| demo | 录像 | the Demos tool too; record demos 录制录像 |

## The app

| English | 中文 | Notes |
|---|---|---|
| Play (page / button) | 开始游戏 / 开始 | sidebar: 开始游戏 |
| Rules (page) | 规则 | match settings |
| Fun & effects | 娱乐和特效 | sidebar: 娱乐 |
| Add-ons | 扩展 | extras on top of any mode |
| Mods (page) | 模组 | anything installed: modes + add-ons |
| plugin (AMXX) | 插件 | |
| Get more | 获取更多 | |
| Community | 社区 | |
| Moderation | 管理 | reports, bans, mutes |
| Players | 玩家 | |
| Admins | 管理员 | |
| Servers / server | 服务器 | |
| dedicated server | 独立服务器 | |
| host / hosting | 开服 / 主持 | “你开的游戏” = a game you host |
| machine (rented Linux) | 机器 | |
| setup / set it up | 安装 / 设置好 | Run full setup = 运行完整安装 |
| Repair | 修复 | |
| settings | 设置 | |
| preset | 预设 | |
| rotation | 地图轮换 | Rotation & extras = 轮换和额外 |
| Tools | 工具 | |
| editor / map editor | 编辑器 / 地图编辑器 | |
| Game Mode Studio / Studio | 游戏模式工作室 / 工作室 | Creature Studio 生物工作室, Plugin Studio 插件工作室 (2026-12-03) |
| Game Mode Menu | 模式菜单 | F3 |
| Quick bar | 快捷栏 | |
| nav (file) | 导航文件（.nav） | |
| learn a map | 学习地图 | bots build the .nav |
| waypoint | 路点 | |
| sprite | 贴图（sprite） | |
| skin / player model | 皮肤 / 人物模型 | |
| texture pack | 材质包 | |
| sound pack | 音效包 | |
| round-end music | 回合结束音乐 | |
| track | 曲目 | |
| backup / restore | 备份 / 恢复 | |
| defaults | 默认 | |
| kick / ban / mute | 踢出 / 封禁 / 禁言 | |
| slay / slap / freeze | 处死 / 掌掴 / 冻结 | |
| role: Owner, Admin, Moderator, VIP | 服主、管理员、协管、VIP | |
| phone panel | 手机面板 | |
| sign out (phones) | 退出登录 | |
| update | 更新 | |
| personality | 个性 | |
| AI Conversation (was "Smarter chat") | AI 对话 | longer: “AI 驱动的对话” |
| AI & voice (server tab) | AI 和语音 | |
| model (AI) | 模型 | |
| AI agent | AI 智能体 | |
| token | 令牌 | |
| port / router / firewall | 端口 / 路由器 / 防火墙 | |
| relay | 中继 | |
| invite | 邀请 | |
| player slots | 玩家位 | |
| Save / Cancel / Close / Back | 保存 / 取消 / 关闭 / 返回 | |
| Undo / Redo | 撤销 / 重做 | |
| Try again | 重试 | |
| Remove / Delete | 移除 / 删除 | 移除 keeps files elsewhere; 删除 deletes |
| Install / Reinstall | 安装 / 重新安装 | |
| Show / Sort | 显示 / 排序 | |
| Search | 搜索 | |
| Copy | 复制 | |
| Loading… / Saving… / Working… | 加载中… / 保存中… / 处理中… | |

## Mode names

Classic 经典 · Deathmatch 死亡竞赛 · Free for all 个人混战 · Jailbreak 越狱 · Surf 冲浪 ·
Racing 竞速 · Fun 娱乐 · Last Stand 坚守到底 · Battle Royale 大逃杀 (Duos 双人, Squads 四人小队) ·
Match (5v5) 比赛（5v5） · Knife arena 刀战 · Grenade War 手雷大战 · Quake sounds Quake 音效 ·
Hide and Seek 躲猫猫 · Pistols Only 只用手枪 · Deagle Only 只用沙鹰 · AWP Only 只用 AWP · Kreedz (climb) Kreedz（攀岩） ·
kept in English: Scoutz & Knivez, Zombie Plague (Advanced), Zombie Escape, Gun Game, Deathrun, Base Builder, Paintball,
SoccerJam, SuperHero, Warcraft 3, Nemesis, Survivor, Chameleon.

## Bot styles (games:botStyle)

Original 原版 · Newbie lobby 新手房 · Pub server 路人服 · Mixed lobby 混合房间 · LAN party 网吧开黑 ·
Matchmaking 天梯匹配 · Old-timers 老玩家 · Veterans 老兵 · Locked in 全神贯注 · Gods 神仙 · Hackers 外挂

## Option labels quoted in notes (keep identical wherever they appear)

bot_quota_mode: Fixed 固定 · Fill server 填满服务器 · Per human 每个真人 ·
bot_chatter: Minimal 精简 · Radio 无线电 · None 无 · Remove 移除 ·
gm_moderotate: Players vote 玩家投票 · Next on the list 列表下一个 · Random from the list 列表随机 ·
gm_mood: Toxic 暴躁 · Friendly 友好 · personality Plain 平淡 (Mild 温和, Normal 正常, Strong 强烈,
Exaggerated 夸张) · "Bots can be rude" 机器人可以粗鲁 · "Spawn protection" 出生保护 ·
gm_botchat_obey: Their own way 各随己意 · Mostly 大多会 · Always 总是 ·
gm_hack_level: Closet 暗挂 · Mixed 混合 · Rage 暴力 · Random (spawns) 随机 ·
"Welcome screen" 欢迎界面 · "Bots answer you" 机器人回应你

## Page and game labels

Health tab 运行状况 · Overview 概览 · Shared control 共享控制 · Who can join 谁能加入 ·
Backups & defaults 备份和默认 · My library 我的库 · Find servers 查找服务器 (the game's Find
Servers window too) · LAN tab 局域网 · New Game menu 新游戏 · Menu paths: “设置 > 帮助” style.

## Servers, sharing and moderation (added with servers/sharing/moderation/admins/webStatus/hltv)

Owner (of a server) 服主 · Admin 管理员 · Moderator 协管 · helper 帮手 · Shared control 共享控制 ·
invite 邀请 (cancel an invite 作废邀请) · take away access 取消权限 · activity log 活动记录 ·
"What people changed" 大家改了什么 · Join password 加入密码 · console password / RCON 控制台密码 / RCON ·
start options 启动参数 · player slots 玩家位 · reserved slot 保留位 · listed / unlisted 公开列出 / 未列出 ·
"This network / Anyone with the address / Listed on Steam" 本网络 / 有地址的人 / 在 Steam 上列出 ·
public address 公网地址 · Wipe and rebuild 清空并重建 · Reinstall 重新安装 · bot brain 机器人大脑 ·
Valve's server files Valve 的服务器文件 · tick rate Tick 率 · crash 崩溃 · uptime 已运行 · daily restart 每日重启 ·
fast downloads 快速下载 · mirror 镜像 · webhook Webhook · service (on the machine) 服务 · tunnel 隧道 ·
token (Cloudflare) 令牌 · provider 服务商 · SSH key / private key / public key SSH 密钥 / 私钥 / 公钥 ·
fingerprint 指纹 · main rotation 主轮换 · own list 自己的列表 · Random order 随机顺序 · chat messages 聊天消息 ·
prefix 前缀 · fill-ins 插入项 · away (AFK) players 挂机玩家 · ping limit 延迟上限 · join messages 进出提示 ·
vote kick / vote ban 投票踢人 / 投票封禁 · "When it empties" 空服时 · report 举报 · chat log 聊天记录 ·
mute / gag 禁言 / 禁麦 (chat 打字, voice 语音) · swear filter 脏话过滤 · Star it out 打星号 · lift a ban 解除封禁 /
unban 解封 · for good 永久 · stats & ranks 统计和排名 · team kills 误杀队友 · player history 玩家记录 ·
claim (a server) 认领 · Discord moderators 版主 · supporter 支持者 · link code 关联验证码 · VIP perks VIP 特权 ·
abilities 能力 · spawn gear 出生装备 · defuse kit 拆弹器 · grappling hook 钩锁 · double jump 二段跳 ·
save and teleport 存点和传送 · donate link 捐助链接 · HLTV broadcast 直播 · delay 延迟 · spectator password 观战密码 ·
record demos 录制录像 · automatic camera 自动导播镜头 · Favorites / History / Internet (Find servers tabs) 收藏 / 历史 / 互联网.
Cloudflare and provider console names (published application, public hostname, Zero Trust, security list,
Networking, Firewalls) stay in English, since they are often shown untranslated.

## Backend messages and the map editor (added with server)

"Couldn't X ({{reason}})" 无法 X（{{reason}}） · hidden server 隐藏服务器 · catalog 目录 · install record 安装记录 ·
setup (the installer) 安装程序 · mode map kit 模式地图套件 · knowledge (map knowledge) 地图知识 · nav fixer 导航修复器 ·
place name 地点名 · area (nav) 区域 · simulation 模拟 · recorder 记录器 · report 报告 · hints 提示 · overview (map) 俯视图 ·
remix 改编 · editable source 可编辑源文件 · package 包 · creation 作品 · creature 生物 · kinds of people 玩家类型 ·
graph (Studio) 节点图 · data table 数据表 · enum 枚举 · Timeline 时间轴 · Tick kept · Update (pin) 更新 · claim token 认领令牌 ·
CrossOver bottle CrossOver 容器（bottle） · "Applications" folder “应用程序” · checksum 校验和 · manifest 清单 ·
Map editor: brush 笔刷 · face 面 · entity 实体 · classname kept · texture 纹理 (sprite stays sprite) · WAD kept ·
prefab 预制件 · visgroup 可见组 · grid 网格 · vertex/corner 顶点 · shear 切变 · extrude 拉出 · hollow 镂空 ·
carve 切割 · cylinder/cone/sphere/arch/ring/tube/spike 圆柱/圆锥/球体/拱/圆环/管子/尖锥 · component 组件 ·
"Line {{line}}:" 第 {{line}} 行： · "expected X" 应为 X. `{{what}}` nouns (caps.what.*, tools.editor.what.*) sit
directly against Chinese, without spaces (“这个{{what}}太大了”).

## Map editor (added with editor)

pick / what's picked 选中 / 所选 · frame (camera) 聚焦 · pane 窗格 · dock / float 停靠 / 浮动 · flat views 平面视图 ·
Top / Front / Side 顶视图 / 前视图 / 侧视图 · Inspect(or) 检查器 · Outline 大纲 · Content browser / drawer 内容浏览器 / 内容抽屉 ·
Mine (own files) “我的” · Budget 预算 · precache 预缓存 · Checks 检查 (Problem 问题 · Warning 警告 · Note 提示) ·
point entity / brush entity / world brush 点实体 / 笔刷实体 / 世界笔刷 · key / value (entity) 键 / 值 · raw keys 原始键 ·
set off (trigger) 触发 (Sets off 触发目标 · Set off by 触发来源) · I/O 谁触发谁 · broken link 断开的连接 · compile 编译 ·
Playtest 试玩 · Publish 发布 · teach bots the map 让机器人学习地图 · leak / leak line 漏洞 / 漏洞线 · pointfile kept ·
cordon 隔离区 · seal 封口 (sky 天空 / black 黑色) · Clip tool / cut 裁剪 (carve stays 切割) · Hollow 镂空 · Merge 合并 ·
Tie to entity 绑定到实体 · Move to world 移到世界 · Group / Ungroup 编组 / 取消编组 · Isolate 单独显示 · Transform 变换 ·
snap 吸附 · texture lock / scale lock 纹理锁定 / 缩放锁定 · pick up (texture) 吸取 · paint (texture) 涂 / 涂刷 ·
texture shift / scale / turn 偏移 / 缩放 / 旋转 · across / down (texture axes) 横向 / 纵向 · justify / fit 对齐 / 适配 ·
roll / pitch / yaw 滚转 / 俯仰 / 偏航 · Paste special 特殊粘贴 · Duplicate 复制一份 · mode kit 模式套件 · marker 标记 ·
key set (shortcuts) 按键方案 · tools: Select 选择 · Move 移动 · Rotate 旋转 · Scale 缩放 · Vertex 顶点 · Box 方块 · Clip 裁剪 ·
Entity 实体 · Texture 纹理 · Measure 测量 · Hint 提示 · shapes: wedge 楔形 · torus 圆环 · pick modes (Hammer Groups/Objects/Solids)
选组 / 选对象 / 选笔刷 · render modes: Textured 纹理 · Flat 纯色 · Wireframe 线框 · Collision 碰撞 · illusionary kept.

## Tools, Game Mode Studio, viewer (added with tools/toolsCommon/studio/panels/viewer)

Tool names: Map editor 地图编辑器 · Game Mode Studio 游戏模式工作室 · Creature Studio 生物工作室 · Plugin Studio 插件工作室 · Map doctor 地图诊断 ·
Map simulator 地图模拟器 · Nav fixer 导航修复器 · Callouts 报点 · Radar maker 雷达图制作 · Crosshair & config 准星和配置 ·
Bot people 机器人玩家 · Spray maker 喷漆制作 · Map viewer 地图查看器 · Replay 回放 · Demos 录像 · Textures & models 纹理和模型.
Tools groups (renamed in 1.2, the new ones not translated yet): Studios · Test & fix · Map extras · Watch · Customize · Share 分享 · "On the computer only" 仅限电脑.
Shared tool parts: History & restore 历史和恢复 · version 版本 · Loner-Strike's default Loner-Strike 的默认 · original 原始 ·
focus mode 专注模式 · Go to 转到 · spot 位置 · bookmark / view 书签 / 视角 · frame (camera, verb) 聚焦 · sprite kept (sprite frame 帧) ·
recording (Replay) 录像 · bot thoughts / trace 机器人思路 / 思路记录 · camera Orbit / Fly / Top-down 环绕 / 飞行 / 俯视 ·
game units 单位 · hp HP · heat map 热力图 · Layers 图层 · island (nav) 孤岛 · one-way link 单向连接 · hiding spot 藏身点 ·
cover 掩护 · wallbangs 穿墙点 · corners 拐角 · "angles they watch" 盯守的角度 · Look (viewer tab) 画面 ·
map hints 地图提示: camp spot 蹲点位 · sniper spot 狙击位 · hold point 防守点 · button 按钮 · jump 跳跃 · duck 下蹲 ·
avoid zone 回避区 · preferred route 偏好路线 · waypoints 路点 (program names and extensions kept).
Shortcut sheet: "B + click" B + 点击 · right-drag 右键拖动 · tap 轻按 · Mod kept.
Studio (Blueprint terms, as the Chinese Unreal community says them): node 节点 · pin 引脚 · wire 连线 · flow 执行流
(flow pins 执行引脚) · Event Graph 事件图表 · Function 函数 · Pure Function 纯函数 · Macro 宏 · Custom Event 自定义事件 ·
variable / local variable 变量 / 局部变量 · struct 结构体 · enum 枚举 · array 数组 · map (collection) 映射 · data table 数据表 ·
Timeline 时间轴 · key (Timeline) 关键帧 · track 轨道 · tangent 切线 · Ease In/Out 缓入/缓出 · Promote to Variable 提升为变量 ·
Collapse to Function/Macro 折叠为函数/宏 · Context Sensitive 情境关联 · reroute point 转向点 · comment 注释 · snippet 片段 ·
My library / Starter library 我的库 / 入门库 · My mode 我的模式 · Details 详情 · map marker 地图标记 · map kit 地图套件 ·
map advice 地图建议 · setting (host-changeable) 设置项 · scope 作用域 · Quick check / Full check 快速检查 / 完整检查 ·
Compile 编译 · Test run 测试运行 · Playtest 试玩 · Install 安装 · breakpoint 断点 · debugger 调试器 · Make it mine 归我所有 ·
cast 类型转换 · component 组件 · creature 生物 · Requirements 依赖. Node titles are translated
(studio/nodes.json; the catalog shows them once that file exists), short, and quoted “…” when named in running text; pin and
choice labels named in help text are written as translated (“真”/“假”, “每次”, “然后”). Example mode names are translated
(Infection 感染 · Rifle Reward 步枪奖励 · Last Stand 坚守到底 · Battle Royale 大逃杀 · Gun Game Lite Gun Game 简化版 ·
King of the Hill 山丘之王 · One in the Chamber 一发入魂 · Juggernaut 主宰者 · The Quest Giver 任务发布者); variable and
function names inside the example graphs (Infection Started, Infect) are graph data and stay as written.

### Studio node titles and pins (added with studio/nodes.json)

Style: events are a short statement (Round Started 回合开始 · Player Killed 玩家被击杀 · Player Spawned 玩家出生 · Bomb Planted
C4 已安放 · Wave Started 波次开始); actions a verb (Set X 设置X · Give X 给予X · Spawn X 生成X / 刷出生物 · Remove X 移除X ·
Find X 查找X · Create X 创建X); getters a noun (Health Of 玩家生命值 · Team Of 玩家队伍 · Money Of 玩家金钱); questions 是否…
(Is Alive 是否存活 · Is Bot 是否机器人 · Is Valid 是否有效). Blueprint nodes: Branch 分支 · Delay 延迟 · Repeat 重复 ·
Countdown 倒计时 · Sequence 序列 · Select 选择 · Compare 比较 · And / Or 与 / 或 · Not 非 · Math 数学运算 · Random Number 随机数 ·
Get / Set Variable 获取变量 / 设置变量 · Function 函数 · Call Function 调用函数 · For Each 遍历 (For Each Player 遍历玩家 ·
For Each Entity 遍历实体 · For Each Creature 遍历生物) · Get Transform 获取变换 · Make Color 创建颜色.
Pins: True / False 真 / 假 · Then 然后 · Each 每次 · Break 中断 · Index 索引 · Found 找到 · None 无 · Done 完成 · Result 结果 ·
Value 值 · Spawned / Failed 已生成 / 失败 · Success 成功 · Failure reason 失败原因 · At entity / At position 位于实体 / 位于坐标 ·
Who 谁 · Only these 只限这些 · Velocity / Speed 速度 · Scale 缩放 · Hit Position 命中位置. Stock help phrases: "Runs this node."
运行这个节点。 · "Goes on when it's done." 完成后继续。 · "Leave it empty to use the setting." 留空则使用节点设置。 ·
"A wire into the pin of the same name is used instead." 若同名引脚接了连线，则改用连线的值。 · "Needs a wire." 必须接连线。 ·
"Pick one: a, b." 从中选一个：a；b。 · "<Label>: a number / yes or no / an entity (a thing in the map)" {L}：数字 / 是或否 /
实体（地图里的物体）. Component and mode words: capture point 占领据点 · safe zone / shrinking zone 安全区 / 缩圈区 ·
loot container 物资箱 · wave spawner 波次刷怪点 · extraction point 撤离点 · knocked down 倒地 / 被击倒 · bleed out 失血死亡 ·
Get Up 救起 · perk 技能 · modifier 倍率 · interactable 可互动物 · projectile 投射物 · turret (kit) 炮塔（套件） · round table 回合表 ·
Unreal names in help (Spawn Collision Handling, Always Spawn...) stay English in parentheses.
Part 2 (ids 222-442): Sequence 序列 · Do Once 执行一次 · Do N 执行 N 次 · Gate 门 · Flip Flop kept · For Loop / For Loop with Break /
While Loop For 循环 / 带中断的 For 循环 / While 循环 · Switch on Number / Text / Enum 按数字切换 / 按文本切换 / 按枚举切换 · Is Valid?
是否有效？ · Retriggerable Delay 可重触发延迟 · Set Timer by Function / Event 按函数设置计时器 / 按事件设置计时器 · Clear Timer 清除计时器 ·
Function Entry / Return Node / Call / Call Pure 函数入口 / 返回节点 / 调用 / 调用纯函数 · Macro Entry / Exit 宏入口 / 宏出口 · Print String
打印字符串 · Equal 等于 · Clamp 限制范围 · Lerp, Alpha kept · Timeline 时间轴 · Update 更新 · Make Vector 创建向量 · casting (As Player…) 类型转换
(As Player 转换为玩家) · Bots: X 机器人：X · Creature X 生物X (Creature Go To 生物前往) · Objective Marker 目标标记 · Mute Voice / Gag
Chat 语音禁言 / 打字禁言 · Get Row / Get Cell / Find Rows 获取行 / 获取单元格 / 查找行 · Saved Value 存档数值 · personality influence 个性影响 ·
tier 阶. Pins: Completed / Finished 已完成 · Loop Body 循环体 · Item (array) 项 · Holds 容纳 · Default 默认 · Cases 分支值 · Selection 选择项 ·
First / Last (For Loop) 起始 / 结束 · Is Valid / Is Not Valid 有效 / 无效. Part 3 titles named in part 2 help: Play Sound 2D 播放 2D 声音 ·
Play Sound at Location 在位置播放声音 · Color 颜色 · Make Color 创建颜色.
Part 3 (ids 443-662): Break X 拆分X (Break Vector 拆分向量 · Break Struct 拆分结构体 · Break Color 拆分颜色) · Make Struct / Array
创建结构体 / 创建数组 · Map Add/Find/Keys… (collection) 映射添加 / 映射查找 / 映射键 · Reroute 转向点 · As NPC / As Trigger Volume 转换为 NPC /
转换为触发体积 · trigger volume 触发体积 (Begin / End Overlap 开始重叠 / 结束重叠) · cooldown 冷却 (Is Ready 是否就绪) · Local offset 本地偏移 ·
view model 视图模型 · handle 句柄 · channel (sound) 声道 · Volume (sound) 音量 · Pitch (sound) 音调, (angle) 俯仰 · Yaw 偏航 · Roll 滚转 ·
render mode / effect 渲染模式 / 渲染效果 · solid / pass-through 实心 / 可穿过 · attachment (model) 附着点 · bone 骨骼 · decal 贴花 ·
On Tick 每 Tick · Multi Gate 多路门 · Map Range 映射范围 · Nearly Equal 近似相等 · Dot / Cross Product 点积 / 叉积 · Lerp Vector 向量 Lerp ·
radio lines in plain Chinese (Go go go! 冲冲冲！ · Fire in the hole! 小心手雷！); Half-Life soundtrack track names kept. Box, players only
方块，只挡玩家 (spawn collision); Box (volume shape) 盒子.

## Community, Creature Studio, spray maker, bot people (added with community/creatures/spray/people)

Community: creation 作品 · Browse / Installed / Publish / Yours 浏览 / 已安装 / 发布 / 我的 · Try it 试试 · Get / Get everything
获取 / 全部获取 · publish 发布 · package 包 (Make the package 打包) · list / unlist / list again 上架 / 下架 / 重新上架 ·
entry 条目 · remix 改编 · prefab 预制件 · credits / permissions 署名 / 许可 · cover card 封面卡片 · badges 徽章: Works with bots
支持机器人 · Checked with bots 机器人实测通过 · Featured 精选 · Made with Loner-Strike 用 Loner-Strike 制作 · Must fix 必须修复 ·
Worth a look 值得一看 · Update available 有更新 · the Loner-Strike list Loner-Strike 列表 · moderator (Loner-Strike team) 审核员 ·
bot nav 机器人导航 · bot map knowledge 机器人地图知识 · radar picture 雷达图 · next map change 下次换图 · ported 移植 · maker 作者 ·
GameBanana UI words (Technical, Tags, Custom Tag, Authors, Credits, Prefabs, Skins) stay English.
Creature Studio: type 类型 · built in 内置 · template 模板 · wave 波 / 波次 (第 3 波) · mix / weight 配比 / 权重 · lineup 波次表 ·
boss Boss · pack round 群袭波 · tier 阶 (2 阶) · enrage(d) 狂暴 · aggression 攻击性 · Hunt / Guard / Patrol / Wander / Stand still /
Keep away 追杀 / 守卫 / 巡逻 / 游荡 / 原地不动 / 保持距离 · home / home range 原位 / 活动范围 · flee point 逃跑点 · stand-in 替身 ·
tint 着色 · wave spawner 波次刷怪点 · spawn (verb) 刷出 · health 生命值 · Half-Life creatures: headcrab 猎头蟹 · garg 加刚图亚 ·
gonarch 猎头蟹母 · vortigaunt 弗地冈人 · houndeye/hound 猎犬眼 · snark 蛇鲨 · templates: Zombie 僵尸 · Runner 疾跑者 · Brute 蛮兵 ·
Spitter 喷吐者 · Assassin 刺客 · Soldier 士兵 · Turret 炮塔.
Spray maker: design 设计 · layer 图层 · sticker 贴纸 · canvas 画布 · template 模板 · lettering 文字样式 · words 文字 ·
one color / full color 单色 / 全彩 · snap 吸附 · read-only 只读 · YOUR TAG 你的 ID · opacity 不透明度 · Install for 安装到.
Bot people: kind of people 玩家类型 · trait 特征 · value 值 · fixed / random 固定 / 随机 · weight 权重 · regular 常客 ·
Never together 互斥特征 · Fresh name 换新名字 · play styles: Rusher Rush 型 · Roamer 游走型 · Lurker 偷人型 · Careful 谨慎型 ·
Camper 蹲点型 · Knifer 刀狂 · Nade thrower 雷王 · Ex-clan pro 前战队高手 · tilty 易上头 · chill 淡定 · troll 喷子 · spammer 刷屏.

## Map tools, crosshair, plugins, demos (added with navfix/playercfg/plugins/doctor/health/assets/callouts/overview/demos)

Nav fixer: link 连接 (Unlink 断开连接) · both ways / one way 双向 / 单向 · drop 落差 · reach check 可达检查 ·
Draw area 画区域 · Snap to floor 贴到地面 · Split 拆分 · Start over 重新开始 · attributes Crouch 下蹲 · Jump 跳跃 ·
Precise 精确 · No jump 禁止跳 · Can't get there / Can't get back 到不了 / 回不去. Callouts: brush 画笔 ·
Pick / Paint / Erase 选择 / 涂刷 / 擦除 · floor (story) 楼层 · radio voice line 无线电语音 · the usual callouts 常用报点.
Map doctor: Fix all safe 一键安全修复 · safe fix 安全修复 · download list (.res) 下载列表 · Teach bots this map
让机器人学习这张地图 · checkerboard 棋盘格 · Needs a look / Worth a look 需要关注 / 值得一看.
Map simulator: simulation 模拟 · hidden server 隐藏服务器 · bot-minute 机器人分钟 · fights 交火 · fall 摔落 ·
stuck 卡住 · Deaths to the map 被地图杀死 · Map used 地图利用率 · choke point 咽喉要道 · median 中位数.
Radar maker: overview 俯视图 (not “雷达”, except “俯视图（雷达）”) · roof 屋顶 · buy zone 购买区 ·
hostage rescue 人质救援点 · VIP escape VIP 逃脱点 · Put (it) back 还原 · styles Game / Clean / Simple 游戏 / 清晰 / 简单.
Textures & models: decal 贴花 · skin 皮肤 · look (a skin) 外观 · part (body group) 部件 · bones 骨骼 · props 道具 ·
see-through where it's blue 蓝色部分透明 · Inside maps 地图内置.
Crosshair & config: crosshair 准星 · opens up (dynamic) 扩散 · builder 生成器 · Take out 移除 · Put back 还原 ·
sensitivity / zoomed sensitivity 灵敏度 / 开镜灵敏度 · raw mouse input 原始鼠标输入 · fast weapon switch 快速切枪 ·
AWP quick switch AWP 快切 · walk quietly 静步 · quick menu (F4) 快捷菜单 · net graph, rate, cvars kept.
Plugin Studio: My plugins 我的插件 · Try it in my game 在游戏里试试 · compile 编译 · compiler output 编译输出 ·
game log 游戏日志 · include file include 文件 · native / forward / stock kept · deprecated 已弃用 · debug mode 调试模式.
Demos: Watch 观看 · Cut short 未录完 · Recorded in game 游戏中录制.

## In game (added with loner_cn.txt)

Chat tags: Server 服务器 · Game Mode 游戏模式 · Match 比赛 · Host 房主 · Report 举报 · Squads 小队. On / Off 开 / 关 ·
Game Mode Menu 模式菜单 · Quick actions (F4) 快捷操作 · Player tools 玩家工具 · Admin tools 管理工具 · bot navigation 机器人导航 ·
save a spot / teleport 存点 / 传送 · peaceful bots 和平机器人 · gl hf / LIVE / MR15 kept. Race: lap 圈 · checkpoint 检查点 ·
place 第 %d 名. Jailbreak 越狱: warden 狱长 · prisoner 囚犯 · guard 狱警 · rebel 叛乱者 · freeday 自由日 · freekill 乱杀 ·
last request 最后请求（LR） · cells 牢房 / 牢门 · the ring 擂台 · duel 决斗 · kill on sight 格杀勿论 · out 出局 · warning 警告 · Simon Says 西蒙说 · red light, green light 红灯绿灯 · hide and seek 捉迷藏 · warday 战争日 · special day 特殊日 · duels 轮流开枪 / 扔枪 / 不开镜 / 躲避球（HE） / 俄罗斯轮盘 / 赛跑 · control room 控制室 · vent 通风口 · restricted area 禁区. Last Stand 坚守到底: wave 第 %d 波 · armory 军械库 ·
barricade 路障 · down / out 倒地 / 出局 · revive 救起 · overrun 失守 · Double pay 双倍赏金 · One-hit kills 一击必杀 · Airstrike 空袭 ·
Full resupply 全员补给 · Sentry turret 哨戒炮塔 · Nightmare 噩梦 · shopkeeper 商人. Battle Royale 大逃杀: zone 安全区 / 圈 ·
loot up 搜刮 · crate 箱子 · supply drop 空投 · knocked down 击倒 · squad 小队 · Solo / Duos / Squads of 4 单人 / 双人 / 四人小队.
Components: point 据点 · extraction 撤离点 · meeting 会议 · voted out 被投出局 · perk 技能 (Tough 坚韧 · Quick hands 快手 ·
Double tap 双击 · Quick revive 快速复苏 · Light feet 轻盈步伐) · upgrade bench 升级台 · mystery box 神秘箱 · trap 陷阱 ·
rarity 普通 / 优秀 / 稀有 / 史诗 / 传说 (tags 普 优 稀 史 传) · bandage 绷带 · medkit 医疗包 · energy drink 能量饮料 ·
vest / helmet 防弹衣 / 头盔 · compass 北 东北 东 东南 南 西南 西 西北. Cheats: triggerbot 自动扳机 · spinbot 陀螺挂 ·
no recoil 无后座 · no spread 无扩散 · bhop script 连跳脚本 · backtrack 回溯（Backtrack）.

## Validation round (2026-12): settled terms

These came out of the two reviews and the node review; follow them everywhere (app, nodes, game).

- **Host (the person)** 房主 (“你（房主）”, “作为房主”, chat tag `GM_HOST`). 主机 only for a machine or a
  host name (“机器的公网 IP 地址或主机名”); shared web hosting is 虚拟主机（网站空间）.
- **Lost track of X** 获取不到X的进度了 (获取不到下载进度了 / 获取不到复制进度了). Never 跟丢 (that is for
  losing a person you follow).
- **Leave them** (discard unsaved changes) button 放弃修改; the question 放弃这些修改并…吗？ Leave (a
  page) stays 离开; Throw it away 丢弃; Close without saving 不保存直接关闭.
- **texture** 纹理 everywhere (editor, server budget, map viewer); 贴图 only for sprite (and 光照贴图 =
  lightmap). **snap** 吸附 (吸附到网格, Alt：不吸附); 对齐 = align/justify only.
- **remix** 改编 (改编自 X, X 的改编), never 重制. **Join password** 加入密码, never 进服密码. **tier** 阶
  (creatures and loot: 2 阶, 阶和狂暴, 只抽这一阶或更低的), never 阶级/等级/等阶.
- **Fit** (zoom the view) 适应窗口; texture Fit in the face sheet stays 适配. **Uses** (where a file
  is used) 使用位置. **Checked with bots** 实测通过. **bot thoughts** 机器人思路. **Replay** 回放.
- **overtime** 加时 only; adding map time (Add 10 minutes) is 延长 10 分钟 / 延长中….
- **Restart round / match** busy label 重开中… (重启 = game, server, app). **Start a mode vote**
  busy 发起中….
- “The game has X loaded”: 游戏当前已加载 X (not 正载入着).
- Bot people / people.ini 机器人玩家 (never 机器人人设). grappling hook 钩锁. boss Boss (never 首领). Battle
  Royale zone 安全区 / 圈 (never 毒圈); first shrink 首次缩圈. Deathrun trap bots 开陷阱 (they press
  the button). start options 启动参数. Jailbreak: 狱长 / 叛乱者 / 决斗 / 最后请求（LR）.
- Mute kinds 打字 / 语音 / 打字和语音. Stats columns 命中率 / 爆头率 (not Acc. / HS). Weapons on the
  Players page use the in-game names: 沙鹰, 双枪（Dual Elites）, 连喷（XM1014）, 手雷包.
- Inserted list names are quoted: 共享“{{label}}”列表.

Typography settled:

- Menu paths always in quotes with “>”: 在“工具 > 社区”中, 可在“视图 > 面板”重新打开. Not “›”, and no
  bare path between spaces. (External English UIs in hostingGuide keep their own text.)
- On/off commands: 游戏视图：开 / 关 (colon, no space between Chinese words). Example text: 例如：… /
  比如：….
- `{{game}}`, `{{mode}}`, `{{modes}}` always get a half-width space on both sides next to Chinese
  (从 {{game}} 移除, 玩 {{mode}}), like `{{map}}`.
- Lists inside Chinese parentheses use 、 (俯仰、偏航、滚转; 前、右、上); keep （X, Y, Z）.
- Full-width quotes in parse errors: 应为“{{expected}}”.
- Counts of hint marks take 点 (3 个跳跃点); grenades take 颗; broken links 处.

Studio nodes:

- “Do” on action pickers (door, flashlight, night vision, soundtrack, spectate, icon, radar) is
  操作; 运算 only on the math nodes' op.
- Titles kept distinct: Door 定时门 vs Gate 门 · Ping Ping 值 vs Delay 延迟 · Set Velocity 设置速度向量 vs
  Set Speed 设置速度 · Is Knocked Down 是否被击倒 vs Is Downed 是否倒地. Also Set Game Setting 修改游戏设置 ·
  Grenade Thrown 手雷已投出 · Reloaded 开始换弹 · Kill Feed 击杀提示行 · Freeze Time (question)
  是否在冻结时间 · setters start with 设置 (设置小队人数, 设置存活上限, 设置回合难度, 设置射速, 设置后坐力).
- Count outputs say they're counts (存活人数, 存活数, 炮塔数, 行数); yes/no outputs are not a bare 是
  (是该角色, 拥有). Extraction “Point” 撤离点 (据点 is the capture point). Open as a state: 开放
  (extraction), 营业 (shop). Spin 自旋 (Rotation 旋转). Trail's entity pin 对象.
- “At entity named” labels: 位于实体（名字） / 实体名 / 目标实体名 (not 名为此名的实体).
- Help text names pins and settings in quotes: “位于实体”, “个性影响”, “重伤时逃跑”.

Delta review (2026-12):

- **kill on sight** 格杀勿论 is a status, never a passive verb: “X 已被列为格杀勿论”, not “X 被格杀勿论”
  (that reads as “X was killed”).
- “does more than its own game” (community risk badges): 做的不只是自己的玩法.
- Deagle in game chat is 沙鹰 too (gun toss lines). AMX command names in node help stay Latin (slap、slay、
  kick、say). Simon Says addresses everyone: 大家都原地别动.

## Feature names (2026-12-03)

Follows docs/i18n-glossary/feature-names.md exactly; nothing is kept in Latin letters.

Game Mode Studio 游戏模式工作室 · Studio (short) 工作室 · Creature Studio 生物工作室 · Plugin Studio 插件工作室 ·
Game Mode Menu 模式菜单 · Tools 工具 · Map viewer 地图查看器 · Radar maker 雷达图制作 · Spray maker 喷漆制作 ·
Nav fixer 导航修复器 · Callouts 报点 · Crosshair & config 准星和配置 · Replay 回放 · Demo(s) 录像 (record 录制录像;
HLTV demo HLTV 录像; console commands viewdemo / record stay) · Timeline 时间轴 (node title “时间轴：{{name}}”) ·
Custom Event 自定义事件 · Community 社区 · Add-ons 扩展 · Presets 预设 · Kit 套件 (defuse kit 拆弹器) · Badges 徽章 ·
Beta vet (the CS beta era) 测试版老兵. Next to Chinese these take no space (“在游戏模式工作室里”).

Kept in English (real names or what the text points at): Loner-Strike, Counter-Strike, Condition Zero, Tour of Duty,
Steam, AMX Mod X, ReGameDLL, Ham Sandwich, GameBanana UI words (Technical, Tags, Custom Tag) and cloud consoles'
menu names, Unreal setting names in parentheses, Studio pins Alpha / Lerp / Min / Max / Delta and bitwise And / Or /
Xor / Not, Half-Life soundtrack titles, keyboard shortcuts (Mod+Z), Tick, the game's own English radio and error
lines quoted as they appear (“Counter-Terrorists win”, “Failed to contact game server”).

Mode names (game dictionary GM_MODE_NAME_*): 经典 · 死亡竞赛 · 个人混战 · Gun Game（团队 / 单人） · 比赛（5v5） · 刀战 ·
只用手枪 · 只用沙鹰 · 只用 AWP · 手雷大战 · 冲浪 · 躲猫猫 · Kreedz（攀岩） · 越狱 · 娱乐 · 竞速 · 坚守到底 · 大逃杀（：双人 /
：四人小队）. Kept: Gun Game, Zombie Plague (Advanced), Zombie Escape, Scoutz & Knivez, Warcraft 3, Paintball, Deathrun,
Base Builder, SoccerJam, SuperHero. Deathmatch, Surf, Jailbreak and Battle Royale use the names Chinese players already
use (死亡竞赛, 冲浪, 越狱, 大逃杀). Presets: 竞技 5v5 · 街机混战 · 狙击对决 · 月球刀战 · 僵尸之夜 · 冲浪时光 · 轻松练习.
Add-on Roll the Dice 掷骰子.

Bot orders (misc:botCommands.lines, team chat, what Chinese players type, short, B-site letters and “rush a” / “eco” as
typed): 去B · rush a · 分A · 全体中路 · 慢摸B · 假打B · 撤 · 看后路 · 跟我 · 补我枪 · 过来 · 在这等 · 算了 · eco · 强起 ·
起全甲 · 谁给我起把大狙 · 扔把AK给我 · 包给我 · 给我闪 · 闪A大 · 中路封烟 · 雷他们 · A大两个 · 中路有狙 · 全在B · 包在B ·
小道一个残血 · 下B · 这里下包 · 去拆包 · 包在哪 · 多少钱？ · 什么枪？ · 多少血？ · 杀了几个？ · 有甲吗？ · 还剩几个？ ·
人在哪？ · 你在哪？ · 谁有狙？ · 他们eco吗？ · 跳 · 狂蹲 · 往墙上喷漆.

Bot people archetypes are player-type nicknames as Chinese players say them (绕后老六, 墙角蹲坑王, 较真党, 逢人说挂,
怪网卡的, 暴躁毛子, 网吧常客, 奶爸玩家, 火星文小子…). Cheats: 透视 · 自瞄 · 自动扳机 · 陀螺挂 · 无后座 · 防闪 · 穿墙 · 连跳 ·
无扩散 · 回溯.

## 1.2 graduation batch (checks, drafts, quit guard)

Unsaved changes 未保存的更改 · Don't save 不保存 · Quit / Update / Restart without saving 不保存直接退出 / 更新 / 重启 ·
recovery copy 恢复副本 · draft 草稿 · Recover / Discard 恢复 / 丢弃 · Untitled 未命名 · orphaned (pin/setting) 已失效 ·
bad or repeated id id 无效或重复 · plain punctuation 常见标点 · hidden server 隐藏服务器 · stock maps 原版地图 ·
run-time error 运行时错误 · Plugin diag: tag 标签（tag） · deprecated 已弃用 · include 文件 · public / forward / native / const kept.
`{{what}}` words for Studio checks are bare nouns (函数、宏、结构体、自定义事件), glued before “{{name}}”.

## 2.0 terms

Settled by the zh-CN lead, 2026-12-21, from terms-2.0.md. Use these words everywhere (app, server.json, nodes,
loner_cn.txt, bot chat where it names them). Career and the parody names (career-names.md) stay in Latin letters,
with a half-width space next to Chinese (“开始一个新 Career”).

Career, the mode and its pages:
- Career → Career (name, never 生涯; a noun around it only where grammar needs one: Career 模式)
- Careers (list) → Career 列表 · New career → 新 Career (button 新建 Career); “your career” → 你的 Career
- Home (tab) → 首页 · The week / Week → 本周 (tab) / 周（第 {{n}} 周、下周）
- Locker room → 更衣室 (the clan's IRC chat; a name, keep it even though it is IRC)
- Team (tab) → 战队 · League → 联赛 · Web → 网页 (the in-app browser)
- Career settings → Career 设置
- Living world → 鲜活世界 (presets Focused / Lively / Full → 精简 / 热闹 / 完整) · Custom world → 自定义世界

Career concepts:
- clan → 战队 (what the 2000s Chinese scene said; never 公会/俱乐部) · clan tag → 战队标签 · clan fund → 战队基金
  (chip in 凑钱 / 出钱)
- player (a clan member) → 选手 / 队员 (玩家 stays for people in a game or on a server)
- night → 晚（今晚、那一晚、下一晚、第 3 晚; never 夜间） · match night → 联赛之夜 (league match 联赛) · cup match 杯赛
- rest night / free day → 休息之夜 / 空闲日
- Play it / Watch / Let bots play → 亲自上场 / 观战 / 交给机器人 (buttons 上场 / 观战 / 交给机器人)
- hidden server → 隐藏服务器 (shipped)
- Match simulation → 比赛模拟 (Quick / Light / Balanced / Full → 快速 / 轻度 / 均衡 / 完整)
- Tryouts → 试训 (sign someone 签下) · Transfers → 转会 · roster → 阵容 · roster lock → 阵容锁定
- ringer → 外援 (one night's stand-in) · bench → 替补 · the five / tonight's five → 首发五人 / 今晚首发
- Captain / Coach → 队长 / 教练 · caller / In-game leader (IGL) → 指挥 / 指挥（IGL）
- positions Entry, AWPer, Lurker, Support, Anchor → 突破手 / 狙击手 / 自由人 / 辅助 / 主防 (what Chinese casters say;
  the bot-people play style Lurker stays 偷人型)
- morale / form / nerve / tired → 士气 / 状态 / 心态 / 疲劳 (form on fire / steady / a bit cold → 手感火热 / 稳定 / 手有点冷)
- Played together (chemistry) → 共同出战（默契）; chemistry alone 默契
- Scrim reputation → 约战口碑 (scrim stays 约战, shipped)
- rival / Rival skill → 宿敌 / 对手强度 (Gentle / Normal / Steep → 温和 / 普通 / 强劲)
- Consequences → 失利代价 (Relaxed / Standard / Hardcore → 轻松 / 标准 / 硬核)
- Pace → 节奏 (Your own pace / Real time → 自己的节奏 / 实时)
- Open, Main, Premier, Invite → kept English (division names; league names built from them)
- playoffs / semifinal / final / table → 季后赛 / 半决赛 / 决赛 / 积分榜
- Weekend cup / Regional cups → 周末杯 / 地区杯 · World Cyber Gathering kept
- Hall of Fame / Legacy / finale → 名人堂 / 传承 / 终章
- Trophy cabinet / Scoreboards → 奖杯柜 / 计分板截图
- Gear → 外设 (CRT, mouse, headset: what Chinese players call their hardware) · Away → 缺席
- Make a player → 创建选手 (.lsplayer kept)
- Co-op / officer → 合作 / 战队管理 (Co-op mode 合作模式)

Practice, tactics, reviews:
- Practice → 练习 · Drills → 练习项目 (Grenades 道具 · Prefire 预瞄 · Retakes 回防 · Aim & DM warmup 瞄准和 DM 热身 ·
  Executes 战术执行)
- Dry run → 走位演练 · Practice match / sparring clan → 练习赛 / 陪练战队
- Lineup library / Jump throw key → 道具点位库 / 跳投键 (lineup = 道具点位)
- Tactics (tool) → 战术 · plan / Playbook / Saved throws → 方案 / 战术本 / 已存道具
- Plan trail → 路线指引
- Quick play → 快速游戏 · Match reviews / the coach → 比赛复盘 / 教练
- Quick bot test → 机器人快速测试 · test range → 靶场

Studios and creation (pattern of 生物工作室):
- Weapon Studio → 武器工作室 · Class Studio → 职业工作室 · Skin Studio → 皮肤工作室
- Weapons & items → 武器和道具 · base weapon → 基础武器 · class → 职业
- power / ability → 能力 / 技能 (an ability is a key that fires up to 4 powers: 一个技能最多触发 4 个能力)
- sticker / recolor → 贴纸 / 改色
- Mode balance / Bot people / Bot chat → 模式平衡 / 机器人玩家 (shipped) / 机器人聊天

Bots, voice, memory:
- AI Conversation → AI 对话 (shipped name, always)
- Bot voices → 机器人语音 · voice pack / pack lines / live lines → 语音包 / 语音包台词 / 实时台词
- Talk vs type → 说话与打字
- Mic spammers → 麦霸 (bots blasting music or clips on the mic)
- Men and women → 男女比例 (share of women 女性比例)
- Memory / Bots remember you → 记忆 / 机器人记得你
- Bot friends → 机器人好友
- looks (Photo, Model, Voice) → 形象（照片、模型、声音）
- AI & voice (server tab) → AI 和语音 (shipped)

Overlay, sharing, devices:
- Overlay / overlay key → 悬浮窗 / 悬浮窗按键 · In-game menu → 游戏内菜单
- Phone page / Use on your phone → 手机面板 / 在手机上使用 (shipped)
- borderless window → 无边框窗口
- Share / share card → 分享 / 分享卡片
- Steam Deck controls → Steam Deck 按键设置
- (app-03) Get maps & more → 获取地图和更多 · hub Host / Create → 开服 / 创作 · Downloads & features → 下载和功能
- (app-03) speech model / order model / phrase matcher → 语音识别模型 / 指令模型 / 短语匹配 · written line (AI fallback) → 预设台词
- (app-03) Build a drill → 创建练习项目 · ability menu → 技能菜单 · ready check → 准备确认 · off-night → 休息夜练习 · rival curve → 对手强度曲线
- (app-03) Bot chat sections: line → 台词 · section → 分类 · "do something crazy" → “来点疯的” · Steam Deck Radial Menu → 径向菜单
- (app-04) invalid solid → 无效笔刷 · Triangulate → 三角化 · sky box → 天空盒 · texture lights → 纹理光源 · path corner → 路径点 · portal (VIS) → 入口（portal）
- (app-04) Terrain → 地形 (Sculpt 雕刻 · Paint 上色 · heightmap 高度图 · falloff 衰减 · cell 单元) · surf ramp / Ramp tool → 冲浪坡道 / 坡道
- (app-04) compile profile → 编译配置 · switch (command-line) → 参数 · Timings → 跑图时间 · Weapon test → 武器测试 · Library (hub) → 库 · ghosting → 场外报点
- (app-02) Graveyard / memorial → 墓地 / 纪念碑 · transfer file (.lscareer) → 转移文件 · forfeit → 判负 · no-show → 缺席（约战口碑等级“放鸽子”）
- (app-02) Top fragger → 头号杀手 · Highlights → 高光 · career kills (milestone) → 累计击杀 (never 生涯) · ace → ACE
- (app-02) Away message (IRC) → 离开消息 · Op / Voice (IRC ranks) → kept as Op / Voice
- (app-01) Clan (career tab) → 战队资料 (Team tab stays 战队) · crest / clan logo → 队徽 · Crest & tag → 队徽和标签
- (app-01) division (word around Open/Main…) → 级别（“{{division}} 级别”） · promoted / relegated → 升级 / 降级
- (app-01) seasons Spring / Summer / Fall / Winter → 春季 / 夏季 / 秋季 / 冬季; “{{season}} {{year}}” → “{{year}} 年{{season}}”; places 第 {{n}} 名
- (app-01) rivalry / derby / grudge → 宿怨 / 德比 / 宿怨之战 · reputation → 口碑 · cheating claim → 开挂举报 · map veto / strike → 地图 BP / 禁
- (app-01) shoutbox → 留言板 · Soundboard (mic spam) → 音效板 · live lines / voice model → 实时台词 / 语音模型
- (botchat-01, lead) Locker room "irc" in bot lines → irc (IRC is a kept era name, terms-2.0) · drop (a gun to a mate) → 扔 / 扔把枪 · surf (hobby/mode) in bot lines → 滑翔 (as shipped lines say)
- (app-06) Tactics: stop (route point) → 途经点 · post-plant spot → 位置 · group → 组 / 分组 · Rotator → 补防 · Bomb carrier → 背包手 · force buy → 强起 · plan templates are typeable short names (rush · 分点 · 假打 · 堆点 · eco rush)
- (app-06) Weapon Studio: item / power-up → 道具 / 强化道具 · Alt fire → 副开火 · projectile children → 子投射物 · Part only → 仅作部件 · stock weapons → 游戏自带武器（原版） · power → 能力 (bh.*) · logic graph → 逻辑图
- (app-06) Weapon node titles used in text: On Weapon Fire 自定义武器开火 (nodes-01 v1: 武器开火 clashed with a shipped title) · On Weapon Hit 武器命中 · On Projectile Land 投射物落地 · Set Class 设置职业
- (app-06) Skin Studio recolor modes Tint / Hue / Color → 着色 / 色相 / 换色 · sticker spots 胸前 / 背后 / 手臂 / 侧面 / 另一侧 · share size Story → 快拍 · chat command aliases → 叫法 · Jump to (search) → 快速跳转
- (app-05) Named bots → 命名机器人 · Mic spam (Looks / named bot option) → 刷麦 (the Bots setting Mic spammers stays 麦霸) · hobby "In {{lang}}" box → “{{lang}}叫法”
- (app-05) pack (a plugin added as a whole download) → 整合包 · Death Race (mode) kept in English · radar (was overview) → 雷达图, “radar (overview)” → 雷达图（俯视图）; overview key stays 俯视图键
- (app-05) era demos / era CTs (Practice) → 当年录像 / 当年职业 CT · sparring side → 陪练方 · smurf → 小号（开小号炸鱼）
- (game-01) mode groups Weapon only / Movement / Party / Survival → 限定武器 / 身法 / 派对 / 生存 (lead: 限定武器 as the app mode list shows) · HNS seekers → 寻找者 (hiders 躲藏者) · Boosting (HNS) → 叠人
- (game-01) aim stats taps / bursts / stopped shots → 单点 / 点射 / 急停射击 · Practice "your part" (exec) → 你的分工 · retake drill → 回防 · Rotate (trail) → 转点 · Save (order) → 保枪
- (nodes-01) Weapon/Class node titles: On Alt Fire 武器副开火 · On Projectile Touch / Bounce 投射物触碰 / 投射物反弹 · On Weapon Reload / Equip / Kill 武器换弹 / 掏出武器 / 武器击杀 · On Item Used 道具使用 · On Custom Weapon Bought 自定义武器已购买 · Open Weapons / Class Menu 打开武器菜单 / 打开职业菜单 · On Class Chosen 职业已选定 · On Ability Used 技能已使用 · Use Ability 使用技能 · Apply / Clear Powers 施加能力 / 清除能力 · Bot Say 机器人发言 · Shooter / Owner (projectile) 射手 / 发射者 · Muzzle 枪口 · Normal 法线 · Strength 强度 · Damage boost 伤害加成
- (nodes-01) Hint Spot nodes 提示点 (Nearest / Random / All 最近的 / 随机 / 所有提示点; kinds as toolsCommon) · Jailbreak nodes follow loner_cn.txt (狱长 · 狱警 · 囚犯 · 叛乱者 · 格杀勿论 · 乱杀 · 最后请求 · 自由日 · 牢门) · Race: racer 车手 · checkpoint 检查点 · lap 圈 · place 名次 · ZE: first zombie 首批僵尸 · escape 逃生 · Infected by 感染者
- (rust-01) #pickup game → 散人局 · game fence (gamelimits) → 围栏 · scrapbook card → 纪念卡片 · Quiet hours → 免打扰时段 · default tier names "Division 1" / "Tier {{n}}" → 第 1 级别 / 第 {{n}} 级别 · clan/player key → 标识（key） · Light (AI model) → 轻量
- (top-6) Add existing servers: Remove from this computer only → 只从这台电脑移除 · look for servers (adopt) → 查找服务器 · Where it runs → 运行位置 · quoted Add one you already run = shipped “添加你已有的服务器”
