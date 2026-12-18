import { builtins, clients, sourceNodes } from './model.js'

// A trial link carries hostnames. Full requests, including every optional field,
// stay together in addresses, which publicPlan omits.
export function linkRows(source, initialClient) {
  const rows = Object.keys(source?.links ?? {}).map((client) => {
    const request = source.addresses?.[client]
    if (typeof request === 'string') return { client, url: request }
    return { client, ...(request ?? { url: 'https://' + source.links[client] }) }
  })
  return rows.length ? rows : [{ client: initialClient, url: '' }]
}

export function changeClient(rows, index, client) {
  return rows.map((row, i) => {
    if (i === index) return { ...row, client }
    // Swapping clients never discards the other row's URL or credentials.
    if (row.client === client) return { ...row, client: rows[index].client }
    return row
  })
}

export function linkHost(value) {
  const url = value?.trim()
  if (!/^https?:\/\/\S+$/i.test(url) || !URL.canParse(url)) return ''
  return new URL(url).hostname
}

export function collectLinks(rows) {
  const links = {},
    addresses = {}
  if (!rows.length) return { error: '请添加至少一条链接。' }
  for (const row of rows) {
    const { client } = row
    const url = row.url.trim()
    if (!clients.includes(client) || links[client]) return { error: '每个客户端只能配置一条链接。' }
    const host = linkHost(url)
    if (!host) {
      return { error: '请填写 ' + client + ' 的完整 HTTP 或 HTTPS 地址。' }
    }
    const ua = row.ua?.trim()
    const user = row.auth?.user?.trim()
    const pass = row.auth?.pass ?? ''
    if (pass && !user) return { error: '请填写 ' + client + ' 的 Basic Auth 用户名。' }
    const query = (row.query ?? []).map(({ k, v }) => ({ k: k.trim(), v })).filter(({ k, v }) => k || v)
    if (query.some(({ k }) => !k)) return { error: '请填写 ' + client + ' 的 Query 参数名。' }
    links[client] = host
    addresses[client] = { url }
    if (ua) addresses[client].ua = ua
    if (query.length) addresses[client].query = query
    if (user) addresses[client].auth = { user, pass }
  }
  return { links, addresses }
}

// These are upstream examples, separate from the user's own groups and rules.
export function subscriptionPreview(source, client) {
  const nodes = sourceNodes(source, client)
  const host = source.links[client]
  if (!host) return { nodes, groups: [], rules: [] }
  const groups = [{ name: '节点选择', mode: '手动选择', members: nodes.map((n) => n.rawName) }]
  const rules = [
    { type: 'DOMAIN-SUFFIX', value: host, target: 'DIRECT', own: true },
    { type: 'GEOIP', value: 'CN', target: 'DIRECT', noResolve: true },
  ]
  if (source.id === 'main' || source.id === 'backup') {
    groups.push({ name: '自动选择', mode: '自动测速', members: nodes.map((n) => n.rawName) })
    groups[0].members = ['自动选择', ...groups[0].members, 'DIRECT']
    rules.push({ type: 'DOMAIN-SUFFIX', value: 'cn', target: 'DIRECT' })
  }
  if (source.id === 'main') {
    const region = (name) => nodes.filter((n) => n.region === name).map((n) => n.rawName)
    groups.push(
      { name: '香港节点', mode: '自动测速', members: region('香港') },
      { name: '美国节点', mode: '自动测速', members: region('美国') },
      { name: '流媒体', mode: '手动选择', members: ['香港节点', '美国节点'] },
    )
    rules.push(
      { type: 'DOMAIN-SUFFIX', value: 'api.' + host, target: 'DIRECT', own: true },
      { type: 'DOMAIN-KEYWORD', value: 'netflix', target: '流媒体' },
      { type: 'DOMAIN-SUFFIX', value: 'openai.com', target: '美国节点' },
      { type: 'DOMAIN-SUFFIX', value: 'telegram.org', target: '节点选择' },
    )
  }
  return { nodes, groups, rules }
}

// Cards flag clashes on the later subscription. While editing, compare the
// draft with every other source so reordering is never needed to see a clash.
export function subscriptionCards(plan, client, draft) {
  const used = new Set([...plan.groups.map((g) => g.name), ...builtins.map((b) => b.code)])
  const cards = []
  for (const source of plan.sources) {
    if (source.id === draft?.id || (!draft && !source.custom)) continue
    for (const n of sourceNodes(source, client)) if (!n.reason) used.add(n.name)
  }
  for (const source of draft ? [draft] : plan.sources) {
    if (source.custom) continue
    const preview = subscriptionPreview(source, client)
    const clashes = new Set()
    for (const n of preview.nodes) {
      if (n.reason) continue
      if (used.has(n.name)) clashes.add(n.name)
      used.add(n.name)
    }
    cards.push({ source, preview, clashes: [...clashes] })
  }
  return cards
}
