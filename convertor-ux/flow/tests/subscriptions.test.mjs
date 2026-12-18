import { test } from 'node:test'
import assert from 'node:assert/strict'
import {
  all,
  atom,
  clients,
  decodePlan,
  encodePlan,
  newPlan,
  nodeName,
  policyInfo,
  proxyRef,
  publicPlan,
  sample,
} from '../src/model.js'
import {
  changeClient,
  collectLinks,
  linkRows,
  subscriptionCards,
  subscriptionPreview,
} from '../src/subscription.js'

const surge = {
  client: 'Surge',
  url: 'https://example.test/sub?token=private-token',
  ua: 'demo-agent',
  query: [
    { k: 'key', v: 'value-1' },
    { k: 'key', v: 'value-2' },
  ],
  auth: { user: 'demo-user', pass: ' secret ' },
}

test('client rows keep ordered parameters and credentials together through a swap and edit', () => {
  const rows = [surge, { client: 'Mihomo', url: 'https://other.example.test/config' }]
  const swapped = changeClient(rows, 1, 'Surge')
  const saved = collectLinks(swapped)
  assert.deepEqual(saved.links, { Mihomo: 'example.test', Surge: 'other.example.test' })
  assert.deepEqual(linkRows(saved), [
    { ...surge, client: 'Mihomo' },
    { ...rows[1], client: 'Surge' },
  ])
  assert.deepEqual(linkRows(collectLinks([rows[1]])), [rows[1]])
  assert.equal(rows[0].client, 'Surge')
})

test('a subscription requires a valid URL for every distinct client, optional fields can be cleared', () => {
  assert.ok(collectLinks([]).error)
  assert.ok(collectLinks([surge, surge]).error)
  for (const url of ['', 'https://', 'ftp://example.test', 'https://x y']) {
    assert.match(collectLinks([surge, { client: 'Shadowrocket', url }]).error, /Shadowrocket/)
  }
  assert.match(collectLinks([{ ...surge, auth: { pass: 'pass' } }]).error, /用户名/)
  assert.match(collectLinks([{ ...surge, query: [{ k: '', v: 'value' }] }]).error, /参数名/)
  const cleared = { ...surge, ua: ' ', query: [{ k: ' ', v: '' }], auth: { user: '', pass: '' } }
  assert.deepEqual(collectLinks([cleared]).addresses.Surge, { url: surge.url })
})

test('trial links and default JSON retain source intent and hosts only, without request secrets', () => {
  const plan = newPlan()
  const source = plan.sources[0]
  Object.assign(source, collectLinks([surge]), {
    prefix: { text: '星', sep: 'dash' },
    ownRules: true,
    exclude: all([atom('region', '日本')]),
  })
  const safe = publicPlan(plan)
  const decoded = decodePlan(encodePlan(plan)).plan
  assert.deepEqual(decoded, safe)
  for (const text of ['private-token', 'demo-agent', 'value-1', 'value-2', 'demo-user', 'secret']) {
    assert.ok(!JSON.stringify(decoded).includes(text))
  }
  assert.deepEqual(linkRows(decoded.sources[0]), [{ client: 'Surge', url: 'https://example.test' }])
  assert.deepEqual(linkRows(source), [surge])
})

test('preview uses only the selected client and upstream counts never come from the plan', () => {
  const plan = newPlan()
  const backup = plan.sources[1]
  const preview = subscriptionPreview(backup, 'Surge')
  assert.equal(preview.nodes.length, 21)
  assert.equal(preview.groups.length, 2)
  assert.equal(preview.rules.length, 3)
  assert.equal(preview.rules.filter((r) => r.own).length, 1)
  assert.deepEqual(subscriptionPreview(backup, 'Shadowrocket'), { nodes: [], groups: [], rules: [] })
  assert.equal(sample(plan, 'Shadowrocket').length, 42)
  assert.equal(sample(plan, 'Mihomo').length, 63)
  assert.deepEqual(
    clients.map((c) => linkRows(null, c)),
    clients.map((client) => [{ client, url: '' }]),
  )
})

test('prefix and exclusions act before tagging and do not break direct references', () => {
  for (const [sep, join] of Object.entries({ bar: '｜', dot: ' · ', dash: ' - ', space: ' ', none: '' })) {
    assert.equal(nodeName({ text: ' A ', sep }, 'B'), 'A' + join + 'B')
    assert.equal(nodeName({ text: ' ', sep }, 'B'), 'B')
  }
  const plan = newPlan()
  const target = plan.rules.find((r) => r.id === 'telegram').target
  const source = plan.sources[0]
  source.prefix = { text: '星海', sep: 'bar' }
  source.exclude = all([atom('region', '日本')])
  plan.tags[0].where = all([atom('name', '星海｜', 'start')])
  const nodes = sample(plan, 'Surge')
  assert.equal(nodes.length, 55)
  assert.equal(nodes.filter((n) => n.tags.includes('stream')).length, 34)
  assert.deepEqual(proxyRef(nodes[2]), target)
  assert.equal(policyInfo(plan, target, nodes).name, '星海｜香港 03')
  assert.equal(policyInfo(plan, target, nodes).issue, '')
  assert.equal(source.nodes[2].name, '香港 03')
  assert.equal(subscriptionPreview(source, 'Surge').nodes.filter((n) => n.reason).length, 8)
})

test('only the later card reports duplicate names and an unsaved prefix previews the fix', () => {
  const plan = newPlan()
  const duplicate = { ...plan.sources[1], id: 'extra' }
  plan.sources.push(duplicate)
  const cards = subscriptionCards(plan, 'Surge')
  assert.deepEqual(
    cards.map((c) => c.clashes.length),
    [0, 0, 21],
  )
  const draft = { ...duplicate, prefix: { text: 'B', sep: 'space' } }
  assert.equal(subscriptionCards(plan, 'Surge', draft)[0].clashes.length, 0)
  assert.equal(duplicate.prefix.text, '')
})
