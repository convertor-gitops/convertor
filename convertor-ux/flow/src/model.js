import { validateClause, usesRule, ruleSource } from './matching.js'
import { nodeProtocols, portableNode } from './node-schema.js'
export const clients = ['Surge', 'Shadowrocket', 'Mihomo']
export const modes = ['自动测速', '手动选择', '故障转移', '负载均衡']
export const colors = {
  ember: { ink: '#de5252', line: '#f47770', soft: '#ffedec', name: '珊瑚红' },
  violet: { ink: '#7944e1', line: '#9565f5', soft: '#f1ebff', name: '紫罗兰' },
  ocean: { ink: '#2868e5', line: '#4488f8', soft: '#e7f1ff', name: '海蓝' },
  mint: { ink: '#058561', line: '#12bc8b', soft: '#def8ef', name: '薄荷绿' },
  sunset: { ink: '#b46412', line: '#efa23b', soft: '#fff2db', name: '琥珀' },
  ink: { ink: '#495363', line: '#8895aa', soft: '#edf0f5', name: '石板灰' },
  cyan: { ink: '#0d8195', line: '#15bad5', soft: '#e0f8fc', name: '湖蓝' },
  rose: { ink: '#cc4382', line: '#ec7eaa', soft: '#fdeaf4', name: '蔷薇' },
}
export const regionNames = [
  '香港',
  '日本',
  '新加坡',
  '美国',
  '台湾',
  '韩国',
  '英国',
  '德国',
  '法国',
  '加拿大',
  '其他',
]
export const protocols = nodeProtocols
export const fieldNames = {
  tag: '标签',
  name: '名称',
  region: '地区',
  protocol: '协议',
  source: '来源',
  host: '服务器',
  port: '端口',
}
export const operations = {
  has: '包含',
  notHas: '不含',
  eq: '是',
  ne: '不是',
  start: '开头是',
  end: '结尾是',
  one: '属于',
  none: '不属于',
}
export const optionsFor = (key) =>
  ['name', 'host'].includes(key)
    ? ['has', 'notHas', 'eq', 'ne', 'start', 'end', 'one', 'none']
    : ['eq', 'ne']
export const atom = (key = 'name', value = '', op = optionsFor(key)[0]) => ({ key, value, op })
export const all = (terms = []) => ({ logic: 'all', terms })
export const uid = () => crypto.randomUUID()
export const row = (id, name, target, domains, icon = 'globe') => ({ id, name, target, domains, icon })
export function makeGroup(id, name, color, icon = 'layers', where = all(), mode = modes[0]) {
  return { id, name, color, icon, mode, where, includeNodes: true, refs: [] }
}
export const builtins = [
  { id: 'local', name: '直连', code: 'DIRECT', color: 'mint', icon: 'earth' },
  { id: 'block', name: '拒绝', code: 'REJECT', color: 'ember', icon: 'ban' },
]
export const groupRef = (id) => ({ kind: 'group', id })
export const builtinRef = (id) => ({ kind: 'builtin', id })
export const proxyRef = ({ source, name, rawName }) => ({ kind: 'proxy', source, name: rawName ?? name })
export const policyTypes = { builtin: '内置策略', group: '策略组', proxy: '单个节点' }

export function samePolicy(a, b) {
  if (!a || !b || a.kind !== b.kind) return false
  return a.kind === 'proxy' ? a.source === b.source && a.name === b.name : a.id === b.id
}

// Never keep a list position as the identity of a single node. A refresh may
// reorder a source, and a different source may supply the exact same name.
export function policyInfo(plan, target, nodes) {
  if (target.kind === 'group') return plan.groups.find((g) => g.id === target.id)
  if (target.kind === 'builtin') return builtins.find((g) => g.id === target.id)
  if (target.kind !== 'proxy') return null
  const matches = nodes.filter((n) => samePolicy(proxyRef(n), target))
  const source = plan.sources.find((s) => s.id === target.source)
  return {
    name: nodeName(source?.prefix, target.name),
    from: source?.name,
    icon: 'server',
    color: 'cyan',
    issue: matches.length > 1 ? '同名节点' : matches.length === 0 ? '未匹配' : '',
  }
}
export function proxyUsers(plan, source, name) {
  return plan.rules.filter(
    ({ target }) =>
      target.kind === 'proxy' && target.source === source && (name === undefined || target.name === name),
  )
}
export const ruleTitle = (plan, rule) => (rule.id === 'rest' ? 'FINAL' : rule.name)
export const policyName = (rule, policy) => (rule.id === 'rest' && policy.code ? policy.code : policy.name)

