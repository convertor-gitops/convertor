暖奶油底上的粉彩控件：每一块能按的东西都有同色描边和一道硬投影（底托），每一个不能按的小标都没有。字是 Geist，机器文本是 Geist Mono，字标是 Gasoek One。亮暗两套主题，粉彩在两边都一样浅，所以粉彩上的字在两边都是深墨。这里只有基座——令牌和原子组件；业务组件（卡片、表单、列表）由产品用这些拼。

## 内容

- 短句，陈述句，不用感叹号，不用 emoji。中文界面，专有名词保留原文，英文与中文之间留一个空格。
- 动作用动词开头的两三个字：「保存」「复制」「删除」；不用「点击这里」。
- 提示说方向、说后果，不说实现：「删不了：还有 2 处引用它」而不是「存在引用关系」。
- 空状态写下一步能做什么；错误写哪里错了和怎么修。数字一律用 `code-medium`（等宽、表格数字）。

## 颜色

- 底：页面 `ground`，栏面板 `panel`，卡片 / 菜单 / 弹窗 `surface`，凹槽（托盘、统计格、条）`well`，输入类控件 `input`，选中块 `thumb`，代码块 `code`。
- 字：正文 `text`，次要 `text-2`，弱 `text-3`——三者都只放在 ground / panel / surface / well 上。粉彩上的字永远是 `ink`（两种主题都深）；实心小标上柔一档用 `ink-soft`；浅染卡上用 `on-tint`；代码块上用 `code-text` / `code-text-2`（亮色 `code-text-2` 是 3.8:1，只给注释行）。
- 线：`line` 是所有描边和底托的颜色；悬停和聚焦换 `line-focus`；虚线用 `dash`。
- 七个色相各三档：填 `violet`，边 `violet-edge`，字 `violet-ink`（其余同名）。色相只是名字，不带含义；哪类东西用哪个色相由产品层约定，一旦约定全局固定，一个色相在一个产品里只表达一种含义。
- 状态只用 green / amber / red 三个，且永远带文字或图标，不靠颜色单独说话；正常 `green-soft`，提醒 `amber-soft`，错误 `red-soft`。
- 聚焦环是 `focus`（= violet-edge）2px 实线外扩 2px；输入聚焦的 3px 光环是 `focus-ring`。

## 字

- 正文 `body` 13 / 1.45；按钮 `body-strong`；卡片标题 `title`；弹窗标题 `heading`；说明和小控件 `label`；小标 `badge`；列表区块的标题 `overline`（大写、字距拉开）。
- 机器文本（链接、地址、代码）用 `code`；关键字、计数、菜单里的等宽提示用 `code-medium`；等宽小标 `code-xs`。
- 字标 `wordmark`（Gasoek One）只用于顶栏的产品名，不出现在别处。
- 三档密度：紧凑（默认，正文 13，控件 28）、标准（+1，控件 32）、宽松（+2，控件 36）；密度是页面级设置，组件不单独调。

## 形

- 圆角四档：小标 / 芯片 / 图标块 `radius-sm`，控件 `radius-md`，卡片 `radius-lg`，栏面板和弹窗 `radius-xl`；开关 `radius-pill`。
- 底托（硬投影）表达"能按 / 能装"：输入、下拉、复选框、开关 `lip-1`；卡片、按钮 `lip-2`；按钮悬停抬起、菜单、代码块 `lip-3`；弹窗 `lip-4`。彩色按钮的底托用自己的 `*-edge` 色。小标、芯片、图标块、引用一律没有底托。
- 柔影只有菜单和弹窗用，叠在底托之上（`pop`）。没有渐变，没有发光。
- 间距 2px 步进：控件之间 `space-6`，卡片头 `space-8`，卡片主体和栏间 `space-12`，弹窗内 `space-16` / `space-18`。条与条之间 `space-4`。
- 卡片里性质不同的两块（可编辑的 / 只读的）用 `dash` 虚线分开，只读的在下。

