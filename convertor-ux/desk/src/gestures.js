import { useEffect, useLayoutEffect, useRef, useState } from 'react'
import { pairing, placeRow, rowsOf } from './desk.js'

export function useGestures({ root, doc, commit, join, hold }) {
  const [drag, setDrag] = useState(null)
  const off = useRef(null)
  const skipClick = useRef(false)
  useEffect(() => () => off.current?.(), [])
  function begin(e, id, reorder = false) {
    if (e.button !== 0 || !e.isPrimary) return
    const handle = e.target.closest('.draft-editor .hd')
    if (
      !reorder &&
      (e.target.closest('button, label, select, textarea') ||
        (!handle && e.target.closest('input,.editor-wrap')) ||
        (handle && e.target.matches('input:focus')))
    )
      return
    off.current?.()
    const { clientX: x, clientY: y, pointerId } = e
    const rowIndex = rowsOf(doc).findIndex((w) => w.id === id)
    const origin = e.currentTarget
    let moving = false
    function destination(event) {
      const { clientX: X, clientY: Y } = event
      if (reorder) {
        const list = [...root.current.querySelectorAll('[data-row]')].filter(
          (el) => el.dataset.row !== 'rest' && el.dataset.row !== id,
        )
        const at = list.filter((el) => {
          const box = el.getBoundingClientRect()
          return Y > box.top + box.height / 2
        }).length
        return { offset: at - rowIndex, before: list[at]?.dataset.row || 'rest' }
      }
      const over = document.elementFromPoint(X, Y)?.closest('[data-drop]')?.dataset.drop
      const pair = pairing(doc, id, over, true)
      return pair ? { over, pair } : {}
    }
    function move(ev) {
      if (ev.pointerId !== pointerId) return
      if (!moving && Math.hypot(ev.clientX - x, ev.clientY - y) < 5) return
      if (!moving) {
        origin.setPointerCapture?.(pointerId)
        moving = true
      }
      ev.preventDefault()
      const pane = document.elementFromPoint(ev.clientX, ev.clientY)?.closest('.scroll')
      if (pane) {
        const box = pane.getBoundingClientRect()
        if (ev.clientY < box.top + 36) pane.scrollTop -= 14
        if (ev.clientY > box.bottom - 36) pane.scrollTop += 14
      }
      setDrag({ id, reorder, x: ev.clientX, y: ev.clientY, ...destination(ev) })
    }
    function end(ev) {
      if (ev.pointerId !== pointerId) return
      off.current?.()
      setDrag(null)
      if (!moving) return
      skipClick.current = true
      setTimeout(() => {
        skipClick.current = false
      }, 0)
      if (ev.type !== 'pointerup') return
      const hit = destination(ev)
      if (reorder) {
        if (hit.offset) {
          commit((d) => placeRow(d, id, hit.offset))
          hold(null)
        }
      } else if (hit.pair) join(hit.pair)
    }
    function cancel(ev) {
      if (ev.key === 'Escape') {
        ev.stopPropagation()
        off.current?.()
        setDrag(null)
      }
    }
    off.current = () => {
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', end)
      window.removeEventListener('pointercancel', end)
      window.removeEventListener('keydown', cancel, true)
      off.current = null
    }
    window.addEventListener('pointermove', move, { passive: false })
    window.addEventListener('pointerup', end)
    window.addEventListener('pointercancel', end)
    window.addEventListener('keydown', cancel, true)
  }
  function capture(e) {
    if (skipClick.current) {
      e.preventDefault()
      e.stopPropagation()
      skipClick.current = false
    }
  }
  return { begin, capture, drag }
}

// Move a whole route when its priority changes. Never animate rules apart from their targets.
export function useMovement(root, doc) {
  const positions = useRef(new Map())
  const last = useRef(null)
  useLayoutEffect(() => {
    if (!root.current) return
    if (last.current === doc) return
    const changed = last.current != null
    const calm = window.matchMedia('(prefers-reduced-motion: reduce)').matches
    const next = new Map()
    root.current.querySelectorAll('[data-row]').forEach((el) => {
      const key = el.dataset.row,
        old = positions.current.get(key)
      const y = el.offsetTop
      next.set(key, y)
      if (
        !calm &&
        changed &&
        old != null &&
        Math.abs(old - y) > 4 &&
        el.animate &&
        !el.querySelector('.at-route')
      ) {
        el.animate([{ transform: 'translateY(' + (old - y) + 'px)' }, { transform: 'none' }], {
          duration: 195,
          easing: 'cubic-bezier(.2,.9,.25,1)',
        })
      }
    })
    positions.current = next
    last.current = doc
  })
}