export const serviceInfo = [
  ['youtube', 'YouTube', ['youtube.com', 'youtu.be', 'googlevideo.com', 'ytimg.com']],
  ['netflix', 'Netflix', ['netflix.com', 'nflxvideo.net', 'netflix.net']],
  ['spotify', 'Spotify', ['spotify.com', 'scdn.co']],
  ['github', 'GitHub', ['github.com', 'githubusercontent.com', 'github.io']],
  ['telegram', 'Telegram', ['telegram.org', 't.me']],
  ['discord', 'Discord', ['discord.com', 'discord.gg']],
  ['steam', 'Steam', ['steampowered.com', 'steamcommunity.com']],
  ['claude', 'Claude', ['claude.ai', 'anthropic.com']],
  ['apple', 'Apple', ['apple.com', 'icloud.com']],
  ['bilibili', '哔哩哔哩', ['bilibili.com', 'b23.tv']],
]
export function getService(input) {
  const key = input.toLowerCase().trim()
  return serviceInfo.find(([id, name, ds]) => id === key || name.toLowerCase() === key || ds.includes(key))
}

export function exampleSource(id, name, backup = false) {
  const counts = backup ? [4, 4, 3, 5, 3, 2] : [12, 8, 7, 9, 4, 2]
  const nodes = counts.flatMap((n, i) =>
    Array.from({ length: n }, (_, j) => {
      const serial = String(j + 1).padStart(2, '0')
      const media = (i === 0 || i === 1) && j < (backup ? 1 : 2)
      const name = regionNames[i] + ' ' + serial + (media ? ' · 影音' : '') + (backup ? ' · 备用' : '')
      return {
        name,
        region: regionNames[i],
        protocol: protocols[(i + j) % 4],
        port: [443, 8443, 443][j % 3],
        host:
          ['hk', 'jp', 'sg', 'us', 'tw', 'kr'][i] + serial + '.' + (backup ? 'b' : 'a') + '.example.test',
      }
    }),
  )
  const example = id === 'main' || id === 'backup'
  const host = backup ? 'beichen.example.test' : 'xinghai.example.test'
  return {
    id,
    name,
    nodes,
    sample: backup ? 'backup' : 'main',
    links: example ? { Surge: host, ...(backup ? {} : { Shadowrocket: host }), Mihomo: host } : {},
    prefix: { text: '', sep: 'bar' },
    ownRules: false,
  }
}
export function newPlan(empty = false) {
  const base = makeGroup('base', '全部节点', 'sunset', 'compass')
  const fallback = row('rest', 'FINAL', builtinRef('local'), [], 'rest')
  if (empty) return { name: '新方案', sources: [], tags: [], rules: [fallback], groups: [base] }
  const service = (icon, target) => {
    const [, name, domains] = getService(icon)
    return row(icon, name, target, domains, icon)
  }
  return {
    name: '日常方案',
    sources: [exampleSource('main', '星海'), exampleSource('backup', '北辰', true)],
    tags: [{ id: 'stream', name: '流媒体', where: all([atom('name', '影音')]) }],
    groups: [
      makeGroup(
        'media',
        '影音专线',
        'violet',
        'film',
        all([atom('tag', 'stream'), atom('name', '备用', 'notHas')]),
      ),
      makeGroup(
        'daily',
        '日常代理',
        'ocean',
        'zap',
        all([atom('region', '香港'), atom('name', '备用', 'notHas')]),
      ),
      base,
    ],
    rules: [
      row(
        'ads',
        '广告与追踪',
        builtinRef('block'),
        ['doubleclick.net', 'googleadservices.com', 'adservice.google.com', 'googlesyndication.com'],
        'shield',
      ),
      service('youtube', groupRef('media')),
      service('netflix', groupRef('media')),
      service('spotify', groupRef('media')),
      service('github', groupRef('daily')),
      service('telegram', proxyRef({ source: 'main', name: '香港 03' })),
      row(
        'china',
        '国内网站',
        builtinRef('local'),
        [
          'cn',
          'baidu.com',
          'qq.com',
          'taobao.com',
          'jd.com',
          'bilibili.com',
          'weixin.com',
          'zhihu.com',
          '163.com',
          'weibo.com',
        ],
        'home',
      ),
      fallback,
    ],
  }
}

