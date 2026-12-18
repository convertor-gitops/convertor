import { atom, branch, evaluate, shortSelection } from './selection.js'

export const modes = ['手动选', '自动选最快', '坏了再换', '轮流用']
const hues = ['violet', 'blue', 'teal', 'peach', 'amber', 'green']
export const clients = ['Surge', 'Shadowrocket', 'Mihomo']
const regions = [
  ['香港', 'HK', '港区'],
  ['日本', 'JP', '东京', '大阪'],
  ['新加坡', 'SG'],
  ['美国', 'US', '美区', '洛杉矶'],
  ['土耳其', 'TR'],
  ['台湾', 'TW'],
  ['韩国', 'KR'],
  ['英国', 'UK', 'GB'],
  ['德国', 'DE'],
]
export function district(name) {
  return (
    regions.find((keys) =>
      keys.some((key) =>
        /^[A-Z]+$/.test(key)
          ? new RegExp('(^|[^a-z])' + key + '([^a-z]|$)', 'i').test(name)
          : name.includes(key),
      ),
    )?.[0] || '其他地区'
  )
}

export function sampleNodes(backup = false) {
  const counts = backup ? [7, 4, 3, 5] : [14, 8, 6, 11, 3]
  const tagged = ['香港 01', '香港 02', '美国 07', '美国 08', '香港 - 备用', '美国 - 备用']
  return counts.flatMap((count, k) =>
    Array.from({ length: count }, (_, idx) => {
      const region = regions[k][0]
      const no = idx + (backup ? 31 : 1)
      const name = region + (backup && !idx ? ' - 备用' : ' ' + String(no).padStart(2, '0'))
      return {
        name,
        region,
        tags: tagged.includes(name) ? ['流媒体'] : [],
        protocol: (k + Number(backup)) % 2 ? 'SS' : 'Trojan',
        port: k === 3 ? 8443 : 443,
        host: regions[k][1].toLowerCase() + no + '.example.test',
      }
    }),
  )
}

export const newGroup = (id, name, hue, members = [], mode = 0) => ({
  id,
  name,
  hue,
  members,
  mode,
  note: '',
})
export const newRule = (id, name, to = null, fill = [], note = '') => ({ id, name, to, fill, note })
export const member = (ref, flat = false, where = null) => ({ ref, flat, where })

