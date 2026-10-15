import React from 'react';
import * as DS from './vendor/design-system';
import { startWindowDrag } from './desktop';
function renderText(value: any): React.ReactNode {
  if (React.isValidElement(value) || Array.isArray(value)) return value;
  if (value == null || typeof value === 'boolean') return null;
  return <span className="sc-interp">{String(value)}</span>;
}

// Native JSX migrated from the archived prototype. No template interpreter or eval.
export function renderView(vals: Record<string, any>): React.ReactNode {
    return <>
    <div data-sym={""} data-theme={vals.theme} data-dir={vals.dirKey} data-screen-label={vals.screenLabel} style={{ "position": "relative", "height": "100dvh", "display": "flex", "flexDirection": "column", "background": "var(--sym-bg)", "color": "var(--text-primary)", "fontFamily": "var(--font-sans)", "fontSize": "13px", "overflow": "hidden" } as React.CSSProperties}>
    <header style={{ "height": "48px", "flex": "none", "display": "flex", "alignItems": "center", "gap": "12px", "padding": "0 8px 0 16px", "boxShadow": "inset 0 -1px 0 var(--sym-side-line)" } as React.CSSProperties} onPointerDown={startWindowDrag}>
    <div style={{ "display": "flex", "alignItems": "center", "gap": "9px", "width": "150px", "flex": "none" } as React.CSSProperties}>
    <span style={{ "width": "11px", "height": "11px", "transform": "rotate(45deg)", "borderRadius": "2px", "background": "var(--sym-brand)" } as React.CSSProperties}></span>

    <span style={{ "fontWeight": "600", "fontSize": "14px", "letterSpacing": "-0.03em" } as React.CSSProperties}>{"Symbiot"}</span>
    </div>

    <div data-pop={""} style={{ "position": "relative" } as React.CSSProperties}>
    <button onClick={vals.toggleMachine} style={{ "display": "flex", "alignItems": "center", "gap": "8px", "height": "30px", "padding": "0 10px", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-primary)", "font": "inherit", "cursor": "pointer", "boxShadow": "0 0 0 1px var(--black-a8)", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-0", "sym-pseudo-1"].filter(Boolean).join(' ')}>
    <span style={{ "width": "6px", "height": "6px", "borderRadius": "999px", "background": "var(--sym-brand)" } as React.CSSProperties}></span>

    <span>{renderText(vals.machineLabel)}</span>

    <span style={{ "width": "14px", "height": "14px", "flex": "none", "background": "currentColor", "opacity": ".6", "mask": "url(/icons/chevron-down.svg) center/contain no-repeat" } as React.CSSProperties}></span>
    </button>

    <div data-side={"bottom"} data-align={"start"} data-open={vals.machineOpenAttr} style={{ "minWidth": "240px" } as React.CSSProperties} className={["ek-popover"].filter(Boolean).join(' ')}>
        {(vals.machines || []).map((m: any, index: number) => <React.Fragment key={m.id ?? index}>
        <button onClick={m.pick} className={["ek-menu-item"].filter(Boolean).join(' ')}><span style={{ "display": "flex", "flexDirection": "column", "alignItems": "flex-start", "lineHeight": "1.25" } as React.CSSProperties}><span>{renderText(m.name)}</span>
        <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(m.sub)}</span></span>
        <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(m.mark)}</span></button>
        </React.Fragment>)}
    </div>
    </div>

    <div style={{ "flex": "1", "display": "flex", "justifyContent": "center", "minWidth": "0" } as React.CSSProperties}>
    <button onClick={vals.openPalette} style={{ "display": "flex", "alignItems": "center", "gap": "8px", "width": "100%", "maxWidth": "420px", "height": "30px", "padding": "0 6px 0 10px", "border": "0", "borderRadius": "6px", "background": "var(--sym-panel)", "color": "var(--text-tertiary)", "font": "inherit", "cursor": "pointer", "boxShadow": "0 0 0 1px var(--black-a8)", "textAlign": "left" } as React.CSSProperties}>
    <span style={{ "width": "14px", "height": "14px", "flex": "none", "background": "currentColor", "mask": "url(/icons/search.svg) center/contain no-repeat" } as React.CSSProperties}></span>

    <span style={{ "flex": "1", "whiteSpace": "nowrap", "overflow": "hidden", "textOverflow": "ellipsis" } as React.CSSProperties}>{"Search actions, views, entities…"}</span>

    <kbd style={{ "fontSize": "11px", "padding": "2px 6px", "borderRadius": "4px", "background": "var(--gray-3)", "color": "var(--text-secondary)" } as React.CSSProperties}>{"Ctrl K"}</kbd>
    </button>
    </div>

    <div style={{ "display": "flex", "alignItems": "center", "gap": "4px" } as React.CSSProperties}>
    <DS.Button variant={"secondary"} size={"sm"} onClick={vals.openAsk}><span style={{ "width": "14px", "height": "14px", "flex": "none", "background": "currentColor", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span>
    {"Ask"}</DS.Button>

    <button onClick={vals.openNeeds} aria-label={"Notifications"} style={{ "position": "relative", "width": "32px", "height": "32px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-primary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-2", "sym-pseudo-3"].filter(Boolean).join(' ')}>
    <span style={{ "width": "16px", "height": "16px", "background": "currentColor", "mask": "url(/icons/bell.svg) center/contain no-repeat" } as React.CSSProperties}></span>

    {!!(vals.hasNeeds) && <><span style={{ "position": "absolute", "top": "3px", "right": "2px", "minWidth": "15px", "height": "15px", "padding": "0 4px", "borderRadius": "999px", "background": "var(--error-text)", "color": "var(--white)", "fontSize": "10px", "fontWeight": "600", "lineHeight": "15px", "textAlign": "center" } as React.CSSProperties}>{renderText(vals.needCount)}</span></>}
    </button>

    <div style={{ "width": "1px", "height": "16px", "background": "var(--black-a8)", "margin": "0 6px" } as React.CSSProperties}></div>

    <button onClick={vals.winCtl} aria-label={"Minimize"} style={{ "width": "32px", "height": "32px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer" } as React.CSSProperties} className={["sym-pseudo-4"].filter(Boolean).join(' ')}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/minus.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>

    <button onClick={vals.winCtl} aria-label={"Maximize"} style={{ "width": "32px", "height": "32px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer" } as React.CSSProperties} className={["sym-pseudo-5"].filter(Boolean).join(' ')}><span style={{ "width": "12px", "height": "12px", "background": "currentColor", "mask": "url(/icons/square.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>

    <button onClick={vals.winCtl} aria-label={"Close"} style={{ "width": "32px", "height": "32px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer" } as React.CSSProperties} className={["sym-pseudo-6"].filter(Boolean).join(' ')}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/x.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>
    </div>
    </header>

    <div style={{ "flex": "1", "display": "flex", "minHeight": "0" } as React.CSSProperties}>
    <aside style={{ "width": "" + String(vals.sideW ?? '') + "px", "flex": "none", "display": "flex", "flexDirection": "column", "margin": "var(--sym-side-m)", "marginTop": "0", "borderRadius": "var(--sym-side-r)", "background": "var(--sym-side-bg)", "color": "var(--sym-side-fg)", "boxShadow": "inset -1px 0 0 var(--sym-side-line)", "overflow": "hidden" } as React.CSSProperties}>
    <nav style={{ "position": "relative", "flex": "1", "display": "flex", "flexDirection": "column", "gap": "2px", "padding": "4px 10px 10px", "overflowY": "auto" } as React.CSSProperties}>
    <div style={{ "position": "absolute", "left": "10px", "right": "10px", "top": "4px", "height": "32px", "borderRadius": "6px", "background": "var(--sym-side-hl)", "boxShadow": "var(--sym-side-hl-shadow)", "opacity": vals.navHighlightOpacity, "transform": "translateY(" + String(vals.hlY ?? '') + "px)", "transition": "transform 260ms var(--ease-in-out)" } as React.CSSProperties}></div>

        {(vals.nav || []).map((n: any, index: number) => <React.Fragment key={n.id ?? index}>
            {!!(n.isHead) && <>
            <div style={{ "height": "28px", "flex": "none", "display": "flex", "alignItems": "flex-end", "padding": "0 10px 4px", "fontFamily": "var(--sym-lab)", "fontSize": "11px", "textTransform": "uppercase", "letterSpacing": ".06em", "color": "var(--sym-side-mute)" } as React.CSSProperties}>{renderText(n.headLabel)}</div>
            </>}

            {!!(n.isItem) && <>
            <button onClick={n.go} title={n.label} style={{ "position": "relative", "height": "32px", "flex": "none", "display": "flex", "alignItems": "center", "gap": "10px", "justifyContent": vals.sideOpen ? "flex-start" : "center", "padding": vals.sideOpen ? "0 10px" : "0", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--sym-side-fg)", "font": "inherit", "fontWeight": n.weight, "cursor": "pointer", "textAlign": "left", "transition": "transform 160ms var(--ease-out),background-color 150ms ease" } as React.CSSProperties} className={["sym-pseudo-7", "sym-pseudo-8"].filter(Boolean).join(' ')}>
            <span style={{ "width": "16px", "height": "16px", "flex": "none", "background": "currentColor", "opacity": n.iconOp, "maskImage": n.mask, "maskSize": "contain", "maskRepeat": "no-repeat", "maskPosition": "center" } as React.CSSProperties}></span>

            {!!(n.showLabel) && <><span style={{ "flex": "1", "whiteSpace": "nowrap" } as React.CSSProperties}>{renderText(n.label)}</span></>}

            {!!(n.hasBadge) && <><span style={{ "minWidth": "18px", "height": "18px", "padding": "0 5px", "borderRadius": "999px", "fontSize": "11px", "fontWeight": "600", "lineHeight": "18px", "textAlign": "center", "background": n.c.bg, "color": n.c.fg, "boxShadow": "0 0 0 1px " + String(n.c.ring ?? '') + "" } as React.CSSProperties}>{renderText(n.badge)}</span></>}
            </button>
            </>}
        </React.Fragment>)}
    </nav>

    <div className="sidebar-utilities" data-collapsed={!vals.sideOpen}>
      <button className="sidebar-utility" onClick={vals.openSettings} aria-label="Settings" aria-current={vals.isSettings ? 'page' : undefined} title="Settings (Ctrl / ⌘ ,)">
        <span className="sidebar-utility-icon" style={{maskImage:"url(/icons/settings.svg)"}} />
        {vals.sideOpen && <span>Settings</span>}
      </button>
      <button className="sidebar-utility sidebar-utility-collapse" onClick={vals.toggleSide} aria-label={vals.sideOpen ? "Collapse sidebar" : "Expand sidebar"} title={vals.sideOpen ? "Collapse sidebar" : "Expand sidebar"}>
        <span className="sidebar-utility-icon" style={{maskImage:vals.sideOpen ? "url(/icons/panel-left-close.svg)" : "url(/icons/panel-left-open.svg)"}} />
        {vals.sideOpen && <span>Collapse sidebar</span>}
      </button>
    </div>
    </aside>

    <main style={{ "flex": "1", "minWidth": "0", "display": "flex", "flexDirection": "column", "overflow": "auto", "position": "relative" } as React.CSSProperties}>
        {!!(vals.showBanner) && <>
        <div style={{ "margin": "16px 24px 0", "display": "flex", "alignItems": "center", "gap": "10px", "padding": "10px 12px 10px 14px", "borderRadius": "8px", "background": vals.banner.c.bg, "color": vals.banner.c.fg, "boxShadow": "0 0 0 1px " + String(vals.banner.c.ring ?? '') + "", "animation": "symIn 300ms var(--ease-out) both" } as React.CSSProperties}>
        <span style={{ "width": "16px", "height": "16px", "flex": "none", "background": "currentColor", "maskImage": vals.banner.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>

        <span style={{ "flex": "1", "fontWeight": "500" } as React.CSSProperties}>{renderText(vals.banner.text)}</span>

        <DS.Button variant={"secondary"} size={"sm"} onClick={vals.banner.act}>{renderText(vals.banner.cta)}</DS.Button>
        </div>
        </>}

        {!!(vals.showSkeleton) && <>
        <div style={{ "padding": "28px 32px", "display": "flex", "flexDirection": "column", "gap": "16px" } as React.CSSProperties}>
        <div style={{ "width": "260px", "height": "26px", "borderRadius": "6px", "background": "var(--gray-4)", "animation": "symShimmer 1.4s ease-in-out infinite" } as React.CSSProperties}></div>

        <div style={{ "width": "380px", "height": "14px", "borderRadius": "4px", "background": "var(--gray-4)", "animation": "symShimmer 1.4s ease-in-out 100ms infinite" } as React.CSSProperties}></div>

        <div style={{ "display": "grid", "gridTemplateColumns": "repeat(auto-fit,minmax(240px,1fr))", "gap": "16px", "marginTop": "12px" } as React.CSSProperties}>
        <div style={{ "height": "150px", "borderRadius": "var(--sym-r)", "background": "var(--gray-3)", "animation": "symShimmer 1.4s ease-in-out 150ms infinite" } as React.CSSProperties}></div>

        <div style={{ "height": "150px", "borderRadius": "var(--sym-r)", "background": "var(--gray-3)", "animation": "symShimmer 1.4s ease-in-out 200ms infinite" } as React.CSSProperties}></div>

        <div style={{ "height": "150px", "borderRadius": "var(--sym-r)", "background": "var(--gray-3)", "animation": "symShimmer 1.4s ease-in-out 250ms infinite" } as React.CSSProperties}></div>

        <div style={{ "height": "150px", "borderRadius": "var(--sym-r)", "background": "var(--gray-3)", "animation": "symShimmer 1.4s ease-in-out 300ms infinite" } as React.CSSProperties}></div>
        </div>

        <div style={{ "height": "220px", "borderRadius": "var(--sym-r)", "background": "var(--gray-3)", "animation": "symShimmer 1.4s ease-in-out 350ms infinite" } as React.CSSProperties}></div>

        <div style={{ "display": "flex", "alignItems": "center", "gap": "8px", "color": "var(--text-tertiary)" } as React.CSSProperties}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/loader-circle.svg) center/contain no-repeat", "animation": "symSpin 800ms linear infinite" } as React.CSSProperties}></span>
        {"Starting symbiotd on 127.0.0.1…"}</div>
        </div>
        </>}

        {!!(vals.showEmpty) && <>
        <div style={{ "flex": "1", "display": "grid", "placeItems": "center", "padding": "48px" } as React.CSSProperties}>
        <div style={{ "maxWidth": "360px", "display": "flex", "flexDirection": "column", "alignItems": "center", "gap": "10px", "textAlign": "center", "animation": "symIn 400ms var(--ease-out) both" } as React.CSSProperties}>
        <span style={{ "width": "40px", "height": "40px", "display": "grid", "placeItems": "center", "borderRadius": "10px", "background": "var(--sym-panel)", "boxShadow": "var(--shadow-sm)" } as React.CSSProperties}><span style={{ "width": "18px", "height": "18px", "background": "var(--sym-brand)", "mask": "url(/icons/radar.svg) center/contain no-repeat" } as React.CSSProperties}></span></span>

        <div style={{ "fontSize": "16px", "fontWeight": "600", "letterSpacing": "-0.01em" } as React.CSSProperties}>{"Nothing captured yet"}</div>

        <div style={{ "color": "var(--text-secondary)", "textWrap": "pretty" } as React.CSSProperties}>{"Capture is on. Events show up here within a second of happening, redacted before anything is written."}</div>

        <DS.Button variant={"primary"} size={"sm"} onClick={vals.goLive}>{"Load sample day"}</DS.Button>
        </div>
        </div>
        </>}

        {!!(vals.showContent) && <>
    {!!vals.resourceNotice && <div role="status" style={{padding:'10px 14px',marginBottom:'16px',borderRadius:'var(--sym-r)',background:'var(--warning-bg)',color:'var(--warning-text)'}}>{vals.resourceNotice}</div>}
    {!!vals.unavailable && <section aria-label={vals.screenLabel} style={{padding:'24px',background:'var(--sym-panel)',borderRadius:'var(--sym-r)',boxShadow:'var(--sym-shadow)'}}><h1 style={{margin:'0 0 12px',fontSize:'var(--sym-title)',letterSpacing:'-0.02em'}}>{vals.screenLabel}</h1><p style={{color:'var(--text-secondary)',maxWidth:560}}>{vals.unavailable}</p><DS.Button variant="secondary" size="sm" onClick={vals.goLive}>Check Agent again</DS.Button></section>}
        <div style={{ "flex": "1", "minHeight": "0", "display": "flex", "flexDirection": "column", "opacity": vals.contentOp, "transition": "opacity 300ms ease" } as React.CSSProperties}>
            {!!(vals.isHome) && <>
            <div style={{ "padding": "28px 32px 120px", "display": "flex", "flexDirection": "column", "gap": "24px", "width": "100%", "maxWidth": "1120px", "margin": "0 auto" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "flex-end", "gap": "16px", "flexWrap": "wrap", "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}>
            <div style={{ "flex": "1", "minWidth": "280px", "display": "flex", "flexDirection": "column", "gap": "6px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "gap": "10px" } as React.CSSProperties}>
            <span style={{ "width": "22px", "height": "22px", "flex": "none", "background": "var(--sym-brand)", "mask": "url(/icons/shield-check.svg) center/contain no-repeat" } as React.CSSProperties}></span>

            <h1 style={{ "margin": "0", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em", "lineHeight": "1.2" } as React.CSSProperties}>{renderText(vals.homeTitle)}</h1>
            </div>

            <div style={{ "fontSize": "16px", "fontWeight": "500", "color": vals.needHeadColor } as React.CSSProperties}>{renderText(vals.needHead)}</div>

            <div style={{ "color": "var(--text-tertiary)", "fontVariantNumeric": "tabular-nums" } as React.CSSProperties}>{"Updated at "}{renderText(vals.clock)}{" · "}{renderText(vals.liveWord)}{" · "}{renderText(vals.machineLabel)}</div>
            </div>

            <DS.Button variant={"secondary"} onClick={vals.goGlobe}><span style={{ "width": "14px", "height": "14px", "flex": "none", "background": "currentColor", "mask": "url(/icons/globe.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            {"Open live traffic"}</DS.Button>
            </div>

            <div style={{ "display": "grid", "gridTemplateColumns": "repeat(auto-fit,minmax(230px,1fr))", "gap": "16px" } as React.CSSProperties}>
                {(vals.homeCards || []).map((k: any, index: number) => <React.Fragment key={k.id ?? index}>
                <button onClick={k.go} style={{ "display": "flex", "flexDirection": "column", "gap": "10px", "padding": "18px 20px", "border": "0", "textAlign": "left", "font": "inherit", "color": "inherit", "cursor": "pointer", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "animation": "symIn 420ms var(--ease-out) both", "animationDelay": k.delay, "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-10"].filter(Boolean).join(' ')}>
                <div style={{ "display": "flex", "alignItems": "center", "justifyContent": "space-between", "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-secondary)" } as React.CSSProperties}><span>{renderText(k.label)}</span>
                <span style={{ "width": "15px", "height": "15px", "background": "currentColor", "maskImage": k.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span></div>

                <div style={{ "display": "flex", "alignItems": "flex-end", "justifyContent": "space-between", "gap": "12px" } as React.CSSProperties}>
                <span style={{ "fontFamily": "var(--sym-num)", "fontSize": "34px", "fontWeight": "600", "letterSpacing": "-0.03em", "lineHeight": "1", "fontVariantNumeric": "tabular-nums", "color": k.numColor } as React.CSSProperties}>{renderText(k.val)}</span>

                <svg viewBox={"0 0 120 36"} width={"120"} height={"36"} style={{ "overflow": "visible" } as React.CSSProperties}><path d={k.spark} pathLength={"1"} fill={"none"} stroke={k.sparkColor} strokeWidth={"1.6"} strokeLinecap={"round"} strokeLinejoin={"round"} style={{ "strokeDasharray": "1", "animation": "symDraw 1100ms var(--ease-out) both", "animationDelay": k.delay } as React.CSSProperties}></path></svg>
                </div>

                <div style={{ "display": "flex", "alignItems": "center", "gap": "8px", "flexWrap": "wrap" } as React.CSSProperties}>
                <span style={{ "display": "inline-flex", "alignItems": "center", "height": "20px", "padding": "0 7px", "borderRadius": "999px", "fontSize": "12px", "fontWeight": "500", "background": k.c.bg, "color": k.c.fg, "boxShadow": "0 0 0 1px " + String(k.c.ring ?? '') + "" } as React.CSSProperties}>{renderText(k.chip)}</span>

                <span style={{ "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(k.note)}</span>
                </div>

                {!!(vals.pro) && <><div style={{ "fontFamily": "var(--font-mono)", "fontSize": "11px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(k.pro)}</div></>}
                </button>
                </React.Fragment>)}
            </div>

            <div style={{ "display": "flex", "flexDirection": "column", "gap": "10px", "animation": "symIn 420ms var(--ease-out) 240ms both" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "baseline", "gap": "8px" } as React.CSSProperties}><h2 style={{ "margin": "0", "fontSize": "15px", "fontWeight": "600", "letterSpacing": "-0.01em" } as React.CSSProperties}>{"Needs you"}</h2>
            <span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(vals.needSummary)}</span></div>

            <div style={{ "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "overflow": "hidden" } as React.CSSProperties}>
                {(vals.needs || []).map((q: any, index: number) => <React.Fragment key={q.id ?? index}>
                <div style={{ "display": "flex", "alignItems": "center", "gap": "14px", "padding": "14px 16px", "boxShadow": "inset 0 -1px 0 var(--gray-4)", "opacity": q.op, "transform": q.tf, "transition": "opacity 220ms var(--ease-out),transform 220ms var(--ease-out)" } as React.CSSProperties}>
                <span style={{ "width": "64px", "flex": "none", "display": "inline-flex", "justifyContent": "center", "height": "20px", "alignItems": "center", "borderRadius": "999px", "fontSize": "12px", "fontWeight": "500", "background": q.c.bg, "color": q.c.fg, "boxShadow": "0 0 0 1px " + String(q.c.ring ?? '') + "" } as React.CSSProperties}>{renderText(q.tag)}</span>

                <div style={{ "flex": "1", "minWidth": "0", "display": "flex", "flexDirection": "column", "alignItems": "flex-start", "gap": "2px" } as React.CSSProperties}>
                <button onClick={q.open} style={{ "padding": "0", "border": "0", "background": "transparent", "font": "inherit", "fontWeight": "500", "color": "var(--text-primary)", "textAlign": "left", "cursor": "pointer", "textDecoration": "underline", "textDecorationColor": "transparent", "textUnderlineOffset": "3px", "transition": "text-decoration-color 150ms ease" } as React.CSSProperties} className={["sym-pseudo-11"].filter(Boolean).join(' ')}>{renderText(q.title)}</button>

                <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "12px", "color": "var(--text-secondary)", "whiteSpace": "nowrap", "overflow": "hidden", "textOverflow": "ellipsis" } as React.CSSProperties}>{renderText(q.detail)}</span>
                </div>

                <div style={{ "display": "flex", "gap": "6px", "flex": "none" } as React.CSSProperties}>
                <DS.Button variant={"ghost"} size={"sm"} onClick={q.explain}>{"Explain"}</DS.Button>

                <DS.Button variant={"secondary"} size={"sm"} onClick={q.act}>{renderText(q.cta)}</DS.Button>
                </div>
                </div>
                </React.Fragment>)}

            {!!(vals.noNeeds) && <><div style={{ "padding": "28px 16px", "textAlign": "center", "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(vals.noNeedsText)}</div></>}
            </div>
            </div>
            </div>
            </>}

            {!!(vals.isGlobe) && <>
            <div style={{ "flex": "1", "display": "flex", "minHeight": "0" } as React.CSSProperties}>
            <div style={{ "width": "320px", "flex": "none", "display": "flex", "flexDirection": "column", "gap": "12px", "padding": "24px 16px 16px", "boxShadow": "inset -1px 0 0 var(--black-a8)", "minHeight": "0", "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}>
            <h1 style={{ "margin": "0 4px", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em" } as React.CSSProperties}>{"Globe"}</h1>

            <DS.Tabs items={vals.gTabs} value={vals.gTab} onChange={vals.setGTab}></DS.Tabs>

            <div style={{ "position": "relative" } as React.CSSProperties}><span style={{ "position": "absolute", "left": "10px", "top": "9px", "width": "14px", "height": "14px", "background": "var(--text-tertiary)", "mask": "url(/icons/search.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            <input value={vals.gQuery} onChange={vals.setGQuery} placeholder={"Search city, program, IP"} style={{ "width": "100%", "height": "32px", "padding": "0 10px 0 32px", "border": "0", "borderRadius": "6px", "background": "var(--sym-panel)", "boxShadow": "0 0 0 1px var(--black-a8)", "color": "var(--text-primary)", "fontSize": "14px", "outline": "none" } as React.CSSProperties}/></div>

            <div style={{ "flex": "1", "minHeight": "0", "overflowY": "auto", "display": "flex", "flexDirection": "column", "gap": "4px", "margin": "0 -4px", "padding": "2px 4px" } as React.CSSProperties}>
                {(vals.gList || []).map((g: any, index: number) => <React.Fragment key={g.id ?? index}>
                <div role={"button"} tabIndex={0} onClick={g.pick} onKeyDown={event => { if (event.key === "Enter" || event.key === " ") { event.preventDefault(); g.pick(); } }} style={{ "display": "flex", "alignItems": "flex-start", "gap": "10px", "padding": "10px", "border": "0", "borderRadius": "8px", "textAlign": "left", "font": "inherit", "color": "inherit", "cursor": "pointer", "background": g.bg, "boxShadow": g.ring, "animation": "symIn 320ms var(--ease-out) both", "animationDelay": g.delay, "transition": "background-color 150ms ease,transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-14"].filter(Boolean).join(' ')}>
                <span style={{ "width": "30px", "height": "22px", "flex": "none", "display": "grid", "placeItems": "center", "borderRadius": "4px", "background": "var(--gray-3)", "fontFamily": "var(--font-mono)", "fontSize": "11px", "fontWeight": "600" } as React.CSSProperties}>{renderText(g.badge)}</span>

                <span style={{ "flex": "1", "minWidth": "0", "display": "flex", "flexDirection": "column", "gap": "2px" } as React.CSSProperties}>
                <span style={{ "fontWeight": "500" } as React.CSSProperties}>{renderText(g.title)}</span>

                <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "11.5px", "color": "var(--text-secondary)", "whiteSpace": "nowrap", "overflow": "hidden", "textOverflow": "ellipsis" } as React.CSSProperties}>{renderText(g.sub)}</span>

                <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(g.meta)}</span>
                </span>

                <span style={{ "flex": "none", "height": "20px", "display": "inline-flex", "alignItems": "center", "padding": "0 7px", "borderRadius": "999px", "fontSize": "11.5px", "fontWeight": "500", "background": g.c.bg, "color": g.c.fg, "boxShadow": "0 0 0 1px " + String(g.c.ring ?? '') + "" } as React.CSSProperties}>{renderText(g.tag)}</span>

                <button onClick={g.explain} aria-label={"Ask the assistant"} title={"Ask the assistant"} style={{ "width": "24px", "height": "24px", "margin": "-2px -2px 0 -4px", "flex": "none", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-tertiary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-12", "sym-pseudo-13"].filter(Boolean).join(' ')}><span style={{ "width": "13px", "height": "13px", "background": "currentColor", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>
                </div>
                </React.Fragment>)}
            </div>
            </div>

            <div style={{ "flex": "1", "minWidth": "0", "display": "flex", "flexDirection": "column" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "gap": "16px", "padding": "20px 24px 12px", "flexWrap": "wrap" } as React.CSSProperties}>
            <div style={{ "flex": "1", "minWidth": "220px", "display": "flex", "flexDirection": "column", "gap": "4px" } as React.CSSProperties}>
            <span style={{ "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Agent destination sightings"}</span>

            <span style={{ "fontSize": "15px", "fontWeight": "500" } as React.CSSProperties}>{renderText(vals.endpointCount)}{" destinations observed · "}
            <span style={{ "color": "var(--error-text)" } as React.CSSProperties}>{renderText(vals.flaggedEndpoints)}{" flagged"}</span></span>
            </div>

            <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(vals.gHint)}</span>

            <DS.Tabs items={vals.gViews} value={vals.gView} onChange={vals.setGView}></DS.Tabs>
            </div>

            <div style={{ "flex": "1", "minHeight": "320px", "position": "relative", "margin": "0 24px 24px", "borderRadius": "var(--sym-r)", "background": "var(--sym-panel)", "boxShadow": "var(--sym-shadow)", "overflow": "hidden" } as React.CSSProperties}>
            <canvas ref={vals.gRef} onPointerDown={vals.gDown} onPointerMove={vals.gMove} onPointerUp={vals.gUp} onPointerCancel={vals.gUp} style={{ "position": "absolute", "inset": "0", "cursor": vals.gCursor, "touchAction": "none" } as React.CSSProperties}></canvas>

            <div style={{ "position": "absolute", "top": "12px", "left": "12px", "width": "250px", "padding": "12px 14px", "borderRadius": "8px", "background": "var(--sym-panel)", "boxShadow": "var(--shadow-popover)", "display": "flex", "flexDirection": "column", "gap": "4px", "pointerEvents": "none" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "justifyContent": "space-between" } as React.CSSProperties}><span style={{ "fontWeight": "600" } as React.CSSProperties}>{renderText(vals.gSelItem.city)}{", "}{renderText(vals.gSelItem.cc)}</span>
            <span style={{ "fontSize": "12px", "fontWeight": "500", "color": vals.gSelItem.c.fg } as React.CSSProperties}>{renderText(vals.gSelItem.tag)}</span></div>

            <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(vals.gSelItem.proc)}{" (pid "}{renderText(vals.gSelItem.pid)}{")"}</span>

            <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(vals.gSelItem.ip)}</span>

            <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(vals.gSelItem.host)}</span>
    <div style={{display:'flex',gap:6,flexWrap:'wrap',pointerEvents:'auto'}}><DS.Button variant="secondary" size="sm" disabled={!vals.gSelItem.id || vals.gSelItem.raw?.aggregate} title={vals.gSelItem.raw?.aggregate ? "Aggregate network buckets have no single address to block." : undefined} onClick={vals.blockDestination}>Block via plan</DS.Button><DS.Button variant="ghost" size="sm" disabled={!vals.gSelItem.id} onClick={vals.markDestination}>Mark known via plan</DS.Button></div>

            <span style={{ "display": "flex", "alignItems": "center", "gap": "5px", "marginTop": "4px", "paddingTop": "8px", "boxShadow": "inset 0 1px 0 var(--gray-4)", "fontSize": "11.5px", "color": "var(--text-tertiary)" } as React.CSSProperties}><span style={{ "width": "11px", "height": "11px", "background": "var(--sym-brand)", "mask": "url(/icons/lock.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            {renderText(vals.geoNote)}</span>
            </div>

            <div style={{ "position": "absolute", "left": "12px", "right": "12px", "bottom": "12px", "display": "flex", "flexWrap": "wrap", "alignItems": "flex-end", "justifyContent": "space-between", "gap": "8px", "pointerEvents": "none" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "gap": "14px", "padding": "7px 12px", "pointerEvents": "auto", "borderRadius": "999px", "background": "var(--sym-panel)", "boxShadow": "var(--shadow-sm)", "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>
            <span style={{ "display": "flex", "alignItems": "center", "gap": "6px" } as React.CSSProperties}><span style={{ "width": "12px", "height": "2px", "background": "var(--gray-9)" } as React.CSSProperties}></span>
            {"OK"}</span>

            <span style={{ "display": "flex", "alignItems": "center", "gap": "6px" } as React.CSSProperties}><span style={{ "width": "12px", "height": "2px", "background": "var(--warning-text)" } as React.CSSProperties}></span>
            {"Watch"}</span>

            <span style={{ "display": "flex", "alignItems": "center", "gap": "6px" } as React.CSSProperties}><span style={{ "width": "12px", "height": "2px", "background": "var(--error-text)" } as React.CSSProperties}></span>
            {"Flagged"}</span>

            <span style={{ "display": "flex", "alignItems": "center", "gap": "6px" } as React.CSSProperties}><span style={{ "width": "8px", "height": "8px", "borderRadius": "999px", "boxShadow": "0 0 0 2px var(--sym-brand)" } as React.CSSProperties}></span>
            {"Home"}</span>
            </div>

            <div style={{ "display": "flex", "alignItems": "center", "gap": "10px", "marginLeft": "auto", "pointerEvents": "auto" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "padding": "2px", "borderRadius": "8px", "background": "var(--sym-panel)", "boxShadow": "var(--shadow-sm)" } as React.CSSProperties}>
            <button onClick={vals.gZout} aria-label={"Zoom out"} style={{ "width": "28px", "height": "28px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-15", "sym-pseudo-16"].filter(Boolean).join(' ')}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/minus.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>

            <button onClick={vals.gZin} aria-label={"Zoom in"} style={{ "width": "28px", "height": "28px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-17", "sym-pseudo-18"].filter(Boolean).join(' ')}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/plus.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>

            <span style={{ "width": "1px", "height": "16px", "background": "var(--black-a8)", "margin": "0 2px" } as React.CSSProperties}></span>

            <button onClick={vals.gReset} aria-label={"Reset view"} title={"Reset view"} style={{ "width": "28px", "height": "28px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-19", "sym-pseudo-20"].filter(Boolean).join(' ')}><span style={{ "width": "13px", "height": "13px", "background": "currentColor", "mask": "url(/icons/rotate-ccw.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>
            </div>
            </div>
            </div>
            </div>
            </div>
            </div>
            </>}

            {!!(vals.isTree) && <>
            <div style={{ "padding": "28px 32px 120px", "display": "flex", "flexDirection": "column", "gap": "20px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "flex-start", "gap": "24px", "flexWrap": "wrap", "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}>
            <div style={{ "flex": "1", "minWidth": "280px" } as React.CSSProperties}><h1 style={{ "margin": "0 0 6px", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em" } as React.CSSProperties}>{"Services tree"}</h1>
            <p style={{ "margin": "0", "color": "var(--text-secondary)", "maxWidth": "520px", "textWrap": "pretty" } as React.CSSProperties}>{"Every visible running process and what started it. CPU is a lifetime average; signature status is not reported."}</p></div>

            <div style={{ "display": "flex", "gap": "28px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "flexDirection": "column", "alignItems": "flex-end" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "22px", "fontWeight": "600", "fontVariantNumeric": "tabular-nums" } as React.CSSProperties}>{renderText(vals.processCount)}</span>
            <span style={{ "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"processes"}</span></div>

            <div style={{ "display": "flex", "flexDirection": "column", "alignItems": "flex-end" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "22px", "fontWeight": "600", "color": "var(--error-text)" } as React.CSSProperties}>{renderText(vals.signedCount)}</span>
            <span style={{ "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"signature status"}</span></div>

            <div style={{ "display": "flex", "flexDirection": "column", "alignItems": "flex-end" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "22px", "fontWeight": "600", "color": "var(--warning-text)" } as React.CSSProperties}>{renderText(vals.processWatch)}</span>
            <span style={{ "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"watch status"}</span></div>
            </div>
            </div>

            <div style={{ "display": "flex", "flexWrap": "wrap", "gap": "16px", "alignItems": "flex-start" } as React.CSSProperties}><div style={{ "flex": "999 1 560px", "minWidth": "0", "display": "flex" } as React.CSSProperties}>
            <div ref={vals.tv.ref} data-vp={"tree"} onPointerDown={vals.vpDown} onPointerMove={vals.vpMove} onPointerUp={vals.vpUp} onPointerCancel={vals.vpUp} style={{ "flex": "1", "minWidth": "0", "position": "relative", "height": "500px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "overflow": "hidden", "cursor": vals.vpCursor, "touchAction": "none", "userSelect": "none", "animation": "symIn 420ms var(--ease-out) 60ms both" } as React.CSSProperties}>
            <div data-novp={""} style={{ "position": "absolute", "left": "12px", "right": "12px", "bottom": "12px", "zIndex": "2", "display": "flex", "alignItems": "center", "gap": "8px", "flexWrap": "wrap", "pointerEvents": "none" } as React.CSSProperties}>
            <span style={{ "padding": "6px 10px", "borderRadius": "999px", "background": "var(--sym-panel)", "boxShadow": "var(--shadow-sm)", "fontSize": "12px", "color": "var(--text-secondary)", "pointerEvents": "auto" } as React.CSSProperties}>{"Drag nodes to arrange · scroll to zoom · drag empty space to pan"}</span>

            <span style={{ "flex": "1" } as React.CSSProperties}></span>

            <div style={{ "display": "flex", "alignItems": "center", "padding": "2px", "borderRadius": "8px", "background": "var(--sym-panel)", "boxShadow": "var(--shadow-sm)", "pointerEvents": "auto" } as React.CSSProperties}>
            <button onClick={vals.tv.zout} aria-label={"Zoom out"} style={{ "width": "28px", "height": "28px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-21", "sym-pseudo-22"].filter(Boolean).join(' ')}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/minus.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>

            <span style={{ "width": "44px", "textAlign": "center", "fontFamily": "var(--font-mono)", "fontSize": "11.5px", "color": "var(--text-secondary)", "fontVariantNumeric": "tabular-nums" } as React.CSSProperties}>{renderText(vals.tv.pct)}</span>

            <button onClick={vals.tv.zin} aria-label={"Zoom in"} style={{ "width": "28px", "height": "28px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-23", "sym-pseudo-24"].filter(Boolean).join(' ')}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/plus.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>

            <span style={{ "width": "1px", "height": "16px", "background": "var(--black-a8)", "margin": "0 2px" } as React.CSSProperties}></span>

            <button onClick={vals.tv.reset} style={{ "display": "flex", "alignItems": "center", "gap": "6px", "height": "28px", "padding": "0 10px", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-primary)", "font": "inherit", "fontSize": "12.5px", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-25", "sym-pseudo-26"].filter(Boolean).join(' ')}><span style={{ "width": "13px", "height": "13px", "background": "currentColor", "mask": "url(/icons/rotate-ccw.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            {"Reset layout"}</button>
            </div>
            </div>

            <div style={{ "position": "absolute", "left": "0", "top": "0", "width": "820px", "height": "470px", "transformOrigin": "0 0", "transform": vals.tv.tf, "transition": vals.tv.trans } as React.CSSProperties}>
            <svg width={"820"} height={"470"} style={{ "position": "absolute", "inset": "0", "overflow": "visible" } as React.CSSProperties}>
            {(vals.tEdges || []).map((e: any, index: number) => <React.Fragment key={e.id ?? index}><path d={e.d} fill={"none"} stroke={e.color} strokeWidth={"1.25"} pathLength={"1"} style={{ "strokeDasharray": "1", "animation": "symDraw 700ms var(--ease-out) both", "animationDelay": e.delay } as React.CSSProperties}></path></React.Fragment>)}
            </svg>

                {(vals.tNodes || []).map((t: any, index: number) => <React.Fragment key={t.id ?? index}>
                <button data-node={t.id} onClick={t.pick} style={{ "position": "absolute", "left": "" + String(t.x ?? '') + "px", "top": "" + String(t.y ?? '') + "px", "width": "" + String(t.w ?? '') + "px", "height": "28px", "display": "flex", "alignItems": "center", "gap": "8px", "padding": "0 10px", "border": "0", "borderRadius": "6px", "fontFamily": "var(--font-mono)", "fontSize": "11.5px", "color": "var(--text-primary)", "cursor": "inherit", "background": t.bg, "boxShadow": t.ring, "animation": "symIn 360ms var(--ease-out) both", "animationDelay": t.delay, "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-27"].filter(Boolean).join(' ')}>
                <span style={{ "width": "6px", "height": "6px", "borderRadius": "999px", "flex": "none", "background": t.dot } as React.CSSProperties}></span>

                <span style={{ "flex": "1", "textAlign": "left", "whiteSpace": "nowrap", "overflow": "hidden", "textOverflow": "ellipsis" } as React.CSSProperties}>{renderText(t.name)}</span>

                <span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(t.cpu)}</span>
                </button>
                </React.Fragment>)}

                {(vals.tNotes || []).map((t: any, index: number) => <React.Fragment key={t.id ?? index}>
                <span style={{ "position": "absolute", "left": "" + String(t.nx ?? '') + "px", "top": "" + String(t.ny ?? '') + "px", "fontSize": "12px", "color": t.c.fg, "whiteSpace": "nowrap" } as React.CSSProperties}>{renderText(t.note)}</span>
                </React.Fragment>)}
            </div>
            </div>
            </div>

            <div style={{ "flex": "1 1 280px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "padding": "16px", "display": "flex", "flexDirection": "column", "gap": "12px", "animation": "symIn 420ms var(--ease-out) 120ms both" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "justifyContent": "space-between", "gap": "8px" } as React.CSSProperties}><span style={{ "fontFamily": "var(--font-mono)", "fontWeight": "600" } as React.CSSProperties}>{renderText(vals.tSelItem.name)}</span>
            <span style={{ "height": "20px", "display": "inline-flex", "alignItems": "center", "padding": "0 7px", "borderRadius": "999px", "fontSize": "12px", "fontWeight": "500", "background": vals.tSelItem.c.bg, "color": vals.tSelItem.c.fg, "boxShadow": "0 0 0 1px " + String(vals.tSelItem.c.ring ?? '') + "" } as React.CSSProperties}>{renderText(vals.tSelItem.tag)}</span></div>

            <div style={{ "fontFamily": "var(--font-mono)", "fontSize": "12px", "padding": "8px 10px", "borderRadius": "6px", "background": "var(--gray-2)", "boxShadow": "0 0 0 1px var(--black-a8)", "wordBreak": "break-all" } as React.CSSProperties}>{renderText(vals.tSelItem.cmd)}</div>

            <div style={{ "display": "grid", "gridTemplateColumns": "auto 1fr", "gap": "6px 12px", "fontSize": "12.5px" } as React.CSSProperties}>
            <span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Parent"}</span>
            <span style={{ "fontFamily": "var(--font-mono)" } as React.CSSProperties}>{renderText(vals.tSelItem.parentName)}</span>

            <span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{"CPU"}</span>
            <span style={{ "fontFamily": "var(--font-mono)" } as React.CSSProperties}>{renderText(vals.tSelItem.cpu)}</span>

            <span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Signed"}</span>
            <span>{renderText(vals.tSelItem.signedText)}</span>

                {!!(vals.pro) && <><span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{"PID"}</span>
                <span style={{ "fontFamily": "var(--font-mono)" } as React.CSSProperties}>{renderText(vals.tSelItem.pid)}</span></>}
            </div>

            {!!(vals.tSelItem.hasNote) && <><div style={{ "fontSize": "12.5px", "color": "var(--text-secondary)", "textWrap": "pretty" } as React.CSSProperties}>{renderText(vals.tSelItem.note)}</div></>}

            <DS.Button variant={"secondary"} size={"sm"} onClick={vals.askAboutSel}><span style={{ "width": "14px", "height": "14px", "flex": "none", "background": "currentColor", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            {"Explain this process"}</DS.Button>
            </div>
            </div>
            </div>
            </>}

            {!!(vals.isCore) && <>
            <div style={{ "padding": "28px 32px 120px", "display": "flex", "flexDirection": "column", "gap": "20px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "flex-start", "gap": "24px", "flexWrap": "wrap", "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}>
            <div style={{ "flex": "1", "minWidth": "280px" } as React.CSSProperties}><h1 style={{ "margin": "0 0 6px", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em" } as React.CSSProperties}>{"Core"}</h1>
            <p style={{ "margin": "0", "color": "var(--text-secondary)", "maxWidth": "520px", "textWrap": "pretty" } as React.CSSProperties}>{"How events flow on this machine — inputs, the services that feed them, and the local pipeline."}</p></div>

            <div style={{ "display": "flex", "gap": "28px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "flexDirection": "column", "alignItems": "flex-end" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "22px", "fontWeight": "600", "fontVariantNumeric": "tabular-nums" } as React.CSSProperties}>{renderText(vals.coreRate)}</span>
            <span style={{ "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"events/min"}</span></div>

            <div style={{ "display": "flex", "flexDirection": "column", "alignItems": "flex-end" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "22px", "fontWeight": "600", "color": "var(--error-text)" } as React.CSSProperties}>{renderText(vals.needCount)}</span>
            <span style={{ "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"alerts in window"}</span></div>

            <div style={{ "display": "flex", "flexDirection": "column", "alignItems": "flex-end" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "22px", "fontWeight": "600" } as React.CSSProperties}>{"—"}</span>
            <span style={{ "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"not measured"}</span></div>
            </div>
            </div>

            <div style={{ "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "overflow": "hidden", "position": "relative", "height": "520px", "cursor": vals.vpCursor, "touchAction": "none", "userSelect": "none", "animation": "symIn 420ms var(--ease-out) 60ms both" } as React.CSSProperties} ref={vals.cv.ref} data-vp={"core"} onPointerDown={vals.vpDown} onPointerMove={vals.vpMove} onPointerUp={vals.vpUp} onPointerCancel={vals.vpUp}>
            <div data-novp={""} style={{ "position": "absolute", "left": "12px", "right": "12px", "bottom": "12px", "zIndex": "2", "display": "flex", "alignItems": "center", "gap": "8px", "flexWrap": "wrap", "pointerEvents": "none" } as React.CSSProperties}>
            <span style={{ "padding": "6px 10px", "borderRadius": "999px", "background": "var(--sym-panel)", "boxShadow": "var(--shadow-sm)", "fontSize": "12px", "color": "var(--text-secondary)", "pointerEvents": "auto" } as React.CSSProperties}>{"Drag nodes to arrange · scroll to zoom · drag empty space to pan · hover a dot for its name"}</span>

            <span style={{ "flex": "1" } as React.CSSProperties}></span>

            <div style={{ "display": "flex", "alignItems": "center", "padding": "2px", "borderRadius": "8px", "background": "var(--sym-panel)", "boxShadow": "var(--shadow-sm)", "pointerEvents": "auto" } as React.CSSProperties}>
            <button onClick={vals.cv.zout} aria-label={"Zoom out"} style={{ "width": "28px", "height": "28px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-28", "sym-pseudo-29"].filter(Boolean).join(' ')}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/minus.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>

            <span style={{ "width": "44px", "textAlign": "center", "fontFamily": "var(--font-mono)", "fontSize": "11.5px", "color": "var(--text-secondary)", "fontVariantNumeric": "tabular-nums" } as React.CSSProperties}>{renderText(vals.cv.pct)}</span>

            <button onClick={vals.cv.zin} aria-label={"Zoom in"} style={{ "width": "28px", "height": "28px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-30", "sym-pseudo-31"].filter(Boolean).join(' ')}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/plus.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>

            <span style={{ "width": "1px", "height": "16px", "background": "var(--black-a8)", "margin": "0 2px" } as React.CSSProperties}></span>

            <button onClick={vals.cv.reset} style={{ "display": "flex", "alignItems": "center", "gap": "6px", "height": "28px", "padding": "0 10px", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-primary)", "font": "inherit", "fontSize": "12.5px", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-32", "sym-pseudo-33"].filter(Boolean).join(' ')}><span style={{ "width": "13px", "height": "13px", "background": "currentColor", "mask": "url(/icons/rotate-ccw.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            {"Reset layout"}</button>
            </div>
            </div>

            <div style={{ "position": "absolute", "left": "0", "top": "0", "width": "1070px", "height": "470px", "transformOrigin": "0 0", "transform": vals.cv.tf, "transition": vals.cv.trans } as React.CSSProperties}>
            <svg width={"1070"} height={"470"} style={{ "position": "absolute", "inset": "0", "overflow": "visible" } as React.CSSProperties}>
            {(vals.cEdges || []).map((e: any, index: number) => <React.Fragment key={e.id ?? index}><path d={e.d} fill={"none"} stroke={e.color} strokeWidth={"1.25"} strokeDasharray={"3 7"} style={{ "animation": "symDash " + String(e.dur ?? '') + " linear infinite" } as React.CSSProperties}></path></React.Fragment>)}
            </svg>

            <div style={{ "position": "absolute", "left": "516px", "top": "171px", "width": "128px", "height": "128px", "borderRadius": "999px", "display": "flex", "flexDirection": "column", "alignItems": "center", "justifyContent": "center", "gap": "2px", "background": "var(--sym-panel)", "boxShadow": "0 0 0 1px var(--black-a8),0 0 0 10px var(--gray-2),0 0 0 11px var(--black-a8)", "animation": "symIn 500ms var(--ease-out) 200ms both" } as React.CSSProperties}>
            <span style={{ "width": "9px", "height": "9px", "transform": "rotate(45deg)", "borderRadius": "2px", "background": "var(--sym-brand)", "marginBottom": "6px" } as React.CSSProperties}></span>

            <span style={{ "fontWeight": "600", "letterSpacing": "-0.02em" } as React.CSSProperties}>{"Symbiot"}</span>

            <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "10.5px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Agent pipeline"}</span>
            </div>

            <span style={{ "position": "absolute", "left": "480px", "top": "318px", "width": "200px", "textAlign": "center", "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"See everything. Share nothing."}</span>

                {(vals.cDots || []).map((d: any, index: number) => <React.Fragment key={d.id ?? index}>
                <span onMouseEnter={d.enter} onMouseLeave={d.leave} style={{ "position": "absolute", "left": "" + String(d.x ?? '') + "px", "top": "" + String(d.y ?? '') + "px", "width": "14px", "height": "14px", "display": "grid", "placeItems": "center", "cursor": "default" } as React.CSSProperties}>
                <span style={{ "width": "7px", "height": "7px", "borderRadius": "999px", "background": d.color, "transform": d.scale, "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties}></span>

                <span style={{ "position": "absolute", "right": "calc(100% + 6px)", "top": "-3px", "height": "20px", "display": "inline-flex", "alignItems": "center", "padding": "0 7px", "borderRadius": "6px", "background": "var(--gray-12)", "color": "var(--white)", "fontFamily": "var(--font-mono)", "fontSize": "11px", "whiteSpace": "nowrap", "pointerEvents": "none", "opacity": d.op, "transform": d.tf, "transition": "opacity 150ms ease,transform 150ms var(--ease-out)" } as React.CSSProperties}>{renderText(d.name)}</span>
                </span>
                </React.Fragment>)}

                {(vals.cNodes || []).map((n: any, index: number) => <React.Fragment key={n.id ?? index}>
                <div data-node={n.id} style={{ "position": "absolute", "left": "" + String(n.x ?? '') + "px", "top": "" + String(n.y ?? '') + "px", "width": "140px", "height": "42px", "cursor": "inherit", "display": "flex", "flexDirection": "column", "justifyContent": "center", "padding": "0 12px", "borderRadius": "8px", "background": n.bg, "boxShadow": "0 0 0 1px " + String(n.ring ?? '') + "", "animation": "symIn 380ms var(--ease-out) both", "animationDelay": n.delay } as React.CSSProperties}>
                <span style={{ "fontWeight": "500", "fontSize": "12.5px", "color": n.fg } as React.CSSProperties}>{renderText(n.name)}</span>

                <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "10.5px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(n.sub)}</span>
                </div>
                </React.Fragment>)}
            </div>
            </div>
            </div>
            </>}

            {!!(vals.isRiver) && <>
            <div style={{ "padding": "28px 32px 120px", "display": "flex", "flexDirection": "column", "gap": "20px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "flex-start", "gap": "24px", "flexWrap": "wrap", "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}>
            <div style={{ "flex": "1", "minWidth": "280px" } as React.CSSProperties}><h1 style={{ "margin": "0 0 6px", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em" } as React.CSSProperties}>{"River"}</h1>
            <p style={{ "margin": "0", "color": "var(--text-secondary)", "maxWidth": "520px", "textWrap": "pretty" } as React.CSSProperties}>{"Events in the loaded five-minute window. Each dot is placed at its recorded timestamp."}</p></div>

            <div style={{ "display": "flex", "gap": "28px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "flexDirection": "column", "alignItems": "flex-end" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "22px", "fontWeight": "600" } as React.CSSProperties}>{renderText(vals.riverCount)}</span>
            <span style={{ "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"events · last 5 min"}</span></div>

            <div style={{ "display": "flex", "flexDirection": "column", "alignItems": "flex-end" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "22px", "fontWeight": "600", "color": "var(--error-text)" } as React.CSSProperties}>{"—"}</span>
            <span style={{ "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"flagged"}</span></div>

            <div style={{ "display": "flex", "flexDirection": "column", "alignItems": "flex-end" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "22px", "fontWeight": "600", "color": "var(--warning-text)" } as React.CSSProperties}>{"—"}</span>
            <span style={{ "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"watch"}</span></div>
            </div>
            </div>

            <div style={{ "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "overflow": "hidden", "animation": "symIn 420ms var(--ease-out) 60ms both" } as React.CSSProperties}>
                {(vals.lanes || []).map((l: any, index: number) => <React.Fragment key={l.id ?? index}>
                <button onClick={l.pick} style={{ "width": "100%", "height": "58px", "display": "flex", "alignItems": "stretch", "border": "0", "padding": "0", "font": "inherit", "color": "inherit", "cursor": "pointer", "textAlign": "left", "background": l.bg, "boxShadow": "inset 0 -1px 0 var(--gray-4)", "transition": "background-color 150ms ease" } as React.CSSProperties} className={["sym-pseudo-34"].filter(Boolean).join(' ')}>
                <span style={{ "width": "150px", "flex": "none", "display": "flex", "flexDirection": "column", "justifyContent": "center", "padding": "0 16px", "boxShadow": "inset -1px 0 0 var(--gray-4)" } as React.CSSProperties}><span style={{ "fontWeight": "500" } as React.CSSProperties}>{renderText(l.name)}</span>
                <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "11px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(l.rateText)}</span></span>

                <span style={{ "flex": "1", "position": "relative", "containerType": "inline-size", "overflow": "hidden" } as React.CSSProperties}>
                <span style={{ "position": "absolute", "left": "0", "right": "0", "top": "50%", "height": "1px", "background": "var(--gray-4)" } as React.CSSProperties}></span>
                {"\n                "}{renderText(l.particles)}{"\n                "}
                    {(l.pins || []).map((p: any, index: number) => <React.Fragment key={p.id ?? index}>
                    <span style={{ "position": "absolute", "left": "" + String(p.x ?? '') + "%", "top": "8px", "display": "flex", "alignItems": "center", "gap": "6px", "height": "20px", "padding": "0 8px", "borderRadius": "999px", "fontFamily": "var(--font-mono)", "fontSize": "11px", "whiteSpace": "nowrap", "background": p.c.bg, "color": p.c.fg, "boxShadow": "0 0 0 1px " + String(p.c.ring ?? '') + "" } as React.CSSProperties}><span style={{ "width": "6px", "height": "6px", "borderRadius": "999px", "background": "currentColor" } as React.CSSProperties}></span>
                    {renderText(p.label)}</span>
                    </React.Fragment>)}
                </span>
                </button>
                </React.Fragment>)}
            </div>

            <div style={{ "display": "grid", "gridTemplateColumns": "repeat(auto-fit,minmax(180px,1fr))", "gap": "16px", "padding": "16px 20px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "animation": "symIn 420ms var(--ease-out) 120ms both" } as React.CSSProperties}>
            <div style={{ "display": "flex", "flexDirection": "column", "gap": "2px" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Lane"}</span>
            <span style={{ "fontWeight": "600" } as React.CSSProperties}>{renderText(vals.laneSel.name)}</span></div>

            <div style={{ "display": "flex", "flexDirection": "column", "gap": "2px" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Rate"}</span>
            <span style={{ "fontFamily": "var(--font-mono)" } as React.CSSProperties}>{renderText(vals.laneSel.rateText)}</span></div>

            <div style={{ "display": "flex", "flexDirection": "column", "gap": "2px" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Top programs"}</span>
            <span style={{ "fontFamily": "var(--font-mono)" } as React.CSSProperties}>{renderText(vals.laneSel.top)}</span></div>

            <div style={{ "display": "flex", "flexDirection": "column", "gap": "2px" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Last event"}</span>
            <span>{renderText(vals.laneSel.last)}</span></div>
            </div>
            </div>
            </>}

            {!!(vals.isTable) && <>
            <div style={{ "padding": "28px 32px 120px", "display": "flex", "flexDirection": "column", "gap": "16px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "flex-start", "gap": "24px", "flexWrap": "wrap", "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}>
            <div style={{ "flex": "1", "minWidth": "280px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "gap": "10px", "marginBottom": "6px" } as React.CSSProperties}><h1 style={{ "margin": "0", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em" } as React.CSSProperties}>{renderText(vals.tb.title)}</h1>

                {!!(vals.tb.verified) && <><span style={{ "display": "inline-flex", "alignItems": "center", "gap": "5px", "height": "22px", "padding": "0 8px", "borderRadius": "999px", "fontSize": "12px", "fontWeight": "500", "background": "var(--success-bg)", "color": "var(--success-text)", "boxShadow": "0 0 0 1px var(--success-border)" } as React.CSSProperties}><span style={{ "width": "12px", "height": "12px", "background": "currentColor", "mask": "url(/icons/circle-check.svg) center/contain no-repeat" } as React.CSSProperties}></span>
                {renderText(vals.tb.verified ? "Hash chain verified" : "Verification unavailable")}</span></>}
            </div>

            <p style={{ "margin": "0", "color": "var(--text-secondary)", "maxWidth": "520px", "textWrap": "pretty" } as React.CSSProperties}>{renderText(vals.tb.desc)}</p>
            </div>

            <div style={{ "position": "relative", "width": "260px" } as React.CSSProperties}><span style={{ "position": "absolute", "left": "10px", "top": "9px", "width": "14px", "height": "14px", "background": "var(--text-tertiary)", "mask": "url(/icons/search.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            <input value={vals.tb.q} onChange={vals.tb.setQ} placeholder={"Filter rows"} style={{ "width": "100%", "height": "32px", "padding": "0 10px 0 32px", "border": "0", "borderRadius": "6px", "background": "var(--sym-panel)", "boxShadow": "0 0 0 1px var(--black-a8)", "color": "var(--text-primary)", "fontSize": "14px", "outline": "none" } as React.CSSProperties}/></div>
            </div>

                {!!(vals.tb.hasNote) && <>
                <div style={{ "display": "flex", "alignItems": "center", "gap": "12px", "flexWrap": "wrap", "padding": "12px 14px", "borderRadius": "8px", "background": vals.tb.note.c.bg, "color": vals.tb.note.c.fg, "boxShadow": "0 0 0 1px " + String(vals.tb.note.c.ring ?? '') + "", "animation": "symIn 360ms var(--ease-out) 30ms both" } as React.CSSProperties}>
                <span style={{ "width": "16px", "height": "16px", "flex": "none", "background": "currentColor", "maskImage": vals.tb.note.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>

                <span style={{ "flex": "1", "minWidth": "220px", "color": "var(--text-primary)", "textWrap": "pretty" } as React.CSSProperties}>{renderText(vals.tb.note.text)}</span>

                <DS.Button variant={"secondary"} size={"sm"} onClick={vals.tb.note.act}>{renderText(vals.tb.note.cta)}</DS.Button>
                </div>
                </>}

            <div style={{ "display": "flex", "alignItems": "center", "gap": "16px", "flexWrap": "wrap", "animation": "symIn 360ms var(--ease-out) 40ms both" } as React.CSSProperties}>
            <DS.Tabs items={vals.tb.tabs} value={vals.tb.tab} onChange={vals.tb.setTab}></DS.Tabs>

            <div style={{ "display": "flex", "alignItems": "center", "gap": "6px", "flexWrap": "wrap" } as React.CSSProperties}>
            <span style={{ "color": "var(--text-tertiary)", "marginRight": "2px" } as React.CSSProperties}>{renderText(vals.tb.chipLabel)}</span>

                {(vals.tb.chips || []).map((c: any, index: number) => <React.Fragment key={c.id ?? index}>
                <button onClick={c.toggle} style={{ "display": "inline-flex", "alignItems": "center", "gap": "6px", "height": "26px", "padding": "0 10px", "border": "0", "borderRadius": "999px", "font": "inherit", "fontSize": "12.5px", "cursor": "pointer", "background": c.bg, "color": c.fg, "boxShadow": "0 0 0 1px " + String(c.ring ?? '') + "", "transition": "transform 160ms var(--ease-out),background-color 150ms ease" } as React.CSSProperties} className={["sym-pseudo-35"].filter(Boolean).join(' ')}><span style={{ "width": "13px", "height": "13px", "background": "currentColor", "maskImage": c.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>
                {renderText(c.label)}</button>
                </React.Fragment>)}
            </div>
            </div>

            <div style={{ "display": "flex", "flexWrap": "wrap", "gap": "16px", "alignItems": "flex-start" } as React.CSSProperties}>
            <div style={{ "flex": "999 1 560px", "minWidth": "0", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "overflow": "auto", "animation": "symIn 420ms var(--ease-out) 80ms both" } as React.CSSProperties}>
            <div style={{ "minWidth": "620px" } as React.CSSProperties}>
            <div style={{ "display": "grid", "gridTemplateColumns": vals.tb.cols, "gap": "16px", "padding": "0 16px", "height": "38px", "alignItems": "center", "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)", "boxShadow": "inset 0 -1px 0 var(--gray-4)" } as React.CSSProperties}>
                {(vals.tb.head || []).map((h: any, index: number) => <React.Fragment key={h.id ?? index}><span style={{ "display": "flex" } as React.CSSProperties}>{!!(h.sortable) && <><button onClick={h.sort} title={"Sort"} style={{ "display": "inline-flex", "alignItems": "center", "gap": "4px", "padding": "0", "border": "0", "background": "transparent", "font": "inherit", "textTransform": "inherit", "letterSpacing": "inherit", "color": "var(--text-primary)", "cursor": "pointer" } as React.CSSProperties}>{renderText(h.label)}
                    <span style={{ "width": "12px", "height": "12px", "background": "currentColor", "maskImage": h.arrow, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span></button></>}
                {!!(h.plain) && <><span>{renderText(h.label)}</span></>}</span></React.Fragment>)}
            </div>

                {(vals.tb.rows || []).map((r: any, index: number) => <React.Fragment key={r.id ?? index}>
                <div onClick={r.pick} style={{ "display": "grid", "gridTemplateColumns": vals.tb.cols, "gap": "16px", "padding": "0 16px", "minHeight": "44px", "alignItems": "center", "boxShadow": "inset 0 -1px 0 var(--gray-4)", "background": r.bg, "cursor": r.cursor, "transition": "background-color 300ms ease" } as React.CSSProperties}>
                    {(r.cells || []).map((x: any, index: number) => <React.Fragment key={x.id ?? index}>
                    <span style={{ "display": "flex", "alignItems": "center", "gap": "8px", "minWidth": "0", "fontFamily": x.font, "fontSize": x.size, "color": x.color } as React.CSSProperties}>
                    {!!(x.hasIcon) && <><span style={{ "width": "14px", "height": "14px", "flex": "none", "background": "currentColor", "opacity": ".7", "maskImage": x.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span></>}

                    {!!(x.isChip) && <><span style={{ "height": "20px", "display": "inline-flex", "alignItems": "center", "padding": "0 7px", "borderRadius": "999px", "fontFamily": "var(--font-sans)", "fontSize": "12px", "fontWeight": "500", "background": x.c.bg, "color": x.c.fg, "boxShadow": "0 0 0 1px " + String(x.c.ring ?? '') + "" } as React.CSSProperties}>{renderText(x.text)}</span></>}

                    {!!(x.isToggle) && <><button onClick={x.toggle} aria-label={"Toggle rule"} style={{ "width": "30px", "height": "18px", "flex": "none", "border": "0", "padding": "0", "borderRadius": "999px", "cursor": "pointer", "position": "relative", "background": x.trackBg, "transition": "background-color 200ms ease" } as React.CSSProperties}><span style={{ "position": "absolute", "top": "3px", "left": "3px", "width": "12px", "height": "12px", "borderRadius": "999px", "background": "var(--white)", "boxShadow": "0 1px 2px var(--black-a24)", "transform": x.knob, "transition": "transform 200ms var(--ease-out)" } as React.CSSProperties}></span></button></>}

                    {!!(x.isText) && <><span style={{ "whiteSpace": "nowrap", "overflow": "hidden", "textOverflow": "ellipsis" } as React.CSSProperties}>{renderText(x.text)}</span></>}
                    </span>
                    </React.Fragment>)}
                </div>
                </React.Fragment>)}

            {!!(vals.tb.empty) && <><div style={{ "padding": "32px", "textAlign": "center", "color": "var(--text-secondary)" } as React.CSSProperties}>{"No rows match. Clear the filter or pick another tab."}</div></>}
            </div>
            </div>

                {!!(vals.tb.hasDetail) && <>
                <div style={{ "flex": "1 1 300px", "minWidth": "280px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "padding": "16px", "display": "flex", "flexDirection": "column", "gap": "14px", "animation": "symIn 420ms var(--ease-out) 120ms both" } as React.CSSProperties}>
                <div style={{ "display": "flex", "alignItems": "flex-start", "justifyContent": "space-between", "gap": "8px" } as React.CSSProperties}>
                <div style={{ "display": "flex", "flexDirection": "column", "gap": "3px", "minWidth": "0" } as React.CSSProperties}><span style={{ "fontFamily": "var(--font-mono)", "fontWeight": "600", "wordBreak": "break-all" } as React.CSSProperties}>{renderText(vals.tb.detail.title)}</span>
                <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(vals.tb.detail.sub)}</span></div>

                <span style={{ "flex": "none", "height": "20px", "display": "inline-flex", "alignItems": "center", "padding": "0 7px", "borderRadius": "999px", "fontSize": "12px", "fontWeight": "500", "background": vals.tb.detail.c.bg, "color": vals.tb.detail.c.fg, "boxShadow": "0 0 0 1px " + String(vals.tb.detail.c.ring ?? '') + "" } as React.CSSProperties}>{renderText(vals.tb.detail.chip)}</span>
                </div>

                    {(vals.tb.detail.groups || []).map((g: any, index: number) => <React.Fragment key={g.id ?? index}>
                    <div style={{ "display": "flex", "flexDirection": "column", "gap": "6px" } as React.CSSProperties}>
                    <span style={{ "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(g.label)}</span>

                    <div style={{ "borderRadius": "6px", "background": "var(--gray-2)", "boxShadow": "0 0 0 1px var(--black-a8)", "padding": "8px 10px", "display": "flex", "flexDirection": "column", "gap": "2px" } as React.CSSProperties}>
                        {(g.rows || []).map((h: any, index: number) => <React.Fragment key={h.id ?? index}><div style={{ "display": "grid", "gridTemplateColumns": "minmax(96px,auto) minmax(0,1fr)", "gap": "10px", "fontFamily": "var(--font-mono)", "fontSize": "11.5px", "lineHeight": "1.7" } as React.CSSProperties}><span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(h.k)}</span>
                        <span style={{ "color": h.color, "wordBreak": "break-all" } as React.CSSProperties}>{renderText(h.v)}</span></div></React.Fragment>)}
                    </div>
                    </div>
                    </React.Fragment>)}

                <DS.Button variant={"secondary"} size={"sm"} onClick={vals.tb.detail.explain}><span style={{ "width": "14px", "height": "14px", "flex": "none", "background": "currentColor", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span>
                {renderText(vals.tb.detail.cta)}</DS.Button>
                </div>
                </>}
            </div>

            <div style={{ "color": "var(--text-tertiary)", "fontSize": "12px" } as React.CSSProperties}>{renderText(vals.tb.foot)}</div>
            </div>
            </>}

            {!!(vals.isPlans) && <>
            <div style={{ "padding": "28px 32px 120px", "display": "grid", "gridTemplateColumns": "320px minmax(0,1fr)", "gap": "20px", "alignItems": "start" } as React.CSSProperties}>
            <div style={{ "display": "flex", "flexDirection": "column", "gap": "10px", "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}>
            <h1 style={{ "margin": "0", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em" } as React.CSSProperties}>{"Plans"}</h1>

            <p style={{ "margin": "0 0 6px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"Plan → confirm → execute. The Agent enforces the active profile and each step’s gate."}</p>

                {(vals.plans || []).map((p: any, index: number) => <React.Fragment key={p.id ?? index}>
                <button onClick={p.pick} style={{ "display": "flex", "flexDirection": "column", "alignItems": "flex-start", "gap": "8px", "padding": "14px", "border": "0", "textAlign": "left", "font": "inherit", "color": "inherit", "cursor": "pointer", "borderRadius": "var(--sym-r)", "background": "var(--sym-panel)", "boxShadow": p.ring, "animation": "symIn 360ms var(--ease-out) both", "animationDelay": p.delay, "transition": "transform 160ms var(--ease-out),box-shadow 150ms ease" } as React.CSSProperties} className={["sym-pseudo-36"].filter(Boolean).join(' ')}>
                <span style={{ "display": "inline-flex", "alignItems": "center", "gap": "5px", "height": "20px", "padding": "0 7px", "borderRadius": "999px", "fontSize": "11.5px", "fontWeight": "500", "background": p.c.bg, "color": p.c.fg, "boxShadow": "0 0 0 1px " + String(p.c.ring ?? '') + "" } as React.CSSProperties}>{renderText(p.status)}</span>

                <span style={{ "fontWeight": "500", "lineHeight": "1.35" } as React.CSSProperties}>{renderText(p.title)}</span>

                <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(p.by)}</span>
                </button>
                </React.Fragment>)}
            </div>

            <div style={{ "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "padding": "24px", "display": "flex", "flexDirection": "column", "gap": "20px", "animation": "symIn 420ms var(--ease-out) 80ms both" } as React.CSSProperties}>
            <div style={{ "display": "flex", "flexDirection": "column", "gap": "6px" } as React.CSSProperties}>
            <span style={{ "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Plan · "}{renderText(vals.planSel.kind)}</span>

            <h2 style={{ "margin": "0", "fontSize": "20px", "fontWeight": "600", "letterSpacing": "-0.02em", "textWrap": "pretty" } as React.CSSProperties}>{renderText(vals.planSel.title)}</h2>

            <span style={{ "display": "flex", "alignItems": "center", "gap": "6px", "color": "var(--text-secondary)" } as React.CSSProperties}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            {renderText(vals.planSel.by)}</span>
            </div>

            <div style={{ "display": "flex", "flexDirection": "column" } as React.CSSProperties}>
                {(vals.planSteps || []).map((s: any, index: number) => <React.Fragment key={s.id ?? index}>
                <div style={{ "display": "flex", "gap": "14px" } as React.CSSProperties}>
                <div style={{ "width": "24px", "flex": "none", "display": "flex", "flexDirection": "column", "alignItems": "center" } as React.CSSProperties}>
                <span style={{ "width": "24px", "height": "24px", "flex": "none", "display": "grid", "placeItems": "center", "borderRadius": "999px", "background": s.dotBg, "color": s.dotFg, "boxShadow": "0 0 0 1px " + String(s.dotRing ?? '') + "", "transition": "background-color 250ms ease" } as React.CSSProperties}><span style={{ "width": "12px", "height": "12px", "background": "currentColor", "maskImage": s.mask, "maskSize": "contain", "maskRepeat": "no-repeat", "animation": s.spin } as React.CSSProperties}></span></span>

                <span style={{ "flex": "1", "width": "2px", "minHeight": "14px", "background": "var(--gray-4)", "position": "relative", "overflow": "hidden", "opacity": s.lineOp } as React.CSSProperties}><span style={{ "position": "absolute", "inset": "0", "background": "var(--gray-12)", "transformOrigin": "top", "transform": s.fill, "transition": "transform 500ms var(--ease-in-out)" } as React.CSSProperties}></span></span>
                </div>

                <div style={{ "flex": "1", "minWidth": "0", "display": "flex", "flexDirection": "column", "gap": "8px", "padding": "2px 0 20px" } as React.CSSProperties}>
                <div style={{ "display": "flex", "alignItems": "center", "gap": "8px" } as React.CSSProperties}><span style={{ "fontWeight": "500", "color": s.titleColor } as React.CSSProperties}>{renderText(s.title)}</span>
                <span style={{ "height": "18px", "display": "inline-flex", "alignItems": "center", "padding": "0 6px", "borderRadius": "999px", "fontSize": "11px", "fontWeight": "500", "background": s.c.bg, "color": s.c.fg, "boxShadow": "0 0 0 1px " + String(s.c.ring ?? '') + "" } as React.CSSProperties}>{renderText(s.state)}</span>
                <span style={{ "flex": "1" } as React.CSSProperties}></span>
                <button onClick={s.explain} aria-label={"Explain this step"} title={"Explain this step"} style={{ "width": "24px", "height": "24px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-tertiary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-37", "sym-pseudo-38"].filter(Boolean).join(' ')}><span style={{ "width": "13px", "height": "13px", "background": "currentColor", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span></button></div>

                <code style={{ "display": "block", "padding": "8px 10px", "borderRadius": "6px", "background": "var(--gray-2)", "boxShadow": "0 0 0 1px var(--black-a8)", "fontSize": "12px", "color": "var(--text-secondary)", "whiteSpace": "pre-wrap", "wordBreak": "break-all" } as React.CSSProperties}>{"$ "}{renderText(s.cmd)}</code>

                {!!(s.hasNote) && <><span style={{ "fontSize": "12.5px", "color": s.noteColor } as React.CSSProperties}>{renderText(s.note)}</span></>}
                {!!s.canUndo && <DS.Button variant="secondary" size="sm" onClick={s.undo}>Undo via plan</DS.Button>}
                {!!s.canRetry && <div style={{display:"flex",gap:8}}><DS.Button variant="secondary" size="sm" onClick={s.retry}>Retry step</DS.Button><DS.Button variant="ghost" size="sm" onClick={s.skip}>Skip step</DS.Button></div>}
                </div>
                </div>
                </React.Fragment>)}
            </div>

                {!!(vals.planActive) && <>
                <div style={{ "display": "flex", "alignItems": "center", "gap": "8px", "flexWrap": "wrap", "paddingTop": "16px", "boxShadow": "inset 0 1px 0 var(--gray-4)" } as React.CSSProperties}>
                <DS.Button variant={"primary"} onClick={vals.runStep} disabled={vals.planBusy}><span style={{ "width": "14px", "height": "14px", "flex": "none", "background": "currentColor", "mask": "url(/icons/play.svg) center/contain no-repeat" } as React.CSSProperties}></span>
                {renderText(vals.runLabel)}</DS.Button>

                <DS.Button variant={"secondary"} onClick={vals.pausePlan} disabled title="Plan pause is not served by this Agent">{"Pause unavailable"}</DS.Button>

                <DS.HoldToConfirm onConfirm={vals.cancelPlan} confirm-label={"Cancelling plan"} duration={1200}>{"Hold to cancel plan"}</DS.HoldToConfirm>

                <span style={{ "flex": "1" } as React.CSSProperties}></span>

                <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(vals.planFoot)}</span>
                </div>
                </>}

            {!!(vals.planInactive) && <><div style={{ "paddingTop": "16px", "boxShadow": "inset 0 1px 0 var(--gray-4)", "fontSize": "12.5px", "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(vals.planSel.outcome)}</div></>}
            </div>
            </div>
            </>}

            {!!(vals.isPrivacy) && <>
            <div style={{ "padding": "28px 32px 120px", "display": "flex", "flexDirection": "column", "gap": "20px", "width": "100%", "maxWidth": "1120px" } as React.CSSProperties}>
            <div style={{ "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}><h1 style={{ "margin": "0 0 6px", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em" } as React.CSSProperties}>{"Privacy policies"}</h1>
            <p style={{ "margin": "0", "color": "var(--text-secondary)", "maxWidth": "620px", "textWrap": "pretty" } as React.CSSProperties}>{"Rules that strip, rewrite or block what apps send. Applied on this machine before anything goes out."}</p></div>

            <div style={{ "display": "flex", "alignItems": "center", "gap": "20px", "flexWrap": "wrap", "padding": "20px 24px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "animation": "symIn 420ms var(--ease-out) 60ms both" } as React.CSSProperties}>
            <div style={{ "flex": "1", "minWidth": "260px", "display": "flex", "flexDirection": "column", "gap": "6px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "gap": "8px" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Consent · TLS interception"}</span>
            <span style={{ "height": "20px", "display": "inline-flex", "alignItems": "center", "padding": "0 7px", "borderRadius": "999px", "fontSize": "12px", "fontWeight": "500", "background": vals.pv.tlsC.bg, "color": vals.pv.tlsC.fg, "boxShadow": "0 0 0 1px " + String(vals.pv.tlsC.ring ?? '') + "" } as React.CSSProperties}>{renderText(vals.pv.tlsChip)}</span></div>

            <span style={{ "fontSize": "16px", "fontWeight": "600", "letterSpacing": "-0.01em" } as React.CSSProperties}>{renderText(vals.pv.tlsTitle)}</span>

            <span style={{ "color": "var(--text-secondary)", "maxWidth": "560px", "textWrap": "pretty" } as React.CSSProperties}>{renderText(vals.pv.tlsText)}</span>
            </div>

            <DS.Button variant={vals.pv.tlsVariant} onClick={vals.pv.tlsAct}>{renderText(vals.pv.tlsCta)}</DS.Button>
            </div>

            <div style={{ "display": "flex", "alignItems": "baseline", "gap": "8px" } as React.CSSProperties}><h2 style={{ "margin": "0", "fontSize": "15px", "fontWeight": "600", "letterSpacing": "-0.01em" } as React.CSSProperties}>{"Policies"}</h2>
            <span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(vals.pv.activeCount)}</span></div>

            <div style={{ "display": "flex", "flexWrap": "wrap", "gap": "16px", "alignItems": "flex-start" } as React.CSSProperties}>
            <div style={{ "flex": "1 1 320px", "display": "flex", "flexDirection": "column", "gap": "10px" } as React.CSSProperties}>
                {(vals.pv.pols || []).map((p: any, index: number) => <React.Fragment key={p.id ?? index}>
                <div role={"button"} tabIndex={0} onClick={p.pick} onKeyDown={event => { if (event.key === "Enter" || event.key === " ") { event.preventDefault(); p.pick(); } }} style={{ "display": "flex", "alignItems": "center", "gap": "12px", "padding": "14px 16px", "borderRadius": "var(--sym-r)", "background": "var(--sym-panel)", "boxShadow": p.ring, "cursor": "pointer", "animation": "symIn 360ms var(--ease-out) both", "animationDelay": p.delay, "transition": "box-shadow 150ms ease,transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-39"].filter(Boolean).join(' ')}>
                <div style={{ "flex": "1", "minWidth": "0", "display": "flex", "flexDirection": "column", "gap": "2px" } as React.CSSProperties}><span style={{ "fontWeight": "500" } as React.CSSProperties}>{renderText(p.title)}</span>
                <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(p.sub)}</span></div>

                <button onClick={p.toggle} aria-label={"Toggle policy"} style={{ "width": "30px", "height": "18px", "flex": "none", "border": "0", "padding": "0", "borderRadius": "999px", "cursor": "pointer", "position": "relative", "background": p.trackBg, "transition": "background-color 200ms ease" } as React.CSSProperties}><span style={{ "position": "absolute", "top": "3px", "left": "3px", "width": "12px", "height": "12px", "borderRadius": "999px", "background": "var(--white)", "boxShadow": "0 1px 2px var(--black-a24)", "transform": p.knob, "transition": "transform 200ms var(--ease-out)" } as React.CSSProperties}></span></button>

                <span style={{ "width": "22px", "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(p.stateText)}</span>
                </div>
                </React.Fragment>)}
            </div>

            <div style={{ "flex": "1.4 1 420px", "minWidth": "0", "padding": "16px", "display": "flex", "flexDirection": "column", "gap": "12px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "animation": "symIn 420ms var(--ease-out) 100ms both" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "justifyContent": "space-between", "gap": "8px", "flexWrap": "wrap" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Preview · what the app sends"}</span>
            <span style={{ "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(vals.pv.sel.title)}</span></div>

            <div style={{ "borderRadius": "6px", "background": "var(--gray-2)", "boxShadow": "0 0 0 1px var(--black-a8)", "overflow": "hidden" } as React.CSSProperties}>
            <div style={{ "padding": "8px 12px", "fontFamily": "var(--font-mono)", "fontSize": "12px", "fontWeight": "600", "boxShadow": "inset 0 -1px 0 var(--gray-4)" } as React.CSSProperties}>{renderText(vals.pv.sel.req)}</div>

                {(vals.pv.sel.lines || []).map((l: any, index: number) => <React.Fragment key={l.id ?? index}>
                <div style={{ "display": "flex", "flexDirection": "column", "gap": "3px", "padding": "8px 12px", "boxShadow": "inset 0 -1px 0 var(--gray-4)" } as React.CSSProperties}>
                <div style={{ "display": "flex", "alignItems": "center", "gap": "10px" } as React.CSSProperties}><span style={{ "flex": "1", "minWidth": "0", "fontFamily": "var(--font-mono)", "fontSize": "12px", "color": l.beforeColor, "textDecoration": l.deco, "wordBreak": "break-all", "transition": "color 200ms ease" } as React.CSSProperties}>{renderText(l.before)}</span>
                <span style={{ "flex": "none", "height": "20px", "display": "inline-flex", "alignItems": "center", "padding": "0 7px", "borderRadius": "999px", "fontSize": "11.5px", "fontWeight": "500", "background": l.c.bg, "color": l.c.fg, "boxShadow": "0 0 0 1px " + String(l.c.ring ?? '') + "" } as React.CSSProperties}>{renderText(l.act)}</span></div>

                {!!(l.hasAfter) && <><span style={{ "fontFamily": "var(--font-mono)", "fontSize": "12px", "color": "var(--success-text)", "wordBreak": "break-all", "animation": "symIn 200ms var(--ease-out) both" } as React.CSSProperties}>{"→ "}{renderText(l.after)}</span></>}
                </div>
                </React.Fragment>)}
            </div>

            {!!(vals.pv.sel.offNote) && <><span style={{ "fontSize": "12.5px", "color": "var(--warning-text)" } as React.CSSProperties}>{"This policy is off — requests go out unchanged."}</span></>}
            </div>
            </div>
            </div>
            </>}

            {!!(vals.isModules) && <>
            <div style={{ "padding": "28px 32px 120px", "display": "flex", "flexWrap": "wrap", "gap": "20px", "alignItems": "flex-start" } as React.CSSProperties}>
            <div style={{ "flex": "1 1 240px", "maxWidth": "320px", "display": "flex", "flexDirection": "column", "gap": "8px", "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}>
            <h1 style={{ "margin": "0", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em" } as React.CSSProperties}>{"Modules"}</h1>

            <p style={{ "margin": "0 0 8px", "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(vals.md.summary)}</p>

                {(vals.md.list || []).map((m: any, index: number) => <React.Fragment key={m.id ?? index}>
                <button onClick={m.pick} style={{ "display": "flex", "alignItems": "center", "gap": "12px", "padding": "12px 14px", "border": "0", "textAlign": "left", "font": "inherit", "color": "inherit", "cursor": "pointer", "borderRadius": "var(--sym-r)", "background": "var(--sym-panel)", "boxShadow": m.ring, "animation": "symIn 320ms var(--ease-out) both", "animationDelay": m.delay, "transition": "transform 160ms var(--ease-out),box-shadow 150ms ease" } as React.CSSProperties} className={["sym-pseudo-40"].filter(Boolean).join(' ')}>
                <span style={{ "width": "16px", "height": "16px", "flex": "none", "background": "currentColor", "opacity": ".7", "maskImage": m.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>

                <span style={{ "flex": "1", "minWidth": "0", "display": "flex", "flexDirection": "column", "gap": "2px" } as React.CSSProperties}><span style={{ "fontWeight": "500" } as React.CSSProperties}>{renderText(m.name)}</span>
                <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(m.sub)}</span></span>

                <span style={{ "flex": "none", "height": "20px", "display": "inline-flex", "alignItems": "center", "padding": "0 7px", "borderRadius": "999px", "fontSize": "11.5px", "fontWeight": "500", "background": m.c.bg, "color": m.c.fg, "boxShadow": "0 0 0 1px " + String(m.c.ring ?? '') + "" } as React.CSSProperties}>{renderText(m.st)}</span>
                </button>
                </React.Fragment>)}
            </div>

            <div style={{ "flex": "999 1 340px", "minWidth": "0", "display": "flex", "flexDirection": "column", "gap": "16px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "gap": "28px", "flexWrap": "wrap", "padding": "24px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "animation": "symIn 420ms var(--ease-out) 60ms both" } as React.CSSProperties}>
            <div style={{ "position": "relative", "width": "112px", "height": "112px", "flex": "none" } as React.CSSProperties}>
            <svg width={"112"} height={"112"} viewBox={"0 0 112 112"} style={{ "transform": "rotate(-90deg)" } as React.CSSProperties}><circle cx={"56"} cy={"56"} r={"46"} fill={"none"} stroke={"var(--gray-4)"} strokeWidth={"9"}></circle>
            <circle cx={"56"} cy={"56"} r={"46"} fill={"none"} stroke={vals.md.sel.ringColor} strokeWidth={"9"} strokeLinecap={"round"} pathLength={"100"} strokeDasharray={"100"} strokeDashoffset={vals.md.sel.dash} style={{ "transition": "stroke-dashoffset 900ms var(--ease-out),stroke 300ms ease" } as React.CSSProperties}></circle></svg>

            <div style={{ "position": "absolute", "inset": "0", "display": "flex", "flexDirection": "column", "alignItems": "center", "justifyContent": "center" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "22px", "fontWeight": "600", "letterSpacing": "-0.02em", "fontVariantNumeric": "tabular-nums" } as React.CSSProperties}>{renderText(vals.md.sel.pct)}</span>
            <span style={{ "fontSize": "11px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"passed"}</span></div>
            </div>

            <div style={{ "flex": "1", "minWidth": "240px", "display": "flex", "flexDirection": "column", "gap": "6px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "gap": "8px" } as React.CSSProperties}><span style={{ "fontSize": "18px", "fontWeight": "600", "letterSpacing": "-0.01em" } as React.CSSProperties}>{renderText(vals.md.sel.name)}</span>
            <span style={{ "height": "20px", "display": "inline-flex", "alignItems": "center", "padding": "0 7px", "borderRadius": "999px", "fontSize": "11.5px", "fontWeight": "500", "background": vals.md.sel.c.bg, "color": vals.md.sel.c.fg, "boxShadow": "0 0 0 1px " + String(vals.md.sel.c.ring ?? '') + "" } as React.CSSProperties}>{renderText(vals.md.sel.st)}</span></div>

            <span style={{ "fontWeight": "500" } as React.CSSProperties}>{renderText(vals.md.sel.passedText)}</span>

            <span style={{ "color": "var(--text-secondary)", "textWrap": "pretty" } as React.CSSProperties}>{renderText(vals.md.sel.desc)}</span>

            <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "11.5px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(vals.md.sel.meta)}</span>
            </div>

            <DS.Button variant={"secondary"} onClick={vals.md.sel.toggle} disabled>{renderText(vals.md.sel.toggleLabel)}</DS.Button>
            </div>

                {!!(vals.md.sel.isOn) && <>
                <div style={{ "display": "flex", "alignItems": "baseline", "justifyContent": "space-between", "gap": "8px" } as React.CSSProperties}><h2 style={{ "margin": "0", "fontSize": "15px", "fontWeight": "600", "letterSpacing": "-0.01em" } as React.CSSProperties}>{renderText(vals.md.checksHead)}</h2>
                <span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(vals.md.checksMeta)}</span></div>

                <div style={{ "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "overflow": "hidden", "animation": "symIn 420ms var(--ease-out) 120ms both" } as React.CSSProperties}>
                    {(vals.md.rows || []).map((r: any, index: number) => <React.Fragment key={r.id ?? index}>
                    <div style={{ "display": "flex", "alignItems": "center", "gap": "14px", "padding": "12px 16px", "boxShadow": "inset 0 -1px 0 var(--gray-4)" } as React.CSSProperties}>
                    <span style={{ "width": "52px", "flex": "none", "display": "flex" } as React.CSSProperties}><span style={{ "height": "20px", "display": "inline-flex", "alignItems": "center", "padding": "0 7px", "borderRadius": "999px", "fontSize": "11.5px", "fontWeight": "500", "background": r.c.bg, "color": r.c.fg, "boxShadow": "0 0 0 1px " + String(r.c.ring ?? '') + "", "transition": "background-color 300ms ease" } as React.CSSProperties}>{renderText(r.chip)}</span></span>

                    <div style={{ "flex": "1", "minWidth": "0", "display": "flex", "flexDirection": "column", "gap": "2px" } as React.CSSProperties}>
                    <div style={{ "display": "flex", "alignItems": "baseline", "gap": "10px", "minWidth": "0", "flexWrap": "wrap" } as React.CSSProperties}><span style={{ "fontFamily": "var(--font-mono)", "fontSize": "11.5px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(r.id)}</span>
                    <span style={{ "fontWeight": "500" } as React.CSSProperties}>{renderText(r.title)}</span></div>

                    {!!(r.showCmd) && <><span style={{ "fontFamily": "var(--font-mono)", "fontSize": "11.5px", "color": "var(--text-secondary)", "whiteSpace": "nowrap", "overflow": "hidden", "textOverflow": "ellipsis" } as React.CSSProperties}>{"$ "}{renderText(r.cmd)}</span></>}
                    </div>

                    {!!(r.canFix) && <><DS.Button variant={"secondary"} size={"sm"} onClick={r.fix}>{"Fix via plan"}</DS.Button></>}
                    </div>
                    </React.Fragment>)}

                {!!(vals.md.noRows) && <><div style={{ "padding": "28px", "textAlign": "center", "color": "var(--text-secondary)" } as React.CSSProperties}>{"First scan is running — results appear here."}</div></>}
                </div>
                </>}

            {!!(vals.md.sel.isOff) && <><div style={{ "padding": "32px", "textAlign": "center", "color": "var(--text-secondary)", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)" } as React.CSSProperties}>{"This module is off. Turn it on to start checking."}</div></>}
            </div>
            </div>
            </>}

            {!!(vals.isReview) && <>
            <div style={{ "padding": "28px 32px 120px", "display": "flex", "flexWrap": "wrap", "gap": "20px", "alignItems": "flex-start" } as React.CSSProperties}>
            <div style={{ "flex": "999 1 540px", "minWidth": "0", "display": "flex", "flexDirection": "column", "gap": "16px" } as React.CSSProperties}>
            <div style={{ "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}><h1 style={{ "margin": "0 0 6px", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em" } as React.CSSProperties}>{"Review & label"}</h1>
            <p style={{ "margin": "0", "color": "var(--text-secondary)", "maxWidth": "560px", "textWrap": "pretty" } as React.CSSProperties}>{"Review real alerts. Mark a false positive or acknowledge it for investigation; these decisions do not train a model."}</p></div>

            <div style={{ "display": "grid", "gridTemplateColumns": "repeat(auto-fit,minmax(220px,1fr))", "gap": "16px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "flexDirection": "column", "gap": "10px", "padding": "18px 20px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "animation": "symIn 420ms var(--ease-out) 40ms both" } as React.CSSProperties}>
            <span style={{ "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-secondary)" } as React.CSSProperties}>{"Alert decisions"}</span>

            <div style={{ "display": "flex", "alignItems": "baseline", "gap": "6px" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "30px", "fontWeight": "600", "letterSpacing": "-0.03em", "lineHeight": "1", "fontVariantNumeric": "tabular-nums" } as React.CSSProperties}>{renderText(vals.rv.labeled)}</span>
            <span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{"training unavailable"}</span></div>

            <div style={{ "display": "flex", "gap": "3px" } as React.CSSProperties}>{(vals.rv.segs || []).map((g: any, index: number) => <React.Fragment key={g.id ?? index}><span style={{ "flex": "1", "height": "6px", "borderRadius": "2px", "background": g.bg, "transition": "background-color 400ms ease" } as React.CSSProperties}></span></React.Fragment>)}</div>

            <span style={{ "fontSize": "12.5px", "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(vals.rv.more)}</span>
            </div>

            <div style={{ "display": "flex", "flexDirection": "column", "gap": "10px", "padding": "18px 20px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "animation": "symIn 420ms var(--ease-out) 90ms both" } as React.CSSProperties}>
            <span style={{ "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-secondary)" } as React.CSSProperties}>{"Copilot suggestions"}</span>

            <span style={{ "fontFamily": "var(--sym-num)", "fontSize": "30px", "fontWeight": "600", "letterSpacing": "-0.03em", "lineHeight": "1", "color": "var(--info-text)" } as React.CSSProperties}>{renderText(vals.rv.pendingN)}</span>

            <span style={{ "fontSize": "12.5px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"Suggests only — you approve"}</span>
            </div>
            </div>

            <div style={{ "position": "relative", "maxWidth": "320px" } as React.CSSProperties}><span style={{ "position": "absolute", "left": "10px", "top": "9px", "width": "14px", "height": "14px", "background": "var(--text-tertiary)", "mask": "url(/icons/search.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            <input value={vals.rv.q} onChange={vals.rv.setQ} placeholder={"Filter events"} style={{ "width": "100%", "height": "32px", "padding": "0 10px 0 32px", "border": "0", "borderRadius": "6px", "background": "var(--sym-panel)", "boxShadow": "0 0 0 1px var(--black-a8)", "color": "var(--text-primary)", "fontSize": "14px", "outline": "none" } as React.CSSProperties}/></div>

            <div style={{ "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "overflow": "auto", "animation": "symIn 420ms var(--ease-out) 120ms both" } as React.CSSProperties}>
            <div style={{ "minWidth": "560px" } as React.CSSProperties}>
            <div style={{ "display": "grid", "gridTemplateColumns": "72px 100px minmax(0,1fr) 172px", "gap": "16px", "padding": "0 16px", "height": "38px", "alignItems": "center", "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)", "boxShadow": "inset 0 -1px 0 var(--gray-4)" } as React.CSSProperties}><span>{"Time"}</span>
            <span>{"Type"}</span>
            <span>{"Event"}</span>
            <span style={{ "textAlign": "right" } as React.CSSProperties}>{"Label"}</span></div>

                {(vals.rv.rows || []).map((r: any, index: number) => <React.Fragment key={r.id ?? index}>
                <div style={{ "display": "grid", "gridTemplateColumns": "72px 100px minmax(0,1fr) 172px", "gap": "16px", "padding": "0 16px", "minHeight": "46px", "alignItems": "center", "boxShadow": "inset 0 -1px 0 var(--gray-4)" } as React.CSSProperties}>
                <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(r.time)}</span>

                <span style={{ "display": "flex", "alignItems": "center", "gap": "8px" } as React.CSSProperties}><span style={{ "width": "14px", "height": "14px", "flex": "none", "background": "currentColor", "opacity": ".7", "maskImage": r.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>
                {renderText(r.type)}</span>

                <span style={{ "display": "flex", "alignItems": "center", "gap": "8px", "minWidth": "0" } as React.CSSProperties}><span style={{ "fontFamily": "var(--font-mono)", "fontSize": "12px", "whiteSpace": "nowrap", "overflow": "hidden", "textOverflow": "ellipsis" } as React.CSSProperties}>{renderText(r.what)}</span>
                {!!(r.hasSug) && <><span title={"Copilot has a suggestion"} style={{ "width": "13px", "height": "13px", "flex": "none", "background": "var(--info-text)", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span></>}</span>

                <span style={{ "display": "flex", "alignItems": "center", "justifyContent": "flex-end", "gap": "4px" } as React.CSSProperties}>
                {!!(r.hasLabel) && <><span style={{ "height": "20px", "display": "inline-flex", "alignItems": "center", "padding": "0 7px", "borderRadius": "999px", "fontSize": "12px", "fontWeight": "500", "background": r.c.bg, "color": r.c.fg, "boxShadow": "0 0 0 1px " + String(r.c.ring ?? '') + "", "animation": "symIn 200ms var(--ease-out) both" } as React.CSSProperties}>{renderText(r.label)}</span></>}

                    {!!(r.noLabel) && <><DS.Button variant={"ghost"} size={"sm"} onClick={r.normal}>{"False positive"}</DS.Button>
                    <DS.Button variant={"ghost"} size={"sm"} onClick={r.susp}>{"Acknowledge"}</DS.Button></>}
                </span>
                </div>
                </React.Fragment>)}
            </div>
            </div>

            <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Decisions are sent to the Agent. Persistence is reported after each update."}</span>
            </div>

            <div style={{ "flex": "1 1 300px", "minWidth": "280px", "display": "flex", "flexDirection": "column", "gap": "12px", "padding": "20px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "animation": "symIn 420ms var(--ease-out) 100ms both" } as React.CSSProperties}>
            <span style={{ "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"AI Copilot"}</span>

            <div style={{ "display": "flex", "alignItems": "center", "justifyContent": "space-between", "gap": "8px" } as React.CSSProperties}><span style={{ "fontSize": "16px", "fontWeight": "600", "letterSpacing": "-0.01em" } as React.CSSProperties}>{"Suggestions waiting for you"}</span>
            <span style={{ "flex": "none", "height": "20px", "display": "inline-flex", "alignItems": "center", "padding": "0 7px", "borderRadius": "999px", "fontSize": "12px", "fontWeight": "500", "background": "var(--info-bg)", "color": "var(--info-text)", "boxShadow": "0 0 0 1px var(--info-border)" } as React.CSSProperties}>{renderText(vals.rv.pendingText)}</span></div>

                {(vals.rv.cards || []).map((c: any, index: number) => <React.Fragment key={c.id ?? index}>
                <div style={{ "display": "flex", "flexDirection": "column", "gap": "8px", "padding": "14px", "borderRadius": "8px", "background": "var(--gray-2)", "boxShadow": "0 0 0 1px var(--black-a8)", "animation": "symIn 300ms var(--ease-out) both" } as React.CSSProperties}>
                <div style={{ "display": "flex", "alignItems": "center", "justifyContent": "space-between", "fontSize": "11.5px", "color": "var(--text-tertiary)" } as React.CSSProperties}><span style={{ "display": "flex", "alignItems": "center", "gap": "5px" } as React.CSSProperties}><span style={{ "width": "12px", "height": "12px", "background": "currentColor", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span>
                {"AI Copilot · suggests only"}</span>
                <span style={{ "fontFamily": "var(--font-mono)" } as React.CSSProperties}>{renderText(c.id)}</span></div>

                <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "12.5px", "fontWeight": "500" } as React.CSSProperties}>{renderText(c.what)}</span>

                <span style={{ "fontSize": "12.5px", "color": "var(--text-secondary)", "textWrap": "pretty" } as React.CSSProperties}>{renderText(c.text)}</span>

                <div style={{ "display": "flex", "gap": "6px", "flexWrap": "wrap" } as React.CSSProperties}><DS.Button variant={"primary"} size={"sm"} onClick={c.approve}>{renderText(c.approveLabel)}</DS.Button>
                <DS.Button variant={"ghost"} size={"sm"} onClick={c.other}>{renderText(c.otherLabel)}</DS.Button></div>
                </div>
                </React.Fragment>)}

            {!!(vals.rv.noCards) && <><div style={{ "padding": "20px", "textAlign": "center", "color": "var(--text-secondary)" } as React.CSSProperties}>{"Model suggestions are unavailable."}</div></>}

            <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Copilot only suggests. Nothing is labeled until you approve."}</span>
            </div>
            </div>
            </>}

            {!!(vals.isTraining) && <>
            <div style={{ "padding": "28px 32px 120px", "display": "flex", "flexDirection": "column", "gap": "20px", "width": "100%", "maxWidth": "1120px" } as React.CSSProperties}>
            <div style={{ "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}><h1 style={{ "margin": "0 0 6px", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em" } as React.CSSProperties}>{"Training"}</h1>
            <p style={{ "margin": "0", "color": "var(--text-secondary)", "maxWidth": "620px", "textWrap": "pretty" } as React.CSSProperties}>{"The anomaly model learns what normal looks like on this machine. It trains here — data never leaves."}</p></div>

            <div style={{ "display": "flex", "flexDirection": "column", "gap": "14px", "padding": "24px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "animation": "symIn 420ms var(--ease-out) 60ms both" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "justifyContent": "space-between", "gap": "8px" } as React.CSSProperties}><span style={{ "fontSize": "15px", "fontWeight": "600" } as React.CSSProperties}>{"Labeled dataset"}</span>
            <span style={{ "display": "inline-flex", "alignItems": "center", "gap": "5px", "height": "22px", "padding": "0 8px", "borderRadius": "999px", "fontSize": "12px", "fontWeight": "500", "background": vals.tr.gateC.bg, "color": vals.tr.gateC.fg, "boxShadow": "0 0 0 1px " + String(vals.tr.gateC.ring ?? '') + "" } as React.CSSProperties}><span style={{ "width": "12px", "height": "12px", "background": "currentColor", "maskImage": vals.tr.gateMask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>
            {renderText(vals.tr.gateChip)}</span></div>

            <div style={{ "display": "flex", "alignItems": "baseline", "gap": "8px" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "40px", "fontWeight": "600", "letterSpacing": "-0.03em", "lineHeight": "1", "fontVariantNumeric": "tabular-nums" } as React.CSSProperties}>{renderText(vals.tr.count)}</span>
            <span style={{ "color": "var(--text-secondary)" } as React.CSSProperties}>{"/ 1,000 labeled events"}</span></div>

            <div style={{ "display": "flex", "gap": "3px" } as React.CSSProperties}>{(vals.tr.segs || []).map((g: any, index: number) => <React.Fragment key={g.id ?? index}><span style={{ "flex": "1", "height": "8px", "borderRadius": "2px", "background": g.bg, "animation": "symIn 300ms var(--ease-out) both", "animationDelay": g.delay } as React.CSSProperties}></span></React.Fragment>)}</div>

            <span style={{ "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(vals.tr.note)}</span>

            <div style={{ "display": "flex", "gap": "8px", "flexWrap": "wrap" } as React.CSSProperties}>
            <DS.Button variant={"primary"} onClick={vals.tr.train} disabled={vals.tr.trainDisabled}>{"Train isolation forest"}</DS.Button>

            <DS.Button variant={"secondary"} onClick={vals.tr.goReview}>{"Label more in Review & label"}</DS.Button>

            <DS.Button variant={"ghost"} onClick={vals.tr.exportDs}>{"Export dataset"}</DS.Button>
            </div>
            </div>

            <div style={{ "display": "flex", "alignItems": "baseline", "justifyContent": "space-between", "gap": "8px", "flexWrap": "wrap" } as React.CSSProperties}><h2 style={{ "margin": "0", "fontSize": "15px", "fontWeight": "600", "letterSpacing": "-0.01em" } as React.CSSProperties}>{"Model versions"}</h2>
            <span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Isolation forest · trained on this machine"}</span></div>

            <div style={{ "display": "grid", "gridTemplateColumns": "repeat(auto-fill,minmax(240px,1fr))", "gap": "16px" } as React.CSSProperties}>
                {(vals.tr.models || []).map((m: any, index: number) => <React.Fragment key={m.id ?? index}>
                <div style={{ "display": "flex", "flexDirection": "column", "gap": "10px", "padding": "18px 20px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "animation": "symIn 420ms var(--ease-out) both", "animationDelay": m.delay } as React.CSSProperties}>
                <div style={{ "display": "flex", "alignItems": "center", "gap": "8px" } as React.CSSProperties}><span style={{ "fontFamily": "var(--font-mono)", "fontWeight": "600" } as React.CSSProperties}>{renderText(m.tag)}</span>
                <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(m.date)}</span>
                <span style={{ "flex": "1" } as React.CSSProperties}></span>
                {!!(m.active) && <><span style={{ "height": "20px", "display": "inline-flex", "alignItems": "center", "padding": "0 7px", "borderRadius": "999px", "fontSize": "12px", "fontWeight": "500", "background": "var(--success-bg)", "color": "var(--success-text)", "boxShadow": "0 0 0 1px var(--success-border)" } as React.CSSProperties}>{"Active"}</span></>}</div>

                <div style={{ "display": "flex", "alignItems": "baseline", "gap": "6px" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "28px", "fontWeight": "600", "letterSpacing": "-0.03em", "lineHeight": "1" } as React.CSSProperties}>{renderText(m.rate)}</span>
                <span style={{ "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"anomaly rate"}</span></div>

                <div style={{ "display": "grid", "gridTemplateColumns": "auto 1fr", "gap": "4px 12px", "fontSize": "12.5px" } as React.CSSProperties}><span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Precision"}</span>
                <span style={{ "fontFamily": "var(--font-mono)" } as React.CSSProperties}>{renderText(m.prec)}</span>
                <span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Trained on"}</span>
                <span>{renderText(m.on)}</span></div>

                {!!(m.notActive) && <><DS.Button variant={"secondary"} size={"sm"} onClick={m.rollback}>{renderText(m.switchLabel)}</DS.Button></>}
                </div>
                </React.Fragment>)}
            </div>
            </div>
            </>}

            {!!(vals.isTerminal) && <>
            <div style={{ "flex": "1", "minHeight": "0", "display": "flex", "flexDirection": "column" } as React.CSSProperties}>
            <div style={{ "flex": "none", "display": "flex", "alignItems": "center", "gap": "12px", "flexWrap": "wrap", "padding": "24px 32px 16px", "boxShadow": "inset 0 -1px 0 var(--black-a8)", "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}>
            <div style={{ "flex": "1", "minWidth": "240px", "display": "flex", "flexDirection": "column", "gap": "4px" } as React.CSSProperties}><h1 style={{ "margin": "0", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em" } as React.CSSProperties}>{"Terminal"}</h1>
            <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "12.5px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"~/repos/symbiot · bash · watched"}</span></div>

            <span style={{ "display": "inline-flex", "alignItems": "center", "gap": "6px", "height": "24px", "padding": "0 10px", "borderRadius": "999px", "fontSize": "12px", "fontWeight": "500", "background": "var(--success-bg)", "color": "var(--success-text)", "boxShadow": "0 0 0 1px var(--success-border)" } as React.CSSProperties}><span style={{ "width": "12px", "height": "12px", "background": "currentColor", "mask": "url(/icons/lock.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            {"Secrets masked before write"}</span>
            </div>

            <div ref={vals.term.scrollRef} style={{ "flex": "1", "minHeight": "0", "overflowY": "auto", "padding": "20px 32px", "display": "flex", "flexDirection": "column", "gap": "14px" } as React.CSSProperties}>
                {(vals.term.blocks || []).map((b: any, index: number) => <React.Fragment key={b.id ?? index}>
                <div style={{ "flex": "none", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "overflow": "hidden", "animation": "symIn 300ms var(--ease-out) both" } as React.CSSProperties}>
                <div style={{ "display": "flex", "alignItems": "center", "gap": "10px", "padding": "8px 8px 8px 16px", "boxShadow": "inset 0 -1px 0 var(--gray-4)" } as React.CSSProperties}>
                <span style={{ "flex": "1", "minWidth": "0", "fontFamily": "var(--font-mono)", "fontSize": "13px", "fontWeight": "600", "whiteSpace": "nowrap", "overflow": "hidden", "textOverflow": "ellipsis" } as React.CSSProperties}><span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{"$ "}</span>
                {renderText(b.cmd)}</span>

                <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "11.5px", "color": "var(--text-tertiary)", "whiteSpace": "nowrap" } as React.CSSProperties}>{renderText(b.header)}</span>

                {!!(b.hasExit) && <><span style={{ "flex": "none", "height": "20px", "display": "inline-flex", "alignItems": "center", "padding": "0 7px", "borderRadius": "999px", "fontFamily": "var(--font-mono)", "fontSize": "11px", "fontWeight": "500", "background": b.exitC.bg, "color": b.exitC.fg, "boxShadow": "0 0 0 1px " + String(b.exitC.ring ?? '') + "" } as React.CSSProperties}>{renderText(b.exitText)}</span></>}

                <div style={{ "display": "flex", "gap": "2px" } as React.CSSProperties}>
                <button onClick={b.copy} aria-label={"Copy command"} title={"Copy command"} style={{ "width": "28px", "height": "28px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-tertiary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-41", "sym-pseudo-42"].filter(Boolean).join(' ')}><span style={{ "width": "13px", "height": "13px", "background": "currentColor", "mask": "url(/icons/copy.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>

                <button onClick={b.rerun} aria-label={"Run again"} title={"Run again"} style={{ "width": "28px", "height": "28px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-tertiary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-43", "sym-pseudo-44"].filter(Boolean).join(' ')}><span style={{ "width": "13px", "height": "13px", "background": "currentColor", "mask": "url(/icons/rotate-cw.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>

                <button onClick={b.explain} aria-label={"Explain"} title={"Explain"} style={{ "width": "28px", "height": "28px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-tertiary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-45", "sym-pseudo-46"].filter(Boolean).join(' ')}><span style={{ "width": "13px", "height": "13px", "background": "currentColor", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>
                </div>
                </div>

                    {!!(b.isTable) && <>
                    <div style={{ "padding": "10px 16px 12px", "overflowX": "auto" } as React.CSSProperties}><div style={{ "minWidth": "560px", "display": "flex", "flexDirection": "column", "gap": "3px", "fontFamily": "var(--font-mono)", "fontSize": "12px" } as React.CSSProperties}>
                    <div style={{ "display": "grid", "gridTemplateColumns": "110px 44px 64px 56px 110px minmax(0,1fr)", "gap": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}><span>{"permissions"}</span>
                    <span>{"links"}</span>
                    <span>{"owner"}</span>
                    <span style={{ "textAlign": "right" } as React.CSSProperties}>{"size"}</span>
                    <span>{"modified"}</span>
                    <span>{"name"}</span></div>

                        {(b.rows || []).map((r: any, index: number) => <React.Fragment key={r.id ?? index}><div style={{ "display": "grid", "gridTemplateColumns": "110px 44px 64px 56px 110px minmax(0,1fr)", "gap": "12px", "color": r.color } as React.CSSProperties}><span>{renderText(r.a)}</span>
                        <span>{renderText(r.b)}</span>
                        <span>{renderText(r.d)}</span>
                        <span style={{ "textAlign": "right" } as React.CSSProperties}>{renderText(r.e)}</span>
                        <span>{renderText(r.f)}</span>
                        <span>{renderText(r.g)}</span></div></React.Fragment>)}
                    </div></div>
                    </>}

                    {!!(b.isLines) && <>
                    <div style={{ "padding": "10px 16px 12px", "display": "flex", "flexDirection": "column", "gap": "3px", "fontFamily": "var(--font-mono)", "fontSize": "12px" } as React.CSSProperties}>
                        {(b.lines || []).map((l: any, index: number) => <React.Fragment key={l.id ?? index}><div style={{ "display": "flex", "alignItems": "center", "gap": "6px", "whiteSpace": "pre" } as React.CSSProperties}><span>{renderText(l.k)}</span>
                        {!!(l.plain) && <><span style={{ "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(l.v)}</span></>}
                            {!!(l.masked) && <><span style={{ "display": "inline-flex", "alignItems": "center", "gap": "6px", "height": "18px", "padding": "0 8px", "borderRadius": "4px", "background": "var(--gray-3)", "color": "var(--text-tertiary)", "fontSize": "11px" } as React.CSSProperties}><span style={{ "width": "11px", "height": "11px", "background": "currentColor", "mask": "url(/icons/eye-off.svg) center/contain no-repeat" } as React.CSSProperties}></span>
                            {"redacted"}</span></>}</div></React.Fragment>)}
                    </div>
                    </>}

                    {!!(b.isPlan) && <>
                    <div style={{ "padding": "12px 16px", "display": "flex", "alignItems": "center", "gap": "12px", "flexWrap": "wrap" } as React.CSSProperties}><span style={{ "width": "14px", "height": "14px", "flex": "none", "background": "var(--sym-brand)", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span>
                    <span style={{ "flex": "1", "minWidth": "220px", "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(b.planText)}</span>
                    <DS.Button variant={"secondary"} size={"sm"} onClick={b.openPlan}>{"Review plan"}</DS.Button></div>
                    </>}
                </div>
                </React.Fragment>)}
            </div>

            <div style={{ "flex": "none", "padding": "12px 32px 20px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "flexDirection": "column", "gap": "8px", "padding": "10px 12px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--shadow-popover)" } as React.CSSProperties}>
            <span style={{ "display": "flex", "alignItems": "center", "gap": "6px", "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}><span style={{ "width": "12px", "height": "12px", "background": "currentColor", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            {"Plain language becomes a plan you confirm · commands run as typed"}</span>

            <div style={{ "display": "flex", "alignItems": "center", "gap": "8px" } as React.CSSProperties}><span style={{ "fontFamily": "var(--font-mono)", "color": "var(--sym-brand)", "fontWeight": "600" } as React.CSSProperties}>{"❯"}</span>
            <input value={vals.term.q} onChange={vals.term.setQ} onKeyDown={vals.term.key} placeholder={"run a command — or just say what you want"} style={{ "flex": "1", "minWidth": "0", "height": "32px", "border": "0", "background": "transparent", "color": "var(--text-primary)", "fontFamily": "var(--font-mono)", "fontSize": "14px", "outline": "none" } as React.CSSProperties}/>
            <DS.Button variant={"primary"} size={"sm"} onClick={vals.term.run}>{"Run"}</DS.Button></div>
            </div>
            </div>
            </div>
            </>}

            {!!(vals.isDiff) && <>
            <div style={{ "padding": "28px 32px 120px", "display": "flex", "flexWrap": "wrap", "gap": "20px", "alignItems": "flex-start" } as React.CSSProperties}>
            <div style={{ "flex": "1 1 240px", "maxWidth": "300px", "display": "flex", "flexDirection": "column", "gap": "10px", "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}>
            <h1 style={{ "margin": "0", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em" } as React.CSSProperties}>{"Diff & checkpoints"}</h1>

            <p style={{ "margin": "0 0 6px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"Every config change is checkpointed. Restore any of them."}</p>

                {(vals.df.list || []).map((c: any, index: number) => <React.Fragment key={c.id ?? index}>
                <button onClick={c.pick} style={{ "display": "flex", "alignItems": "flex-start", "gap": "12px", "padding": "14px", "border": "0", "textAlign": "left", "font": "inherit", "color": "inherit", "cursor": "pointer", "borderRadius": "var(--sym-r)", "background": "var(--sym-panel)", "boxShadow": c.ring, "animation": "symIn 320ms var(--ease-out) both", "animationDelay": c.delay, "transition": "transform 160ms var(--ease-out),box-shadow 150ms ease" } as React.CSSProperties} className={["sym-pseudo-47"].filter(Boolean).join(' ')}>
                <span style={{ "width": "10px", "height": "10px", "marginTop": "4px", "flex": "none", "borderRadius": "999px", "background": c.dot, "boxShadow": "0 0 0 1.5px " + String(c.dotRing ?? '') + "", "transition": "background-color 250ms ease" } as React.CSSProperties}></span>

                <span style={{ "display": "flex", "flexDirection": "column", "gap": "3px", "minWidth": "0" } as React.CSSProperties}><span style={{ "fontWeight": "500" } as React.CSSProperties}>{renderText(c.title)}</span>
                <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "11.5px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(c.meta)}</span></span>
                </button>
                </React.Fragment>)}
            </div>

            <div style={{ "flex": "999 1 340px", "minWidth": "0", "display": "flex", "flexDirection": "column", "gap": "16px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "flexDirection": "column", "gap": "8px", "padding": "20px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "animation": "symIn 420ms var(--ease-out) 60ms both" } as React.CSSProperties}>
            <span style={{ "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"What this change does"}</span>

            <span style={{ "fontSize": "15px", "lineHeight": "1.5", "textWrap": "pretty" } as React.CSSProperties}>{renderText(vals.df.sel.desc)}</span>

            <span style={{ "display": "flex", "alignItems": "center", "gap": "6px", "fontSize": "12.5px", "color": "var(--text-secondary)" } as React.CSSProperties}><span style={{ "width": "13px", "height": "13px", "flex": "none", "background": "currentColor", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            {renderText(vals.df.sel.by)}</span>
            </div>

            <div style={{ "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "overflow": "hidden", "animation": "symIn 420ms var(--ease-out) 100ms both" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "gap": "10px", "padding": "10px 16px", "boxShadow": "inset 0 -1px 0 var(--gray-4)", "fontFamily": "var(--font-mono)", "fontSize": "12px" } as React.CSSProperties}><span style={{ "flex": "1", "minWidth": "0", "overflow": "hidden", "textOverflow": "ellipsis", "whiteSpace": "nowrap" } as React.CSSProperties}>{renderText(vals.df.sel.file)}</span>
            <span style={{ "color": "var(--success-text)" } as React.CSSProperties}>{renderText(vals.df.add)}</span>
            <span style={{ "color": "var(--error-text)" } as React.CSSProperties}>{renderText(vals.df.del)}</span></div>

            <div style={{ "overflowX": "auto", "padding": "6px 0" } as React.CSSProperties}>
                {(vals.df.lines || []).map((l: any, index: number) => <React.Fragment key={l.id ?? index}>
                <div style={{ "display": "grid", "gridTemplateColumns": "40px 40px 20px minmax(0,1fr)", "minWidth": "520px", "fontFamily": "var(--font-mono)", "fontSize": "12px", "lineHeight": "22px", "background": l.bg } as React.CSSProperties}><span style={{ "textAlign": "right", "paddingRight": "8px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(l.a)}</span>
                <span style={{ "textAlign": "right", "paddingRight": "8px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(l.b)}</span>
                <span style={{ "color": l.fg } as React.CSSProperties}>{renderText(l.sign)}</span>
                <span style={{ "whiteSpace": "pre", "paddingRight": "16px" } as React.CSSProperties}>{renderText(l.text)}</span></div>
                </React.Fragment>)}
            </div>
            </div>

            <div style={{ "display": "flex", "alignItems": "center", "gap": "12px", "flexWrap": "wrap" } as React.CSSProperties}>
            {!!(vals.df.notCurrent) && <><DS.HoldToConfirm onConfirm={vals.df.restore} confirm-label={"Restoring checkpoint"} duration={1200}>{"Hold to restore this checkpoint"}</DS.HoldToConfirm></>}

                {!!(vals.df.isCurrent) && <><span style={{ "display": "inline-flex", "alignItems": "center", "gap": "6px", "height": "24px", "padding": "0 10px", "borderRadius": "999px", "fontSize": "12px", "fontWeight": "500", "background": "var(--success-bg)", "color": "var(--success-text)", "boxShadow": "0 0 0 1px var(--success-border)" } as React.CSSProperties}><span style={{ "width": "12px", "height": "12px", "background": "currentColor", "mask": "url(/icons/circle-check.svg) center/contain no-repeat" } as React.CSSProperties}></span>
                {"Current config"}</span></>}

            <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Restoring saves a new checkpoint — nothing is lost."}</span>
            </div>
            </div>
            </div>
            </>}

            {!!(vals.isCanvas) && <>
            <div style={{ "flex": "1", "minHeight": "0", "padding": "28px 32px 24px", "display": "flex", "flexDirection": "column", "gap": "14px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "flex-start", "gap": "24px", "flexWrap": "wrap", "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}>
            <div style={{ "flex": "1", "minWidth": "280px" } as React.CSSProperties}><h1 style={{ "margin": "0 0 6px", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em" } as React.CSSProperties}>{"Canvas"}</h1>
            <p style={{ "margin": "0", "color": "var(--text-secondary)", "maxWidth": "520px", "textWrap": "pretty" } as React.CSSProperties}>{"Wire sources to sinks to see what your app can reach."}</p></div>

            <div style={{ "display": "flex", "gap": "28px" } as React.CSSProperties}>
            <div style={{ "display": "flex", "flexDirection": "column", "alignItems": "flex-end" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "22px", "fontWeight": "600", "fontVariantNumeric": "tabular-nums" } as React.CSSProperties}>{renderText(vals.cvs.nodeCount)}</span>
            <span style={{ "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"nodes"}</span></div>

            <div style={{ "display": "flex", "flexDirection": "column", "alignItems": "flex-end" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-num)", "fontSize": "22px", "fontWeight": "600", "fontVariantNumeric": "tabular-nums" } as React.CSSProperties}>{renderText(vals.cvs.edgeCount)}</span>
            <span style={{ "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{"connections"}</span></div>
            </div>
            </div>

            <div style={{ "display": "flex", "alignItems": "center", "gap": "8px", "flexWrap": "wrap", "padding": "8px 10px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "animation": "symIn 420ms var(--ease-out) 40ms both" } as React.CSSProperties}>
            <span style={{ "fontWeight": "500", "padding": "0 6px" } as React.CSSProperties}>{"Add component"}</span>

                {(vals.cvs.palette || []).map((p: any, index: number) => <React.Fragment key={p.id ?? index}>
                <button onClick={p.add} disabled={p.added} style={{ "display": "inline-flex", "alignItems": "center", "gap": "6px", "height": "28px", "padding": "0 10px", "border": "0", "borderRadius": "999px", "background": "var(--sym-panel)", "boxShadow": "0 0 0 1px var(--black-a8)", "color": "var(--text-primary)", "font": "inherit", "fontSize": "12.5px", "cursor": "pointer", "opacity": p.op, "transition": "transform 160ms var(--ease-out),opacity 200ms ease" } as React.CSSProperties} className={["sym-pseudo-48", "sym-pseudo-49"].filter(Boolean).join(' ')}><span style={{ "width": "13px", "height": "13px", "flex": "none", "background": "currentColor", "maskImage": p.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>
                {renderText(p.label)}</button>
                </React.Fragment>)}
            </div>

            <div ref={vals.cnv.ref} data-vp={"canvas"} onPointerDown={vals.vpDown} onPointerMove={vals.vpMove} onPointerUp={vals.vpUp} onPointerCancel={vals.vpUp} style={{ "flex": "1", "minHeight": "400px", "position": "relative", "background": "var(--sym-panel)", "backgroundImage": "radial-gradient(var(--gray-5) 1px,transparent 1px)", "backgroundSize": "20px 20px", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "overflow": "hidden", "cursor": vals.vpCursor, "touchAction": "none", "userSelect": "none", "animation": "symIn 420ms var(--ease-out) 80ms both" } as React.CSSProperties}>
            <div data-novp={""} style={{ "position": "absolute", "left": "12px", "right": "12px", "bottom": "12px", "zIndex": "2", "display": "flex", "alignItems": "center", "gap": "8px", "flexWrap": "wrap", "pointerEvents": "none" } as React.CSSProperties}>
            <span style={{ "padding": "6px 10px", "borderRadius": "999px", "background": "var(--sym-panel)", "boxShadow": "var(--shadow-sm)", "fontSize": "12px", "color": "var(--text-secondary)", "pointerEvents": "auto" } as React.CSSProperties}>{"Scroll to zoom · drag empty space to pan · drag a node's port onto another to connect"}</span>

            <span style={{ "flex": "1" } as React.CSSProperties}></span>

            <div style={{ "display": "flex", "alignItems": "center", "padding": "2px", "borderRadius": "8px", "background": "var(--sym-panel)", "boxShadow": "var(--shadow-sm)", "pointerEvents": "auto" } as React.CSSProperties}>
            <button onClick={vals.cnv.zout} aria-label={"Zoom out"} style={{ "width": "28px", "height": "28px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-50", "sym-pseudo-51"].filter(Boolean).join(' ')}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/minus.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>

            <span style={{ "width": "44px", "textAlign": "center", "fontFamily": "var(--font-mono)", "fontSize": "11.5px", "color": "var(--text-secondary)", "fontVariantNumeric": "tabular-nums" } as React.CSSProperties}>{renderText(vals.cnv.pct)}</span>

            <button onClick={vals.cnv.zin} aria-label={"Zoom in"} style={{ "width": "28px", "height": "28px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-52", "sym-pseudo-53"].filter(Boolean).join(' ')}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/plus.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>

            <span style={{ "width": "1px", "height": "16px", "background": "var(--black-a8)", "margin": "0 2px" } as React.CSSProperties}></span>

            <button onClick={vals.cnv.reset} style={{ "display": "flex", "alignItems": "center", "gap": "6px", "height": "28px", "padding": "0 10px", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-primary)", "font": "inherit", "fontSize": "12.5px", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-54", "sym-pseudo-55"].filter(Boolean).join(' ')}><span style={{ "width": "13px", "height": "13px", "background": "currentColor", "mask": "url(/icons/rotate-ccw.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            {"Reset layout"}</button>
            </div>
            </div>

                {!!(vals.cvs.hasSel) && <>
                <div data-novp={""} style={{ "position": "absolute", "top": "12px", "right": "12px", "zIndex": "3", "width": "280px", "maxWidth": "calc(100% - 24px)", "padding": "14px", "borderRadius": "10px", "background": "var(--sym-panel)", "boxShadow": "var(--shadow-popover)", "display": "flex", "flexDirection": "column", "gap": "10px", "transformOrigin": "top right", "animation": "symIn 200ms var(--ease-out) both", "cursor": "default" } as React.CSSProperties}>
                <div style={{ "display": "flex", "alignItems": "center", "gap": "8px" } as React.CSSProperties}><span style={{ "width": "15px", "height": "15px", "flex": "none", "background": "currentColor", "maskImage": vals.cvs.sel.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>
                <span style={{ "flex": "1", "fontWeight": "600" } as React.CSSProperties}>{renderText(vals.cvs.sel.name)}</span>
                <button onClick={vals.cvs.closeSel} aria-label={"Close"} style={{ "width": "24px", "height": "24px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer" } as React.CSSProperties} className={["sym-pseudo-56"].filter(Boolean).join(' ')}><span style={{ "width": "13px", "height": "13px", "background": "currentColor", "mask": "url(/icons/x.svg) center/contain no-repeat" } as React.CSSProperties}></span></button></div>

                <span style={{ "fontSize": "12.5px", "color": "var(--text-secondary)", "textWrap": "pretty" } as React.CSSProperties}>{renderText(vals.cvs.sel.desc)}</span>

                <div style={{ "display": "grid", "gridTemplateColumns": "auto minmax(0,1fr)", "gap": "5px 12px", "fontSize": "12.5px" } as React.CSSProperties}>{(vals.cvs.sel.rows || []).map((r: any, index: number) => <React.Fragment key={r.id ?? index}><span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(r.k)}</span>
                    <span style={{ "fontFamily": r.font, "wordBreak": "break-word" } as React.CSSProperties}>{renderText(r.v)}</span></React.Fragment>)}</div>

                <DS.Button variant={"secondary"} size={"sm"} onClick={vals.cvs.askSel}><span style={{ "width": "14px", "height": "14px", "flex": "none", "background": "currentColor", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span>
                {"What can this reach?"}</DS.Button>
                </div>
                </>}

            <div style={{ "position": "absolute", "left": "0", "top": "0", "width": "1080px", "height": "440px", "transformOrigin": "0 0", "transform": vals.cnv.tf, "transition": vals.cnv.trans } as React.CSSProperties}>
            <svg width={"1080"} height={"440"} style={{ "position": "absolute", "inset": "0", "overflow": "visible" } as React.CSSProperties}>
            {(vals.cvs.edges || []).map((e: any, index: number) => <React.Fragment key={e.id ?? index}><path d={e.d} fill={"none"} stroke={e.color} strokeWidth={"1.5"} strokeDasharray={e.dash} style={{ "animation": e.anim } as React.CSSProperties}></path></React.Fragment>)}

            {!!(vals.cvs.hasTemp) && <><path d={vals.cvs.tempD} fill={"none"} stroke={"var(--gray-12)"} strokeWidth={"1.5"} strokeDasharray={"4 4"}></path></>}
            </svg>

                {(vals.cvs.nodes || []).map((n: any, index: number) => <React.Fragment key={n.id ?? index}>
                <div data-node={n.id} style={{ "position": "absolute", "left": "" + String(n.x ?? '') + "px", "top": "" + String(n.y ?? '') + "px", "width": "160px", "height": "50px", "display": "flex", "flexDirection": "column", "justifyContent": "center", "gap": "2px", "padding": "0 14px", "borderRadius": "8px", "background": "var(--sym-panel)", "boxShadow": n.ring, "cursor": "inherit", "animation": "symIn 360ms var(--ease-out) both", "animationDelay": n.delay } as React.CSSProperties}>
                <span style={{ "display": "flex", "alignItems": "center", "gap": "7px", "fontWeight": "500", "fontSize": "12.5px" } as React.CSSProperties}><span style={{ "width": "6px", "height": "6px", "borderRadius": "999px", "background": "var(--sym-brand)" } as React.CSSProperties}></span>
                {renderText(n.name)}</span>

                <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "10.5px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(n.tags)}</span>

                <span style={{ "position": "absolute", "left": "-5px", "top": "20px", "width": "10px", "height": "10px", "borderRadius": "999px", "background": "var(--gray-6)", "boxShadow": "0 0 0 2px var(--sym-panel)" } as React.CSSProperties}></span>

                <span data-port={n.id} title={"Drag to connect"} style={{ "position": "absolute", "right": "-7px", "top": "18px", "width": "14px", "height": "14px", "borderRadius": "999px", "background": "var(--sym-panel)", "boxShadow": "0 0 0 1.5px " + String(n.portRing ?? '') + "", "cursor": "crosshair", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-57"].filter(Boolean).join(' ')}></span>
                </div>
                </React.Fragment>)}
            </div>
            </div>

            <div style={{ "flex": "none", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "overflow": "hidden" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "gap": "10px", "padding": "0 8px 0 4px", "height": "42px" } as React.CSSProperties}>
            <button onClick={vals.cvs.toggleStrip} style={{ "display": "flex", "alignItems": "center", "gap": "10px", "height": "34px", "padding": "0 10px", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-primary)", "font": "inherit", "cursor": "pointer" } as React.CSSProperties} className={["sym-pseudo-58"].filter(Boolean).join(' ')}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "maskImage": vals.cvs.stripIcon, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>
            <span style={{ "fontWeight": "500" } as React.CSSProperties}>{"Event stream"}</span>
            <span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{"— saved locally, redacted first"}</span></button>

            <span style={{ "flex": "1" } as React.CSSProperties}></span>

            <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "11.5px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"12,413 events today"}</span>

            <DS.Button variant={"ghost"} size={"sm"} onClick={vals.cvs.goEvents}>{"Open Event stream"}</DS.Button>
            </div>

                {!!(vals.cvs.stripOpen) && <>
                <div style={{ "boxShadow": "inset 0 1px 0 var(--gray-4)" } as React.CSSProperties}>
                    {(vals.cvs.strip || []).map((r: any, index: number) => <React.Fragment key={r.id ?? index}>
                    <div style={{ "display": "grid", "gridTemplateColumns": "76px 110px 100px minmax(0,1fr)", "gap": "14px", "alignItems": "center", "padding": "0 16px", "height": "36px", "boxShadow": "inset 0 -1px 0 var(--gray-3)", "animation": "symIn 220ms var(--ease-out) both" } as React.CSSProperties}><span style={{ "fontFamily": "var(--font-mono)", "fontSize": "12px", "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(r.time)}</span>
                    <span style={{ "display": "flex", "alignItems": "center", "gap": "7px" } as React.CSSProperties}><span style={{ "width": "13px", "height": "13px", "flex": "none", "background": "currentColor", "opacity": ".7", "maskImage": r.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>
                    {renderText(r.type)}</span>
                    <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "12px" } as React.CSSProperties}>{renderText(r.prog)}</span>
                    <span style={{ "whiteSpace": "nowrap", "overflow": "hidden", "textOverflow": "ellipsis" } as React.CSSProperties}>{renderText(r.what)}</span></div>
                    </React.Fragment>)}
                </div>
                </>}
            </div>
            </div>
            </>}

            {!!(vals.isAlert) && <>
            <div style={{ "padding": "20px 32px 120px", "display": "flex", "flexDirection": "column", "gap": "18px", "width": "100%", "maxWidth": "920px" } as React.CSSProperties}>
            <div style={{ "display": "flex" } as React.CSSProperties}><DS.Button variant={"ghost"} size={"sm"} onClick={vals.al.back}><span style={{ "width": "14px", "height": "14px", "flex": "none", "background": "currentColor", "mask": "url(/icons/arrow-left.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            {"Alert inbox"}</DS.Button></div>

            <div style={{ "display": "flex", "flexDirection": "column", "gap": "10px", "animation": "symIn 360ms var(--ease-out) both" } as React.CSSProperties}>
            <div style={{ "display": "flex", "alignItems": "center", "gap": "8px", "flexWrap": "wrap" } as React.CSSProperties}>
            <span style={{ "display": "inline-flex", "alignItems": "center", "gap": "5px", "height": "22px", "padding": "0 8px", "borderRadius": "999px", "fontSize": "12px", "fontWeight": "500", "background": vals.al.c.bg, "color": vals.al.c.fg, "boxShadow": "0 0 0 1px " + String(vals.al.c.ring ?? '') + "" } as React.CSSProperties}><span style={{ "width": "12px", "height": "12px", "background": "currentColor", "maskImage": vals.al.sevMask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>
            {renderText(vals.al.sev)}</span>

            {!!(vals.al.hasMitre) && <><span style={{ "height": "22px", "display": "inline-flex", "alignItems": "center", "padding": "0 8px", "borderRadius": "4px", "background": "var(--gray-3)", "fontFamily": "var(--font-mono)", "fontSize": "11.5px" } as React.CSSProperties}>{renderText(vals.al.mitre)}</span></>}

            <span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(vals.al.meta)}</span>
            </div>

            <h1 style={{ "margin": "0", "fontSize": "var(--sym-title)", "fontWeight": "600", "letterSpacing": "-0.02em", "textWrap": "pretty" } as React.CSSProperties}>{renderText(vals.al.title)}</h1>

            <p style={{ "margin": "0", "color": "var(--text-secondary)", "maxWidth": "680px", "lineHeight": "1.55", "textWrap": "pretty" } as React.CSSProperties}>{renderText(vals.al.summary)}</p>
            </div>

                {!!(vals.al.isResolved) && <><div style={{ "display": "flex", "alignItems": "center", "gap": "10px", "padding": "10px 14px", "borderRadius": "8px", "background": "var(--success-bg)", "color": "var(--success-text)", "boxShadow": "0 0 0 1px var(--success-border)", "animation": "symIn 300ms var(--ease-out) both" } as React.CSSProperties}><span style={{ "width": "16px", "height": "16px", "background": "currentColor", "mask": "url(/icons/circle-check.svg) center/contain no-repeat" } as React.CSSProperties}></span>
                <span style={{ "fontWeight": "500" } as React.CSSProperties}>{"Alert status updated by the Agent."}</span></div></>}

            <div style={{ "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "overflow": "hidden", "animation": "symIn 420ms var(--ease-out) 80ms both" } as React.CSSProperties}>
            <div style={{ "padding": "12px 16px", "boxShadow": "inset 0 -1px 0 var(--gray-4)", "fontWeight": "600" } as React.CSSProperties}>{"Evidence"}</div>

                {(vals.al.ev || []).map((r: any, index: number) => <React.Fragment key={r.id ?? index}>
                <div style={{ "display": "grid", "gridTemplateColumns": "120px minmax(0,1fr) auto", "gap": "16px", "alignItems": "center", "padding": "6px 8px 6px 16px", "minHeight": "44px", "boxShadow": "inset 0 -1px 0 var(--gray-4)" } as React.CSSProperties}>
                <span style={{ "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(r.k)}</span>

                <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "12.5px", "wordBreak": "break-word" } as React.CSSProperties}>{renderText(r.v)}</span>

                <span style={{ "display": "flex" } as React.CSSProperties}>{!!(r.hasGo) && <><DS.Button variant={"ghost"} size={"sm"} onClick={r.go}>{renderText(r.goLabel)}</DS.Button></>}</span>
                </div>
                </React.Fragment>)}
            </div>

            <div style={{ "display": "flex", "flexDirection": "column", "gap": "14px", "padding": "20px", "background": "var(--sym-panel)", "borderRadius": "var(--sym-r)", "boxShadow": "var(--sym-shadow)", "animation": "symIn 420ms var(--ease-out) 120ms both" } as React.CSSProperties}>
            <div style={{ "display": "flex", "flexDirection": "column", "gap": "4px" } as React.CSSProperties}><span style={{ "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Suggested plan"}</span>
            <span style={{ "fontSize": "16px", "fontWeight": "600", "letterSpacing": "-0.01em" } as React.CSSProperties}>{renderText(vals.al.goal)}</span>
            <span style={{ "display": "flex", "alignItems": "center", "gap": "6px", "fontSize": "12.5px", "color": "var(--text-secondary)" } as React.CSSProperties}><span style={{ "width": "13px", "height": "13px", "flex": "none", "background": "currentColor", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span>
            {"Suggested by the detector · the Agent computes the plan and confirmation gates"}</span></div>

                {(vals.al.steps || []).map((st: any, index: number) => <React.Fragment key={st.id ?? index}>
                <div style={{ "display": "flex", "gap": "12px", "alignItems": "flex-start" } as React.CSSProperties}><span style={{ "width": "22px", "height": "22px", "flex": "none", "display": "grid", "placeItems": "center", "borderRadius": "999px", "boxShadow": "0 0 0 1px var(--black-a8)", "fontSize": "11.5px", "fontWeight": "600" } as React.CSSProperties}>{renderText(st.n)}</span>
                <div style={{ "flex": "1", "minWidth": "0", "display": "flex", "flexDirection": "column", "gap": "6px" } as React.CSSProperties}><span style={{ "fontWeight": "500" } as React.CSSProperties}>{renderText(st.title)}</span>
                <code style={{ "display": "block", "padding": "8px 10px", "borderRadius": "6px", "background": "var(--gray-2)", "boxShadow": "0 0 0 1px var(--black-a8)", "fontSize": "12px", "color": "var(--text-secondary)", "whiteSpace": "pre-wrap", "wordBreak": "break-all" } as React.CSSProperties}>{"$ "}{renderText(st.cmd)}</code></div></div>
                </React.Fragment>)}

                {!!(vals.al.isOpen) && <>
                <div style={{ "display": "flex", "gap": "8px", "flexWrap": "wrap", "paddingTop": "14px", "boxShadow": "inset 0 1px 0 var(--gray-4)" } as React.CSSProperties}>
                <DS.Button variant={"primary"} disabled={!vals.al.hasActions} onClick={vals.al.approve}>{"Review & approve"}</DS.Button>

                <DS.Button variant={"secondary"} onClick={vals.al.explain}><span style={{ "width": "14px", "height": "14px", "flex": "none", "background": "currentColor", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span>
                {"Explain"}</DS.Button>

                <DS.Button variant="secondary" onClick={vals.al.ack}>Acknowledge</DS.Button><DS.Button variant="secondary" onClick={vals.al.resolve}>Resolve</DS.Button><DS.Button variant={"ghost"} onClick={vals.al.dismiss}>{"Dismiss as normal"}</DS.Button>
                </div>
                </>}
            </div>
            </div>
            </>}
        </div>
        </>}
    {vals.isSettings && vals.settingsPanel}
    </main>
    </div>

    <footer style={{ "height": "34px", "flex": "none", "display": "flex", "alignItems": "center", "gap": "12px", "padding": "0 10px 0 14px", "fontFamily": "var(--font-mono)", "fontSize": "11px", "color": "var(--text-secondary)", "boxShadow": "inset 0 1px 0 var(--sym-side-line)", "background": "var(--sym-bg)" } as React.CSSProperties}>
    <span style={{ "display": "inline-flex", "alignItems": "center", "gap": "7px", "height": "20px", "padding": "0 8px", "borderRadius": "999px", "background": vals.cap.c.bg, "color": vals.cap.c.fg, "boxShadow": "0 0 0 1px " + String(vals.cap.c.ring ?? '') + "", "textTransform": "uppercase", "letterSpacing": ".06em" } as React.CSSProperties}>
    <span style={{ "position": "relative", "width": "6px", "height": "6px" } as React.CSSProperties}><span style={{ "position": "absolute", "inset": "0", "borderRadius": "999px", "background": "currentColor" } as React.CSSProperties}></span>
    <span style={{ "position": "absolute", "inset": "0", "borderRadius": "999px", "background": "currentColor", "animation": vals.cap.ping } as React.CSSProperties}></span></span>
    {renderText(vals.cap.label)}{"\n  "}</span>

    <span style={{ "fontVariantNumeric": "tabular-nums" } as React.CSSProperties}>{renderText(vals.cap.metrics)}</span>

    <span style={{ "flex": "1", "display": "flex", "justifyContent": "center", "minWidth": "0" } as React.CSSProperties}><span style={{ "display": "flex", "alignItems": "center", "gap": "6px", "minWidth": "0", "maxWidth": "100%", "whiteSpace": "nowrap", "overflow": "hidden", "textOverflow": "ellipsis" } as React.CSSProperties}><span style={{ "width": "11px", "height": "11px", "flex": "none", "background": "var(--sym-brand)", "mask": "url(/icons/lock.svg) center/contain no-repeat" } as React.CSSProperties}></span>
    <span style={{ "minWidth": "0", "overflow": "hidden", "textOverflow": "ellipsis" } as React.CSSProperties}>{vals.assistantPrivacyLabel}</span></span></span>

    <button onClick={vals.toggleTheme} style={{ "display": "inline-flex", "alignItems": "center", "gap": "6px", "height": "24px", "padding": "0 8px", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "inherit", "font": "inherit", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-59", "sym-pseudo-60"].filter(Boolean).join(' ')}><span style={{ "width": "12px", "height": "12px", "background": "currentColor", "maskImage": vals.themeMask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>
    {renderText(vals.themeLabel)}</button>

    <div style={{ "position": "relative", "display": "flex", "padding": "2px", "borderRadius": "999px", "background": "var(--gray-3)", "fontFamily": "var(--font-sans)", "fontSize": "11.5px", "fontWeight": "500" } as React.CSSProperties}>
    <span style={{ "position": "absolute", "top": "2px", "left": "2px", "width": "52px", "height": "20px", "borderRadius": "999px", "background": "var(--gray-12)", "transform": vals.modeX, "transition": "transform 250ms var(--ease-in-out)" } as React.CSSProperties}></span>

    <button onClick={vals.setSimple} style={{ "position": "relative", "width": "52px", "height": "20px", "border": "0", "background": "transparent", "font": "inherit", "cursor": "pointer", "color": vals.simpleColor, "transition": "color 250ms ease" } as React.CSSProperties}>{"Simple"}</button>

    <button onClick={vals.setPro} style={{ "position": "relative", "width": "52px", "height": "20px", "border": "0", "background": "transparent", "font": "inherit", "cursor": "pointer", "color": vals.proColor, "transition": "color 250ms ease" } as React.CSSProperties}>{"Pro"}</button>
    </div>

    <div data-pop={""} style={{ "position": "relative" } as React.CSSProperties}>
    <button onClick={vals.toggleDemo} style={{ "display": "inline-flex", "alignItems": "center", "gap": "6px", "height": "24px", "padding": "0 8px", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "inherit", "font": "inherit", "cursor": "pointer" } as React.CSSProperties} className={["sym-pseudo-61"].filter(Boolean).join(' ')}><span style={{ "width": "12px", "height": "12px", "background": "currentColor", "mask": "url(/icons/flask-conical.svg) center/contain no-repeat" } as React.CSSProperties}></span>
    {"State: "}{renderText(vals.demoLabel)}</button>

    <div data-side={"top"} data-align={"end"} data-open={vals.demoOpenAttr} style={{ "fontFamily": "var(--font-sans)" } as React.CSSProperties} className={["ek-popover"].filter(Boolean).join(' ')}>
        {(vals.demos || []).map((d: any, index: number) => <React.Fragment key={d.id ?? index}><button onClick={d.pick} className={["ek-menu-item"].filter(Boolean).join(' ')}><span>{renderText(d.label)}</span>
        <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(d.mark)}</span></button></React.Fragment>)}
    </div>
    </div>
    </footer>

    <div data-pop={""} style={{ "position": "absolute", "top": "52px", "right": "12px", "zIndex": "80", "width": "" + String(vals.askW ?? '') + "px", "maxWidth": "calc(100% - 24px)", "height": "min(560px,calc(100% - 100px))", "display": "flex", "flexDirection": "column", "borderRadius": "12px", "background": "var(--sym-panel)", "boxShadow": "var(--shadow-popover)", "transformOrigin": "top right", "opacity": vals.askO, "transform": vals.askT, "pointerEvents": vals.askPE, "transition": "opacity 200ms var(--ease-out),transform 200ms var(--ease-out),width 250ms var(--ease-in-out)" } as React.CSSProperties}>
    <div style={{ "display": "flex", "alignItems": "center", "gap": "4px", "padding": "8px 8px 0 12px", "boxShadow": "inset 0 -1px 0 var(--gray-4)" } as React.CSSProperties}>
    <button onClick={vals.askTabNeeds} style={{ "display": "flex", "alignItems": "center", "gap": "6px", "height": "36px", "padding": "0 8px", "border": "0", "background": "transparent", "font": "inherit", "fontWeight": "500", "cursor": "pointer", "color": vals.askNeedsColor, "boxShadow": vals.askNeedsLine } as React.CSSProperties}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/bell.svg) center/contain no-repeat" } as React.CSSProperties}></span>
    {"Needs you"}
    <span style={{ "fontSize": "11px", "color": "var(--error-text)" } as React.CSSProperties}>{renderText(vals.needCount)}</span></button>

    <button onClick={vals.askTabAsst} style={{ "display": "flex", "alignItems": "center", "gap": "6px", "height": "36px", "padding": "0 8px", "border": "0", "background": "transparent", "font": "inherit", "fontWeight": "500", "cursor": "pointer", "color": vals.askAsstColor, "boxShadow": vals.askAsstLine } as React.CSSProperties}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span>
    {"Assistant"}</button>

    <span style={{ "flex": "1" } as React.CSSProperties}></span>

    <button onClick={vals.toggleWide} aria-label={"Expand"} style={{ "width": "28px", "height": "28px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer" } as React.CSSProperties} className={["sym-pseudo-62"].filter(Boolean).join(' ')}><span style={{ "width": "13px", "height": "13px", "background": "currentColor", "mask": "url(/icons/maximize-2.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>

    <button onClick={vals.closeAsk} aria-label={"Close"} style={{ "width": "28px", "height": "28px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-secondary)", "cursor": "pointer" } as React.CSSProperties} className={["sym-pseudo-63"].filter(Boolean).join(' ')}><span style={{ "width": "14px", "height": "14px", "background": "currentColor", "mask": "url(/icons/x.svg) center/contain no-repeat" } as React.CSSProperties}></span></button>
    </div>

        {!!(vals.askIsNeeds) && <>
        <div style={{ "flex": "1", "overflowY": "auto", "padding": "8px" } as React.CSSProperties}>
            {(vals.needs || []).map((q: any, index: number) => <React.Fragment key={q.id ?? index}>
            <button onClick={q.open} style={{ "width": "100%", "display": "flex", "gap": "10px", "alignItems": "flex-start", "padding": "10px", "border": "0", "borderRadius": "8px", "background": "transparent", "textAlign": "left", "font": "inherit", "color": "inherit", "cursor": "pointer" } as React.CSSProperties} className={["sym-pseudo-64"].filter(Boolean).join(' ')}>
            <span style={{ "width": "8px", "height": "8px", "marginTop": "5px", "borderRadius": "999px", "flex": "none", "background": q.c.fg } as React.CSSProperties}></span>

            <span style={{ "display": "flex", "flexDirection": "column", "gap": "2px", "minWidth": "0" } as React.CSSProperties}><span style={{ "fontWeight": "500" } as React.CSSProperties}>{renderText(q.title)}</span>
            <span style={{ "fontFamily": "var(--font-mono)", "fontSize": "11.5px", "color": "var(--text-secondary)" } as React.CSSProperties}>{renderText(q.detail)}</span></span>
            </button>
            </React.Fragment>)}

        {!!(vals.noNeeds) && <><div style={{ "padding": "24px", "textAlign": "center", "color": "var(--text-secondary)" } as React.CSSProperties}>{"Nothing needs you."}</div></>}
        </div>
        </>}

        {!!(vals.askIsAsst) && <>
        <div style={{ "padding": "14px 16px 10px", "display": "flex", "flexDirection": "column", "gap": "10px", "boxShadow": "inset 0 -1px 0 var(--gray-4)" } as React.CSSProperties}>
        <div style={{ "display": "flex", "alignItems": "center", "justifyContent": "space-between", "gap": "8px" } as React.CSSProperties}><span style={{ "fontWeight": "600", "fontSize": "14px" } as React.CSSProperties}>{"Symbiot Assistant"}</span>{vals.aiBusy && <DS.Button size="sm" variant="secondary" onClick={vals.stopAI}>Stop waiting</DS.Button>}
        <span style={{ "fontSize": "11.5px", "color": "var(--text-secondary)", "padding": "2px 8px", "borderRadius": "999px", "boxShadow": "0 0 0 1px var(--black-a8)" } as React.CSSProperties}>{"Copilot · suggests only"}</span></div>

        <div style={{ "display": "flex", "gap": "6px", "flexWrap": "wrap", "fontFamily": "var(--font-mono)", "fontSize": "11px" } as React.CSSProperties}>
        <span style={{ "display": "inline-flex", "alignItems": "center", "gap": "5px", "height": "22px", "padding": "0 8px", "borderRadius": "999px", "background": "var(--gray-3)", "color": "var(--text-primary)" } as React.CSSProperties}><span style={{ "width": "10px", "height": "10px", "background": "var(--sym-brand)", "mask": "url(/icons/lock.svg) center/contain no-repeat" } as React.CSSProperties}></span>
        {vals.assistantModelLabel}</span>

            {(vals.ctxChips || []).map((c: any, index: number) => <React.Fragment key={c.id ?? index}>
            <span style={{ "display": "inline-flex", "alignItems": "center", "gap": "5px", "height": "22px", "padding": "0 3px 0 8px", "borderRadius": "999px", "boxShadow": "0 0 0 1px var(--black-a8)", "animation": "symIn 200ms var(--ease-out) both" } as React.CSSProperties}><span style={{ "width": "11px", "height": "11px", "flex": "none", "background": "currentColor", "opacity": ".6", "maskImage": c.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>
            {renderText(c.label)}
            <button onClick={c.remove} aria-label={"Remove context"} style={{ "width": "16px", "height": "16px", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "999px", "background": "transparent", "color": "var(--text-tertiary)", "cursor": "pointer" } as React.CSSProperties} className={["sym-pseudo-65"].filter(Boolean).join(' ')}><span style={{ "width": "10px", "height": "10px", "background": "currentColor", "mask": "url(/icons/x.svg) center/contain no-repeat" } as React.CSSProperties}></span></button></span>
            </React.Fragment>)}

        <div data-ctx={""} style={{ "position": "relative" } as React.CSSProperties}>
        <button onClick={vals.toggleCtxMenu} style={{ "display": "inline-flex", "alignItems": "center", "gap": "4px", "height": "22px", "padding": "0 8px", "border": "0", "borderRadius": "999px", "background": "transparent", "boxShadow": "inset 0 0 0 1px var(--gray-6)", "color": "var(--text-secondary)", "font": "inherit", "cursor": "pointer", "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-66", "sym-pseudo-67"].filter(Boolean).join(' ')}><span style={{ "width": "10px", "height": "10px", "background": "currentColor", "mask": "url(/icons/plus.svg) center/contain no-repeat" } as React.CSSProperties}></span>
        {"Add context"}</button>

        <div data-side={"bottom"} data-align={"start"} data-open={vals.ctxMenuOpenAttr} style={{ "fontFamily": "var(--font-sans)", "minWidth": "250px", "maxHeight": "260px", "overflowY": "auto", "zIndex": "5" } as React.CSSProperties} className={["ek-popover"].filter(Boolean).join(' ')}>
            {(vals.ctxOptions || []).map((o: any, index: number) => <React.Fragment key={o.id ?? index}><button onClick={o.pick} className={["ek-menu-item"].filter(Boolean).join(' ')}><span style={{ "display": "flex", "alignItems": "center", "gap": "8px", "minWidth": "0" } as React.CSSProperties}><span style={{ "width": "13px", "height": "13px", "flex": "none", "background": "currentColor", "opacity": ".6", "maskImage": o.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>
            <span style={{ "whiteSpace": "nowrap", "overflow": "hidden", "textOverflow": "ellipsis" } as React.CSSProperties}>{renderText(o.label)}</span></span>
            <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(o.group)}</span></button></React.Fragment>)}

        {!!(vals.ctxNone) && <><div style={{ "padding": "8px 10px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Everything is attached."}</div></>}
        </div>
        </div>
        </div>
        </div>

        <div ref={vals.chatRef} style={{ "flex": "1", "overflowY": "auto", "padding": "12px 16px", "display": "flex", "flexDirection": "column", "gap": "10px" } as React.CSSProperties}>
            {!!(vals.noMsgs) && <>
            <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Suggested for this screen"}</span>

                {(vals.suggestions || []).map((s: any, index: number) => <React.Fragment key={s.id ?? index}>
                <button onClick={s.ask} style={{ "display": "flex", "alignItems": "center", "gap": "10px", "height": "38px", "padding": "0 12px", "border": "0", "borderRadius": "8px", "background": "var(--sym-panel)", "boxShadow": "0 0 0 1px var(--black-a8)", "font": "inherit", "color": "inherit", "textAlign": "left", "cursor": "pointer", "animation": "symIn 300ms var(--ease-out) both", "animationDelay": s.delay, "transition": "transform 160ms var(--ease-out)" } as React.CSSProperties} className={["sym-pseudo-68", "sym-pseudo-69"].filter(Boolean).join(' ')}><span style={{ "width": "14px", "height": "14px", "flex": "none", "background": "var(--text-tertiary)", "mask": "url(/icons/sparkles.svg) center/contain no-repeat" } as React.CSSProperties}></span>
                {renderText(s.text)}</button>
                </React.Fragment>)}
            </>}

            {(vals.msgs || []).map((m: any, index: number) => <React.Fragment key={m.id ?? index}>
            <div style={{ "display": "flex", "justifyContent": m.justify, "animation": "symIn 260ms var(--ease-out) both" } as React.CSSProperties}>
            <div style={{ "maxWidth": "88%", "padding": "9px 12px", "borderRadius": "10px", "lineHeight": "1.5", "whiteSpace": "pre-wrap", "textWrap": "pretty", "background": m.bg, "color": m.fg, "boxShadow": m.ring } as React.CSSProperties}>{renderText(m.text)}
            {!!(m.typing) && <><span style={{ "display": "inline-block", "width": "6px", "height": "13px", "marginLeft": "2px", "verticalAlign": "-2px", "background": "currentColor", "animation": "symCaret 800ms steps(1) infinite" } as React.CSSProperties}></span></>}</div>
            </div>
            </React.Fragment>)}
        </div>

        <div style={{ "padding": "10px 12px 12px", "display": "flex", "flexDirection": "column", "gap": "8px", "boxShadow": "inset 0 1px 0 var(--gray-4)" } as React.CSSProperties}>
        <div style={{ "position": "relative", "display": "flex", "gap": "6px", "alignItems": "center", "padding": "4px 4px 4px 4px", "borderRadius": "8px", "background": "var(--gray-2)", "boxShadow": "0 0 0 1px var(--black-a8)" } as React.CSSProperties}>
            {!!(vals.mentionOpen) && <>
            <div style={{ "position": "absolute", "left": "0", "right": "0", "bottom": "calc(100% + 6px)", "padding": "4px", "borderRadius": "8px", "background": "var(--sym-panel)", "boxShadow": "var(--shadow-popover)", "transformOrigin": "bottom left", "animation": "symIn 150ms var(--ease-out) both", "zIndex": "5" } as React.CSSProperties}>
            <div style={{ "padding": "4px 8px 6px", "fontSize": "11.5px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"Attach context"}</div>

                {(vals.mentionItems || []).map((o: any, index: number) => <React.Fragment key={o.id ?? index}><button onMouseDown={o.pick} style={{ "background": o.bg } as React.CSSProperties} className={["ek-menu-item"].filter(Boolean).join(' ')}><span style={{ "display": "flex", "alignItems": "center", "gap": "8px", "minWidth": "0" } as React.CSSProperties}><span style={{ "width": "13px", "height": "13px", "flex": "none", "background": "currentColor", "opacity": ".6", "maskImage": o.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>
                <span style={{ "whiteSpace": "nowrap", "overflow": "hidden", "textOverflow": "ellipsis" } as React.CSSProperties}>{renderText(o.label)}</span></span>
                <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(o.group)}</span></button></React.Fragment>)}
            </div>
            </>}

        <button onClick={vals.atBtn} aria-label={"Attach context"} title={"Attach context"} style={{ "width": "28px", "height": "28px", "flex": "none", "display": "grid", "placeItems": "center", "border": "0", "borderRadius": "6px", "background": "transparent", "color": "var(--text-tertiary)", "fontFamily": "var(--font-mono)", "fontSize": "14px", "cursor": "pointer" } as React.CSSProperties} className={["sym-pseudo-70"].filter(Boolean).join(' ')}>{"@"}</button>

        <input ref={vals.askInRef} value={vals.askInput} onChange={vals.setAskInput} onKeyDown={vals.askKey} placeholder={"Ask about this machine — or type @ to add context"} style={{ "flex": "1", "minWidth": "0", "height": "30px", "border": "0", "background": "transparent", "color": "var(--text-primary)", "fontSize": "14px", "outline": "none" } as React.CSSProperties}/>

        <DS.Button variant={"primary"} size={"sm"} onClick={vals.sendAsk}><span style={{ "width": "13px", "height": "13px", "flex": "none", "background": "currentColor", "mask": "url(/icons/send.svg) center/contain no-repeat" } as React.CSSProperties}></span>
        {"Send"}</DS.Button>
        </div>

        <div style={{ "display": "flex", "justifyContent": "space-between", "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}><a href={"#"} onClick={vals.goAudit} style={{ "color": "var(--text-secondary)" } as React.CSSProperties}>{"See all AI activity"}</a>
        <span>{"Answers are suggestions — you confirm"}</span></div>
        </div>
        </>}
    </div>

    <div data-open={vals.palOpenAttr} onClick={vals.palBackdrop} style={{ "alignItems": "start", "paddingTop": "12vh" } as React.CSSProperties} className={["ek-backdrop"].filter(Boolean).join(' ')}>
    <div style={{ "maxWidth": "560px", "padding": "0", "overflow": "hidden", "background": "var(--sym-panel)" } as React.CSSProperties} className={["ek-modal"].filter(Boolean).join(' ')}>
    <div style={{ "display": "flex", "alignItems": "center", "gap": "10px", "padding": "0 16px", "height": "52px", "boxShadow": "inset 0 -1px 0 var(--gray-4)" } as React.CSSProperties}>
    <span style={{ "width": "16px", "height": "16px", "flex": "none", "background": "var(--text-tertiary)", "mask": "url(/icons/search.svg) center/contain no-repeat" } as React.CSSProperties}></span>

    <input ref={vals.palRef} value={vals.pq} onChange={vals.setPq} onKeyDown={vals.palKey} placeholder={"Search actions, views, entities…"} style={{ "flex": "1", "height": "40px", "border": "0", "background": "transparent", "color": "var(--text-primary)", "fontSize": "16px", "outline": "none" } as React.CSSProperties}/>

    <kbd style={{ "fontSize": "11px", "padding": "2px 6px", "borderRadius": "4px", "background": "var(--gray-3)", "color": "var(--text-secondary)" } as React.CSSProperties}>{"Esc"}</kbd>
    </div>

    <div style={{ "maxHeight": "360px", "overflowY": "auto", "padding": "6px" } as React.CSSProperties}>
        {(vals.palItems || []).map((p: any, index: number) => <React.Fragment key={p.id ?? index}>
        <button onClick={p.run} onMouseEnter={p.hover} style={{ "width": "100%", "display": "flex", "alignItems": "center", "gap": "10px", "height": "36px", "padding": "0 10px", "border": "0", "borderRadius": "6px", "font": "inherit", "color": "var(--text-primary)", "textAlign": "left", "cursor": "pointer", "background": p.bg } as React.CSSProperties}>
        <span style={{ "width": "15px", "height": "15px", "flex": "none", "background": "currentColor", "opacity": ".7", "maskImage": p.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>

        <span style={{ "flex": "1" } as React.CSSProperties}>{renderText(p.label)}</span>

        <span style={{ "fontSize": "12px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{renderText(p.group)}</span>
        </button>
        </React.Fragment>)}

    {!!(vals.palEmpty) && <><div style={{ "padding": "24px", "textAlign": "center", "color": "var(--text-secondary)" } as React.CSSProperties}>{"No matches."}</div></>}
    </div>
    </div>
    </div>

    <div data-open={vals.cfOpenAttr} onClick={vals.cfBackdrop} className={["ek-backdrop"].filter(Boolean).join(' ')}>
    <div style={{ "maxWidth": "480px", "background": "var(--sym-panel)", "display": "flex", "flexDirection": "column", "gap": "14px" } as React.CSSProperties} className={["ek-modal"].filter(Boolean).join(' ')}>
    <span style={{ "display": "flex", "alignItems": "center", "gap": "6px", "fontFamily": "var(--sym-lab)", "fontSize": "var(--sym-lab-size)", "textTransform": "var(--sym-lab-case)", "letterSpacing": "var(--sym-lab-track)", "color": "var(--text-tertiary)" } as React.CSSProperties}><span style={{ "width": "13px", "height": "13px", "background": "currentColor", "maskImage": vals.cf.mask, "maskSize": "contain", "maskRepeat": "no-repeat" } as React.CSSProperties}></span>
    {renderText(vals.cf.kicker)}</span>

    <h2 style={{ "margin": "0", "fontSize": "18px", "fontWeight": "600", "letterSpacing": "-0.01em", "textWrap": "pretty" } as React.CSSProperties}>{renderText(vals.cf.title)}</h2>

    <div style={{ "display": "flex", "flexDirection": "column", "gap": "6px" } as React.CSSProperties}><span style={{ "fontSize": "12.5px", "fontWeight": "500" } as React.CSSProperties}>{"What will change"}</span>
        {(vals.cf.changes || []).map((c: any, index: number) => <React.Fragment key={c.id ?? index}><span style={{ "display": "flex", "gap": "8px", "color": "var(--text-secondary)" } as React.CSSProperties}><span>{"·"}</span>
        {c}</span></React.Fragment>)}</div>

    <code style={{ "display": "block", "padding": "8px 10px", "borderRadius": "6px", "background": "var(--gray-2)", "boxShadow": "0 0 0 1px var(--black-a8)", "fontSize": "12px", "color": "var(--text-secondary)", "whiteSpace": "pre-wrap", "wordBreak": "break-all" } as React.CSSProperties}>{"$ "}{renderText(vals.cf.cmd)}</code>

    <span style={{ "fontSize": "12.5px", "color": "var(--text-tertiary)" } as React.CSSProperties}>{"The Agent records the result in its audit log. Undo is available only when the returned step provides it."}</span>

    <div style={{ "display": "flex", "justifyContent": "flex-end", "gap": "8px" } as React.CSSProperties}><DS.Button variant={"secondary"} disabled={vals.planBusy} onClick={vals.cfCancel}>{"Cancel"}</DS.Button>
    <DS.Button variant={"primary"} disabled={vals.planBusy} onClick={vals.cfOk}>{renderText(vals.cf.cta)}</DS.Button></div>
    </div>
    </div>

    <DS.Toaster rich-colors={true}></DS.Toaster>

        {!!(vals.showPicker) && <>
        <DS.PrototypePicker variants={vals.dirNames} value={vals.dir} onChange={vals.setDir} onReplay={vals.replay}></DS.PrototypePicker>
        </>}
    </div>
    </>;
}
