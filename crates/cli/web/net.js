// WebSockets for the web build: a miniquad plugin over the browser's
// `WebSocket`, which a page can dial out on (it can't listen). This file is
// Shuyi Engine's own code, written from MDN's WebSocket API pages
// (WebSocket: the constructor, readyState, send, close, and the open,
// message, error and close events) and its TextEncoder and TextDecoder pages.
//
// The Rust side is crates/app/src/web_socket.rs, which declares exactly the
// `shuyi_net_*` functions below (a test of shuyi-cli compares the two
// lists). The live link's page dials out on it (ticket 2522); ticket 1142
// adds binary messages to it for a game's online play.
//
// Strings cross as UTF-8 bytes in the wasm memory, at a pointer and a
// length, never as `sapp_jsutils.js`'s objects. Received messages wait in
// each socket's queue until Rust takes them, a frame at a time; past
// MAX_QUEUED bytes waiting, the socket is closed and its queue dropped.
// Text messages only, for now.
(function () {
    "use strict";

    // Keep equal to PLUGIN_VERSION in crates/app/src/web_socket.rs.
    var VERSION = 1;

    // The most bytes of received messages waiting in one socket's queue.
    var MAX_QUEUED = 64 * 1024 * 1024;

    // The states Rust reads (`shuyi_net_state`).
    var CONNECTING = 0;
    var OPEN = 1;
    var CLOSED = 2;

    var encoder = new TextEncoder();
    var decoder = new TextDecoder("utf-8");

    // The open sockets by id: { ws, queue: [Uint8Array], queued, dropped }.
    var sockets = {};
    var next_id = 1;

    // The string of `length` bytes of UTF-8 at `pointer`.
    function text_at(pointer, length) {
        return decoder.decode(new Uint8Array(wasm_memory.buffer, pointer, length));
    }

    // Writes `bytes` into the `capacity` bytes at `pointer` if they fit;
    // returns their length either way.
    function give(bytes, pointer, capacity) {
        if (bytes.length <= capacity) {
            new Uint8Array(wasm_memory.buffer, pointer, bytes.length).set(bytes);
        }
        return bytes.length;
    }

    // The page's `location.hash` as UTF-8.
    function hash() {
        return encoder.encode(window.location.hash);
    }

    function register_plugin(importObject) {
        // Opens a socket to the URL; returns its id, or -1 where the
        // browser refuses the URL (a syntax error, a blocked port).
        importObject.env.shuyi_net_open = function (url, url_length) {
            var ws;
            try {
                ws = new WebSocket(text_at(url, url_length));
            } catch (error) {
                console.warn("shuyi_net: " + error);
                return -1;
            }
            var id = next_id++;
            var socket = { ws: ws, queue: [], queued: 0, dropped: false };
            ws.onmessage = function (event) {
                if (typeof event.data !== "string" || socket.dropped) {
                    return;
                }
                var bytes = encoder.encode(event.data);
                if (socket.queued + bytes.length > MAX_QUEUED) {
                    console.warn("shuyi_net: over " + MAX_QUEUED + " bytes waiting, so the socket is closed");
                    socket.dropped = true;
                    socket.queue = [];
                    socket.queued = 0;
                    ws.close();
                    return;
                }
                socket.queue.push(bytes);
                socket.queued += bytes.length;
            };
            sockets[id] = socket;
            return id;
        };
        // CONNECTING, OPEN or CLOSED (closing counts as closed); CLOSED for
        // an id that isn't open.
        importObject.env.shuyi_net_state = function (id) {
            var socket = sockets[id];
            if (socket === undefined || socket.dropped) {
                return CLOSED;
            }
            var state = socket.ws.readyState;
            if (state === WebSocket.CONNECTING) {
                return CONNECTING;
            }
            return state === WebSocket.OPEN ? OPEN : CLOSED;
        };
        // Sends the text as one message; 0 once it is handed to the
        // browser, -1 when the socket isn't open.
        importObject.env.shuyi_net_send = function (id, text, text_length) {
            var socket = sockets[id];
            if (socket === undefined || socket.dropped || socket.ws.readyState !== WebSocket.OPEN) {
                return -1;
            }
            try {
                socket.ws.send(text_at(text, text_length));
                return 0;
            } catch (error) {
                return -1;
            }
        };
        // The next received message's length in bytes, or -1 when none
        // waits.
        importObject.env.shuyi_net_next_len = function (id) {
            var socket = sockets[id];
            if (socket === undefined || socket.queue.length === 0) {
                return -1;
            }
            return socket.queue[0].length;
        };
        // Copies the next message into the buffer and drops it from the
        // queue; returns its length, or -1 when none waits or it doesn't
        // fit (then it stays).
        importObject.env.shuyi_net_take = function (id, buffer, capacity) {
            var socket = sockets[id];
            if (socket === undefined || socket.queue.length === 0) {
                return -1;
            }
            var bytes = socket.queue[0];
            if (bytes.length > capacity) {
                return -1;
            }
            give(bytes, buffer, capacity);
            socket.queue.shift();
            socket.queued -= bytes.length;
            return bytes.length;
        };
        // Closes the socket and forgets it.
        importObject.env.shuyi_net_close = function (id) {
            var socket = sockets[id];
            if (socket !== undefined) {
                delete sockets[id];
                socket.ws.close();
            }
        };
        // The length in bytes of the page's `location.hash`, as UTF-8.
        importObject.env.shuyi_net_hash_len = function () {
            return hash().length;
        };
        // Writes the page's `location.hash` into the buffer if it fits;
        // returns its length either way.
        importObject.env.shuyi_net_hash = function (buffer, capacity) {
            return give(hash(), buffer, capacity);
        };
    }

    miniquad_add_plugin({
        register_plugin: register_plugin,
        name: "shuyi_net",
        version: VERSION
    });
})();
