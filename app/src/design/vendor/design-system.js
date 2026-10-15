import React from 'react';
/* @ds-bundle: {"format":4,"namespace":"DesignEngineeringSystem_387d15","components":[{"name":"Button","sourcePath":"components/core/Button.jsx"},{"name":"HoldToConfirm","sourcePath":"components/core/HoldToConfirm.jsx"},{"name":"Icon","sourcePath":"components/core/Icon.jsx"},{"name":"Accordion","sourcePath":"components/disclosure/Accordion.jsx"},{"name":"Tabs","sourcePath":"components/disclosure/Tabs.jsx"},{"name":"Toaster","sourcePath":"components/feedback/Toaster.jsx"},{"name":"PrototypePicker","sourcePath":"components/harness/PrototypePicker.jsx"},{"name":"ScrollReveal","sourcePath":"components/motion/ScrollReveal.jsx"},{"name":"Stagger","sourcePath":"components/motion/Stagger.jsx"},{"name":"Drawer","sourcePath":"components/overlays/Drawer.jsx"},{"name":"Dropdown","sourcePath":"components/overlays/Dropdown.jsx"},{"name":"Modal","sourcePath":"components/overlays/Modal.jsx"},{"name":"Tooltip","sourcePath":"components/overlays/Tooltip.jsx"}],"sourceHashes":{"components/core/Button.jsx":"a467f75ceba3","components/core/HoldToConfirm.jsx":"4b4171ef3571","components/core/Icon.jsx":"d55bb2a62cb8","components/disclosure/Accordion.jsx":"b68558dc18d2","components/disclosure/Tabs.jsx":"6e1a38d5b4d6","components/feedback/Toaster.jsx":"50b17b6c08bf","components/harness/PrototypePicker.jsx":"7e9c70f1567f","components/motion/ScrollReveal.jsx":"b4c62a88b7bf","components/motion/Stagger.jsx":"bf05c382569a","components/overlays/Drawer.jsx":"3dd5d1c370c4","components/overlays/Dropdown.jsx":"9d54dd69333f","components/overlays/Modal.jsx":"3f5863d474e6","components/overlays/Tooltip.jsx":"bda0a47c83d7","ui_kits/prototype-harness/Stage.jsx":"735d9c66943c","ui_kits/prototype-harness/Variants.jsx":"1604a4ff198f"},"inlinedExternals":[],"unexposedExports":[{"name":"toast","sourcePath":"components/feedback/Toaster.jsx"}]} */

