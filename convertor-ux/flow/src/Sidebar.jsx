import { useEffect, useLayoutEffect, useRef, useState } from 'react'
import { Waves, Database, Layers3, Settings, Ellipsis, X } from 'lucide-react'

const smallScreen = window.matchMedia('(max-width: 759px)')

export function useNavigation() {
  const [narrow, setNarrow] = useState(smallScreen.matches)
  const [expanded, setExpanded] = useState(true)
  const [shown, setShown] = useState(false)
  const [page, setPage] = useState('plan')
  useEffect(() => {
    const change = (e) => {
      setNarrow(e.matches)
      setShown(false)
    }
    smallScreen.addEventListener('change', change)
    return () => smallScreen.removeEventListener('change', change)
  }, [])
  return {
    page,
    navigate: (next) => {
      setPage(next)
      setShown(false)
      window.scrollTo({ top: 0 })
    },
    narrow,
    drawer: narrow && shown,
    visible: narrow ? shown : expanded,
    toggle: () => (narrow ? setShown(!shown) : setExpanded(!expanded)),
    dismiss: () => setShown(false),
  }
}

export function Sidebar({ nav, count, name, open }) {
  const drawer = useRef(null)
  useLayoutEffect(() => {
    if (!nav.drawer) return
    const el = drawer.current
    el.showModal()
    return () => el.close()
  }, [nav.drawer])
  function link(page, label, Icon, detail) {
    return (
      <button
        className="nav-entry"
        aria-label={label}
        aria-controls="content"
        aria-current={nav.page === page ? 'page' : undefined}
        onClick={() => nav.navigate(page)}
      >
        <Icon />
        {label}
        {detail}
      </button>
    )
  }
  const content = (
    <aside id="workspace-nav" aria-label="侧边栏">
      <div className="brand">
        <Waves size={27} strokeWidth={3.1} />
        Convertor
        {nav.narrow && (
          <button className="icon" aria-label="关闭侧边栏" onClick={nav.dismiss}>
            <X />
          </button>
        )}
      </div>
      <nav aria-label="工作台">
        {link('subscriptions', '订阅', Database, <span className="count">{count}</span>)}
        <div className="nav-plans" role="group" aria-label="方案">
          <button className="nav-entry" aria-controls="content" onClick={() => nav.navigate('plan')}>
            <Layers3 />
            方案
          </button>
          <div className="nav-plan">
            <button
              className="plan-link"
              aria-current={nav.page === 'plan' || nav.page === 'match' ? 'page' : undefined}
              aria-controls="content"
              title={name}
              onClick={() => nav.navigate('plan')}
            >
              {name}
            </button>
            <button
              className="icon"
              aria-label={'方案菜单，' + name}
              aria-haspopup="dialog"
              onClick={(e) => {
                nav.dismiss()
                open({ type: 'plan', el: e.currentTarget })
              }}
            >
              <Ellipsis />
            </button>
          </div>
        </div>
        <div className="nav-foot">{link('settings', '设置', Settings)}</div>
      </nav>
    </aside>
  )
  if (!nav.visible) return null
  if (!nav.narrow) return content
  return (
    <dialog
      className="drawer"
      aria-label="工作台导航"
      ref={drawer}
      onCancel={nav.dismiss}
      onPointerDown={(e) => {
        if (e.target === drawer.current && e.clientX > drawer.current.getBoundingClientRect().right)
          nav.dismiss()
      }}
    >
      {content}
    </dialog>
  )
}