export function initialDoc(blank = false) {
  const fallback = newGroup('final', '默认', 'green', [member('all', true)])
  const rest = newRule('rest', '其余所有流量', 'final', ['*'])
  if (blank) return { sources: [], groups: [fallback], rules: [rest] }
  const filter = branch([atom('tag', '流媒体'), atom('name', '备用', true)])
  return {
    sources: [
      { id: 'primary', name: 'DemoLine', nodes: sampleNodes() },
      { id: 'backup', name: '备用订阅', nodes: sampleNodes(true) },
      {
        id: 'home',
        name: '我的节点',
        nodes: [
          {
            name: '东京 VPS',
            protocol: 'Snell',
            region: '日本',
            tags: ['自建'],
            host: 'tyo.example.test',
            port: 6160,
          },
          {
            name: '新加坡 VPS',
            protocol: 'Trojan',
            region: '新加坡',
            tags: ['自建'],
            host: 'sg.example.test',
            port: 443,
          },
        ],
      },
    ],
    groups: [
      newGroup('g1', '影音', 'violet', [member('all', true, filter)], 1),
      fallback,
      newGroup('g2', 'AI', 'blue', [member('R:美国')], 2),
    ],
    rules: [
      newRule('r1', '广告', 'reject', ['https://convertor.example.test/ads.list']),
      newRule('r2', '国际流媒体', 'g1', ['netflix.com', 'disneyplus.com', 'youtube.com']),
      newRule('r3', '音乐', 'g1', ['spotify.com']),
      newRule('r4', '国内网站', 'direct', ['https://convertor.example.test/china.list']),
      newRule('r5', '微软服务', 'direct', ['microsoft.com']),
      newRule('r6', 'AI 专用', null, [], '回头收集具体规则'),
      rest,
    ],
  }
}
export const byId = (list, id) => list.find((item) => item.id === id)
export const object = (doc, id) => byId(doc.groups, id) || byId(doc.rules, id)
export const builtin = (id) => id === 'direct' || id === 'reject'
export function title(doc, id) {
  if (id === 'all') return '全部节点'
  if (id === 'direct') return '直连'
  if (id === 'reject') return '拒绝'
  if (id.startsWith('R:')) return id.slice(2)
  return object(doc, id)?.name || '未命名'
}
export const whereName = (doc, m) => {
  if (!m.where) return title(doc, m.ref)
  const scope = m.ref === 'all' ? '' : title(doc, m.ref) + ' · '
  return scope + shortSelection(m.where, doc.sources)
}
export function availableNodes(doc) {
  return doc.sources.flatMap((s) =>
    s.nodes.map((node, i) => ({ ...node, source: s.id, sourceName: s.name, key: s.id + '/' + i })),
  )
}
export function preview(doc) {
  const all = availableNodes(doc)
  const cache = new Map([['all', all]])
  function pool(ref) {
    if (cache.has(ref)) return cache.get(ref)
    if (ref.startsWith('R:')) return all.filter((n) => n.region === ref.slice(2))
    const group = byId(doc.groups, ref)
    if (!group) return []
    cache.set(ref, [])
    const seen = new Map()
    for (const m of group.members) {
      for (const node of evaluate(pool(m.ref), m.where).chosen) seen.set(node.key, node)
    }
    cache.set(ref, [...seen.values()])
    return cache.get(ref)
  }
  return { all, pool, inspect: (m) => evaluate(pool(m.ref), m.where) }
}

// Adjacent rules can share a single displayed row. Their actual order remains unchanged.
export function rowsOf(doc) {
  const rows = []
  for (const rule of doc.rules) {
    if (!rule.to) continue
    const tail = rows.at(-1)
    if (rule.id !== 'rest' && tail?.to === rule.to) tail.rules.push(rule)
    else rows.push({ id: rule.id, to: rule.to, rules: [rule] })
  }
  return rows
}
export function materials(doc, all) {
  const present = new Set(all.map((n) => n.region))
  const out = regions
    .map((r) => r[0])
    .concat('其他地区')
    .filter((r) => present.has(r))
    .map((r) => 'R:' + r)
  for (const g of doc.groups) {
    for (const m of g.members) if (m.ref.startsWith('R:') && !out.includes(m.ref)) out.push(m.ref)
    if (
      !doc.rules.some((r) => r.to === g.id) &&
      doc.groups.some((other) => other.members.some((m) => m.ref === g.id))
    )
      out.push(g.id)
  }
  for (const r of doc.rules) if (r.to?.startsWith('R:') && !out.includes(r.to)) out.push(r.to)
  return [...out, 'all', 'direct', 'reject']
}
export const looseObjects = (doc, shelf) => [
  ...doc.groups.filter((g) => !doc.rules.some((r) => r.to === g.id) && !shelf.includes(g.id)),
  ...doc.rules.filter((r) => !r.to),
]

export function canAdd(doc, parent, child) {
  const visited = new Set()
  function reaches(ref) {
    if (ref === parent) return true
    if (visited.has(ref)) return false
    visited.add(ref)
    return !!byId(doc.groups, ref)?.members.some((m) => reaches(m.ref))
  }
  return (
    !!byId(doc.groups, parent) &&
    !byId(doc.rules, child) &&
    !byId(doc.groups, parent).members.some((m) => m.ref === child && !m.where) &&
    !reaches(child)
  )
}

