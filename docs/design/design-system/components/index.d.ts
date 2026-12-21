import type * as React from 'react';

export type Hue = 'violet' | 'peach' | 'green' | 'amber' | 'blue' | 'red' | 'teal' | 'gray';
export type IconName = 'trash' | 'refresh' | 'pencil' | 'plus' | 'x' | 'up' | 'down' | 'dup' | 'copy' | 'chevR' | 'chevL' | 'chevD' | 'undo' | 'redo' | 'sun' | 'moon' | 'check' | 'checkCircle' | 'ban' | 'alertCircle' | 'spin' | 'layers' | 'spark' | 'tag' | 'search' | 'link' | 'folder' | 'folderOpen' | 'file' | 'save' | 'arrowR' | 'plug' | 'qr' | 'download' | 'external' | 'panelLeft' | 'monitor' | 'smartphone' | 'locate' | 'rules' | 'lib' | 'settings' | 'sliders' | 'eye' | 'surge' | 'shadowrocket' | 'contrast';

export interface IconProps { name: IconName; size?: 'md' | 'sm' | number; stroke?: number; label?: string; className?: string; style?: React.CSSProperties }
export declare function Icon(props: IconProps): React.ReactElement;

export interface TipProps { text: string; left?: boolean; className?: string; style?: React.CSSProperties; children?: React.ReactNode }
export declare function Tip(props: TipProps): React.ReactElement;

export interface ButtonProps extends Omit<React.ButtonHTMLAttributes<HTMLButtonElement>, 'children'> {
  /** a hue, never a meaning; 'ghost' has no fill, 'code' is the outline button for the code block */
  tone?: 'neutral' | 'violet' | 'peach' | 'green' | 'red' | 'ghost' | 'code';
  size?: 'md' | 'sm';
  /** solid (default); row = dashed full-width add; link = text-like; word = a tiny bordered word, toggling or static */
  variant?: 'solid' | 'row' | 'link' | 'word';
  icon?: IconName; iconSize?: 'md' | 'sm';
  label?: React.ReactNode; children?: React.ReactNode;
  /** hover tooltip; required in spirit for an icon-only button (with aria-label) */
  tip?: string;
  /** logic only: rendered as a non-interactive span */
  static?: boolean;
}
export declare function Button(props: ButtonProps): React.ReactElement;

export interface IconButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  icon?: IconName; /** the accessible name (required) */ label: string; tip?: string;
  hue?: Hue; confirm?: boolean; confirmText?: string; size?: 'md' | 'sm'; iconSize?: 'md' | 'sm';
}
export declare function IconButton(props: IconButtonProps): React.ReactElement;

export interface IconTileProps { icon?: IconName; hue?: Hue; variant?: 'solid' | 'outline' | 'on-tint'; className?: string; style?: React.CSSProperties }
export declare function IconTile(props: IconTileProps): React.ReactElement;

export interface InputProps extends React.InputHTMLAttributes<HTMLInputElement> { size?: 'md' | 'sm'; mono?: boolean; multiline?: boolean; invalid?: boolean }
export declare function Input(props: InputProps): React.ReactElement;

export interface InlineEditProps extends React.InputHTMLAttributes<HTMLInputElement> { className?: string; style?: React.CSSProperties }
export declare function InlineEdit(props: InlineEditProps): React.ReactElement;

export interface CheckboxProps extends React.InputHTMLAttributes<HTMLInputElement> { /** accessible name when there is no visible text */ label?: string; children?: React.ReactNode }
export declare function Checkbox(props: CheckboxProps): React.ReactElement;

export interface SwitchProps { on: boolean; onChange?: (next: boolean, e: React.MouseEvent) => void; label?: string; disabled?: boolean; className?: string; style?: React.CSSProperties }
export declare function Switch(props: SwitchProps): React.ReactElement;

