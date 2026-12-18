输入框：`line` 描边 + 1px 底托，悬停描边变 `line-focus`，聚焦出 `focus-ring`。和下拉触发器、复选框是同一家族，边、底托、悬停色一致。

**何时用**：自由文本。可选值用 Dropdown + Menu；名称这类"看起来像文字"的字段用 InlineEdit。

**使用方提供**：受控的 `value` / `onChange`（或 `defaultValue`），`aria-label` 或外部 `<label>`，`placeholder` 写期望的内容而不是字段名。`mono` 给地址、链接、代码；`size="sm"` 用在条件行；`multiline` 变成等宽的多行框；校验不通过时给 `invalid`，错误原因写在旁边的文字里。

**不要**：把 placeholder 当标签；用颜色以外的方式之外单独表达错误（要有文字）。

