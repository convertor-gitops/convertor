分组菜单：Menu 的那个列表框，里面的项按组排。组的顶上有两种：`head`——一个能选的项，代表整组（「全部订阅」），组里的项挂在它下面、缩进一级；或者 `label`——一行只起名字作用的小标题（`overline` 的样子）。组与组之间一道细线。`multiple` 时是一组复选：每项前面一个 16px 的框，点一下勾 / 去勾，菜单不关。方向键跨组移动焦点，Enter / 空格选，Escape 调用 `onClose`。

**何时用**：Dropdown 点开后的选项有层次（一个「全部」，下面是它包含的几类，每类里是具体的项），或者要一次选好几个。选项是平的、只选一个，用 Menu。

**使用方提供**：`groups`（每组可选 `head`——代表整组的那一项，和 `items` 里的项同一个形状，或 `label`——组名，二选一；`items`——每项 `value`、`label`，可选 `hint`、`checked`、`disabled`、`onSelect`），整体的 `onSelect(value, item)` 或每项的 `onSelect`；`multiple`；`onClose`；定位（`style` 里给 `position` / `left` / `top`，和 Menu 一样自己不定位）；`direction`、`align`、`autoFocus` 同 Menu。状态在使用方：`checked` 是 `true` / `false`，`multiple` 下还可以是 `'mixed'`——这一项代表好几样东西，其中只有一部分选上了（框里是一道横线）。`multiple` 下什么时候关也由使用方定（点外面、Esc）。

**不要**：同一组又给 `head` 又给 `label`，或者有了 `head` 还在 `items` 里再放一个「全部」；只有三四个平级选项还分组；组名和组里唯一的一项同名（不给 `label`，让它成为没有标题的一段）；单选时给 `'mixed'`；把说明文字写进组名（组名是两三个字的名词）。
