import { useEffect, useMemo, useRef, useState } from 'react'
import {
  ArrowLeft,
  ArrowRight,
  ChevronRight,
  ChevronDown,
  Plus,
  ScanSearch,
  ListFilter,
  X,
  AlertCircle,
  ExternalLink,
} from 'lucide-react'
import { policyInfo, ruleTitle, policyName } from './model.js'
import { matchMany, matcherTypes, matchHints, usesRule } from './matching.js'
import { Select } from './controls.jsx'
import { DestinationSymbol, Glyph, paint } from './icons.jsx'

export function RuleConditions({ plan, rule, change }) {
  const conditions = rule.conditions || []
  const [adding, toggle] = useState(false)
  const references = plan.rules.filter((r) => r.id !== 'rest' && !usesRule(plan.rules, r.id, rule.id))
  const choices = Object.fromEntries(references.map((r) => [r.id, r.name]))
  const types = Object.fromEntries(
    Object.entries(matcherTypes).filter(([key]) => key !== 'RULE-SET' || references.length),
  )
  function update(index, value) {
    const list = conditions.slice()
    if (value) list[index] = value
    else list.splice(index, 1)
    change({ conditions: list })
  }
  return (
    <div className="extra-rules">
      {conditions.map((c, i) => (
        <div className="extra-row" key={i}>
          <Select
            value={c.type}
            label="条件类型"
            options={types}
            onChange={(type) => update(i, { type, value: '' })}
          />
          {['RULE-SET', 'NETWORK'].includes(c.type) ? (
            <Select
              className="grow"
              label={matcherTypes[c.type]}
              value={c.value}
              options={c.type === 'NETWORK' ? ['TCP', 'UDP'] : choices}
              onChange={(value) => update(i, { ...c, value })}
            />
          ) : (
            <input
              value={c.value}
              placeholder={matchHints[c.type]}
              aria-label={matcherTypes[c.type]}
              className="input grow"
              spellCheck="false"
              onChange={(e) => update(i, { ...c, value: e.target.value })}
            />
          )}
          <button
            className="icon compact"
            aria-label={'移除' + matcherTypes[c.type]}
            onClick={() => update(i, null)}
          >
            <X />
          </button>
        </div>
      ))}
      {adding ? (
        <div className="field-menu">
          {Object.entries(types).map(([type, label]) => (
            <button
              key={type}
              title={type}
              onClick={() => {
                update(conditions.length, { type, value: '' })
                toggle(false)
              }}
            >
              {label}
            </button>
          ))}
          <button onClick={() => toggle(false)}>收起</button>
        </div>
      ) : (
        <button className="subtle" onClick={() => toggle(true)}>
          <Plus size={15} />
          添加其他匹配条件
        </button>
      )}
      {!!conditions.length && <p className="micro">域名和条件满足任一项就会命中。</p>}
    </div>
  )
}

