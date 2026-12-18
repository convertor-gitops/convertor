# Convertor 设计稿 — entire project

This project’s pages, files, and uploads as this browser tab had them at export.
Anything left out is listed below.

## Contents

### 编排 · 卡片和线

- `Cards.dc.html` — 编排 · 卡片和线
- `Split.dc.html` — 编排 · 分栏
- `Bench.dc.html` — 编排 · 台面

### 编排 · 三种样子

- `Seats.dc.html` — 座位图
- `Lines.dc.html` — 线路图
- `Page.dc.html` — 一页纸

### 编排 · 新方向

- `Playground.dc.html` — 编排 · 色块（上一版）
- `Blueprint.dc.html` — 编排 · 蓝图

### 工作台

- `Main.dc.html` — 主界面
- `S-ListHeader.dc.html` — S-ListHeader · 列表标题
- `S-Condition.dc.html` — S-Condition · 条件行
- `S-SubscriptionForm.dc.html` — S-SubscriptionForm · 订阅表单
- `S-Section.dc.html` — S-Section · 节点列表
- `S-RuleTable.dc.html` — S-RuleTable · 只读规则表
- `S-Issue.dc.html` — S-Issue · 健康提示

### 归档 · Material 版

- `archive/Main.dc.html` — Material 版 · 主界面
- `archive/Spec.dc.html` — Material 版 · 规范

### 探索 · 条件区

- `Cond-0.dc.html` — 条件区 · 现状（对照）
- `Cond-A.dc.html` — 条件区 · A 一句话
- `Cond-B.dc.html` — 条件区 · B 胶囊输入框
- `Cond-C.dc.html` — 条件区 · C 表格
- `Cond-D.dc.html` — 条件区 · D 提纲
- `Cond-E.dc.html` — 条件区 · E 摘要胶囊 + 弹层
- `Cond-F.dc.html` — 条件区 · F 一段文字
- `Cond-G.dc.html` — 条件区 · G 指给它看
- `Cond-H.dc.html` — 条件区 · H 筛选栏
- `Cond-I.dc.html` — 条件区 · I 磁贴
- `Cond-J.dc.html` — 条件区 · J 清单 + 检查器

### Other files

- `canvas.json` — the canvas: its pages, where each artboard sits, its notes and shapes
- `ds/convertor/components/bundle.css`
- `ds/convertor/components/bundle.js`
- `ds/convertor/tokens.css`
- `ds/convertor/tokens.json`
- `_runtime/` — what runs the pages in a browser; not part of the design

## Viewing

To view a page, start a local web server in this folder (for example `python3 -I -m http.server`), then open an artboard’s `.dc.html` file through it. Opening the file directly may not work, because some browsers block its scripts.

## Left out of this export

The export never includes hidden files (files whose names start with a dot) or
files the editor keeps for its own use.
