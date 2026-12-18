import { test } from 'node:test'
import assert from 'node:assert/strict'
import { newPlan, decodePlan, encodePlan, builtinRef, row } from '../src/model.js'
import { domainList, ruleSource, matchRequest } from '../src/matching.js'

test('editable domain rows normalize and deduplicate in order without treating rule files as hosts', () => {
  assert.deepEqual(domainList(['CN', 'example.test'], 'a.test, *.example.test，b.test\n例子.测试'), [
    'cn',
    'example.test',
    'a.test',
    'b.test',
    'xn--fsqu00a.xn--0zwm56d',
  ])
  assert.deepEqual(domainList([], ''), [])
  for (const bad of ['https://rules.example.test/a.list', 'rules/demo.list', '/tmp/set', '127.0.0.1']) {
    assert.equal(domainList([], bad), null)
    assert.equal(domainList([bad], ''), null)
  }
})

test('HTTP URLs and file paths keep the complete reference and assigned policy after a round trip', () => {
  for (const [type, value] of [
    ['url', 'https://rules.example.test/a/rules.list?tag=one&tag=two#section'],
    ['url', 'http://[::1]:9000/ruleset'],
    ['path', './rules/国内 01.list'],
    ['path', '/Users/demo/rules/provider.yaml'],
    ['path', 'C:\\rules\\media.list'],
  ]) {
    const plan = newPlan()
    const rule = plan.rules[1]
    rule.source = ruleSource(type, '  ' + value + '  ')
    rule.domains = []
    assert.deepEqual(rule.source, { type, value })
    assert.deepEqual(decodePlan(encodePlan(plan)).plan, plan)
  }
})

test('invalid, mixed and terminal rule sources are rejected', () => {
  for (const value of ['https://', 'demo.test', 'file:///tmp/rules', 'https:// bad.example'])
    assert.equal(ruleSource('url', value), null)
  for (const value of ['', './rules/', 'http://example.test/rules', '..', 'file:///tmp/a'])
    assert.equal(ruleSource('path', value), null)
  for (const change of [
    { source: { type: 'unknown', value: 'a' } },
    { source: { type: 'url', value: 'example.test' } },
    { source: { type: 'path', value: './a.list' }, domains: ['example.test'] },
    { source: { type: 'path', value: './a.list' }, conditions: [{ type: 'NETWORK', value: 'TCP' }] },
  ]) {
    const plan = newPlan()
    Object.assign(plan.rules[0], { domains: [] }, change)
    assert.equal(decodePlan(encodePlan(plan)), null)
  }
  const plan = newPlan()
  plan.rules.at(-1).source = ruleSource('path', 'file.list')
  assert.equal(decodePlan(encodePlan(plan)), null)
})

test('unloaded rule sources stay unresolved including through RULE-SET references', () => {
  const plan = newPlan()
  const remote = {
    ...row('ext', '远程规则', builtinRef('block'), []),
    source: ruleSource('url', 'https://rules.example.test/a.list'),
  }
  const parent = {
    ...row('parent', '引用规则', builtinRef('local'), []),
    conditions: [{ type: 'RULE-SET', value: 'ext' }],
  }
  plan.rules.splice(1, 0, parent, remote)
  const result = matchRequest(plan.rules, 'rules.example.test')
  assert.equal(result.rule.id, 'rest')
  assert.deepEqual(result.missing, ['外部规则集内容'])
  for (const step of result.trace.slice(1, 3)) {
    assert.equal(step.checks[0].hit, null)
    assert.deepEqual(step.missing, result.missing)
  }
  assert.equal(matchRequest(plan.rules, 'www.youtube.com').rule.id, 'youtube')
  assert.deepEqual(matchRequest(plan.rules, 'doubleclick.net').missing, [])
})
