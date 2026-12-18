import { useLayoutEffect, useRef } from 'react'

// The route has a fixed place in the list. Its editor borrows nearby space
// temporarily and never participates in the layout of neighbouring routes.
export function AtRoute({ children, group, close }) {
  const ref = useRef(null)
  useLayoutEffect(() => {
    const place = ref.current
    const row = place.closest('.line')
    const anchor = row.querySelector('.way .on-hand')
    if (!anchor) return
    const routes = row.closest('.routes')
    const card = place.querySelector('.editor-wrap')
    const adjust = () => {
      const rect = anchor.getBoundingClientRect()
      const bounds = routes.getBoundingClientRect()
      const vw = document.documentElement.clientWidth,
        vh = window.innerHeight
      const pad = vw <= 680 ? 12 : 18
      const gap = 12
      const rightEdge = Math.min(vw - pad, bounds.right - 8)
      const maxWidth = Math.min(414, vw - 2 * pad)
      const ruleEnd = row.querySelector('.from').getBoundingClientRect().right
      const target = row.querySelector('.dest').getBoundingClientRect().left
      const items = row.querySelectorAll('.from .rs')
      const last = items[items.length - 1].getBoundingClientRect()
      let x = (!group && last.top === rect.top ? last.right : rect.right) + gap
      let width = group ? maxWidth : Math.min(356, maxWidth)
      let side = false
      if (vw > 680 && group && rightEdge - x >= Math.min(width, 345)) {
        width = Math.min(width, rightEdge - x)
        side = true
      } else if (vw > 980 && !group && ruleEnd - x >= width) {
        side = true
      } else {
        x = group ? target : rect.left
        x = Math.max(pad, Math.min(x, vw - pad - width))
      }
      if (vw <= 680) x = (vw - width) / 2
      const topMargin = vh > 540 ? 56 : pad
      let top = rect.top - 5,
        height = vh - topMargin - pad
      if (!side) {
        const above = rect.top - topMargin - gap
        const below = vh - rect.bottom - pad - gap
        const inPlace = below >= Math.min(322, above)
        height = Math.max(below, above)
        if (inPlace) {
          top = rect.bottom + gap
          height = below
        } else {
          top = rect.top - gap - card.offsetHeight
          height = above
        }
        if (height < 234) {
          height = vh - pad * 2
          top = vh - pad - Math.min(card.offsetHeight, height)
        }
      }
      top = Math.max(pad, Math.min(top, vh - pad - card.offsetHeight))
      place.style.setProperty('--available-height', Math.max(130, Math.floor(height)) + 'px')
      Object.assign(place.style, {
        left: Math.round(x) + 'px',
        top: Math.round(top) + 'px',
        width: Math.floor(width) + 'px',
      })
    }
    function onScroll() {
      const rect = anchor.getBoundingClientRect(),
        box = routes.getBoundingClientRect()
      if (rect.bottom < box.top || rect.top > box.bottom) close()
      else adjust()
    }
    adjust()
    const observer = new ResizeObserver(adjust)
    observer.observe(card)
    observer.observe(anchor)
    observer.observe(routes)
    window.addEventListener('resize', adjust)
    routes.addEventListener('scroll', onScroll)
    return () => {
      observer.disconnect()
      window.removeEventListener('resize', adjust)
      routes.removeEventListener('scroll', onScroll)
    }
  }, [group, children.key])
  return (
    <div className="at-route" ref={ref}>
      {children}
    </div>
  )
}
