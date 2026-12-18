# Convertor 全前端重设计交接文档

适用：前端实现与后续设计迭代。视觉与组件规范以 [docs/design](design/README.md) 为准。

**前端开发从 [Plan 编排模型与 JSON 契约](plan.md) 和 [配套 JSON 示例](plan-example.json) 开始。** 方案字段、枚举、默认值及选择器的保存格式统一维护在该文档。本文提供编辑器交互建议和迁移时的工程参考。

- 产品边界见[第一要义](principles.md)，客户端交付视图见[架构契约](architecture.md)。
- 第 8～11 节记录工程实现和接入边界。当前 Angular 工作台与服务仍使用 `convertor::core::plan`。迁移字段时请对照本文第 3 节链接的契约。

## 1. 产品定位与本次范围

Convertor 读取代理订阅配置，组织节点、策略组和分流规则，面向 Surge、Shadowrocket 和 Mihomo 交付配置及订阅 URL。

主要用户已经理解“订阅、节点、策略组、分流规则”，希望通过可视化操作完成编排，减少直接修改配置文本的工作。核心使用环境是桌面浏览器；窄屏需要支持查看、编辑和导出。

本次重设计覆盖：

1. 多来源的添加、读取、刷新、筛选与资源浏览。
2. 节点选择、标签标注、自动分组、自定义策略组和成员条件。
3. 有序规则编排，包括手写规则、上游规则和自动分桶结果。
4. 编排预览、问题定位、配置文本、订阅链接生成与方案恢复。
5. 当前浏览器草稿、外观设置、响应式布局和共享组件体系。
6. 旧的单订阅快速转换、本地 Surge 配置注入和后端状态能力的迁移安排。

设计优先展示用户如何组合条件、指定成员来源、调整规则顺序和覆盖目标，以及怎样从结果定位到声明。

### 1.1 编辑、预览和导出

```text
编辑表单 → Plan → 编码 URL
            └── 结合当前来源快照 → 预览、诊断、定位
```

用户可以直接编写条件或选择快照里的对象。两种入口保存同样的结构化数据。浏览、搜索和折叠只改变交互状态，刷新快照也不会改写 Plan。用户可以在预览不可用时编辑和导出 URL。

- 方案由 URL 携带，浏览器草稿属于当前设备。服务端不保存用户方案。
- 一份方案共用多端入口，切换客户端只改变当前使用的链接和交付视图。
- 用户的订阅链接、方案 URL 和自建节点可能包含凭据，复制或分享时应在操作附近提示风险。
- 客户端决定请求实际命中哪一条规则。编排预览展示本次声明如何选取数据。

## 2. 功能入口

工作台需要区分编辑方案、检查快照与交付结果。各个编辑区域的输入范围见第 3 节，组件和响应式行为见第 7 节。

当前 Angular 应用提供以下入口。

| URL | 当前内容 |
| --- | --- |
| `/dashboard/` | 重定向到组件实验室 |
| `/dashboard/ui-component` | 组件实验室 |
| `/dashboard/plan-board` | 编排工作台 |

建议新产品默认进入工作台。导航和页面划分可以重做，不必继承当前默认入口或三栏布局。旧 `page/dashboard/` 与 `archive/dashboard/` 不应当作当前主入口。

## 3. 编辑区域与契约入口