export interface SegmentedItem { value: string; label?: string; icon?: IconName; ariaLabel?: string }
export interface SegmentedProps { items: SegmentedItem[]; value: string; onChange?: (value: string, e: React.MouseEvent) => void; hue?: Hue; 'aria-label'?: string; className?: string; style?: React.CSSProperties }
export declare function Segmented(props: SegmentedProps): React.ReactElement;

export interface TabItem { value: string; label: string; count?: number | string; hue?: Hue }
/** the bar and its pages as one piece: children = one page per item, all rendered on a track that slides to the page
 *  picked (motion: fade by default); height 'max' (tallest page, default) | 'active' (the current page's, animated) | px (fixed, pages scroll).
 *  Without children it is just the bar. */
export interface TabsProps { items: TabItem[]; value: string; onChange?: (value: string, e: React.KeyboardEvent | React.MouseEvent) => void; children?: React.ReactNode; motion?: 'fade' | 'slide' | 'axis' | 'roll' | 'none'; height?: 'max' | 'active' | number; variant?: 'pill' | 'bar'; panelClassName?: string; 'aria-label'?: string; className?: string; style?: React.CSSProperties }
export declare function Tabs(props: TabsProps): React.ReactElement;

export interface DropdownProps extends Omit<React.ButtonHTMLAttributes<HTMLButtonElement>, 'children'> {
  label?: React.ReactNode; children?: React.ReactNode; size?: 'md' | 'sm'; quiet?: boolean; /** the chevron, or a plus in its place */ caret?: 'chevron' | 'plus'; mono?: boolean; block?: boolean;
  /** the value shown needs attention / is not acceptable */ state?: 'warn' | 'error'; open?: boolean;
}
export declare function Dropdown(props: DropdownProps): React.ReactElement;

export interface MenuItem { value?: string; label: React.ReactNode; hint?: string; note?: string; selected?: boolean; disabled?: boolean; onSelect?: (value: string | undefined, e: React.MouseEvent) => void }
export interface MenuProps { items: MenuItem[]; onSelect?: (value: string | undefined, item: MenuItem, e: React.MouseEvent) => void; onClose?: (e: React.KeyboardEvent) => void; onKeyDown?: (e: React.KeyboardEvent) => void; mono?: boolean; direction?: 'down' | 'up'; align?: 'left' | 'right'; autoFocus?: boolean; 'aria-label'?: string; className?: string; style?: React.CSSProperties }
export declare function Menu(props: MenuProps): React.ReactElement;

/** checked: the chosen item (single) or a ticked box (multiple); 'mixed' — multiple only — a box standing for several things of which only some are on */
export interface GroupMenuItem { value?: string; label: React.ReactNode; hint?: string; checked?: boolean | 'mixed'; disabled?: boolean; onSelect?: (value: string | undefined, e: React.MouseEvent) => void }
/** a group with a label sits under that heading, its items one step in; with a head — an item that stands for the whole group — that item tops the group and the others hang under it (give one or the other); with neither it is a bare section */
export interface GroupMenuGroup { label?: string; head?: GroupMenuItem; items: GroupMenuItem[] }
/** the Menu's listbox with its items in groups; multiple = a set of check boxes that stays open while picking (the consumer keeps the state and closes it) */
export interface GroupMenuProps { groups: GroupMenuGroup[]; multiple?: boolean; onSelect?: (value: string | undefined, item: GroupMenuItem, e: React.MouseEvent) => void; onClose?: (e: React.KeyboardEvent) => void; onKeyDown?: (e: React.KeyboardEvent) => void; direction?: 'down' | 'up'; align?: 'left' | 'right'; autoFocus?: boolean; 'aria-label'?: string; className?: string; style?: React.CSSProperties }
export declare function GroupMenu(props: GroupMenuProps): React.ReactElement;