const DesignSystem = (() => {

const __ds_ns = {};

const __ds_scope = {};

(__ds_ns.__errors = __ds_ns.__errors || []);

// components/core/Button.jsx
try { (() => {
function _extends() { return _extends = Object.assign ? Object.assign.bind() : function (n) { for (var e = 1; e < arguments.length; e++) { var t = arguments[e]; for (var r in t) ({}).hasOwnProperty.call(t, r) && (n[r] = t[r]); } return n; }, _extends.apply(null, arguments); }
function Button({
  variant = 'secondary',
  size = 'md',
  disabled,
  children,
  onClick,
  type = 'button',
  style,
  ...rest
}) {
  return /*#__PURE__*/React.createElement("button", _extends({
    type: type,
    className: "ek-btn",
    "data-variant": variant,
    "data-size": size,
    disabled: disabled,
    onClick: onClick,
    style: style
  }, rest), children);
}
Object.assign(__ds_scope, { Button });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/core/Button.jsx", error: String((e && e.message) || e) }); }

// components/core/Icon.jsx
try { (() => {
function _extends() { return _extends = Object.assign ? Object.assign.bind() : function (n) { for (var e = 1; e < arguments.length; e++) { var t = arguments[e]; for (var r in t) ({}).hasOwnProperty.call(t, r) && (n[r] = t[r]); } return n; }, _extends.apply(null, arguments); }
// Lucide (lucide.dev, ISC) path data — substitution; the source repo ships no icon set.
const PATHS = {
  'chevron-down': ['m6 9 6 6 6-6'],
  check: ['M20 6 9 17l-5-5'],
  x: ['M18 6 6 18', 'm6 6 12 12'],
  info: ['M12 16v-4', 'M12 8h.01', 'circle:12,12,10'],
  'circle-check': ['circle:12,12,10', 'm9 12 2 2 4-4'],
  'circle-x': ['circle:12,12,10', 'm15 9-6 6', 'm9 9 6 6'],
  'triangle-alert': ['m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3', 'M12 9v4', 'M12 17h.01'],
  'trash-2': ['M3 6h18', 'M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6', 'M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2', 'M10 11v6', 'M14 11v6'],
  'rotate-ccw': ['M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8', 'M3 3v5h5'],
  copy: ['rect:8,8,14,14,2', 'M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2'],
  'more-horizontal': ['circle:12,12,1', 'circle:19,12,1', 'circle:5,12,1'],
  loader: ['M21 12a9 9 0 1 1-6.219-8.56']
};
function Icon({
  name,
  size = 16,
  strokeWidth = 2,
  style,
  ...rest
}) {
  const parts = PATHS[name] || [];
  return /*#__PURE__*/React.createElement("svg", _extends({
    width: size,
    height: size,
    viewBox: "0 0 24 24",
    fill: "none",
    stroke: "currentColor",
    strokeWidth: strokeWidth,
    strokeLinecap: "round",
    strokeLinejoin: "round",
    "aria-hidden": "true",
    style: {
      flexShrink: 0,
      ...style
    }
  }, rest), parts.map((p, i) => {
    if (p.startsWith('circle:')) {
      const [cx, cy, r] = p.slice(7).split(',');
      return /*#__PURE__*/React.createElement("circle", {
        key: i,
        cx: cx,
        cy: cy,
        r: r
      });
    }
    if (p.startsWith('rect:')) {
      const [x, y, w, h, rx] = p.slice(5).split(',');
      return /*#__PURE__*/React.createElement("rect", {
        key: i,
        x: x,
        y: y,
        width: w,
        height: h,
        rx: rx
      });
    }
    return /*#__PURE__*/React.createElement("path", {
      key: i,
      d: p
    });
  }));
}
Object.assign(__ds_scope, { Icon });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/core/Icon.jsx", error: String((e && e.message) || e) }); }

// components/core/HoldToConfirm.jsx
try { (() => {
const {
  useRef,
  useState
} = React;
function HoldToConfirm({
  children = 'Hold to delete',
  confirmLabel,
  duration = 2000,
  onConfirm,
  size = 'md',
  disabled
}) {
  const [holding, setHolding] = useState(false);
  const timer = useRef(null);
  const start = e => {
    if (disabled || holding) return;
    e.currentTarget.setPointerCapture?.(e.pointerId);
    setHolding(true);
    timer.current = setTimeout(() => {
      setHolding(false);
      onConfirm && onConfirm();
    }, duration);
  };
  const stop = () => {
    clearTimeout(timer.current);
    setHolding(false);
  };
  const label = /*#__PURE__*/React.createElement(React.Fragment, null, /*#__PURE__*/React.createElement(__ds_scope.Icon, {
    name: "trash-2",
    size: 14
  }), children);
  return /*#__PURE__*/React.createElement("button", {
    type: "button",
    className: "ek-btn ek-hold",
    "data-size": size,
    "data-holding": holding ? '' : undefined,
    disabled: disabled,
    onPointerDown: start,
    onPointerUp: stop,
    onPointerCancel: stop,
    onPointerLeave: stop,
    style: {
      ['--duration-hold']: duration + 'ms'
    }
  }, label, /*#__PURE__*/React.createElement("span", {
    className: "ek-hold-overlay",
    "aria-hidden": "true"
  }, /*#__PURE__*/React.createElement(__ds_scope.Icon, {
    name: "trash-2",
    size: 14
  }), confirmLabel || children));
}
Object.assign(__ds_scope, { HoldToConfirm });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/core/HoldToConfirm.jsx", error: String((e && e.message) || e) }); }

// components/disclosure/Accordion.jsx
try { (() => {
const {
  useLayoutEffect,
  useRef,
  useState
} = React;
function Item({
  item,
  open,
  onToggle
}) {
  const inner = useRef(null);
  const [h, setH] = useState(open ? 'auto' : 0);
  useLayoutEffect(() => {
    setH(open ? inner.current.offsetHeight : 0);
  }, [open]);
  return /*#__PURE__*/React.createElement("div", {
    className: "ek-acc-item",
    "data-open": open ? '' : undefined
  }, /*#__PURE__*/React.createElement("button", {
    type: "button",
    className: "ek-acc-trigger",
    "aria-expanded": open,
    onClick: onToggle
  }, item.title, /*#__PURE__*/React.createElement(__ds_scope.Icon, {
    name: "chevron-down",
    size: 16,
    className: "ek-acc-chevron"
  })), /*#__PURE__*/React.createElement("div", {
    className: "ek-acc-content",
    style: {
      height: h
    }
  }, /*#__PURE__*/React.createElement("div", {
    ref: inner,
    className: "ek-acc-inner"
  }, item.content)));
}
function Accordion({
  items = [],
  multiple = false,
  defaultOpen = []
}) {
  const [open, setOpen] = useState(defaultOpen);
  const toggle = i => setOpen(o => o.includes(i) ? o.filter(x => x !== i) : multiple ? [...o, i] : [i]);
  return /*#__PURE__*/React.createElement("div", {
    className: "ek-accordion"
  }, items.map((it, i) => /*#__PURE__*/React.createElement(Item, {
    key: i,
    item: it,
    open: open.includes(i),
    onToggle: () => toggle(i)
  })));
}
Object.assign(__ds_scope, { Accordion });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/disclosure/Accordion.jsx", error: String((e && e.message) || e) }); }

// components/disclosure/Tabs.jsx
try { (() => {
const {
  useLayoutEffect,
  useRef,
  useState
} = React;
function Tabs({
  items = [],
  value,
  defaultValue,
  onChange
}) {
  const [inner, setInner] = useState(defaultValue ?? items[0]);
  const active = value ?? inner;
  const wrap = useRef(null);
  const refs = useRef({});
  const [clip, setClip] = useState(null);
  const [ready, setReady] = useState(false);
  useLayoutEffect(() => {
    const el = refs.current[active],
      w = wrap.current;
    if (!el || !w) return;
    const l = el.offsetLeft,
      r = w.offsetWidth - (el.offsetLeft + el.offsetWidth);
    setClip('inset(4px ' + r + 'px 4px ' + l + 'px round 999px)');
    if (!ready) requestAnimationFrame(() => setReady(true));
  }, [active, items.join('|')]);
  const pick = v => {
    setInner(v);
    onChange && onChange(v);
  };
  return /*#__PURE__*/React.createElement("div", {
    className: "ek-tabs",
    ref: wrap,
    "data-noanim": ready ? undefined : ''
  }, /*#__PURE__*/React.createElement("div", {
    className: "ek-tabs-list",
    role: "tablist"
  }, items.map(it => /*#__PURE__*/React.createElement("button", {
    key: it,
    ref: n => refs.current[it] = n,
    role: "tab",
    "aria-selected": it === active,
    className: "ek-tab",
    onClick: () => pick(it)
  }, it))), /*#__PURE__*/React.createElement("div", {
    className: "ek-tabs-clip",
    "aria-hidden": "true",
    style: {
      clipPath: clip || 'inset(50%)'
    }
  }, /*#__PURE__*/React.createElement("div", {
    className: "ek-tabs-list",
    "data-copy": ""
  }, items.map(it => /*#__PURE__*/React.createElement("span", {
    key: it,
    className: "ek-tab",
    style: {
      display: 'inline-flex',
      alignItems: 'center'
    }
  }, it)))));
}
Object.assign(__ds_scope, { Tabs });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/disclosure/Tabs.jsx", error: String((e && e.message) || e) }); }

// components/feedback/Toaster.jsx
try { (() => {
const {
  useEffect,
  useLayoutEffect,
  useRef,
  useState
} = React;
const listeners = new Set();
let uid = 0;
function emit(t) {
  listeners.forEach(l => l(t));
  return t.id;
}
function toast(title, opts = {}) {
  return emit({
    id: opts.id ?? ++uid,
    title,
    type: 'default',
    ...opts
  });
}
toast.success = (t, o) => toast(t, {
  ...o,
  type: 'success'
});
toast.error = (t, o) => toast(t, {
  ...o,
  type: 'error'
});
toast.info = (t, o) => toast(t, {
  ...o,
  type: 'info'
});
toast.warning = (t, o) => toast(t, {
  ...o,
  type: 'warning'
});
const ICONS = {
  success: 'circle-check',
  error: 'circle-x',
  info: 'info',
  warning: 'triangle-alert'
};
function Toaster({
  visibleToasts = 3,
  gap = 14,
  duration = 4000,
  expand = false,
  richColors = false,
  local = false
}) {
  const [toasts, setToasts] = useState([]);
  const [hover, setHover] = useState(false);
  const [heights, setHeights] = useState({});
  const timers = useRef({});
  const nodes = useRef({});
  useLayoutEffect(() => {
    let changed = null;
    toasts.forEach(t => {
      const n = nodes.current[t.id];
      const hh = n ? n.scrollHeight : 0;
      if (hh > 0 && heights[t.id] !== hh) (changed = changed || {})[t.id] = hh;
    });
    if (changed) setHeights(s => ({
      ...s,
      ...changed
    }));
  }, [toasts.map(t => t.id + ':' + (t.description ? 1 : 0)).join('|')]);
  const remove = id => {
    setToasts(ts => ts.map(t => t.id === id ? {
      ...t,
      removed: true
    } : t));
    setTimeout(() => setToasts(ts => ts.filter(t => t.id !== id)), 400);
  };
  useEffect(() => {
    const l = t => {
      setToasts(ts => ts.some(x => x.id === t.id) ? ts.map(x => x.id === t.id ? {
        ...x,
        ...t
      } : x) : [{
        ...t,
        mounted: false
      }, ...ts]);
      setTimeout(() => setToasts(ts => ts.map(x => x.id === t.id ? {
        ...x,
        mounted: true
      } : x)), 16);
    };
    listeners.add(l);
    return () => listeners.delete(l);
  }, []);
  // timers pause while hovered (and while the tab is hidden)
  useEffect(() => {
    const paused = hover || document.hidden;
    toasts.forEach(t => {
      const d = t.duration ?? duration;
      if (t.removed || d === Infinity) return;
      if (paused) {
        clearTimeout(timers.current[t.id]?.h);
        return;
      }
      if (!timers.current[t.id]) timers.current[t.id] = {
        left: d
      };
      const rec = timers.current[t.id];
      clearTimeout(rec.h);
      rec.start = Date.now();
      rec.h = setTimeout(() => remove(t.id), rec.left);
    });
    return () => toasts.forEach(t => {
      const r = timers.current[t.id];
      if (r && r.h) {
        clearTimeout(r.h);
        r.left -= Date.now() - r.start;
      }
    });
  }, [toasts.length, hover]);
  const expanded = expand || hover;
  const live = toasts.filter(t => !t.removed);
  const frontH = heights[live[0]?.id] || 54;
  let offset = 0;
  return /*#__PURE__*/React.createElement("ol", {
    className: "ek-toaster",
    "data-local": local ? '' : undefined,
    onPointerEnter: () => setHover(true),
    onPointerLeave: () => setHover(false),
    "aria-label": "Notifications",
    style: {
      height: expanded ? live.reduce((a, t) => a + (heights[t.id] || 54) + gap, 0) : frontH
    }
  }, toasts.map(t => {
    const i = live.indexOf(t);
    const h = heights[t.id] || 54;
    let transform,
      opacity = 1;
    if (!t.mounted || t.removed) {
      transform = 'translateY(100%)';
      opacity = 0;
    } else if (expanded) {
      transform = 'translateY(' + -offset + 'px)';
      offset += h + gap;
    } else {
      transform = 'translateY(' + -i * gap + 'px) scale(' + (1 - i * 0.05) + ')';
    }
    if (i >= visibleToasts) opacity = 0;
    const type = richColors ? t.type : 'default';
    return /*#__PURE__*/React.createElement("li", {
      key: t.id,
      className: "ek-toast",
      "data-type": type,
      style: {
        transform,
        opacity,
        zIndex: 100 - Math.max(i, 0),
        height: !expanded && i > 0 ? frontH : undefined,
        overflow: 'hidden'
      },
      ref: n => {
        if (n) nodes.current[t.id] = n;else delete nodes.current[t.id];
      }
    }, ICONS[t.type] && /*#__PURE__*/React.createElement(__ds_scope.Icon, {
      name: ICONS[t.type],
      size: 16
    }), /*#__PURE__*/React.createElement("div", {
      className: "ek-toast-body"
    }, /*#__PURE__*/React.createElement("div", {
      className: "ek-toast-title"
    }, t.title), t.description && /*#__PURE__*/React.createElement("div", {
      className: "ek-toast-desc"
    }, t.description)), t.action && /*#__PURE__*/React.createElement("button", {
      className: "ek-toast-action",
      onClick: () => {
        t.action.onClick && t.action.onClick();
        remove(t.id);
      }
    }, t.action.label));
  }));
}
Toaster.toast = toast;
Object.assign(__ds_scope, { toast, Toaster });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/feedback/Toaster.jsx", error: String((e && e.message) || e) }); }

// components/harness/PrototypePicker.jsx
try { (() => {
const {
  useEffect,
  useLayoutEffect,
  useRef,
  useState
} = React;
function PrototypePicker({
  variants = [],
  value = 0,
  onChange,
  onReplay,
  position = 'bottom',
  local = false
}) {
  const nav = useRef(null);
  const items = useRef([]);
  const [hl, setHl] = useState({
    w: 0,
    x: 0
  });
  const [ready, setReady] = useState(false);
  const measure = () => {
    const el = items.current[value];
    if (el) setHl({
      w: el.offsetWidth,
      x: el.offsetLeft
    });
  };
  useLayoutEffect(measure, [value, variants.join('|')]);
  useEffect(() => {
    window.addEventListener('resize', measure);
    document.fonts && document.fonts.ready.then(measure);
    const t = setTimeout(measure, 50);
    return () => {
      window.removeEventListener('resize', measure);
      clearTimeout(t);
    };
  }, [value]);
  useEffect(() => {
    const t = setTimeout(() => setReady(true), 50);
    return () => clearTimeout(t);
  }, []);
  useEffect(() => {
    const onKey = e => {
      if (/^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName) || e.target.isContentEditable) return;
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      const n = parseInt(e.key, 10),
        N = variants.length;
      if (n >= 1 && n <= N) onChange && onChange(n - 1);else if (e.key === 'ArrowRight') onChange && onChange((value + 1) % N);else if (e.key === 'ArrowLeft') onChange && onChange((value - 1 + N) % N);else if ((e.key === 'r' || e.key === 'R') && onReplay) onReplay();
    };
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, [value, variants.length, onChange, onReplay]);
  return /*#__PURE__*/React.createElement("nav", {
    ref: nav,
    className: "proto-picker",
    "aria-label": "Prototype variants",
    "data-ready": ready ? '' : undefined,
    "data-position": position === 'top' ? 'top' : undefined,
    "data-local": local ? '' : undefined
  }, /*#__PURE__*/React.createElement("span", {
    className: "proto-picker-highlight",
    "aria-hidden": "true",
    style: {
      width: hl.w,
      transform: 'translateX(' + hl.x + 'px)'
    }
  }), variants.map((v, i) => /*#__PURE__*/React.createElement("button", {
    key: v,
    ref: n => items.current[i] = n,
    className: "proto-picker-item",
    "data-active": i === value ? '' : undefined,
    "aria-current": i === value ? 'true' : undefined,
    onClick: () => onChange && onChange(i)
  }, v)), onReplay && /*#__PURE__*/React.createElement(React.Fragment, null, /*#__PURE__*/React.createElement("span", {
    className: "proto-picker-divider",
    "aria-hidden": "true"
  }), /*#__PURE__*/React.createElement("button", {
    className: "proto-picker-item proto-picker-replay",
    "aria-label": "Replay animation (R)",
    onClick: onReplay
  }, "\u21BB")));
}
Object.assign(__ds_scope, { PrototypePicker });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/harness/PrototypePicker.jsx", error: String((e && e.message) || e) }); }

// components/motion/ScrollReveal.jsx
try { (() => {
const {
  useEffect,
  useRef,
  useState
} = React;
function ScrollReveal({
  children,
  margin = '-100px',
  style
}) {
  const ref = useRef(null);
  const [visible, setVisible] = useState(false);
  useEffect(() => {
    const io = new IntersectionObserver(([e]) => {
      if (e.isIntersecting) {
        setVisible(true);
        io.disconnect();
      }
    }, {
      rootMargin: margin
    });
    io.observe(ref.current);
    return () => io.disconnect();
  }, []);
  return /*#__PURE__*/React.createElement("div", {
    ref: ref,
    className: "ek-reveal",
    "data-visible": visible ? '' : undefined,
    style: style
  }, children);
}
Object.assign(__ds_scope, { ScrollReveal });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/motion/ScrollReveal.jsx", error: String((e && e.message) || e) }); }

// components/motion/Stagger.jsx
try { (() => {
function Stagger({
  step = 50,
  as = 'div',
  children,
  style
}) {
  const Tag = as;
  return /*#__PURE__*/React.createElement(Tag, {
    style: {
      display: 'contents',
      ...style
    }
  }, React.Children.map(children, (c, i) => /*#__PURE__*/React.createElement("div", {
    className: "ek-stagger-item",
    style: {
      animationDelay: i * step + 'ms'
    }
  }, c)));
}
Object.assign(__ds_scope, { Stagger });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/motion/Stagger.jsx", error: String((e && e.message) || e) }); }

// components/overlays/Drawer.jsx
try { (() => {
const {
  useRef
} = React;
function Drawer({
  open,
  onClose,
  children
}) {
  const el = useRef(null);
  const drag = useRef(null);
  const down = e => {
    if (drag.current) return; // multi-touch protection
    drag.current = {
      y: e.clientY,
      t: Date.now()
    };
    e.currentTarget.setPointerCapture(e.pointerId);
    el.current.setAttribute('data-dragging', '');
  };
  const move = e => {
    if (!drag.current) return;
    let d = e.clientY - drag.current.y;
    if (d < 0) d = -Math.pow(-d, 0.6); // damping past the top edge
    drag.current.d = d;
    el.current.style.transform = 'translateY(' + d + 'px)';
  };
  const up = () => {
    if (!drag.current) return;
    const d = drag.current.d || 0;
    const v = Math.abs(d) / (Date.now() - drag.current.t);
    drag.current = null;
    el.current.removeAttribute('data-dragging');
    el.current.style.transform = '';
    if (d > 0 && (d > el.current.offsetHeight * 0.4 || v > 0.11)) onClose && onClose();
  };
  return /*#__PURE__*/React.createElement(React.Fragment, null, /*#__PURE__*/React.createElement("div", {
    className: "ek-drawer-backdrop",
    "data-open": open ? '' : undefined,
    onClick: onClose
  }), /*#__PURE__*/React.createElement("div", {
    ref: el,
    className: "ek-drawer",
    role: "dialog",
    "aria-modal": "true",
    "data-open": open ? '' : undefined
  }, /*#__PURE__*/React.createElement("div", {
    className: "ek-drawer-handle",
    onPointerDown: down,
    onPointerMove: move,
    onPointerUp: up,
    onPointerCancel: up
  }), children));
}
Object.assign(__ds_scope, { Drawer });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/overlays/Drawer.jsx", error: String((e && e.message) || e) }); }

// components/overlays/Dropdown.jsx
try { (() => {
const {
  useEffect,
  useRef,
  useState
} = React;
function Dropdown({
  trigger,
  items = [],
  side = 'bottom',
  align = 'start',
  defaultOpen = false
}) {
  const [open, setOpen] = useState(defaultOpen);
  const ref = useRef(null);
  useEffect(() => {
    if (!open) return;
    const onDown = e => {
      if (ref.current && !ref.current.contains(e.target)) setOpen(false);
    };
    const onKey = e => {
      if (e.key === 'Escape') setOpen(false);
    };
    document.addEventListener('pointerdown', onDown);
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('pointerdown', onDown);
      document.removeEventListener('keydown', onKey);
    };
  }, [open]);
  return /*#__PURE__*/React.createElement("div", {
    className: "ek-anchor",
    ref: ref
  }, /*#__PURE__*/React.createElement("span", {
    onClick: () => setOpen(o => !o)
  }, trigger), /*#__PURE__*/React.createElement("div", {
    className: "ek-popover",
    role: "menu",
    "data-side": side,
    "data-align": align,
    "data-open": open ? '' : undefined
  }, items.map((it, i) => it === 'separator' ? /*#__PURE__*/React.createElement("div", {
    key: i,
    className: "ek-menu-sep"
  }) : /*#__PURE__*/React.createElement("button", {
    key: i,
    type: "button",
    role: "menuitem",
    className: "ek-menu-item",
    "data-danger": it.danger ? '' : undefined,
    onClick: () => {
      setOpen(false);
      it.onSelect && it.onSelect();
    }
  }, /*#__PURE__*/React.createElement("span", null, it.label), it.shortcut && /*#__PURE__*/React.createElement("kbd", null, it.shortcut)))));
}
Object.assign(__ds_scope, { Dropdown });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/overlays/Dropdown.jsx", error: String((e && e.message) || e) }); }

// components/overlays/Modal.jsx
try { (() => {
const {
  useEffect
} = React;
function Modal({
  open,
  onClose,
  title,
  description,
  children,
  footer
}) {
  useEffect(() => {
    if (!open) return;
    const onKey = e => {
      if (e.key === 'Escape') onClose && onClose();
    };
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, [open, onClose]);
  return /*#__PURE__*/React.createElement("div", {
    className: "ek-backdrop",
    "data-open": open ? '' : undefined,
    onPointerDown: e => {
      if (e.target === e.currentTarget) onClose && onClose();
    }
  }, /*#__PURE__*/React.createElement("div", {
    className: "ek-modal",
    role: "dialog",
    "aria-modal": "true"
  }, title && /*#__PURE__*/React.createElement("h2", null, title), description && /*#__PURE__*/React.createElement("p", null, description), children, footer && /*#__PURE__*/React.createElement("div", {
    className: "ek-modal-footer"
  }, footer)));
}
Object.assign(__ds_scope, { Modal });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/overlays/Modal.jsx", error: String((e && e.message) || e) }); }

// components/overlays/Tooltip.jsx
try { (() => {
const {
  useRef,
  useState
} = React;
let lastClosed = 0;
function Tooltip({
  content,
  side = 'top',
  delay = 400,
  children
}) {
  const [open, setOpen] = useState(false);
  const [instant, setInstant] = useState(false);
  const t = useRef(null);
  const show = () => {
    const warm = Date.now() - lastClosed < 300;
    setInstant(warm);
    clearTimeout(t.current);
    if (warm) setOpen(true);else t.current = setTimeout(() => setOpen(true), delay);
  };
  const hide = () => {
    clearTimeout(t.current);
    if (open) lastClosed = Date.now();
    setOpen(false);
  };
  return /*#__PURE__*/React.createElement("span", {
    className: "ek-anchor",
    onPointerEnter: show,
    onPointerLeave: hide,
    onFocus: show,
    onBlur: hide
  }, children, /*#__PURE__*/React.createElement("span", {
    role: "tooltip",
    className: "ek-tooltip",
    "data-side": side,
    "data-open": open ? '' : undefined,
    "data-instant": instant ? '' : undefined
  }, content));
}
Object.assign(__ds_scope, { Tooltip });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/overlays/Tooltip.jsx", error: String((e && e.message) || e) }); }

// ui_kits/prototype-harness/Stage.jsx
try { (() => {
const {
  PrototypePicker
} = window.DesignEngineeringSystem_387d15;
const VARIANTS = [{
  name: 'Confirm modal',
  C: () => /*#__PURE__*/React.createElement(ModalVariant, null),
  top: false
}, {
  name: 'Hold to delete',
  C: () => /*#__PURE__*/React.createElement(HoldVariant, null),
  top: false
}, {
  name: 'Undo toast',
  C: () => /*#__PURE__*/React.createElement(UndoVariant, null),
  top: true
}];
function Stage() {
  const initial = Math.min(Math.max((parseInt(new URLSearchParams(location.search).get('v'), 10) || 1) - 1, 0), VARIANTS.length - 1);
  const [v, setV] = React.useState(initial);
  const [key, setKey] = React.useState(0);
  const change = i => {
    setV(i);
    setKey(k => k + 1);
    const url = new URL(location);
    url.searchParams.set('v', i + 1);
    history.replaceState(null, '', url);
  };
  const Cur = VARIANTS[v].C;
  return /*#__PURE__*/React.createElement(React.Fragment, null, /*#__PURE__*/React.createElement("main", {
    style: {
      minHeight: '100dvh',
      display: 'grid',
      placeItems: 'center',
      padding: 24,
      background: 'var(--gray-2)'
    }
  }, /*#__PURE__*/React.createElement("div", {
    key: key
  }, /*#__PURE__*/React.createElement(Cur, null))), /*#__PURE__*/React.createElement(PrototypePicker, {
    variants: VARIANTS.map(x => x.name),
    value: v,
    onChange: change,
    onReplay: () => setKey(k => k + 1),
    position: VARIANTS[v].top ? 'top' : 'bottom'
  }));
}
window.Stage = Stage;
})(); } catch (e) { __ds_ns.__errors.push({ path: "ui_kits/prototype-harness/Stage.jsx", error: String((e && e.message) || e) }); }

// ui_kits/prototype-harness/Variants.jsx
try { (() => {
const {
  Button,
  Modal,
  HoldToConfirm,
  Toaster,
  Dropdown,
  Tooltip,
  Icon,
  Tabs,
  Stagger
} = window.DesignEngineeringSystem_387d15;
function ProjectCard({
  children,
  deleted
}) {
  return /*#__PURE__*/React.createElement("div", {
    style: {
      width: 440,
      background: 'var(--white)',
      borderRadius: 12,
      boxShadow: 'var(--shadow-popover)',
      overflow: 'hidden'
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      display: 'flex',
      alignItems: 'center',
      gap: 12,
      padding: 16
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      width: 36,
      height: 36,
      borderRadius: 8,
      background: 'var(--gray-3)',
      boxShadow: 'var(--shadow-border)'
    }
  }), /*#__PURE__*/React.createElement("div", {
    style: {
      flex: 1,
      minWidth: 0
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      fontSize: 14,
      fontWeight: 500,
      textDecoration: deleted ? 'line-through' : 'none',
      color: deleted ? 'var(--gray-9)' : 'var(--gray-12)'
    }
  }, "acme-marketing"), /*#__PURE__*/React.createElement("div", {
    style: {
      fontSize: 12,
      color: 'var(--gray-9)'
    }
  }, "Updated 2h ago \xB7 main")), /*#__PURE__*/React.createElement(Dropdown, {
    align: "end",
    trigger: /*#__PURE__*/React.createElement(Button, {
      variant: "ghost",
      size: "sm",
      "aria-label": "More"
    }, /*#__PURE__*/React.createElement(Icon, {
      name: "more-horizontal",
      size: 14
    })),
    items: [{
      label: 'Rename',
      shortcut: '⌘R'
    }, {
      label: 'Duplicate',
      shortcut: '⌘D'
    }, {
      label: 'Transfer…'
    }]
  })), /*#__PURE__*/React.createElement("div", {
    style: {
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'space-between',
      gap: 12,
      padding: '12px 16px',
      background: 'var(--gray-2)',
      borderTop: '1px solid var(--gray-4)'
    }
  }, /*#__PURE__*/React.createElement("span", {
    style: {
      fontSize: 13,
      color: 'var(--gray-11)'
    }
  }, "Permanently remove this project."), children));
}
function ModalVariant() {
  const [open, setOpen] = React.useState(false);
  const [gone, setGone] = React.useState(false);
  return /*#__PURE__*/React.createElement(React.Fragment, null, /*#__PURE__*/React.createElement(ProjectCard, {
    deleted: gone
  }, /*#__PURE__*/React.createElement(Button, {
    variant: "danger",
    size: "sm",
    disabled: gone,
    onClick: () => setOpen(true)
  }, "Delete")), /*#__PURE__*/React.createElement(Modal, {
    open: open,
    onClose: () => setOpen(false),
    title: "Delete acme-marketing?",
    description: "All deployments and domains will be removed. This can't be undone.",
    footer: /*#__PURE__*/React.createElement(React.Fragment, null, /*#__PURE__*/React.createElement(Button, {
      variant: "ghost",
      onClick: () => setOpen(false)
    }, "Cancel"), /*#__PURE__*/React.createElement(Button, {
      variant: "primary",
      onClick: () => {
        setOpen(false);
        setGone(true);
      }
    }, "Delete project"))
  }));
}
function HoldVariant() {
  const [gone, setGone] = React.useState(false);
  return /*#__PURE__*/React.createElement(ProjectCard, {
    deleted: gone
  }, /*#__PURE__*/React.createElement(HoldToConfirm, {
    size: "sm",
    disabled: gone,
    onConfirm: () => setGone(true)
  }, "Hold to delete"));
}
function UndoVariant() {
  const [gone, setGone] = React.useState(false);
  const del = () => {
    setGone(true);
    Toaster.toast('Project deleted', {
      description: 'acme-marketing',
      action: {
        label: 'Undo',
        onClick: () => setGone(false)
      }
    });
  };
  return /*#__PURE__*/React.createElement(React.Fragment, null, /*#__PURE__*/React.createElement(ProjectCard, {
    deleted: gone
  }, /*#__PURE__*/React.createElement(Button, {
    variant: "danger",
    size: "sm",
    disabled: gone,
    onClick: del
  }, "Delete")), /*#__PURE__*/React.createElement(Toaster, null));
}
Object.assign(window, {
  ModalVariant,
  HoldVariant,
  UndoVariant
});
})(); } catch (e) { __ds_ns.__errors.push({ path: "ui_kits/prototype-harness/Variants.jsx", error: String((e && e.message) || e) }); }

__ds_ns.Button = __ds_scope.Button;

__ds_ns.HoldToConfirm = __ds_scope.HoldToConfirm;

__ds_ns.Icon = __ds_scope.Icon;

__ds_ns.Accordion = __ds_scope.Accordion;

__ds_ns.Tabs = __ds_scope.Tabs;

__ds_ns.Toaster = __ds_scope.Toaster;

__ds_ns.PrototypePicker = __ds_scope.PrototypePicker;

__ds_ns.ScrollReveal = __ds_scope.ScrollReveal;

__ds_ns.Stagger = __ds_scope.Stagger;

__ds_ns.Drawer = __ds_scope.Drawer;

__ds_ns.Dropdown = __ds_scope.Dropdown;

__ds_ns.Modal = __ds_scope.Modal;

__ds_ns.Tooltip = __ds_scope.Tooltip;

return __ds_ns;
})();
export const Button = DesignSystem.Button;
export const HoldToConfirm = DesignSystem.HoldToConfirm;
export const Icon = DesignSystem.Icon;
export const Accordion = DesignSystem.Accordion;
export const Tabs = DesignSystem.Tabs;
export const Toaster = DesignSystem.Toaster;
export const PrototypePicker = DesignSystem.PrototypePicker;
export const ScrollReveal = DesignSystem.ScrollReveal;
export const Stagger = DesignSystem.Stagger;
export const Drawer = DesignSystem.Drawer;
export const Dropdown = DesignSystem.Dropdown;
export const Modal = DesignSystem.Modal;
export const Tooltip = DesignSystem.Tooltip;
