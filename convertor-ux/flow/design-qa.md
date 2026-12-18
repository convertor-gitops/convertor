# Convertor · 分流规则、规则匹配和订阅

[工作台](http://127.0.0.1:5284/) · [单文件版](../Convertor%20规则列表.html) · [并排检查](review-workbench/pairs.html) · [对照长图](review-workbench/paired.jpg) · [上版记录](design-qa-list.md)

## 从首页开始

- [方案首页](review-workbench/rules-final.jpg)只保留逐行的规则集和策略。末行固定为 `FINAL`，新方案的默认策略是 `DIRECT`。移动其他规则不能越过它，主动替换的兜底策略会随方案保存。
- 点顶栏「规则匹配」或按 `/`，再点[批量示例](review-workbench/batch-final.jpg)。前两行分别命中 YouTube 与 GitHub，第三行走 FINAL。选择一行能查看[匹配过程](review-workbench/match-final.jpg)、更改策略或定位回列表。可以从未命中的域名创建独立规则。
- 域名、URL、IPv4 和 IPv6 均可输入。[请求信息](review-workbench/request-final.jpg)按需展开，应用于本批目标。规则集编辑器可添加 16 种匹配条件，包括本地规则集引用。查看过程可区分未匹配、缺少信息和优先级靠后的重叠规则。
- [订阅卡片](review-workbench/cards-final.jpg)显示来源、流量、到期时间、预览更新时间、三端地址状态及节点数。点节点数可筛选节点，点客户端名可直接编辑对应地址。
- 「订阅 → 添加自建节点」在选择协议后显示[交集](review-workbench/node-final.jpg)、[Surge](review-workbench/surge-final.jpg)、[Mihomo](review-workbench/mihomo-final.jpg) 和 [SR 专属](review-workbench/sr-final.jpg)。两端共享字段在对应分组联动。可按客户端的原始字段名查找，也可手动追加原生字段。

## 实际检查

首页和订阅页分别用改动前与改动后的截图在 842 × 947 CSS 像素视口下等比核对。对照图最后一排的匹配视图有滚动条，截图为 831 × 935 像素。逐项检查了导航、顶栏、内容起始位置、Manrope 与中文系统字体、行距、图标、箭头、末行和卡片操作区。详情入口移到顶栏后，首页 8 条规则在该窗口仍全部可见。

首轮切换客户端时弹窗高度会随字段量改变。修正后四组的弹窗宽 630、高 812，标签栏上沿均位于 298.5 CSS 像素处，内容可以单独滚动。用示例值核对了字段搜索、两端共用的出站接口值、追加原生字段与重新编辑。服务器输入混入端口时会提示，带方括号的 IPv6 节点可以添加。

在 390 × 844 视口检查了[订阅卡片](review-workbench/phone-cards.jpg)、[VLESS 字段](review-workbench/phone-node.jpg)、[批量结果](review-workbench/phone-match.jpg)及[返回后的高亮行](review-workbench/phone-list.jpg)。弹窗没有横向溢出，底部按钮可见。当前范围未发现未解决的 P0、P1 或 P2 视觉问题。

`npm test` 通过 28 项测试，含 24 项工作台逻辑测试与 4 项打包测试。字段测试遍历 35 个协议选项，核对表内字段的分组、别名和可达性。修正了嵌套参数名混入内部标记、IP 被当作域名保存等问题。`npm run standalone` 已构建，复制到上级的单文件与静态服务测试文件按字节一致。已从当前项目目录启动工作台预览，最终检查未见应用控制台报错。

## 数据与版本范围

本轮是交互原型。订阅流量、节点和刷新使用本地样本，未连接生产服务。规则按当前方案依次计算，公网地区、ASN 和域名解析结果需要手动补充。没有在三个真实客户端或手机真机上执行配置。试用链接只保留订阅主机名，默认排除识别出的节点凭据和追加的原生字段。勾选完整 JSON 后下载的文件可能含明文凭据。

字段按协议整合，参考 [Surge 手册](https://manual.nssurge.com/policies/overview.html)、[Mihomo 节点文档](https://wiki.metacubex.one/config/proxies/) 和 [Mihomo 解析器](https://github.com/MetaCubeX/mihomo/blob/Meta/adapter/parser.go)。Shadowrocket 参考[社区手册](https://github.com/LOWERTOP/Shadowrocket/wiki)和[配置示例](https://github.com/LOWERTOP/Shadowrocket/blob/main/lazy.conf)。未找到涵盖所有版本的官方字段清单，无法确认所有客户端版本的字段均已覆盖。规则类型参考 [Surge 规则说明](https://manual.nssurge.com/rules/overview.html)和 [Mihomo 路由规则](https://wiki.metacubex.one/config/rules/)。

final result: passed
