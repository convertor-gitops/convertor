import { useState } from 'react'
import { findItems, pairing } from './desk.js'
import { Icon } from './ui.js'

export function Search({ doc, shelf, hand, hold, tap, add, closePop, inputRef, q, setQ }) {
  const [at, setAt] = useState(0)
  const [focusing, setFocusing] = useState(false)
  const found = findItems(doc, shelf, q)
  const index = Math.min(at, found.length - 1)
  function choose(entry) {
    setQ('')
    setAt(0)
    if (entry.create) add(entry.create, entry.name)
    else tap(entry.id)
    setFocusing(false)
    inputRef.current?.blur()
  }
  function keys(e) {
    if (e.nativeEvent.isComposing) return
    if (e.key === 'Escape' && (q || focusing)) {
      e.stopPropagation()
      setQ('')
      setAt(0)
      setFocusing(false)
      e.currentTarget.blur()
    } else if (['ArrowDown', 'ArrowUp'].includes(e.key) && found.length) {
      e.preventDefault()
      setAt((index + (e.key === 'ArrowDown' ? 1 : -1) + found.length) % found.length)
    } else if (e.key === 'Enter' && found[index]) {
      e.preventDefault()
      choose(found[index])
    } else if (e.key === 'Enter' && !q) hold(null)
  }
  return (
    <div className="ask">
      <input
        ref={inputRef}
        value={q}
        type="text"
        autoComplete="off"
        role="combobox"
        aria-autocomplete="list"
        aria-expanded={!!found.length}
        aria-controls={found.length ? 'search-options' : undefined}
        aria-activedescendant={found.length ? 'hit-' + index : undefined}
        aria-label="想到什么"
        placeholder={focusing ? '输入名字，查找或新建策略组、规则集' : '想到什么…'}
        onFocus={() => {
          setFocusing(true)
          closePop()
        }}
        onBlur={() => {
          setFocusing(false)
          setQ('')
          setAt(0)
        }}
        onChange={(e) => {
          setAt(0)
          setQ(e.target.value)
        }}
        onKeyDown={keys}
      />
      {!!found.length && (
        <div className="found scroll" role="listbox" id="search-options">
          {found.map((entry, i) => {
            const action = entry.id && pairing(doc, hand, entry.id)
            return (
              <button
                key={entry.id || entry.create}
                type="button"
                id={'hit-' + i}
                role="option"
                aria-selected={index === i}
                className={'opt ' + (index === i ? 'at' : '')}
                tabIndex={-1}
                onMouseDown={(e) => e.preventDefault()}
                onPointerMove={() => {
                  if (index !== i) setAt(i)
                }}
                onClick={() => choose(entry)}
              >
                <Icon
                  name={
                    entry.create
                      ? 'plus'
                      : entry.kind === '策略组'
                        ? 'layers'
                        : entry.kind === '规则集'
                          ? 'file'
                          : 'search'
                  }
                  size={17}
                />
                <span className="option-name">{entry.name}</span>
                <span className="sub">{action?.label || entry.kind}</span>
              </button>
            )
          })}
        </div>
      )}
    </div>
  )
}
