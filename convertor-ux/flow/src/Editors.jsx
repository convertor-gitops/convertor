import { RuleConditions } from './MatchPage.jsx'
import { validateClause, matcherTypes, ruleSource, domainList } from './matching.js'
import { useRef, useState } from 'react'
import {
  ChevronRight,
  Check,
  Plus,
  X,
  PenLine,
  ChevronDown,
  Palette,
  ListFilter,
  ArrowDown,
  ArrowUp,
} from 'lucide-react'
import {
  serviceInfo,
  getService,
  row,
  builtins,
  groupRef,
  reorder,
  uid,
  colors,
  modes,
  makeGroup,
  summary,
  groupUsers,
  validExpr,
  evaluate,
  all,
  reaches,
} from './model.js'
import { DestinationSymbol, Glyph, symbols, paint } from './icons.jsx'
import { Criteria, Members, ResultsButton } from './Criteria.jsx'
import { PolicyPicker } from './PolicyPicker.jsx'
import { Commit, Head, Note, Select, enter } from './controls.jsx'

export function RuleEditor({ panel, plan, edit, close }) {
  const original = plan.rules.find((r) => r.id === panel.id)
  const [rule, update] = useState(() => original || row(uid(), '', plan.rules.at(-1).target, []))
  const [mode, setMode] = useState(original?.source?.type ?? 'inline')
  const [locations, setLocations] = useState(() =>
    original?.source ? { [original.source.type]: original.source.value } : {},
  )
  const inline = mode === 'inline'
  const location = locations[mode] ?? ''
  const [text, setText] = useState('')
  const list = useRef(null)
  const [err, setErr] = useState('')
  const set = (delta) => {
    update({ ...rule, ...delta })
    setErr('')
  }
  function typed(next) {
    const found = getService(next)
    const was = getService(rule.name)
    const oldSeed = was && JSON.stringify(was[2]) === JSON.stringify(rule.domains)
    const usePreset = inline && !original && (!rule.domains.length || oldSeed)
    set({
      name: next,
      icon: found?.[0] || original?.icon || 'globe',
      ...(usePreset ? { domains: found?.[2] || [] } : {}),
    })
  }
  function merged() {
    const domains = domainList(rule.domains, text)
    if (!domains) setErr('请填写有效域名。规则集链接或文件请切换到 URL 或路径。')
    return domains
  }
  function addDomain() {
    const domains = merged()
    if (!domains) return
    set({ domains })
    setText('')
    requestAnimationFrame(() => {
      if (list.current) list.current.scrollTop = list.current.scrollHeight
    })
  }
  function save() {
    const domains = inline ? merged() : []
    if (!domains) return
    const conditions = inline
      ? (rule.conditions || []).map((c) => ({
          ...c,
          value: validateClause(c.type, c.value),
        }))
      : []
    const invalid = conditions.find((c) => !c.value)
    if (invalid) return setErr('请检查' + matcherTypes[invalid.type] + '的值。')
    const source = inline ? null : ruleSource(mode, location)
    if (!inline && !source)
      return setErr(mode === 'url' ? '请输入完整的 HTTP 或 HTTPS 规则集地址。' : '请输入规则文件路径。')
    const fallback =
      source?.type === 'url' ? new URL(source.value).hostname : source?.value.split(/[\\/]/).at(-1)
    const name = rule.name.trim() || fallback || domains[0] || conditions[0]?.value
    if (/^(FINAL|MATCH)$/i.test(name)) return setErr('兜底规则已固定在最后一行。')
    if (inline && !domains.length && !conditions.length) return setErr('请添加域名或匹配条件。')
    const r = { ...rule, name, domains, conditions }
    if (source) r.source = source
    else delete r.source
    const rules = plan.rules.slice()
    if (original) rules[rules.findIndex((o) => o.id === r.id)] = r
    else rules.splice(rules.length - 1, 0, r)
    edit({ ...plan, rules }, original ? '已更新规则集' : '已添加 ' + name)
  }
  const referenced = plan.rules.filter((r) =>
    r.conditions?.some((c) => c.type === 'RULE-SET' && c.value === rule.id),
  )
  const occupied = plan.rules.filter(
    (r) => r.id !== rule.id && r.domains.some((d) => rule.domains.includes(d)),
  )
  return (
    <>
      <Head
        icon={
          <span className="service">
            <Glyph name={rule.icon} size={23} />
          </span>
        }
        title={original ? '编辑规则集' : '添加规则集'}
        close={close}
      />
      <div className="sheet-body">
        <label className="field">
          名称
          <input
            className="input"
            data-start={!original || undefined}
            value={rule.name}
            onChange={(e) => typed(e.target.value)}
            placeholder="例如 GitHub"
            maxLength={42}
          />
        </label>
        <div role="group" aria-label="规则集来源" className="segmented rule-source">
          {Object.entries({ inline: '手动填写', url: 'URL', path: '路径' }).map(([key, label]) => (
            <button
              key={key}
              aria-pressed={mode === key}
              onClick={() => {
                setMode(key)
                setErr('')
              }}
            >
              {label}
            </button>
          ))}
        </div>
        {inline ? (
          <>
            {!original && !rule.domains.length && (
              <div className="presets">
                {serviceInfo
                  .filter(
                    ([id, name]) =>
                      !plan.rules.some((r) => r.icon === id) &&
                      (!rule.name || name.toLowerCase().includes(rule.name.toLowerCase())),
                  )
                  .slice(0, 4)
                  .map(([id, name]) => (
                    <button key={id} onClick={() => typed(name)}>
                      <Glyph name={id} size={15} />
                      {name}
                    </button>
                  ))}
              </div>
            )}
            <section className="block">
              <div className="caption">
                域名列表<span>含子域名</span>
                {!!rule.domains.length && <span className="domain-total">{rule.domains.length} 条</span>}
              </div>
              {!!rule.domains.length && (
                <ul ref={list} className="domains" aria-label="域名列表">
                  {rule.domains.map((domain, index) => (
                    <li key={index}>
                      <input
                        aria-label={'域名 ' + (index + 1)}
                        value={domain}
                        autoComplete="off"
                        autoCapitalize="off"
                        spellCheck={false}
                        onChange={(e) =>
                          set({ domains: rule.domains.map((d, i) => (index === i ? e.target.value : d)) })
                        }
                      />
                      <button
                        className="icon compact"
                        aria-label={'移除 ' + domain}
                        onClick={() => set({ domains: rule.domains.filter((_, i) => i !== index) })}
                      >
                        <X />
                      </button>
                    </li>
                  ))}
                </ul>
              )}
              <div className="entry">
                <input
                  className="input"
                  aria-label="添加域名"
                  value={text}
                  placeholder="输入域名后回车"
                  autoCapitalize="off"
                  autoComplete="off"
                  spellCheck="false"
                  onKeyDown={enter(addDomain)}
                  onPaste={(e) => {
                    const value = e.clipboardData.getData('text')
                    if (!value.includes('\n')) return
                    e.preventDefault()
                    setText([text, value.replace(/\s+/g, ' ')].join(' ').trim())
                    setErr('')
                  }}
                  onChange={(e) => {
                    setText(e.target.value)
                    setErr('')
                  }}
                />
                <button
                  className="icon compact"
                  disabled={!text.trim()}
                  aria-label="加入域名"
                  onClick={addDomain}
                >
                  <Plus />
                </button>
              </div>
              {!!occupied.length && (
                <p className="micro">
                  和「{occupied.map((r) => r.name).join('、')}」有相同域名，优先匹配排在前面的规则。
                </p>
              )}
              <RuleConditions plan={plan} rule={rule} change={set} />
            </section>
          </>
        ) : (
          <label className="field">
            {mode === 'url' ? '规则集 URL' : '规则文件路径'}
            <input
              key={mode}
              className="input"
              aria-label={mode === 'url' ? '规则集 URL' : '规则文件路径'}
              placeholder={mode === 'url' ? 'https://example.com/rules.list' : './rules/example.list'}
              value={location}
              autoCapitalize="off"
              autoComplete="off"
              spellCheck={false}
              onChange={(e) => {
                setLocations({ ...locations, [mode]: e.target.value })
                setErr('')
              }}
            />
            <span className="micro">
              仅保存{mode === 'url' ? '链接' : '路径'}，本地匹配不读取外部规则文件。
            </span>
          </label>
        )}
        <Note>{err}</Note>
      </div>
      <Commit
        save={save}
        close={close}
        disabled={
          inline ? !rule.domains.length && !text.trim() && !rule.conditions?.length : !location.trim()
        }
        text={original ? '保存' : '添加规则集'}
        extra={referenced.length ? <small>被 {referenced.length} 个规则集引用</small> : null}
        remove={
          original && !referenced.length
            ? () => edit({ ...plan, rules: plan.rules.filter((r) => r.id !== rule.id) }, '已删除规则集')
            : null
        }
      />
    </>
  )
}

