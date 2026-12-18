# Prototype Instructions

Run the local server yourself and open the preview in the browser available to this environment. Do not give the user server-start instructions when you can run it.

Before making substantial visual changes, use the Product Design plugin's `get-context` skill when the visual source is unclear or no longer matches the current goal. When the user gives durable prototype-specific design feedback, preferences, or decisions, record them in `AGENTS.md`.

When implementing from a selected generated mock, treat that image as the source of truth for layout, component anatomy, density, spacing, color, typography, visible content, and hierarchy.

Build app UI in `src/`. Keep `.openai/hosting.json`, `worker/index.js`, `scripts/prepare-sites-build.mjs`, and `tests/sites-worker.test.mjs` intact so the same local prototype can be handed to Sites. Before a Sites handoff, run `npm run build` and `npm run test:sites`; the build must leave `dist/client/index.html`, `dist/server/index.js`, and `dist/.openai/hosting.json`.

## 规则列表

首屏按匹配顺序逐行显示「规则集 → 策略」。每个规则集独占一个长条，目标相同时也不合并。策略可以是内置策略、策略组或单个代理节点，节点不依赖策略组。保留按需展示和直接操作的思路，选取条件、成员详情和订阅参数只在需要时展开。原型在本仓库的 convertor-ux 目录内独立维护。

侧栏沿用当前蓝白色视觉。侧栏作为导航栏，入口按上方「订阅」「方案」和底部「设置」排列。工作台默认显示方案，三项在中间内容区切换，弹层只承担具体编辑等局部动作。

当前方案名作为侧栏「方案」下的子级显示，方案菜单也放在这一行。规则集来源可选手动填写、URL 或路径，手动域名逐行显示。策略只在主列表右侧选择。策略弹层直接从搜索框开始，限制整体高度，内部滚动。「单个节点」与「内置策略」「策略组」同级，默认收起，点击就地展开。

## 原型约定

主列表最后一条为 FINAL，不允许移位或删除，策略默认 DIRECT，可明确修改。规则匹配在顶栏单独打开。订阅以完整卡片展示。自建节点字段按三端的并集生成，分为交集、Surge、Mihomo 和 SR 专属。两端共用的字段在对应两个分组内联动。

订阅卡和订阅表单只参考 Claude Design 导出稿的字段。布局、排版与操作沿用 Hub 的蓝白极简风格。订阅名称、各客户端链接、前缀与分隔符、沿用自家规则和排除节点直接平铺在列表卡片上，添加和编辑订阅都不另开弹窗。链接参数和排除条件按需展开。
