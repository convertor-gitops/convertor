import { useLayoutEffect, useRef, useState } from 'react'
import { X, ArrowLeft, Trash2, ChevronDown, ChevronRight, AlertCircle } from 'lucide-react'

export function Sheet({ children, title, close, anchor, kind = 'modal', type }) {
  const ref = useRef()
  useLayoutEffect(() => {
    const dialog = ref.current
    const origin = document.activeElement
    const position = () => {
      const vw = document.documentElement.clientWidth,
        vh = window.innerHeight
      if (!anchor || vw <= 620 || kind === 'modal') {
        dialog.style.left = dialog.style.top = ''
        return
      }
      const { width, height } = dialog.getBoundingClientRect(),
        maxHeight = type === 'choose' ? parseFloat(getComputedStyle(dialog).maxHeight) : height,
        pad = 14
      let left = anchor.x - width / 2
      let top = anchor.y + 9
      if (kind === 'object') {
        const rect = anchor.source
        if (rect && vw > 900) {
          if (rect.left > vw / 2) {
            left = rect.left - width - 18
          } else {
            left = rect.right + 20
          }
          top = (rect.top + rect.bottom) / 2 - 56
        }
      } else if (type === 'plan' && anchor.source) left = anchor.source.left - 10
      else if (type === 'choose' && anchor.source) left = anchor.source.right - width
      if (kind === 'menu' && top + maxHeight > vh - pad && anchor.y > vh / 2)
        top = (anchor.top || anchor.y) - height - 9
      dialog.style.left = Math.max(pad, Math.min(vw - pad - width, left)) + 'px'
      dialog.style.top = Math.max(pad, Math.min(vh - pad - height, top)) + 'px'
    }
    dialog.showModal()
    const first = dialog.querySelector('input[data-start]')
    if (first && window.innerWidth > 620) {
      first.focus({ preventScroll: true })
      first.select()
    } else dialog.focus({ preventScroll: true })
    position()
    const listener = new ResizeObserver(position)
    listener.observe(dialog)
    window.addEventListener('resize', position)
    document.body.classList.add('showing')
    return () => {
      document.body.classList.remove('showing')
      listener.disconnect()
      window.removeEventListener('resize', position)
      dialog.close()
      if (origin?.isConnected) origin.focus({ preventScroll: true })
    }
  }, [])
  return (
    <dialog
      ref={ref}
      className={'sheet ' + kind + ' panel-' + type + (anchor ? ' anchored' : '')}
      aria-label={title}
      onCancel={(e) => {
        e.preventDefault()
        close()
      }}
      onPointerDown={(e) => {
        if (e.target !== ref.current) return
        const r = e.target.getBoundingClientRect()
        if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom) close()
      }}
    >
      {children}
    </dialog>
  )
}

export function Head({ icon, title, back, close, extra }) {
  return (
    <div className="sheet-title">
      {back && (
        <button className="icon back" onClick={back} type="button" aria-label="返回">
          <ArrowLeft />
        </button>
      )}
      {icon}
      <h2>{title}</h2>
      {extra}
      {close && (
        <button className="icon" onClick={close} type="button" aria-label="关闭">
          <X />
        </button>
      )}
    </div>
  )
}

export function Note({ children }) {
  return children ? (
    <p role="alert" className="warning">
      <AlertCircle size={15} />
      {children}
    </p>
  ) : null
}
export function Commit({
  close,
  save,
  text = '保存',
  disabled = false,
  remove,
  extra,
  question = '确认删除？',
  cancel = '取消',
}) {
  const [confirm, setConfirm] = useState(false)
  if (confirm)
    return (
      <div className="commit confirm">
        <span>{question}</span>
        <button className="quiet" onClick={() => setConfirm(false)}>
          取消
        </button>
        <button className="danger" onClick={remove}>
          确认删除
        </button>
      </div>
    )
  return (
    <div className="commit">
      {remove && (
        <button className="icon delete" title="删除" aria-label="删除" onClick={() => setConfirm(true)}>
          <Trash2 />
        </button>
      )}
      {extra}
      <span className="spacer" />
      {close && (
        <button type="button" className="quiet" onClick={close}>
          {cancel}
        </button>
      )}
      <button className="primary" type="button" disabled={disabled} onClick={save}>
        {text}
      </button>
    </div>
  )
}

export function Select({
  label,
  options,
  value,
  onChange,
  className = '',
  placeholder = '选择',
  disabled = false,
}) {
  const opts = Array.isArray(options) ? Object.fromEntries(options.map((v) => [v, v])) : options
  const present = Object.hasOwn(opts, value)
  return (
    <label className={'select ' + className}>
      <span>{present ? opts[value] : placeholder}</span>
      <ChevronDown size={14} />
      <select
        aria-label={label}
        value={value}
        disabled={disabled}
        onChange={(e) => onChange(e.target.value)}
      >
        {!present && (
          <option disabled value={value}>
            {placeholder}
          </option>
        )}
        {Object.entries(opts).map(([id, v]) => (
          <option key={id} value={id}>
            {v}
          </option>
        ))}
      </select>
    </label>
  )
}
export const enter = (fn) => (e) => {
  if (e.key === 'Enter' && !e.nativeEvent.isComposing) {
    e.preventDefault()
    fn()
  }
}
export function Details({ children, title, subtitle, icon, action }) {
  return (
    <button className="detail" onClick={action}>
      {icon}
      <span className="para">
        <strong>{title}</strong>
        {subtitle && <small>{subtitle}</small>}
      </span>
      {children}
      <ChevronRight size={17} className="chev" />
    </button>
  )
}
