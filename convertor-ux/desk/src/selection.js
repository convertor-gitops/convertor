// A selector is kept independently of the preview. Inputs edit only literal values.
export const fields = {
  name: '名称',
  tag: '标签',
  region: '地区',
  source: '订阅源',
  protocol: '协议',
  host: '服务器',
  port: '端口',
}
export const tests = {
  has: '包含',
  is: '是',
  prefix: '开头是',
  suffix: '结尾是',
  one: '是其中之一',
}
export const negativeTests = {
  has: '不含',
  is: '不是',
  prefix: '开头不是',
  suffix: '结尾不是',
  one: '不在其中',
}
export const operators = (key) =>
  ['name', 'host'].includes(key) ? ['has', 'is', 'prefix', 'suffix', 'one'] : ['is']
export const atom = (field = 'name', value = '', not = false, test = operators(field)[0]) => ({
  field,
  test,
  value,
  not,
})
export const branch = (children = [], join = 'all') => ({ join, children, not: false })

const list = (s) =>
  s
    .split(/[,，\n]/)
    .map((t) => t.trim())
    .filter(Boolean)
export function complete(c) {
  if (c.children) return c.children.length > 0 && c.children.every(complete)
  if (c.field === 'port') return /^\d+$/.test(c.value) && Number(c.value) <= 65535
  return list(c.value).length > 0
}
export function matches(node, c) {
  let hit
  if (c.children) {
    const test = (part) => matches(node, part)
    hit = c.join === 'all' ? c.children.every(test) : c.children.some(test)
  } else {
    const a = node[c.field]
    const v = c.value.trim()
    if (c.field === 'tag') hit = node.tags.includes(v)
    else if (c.field === 'port') hit = node.port != null && node.port === Number(v)
    else if (a == null) hit = false
    else if (c.test === 'is') hit = a === v
    else if (c.test === 'has') hit = list(v).some((x) => a.includes(x))
    else if (c.test === 'prefix') hit = a.startsWith(v)
    else if (c.test === 'suffix') hit = a.endsWith(v)
    else hit = list(v).includes(a)
  }
  return c.not ? !hit : hit
}

export function phrase(c, sources) {
  if (c.children) {
    const s = c.children
      .map((child) => {
        const part = phrase(child, sources)
        return child.children && child.children.length > 1 ? '（' + part + '）' : part
      })
      .join(c.join === 'all' ? '，且' : '，或')
    return c.not ? '不满足「' + s + '」' : s
  }
  const val =
    c.field === 'source' ? (sources.find((s) => s.id === c.value)?.name ?? '已移除的订阅') : c.value
  if (c.field === 'tag') return (c.not ? '没有' : '带有') + '「' + val + '」标签'
  return fields[c.field] + (c.not ? negativeTests : tests)[c.test] + '「' + val + '」'
}

export function shortSelection(criteria, sources) {
  if (criteria.not || criteria.join === 'any' || criteria.children.some((c) => c.children))
    return phrase(criteria, sources)
  return criteria.children
    .map((c) => {
      if (c.field === 'tag' && !c.not) return c.value
      if (c.field === 'name' && c.not && c.test === 'has') return '不含「' + c.value + '」'
      return phrase(c, sources)
    })
    .join('，')
}

// Only show an "excluded" count if it is meaningful for this expression.
// E.g. 6 tagged candidates minus 2 explicitly excluded ones, never 63 minus 4.
export function evaluate(nodes, criteria) {
  if (!criteria) return { chosen: nodes, excluded: [] }
  const chosen = [],
    excluded = []
  const negatives = criteria.children.filter((c) => c.not)
  const positives = criteria.children.filter((c) => !c.not)
  const showExclusions = !criteria.not && criteria.join === 'all' && negatives.length > 0
  for (const node of nodes) {
    if (matches(node, criteria)) chosen.push(node)
    else if (showExclusions && positives.every((c) => matches(node, c))) {
      const failed = negatives.find((c) => !matches(node, c))
      if (failed) excluded.push({ node, reason: { ...failed, not: false } })
    }
  }
  return { chosen, excluded }
}