function StylePicker({ group, set }) {
  return (
    <>
      <div className="palette">
        {Object.entries(colors).map(([color, p]) => (
          <button
            key={color}
            aria-label={p.name}
            aria-pressed={group.color === color}
            onClick={() => set({ color })}
            style={paint(color)}
          >
            {color === group.color && <Check size={16} />}
          </button>
        ))}
      </div>
      <div className="glyphs">
        {Object.entries(symbols).map(([icon, Image]) => (
          <button
            key={icon}
            aria-pressed={group.icon === icon}
            aria-label={icon}
            onClick={() => set({ icon })}
          >
            <Image size={19} />
          </button>
        ))}
      </div>
    </>
  )
}

function Refs({ group, set, plan }) {
  const picked = group.refs
  const choices = [...builtins, ...plan.groups].filter(
    (g) => g.id !== group.id && !reaches(plan.groups, g.id, group.id),
  )
  return (
    <div className="ref-list">
      {choices.map((g) => (
        <button
          key={g.id}
          aria-pressed={picked.includes(g.id)}
          onClick={() => {
            set({ refs: picked.includes(g.id) ? picked.filter((id) => id !== g.id) : [...picked, g.id] })
          }}
        >
          <DestinationSymbol small group={g} />
          {g.name}
          {picked.includes(g.id) && <Check size={14} />}
        </button>
      ))}
    </div>
  )
}

