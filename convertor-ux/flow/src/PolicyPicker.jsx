import { useId, useLayoutEffect, useRef, useState } from 'react'
import { Check, Search, ChevronRight, PenLine, Plus, Server, X } from 'lucide-react'
import { builtins, builtinRef, groupRef, proxyRef, samePolicy } from './model.js'
import { DestinationSymbol } from './icons.jsx'

export function PolicyPicker({ plan, nodes, current, select, create, editGroup }) {
  const [expanded, expand] = useState(false)
  const [text, setText] = useState('')
  const nodeList = useId()
  const nodeRows = useRef(null)
  const query = text.trim().toLowerCase()
  useLayoutEffect(() => {
    // Reveal the first few choices even when the heading is at the bottom.
    if (!expanded || query) return
    const rows = nodeRows.current
    const end = rows.children[2] ?? rows.lastElementChild
    end?.scrollIntoView({ block: 'nearest' })
  }, [expanded, query])
  const contains = (...fields) =>
    query.split(/\s+/).every((part) => fields.some((v) => v?.toLowerCase().includes(part)))
  const actions = builtins.filter((b) => contains(b.name, b.code))
  const groups = plan.groups.filter((g) => contains(g.name))
  const proxies = query
    ? nodes.filter((n) => contains(n.name, n.from, n.region, n.protocol, n.host))
    : nodes
  const hitCount = actions.length + groups.length + (expanded ? proxies.length : 0)
  const sole =
    hitCount === 1
      ? actions[0]
        ? builtinRef(actions[0].id)
        : groups[0]
          ? groupRef(groups[0].id)
          : proxyRef(proxies[0])
      : null
  function search(value) {
    setText(value)
    expand(!!value.trim())
  }
  function choice(item, ref) {
    const active = samePolicy(current, ref)
    return (
      <button className="option" aria-pressed={active} onClick={() => select(ref)}>
        <DestinationSymbol group={item} small />
        <span>{item.name}</span>
        {item.code && <small>{item.code}</small>}
        {active && <Check className="checked" size={16} />}
      </button>
    )
  }
  return (
    <div className="picker">
      <div className="picker-search">
        <label className="filterbox">
          <Search size={16} />
          <input
            data-start
            value={text}
            aria-label="搜索策略或节点"
            autoComplete="off"
            spellCheck="false"
            placeholder="搜索策略或节点"
            onChange={(e) => search(e.target.value)}
            onKeyDown={(e) => {
              if (e.nativeEvent.isComposing) return
              if (e.key === 'Escape' && text) {
                e.stopPropagation()
                e.preventDefault()
                search('')
              }
              if (e.key === 'Enter' && query && sole) {
                e.preventDefault()
                select(sole)
              }
            }}
          />
          {text && (
            <button className="icon compact" aria-label="清空搜索" onClick={() => search('')}>
              <X />
            </button>
          )}
        </label>
      </div>
      <div className="choices" key={query}>
        {actions.length > 0 && (
          <section>
            <h3>内置策略</h3>
            {actions.map((b) => (
              <div key={b.id}>{choice(b, builtinRef(b.id))}</div>
            ))}
          </section>
        )}
        {(groups.length > 0 || (!query && create)) && (
          <section>
            <h3>
              策略组
              {create && (
                <button className="new-group" aria-label="新建策略组" onClick={create}>
                  <Plus size={14} />
                  新建
                </button>
              )}
            </h3>
            {groups.map((g) => (
              <div className="group-option" key={g.id}>
                {choice(g, groupRef(g.id))}
                {editGroup && (
                  <button
                    title="编辑策略组"
                    className="icon compact"
                    aria-label={'编辑策略组 ' + g.name}
                    onClick={(e) => editGroup(g.id, e.currentTarget)}
                  >
                    <PenLine />
                  </button>
                )}
              </div>
            ))}
          </section>
        )}
        {(!query || proxies.length > 0) && (
          <section className="picker-nodes">
            <h3>
              <button aria-expanded={expanded} aria-controls={nodeList} onClick={() => expand(!expanded)}>
                单个节点 <span>{proxies.length}</span>
                <ChevronRight size={14} />
              </button>
            </h3>
            <div id={nodeList} ref={nodeRows} hidden={!expanded}>
              {expanded && !proxies.length && <p className="nothing">添加订阅或自建节点后即可选择。</p>}
              {expanded &&
                proxies.map((n) => {
                  const ref = proxyRef(n),
                    active = samePolicy(current, ref)
                  return (
                    <button
                      className="option single"
                      key={n.id}
                      title={n.name + ' · ' + n.from}
                      aria-pressed={active}
                      onClick={() => select(ref)}
                    >
                      <Server size={16} />
                      <span>
                        {n.name}
                        <small>
                          {n.from} · {n.protocol}
                        </small>
                      </span>
                      {active && <Check className="checked" size={16} />}
                    </button>
                  )
                })}
            </div>
          </section>
        )}
        {query && !hitCount && !proxies.length && <p className="nothing">没有符合条件的策略或节点</p>}
      </div>
    </div>
  )
}