export interface LabelProps { tier?: 'solid' | 'outline' | 'status' | 'neutral' | 'text'; hue?: Hue; dashed?: boolean; soft?: boolean; tall?: boolean; icon?: IconName; mono?: boolean; strike?: boolean; lift?: boolean; tip?: string; title?: string; onClick?: (e: React.MouseEvent) => void; className?: string; style?: React.CSSProperties; children?: React.ReactNode }
export declare function Label(props: LabelProps): React.ReactElement;

export interface ChipProps { variant?: 'plain' | 'solid' | 'dashed' | 'mono' | 'more'; hue?: Hue; onClick?: (e: React.MouseEvent) => void; onRemove?: (e: React.MouseEvent) => void; removeLabel?: string; title?: string; className?: string; style?: React.CSSProperties; children?: React.ReactNode }
export declare function Chip(props: ChipProps): React.ReactElement;

export interface CountProps { n: number | string; large?: boolean; /** a way to go and see what it counts: a target mark before the number, a control's edge and face */ locate?: boolean; hue?: Hue; tip?: string; 'aria-label'?: string; onClick?: (e: React.MouseEvent) => void; className?: string; style?: React.CSSProperties }
export declare function Count(props: CountProps): React.ReactElement;

export interface QrCodeProps { value: string; size?: number; level?: 'L' | 'M' | 'Q' | 'H'; quiet?: number; overflow?: React.ReactNode; 'aria-label'?: string; className?: string; style?: React.CSSProperties }
export interface QrMatrix { size: number; modules: boolean[][]; version: number; mask: number; ecl: 'L' | 'M' | 'Q' | 'H'; bytes: number }
export declare function QrCode(props: QrCodeProps): React.ReactElement;
export declare namespace QrCode { function encode(value: string, level?: 'L' | 'M' | 'Q' | 'H'): QrMatrix | null }

export interface SideNavItemAction { icon?: IconName; label: string; tip?: string | false; onClick?: (e: React.MouseEvent) => void }
export interface SideNavItem { value: string; label: React.ReactNode; icon?: IconName; image?: string; tint?: boolean; sub?: React.ReactNode; tags?: { text: React.ReactNode; hue?: Hue; soft?: boolean }[]; count?: number | string; action?: SideNavItemAction; disabled?: boolean }
export interface SideNavGroup { key?: string; label?: React.ReactNode; icon?: IconName; pin?: 'bottom'; items: SideNavItem[] }
export interface SideNavProps { items?: SideNavItem[]; groups?: SideNavGroup[]; value: string; onChange?: (value: string, e: React.SyntheticEvent) => void; mode?: 'wide' | 'narrow' | 'hidden'; onModeChange?: (mode: 'wide' | 'narrow' | 'hidden', e: React.SyntheticEvent) => void; toggle?: boolean; title?: React.ReactNode; icon?: IconName; iconSize?: number; width?: number; narrowWidth?: number; 'aria-label'?: string; className?: string; style?: React.CSSProperties; children?: React.ReactNode }
export declare function SideNav(props: SideNavProps): React.ReactElement;

export interface CardProps { variant?: 'default' | 'clip' | 'tint' | 'code' | 'panel'; hue?: Hue; as?: keyof JSX.IntrinsicElements; id?: string; className?: string; style?: React.CSSProperties; children?: React.ReactNode }
export declare function Card(props: CardProps): React.ReactElement;

declare global { interface Window { Convertor: {
  Icon: typeof Icon; Tip: typeof Tip; Button: typeof Button; IconButton: typeof IconButton; IconTile: typeof IconTile; Input: typeof Input; InlineEdit: typeof InlineEdit;
  Checkbox: typeof Checkbox; Switch: typeof Switch; Segmented: typeof Segmented; Tabs: typeof Tabs; Dropdown: typeof Dropdown; Menu: typeof Menu; GroupMenu: typeof GroupMenu; Label: typeof Label; Chip: typeof Chip; Count: typeof Count; Card: typeof Card; QrCode: typeof QrCode; SideNav: typeof SideNav;
  icons: Record<IconName, string>; hues: Hue[];
} } }