export function GroupEditor({ panel, plan, edit, close, nodes }) {
  const original = plan.groups.find((g) => g.id === panel.id)
  const [group, update] = useState(
    () =>
      original ||
      makeGroup(
        uid(),
        '',
        Object.keys(colors).find((c) => !plan.groups.some((g) => g.color === c)) || 'ocean',
      ),
  )
  const [step, go] = useState('')
  const [style, chooseStyle] = useState(false)
  const [showRefs, show] = useState(!!original?.refs?.length)
  const [err, setErr] = useState('')
  const [from, setFrom] = useState('')
  const users = groupUsers(plan, group)
  const valid = validExpr(group.where)
  const result = valid ? evaluate(nodes, group.where) : { included: [], excluded: [] }
  const set = (delta) => {
    update({ ...group, ...delta })
    setErr('')
  }
  function preview() {
    setFrom(step)
    go('result')
  }
  function save() {
    const name = group.name.trim()
    if (!name) {
      go('')
      setErr('请为策略组取个名字。')
      return
    }
    if (
      [...builtins, ...plan.groups].some(
        (g) => g.id !== group.id && g.name.toLowerCase() === name.toLowerCase(),
      ) ||
      /^(direct|reject)$/i.test(name) ||
      /[,=\n]/.test(name)
    ) {
      go('')
      setErr('这个名称不可用，请换一个名称。')
      return
    }
    const next = { ...group, name }
    const groups = original ? plan.groups.map((g) => (g.id === next.id ? next : g)) : [...plan.groups, next]
    let rules = plan.rules
    if (panel.connect)
      rules = rules.map((r) => (r.id === panel.connect ? { ...r, target: groupRef(group.id) } : r))
    edit({ ...plan, groups, rules }, original ? '已更新策略组' : '已新建 ' + name)
  }
  const changed = JSON.stringify(group) !== JSON.stringify(original)
  const reset = () => go('')
  if (step === 'result')
    return (
      <>
        <Head
          title={(group.name || '新建组') + ' · ' + result.included.length + ' 个节点'}
          back={() => go(from)}
          close={close}
        />
        <div className="sheet-body">
          <button className="summary" onClick={() => go('select')}>
            <ListFilter size={16} />
            <span>{summary(group.where, plan)}</span>
            <ChevronRight size={16} />
          </button>
          <Members result={result} plan={plan} />
        </div>
      </>
    )
  if (step === 'select')
    return (
      <>
        <Head title="选取节点" back={reset} close={close} />
        <div className="sheet-body">
          <Criteria where={group.where} change={(where) => set({ where })} plan={plan} />
          <ResultsButton nodes={nodes} valid={valid} result={result} action={preview} />
        </div>
        <Commit
          save={original ? save : reset}
          disabled={!valid}
          text={original ? '保存' : '完成'}
          extra={<span className="micro">{group.name}</span>}
        />
      </>
    )
  return (
    <>
      <Head
        icon={<DestinationSymbol group={group} />}
        title={original ? group.name : '新建策略组'}
        close={close}
        extra={
          original && (
            <button
              className="icon"
              title="名称和外观"
              aria-label="名称和外观"
              aria-expanded={style}
              onClick={() => chooseStyle(!style)}
            >
              <PenLine />
            </button>
          )
        }
      />
      <div className="sheet-body">
        {(style || !original) && (
          <>
            <div className="name-line">
              <input
                className="input"
                data-start
                aria-label="策略组名称"
                maxLength={32}
                placeholder="策略组名称"
                value={group.name}
                onChange={(e) => set({ name: e.target.value })}
              />
              {!original && (
                <button
                  className="icon"
                  onClick={() => chooseStyle(!style)}
                  title="选择颜色与图标"
                  aria-label="选择颜色与图标"
                >
                  <Palette />
                </button>
              )}
            </div>
            {style && <StylePicker group={group} set={set} />}
          </>
        )}
        <Note>{err}</Note>
        <label className="setting">
          选择方式
          <Select value={group.mode} label="选择方式" options={modes} onChange={(mode) => set({ mode })} />
        </label>
        <div className="block">
          <div className="caption">节点来源</div>
          {group.includeNodes ? (
            <>
              <button className="summary" aria-label="编辑选取条件" onClick={() => go('select')}>
                <ListFilter size={17} />
                <span>{summary(group.where, plan)}</span>
                <ChevronRight size={16} />
              </button>
              <ResultsButton result={result} valid={valid} nodes={nodes} action={preview} />
            </>
          ) : (
            <button className="subtle" onClick={() => set({ includeNodes: true })}>
              <Plus size={15} />
              从节点中选取
            </button>
          )}
        </div>
        <div className="more-groups">
          <button className="subtle" aria-expanded={showRefs} onClick={() => show(!showRefs)}>
            {showRefs ? <ChevronDown size={15} /> : <Plus size={15} />}
            {showRefs ? '引用策略' : '引用其他策略'}
            {!showRefs && group.refs.length > 0 ? ' · ' + group.refs.length : ''}
          </button>
          {showRefs && (
            <>
              <Refs plan={plan} group={group} set={set} />
              {group.refs.length > 0 && (
                <label className="check-row">
                  <input
                    type="checkbox"
                    checked={!group.includeNodes}
                    onChange={(e) => set({ includeNodes: !e.target.checked })}
                  />
                  仅使用引用的策略
                </label>
              )}
            </>
          )}
        </div>
      </div>
      <Commit
        save={save}
        text={original ? (changed ? '保存' : '完成') : '创建'}
        disabled={
          (!group.includeNodes && !group.refs.length) ||
          (group.includeNodes && !valid) ||
          !group.name.trim()
        }
        close={changed ? close : null}
        remove={
          original && !users.length
            ? () => edit({ ...plan, groups: plan.groups.filter((g) => g.id !== group.id) }, '已移除策略组')
            : null
        }
        extra={original && !!users.length ? <span className="micro">被 {users.length} 处引用</span> : null}
      />
    </>
  )
}

export function Choose({ panel, plan, nodes, assign, open }) {
  const r = plan.rules.find((r) => r.id === panel.id)
  return (
    <PolicyPicker
      plan={plan}
      nodes={nodes}
      current={r.target}
      select={(target) => assign(r.id, target)}
      editGroup={(id) => open({ type: 'group', id })}
      create={() => open({ type: 'group', connect: r.id })}
    />
  )
}
export function Order({ panel, plan, edit }) {
  const i = plan.rules.findIndex((r) => r.id === panel.id)
  return (
    <>
      <p className="tiny-title">
        {plan.rules[i].name} · 第 {i + 1} 条
      </p>
      <button
        className="menu-row"
        disabled={i === 0}
        onClick={() => edit({ ...plan, rules: reorder(plan.rules, panel.id, i - 1) }, '已上移规则')}
      >
        <ArrowUp />
        上移一位
      </button>
      <button
        className="menu-row"
        disabled={i >= plan.rules.length - 2}
        onClick={() => edit({ ...plan, rules: reorder(plan.rules, panel.id, i + 1) }, '已下移规则')}
      >
        <ArrowDown />
        下移一位
      </button>
    </>
  )
}