// A click never rewires a finished rule by accident. Dragging explicitly, or using
// the rule's "改去向" command, can change an existing connection.
export function pairing(doc, a, b, drag = false) {
  if (!a || !b || a === b) return
  const ar = byId(doc.rules, a),
    br = byId(doc.rules, b)
  const ag = byId(doc.groups, a),
    bg = byId(doc.groups, b)
  if (ar && br) return
  if (ar || br) {
    const r = ar || br,
      target = ar ? b : a
    if (target === 'all' || r.to === target || (!drag && (r.to || !ar))) return
    return { rule: r.id, target, label: r.to ? '改走这里' : '连上' }
  }
  if ((!ag && !bg) || (ag && bg && !drag)) return
  const group = bg ? b : a,
    child = bg ? a : b
  if (canAdd(doc, group, child)) return { group, child, label: '加入' + title(doc, group) }
}

export function connect(doc, ruleId, target) {
  const r = byId(doc.rules, ruleId)
  if (!r || !target || byId(doc.rules, target) || target === 'all') return
  const isDraft = !r.to
  r.to = target
  if (isDraft) {
    doc.rules.splice(doc.rules.indexOf(r), 1)
    doc.rules.splice(doc.rules.length - 1, 0, r)
  }
}
export function placeRow(doc, rowId, offset) {
  const rows = rowsOf(doc).filter((r) => r.id !== 'rest')
  const from = rows.findIndex((r) => r.id === rowId)
  if (from < 0) return
  const at = Math.min(rows.length - 1, Math.max(0, from + offset))
  rows.splice(at, 0, ...rows.splice(from, 1))
  doc.rules = [
    ...rows.flatMap((row) => row.rules),
    ...doc.rules.filter((r) => !r.to),
    byId(doc.rules, 'rest'),
  ]
}
export function remove(doc, id) {
  if (id === 'rest' || byId(doc.rules, 'rest').to === id) return
  doc.rules = doc.rules.filter((r) => r.id !== id)
  doc.groups = doc.groups.filter((g) => g.id !== id)
  doc.rules.forEach((r) => {
    if (r.to === id) r.to = null
  })
  doc.groups.forEach((g) => {
    g.members = g.members.filter((m) => m.ref !== id)
  })
}
export function nextHue(doc) {
  const count = (h) => doc.groups.filter((g) => g.hue === h).length
  return [...hues].sort((a, b) => count(a) - count(b))[0]
}
export function findItems(doc, shelf, query) {
  const q = query.trim(),
    lower = q.toLowerCase()
  const hits = []
  const ids = new Set([...shelf, ...doc.groups.map((g) => g.id), ...doc.rules.map((r) => r.id)])
  for (const id of ids) {
    const name = title(doc, id),
      g = byId(doc.groups, id),
      r = byId(doc.rules, id)
    const aliases = id.startsWith('R:') ? regions.find((a) => a[0] === name) || [] : []
    const allNames = [name, ...aliases]
    if (r) allNames.push(...r.fill)
    if (g) allNames.push(...g.members.filter((m) => m.where).map((m) => whereName(doc, m)))
    if (q && allNames.some((n) => n.toLowerCase().includes(lower)))
      hits.push({
        id,
        name,
        kind: g ? '策略组' : r ? '规则集' : id.startsWith('R:') ? '地区' : '',
        hue: g?.hue,
      })
  }
  const options = hits
    .sort(
      (a, b) =>
        Number(b.name.toLowerCase().startsWith(lower)) - Number(a.name.toLowerCase().startsWith(lower)),
    )
    .slice(0, 6)
  if (q) {
    const groupName = q.replace(/策略组$/, '').trim() || q
    if (!doc.groups.some((g) => g.name.toLowerCase() === groupName.toLowerCase()))
      options.push({ create: 'group', name: groupName, kind: '新策略组' })
    if (!doc.rules.some((r) => r.name.toLowerCase() === lower))
      options.push({ create: 'rule', name: q, kind: '新规则集' })
  }
  return options
}