const extraFields = [
  ['ip', '解析 IP', '可选，不查询 DNS'],
  ['port', '目标端口', '从 URL 读取'],
  ['src', '来源 IP', '192.168.1.20'],
  ['sport', '来源端口', '53000'],
  ['process', '进程名或路径', 'Safari'],
  ['agent', 'User-Agent', 'Mozilla/5.0'],
  ['geo', '目标地区代码', 'CN'],
  ['asn', '目标 ASN', 'AS64500'],
]
function MatchDetails({ data, plan, nodes, open, locate }) {
  const [traced, trace] = useState(false)
  if (!data) return null
  if (data.error)
    return (
      <div className="match-error" role="alert">
        <AlertCircle size={17} />
        {data.error}
      </div>
    )
  const { rule, match, index, req, missing, later } = data
  const final = rule.id === 'rest',
    policy = policyInfo(plan, rule.target, nodes)
  const routeName = policyName(rule, policy)
  const choose = () => open({ type: 'choose', id: rule.id })
  return (
    <div className="match-details" style={paint(policy.color)}>
      <div className="outcome">
        <div className="outcome-title">
          <span>{missing.length ? '暂定结果' : final ? '兜底规则' : '首条命中'}</span>
          <button className="subtle" onClick={() => locate(rule.id)}>
            定位到列表 <ExternalLink size={14} />
          </button>
        </div>
        <div className="match-flow">
          <button
            title={final ? '更换策略' : '编辑规则集'}
            onClick={() => (final ? choose() : open({ type: 'rule', id: rule.id }))}
          >
            <Glyph name={rule.icon} />
            {ruleTitle(plan, rule)}
          </button>
          <ArrowRight size={18} />
          <button title="更换策略" aria-label={'更换命中策略 ' + routeName} onClick={choose}>
            <DestinationSymbol group={policy} small />
            {routeName}
            <ChevronDown size={15} />
          </button>
        </div>
        <div className="reason">
          {final ? (
            '已检查的规则均未命中，按 FINAL 处理。'
          ) : (
            <>
              <span>第 {index + 1} 条</span>
              <code>
                {match.type} · {match.value}
              </code>
            </>
          )}
          {match.via?.length > 0 && <span>引用自 {match.via.join(' → ')}</span>}
          {policy.from && <span>{policy.from}</span>}
          {policy.issue && <span>{policy.issue}</span>}
        </div>
        {missing.length > 0 && <p className="caution">缺少{missing.join('、')}，相关条件未参与判断。</p>}
        {final && req.host && (
          <button className="subtle accent" onClick={() => open({ type: 'exception', domain: req.host })}>
            <Plus size={15} />为 {req.host} 单独分流
          </button>
        )}
        {later.length > 0 && (
          <p className="caution">「{later.map((t) => t.rule.name).join('」「')}」也能匹配，但顺序靠后。</p>
        )}
      </div>
      <button className="trace-trigger" aria-expanded={traced} onClick={() => trace(!traced)}>
        <ChevronRight size={16} />
        匹配过程
        <span>
          {index + 1} / {plan.rules.length}
        </span>
      </button>
      {traced && (
        <ol className="trace-steps">
          {data.trace.map((t) => {
            const active = t.index === index,
              after = t.index > index
            const skip = !t.match && t.missing.length > 0
            return (
              <li key={t.rule.id} className={active ? 'chosen' : after ? 'after' : ''}>
                <span className="step-index">{String(t.index + 1).padStart(2, '0')}</span>
                <div>
                  <div className="step-title">
                    <b>{ruleTitle(plan, t.rule)}</b>
                    <small>
                      {active
                        ? '命中'
                        : after
                          ? t.match && t.rule.id !== 'rest'
                            ? '也符合 · 顺序靠后'
                            : '已停止'
                          : skip
                            ? t.rule.source
                              ? '未加载'
                              : '信息不足'
                            : '未命中'}
                    </small>
                  </div>
                  {t.match && t.rule.id !== 'rest' && (
                    <code>
                      {t.match.type} · {t.match.value}
                    </code>
                  )}
                  {!t.match && !after && (
                    <details>
                      <summary>查看 {t.checks.length} 个条件</summary>
                      {t.checks.map((c, i) => (
                        <div className="test-detail" key={i}>
                          <code>
                            {c.type} ·{' '}
                            {c.type === 'RULE-SET'
                              ? plan.rules.find((r) => r.id === c.value)?.name
                              : c.value}
                          </code>
                          <small>{c.hit === null ? '未提供' : '不匹配'}</small>
                        </div>
                      ))}
                    </details>
                  )}
                </div>
              </li>
            )
          })}
        </ol>
      )}
    </div>
  )
}
export const cleanRun = () => ({ input: '', info: {}, applied: null, index: 0, advanced: false })
export function MatchPage({ plan, nodes, open, back, run, update }) {
  const field = useRef()
  const set = (delta) => update((r) => ({ ...r, ...delta }))
  const info = run.info
  const details = (key, value) => set({ info: { ...info, [key]: value } })
  const perform = (value = run.input) => {
    if (value.trim()) set({ input: value, applied: { input: value, info }, index: 0 })
  }
  const results = useMemo(
    () => (run.applied ? matchMany(plan.rules, run.applied.input, run.applied.info) : []),
    [plan, run.applied],
  )
  const dirty = run.applied && (run.input !== run.applied.input || run.info !== run.applied.info)
  const selected = results[run.index]
  const success = results.filter((r) => r.rule && r.rule.id !== 'rest').length
  const count = results.filter((r) => r.rule?.id === 'rest').length
  useEffect(() => {
    if (innerWidth > 620) field.current?.focus()
  }, [])
  return (
    <section className="matching">
      <div className="titlebar">
        <h1>规则匹配</h1>
        <button className="quiet" onClick={() => back(null)}>
          <ArrowLeft size={16} />
          返回方案
        </button>
      </div>
      <form
        className="match-request surface"
        onSubmit={(e) => {
          e.preventDefault()
          perform()
        }}
      >
        <label className="match-input">
          <ScanSearch size={19} />
          <textarea
            id="match-target"
            ref={field}
            aria-label="测试目标"
            rows={Math.min(6, Math.max(2, run.input.split('\n').length))}
            placeholder="域名、URL 或 IP 地址，每行一个"
            value={run.input}
            spellCheck="false"
            autoCapitalize="off"
            onChange={(e) => set({ input: e.target.value })}
            onKeyDown={(e) => {
              if (e.nativeEvent.isComposing) return
              if (
                e.key === 'Enter' &&
                !e.shiftKey &&
                (e.ctrlKey || e.metaKey || !run.input.includes('\n'))
              ) {
                e.preventDefault()
                perform()
              }
            }}
          />
          {!!run.input && (
            <button
              type="button"
              className="icon compact"
              aria-label="清空测试"
              onClick={() => {
                update(cleanRun())
                field.current?.focus()
              }}
            >
              <X />
            </button>
          )}
        </label>
        <div className="match-actions">
          <button
            type="button"
            className="subtle"
            aria-expanded={run.advanced}
            onClick={() => set({ advanced: !run.advanced })}
          >
            <ListFilter size={16} />
            请求信息
            {Object.values(info).some(Boolean) && (
              <span className="count">{Object.values(info).filter(Boolean).length}</span>
            )}
            <ChevronDown size={15} />
          </button>
          <button type="submit" className="primary" disabled={!run.input.trim()}>
            {dirty ? '重新匹配' : '开始匹配'}
          </button>
        </div>
        {run.advanced && (
          <div className="request-grid">
            <div className="field">
              网络
              <Select
                options={{ '': '不限', TCP: 'TCP', UDP: 'UDP' }}
                label="网络"
                value={info.network || ''}
                onChange={(v) => details('network', v)}
              />
            </div>
            {extraFields.map(([key, label, hint]) => (
              <label key={key} className="field">
                {label}
                <input
                  className="input"
                  placeholder={hint}
                  value={info[key] || ''}
                  onChange={(e) => details(key, e.target.value)}
                />
              </label>
            ))}
            <p className="micro">附加信息适用于本次全部目标。仅在本地匹配，不发起网络请求。</p>
          </div>
        )}
      </form>
      {!run.applied && (
        <div className="example-row">
          <span>试一试</span>
          {['music.youtube.com', 'https://github.com', '192.0.2.10'].map((v) => (
            <button key={v} onClick={() => perform(v)}>
              {v}
            </button>
          ))}
          <button onClick={() => perform('youtube.com\napi.github.com\nexample.org')}>批量示例</button>
        </div>
      )}
      {dirty && <p className="micro">输入已变化，重新匹配后查看结果。</p>}
      {results.length > 0 && !dirty && (
        <>
          {results.length > 1 && (
            <div className="batch surface">
              <div className="batch-info">
                共 {results.length} 条 · 命中 {success} · FINAL {count}
                {count + success !== results.length ? ' · 无效 ' + (results.length - count - success) : ''}
              </div>
              <div className="batch-scroll">
                {results.map((r, i) => (
                  <button key={i} aria-pressed={run.index === i} onClick={() => set({ index: i })}>
                    <span>{r.text}</span>
                    <small>{r.error ? '输入无效' : ruleTitle(plan, r.rule)}</small>
                    <ArrowRight size={14} />
                    <b>{r.error ? '—' : policyName(r.rule, policyInfo(plan, r.rule.target, nodes))}</b>
                  </button>
                ))}
              </div>
            </div>
          )}
          <div className="surface" aria-live="polite">
            <MatchDetails
              key={run.index + ':' + run.applied.input}
              data={selected}
              plan={plan}
              nodes={nodes}
              open={open}
              locate={back}
            />
          </div>
        </>
      )}
    </section>
  )
}
