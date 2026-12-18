二维码：一段文字画成 QR 码（ISO/IEC 18004，字节模式，1–40 版自动选），内联 SVG，黑模块白底，四格静区。永远黑白，不随主题：扫码器要的是对比度。

**何时用**：把一个链接 / 一段地址交给手机——相机扫、或 App 自己的扫码。

**使用方提供**：`value`；`size`（渲染宽度 px，默认 240）；`level`（纠错 L / M / Q / H，默认 M，越高码越密）；`aria-label`。放不下（字节模式上限 2953 B，随 level 下降）时画一个带 `data-overflow` 的空框，`overflow` 可给一句说明。`QrCode.encode(value, level)` 返回矩阵（size / modules / version / bytes），给说明文字或另作绘制。

**不要**：缩到 2px 一格以下（1.5 KB 的内容要 150 格，桌面上至少 360px）；画在深色底上；给它描边以外的装饰。