| 编辑区域 | 用户操作 | 实现依据 |
|---|---|---|
| 订阅源与自建节点 | 为同一来源填写不同客户端链接，补充自己的节点 | [Source](plan.md#source)、[Proxy](plan.md#proxy) |
| 标签与筛选 | 分别表达排除、打标、选节点 | [TagPlan](plan.md#tagplan)、[Selector](plan.md#selector) |
| 自动分组 | 选择参与范围，拖动层级，为每层指定组策略 | [AutomaticGroupingPlan](plan.md#automaticgroupingplan) |
| 策略组 | 直接引用策略、选节点、加入顶层组或平铺子组 | [GroupPlan](plan.md#groupplan)、[PolicyRef](plan.md#policyref) |
| 规则分桶 | 选择来源范围，决定合并或分源，排除要单独处理的规则 | [AutomaticRuleSetPlan](plan.md#automaticrulesetplan) |
| 分流规则 | 插入手写规则或动态选择，调整顺序、继承或覆盖目标 | [RulePlan](plan.md#ruleplan) |

界面应区分以下四种操作。

- 修改方案后，将预览标为过期。用户可以直接为修改后的方案生成 URL。
- 刷新来源时，方案可以不变，当前快照及匹配结果可能改变。
- 搜索、折叠和切换浏览层级只改变查看方式。
- 复制 URL 时仅复制方案链接，客户端的替换与更新状态需要单独确认。

## 4. 编辑器与序列化

以 [JSON 读写](plan.md#json-读写) 为准。前端可以用独立的表单状态表达草稿。提交时只序列化方案字段，保留列表顺序、枚举分支、引用类型和可选字段的含义。成员选择的交互示例见[选择器编辑](design/claude-design-selector.md)。

### 4.1 编辑操作

用户先选择对象和条件，再定义动作，最后可通过预览检查结果。

1. 先选成员类型或规则成员类型，再展示适用字段；常用模板可以直接展开这些字段。
2. 条件行显示中文字段、适用运算和类型正确的值控件；候选可搜索、可批选。
3. 自然语言摘要由当前 AST 生成，与表单和结构预览使用同一份数据，不另存一段待解析文本。
4. 调整条件括号或 AND/OR 时展示影响；改变实体类型时保存临时输入或提示被清除的字段。
5. 区分来源顺序、自动分组层级、组成员顺序和规则表顺序。移动一个层级时携带其策略，移动规则时保留其覆盖目标。
6. 编辑数据仍未完整时保留局部草稿并显示待补字段；合法表单序列化为既有类型。字段类型错误可提前检查，语义有效性仍以 evaluate 为准。
7. 显示选中数、匹配数、生成数和输出数的区别；预览过期时冻结有效结果定位。
8. 诊断可跳回所在条件、规则成员或引用位置；稳定实体 ID 与规则数组路径需要由 UI 做定位映射。

规则“启用/停用”没有正式 enabled 字段。若设计此快捷交互，可把停用条目保存在本地编辑元数据中，并在生成 Plan 时省略；恢复时再加入。需要明确这类停用草稿不会随正式 URL 完整往返，不能直接给协议新增 enabled 字段。

一键模板、批量操作、复制规则成员、移动位置都可以改善操作，只要能精确展开成现有 Plan，且不重排未选中的操作。是否采用拖拽卡片、紧凑表格或分栏编辑由设计决定。

### 4.2 预览与往返检查

前端可以即时检查必填、字段类型和引用候选。原型使用模拟结果时标出模拟范围。正则有效性以 Rust 的编译结果为准，来源依赖与预览结果独立于本地编辑状态。

验收样例采用 [plan-example.json](plan-example.json)。按[示例推演](plan.md#示例推演)检查两个来源的同名桶、目标覆盖、规则集引用与平铺。当前模型已经实现的求值范围见[求值边界](plan.md#求值边界)。

导入 Plan 后应能恢复操作、运算、值类型、嵌套与顺序。编辑并导出后，未修改部分的语义保持一致。若某种正式结构暂不支持编辑，应展示明确的只读状态并保留数据，不静默改写或丢弃。

## 5. 建议信息架构与主要界面

以下是设计建议，不是必须照搬的页面划分。

### 5.1 工作台外壳

桌面默认呈现“资源浏览 → 当前编辑对象 → 结果检查”的连续关系。可以采用可调宽三栏，也可以采用实体列表、主编辑区和按需打开的预览。设计优先保证当前任务有足够空间。

顶栏建议放：品牌、当前客户端、草稿/结果状态、来源管理、生成订阅链接、外观及小型服务状态入口。

当前 Plan 没有方案名称、方案 ID 或云端项目字段。若设计一个显示用方案名，应明确它是新增本地元数据；不要将其直接塞进正式 Plan 协议。

### 5.2 来源与资源

- 来源列表显示名称、已配置的客户端入口、加载状态、时间和当前快照的节点数。
- 新增来源可以先保留局部输入，保存到方案后可单独加载预览。
- 编辑已保存 URL 后显示“输入已修改，需要重新读取”，不能继续把旧快照当有效输入。
- 普通加载和强制刷新分开：强制刷新还涉及外部依赖缓存。
- 资源浏览提供节点、原始组、原始规则的清晰入口。后两项需要新增前端浏览界面，数据模型已有。
- 节点行/卡显示名称、来源、协议、标签，详情可展示服务器、端口及依赖来源。
- 同名节点保留独立身份，来源及必要的详情帮助辨别。
- 密集列表提供搜索、多选、结果内全选、取消选择；可以使用分页或虚拟列表。
- 凭据默认不铺在表格中；URL 和配置内容使用明确的查看/编辑入口。

### 5.3 标签与条件

- 独立编辑每条标签声明。限定来源时在条件中指定来源，可从节点多选快捷创建精确名称条件。
- 支持增删条件、修改标签、查看命中及跳回来源。
- 用“这个来源中，满足这些条件的节点获得家宽标签”这样的自然语言摘要。
- 标签条件持有标签 ID。重命名时保留 ID，删除前展示受影响的引用。
- 保留高级正则入口，通过可视化表单编辑 DSL 条件；JSON 可作结构查看与对接参考。

### 5.4 自动策略与自定义组

- 自动分组显示节点范围、从外到内的有序维度、各层策略和当前生成树。
- 维度排序有拖拽和按钮替代方式。
- 自动生成的组是只读结果，点击后定位到策略及对应层级。
- 自定义组显示名称、组策略、有序的成员声明与当前直接成员。
- 区分直接节点、子组引用、内置动作；引用点击后可定位。
- 删除来源/组/策略前展示受影响引用，提供取消或修复路径。这需要新增前端交互，当前并没有完整删除影响向导。

### 5.5 规则工作区

按 [RulePlan](plan.md#ruleplan) 展示有序列表。手写一条规则占一行。动态选择也占一行，点击后可检查本次展开的零到多条结果。

- 手写行展示匹配条件、目标、附加参数和注释。用户可明确填写终结规则。
- 直接选取时先选一个来源，再指定完整条件或订阅主机。订阅主机和其他条件共用目标继承规则。
- 选择规则集时先选分桶声明，再选全部桶或一个桶。区分保留规则集引用与平铺规则，展示两种方式的顺序差异。
- 选择「继承」时保留上游策略。「覆盖」只改最终目标，保留原始桶键和参数。即使目标名称当前未出现，也保留用户写下的规则。
- 来源页的快捷操作与规则页使用同一份方案数据。所有行都支持插入和移动，拖拽提供按钮替代入口。

### 5.6 预览、诊断与导出

预览至少提供：

| 视图 | 应回答的问题 |
| --- | --- |
| 输出结构 | 最终有哪些组、节点和规则？哪些生成资源没有进入输出？ |
| 命中说明 | 这个选择条件匹配了什么？这个成员来自哪里？ |
| 问题列表 | 哪些是警告，哪些阻断输出？如何回到对应输入修改？ |
| 配置文本 | 当前正式渲染内容是什么？可复制哪些内容？ |
| 链接交付 | 这条 URL 对应什么方案状态？是否需要重新生成？ |

诊断主文案应使用对象名称和可执行的修复提示；原始 code、path 和 identity 可留在展开详情。没有结果、合法零结果和旧结果过期需要不同空状态。

导出区显示客户端、可复制 URL、长度相关提示、方案修改后的替换说明。可以设计 JSON 文件导入/导出及配置下载，但当前没有完整对应界面，应标为新增前端能力。

### 5.7 次级工具

- **快速转换**：保留旧单 URL 转换的最短路径，包含 Secret、客户端、订阅更新间隔、严格模式和各类结果 URL。
- **本地 Surge 配置**：授权目录、选主配置、查看改动、明确写入。当前工作台写入 `#!MANAGED-CONFIG` 头部；旧页面还提供规则受管块合并选择。
- **服务状态**：后端版本、HTTP 可达性、依赖状态及详细原因，不占据主要编辑空间。
- **外观**：主题模式、配色、密度、圆角及恢复默认。
- **组件实验室**：新组件和边界状态的独立验证页。

旧单订阅更新间隔、组内测速间隔、本地 Managed Header 更新间隔是不同字段，不能合并成一个“间隔”。当前工作台本地头部写入使用 `interval=86400 strict=true`，尚无独立编辑控件。

## 6. 状态与交互约束

### 6.1 独立管理方案与预览

| 场景 | 界面状态与动作 |
|---|---|
| 首次进入空方案 | 提供添加来源、自建节点或导入示例的入口 |
| 来源加载中、失败或为空 | 分别显示进度、错误或零结果，保留编辑和导出 URL 的入口 |
| 方案修改或输入刷新 | 已有预览标记过期。过期响应不能覆盖新结果，旧命中不能当作当前定位依据 |
| 空组、重名、目标未找到 | 展示受影响对象，保留声明和用户指定的目标，避免静默修改方案 |
| URL 恢复成功 | 先恢复方案，按需重新加载相应来源的快照 |
| 生成链接后修改方案 | 明确当前修改未包含在旧链接中，提供重新生成入口 |
| 存储或目录权限失败 | 提示重新授权、重试或复制路径，继续保留编辑内容 |

### 6.2 URL 导出与状态文案

按[预览边界](principles.md#43-预览evaluate-result的本质特征与确定性边界)区分方案能否编码、快照能否预览、配置能否交付三件事。预览结果和来源加载状态不作为 Plan 编辑或 URL 导出的前置条件。

只有草稿实际保存成功后才提示「草稿已保存到此浏览器」。链接对应生成时的方案，刷新来源不会修改链接中的定义。

### 6.3 本地文件操作

目录读写使用浏览器 File System Access API，以运行时能力检测和权限结果为准。系统授权、用户取消、权限失效、文件丢失、读取失败、写入失败都应有明确反馈。

这项功能需要安全上下文和浏览器支持。它不能作为生成订阅链接的前置条件。打开或关闭工具面板不应清空方案；真实写入动作应与预览动作分开。

## 7. 视觉系统、组件与响应式

视觉、令牌和组件规范以 [Convertor 设计系统](design/design-system/README.md) 为准，界面稿见 [Convertor 设计稿](design/README.md)。本节只保留实现约束。

选中状态和关联高亮必须能同时存在：用户勾选了一批节点，与当前条件命中了一批节点，是两种信息。

### 7.1 组件层

当前正式组件实现统一位于 `page/shared/ui/`。业务页消费共享组件；Material/CDK 的控件实现封装在该层，业务 CDK 拖拽可直接使用。组件实验室只展示共享组件，业务不能依赖实验室实现。

如果沿用 Angular 落地，新视觉应在共享组件层实现，页面负责组合，不用页面深层样式覆盖或复制一套组件。

### 7.2 响应式与键盘

当前骨架默认左右宽度为 256/320px，最小宽度为左 160px、右 200px、主区 320px。响应式停靠/浮层切换依据容器可用宽度，而非仅判断设备名称。

- 宽屏可同时浏览输入、编辑和预览；窄屏优先保留当前编辑任务，其他区域可按需打开。
- 收起区域不保留空白占位；关闭面板保留输入、选中对象和编辑数据。
- 页面级模态浮层同时只打开一个；要有清楚的关闭入口、焦点回到触发位置及 Escape 行为。
- Tab、方向键、Enter 可完成选择；所有仅图标动作有文字名称。
- 拖拽创建/排序均有按钮或键盘替代入口。
- 长名称、长 URL、嵌套条件、多层组树需要真实样本验证。
- 错误、选中和禁用使用文字/图标/边界共同表达，不能只依靠颜色。
- 动画以反馈为目的，考虑减少动画偏好；异步结果不应造成主要区域突然跳动。

## 8. 现有工作台的技术架构（迁移参考）

### 8.1 技术栈

| 层 | 当前技术 | 对重设计的影响 |
| --- | --- | --- |
| 前端应用 | Angular 22，TypeScript 6 | 默认正式落地基线；standalone、懒加载路由、OnPush |
| 状态 | Angular signals/computed；RxJS 7.8 | 工作台状态集中于服务；旧页还有 BehaviorSubject |
| 表单 | Angular Forms | 模型驱动与模板表单并存；共享控件接入 value accessor |
| HTTP | Angular HttpClient，fetch 后端 | API 层统一反序列化和业务状态处理 |
| 控件实现 | Angular Material 22 / CDK | 正式业务页通过共享 UI 消费；无需保留 Material 默认外观 |
| 样式 | SCSS、CSS 语义变量 | 共享 UI 与旧页目前有两套变量，需要在重设计时统一规划 |
| 草稿/偏好 | localStorage | Plan、外观、面板尺寸等本地记录 |
| 本地目录绑定 | IndexedDB + File System Access | 浏览器持有目录句柄，无后端文件代理 |
| 旧查询/加密 | qs；noble ciphers/hashes | 仅旧单订阅链路，不能混成新 Plan 编码 |
| 构建/测试 | Angular application builder、Vitest、pnpm 11.9 | 当前 manifest 版本；依赖锁定以 pnpm-lock 为准 |
| HTTP 服务 | Rust convd / Axum / Tokio | 同源 API、订阅输出、静态前端资源 |
| 编排核心 | Rust convertor | Profile 解析、Plan 校验、求值、渲染及编解码 |

当前配置使用 zoneless change detection，没有另外引入 NgRx、React、SSR 或 Node 应用服务。

原型工具的代码输出框架可以独立选择。如果交付的是 React 等框架的原型，它首先是设计与交互参考；正式接入需要明确迁移决策或转成 Angular，不能把原型代码当作现有生产前端已完成替换。

### 8.2 架构图

```mermaid
flowchart TD
  A[Angular 页面与共享 UI] --> B[PlanBoardService：方案与会话状态]
  B --> C[PlanBoardApiService：HTTP 与反序列化]
  C --> D[convd：Axum API]
  D --> E[SubscriptionFetcher：加载来源与外部依赖]
  E --> F[上游 HTTP / 内容缓存]
  D --> G[convertor：Plan 校验与同步求值]
  G --> H[ClientProfile 装配与渲染]
  B --> I[localStorage：Plan 草稿]
  A --> J[LocalFsService：浏览器目录读写]
  J --> K[IndexedDB：目录绑定]
  D --> L[Plan 编码为订阅 URL]
  L --> M[Surge / Clash 请求 GET URL]
  M --> D
```

核心库 evaluator 同步、无 I/O。来源读取与依赖加载由服务层完成；前端不自行解析 provider 内容，也不重写公共 Profile 来伪造快照。

### 8.3 前端分层

```text
dashboard/src/app/
├── app.routes.ts                    当前入口与懒加载页面
├── common/
│   ├── model/core/plan.ts           现有服务配套的旧模型，迁移时以 docs/plan.md 为准
│   ├── model/core/profile.ts        公共 Profile 结构
│   ├── model/core/evaluation.ts     快照、节点、报告、诊断和追踪
│   ├── model/api/plan-board.ts      API 请求与响应
│   ├── response/                   业务响应包装
│   └── deserialize.ts              运行时类型与字段校验
├── service/
│   ├── plan-board.service.ts        工作台状态和命令
│   ├── plan-board-api.service.ts    HTTP 边界
│   ├── local-fs.service.ts          目录与文件操作
│   ├── ui-theme.ts                 外观偏好及变量应用
│   └── dashboard/status/url/...    旧转换与公共服务
└── page/
    ├── plan-board/                  工作台与业务编辑器
    ├── shared/ui/                   唯一共享 UI 实现层
    ├── shared/appearance-panel/     外观设置组合
    ├── ui-component/                组件实验室
    └── dashboard/                   旧单订阅与本地合并页面
```

工作台 `PlanBoardService` 按页面作用域提供，保存可编辑 Plan、来源快照 Map、选择、报告、渲染内容、URL、加载/错误及过期状态。对象变更通过克隆 Plan 后提交，提交会保存草稿、使结果失效并调度求值。

领域模型使用真正的 TypeScript class 及显式 `serialize/deserialize`，业务存在 `instanceof` 判断。HTTP 返回的普通对象不能直接冒充模型实例，也不能依赖 JSON 克隆保留原型。

当前运行时校验来自 `common/deserialize.ts` 和各模型反序列化方法；不要照搬旧资料中关于 zod 的描述。

### 8.4 本地持久化

| 数据 | 当前存储 | 恢复含义 |
| --- | --- | --- |
| Plan 草稿 | localStorage：`convertor.plan-board.v1` | 单个方案定义；重新进入后重新加载来源 |
| 来源快照/报告/渲染/生成 URL | 当前页面会话内存 | 不作为草稿持久保存 |
| 外观 | localStorage：`convertor.ui.preferences.v1` | 模式、配色、密度及圆角 |
| 骨架/浮层尺寸 | localStorage，按 persistenceKey | 布局偏好，不是方案字段 |
| Surge 目录绑定 | IndexedDB：`convertor-local` / `bindings` | 目录句柄、文件名及客户端信息；仍可能需要重新授权 |

多方案管理、方案命名、导出历史、保存时间提示、撤销/重做都可作为设计提案，但当前不能描述为已经完成的能力。

## 9. API 接入边界

### 9.1 编辑器模型与工作台服务

新编辑器的方案结构只在 [Plan 契约](plan.md) 和[配套 JSON](plan-example.json) 维护。预览、恢复和生成 URL 的 HTTP 请求体需单独核对。现有 [工作台 API](workbench-api.md) 描述 `convd` 已接入的服务，不能用来推导新模型字段或 URL 编码。

[架构契约](architecture.md) 定义三端六个交付视图。界面将交付选择和预览结果保存在 Plan 外，生成链接前提示用户其中可能含有订阅凭据。

### 9.2 旧转换与服务状态

旧单订阅转换使用 `GET /api/build-url`，与现有工作台的 POST 接口同路径，参数各自独立。旧参数为 server、sub_url、client、interval、strict、proxy_provider_name、policy，使用 qs/serde_qs 序列化；旧 sub_url 使用 Secret 加密。

旧单订阅转换的返回字段只供对应的旧页面使用。

公共状态接口包括 `/actuator/healthy`、`/actuator/status`。status 返回后端版本及 Redis / Loki / Tempo 状态；其中 Loki / Tempo 当前主要依据环境配置，不代表已经验证端到端连通。UI 应准确表达检查范围。

## 10. 构建、部署与实现边界

前端是浏览器 SPA，生产基路径为 `/dashboard/`。Angular 静态构建产物由 convd 嵌入并提供服务；未知前端子路径回到 index.html。生产落地不需要额外的 Node 应用服务。

开发代理将 `/api`、`/actuator`、`/subscription`、`/download` 转发到 `127.0.0.1:8080`。新路由、图片、字体和静态资源需要在子路径部署及页面刷新后仍能正常加载。

正式 Angular 实现的常用命令，在 `dashboard/` 执行：

```sh
pnpm start
pnpm run check:ui
pnpm test --watch=false
pnpm build
```

当前架构检查覆盖工作台和组件实验室，禁止直接导入 Material 控件、页面深层覆盖及业务依赖实验室。生产构建预算为初始资源 900kB 警告 / 1.5MB 错误，单组件样式 8kB 错误；引入大型编辑器或图形库前需评估体积。

复用现有组件和交互时，应单独核对编排字段及 API 接入范围。

## 11. 源码依据与补充资料

下面路径供有仓库访问权限的实施者核对；设计原型不需要读取它们才能理解本文。

| 内容 | 来源 |
| --- | --- |
| 路由、技术版本、构建配置 | [app.routes.ts](../dashboard/src/app/app.routes.ts)、[package.json](../dashboard/package.json)、[angular.json](../dashboard/angular.json) |
| 工作台布局与命令 | [plan-board.html](../dashboard/src/app/page/plan-board/plan-board.html)、[plan-board.ts](../dashboard/src/app/page/plan-board/plan-board.ts) |
| 会话、草稿和异步状态 | [plan-board.service.ts](../dashboard/src/app/service/plan-board.service.ts) |
| API 服务与模型 | [plan-board-api.service.ts](../dashboard/src/app/service/plan-board-api.service.ts)、[API 模型](../dashboard/src/app/common/model/api/plan-board.ts) |
| 存量工作台领域模型与报告（仅迁移参考） | [plan.ts](../dashboard/src/app/common/model/core/plan.ts)、[evaluation.ts](../dashboard/src/app/common/model/core/evaluation.ts) |
| 输入身份、选择和引用 | [board-operations.ts](../dashboard/src/app/page/plan-board/board-operations.ts) |
| 共享组件边界 | [Shared UI README](../dashboard/src/app/page/shared/ui/README.md)、[架构检查](../dashboard/scripts/check-ui-architecture.mjs) |
| 外观与变量 | [ui-theme.ts](../dashboard/src/app/common/model/ui-theme.ts)、[UIThemeService](../dashboard/src/app/service/ui-theme.ts)、[_ui-kit.scss](../dashboard/src/styles/_ui-kit.scss) |
| 本地目录操作 | [local-fs.service.ts](../dashboard/src/app/service/local-fs.service.ts) |
| 后端工作台 API | [workbench.rs](../crates/convd/src/server/router/api/workbench.rs)、[workbench-api.md](workbench-api.md) |
| 编辑器当前契约 | [Plan](plan.md)、[JSON 示例](plan-example.json)、[Rust 模型](../crates/convertor-model/src/plan.rs) |
| 选择器匹配与规则选择 | [selector.rs](../crates/convertor-model/src/plan/selector.rs)、[rule.rs](../crates/convertor-model/src/plan/rule.rs) |
| 静态前端交付 | [frontend.rs](../crates/convd/src/server/router/frontend.rs) |
| 旧转换页面及本地差异预览 | [旧 dashboard.html](../dashboard/src/app/page/dashboard/dashboard.html)、[dashboard-preview.html](../dashboard/src/app/page/dashboard/dashboard-preview/dashboard-preview.html) |
| 存量工作台的 Profile 和依赖资料 | [profile.md](profile.md)、[node-dependencies.md](node-dependencies.md) |
