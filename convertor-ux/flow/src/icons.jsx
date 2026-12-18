import {
  Waves,
  Server,
  Ban,
  ShieldMinus,
  Earth,
  Layers3,
  Compass,
  MonitorPlay,
  Zap,
  Globe2,
  BriefcaseBusiness,
  Gamepad2,
  Headphones,
  Plane,
  Home,
  Orbit,
  Code2,
  Laptop,
  Cloud,
  Sparkles,
  Ellipsis,
  Radio,
  Workflow,
  ArrowRightLeft,
  Network,
  Shield,
  Film,
} from 'lucide-react'
import {
  SiYoutube,
  SiNetflix,
  SiGithub,
  SiSpotify,
  SiTelegram,
  SiDiscord,
  SiSteam,
  SiClaude,
  SiApple,
  SiBilibili,
} from 'react-icons/si'
import { colors } from './model.js'

const services = {
  youtube: [SiYoutube, '#ff0033', 1.12],
  netflix: [SiNetflix, '#e50914'],
  github: [SiGithub, '#16191e'],
  telegram: [SiTelegram, '#269edc'],
  spotify: [SiSpotify, '#1db954'],
  discord: [SiDiscord, '#5865f2'],
  steam: [SiSteam, '#182f46'],
  claude: [SiClaude, '#d97757'],
  apple: [SiApple, '#1b1c1f'],
  bilibili: [SiBilibili, '#fc8caf'],
}
export const symbols = {
  film: MonitorPlay,
  zap: Zap,
  compass: Compass,
  layers: Layers3,
  case: BriefcaseBusiness,
  game: Gamepad2,
  phones: Headphones,
  plane: Plane,
  orbit: Orbit,
  code: Code2,
  desktop: Laptop,
  cloud: Cloud,
  spark: Sparkles,
  radio: Radio,
  network: Network,
  wave: Waves,
}
const all = {
  ...symbols,
  ban: Ban,
  server: Server,
  shield: ShieldMinus,
  earth: Earth,
  home: Home,
  globe: Globe2,
  rest: Ellipsis,
  shield2: Shield,
  video: Film,
  network: Network,
  flow: Workflow,
  swap: ArrowRightLeft,
}
export function Glyph({ name, size = 20 }) {
  const brand = Object.hasOwn(services, name) ? services[name] : null
  if (brand) {
    const [Symbol, color, scale = 1] = brand
    return <Symbol size={Math.round(size * scale)} color={color} aria-hidden="true" />
  }
  const Symbol = Object.hasOwn(all, name) ? all[name] : Globe2
  return <Symbol size={size} strokeWidth={name === 'rest' ? 2.5 : 1.85} aria-hidden="true" />
}
export const paint = (color) => ({
  '--ink': colors[color].ink,
  '--tint': colors[color].soft,
  '--line': colors[color].line,
})
export function DestinationSymbol({ group, small = false }) {
  return (
    <span style={paint(group.color)} className={'symbol' + (small ? ' small' : '')}>
      <Glyph name={group.icon} size={small ? 16 : 20} />
    </span>
  )
}
