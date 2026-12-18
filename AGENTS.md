# Convertor

Convertor 不是单纯的订阅格式互转器，而是**面向代理客户端配置的声明式编排编译器**。

## 第一要义（最高准则）

任何架构讨论、功能设计与代码实现必须首先服从以下第一性原理（完整推导见 [docs/principles.md](docs/principles.md)）：

1. **两种配置归属的分离**
   单份客户端配置（如 `config.yaml` / `.conf`）混装了两种对立归属：
   - **归属用户（第一方，静态受控）**：宿主与网络栈设置（`port` / `tun` / `dns` / `sniffer` 等）、自建节点、策略组意图与自定义规则——**只有用户想改时才允许变**，绝不可被外部刷新覆盖。
   - **归属外部提供方（第三方上游，动态不可控）**：剥离上游越界夹带的杂项后，本质上只有**动态变动的节点**（及用户显式借用的外部规则原料）——必须按周期同步最新状态。
2. **核心编译方程与 `Plan` 的意义**
   `evaluate(Plan, Source) -> Config`
   - **`Plan`（静态规约）**：由用户（User）定义，承载归属用户的全部静态意图 + 接纳外部节点的声明式装配规则（纯数据 AST，只有用户想改时才变）。
   - **`Source`（动态配置源）**：由外部上游（Upstream）提供，剥离杂项后承载实时变动的节点（随上游周期变动）。
   - **`evaluate`（确定性编译器）**：Convertor 本身不预设策略（区别于旧版硬编码的 `convert(Source) -> Config`），每次对静态 `Plan` 与最新 `Source` 重新求值，既守住用户配置主权，又自动消化上游节点的增删改名。
3. **结构化 Selector、最小闭环与预览边界**
   - **无文本语法的类型化 Selector**：查询条件直接建模为封闭的强类型 AST，由前端做结构化表单编辑，不发明文本查询语法。
   - **前端唯一核心闭环**：`Source` 录入 + `Plan` AST 编辑器（及 `Plan ⇄ URL` 编解码）即构成完整闭环；预览只是免于盲写条件的体验辅助，**绝不可阻塞 `Plan` 的编辑与 URL 导出**。
   - **样本性与确定性（「不可信」≠「不可能」）**：`t` 时刻的预览只是快照样本，因上游可变而不能直接等同于 `t+1` 时刻的交付内容；但 `evaluate` 严格确定——**只要用户可控配置不变、`Plan` 不变、上游节点列表不变，最终给到 Surge / Mihomo 的配置就恒等不变**。
4. **三条工程准绳**
   - **机制与策略分离**：提供通用机制，不替用户预设如何使用客户端特性。
   - **最小惊讶原则**：躲不开的默认行为只取最符合直觉的确定性语义。
   - **保证良构，不保证有效**：保证语法结构合法；内容冲突显式暴露给用户消解，不静默篡改。

## 文档权威层级与采信顺序

理解或修改本项目时，严格按以下梯度采信文档，防止被过渡稿或历史过程稿误导：

1. **基石总纲与新一期架构契约（最高优先级）**：
   - [docs/principles.md](docs/principles.md) — 问题原点、第一性公理、结构化 Selector 与预览确定性边界
   - [docs/architecture.md](docs/architecture.md) — `t0 -> t1` 自适应目标推演、可插拔编排管线、无供应编排公理、一期三端（`surge` / `shadowrocket` / `mihomo`）工作流与 `1+3+2` 共 6 个交付 API 契约
2. **模型与实现文档（若与第 1 层新契约冲突以第 1 层为准）**：
   - [docs/plan.md](docs/plan.md) — `convertor-model` 的 Plan 类型树、前端 JSON 契约与[示例](docs/plan-example.json)
   - [docs/profile.md](docs/profile.md) — 公共 `Profile` 与客户端原生文档读写模型
   - [docs/node-dependencies.md](docs/node-dependencies.md) — 单层外部节点与规则依赖解析边界
   - [docs/workbench-api.md](docs/workbench-api.md) — 无状态编排工作台 API 契约
3. **视觉真源与前端过渡交接**：
   - [docs/design/README.md](docs/design/README.md) — 设计系统与界面画板导出（注意画板中的默认供应行为尚未按第一要义收敛）
   - [docs/frontend-redesign-handoff.md](docs/frontend-redesign-handoff.md) — 前端重设计过渡交接稿（若与基石总纲或核心契约冲突，以前两者为准）
4. **历史过程留档（非规范，禁止作为架构/需求依据）**：
   - `docs/progress-snapshot.md`（仅第 3 节 Mihomo 容器实测行为表可作客观事实参考）与 `docs/summary/` 均为过往未收敛的讨论记录，严禁将其中的临时方案或未决假设当作产品决策。