export { domainOf, decide } from './matching.js'
export function reorder(rules, id, index) {
  const from = rules.findIndex((r) => r.id === id)
  if (from === -1 || id === 'rest') return rules
  const next = [...rules]
  const [r] = next.splice(from, 1)
  next.splice(Math.max(0, Math.min(index, next.length - 1)), 0, r)
  return next
}
const parts = (str) =>
  str
    .split(/[,，\n]/)
    .map((v) => v.trim().toLowerCase())
    .filter(Boolean)
export function accepts(n, expr) {
  if (expr.terms) {
    const check = (t) => accepts(n, t)
    const pass = expr.logic === 'all' ? expr.terms.every(check) : expr.terms.some(check)
    return expr.not ? !pass : pass
  }
  const { key, op } = expr
  const value = expr.value.trim().toLowerCase()
  const actual = String(n[key] ?? '').toLowerCase()
  const equals =
    key === 'tag'
      ? n.tags.includes(expr.value)
      : key === 'port'
        ? Number(actual) === Number(value)
        : actual === value
  switch (op) {
    case 'eq':
      return equals
    case 'ne':
      return !equals
    case 'has':
      return parts(value).some((v) => actual.includes(v))
    case 'notHas':
      return parts(value).every((v) => !actual.includes(v))
    case 'one':
      return parts(value).includes(actual)
    case 'none':
      return !parts(value).includes(actual)
    case 'start':
      return actual.startsWith(value)
    case 'end':
      return actual.endsWith(value)
    default:
      return false
  }
}
export function validExpr(expr) {
  if (expr.terms) return expr.terms.every((t) => (!t.terms || t.terms.length) && validExpr(t))
  if (expr.key === 'port') return /^\d{1,5}$/.test(expr.value) && +expr.value <= 65535
  return parts(expr.value).length > 0
}
export function termValue(t, plan) {
  if (t.key === 'tag') return plan.tags.find((i) => i.id === t.value)?.name || '标签已移除'
  if (t.key === 'source') return plan.sources.find((i) => i.id === t.value)?.name || '来源已移除'
  return t.value
}
export function summary(expr, plan) {
  if (!expr.terms) {
    const v = termValue(expr, plan)
    if (expr.key === 'tag') return (expr.op === 'eq' ? '带有' : '不带') + '「' + v + '」标签'
    return fieldNames[expr.key] + operations[expr.op] + '「' + v + '」'
  }
  if (!expr.terms.length) return '全部节点'
  const s = expr.terms
    .map((t) => (t.terms ? '（' + summary(t, plan) + '）' : summary(t, plan)))
    .join(expr.logic === 'all' ? '，且' : '，或')
  return expr.not ? '排除满足以下条件的节点 ' + s : s
}
export const separators = { bar: '｜', dot: ' · ', dash: ' - ', space: ' ', none: '' }
export function nodeName(prefix, name) {
  const text = prefix?.text.trim()
  return text ? text + (separators[prefix.sep] ?? separators.bar) + name : name
}

// Keep the upstream name as identity. Preprocessing changes only the preview.
export function sourceNodes(source, client) {
  if (client && !source.custom && !source.links[client]) return []
  return source.nodes.map((node, k) => {
    const n = {
      ...node,
      rawName: node.name,
      name: nodeName(source.prefix, node.name),
      source: source.id,
      from: source.name,
      id: source.id + ':' + k,
      tags: [],
    }
    if (source.exclude?.terms.length && accepts(n, source.exclude)) n.reason = source.exclude
    return n
  })
}
export function sample(plan, client) {
  return plan.sources.flatMap((s) =>
    sourceNodes(s, client)
      .filter((n) => !n.reason)
      .map((n) => {
        n.tags = plan.tags.filter((t) => accepts(n, t.where)).map((t) => t.id)
        return n
      }),
  )
}
export function evaluate(nodes, expr) {
  const included = [],
    excluded = []
  const neg = (t) => t.not || ['ne', 'notHas', 'none'].includes(t.op)
  const explain = expr.logic === 'all' && !expr.not
  for (const n of nodes) {
    if (accepts(n, expr)) included.push(n)
    else if (explain && expr.terms.filter((t) => !neg(t)).every((t) => accepts(n, t))) {
      const failure = expr.terms.find((t) => neg(t) && !accepts(n, t))
      if (failure)
        excluded.push({
          ...n,
          reason: { ...failure, not: false, op: { ne: 'eq', notHas: 'has', none: 'one' }[failure.op] },
        })
    }
  }
  return { included, excluded }
}
export const reaches = (groups, start, id, seen = new Set()) => {
  if (start === id) return true
  if (seen.has(start)) return false
  seen.add(start)
  return groups.find((g) => g.id === start)?.refs?.some((ref) => reaches(groups, ref, id, seen)) || false
}
export function references(expr, key, id) {
  return expr.terms ? expr.terms.some((t) => references(t, key, id)) : expr.key === key && expr.value === id
}
export function groupUsers(plan, g) {
  const r = plan.rules.filter((r) => samePolicy(r.target, groupRef(g.id))).map((r) => r.name)
  return [...r, ...plan.groups.filter((other) => other.refs?.includes(g.id)).map((i) => i.name)]
}

