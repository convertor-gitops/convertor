# Convertor 设计资料

视觉的唯一来源是 claude.ai 上的两份作品，这里是它们的本地导出（导出于 2026-11-23）。改设计去线上改，改完重新导出覆盖这里。

| 目录 | 线上作品 | 内容 |
| --- | --- | --- |
| [design/](design/) | [Convertor 设计稿](https://claude.ai/artifact/FxUMdCbH1WqcWxLTTUDfc6) | 工作台主界面、6 个组件画板、条件区 A–J 探索稿、Material 版归档；`ds/convertor/` 是画布里装的设计系统快照，`_runtime/` 是运行页面用的 React 和查看器 |
| [design-system/](design-system/) | [Convertor 设计系统](https://claude.ai/artifact/79GnS83Tfo8fYSQ5aprNLi) | 总规范 [README](design-system/README.md)、令牌（`tokens.json` / `tokens.css`）、20 个原子组件和封面（`components/<名字>/README.md` + `preview.html`）、`bundle.css` / `bundle.js` / `index.d.ts`；`api/` 是设计系统自动生成的令牌表和组件 API 文档 |

`design/ds/convertor/` 里的 `bundle.*` 和 `tokens.json` 与 `design-system/` 里的逐字节相同。

画板用于核对视觉和交互。编辑器的字段、选项、嵌套及保存格式以 [Plan 契约](../plan.md) 和 [JSON 示例](../plan-example.json) 为准。另见[选择器交互说明](claude-design-selector.md)和[前端交接](../frontend-redesign-handoff.md)。

## 本地查看

在仓库根目录起一个静态服务器（直接双击文件会被浏览器拦脚本）：

```bash
python3 -m http.server 8765 --bind 127.0.0.1 --directory docs/design
```

- 设计稿：<http://127.0.0.1:8765/design/Main.dc.html>，其余画板见 [design/README.md](design/README.md) 的清单。
- 设计系统：<http://127.0.0.1:8765/design-system/>，所有组件的预览排在一页，可切亮暗。

`design-system/index.html` 是这里补的预览页，不在导出里：导出的 `preview.html` 只是片段，设计系统应用渲染时才注入样式和脚本，这个页按同样顺序注入。React 借用 `design/_runtime/`，缺了走 jsDelivr。

## 重新导出

线上作品右上角「分享 → 更多格式 → ZIP」。两种作品的包结构不同：

| 作品 | 文件名 | 包内结构 | 放法 |
| --- | --- | --- | --- |
| 设计稿 | `Convertor 设计稿-project.zip` | 文件直接在根上 | 解压进 `design/` |
| 设计系统 | `Convertor 设计系统.zip` | 外面套一层 `Convertor 设计系统/` | 把这层里面的内容解压进 `design-system/`，保留 `index.html` |

设计稿多出的 `-project` 是 Design 类型的导出代码写死的：ZIP 固定叫 `<标题>-project.zip`，包太大要分包时再加 `-1-of-N`；它的 PDF 导出只选了部分画板时才用 `<标题>-selection`。设计系统的 ZIP 直接用标题。