## 动

- 按钮悬停上浮 1px、按下回落；分段滑块和页签选中块 220ms；菜单 150ms 缩放淡入；页签换页交叉淡化 420ms（横滑 400ms）；内容换了 220ms 淡入上移；高亮闪 1.8s。缓动一律 `cubic-bezier(.4,0,.2,1)`。`prefers-reduced-motion` 下全部归零。

## 图标

- Lucide 风格的描边图标：24 栅格、1.75 描边、圆头圆角（`Icon`，见其卡片的名字表）。15px 为默认，小标和文字链接里 12px。
- 图标变淡用整体透明度 `icon-dim`（0.7）/ `icon-faint`（0.6），不用半透明的描边色——线条交叠处会重叠加深。
- 图标块里的图标颜色随色相：该色相压到 42% 明度、饱和 ×1.4，不是黑色。
- 不用 emoji 当图标；缺的图标按同一规格补进集合。

## 组件

- 三层：令牌 → 原子（这里的 20 个）→ 业务组件（产品里）。原子只认变体（`tone` / `size` / `hue` / `variant`），不认业务词：按钮是 violet，不是"标签按钮"。
- 小标三档：`solid` 实心（可点）、`outline` 描边、`status` 状态；中性灰 `neutral`。24px 的可移除项是 Chip，不是 Label。
- Dropdown 只是触发器，Menu 是列表，由使用方定位和管理开合；选项有层次或要多选时列表换成 GroupMenu（按组排，组名是小标题，`multiple` 时每项一个框、点了不关）；Segmented 切模式；Tabs 切内容，是页签栏 + 页面的组合体（页面预先排好、统一高度，换页动效 motion 五选一：淡入淡出（默认）/ 横滑 / 共享轴 / 翻滚 / 无，全产品只用一种），只给页签栏也行；Checkbox 多选，Switch 即时开关。
- 图标按钮一定有 `label`；图标 only 的 Button 一定有 `aria-label`，建议带 `tip`。
- QrCode 永远黑模块白底、带四格静区，不随主题；桌面上至少 240px，内容长就更大。
- SideNav 切去处，Tabs 切同一块地方的内容；侧栏宽 220 / 窄 52 / 隐藏 0，模式之间宽度过渡 240ms，图标列不动。
- 组件的容器是 Card：卡里不套卡，卡内的分区用 `well` 底的条或 `dash` 虚线。

## 接入

- 页面加载顺序：`tokens.css` → `components/bundle.css` → React 18 → `components/bundle.js`（bundle.js 在组件渲染时才读 `window.React`，两份脚本谁先谁后都行）。组件在 `window.Convertor`（`Convertor.Button` …），每个组件的 props 见 `components/index.d.ts` 和它的卡片。
- Design 画布：把 `tokens.json`、`tokens.css`、`components/bundle.css`、`components/bundle.js` 装进画布，画板里按 `tokens.css` → `bundle.css` → `bundle.js` 的顺序加载，用 `<x-import component-from-global-scope="Convertor.Button">` 挂真组件；`index.d.ts` 和各卡片只是文档，不用装。
- 主题跟 `data-theme="light|dark"`：放在 `<html>` 上整页生效，放在任意祖先上只管那一棵子树（两列并排对照就是这么做的）。把内容放在带 `cv-root` 类的元素里，它设好字体、字号、正文色和页面底。
- 组件只读变量：尺寸是 `--control` / `--control-sm` / `--row` / `--icon`，字号是 `--fs-body` / `--fs-label` / `--fs-badge` / `--fs-code` / `--fs-title` / `--fs-heading`。页面级密度就是在容器上覆盖这组变量（标准：字号 +1px、控件 32 / 30、行 34；宽松：+2px、36 / 34、40），组件不单独调。
- 组件不自带 Provider，也不依赖全局状态；需要的只有 React 18 和这两份样式。

