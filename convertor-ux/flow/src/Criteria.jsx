import { useState, useId } from 'react'
import { Plus, X, ChevronRight, Layers, Search, Eye } from 'lucide-react'
import { Select } from './controls.jsx'
import { fieldNames, operations, protocols, regionNames, all, atom, summary, optionsFor } from './model.js'

const logicLabels = { all: '全部满足', any: '满足任一', '!any': '均不满足', '!all': '不全部满足' }
const { tag, ...tagFields } = fieldNames
const { source, ...sourceFields } = tagFields

function Test({ term, change, drop, plan, fields }) {
  const datalist = useId()
  const opts = optionsFor(term.key)
  const data = { tag: plan.tags, source: plan.sources }[term.key]
  const suggestions = term.key === 'region' ? regionNames : term.key === 'protocol' ? protocols : null
  const placeholder =
    term.key === 'port'
      ? '端口号'
      : term.op === 'one' || term.op === 'none'
        ? '用逗号分开'
        : suggestions
          ? '选择或输入'
          : '输入内容'
  return (
    <div className="condition">
      <Select label="条件字段" value={term.key} options={fields} onChange={(key) => change(atom(key))} />
      <Select
        label="比较方式"
        value={term.op}
        options={Object.fromEntries(opts.map((k) => [k, operations[k]]))}
        onChange={(op) => change({ ...term, op })}
      />
      {data ? (
        <Select
          className="value"
          label={fieldNames[term.key] + '条件'}
          value={term.value}
          placeholder={data.length ? '请选择' : term.key === 'tag' ? '暂无标签' : '暂无订阅'}
          options={Object.fromEntries(data.map((item) => [item.id, item.name]))}
          onChange={(value) => change({ ...term, value })}
        />
      ) : (
        <input
          className="input value"
          aria-label={fieldNames[term.key] + '条件'}
          placeholder={placeholder}
          value={term.value}
          inputMode={term.key === 'port' ? 'numeric' : 'text'}
          autoComplete="off"
          spellCheck={false}
          list={suggestions ? datalist : undefined}
          onChange={(e) => change({ ...term, value: e.target.value })}
        />
      )}
      {suggestions && (
        <datalist id={datalist}>
          {suggestions.map((v) => (
            <option key={v} value={v} />
          ))}
        </datalist>
      )}
      <button className="icon compact" onClick={drop} aria-label={'移除' + fieldNames[term.key] + '条件'}>
        <X />
      </button>
    </div>
  )
}
export function Criteria({ where, change, plan, tagging, excluding, drop }) {
  const fields = excluding ? sourceFields : tagging ? tagFields : fieldNames
  const [adding, toggle] = useState(false)
  const alter = (i, next) => {
    const terms = where.terms.slice()
    if (next) terms[i] = next
    else terms.splice(i, 1)
    if (!terms.length && drop) drop()
    else change(!terms.length ? all() : { ...where, terms })
  }
  function plus(key) {
    alter(where.terms.length, key === 'tree' ? { terms: [atom(), atom()], logic: 'any' } : atom(key))
    toggle(false)
  }
  return (
    <div className={'criteria' + (drop ? ' nested' : '')}>
      {(where.terms.length > 1 || where.not || drop) && (
        <div className="logic">
          <Select
            label="组合方式"
            value={(where.not ? '!' : '') + where.logic}
            options={logicLabels}
            onChange={(v) => change({ ...where, logic: v.replace('!', ''), not: v.startsWith('!') })}
          />
          {drop && (
            <button className="icon compact" aria-label="移除条件组" onClick={drop}>
              <X />
            </button>
          )}
        </div>
      )}
      {!where.terms.length && <p className="micro">{excluding ? '未设置排除条件' : '所有节点都可入选'}</p>}
      {where.terms.map((term, i) => {
        const props = { change: (t) => alter(i, t), plan, drop: () => alter(i) }
        return term.terms ? (
          <Criteria key={i} {...props} tagging={tagging} excluding={excluding} where={term} />
        ) : (
          <Test key={i} {...props} fields={fields} term={term} />
        )
      })}
      {adding ? (
        <div className="field-menu">
          {Object.entries(fields).map(([key, name]) => (
            <button key={key} onClick={() => plus(key)}>
              {name}
            </button>
          ))}
          <button onClick={() => plus('tree')}>
            <Layers size={14} />
            条件组
          </button>
          <button aria-label="收起字段" onClick={() => toggle(false)}>
            <X size={14} />
          </button>
        </div>
      ) : (
        <button className="subtle" onClick={() => toggle(true)}>
          <Plus size={15} />
          添加条件
        </button>
      )}
    </div>
  )
}

export function Members({ result, plan }) {
  const [q, setQ] = useState('')
  const [why, toggle] = useState(false)
  const [expanded, setExpanded] = useState('')
  const filter = (node) =>
    [node.name, node.protocol, node.from, node.host].some((t) =>
      t?.toLowerCase().includes(q.trim().toLowerCase()),
    )
  const matches = result.included.filter(filter),
    excluded = result.excluded.filter(filter)
  function item(n) {
    const open = n.id === expanded
    return (
      <li key={n.id}>
        <button className="member" aria-expanded={open} onClick={() => setExpanded(open ? '' : n.id)}>
          <span>{n.name}</span>
          <small>{n.reason ? summary(n.reason, plan) : n.from}</small>
          <ChevronRight size={14} className="chev" />
        </button>
        {open && (
          <div className="member-detail">
            {[n.from, n.protocol, n.host && n.host + (n.port ? ':' + n.port : '')]
              .filter(Boolean)
              .join(' · ')}
          </div>
        )}
      </li>
    )
  }
  return (
    <div className="members">
      {result.included.length + result.excluded.length > 8 && (
        <label className="filterbox">
          <Search size={16} />
          <input
            aria-label="查找节点"
            placeholder="按名称、协议或来源查找"
            value={q}
            onChange={(e) => setQ(e.target.value)}
          />
        </label>
      )}
      {!!matches.length && <ul>{matches.map(item)}</ul>}
      {!matches.length && (
        <p className="micro">{q ? '当前选取中没有找到' : '这次未选中节点，条件仍会保留。'}</p>
      )}
      {!!excluded.length && (
        <>
          <button className="subtle explain" aria-expanded={why} onClick={() => toggle(!why)}>
            <ChevronRight className="chev" size={15} />
            已排除 {excluded.length} 个
          </button>
          {why && <ul>{excluded.map(item)}</ul>}
        </>
      )}
    </div>
  )
}

export function ResultsButton({ nodes, valid, result, action }) {
  if (!valid) return <p className="micro">请补全条件或移除空行。</p>
  if (!nodes.length) return <p className="micro">暂无预览，条件可以先保存。</p>
  return (
    <button className="results-button" onClick={action}>
      <Eye size={16} />
      <span aria-live="polite">本次选中 {result.included.length} 个节点</span>
      <ChevronRight size={15} />
    </button>
  )
}