export function publicPlan(plan) {
  return {
    ...plan,
    sources: plan.sources.map(({ addresses, ...s }) =>
      s.custom ? { ...s, nodes: s.nodes.map(portableNode) } : s,
    ),
  }
}

export function encodePlan(plan, client = 'Surge') {
  plan = publicPlan(plan)
  const sources = plan.sources.map(({ nodes, ...rest }) => ({
    ...rest,
    ...(rest.sample ? {} : { nodes }),
  }))
  const bytes = new TextEncoder().encode(JSON.stringify({ version: 3, client, plan: { ...plan, sources } }))
  let result = ''
  for (const c of bytes) result += String.fromCharCode(c)
  return btoa(result).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')
}
export function decodePlan(text) {
  try {
    const bin = atob(text.replaceAll('-', '+').replaceAll('_', '/'))
    const { version, client, plan } = JSON.parse(
      new TextDecoder().decode(Uint8Array.from(bin, (ch) => ch.charCodeAt(0))),
    )
    if (
      ![1, 2, 3].includes(version) ||
      !clients.includes(client) ||
      !plan.name ||
      !Array.isArray(plan.groups) ||
      !Array.isArray(plan.rules) ||
      !Array.isArray(plan.tags) ||
      !Array.isArray(plan.sources)
    )
      return null
    if (version === 1) {
      // The previous local prototype used group IDs for both DIRECT/REJECT and groups.
      plan.groups = plan.groups.filter((g) => !g.builtin)
      for (const r of plan.rules)
        r.target = builtins.some((p) => p.id === r.target) ? builtinRef(r.target) : groupRef(r.target)
    }
    if (
      plan.rules.at(-1)?.id !== 'rest' ||
      plan.rules.filter((r) => r.id === 'rest').length !== 1 ||
      !plan.rules.every((r) => {
        const t = r.target
        if (!r.name || !Array.isArray(r.domains)) return false
        if (t.kind === 'builtin') return builtins.some((b) => b.id === t.id)
        if (t.kind === 'group') return plan.groups.some((g) => g.id === t.id)
        return (
          t.kind === 'proxy' &&
          typeof t.name === 'string' &&
          !!t.name &&
          plan.sources.some((s) => s.id === t.source)
        )
      })
    )
      return null
    if (
      !plan.groups.every(
        (g) =>
          Object.hasOwn(colors, g.color) &&
          g.name &&
          Array.isArray(g.refs) &&
          Array.isArray(g.where?.terms),
      )
    )
      return null
    if (new Set(plan.rules.map((r) => r.id)).size !== plan.rules.length) return null
    for (const r of plan.rules) {
      if (
        r.source !== undefined &&
        (r.id === 'rest' ||
          r.domains.length ||
          r.conditions?.length ||
          !ruleSource(r.source?.type, r.source?.value))
      )
        return null
      if (r.id === 'rest') continue
      if (/^(FINAL|MATCH)$/i.test(r.name.trim())) return null
      if (!r.domains.every((d) => typeof d === 'string' && d.length > 0)) return null
      for (const c of r.conditions || []) {
        if (!validateClause(c.type, c.value)) return null
        if (
          c.type === 'RULE-SET' &&
          (c.value === 'rest' ||
            !plan.rules.some((other) => other.id === c.value) ||
            usesRule(plan.rules, c.value, r.id))
        )
          return null
      }
    }
    for (const s of plan.sources)
      if (s.sample) s.nodes = exampleSource(s.id, s.name, s.sample === 'backup').nodes
    const final = plan.rules.at(-1)
    final.name = 'FINAL'
    final.domains = []
    delete final.conditions
    sample(plan)
    return { plan, client }
  } catch {
    return null
  }
}
