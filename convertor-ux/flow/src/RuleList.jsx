import { useEffect, useRef, useState } from 'react'
import { ArrowRight, ChevronDown, GripVertical, CornerDownRight, TriangleAlert } from 'lucide-react'
import { policyInfo, policyName, policyTypes, reorder, ruleTitle } from './model.js'
import { Glyph, DestinationSymbol, paint } from './icons.jsx'

export function RuleList({ plan, nodes, open, edit, match, selected }) {
  const { rules } = plan
  const list = useRef(null)
  const [drag, setDrag] = useState(null)
  const ignore = useRef(false)
  const stop = useRef(null)
  useEffect(() => () => stop.current?.(), [])
  useEffect(() => {
    if (!match) return
    const index = rules.findIndex((r) => r.id === match)
    list.current?.children[index]?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  }, [match, rules])
  function move(id, to) {
    const next = reorder(rules, id, to)
    if (next.some((r, i) => r !== rules[i])) edit({ ...plan, rules: next }, '已调整匹配顺序')
  }
  function start(e, id, from) {
    if (e.button !== 0 || e.isPrimary === false) return
    stop.current?.()
    const { pointerId, clientY: y, currentTarget: handle } = e
    const listItems = Array.from(list.current.children)
    const box = listItems[from].getBoundingClientRect()
    const startY = box.top + window.scrollY
    let active = false,
      to = from
    const update = (ev) => {
      if (ev.pointerId !== pointerId || (!active && Math.abs(ev.clientY - y) < 5)) return
      if (!active) {
        active = true
        ignore.current = true
        handle.setPointerCapture(pointerId)
        document.body.classList.add('moving')
      }
      ev.preventDefault()
      if (ev.clientY < 44) window.scrollBy(0, -14)
      if (ev.clientY > innerHeight - 44) window.scrollBy(0, 14)
      const step = listItems[1].offsetTop - listItems[0].offsetTop
      const delta = ev.clientY - y + window.scrollY + box.top - startY
      to = Math.min(rules.length - 2, Math.max(0, Math.round(from + delta / step)))
      setDrag({
        from,
        to,
        step,
        delta: Math.max(-from * step, Math.min((rules.length - 2 - from) * step, delta)),
      })
    }
    const done = (ev) => {
      if (ev.pointerId !== pointerId) return
      stop.current?.()
      if (active && ev.type === 'pointerup') move(id, to)
    }
    const cancel = (ev) => {
      if (ev.key === 'Escape') {
        ev.stopPropagation()
        stop.current?.()
      }
    }
    stop.current = () => {
      window.removeEventListener('pointermove', update)
      window.removeEventListener('pointerup', done)
      window.removeEventListener('pointercancel', done)
      window.removeEventListener('keydown', cancel, true)
      window.removeEventListener('blur', stop.current)
      stop.current = null
      document.body.classList.remove('moving')
      setDrag(null)
      setTimeout(() => {
        ignore.current = false
      }, 0)
    }
    window.addEventListener('pointermove', update, { passive: false })
    window.addEventListener('pointerup', done)
    window.addEventListener('pointercancel', done)
    window.addEventListener('keydown', cancel, true)
    window.addEventListener('blur', stop.current)
  }
  function shift(i) {
    if (!drag) return 0
    if (i === drag.from) return drag.delta
    if (i > drag.from && i <= drag.to) return -drag.step
    if (i < drag.from && i >= drag.to) return drag.step
    return 0
  }
  return (
    <ol ref={list} className="rules" aria-label="按优先级排列的分流规则">
      {rules.map((rule, i) => {
        const title = ruleTitle(plan, rule)
        const policy = policyInfo(plan, rule.target, nodes)
        const last = rule.id === 'rest'
        const targetName = policyName(rule, policy)
        const detail = policy.issue || policy.from
        const label = [policyTypes[rule.target.kind], targetName, detail].filter(Boolean).join(' · ')
        const choose = (e) => open({ type: 'choose', id: rule.id, el: e.currentTarget })
        return (
          <li
            key={rule.id}
            style={{
              ...paint(policy.color),
              transform: drag ? 'translateY(' + shift(i) + 'px)' : undefined,
            }}
            className={
              'strip' +
              (last ? ' final' : '') +
              (match === rule.id ? ' hit' : '') +
              (selected === rule.id ? ' active' : '') +
              (drag?.from === i ? ' dragging' : '')
            }
            aria-current={match === rule.id ? 'true' : undefined}
          >
            {last ? (
              <span className="priority fixed">
                <CornerDownRight size={16} />
              </span>
            ) : (
              <button
                className="priority"
                title="拖动或使用上下键调整顺序"
                aria-label={title + '的顺序，第 ' + (i + 1) + ' 条'}
                onPointerDown={(e) => start(e, rule.id, i)}
                onClick={(e) => {
                  if (!ignore.current) open({ type: 'order', id: rule.id, el: e.currentTarget })
                }}
                onKeyDown={(e) => {
                  if (e.key === 'ArrowUp' || e.key === 'ArrowDown') {
                    e.preventDefault()
                    move(rule.id, i + (e.key === 'ArrowUp' ? -1 : 1))
                  }
                }}
              >
                <span>{String(i + 1).padStart(2, '0')}</span>
                <GripVertical size={17} />
              </button>
            )}
            <button
              className="ruleset"
              title={title}
              aria-label={last ? '为' + title + '选择策略' : '编辑规则集 ' + title}
              onClick={last ? choose : (e) => open({ type: 'rule', id: rule.id, el: e.currentTarget })}
            >
              <span className="service">
                <Glyph name={rule.icon} size={21} />
              </span>
              <span className="rule-text">{title}</span>
            </button>
            <ArrowRight className="relation" aria-hidden="true" size={20} strokeWidth={1.7} />
            <button
              className="policy"
              title={label}
              aria-label={title + '，选择策略，当前为' + label}
              aria-haspopup="dialog"
              onClick={choose}
            >
              <DestinationSymbol group={policy} small />
              <span className="policy-text">
                <span className="policy-name">{targetName}</span>
                {detail && (
                  <small className={policy.issue ? 'missing' : ''}>
                    {policy.issue && <TriangleAlert size={13} />}
                    {detail}
                  </small>
                )}
              </span>
              <ChevronDown className="caret" size={16} />
            </button>
          </li>
        )
      })}
    </ol>
  )
}
