#!/usr/bin/gjs
// S5 — load the probe page in a real WebKitGTK webview and print its console.
//
// This is the engine that matters. Tauri on Linux renders in WebKitGTK, not
// Blink, so a Chrome number is only an upper bound. The webkit2gtk-4.1 runtime
// and its GObject typelib are both installed here even though the -dev package
// is not, and gjs can build a WebView from the typelib alone — so the real
// engine can be measured without installing anything.
//
// What this is NOT: Tauri. There is no IPC bridge, no Rust side, no Tauri
// window chrome, and the page runs from file:// rather than Tauri's custom
// protocol. It is the same renderer with the same page, which is what the
// frame-cost question needs; the transport half still needs the real build.
//
//   gjs webkit-probe.js '<uri>' <seconds>

imports.gi.versions.Gtk = '3.0';
imports.gi.versions.WebKit2 = '4.1';

const { Gtk, WebKit2, GLib, Gio } = imports.gi;

const argv = ARGV;
if (argv.length < 1) {
    print('usage: gjs webkit-probe.js <uri> [seconds] [socketPath] [emitMs]');
    imports.system.exit(2);
}
const uri = argv[0];
const seconds = parseInt(argv[1] || '30', 10);
const socketPath = argv[2] || '';   // empty = synthetic mode, no socket
const emitMs = parseInt(argv[3] || '16', 10);

Gtk.init(null);

const win = new Gtk.Window({
    title: 'S5 — WebKitGTK render probe',
    default_width: 1440,
    default_height: 900,
});

const view = new WebKit2.WebView();
const settings = view.get_settings();
// Without this, console.log goes nowhere we can read.
settings.set_enable_write_console_messages_to_stdout(true);
settings.set_enable_developer_extras(true);
// Match a normal app: let the page use webgl/canvas acceleration as it would
// under Tauri, and do not disable anything that would flatter the numbers.
settings.set_enable_javascript(true);

win.add(view);
win.connect('destroy', () => Gtk.main_quit());

// ---------------------------------------------------------------- socket host
//
// The same architecture as the Tauri Rust side: this process owns the Unix
// socket, speaks app-agent-protocol.md, batches arriving events and hands each
// batch to the webview in ONE call. The only difference from Tauri is the
// injection mechanism — run_javascript here, Tauri's event emit there — which
// RESULT.md states rather than glossing over.

let received = 0, injected = 0, batches = 0, injectFails = 0;
let pending = [];

function js(code) {
    // run_javascript is async; fire and forget, failures are counted.
    view.run_javascript(code, null, (v, res) => {
        try { v.run_javascript_finish(res); }
        catch (e) { injectFails++; }
    });
}

function startSocket() {
    const client = new Gio.SocketClient();
    let conn;
    try {
        conn = client.connect(new Gio.UnixSocketAddress({ path: socketPath }), null);
    } catch (e) {
        print(`S5_PROBE socket connect failed ${socketPath}: ${e.message}`);
        return;
    }
    const out = new Gio.DataOutputStream({ base_stream: conn.get_output_stream() });
    const inp = new Gio.DataInputStream({ base_stream: conn.get_input_stream() });

    const send = (obj) => out.put_string(JSON.stringify(obj) + '\n', null);
    const readLine = () => {
        const [line] = inp.read_line_utf8(null);
        return line;
    };

    // Contract §4: system.hello first, then the two reads the views need.
    send({ jsonrpc: '2.0', id: 1, method: 'system.hello',
           params: { client: 'symbiot-app', client_version: '0.0.0-spike', protocol: '1.0',
                     features: ['subscriptions'] } });
    const hello = JSON.parse(readLine());
    if (!hello.result || hello.result.protocol !== '1.0') {
        print('S5_PROBE PROTOCOL_VERSION'); return;
    }
    send({ jsonrpc: '2.0', id: 2, method: 'geo.status', params: {} });
    const geo = JSON.parse(readLine()).result || {};
    send({ jsonrpc: '2.0', id: 3, method: 'destinations.list', params: { limit: 100000 } });
    const dests = (JSON.parse(readLine()).result || {}).destinations || [];
    print(`S5_PROBE boot: ${dests.length} destinations, geo=${geo.database_present}`);
    js(`window.__s5_boot(${JSON.stringify({ destinations: dests, home: geo.home_city,
                                            geo_present: !!geo.database_present })})`);
    send({ jsonrpc: '2.0', id: 4, method: 'events.subscribe',
           params: { categories: ['network'] } });
    JSON.parse(readLine());

    // ASYNCHRONOUS reads, and this is not a style preference.
    //
    // The first version of this drained the socket with blocking
    // read_line_utf8 calls from a main-loop timeout. A blocking read on the UI
    // thread does not return until data arrives, so the main loop never got
    // back to the compositor: the webview painted ONE frame in 25 seconds while
    // all 24,990 events arrived and were injected in 2 batches. The renderer
    // was never the bottleneck — the host was holding the thread.
    //
    // Tauri's Rust side avoids this by reading on its own thread (see
    // app/src-tauri/src/main.rs). An async read chain is the gjs equivalent.
    const readNext = () => {
        inp.read_line_async(GLib.PRIORITY_DEFAULT, null, (s, res) => {
            let line = null;
            try { [line] = s.read_line_finish_utf8(res); }
            catch (e) { return; }
            if (line === null) { print(`S5_PROBE socket closed, ${received} received`); return; }
            let o; try { o = JSON.parse(line); } catch (e) { readNext(); return; }
            if (o.method === 'events.event') { received++; pending.push(o.params); }
            else if (o.method === 'events.done') {
                print(`S5_PROBE stream done, ${received} received`);
                return;
            }
            readNext();
        });
    };
    readNext();

    GLib.timeout_add(GLib.PRIORITY_DEFAULT, Math.max(1, emitMs), () => {
        if (pending.length) {
            const batch = pending; pending = [];
            injected += batch.length; batches++;
            js(`window.__s5_ingest(${JSON.stringify(batch)})`);
        }
        return GLib.SOURCE_CONTINUE;
    });
}

view.connect('load-changed', (_v, ev) => {
    if (ev === WebKit2.LoadEvent.FINISHED) {
        print('S5_PROBE load finished');
        if (socketPath) startSocket();
    }
});
view.connect('load-failed', (_v, _e, failingUri, err) => {
    print(`S5_PROBE load failed ${failingUri}: ${err.message}`);
    Gtk.main_quit();
    return true;
});

print(`S5_PROBE webkit2gtk ${WebKit2.get_major_version()}.${WebKit2.get_minor_version()}.${WebKit2.get_micro_version()}`);
print(`S5_PROBE loading ${uri}`);
view.load_uri(uri);
win.show_all();

// The page reports and stops on its own; this is the backstop so a hung run
// cannot sit on the display forever.
GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, seconds + 15, () => {
    // The bridge's own counters, so the page's events_in can be checked against
    // what the host actually read off the socket and injected.
    print(`S5_BRIDGE {"received":${received},"injected":${injected},`
        + `"batches":${batches},"inject_failures":${injectFails},"emit_ms":${emitMs}}`);
    print('S5_PROBE timeout reached, quitting');
    Gtk.main_quit();
    return GLib.SOURCE_REMOVE;
});

Gtk.main();
