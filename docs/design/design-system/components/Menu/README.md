菜单：一个列表框，白底描边 + 3px 底托 + 柔影，项圆角 4，当前项加粗打勾，悬停 / 键盘聚焦铺 `highlight` 底。方向键移动焦点，Enter / 空格选择，Escape 调用 `onClose`。

**何时用**：Dropdown 点开后的选项列表；也可做右键 / 更多菜单。

**使用方提供**：`items`（每项 `value`、`label`，可选 `hint`——右侧等宽关键字，`note`——右侧一句白话例子，`selected`，`onSelect`），整体的 `onSelect(value, item)` 或每项的 `onSelect`；`onClose`；定位（`style` 里给 `position` / `left` / `top`，菜单自己不定位）；展开在上方时给 `direction="up"`，右对齐给 `align="right"`，让缩放动画从正确的角落出来。`autoFocus` 让打开时焦点落到当前项。

**不要**：超过 300px 宽（会被截断，想想是不是该用 Input）；一项同时给 `hint` 和 `note`；用它做分组或多选（那是 GroupMenu）。

