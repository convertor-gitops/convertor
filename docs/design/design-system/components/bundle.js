/* @ds-bundle: {"format":4,"namespace":"Convertor","components":[{"name":"Button"},{"name":"IconButton"},{"name":"Input"},{"name":"InlineEdit"},{"name":"Checkbox"},{"name":"Switch"},{"name":"Dropdown"},{"name":"Menu"},{"name":"GroupMenu"},{"name":"Segmented"},{"name":"Tabs"},{"name":"Label"},{"name":"Chip"},{"name":"Count"},{"name":"IconTile"},{"name":"Icon"},{"name":"Card"},{"name":"Tip"},{"name":"QrCode"},{"name":"SideNav"}]} */
/* Convertor — the component bundle. One classic script: reads window.React when a component renders (so the load
   order of the two scripts does not matter), assigns window.Convertor. Every component is a plain function component;
   styling comes from bundle.css (class prefix cv-) over tokens.css. */
(function () {
  'use strict';
  function R() { return window.React; }
  function h() { var React = R(); return React.createElement.apply(React, arguments); }
  var ICONS = {"trash": "<path d=\"M3 6h18\"/><path d=\"M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6\"/><path d=\"M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2\"/><path d=\"M10 11v6\"/><path d=\"M14 11v6\"/>", "refresh": "<path d=\"M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8\"/><path d=\"M3 3v5h5\"/><path d=\"M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16\"/><path d=\"M16 16h5v5\"/>", "pencil": "<path d=\"M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z\"/><path d=\"m15 5 4 4\"/>", "plus": "<path d=\"M12 5v14M5 12h14\"/>", "x": "<path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/>", "up": "<path d=\"m5 12 7-7 7 7\"/><path d=\"M12 19V5\"/>", "down": "<path d=\"M12 5v14\"/><path d=\"m19 12-7 7-7-7\"/>", "dup": "<rect width=\"14\" height=\"14\" x=\"8\" y=\"8\" rx=\"2\" ry=\"2\"/><path d=\"M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2\"/>", "copy": "<rect width=\"14\" height=\"14\" x=\"8\" y=\"8\" rx=\"2\" ry=\"2\"/><path d=\"M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2\"/>", "chevR": "<path d=\"m9 18 6-6-6-6\"/>", "chevL": "<path d=\"m15 18-6-6 6-6\"/>", "chevD": "<path d=\"m6 9 6 6 6-6\"/>", "undo": "<path d=\"M9 14 4 9l5-5\"/><path d=\"M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5v0a5.5 5.5 0 0 1-5.5 5.5H11\"/>", "redo": "<path d=\"m15 14 5-5-5-5\"/><path d=\"M20 9H9.5A5.5 5.5 0 0 0 4 14.5v0A5.5 5.5 0 0 0 9.5 20H13\"/>", "sun": "<circle cx=\"12\" cy=\"12\" r=\"4\"/><path d=\"M12 2v2\"/><path d=\"M12 20v2\"/><path d=\"m4.93 4.93 1.41 1.41\"/><path d=\"m17.66 17.66 1.41 1.41\"/><path d=\"M2 12h2\"/><path d=\"M20 12h2\"/><path d=\"m6.34 17.66-1.41 1.41\"/><path d=\"m19.07 4.93-1.41 1.41\"/>", "moon": "<path d=\"M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z\"/>", "check": "<path d=\"M20 6 9 17l-5-5\"/>", "checkCircle": "<circle cx=\"12\" cy=\"12\" r=\"10\"/><path d=\"m9 12 2 2 4-4\"/>", "ban": "<path d=\"M2.586 16.726A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2h6.624a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586z\"/><path d=\"m15 9-6 6\"/><path d=\"m9 9 6 6\"/>", "alertCircle": "<path d=\"m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3\"/><path d=\"M12 9v4\"/><path d=\"M12 17h.01\"/>", "spin": "<path d=\"M21 12a9 9 0 1 1-6.219-8.56\"/>", "layers": "<path d=\"M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83z\"/><path d=\"m2 12 8.58 3.91a2 2 0 0 0 1.66 0L21 12\"/><path d=\"m2 17 8.58 3.91a2 2 0 0 0 1.66 0L21 17\"/>", "spark": "<path d=\"M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z\"/>", "tag": "<path d=\"M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z\"/><circle cx=\"7.5\" cy=\"7.5\" r=\".5\" fill=\"currentColor\"/>", "search": "<circle cx=\"11\" cy=\"11\" r=\"8\"/><path d=\"m21 21-4.3-4.3\"/>", "link": "<path d=\"M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71\"/><path d=\"M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71\"/>", "folder": "<path d=\"M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z\"/>", "folderOpen": "<path d=\"m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2\"/>", "file": "<path d=\"M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z\"/><path d=\"M14 2v4a2 2 0 0 0 2 2h4\"/><path d=\"M10 9H8\"/><path d=\"M16 13H8\"/><path d=\"M16 17H8\"/>", "save": "<path d=\"M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z\"/><path d=\"M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7\"/><path d=\"M7 3v4a1 1 0 0 0 1 1h7\"/>", "arrowR": "<path d=\"M5 12h14\"/><path d=\"m12 5 7 7-7 7\"/>", "plug": "<path d=\"M12 22v-5\"/><path d=\"M9 8V2\"/><path d=\"M15 8V2\"/><path d=\"M18 8v5a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4V8Z\"/>", "qr": "<rect width=\"5\" height=\"5\" x=\"3\" y=\"3\" rx=\"1\"/><rect width=\"5\" height=\"5\" x=\"16\" y=\"3\" rx=\"1\"/><rect width=\"5\" height=\"5\" x=\"3\" y=\"16\" rx=\"1\"/><path d=\"M21 16h-3a2 2 0 0 0-2 2v3\"/><path d=\"M21 21v.01\"/><path d=\"M12 7v3a2 2 0 0 1-2 2H7\"/><path d=\"M3 12h.01\"/><path d=\"M12 3h.01\"/><path d=\"M12 16v.01\"/><path d=\"M16 12h1\"/><path d=\"M21 12v.01\"/><path d=\"M12 21v-1\"/>", "download": "<path d=\"M12 15V3\"/><path d=\"M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4\"/><path d=\"m7 10 5 5 5-5\"/>", "external": "<path d=\"M15 3h6v6\"/><path d=\"M10 14 21 3\"/><path d=\"M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6\"/>", "panelLeft": "<rect width=\"18\" height=\"18\" x=\"3\" y=\"3\" rx=\"2\"/><path d=\"M9 3v18\"/>", "monitor": "<rect width=\"20\" height=\"14\" x=\"2\" y=\"3\" rx=\"2\"/><line x1=\"8\" x2=\"16\" y1=\"21\" y2=\"21\"/><line x1=\"12\" x2=\"12\" y1=\"17\" y2=\"21\"/>", "smartphone": "<rect width=\"14\" height=\"20\" x=\"5\" y=\"2\" rx=\"2\" ry=\"2\"/><path d=\"M12 18h.01\"/>", "locate": "<circle cx=\"12\" cy=\"12\" r=\"7\"/><circle cx=\"12\" cy=\"12\" r=\"2.4\" fill=\"currentColor\" stroke=\"none\"/><path d=\"M12 2v3M12 19v3M2 12h3M19 12h3\"/>", "rules": "<path d=\"M12 13v8\"/><path d=\"M12 3v3\"/><path d=\"M18 6a2 2 0 0 1 1.387.56l2.307 2.22a1 1 0 0 1 0 1.44l-2.307 2.22A2 2 0 0 1 18 13H6a2 2 0 0 1-1.387-.56l-2.306-2.22a1 1 0 0 1 0-1.44l2.306-2.22A2 2 0 0 1 6 6z\"/>", "lib": "<path d=\"M15.536 11.293a1 1 0 0 0 0 1.414l2.376 2.377a1 1 0 0 0 1.414 0l2.377-2.377a1 1 0 0 0 0-1.414l-2.377-2.376a1 1 0 0 0-1.414 0z\"/><path d=\"M2.297 11.293a1 1 0 0 0 0 1.414l2.377 2.377a1 1 0 0 0 1.414 0l2.377-2.377a1 1 0 0 0 0-1.414L6.088 8.916a1 1 0 0 0-1.414 0z\"/><path d=\"M8.916 17.912a1 1 0 0 0 0 1.415l2.377 2.376a1 1 0 0 0 1.414 0l2.377-2.376a1 1 0 0 0 0-1.415l-2.377-2.376a1 1 0 0 0-1.414 0z\"/><path d=\"M8.916 4.674a1 1 0 0 0 0 1.414l2.377 2.376a1 1 0 0 0 1.414 0l2.377-2.376a1 1 0 0 0 0-1.414l-2.377-2.377a1 1 0 0 0-1.414 0z\"/>", "settings": "<path d=\"M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z\"/><circle cx=\"12\" cy=\"12\" r=\"3\"/>", "sliders": "<line x1=\"21\" x2=\"14\" y1=\"4\" y2=\"4\"/><line x1=\"10\" x2=\"3\" y1=\"4\" y2=\"4\"/><line x1=\"21\" x2=\"12\" y1=\"12\" y2=\"12\"/><line x1=\"8\" x2=\"3\" y1=\"12\" y2=\"12\"/><line x1=\"21\" x2=\"16\" y1=\"20\" y2=\"20\"/><line x1=\"12\" x2=\"3\" y1=\"20\" y2=\"20\"/><line x1=\"14\" x2=\"14\" y1=\"2\" y2=\"6\"/><line x1=\"8\" x2=\"8\" y1=\"10\" y2=\"14\"/><line x1=\"16\" x2=\"16\" y1=\"18\" y2=\"22\"/>", "eye": "<path d=\"M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0\"/><circle cx=\"12\" cy=\"12\" r=\"3\"/>", "surge": "<path d=\"M4 13v4\"/><path d=\"M8 9v11.5\"/><path d=\"M12 5v14\"/><path d=\"M16 3.5v11\"/><path d=\"M20 6.5v5\"/>", "shadowrocket": "<path d=\"M12 2.2C8.9 4.6 7.3 8 7.3 11.4L5 15.2c1.3.3 2.5 0 3.4-.6 1 .9 2.3 1.4 3.6 1.4s2.6-.5 3.6-1.4c.9.6 2.1.9 3.4.6l-2.3-3.8c0-3.4-1.6-6.8-4.7-9.2z\"/><circle cx=\"12\" cy=\"9.4\" r=\"1.5\"/><path d=\"M12 18.2c-1.3 1.2-1.3 2.6 0 3.7 1.3-1.1 1.3-2.5 0-3.7z\"/>", "contrast": "<circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M12 3a9 9 0 0 0 0 18z\" fill=\"currentColor\" stroke=\"none\"/>"};
  var QR = (function () {
  /* QR code (ISO/IEC 18004: byte mode, versions 1–40, error correction L / M / Q / H).
     encode(text, level) → { size, modules (rows of booleans), version, mask, bytes } or null when the text is too long for
     the level asked; path(qr, cell, quiet) is the SVG path of its dark modules. Written against the standard: data in byte mode, Reed–Solomon over GF(2^8) with 0x11D, the
     blocks interleaved, the eight masks scored by the four penalty rules and the best kept, format and version bits BCH-coded. */
  var QR_ECC = {
    L: [0, 7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28, 30, 30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
    M: [0, 10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28],
    Q: [0, 13, 22, 18, 26, 18, 24, 18, 22, 20, 24, 28, 26, 24, 20, 30, 24, 28, 28, 26, 30, 28, 30, 30, 30, 30, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
    H: [0, 17, 28, 22, 16, 22, 28, 26, 26, 24, 28, 24, 28, 22, 24, 24, 30, 28, 28, 26, 28, 30, 24, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30]
  };
  var QR_BLOCKS = {
    L: [0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12, 13, 14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25],
    M: [0, 1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23, 25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49],
    Q: [0, 1, 1, 2, 2, 4, 4, 6, 6, 8, 8, 8, 10, 12, 16, 12, 17, 16, 18, 21, 20, 23, 23, 25, 27, 29, 34, 34, 35, 38, 40, 43, 45, 48, 51, 53, 56, 59, 62, 65, 68],
    H: [0, 1, 1, 2, 4, 4, 4, 5, 6, 8, 8, 11, 11, 16, 16, 18, 16, 19, 21, 25, 25, 25, 34, 30, 32, 35, 37, 40, 42, 45, 48, 51, 54, 57, 60, 63, 66, 70, 74, 77, 81]
  };
  var QR_ECL_BITS = { L: 1, M: 0, Q: 3, H: 2 };
  function qrRawModules(ver) {
    var r = (16 * ver + 128) * ver + 64;
    if (ver >= 2) { var na = Math.floor(ver / 7) + 2; r -= (25 * na - 10) * na - 55; if (ver >= 7) r -= 36; }
    return r;
  }
  function qrDataBits(ver, ecl) { return (Math.floor(qrRawModules(ver) / 8) - QR_ECC[ecl][ver] * QR_BLOCKS[ecl][ver]) * 8; }
  function qrAlignPositions(ver) {
    if (ver === 1) return [];
    var na = Math.floor(ver / 7) + 2, size = ver * 4 + 17;
    var step = ver === 32 ? 26 : Math.ceil((ver * 4 + 4) / (na * 2 - 2)) * 2;
    var out = [6];
    for (var pos = size - 7; out.length < na; pos -= step) out.splice(1, 0, pos);
    return out;
  }
  var QR_GF_EXP = null, QR_GF_LOG = null;
  function qrGf() {
    if (QR_GF_EXP) return;
    QR_GF_EXP = new Array(512); QR_GF_LOG = new Array(256);
    var x = 1;
    for (var i = 0; i < 255; i++) { QR_GF_EXP[i] = x; QR_GF_LOG[x] = i; x <<= 1; if (x & 0x100) x ^= 0x11D; }
    for (var j = 255; j < 512; j++) QR_GF_EXP[j] = QR_GF_EXP[j - 255];
  }
  function qrGfMul(a, b) { return a === 0 || b === 0 ? 0 : QR_GF_EXP[QR_GF_LOG[a] + QR_GF_LOG[b]]; }
  function qrRsGenerator(degree) {
    qrGf();
    var g = [1];
    for (var i = 0; i < degree; i++) {
      var root = QR_GF_EXP[i], next = new Array(g.length + 1);
      for (var k = 0; k < next.length; k++) next[k] = 0;
      for (var j = 0; j < g.length; j++) { next[j] ^= g[j]; next[j + 1] ^= qrGfMul(g[j], root); }
      g = next;
    }
    return g;
  }
  function qrRsRemainder(data, gen) {
    var res = new Array(gen.length - 1);
    for (var i = 0; i < res.length; i++) res[i] = 0;
    for (var d = 0; d < data.length; d++) {
      var f = data[d] ^ res.shift(); res.push(0);
      for (var j = 0; j < gen.length - 1; j++) res[j] ^= qrGfMul(gen[j + 1], f);
    }
    return res;
  }
  function qrUtf8(text) {
    if (typeof TextEncoder !== 'undefined') return Array.prototype.slice.call(new TextEncoder().encode(text));
    return Array.prototype.slice.call(Buffer.from(text, 'utf8'));
  }
  function qrEncode(text, ecl) {
    ecl = QR_ECC[ecl] ? ecl : 'M';
    var bytes = qrUtf8(text), ver = 0;
    for (var v = 1; v <= 40; v++) { if (4 + (v < 10 ? 8 : 16) + bytes.length * 8 <= qrDataBits(v, ecl)) { ver = v; break; } }
    if (!ver) return null;
    var cap = qrDataBits(ver, ecl), bits = [];
    var push = function (val, n) { for (var i = n - 1; i >= 0; i--) bits.push((val >>> i) & 1); };
    push(4, 4); push(bytes.length, ver < 10 ? 8 : 16);
    bytes.forEach(function (b) { push(b, 8); });
    push(0, Math.min(4, cap - bits.length));
    while (bits.length % 8) bits.push(0);
    for (var pad = 0xEC; bits.length < cap; pad ^= 0xEC ^ 0x11) push(pad, 8);
    var data = [];
    for (var i = 0; i < bits.length; i += 8) { var b8 = 0; for (var k = 0; k < 8; k++) b8 = (b8 << 1) | bits[i + k]; data.push(b8); }
    /* blocks + error correction, interleaved */
    var nb = QR_BLOCKS[ecl][ver], eccLen = QR_ECC[ecl][ver], raw = Math.floor(qrRawModules(ver) / 8);
    var nShort = nb - raw % nb, shortLen = Math.floor(raw / nb), gen = qrRsGenerator(eccLen), blocks = [], at = 0;
    for (var bI = 0; bI < nb; bI++) {
      var dl = shortLen - eccLen + (bI < nShort ? 0 : 1), dat = data.slice(at, at + dl); at += dl;
      var ecc = qrRsRemainder(dat, gen);
      if (bI < nShort) dat.push(0);
      blocks.push(dat.concat(ecc));
    }
    var cw = [];
    for (var ci = 0; ci < blocks[0].length; ci++) for (var bj = 0; bj < nb; bj++) if (!(ci === shortLen - eccLen && bj < nShort)) cw.push(blocks[bj][ci]);
    /* the matrix: function patterns first, then the codewords on the zigzag, then the mask */
    var size = ver * 4 + 17, mod = [], fn = [];
    for (var y = 0; y < size; y++) { mod.push(new Array(size)); fn.push(new Array(size)); for (var x = 0; x < size; x++) { mod[y][x] = false; fn[y][x] = false; } }
    var setF = function (x, y, dark) { mod[y][x] = dark; fn[y][x] = true; };
    for (var t = 0; t < size; t++) { setF(6, t, t % 2 === 0); setF(t, 6, t % 2 === 0); }
    var finder = function (cx, cy) { for (var dy = -4; dy <= 4; dy++) for (var dx = -4; dx <= 4; dx++) { var xx = cx + dx, yy = cy + dy; if (xx >= 0 && xx < size && yy >= 0 && yy < size) { var d = Math.max(Math.abs(dx), Math.abs(dy)); setF(xx, yy, d !== 2 && d !== 4); } } };
    finder(3, 3); finder(size - 4, 3); finder(3, size - 4);
    var ap = qrAlignPositions(ver), na = ap.length;
    for (var ai = 0; ai < na; ai++) for (var aj = 0; aj < na; aj++) {
      if ((ai === 0 && aj === 0) || (ai === 0 && aj === na - 1) || (ai === na - 1 && aj === 0)) continue;
      for (var dy2 = -2; dy2 <= 2; dy2++) for (var dx2 = -2; dx2 <= 2; dx2++) setF(ap[ai] + dx2, ap[aj] + dy2, Math.max(Math.abs(dx2), Math.abs(dy2)) !== 1);
    }
    var formatBits = function (mask) {
      var dataF = (QR_ECL_BITS[ecl] << 3) | mask, rem = dataF;
      for (var i2 = 0; i2 < 10; i2++) rem = (rem << 1) ^ ((rem >>> 9) * 0x537);
      var fb = ((dataF << 10) | rem) ^ 0x5412;
      var g = function (n) { return ((fb >>> n) & 1) === 1; };
      for (var i3 = 0; i3 <= 5; i3++) setF(8, i3, g(i3));
      setF(8, 7, g(6)); setF(8, 8, g(7)); setF(7, 8, g(8));
      for (var i4 = 9; i4 < 15; i4++) setF(14 - i4, 8, g(i4));
      for (var i5 = 0; i5 < 8; i5++) setF(size - 1 - i5, 8, g(i5));
      for (var i6 = 8; i6 < 15; i6++) setF(8, size - 15 + i6, g(i6));
      setF(8, size - 8, true);
    };
    formatBits(0);
    if (ver >= 7) {
      var remV = ver;
      for (var vi = 0; vi < 12; vi++) remV = (remV << 1) ^ ((remV >>> 11) * 0x1F25);
      var vb = (ver << 12) | remV;
      for (var vj = 0; vj < 18; vj++) { var vbit = ((vb >>> vj) & 1) === 1, a = size - 11 + vj % 3, b = Math.floor(vj / 3); setF(a, b, vbit); setF(b, a, vbit); }
    }
    var idx = 0;
    for (var right = size - 1; right >= 1; right -= 2) {
      if (right === 6) right = 5;
      for (var vert = 0; vert < size; vert++) for (var jj = 0; jj < 2; jj++) {
        var xx2 = right - jj, up = ((right + 1) & 2) === 0, yy2 = up ? size - 1 - vert : vert;
        if (!fn[yy2][xx2] && idx < cw.length * 8) { mod[yy2][xx2] = ((cw[idx >>> 3] >>> (7 - (idx & 7))) & 1) === 1; idx++; }
      }
    }
    var maskOn = function (m, x, y) {
      switch (m) {
        case 0: return (x + y) % 2 === 0; case 1: return y % 2 === 0; case 2: return x % 3 === 0; case 3: return (x + y) % 3 === 0;
        case 4: return (Math.floor(x / 3) + Math.floor(y / 2)) % 2 === 0; case 5: return x * y % 2 + x * y % 3 === 0;
        case 6: return (x * y % 2 + x * y % 3) % 2 === 0; default: return ((x + y) % 2 + x * y % 3) % 2 === 0;
      }
    };
    var applyMask = function (m) { for (var y3 = 0; y3 < size; y3++) for (var x3 = 0; x3 < size; x3++) if (!fn[y3][x3] && maskOn(m, x3, y3)) mod[y3][x3] = !mod[y3][x3]; };
    var penalty = function () {
      var p = 0, dark = 0, y4, x4, run, prev, line;
      var finderLike = function (arr) { var s2 = arr.map(function (v) { return v ? '1' : '0'; }).join(''), c = 0, pos = 0; while ((pos = s2.indexOf('10111010000', pos)) >= 0) { c++; pos++; } pos = 0; while ((pos = s2.indexOf('00001011101', pos)) >= 0) { c++; pos++; } return c; };
      for (y4 = 0; y4 < size; y4++) {
        run = 0; prev = null; line = mod[y4];
        for (x4 = 0; x4 < size; x4++) { if (line[x4] === prev) { run++; if (run === 5) p += 3; else if (run > 5) p++; } else { prev = line[x4]; run = 1; } if (line[x4]) dark++; }
        p += 40 * finderLike(line);
      }
      for (x4 = 0; x4 < size; x4++) {
        run = 0; prev = null; var col = [];
        for (y4 = 0; y4 < size; y4++) { var v = mod[y4][x4]; col.push(v); if (v === prev) { run++; if (run === 5) p += 3; else if (run > 5) p++; } else { prev = v; run = 1; } }
        p += 40 * finderLike(col);
      }
      for (y4 = 0; y4 < size - 1; y4++) for (x4 = 0; x4 < size - 1; x4++) { var c0 = mod[y4][x4]; if (c0 === mod[y4][x4 + 1] && c0 === mod[y4 + 1][x4] && c0 === mod[y4 + 1][x4 + 1]) p += 3; }
      var total = size * size, k2 = Math.ceil(Math.abs(dark * 20 - total * 10) / total) - 1;
      return p + k2 * 10;
    };
    var best = -1, bestP = Infinity;
    for (var m2 = 0; m2 < 8; m2++) { applyMask(m2); formatBits(m2); var pen = penalty(); if (pen < bestP) { bestP = pen; best = m2; } applyMask(m2); }
    applyMask(best); formatBits(best);
    return { size: size, modules: mod, version: ver, ecl: ecl, mask: best, bytes: bytes.length };
  }
  /* the drawing: one path, one square per dark module, on a light ground with the four-module quiet zone the spec asks for */
  function qrPath(qr, cell, quiet) {
    var d = '';
    for (var y = 0; y < qr.size; y++) for (var x = 0; x < qr.size; x++) if (qr.modules[y][x]) d += 'M' + ((x + quiet) * cell) + ' ' + ((y + quiet) * cell) + 'h' + cell + 'v' + cell + 'h-' + cell + 'z';
    return d;
  }
  return { encode: qrEncode, path: qrPath };
})();
  var HUES = ['violet', 'peach', 'green', 'amber', 'blue', 'red', 'teal', 'gray'];

  function cx() { var out = []; for (var i = 0; i < arguments.length; i++) { var a = arguments[i]; if (a) out.push(a); } return out.join(' '); }
  function hueCls(hue) { return hue && HUES.indexOf(hue) >= 0 ? 'cv-hue-' + hue : ''; }
  function omit(obj, keys) { var o = {}; for (var k in obj) if (keys.indexOf(k) < 0) o[k] = obj[k]; return o; }

  /* Icon — a Lucide-style stroke glyph from the set below; size 'md' (15px) | 'sm' (12px) | a number of px */
  function Icon(props) {
    var name = props.name || 'plus', size = props.size || 'md', stroke = props.stroke || 1.75;
    var style = typeof size === 'number' ? Object.assign({ width: size, height: size }, props.style) : props.style;
    var cls = cx('cv-icon', size === 'sm' && 'cv-icon--sm', name === 'spin' && 'cv-spin', props.className);
    return h('svg', { className: cls, style: style, viewBox: '0 0 24 24', fill: 'none', stroke: 'currentColor', strokeWidth: stroke, strokeLinecap: 'round', strokeLinejoin: 'round', 'aria-hidden': props.label ? undefined : 'true', role: props.label ? 'img' : undefined, 'aria-label': props.label, dangerouslySetInnerHTML: { __html: ICONS[name] || ICONS.plus } });
  }
  Icon.names = Object.keys(ICONS);

  /* Tip — wraps an element with a hover tooltip (text hugs, appears under the right edge; left: under the left edge) */
  function Tip(props) {
    return h('span', { className: cx('cv-tip', props.left && 'cv-tip--left', props.className), 'data-tip': props.text, style: props.style }, props.children);
  }

  /* Button — tone names a hue, never a meaning; variant: solid (default) | row | link | word */
  function Button(props) {
    var tone = props.tone || 'neutral', size = props.size || 'md', variant = props.variant || 'solid';
    var label = props.label != null ? props.label : props.children;
    var iconOnly = variant === 'solid' && !!props.icon && (label == null || label === '');
    var rest = omit(props, ['tone', 'size', 'variant', 'icon', 'iconSize', 'label', 'children', 'tip', 'static', 'className']);
    var cls;
    if (variant === 'solid') cls = cx('cv-btn', size === 'sm' && 'cv-btn--sm', tone !== 'neutral' && 'cv-btn--' + tone, iconOnly && 'cv-btn--icon', props.tip && 'cv-tip', props.className);
    else cls = cx('cv-btn--' + variant, props.static && 'cv-btn--static', props.className);
    var icon = props.icon ? h(Icon, { name: props.icon, size: props.iconSize || (variant === 'link' ? 'sm' : 'md'), stroke: 2 }) : null;
    var text = label != null && label !== '' ? h('span', { className: 'cv-btn__t' }, label) : null;
    if (props.static) return h('span', { className: cls, style: props.style }, icon, text);
    return h('button', Object.assign({ type: 'button', className: cls, 'data-tip': props.tip }, rest), icon, text);
  }

  /* IconButton — a ghost square; a hue colours it on hover; confirm is the second-click state with a word */
  function IconButton(props) {
    var rest = omit(props, ['icon', 'label', 'tip', 'hue', 'confirm', 'confirmText', 'size', 'iconSize', 'className']);
    var cls = cx('cv-ibtn', props.hue && 'cv-ibtn--hued', hueCls(props.hue), props.confirm && 'cv-ibtn--confirm', props.size === 'sm' && 'cv-ibtn--sm', props.tip && 'cv-tip', props.className);
    return h('button', Object.assign({ type: 'button', className: cls, 'aria-label': props.label, 'data-tip': props.tip }, rest),
      props.confirm ? (props.confirmText || '确认') : h(Icon, { name: props.icon || 'plus', size: props.iconSize || 'md' }));
  }

  /* IconTile — the small hued square that carries an entity's icon; variant solid | outline | on-tint */
  function IconTile(props) {
    var variant = props.variant || 'solid';
    return h('span', { className: cx('cv-tile', hueCls(props.hue || 'green'), variant === 'outline' && 'cv-tile--outline', variant === 'on-tint' && 'cv-tile--on-tint', props.className), style: props.style, 'aria-hidden': 'true' },
      h(Icon, { name: props.icon || 'tag', stroke: 2 }));
  }

  /* Input — text input or textarea (multiline); size md | sm; mono; invalid */
  function Input(props) {
    var rest = omit(props, ['size', 'mono', 'multiline', 'invalid', 'className']);
    var cls = cx('cv-input', props.size === 'sm' && 'cv-input--sm', props.mono && 'cv-input--mono', props.invalid && 'cv-input--invalid', props.className);
    return h(props.multiline ? 'textarea' : 'input', Object.assign({ className: cls }, props.multiline ? {} : { type: props.type || 'text' }, rest));
  }

  /* InlineEdit — an editable name that looks like text at rest */
  function InlineEdit(props) {
    var rest = omit(props, ['className', 'style']);
    return h('span', { className: cx('cv-name', props.className), style: props.style },
      h('input', Object.assign({ className: 'cv-name__inp', type: 'text' }, rest)),
      h(Icon, { name: 'pencil', size: 'sm', stroke: 2, className: 'cv-name__pen' }));
  }

  /* Checkbox — a native checkbox restyled; children beside it make a clickable row */
  function Checkbox(props) {
    var rest = omit(props, ['className', 'children', 'label']);
    var box = h('input', Object.assign({ type: 'checkbox', className: cx('cv-check', !props.children && props.className), 'aria-label': props.label }, rest));
    if (!props.children) return box;
    return h('label', { className: cx('cv-check-row', props.className) }, box, h('span', null, props.children));
  }

  /* Switch — a two-state toggle; on + onChange(next) */
  function Switch(props) {
    var on = !!props.on;
    return h('button', { type: 'button', role: 'switch', 'aria-checked': on ? 'true' : 'false', 'aria-label': props.label, className: cx('cv-switch', on && 'cv-on', props.className), style: props.style, disabled: props.disabled,
      onClick: function (e) { if (props.onChange) props.onChange(!on, e); } });
  }

  /* Segmented — equal segments with a sliding thumb; items [{value, label, icon}], value, onChange(value); hue colours the thumb */
  function Segmented(props) {
    var items = props.items || [];
    var idx = 0; for (var i = 0; i < items.length; i++) if (items[i].value === props.value) idx = i;
    var icons = items.length > 0 && items.every(function (it) { return !it.label && it.icon; });
    return h('div', { className: cx('cv-seg', icons && 'cv-seg--icons', props.hue && 'cv-seg--hued', hueCls(props.hue), props.className), style: Object.assign({ '--n': items.length || 1, '--i': idx }, props.style || {}), role: 'group', 'aria-label': props['aria-label'], 'data-seg': idx, 'data-n': items.length },
      items.map(function (it, i) {
        return h('button', { key: it.value != null ? it.value : i, type: 'button', className: cx('cv-seg__b', i === idx && 'cv-on', it.tip && 'cv-tip'), 'data-tip': it.tip, 'aria-label': it.label || it.ariaLabel, 'aria-pressed': i === idx ? 'true' : 'false',
          onClick: function (e) { if (props.onChange && i !== idx) props.onChange(it.value, e); } },
          it.icon ? h(Icon, { name: it.icon }) : null, it.label ? h('span', { className: 'cv-seg__t', 'data-t': it.label }, it.label) : null);
      }));
  }

  /* Tabs — the tab bar and the pages it switches, as one piece. items [{value, label, count, hue}] (the bar), value,
     onChange(value), and as children one page per item, in the same order. Every page is rendered, side by side on a
     track the width of the viewport; picking a tab slides the track to that page (400ms, decelerating) so the old page
     leaves as the new one arrives, the way a pager does — pages are already laid out off screen, nothing mounts late.
     The pages stand on one height: the tallest (height 'max', default), the active one's, animated (height 'active'), or a
     fixed px (each page scrolls). motion picks how a switch reads: 'fade' (a plain cross-fade, default), 'slide' (the pager), 'axis' (shared axis: the
     old page fades out a step to one side as the new one fades in from the other), 'roll' (the pages are the faces of an n-sided prism standing on its end — two pages: one card, front
     and back — turning 360/n degrees about the vertical axis per step, the short way round, a later page arriving from
     the right), 'none'. Pages off screen are inert and hidden from assistive tech. The selected tab's plate is one element
     that slides to the tab picked (220ms, measured). Arrow keys move between tabs. No children: just the bar.
     variant 'bar' makes the bar a panel's head: full width, no box of its own, a line under it, the tabs sharing the width. */
  function Tabs(props) {
    var items = props.items || [], React = R();
    var ref = React.useRef(null), thumb = React.useRef(null), live = React.useRef(false), track = React.useRef(null), view = React.useRef(null), trackLive = React.useRef(false);
    var idx = -1, onItem = null; items.forEach(function (it, i) { if (it.value === props.value) { idx = i; onItem = it; } });
    var pages = []; React.Children.forEach(props.children, function (c) { if (c && c.type === React.Fragment) React.Children.forEach(c.props.children, function (cc) { if (cc != null && cc !== false) pages.push(cc); }); else if (c != null && c !== false) pages.push(c); });
    var hasPages = pages.length > 0, fixed = typeof props.height === 'number', fitActive = props.height === 'active';
    var motion = ['fade', 'slide', 'axis', 'roll', 'none'].indexOf(props.motion) >= 0 ? props.motion : 'fade';
    var rollRef = React.useRef({ angle: 0, idx: -1 }), lastMotion = React.useRef(null);
    React.useLayoutEffect(function () {
      var root = ref.current, th = thumb.current; if (!root || !th) return;
      var btn = root.querySelector('.cv-tab.cv-on');
      if (!btn) { th.style.opacity = '0'; return; }
      th.style.opacity = '1'; th.style.width = btn.offsetWidth + 'px'; th.style.transform = 'translateX(' + (btn.offsetLeft - 3) + 'px)';
      // the plate starts moving only after its first placement (inline, since React owns the class list)
      if (!live.current) { live.current = true; requestAnimationFrame(function () { if (thumb.current) thumb.current.style.transition = 'transform .22s cubic-bezier(.4,0,.2,1), width .22s cubic-bezier(.4,0,.2,1), opacity .15s'; }); }
    });
    React.useLayoutEffect(function () {
      var tr = track.current, vw = view.current; if (!tr) return;
      // a change of motion re-lays the pages out: do it with every transition off for a frame, so nothing is seen moving
      var switching = lastMotion.current !== null && lastMotion.current !== motion; lastMotion.current = motion;
      if (switching && vw) { vw.classList.add('cv-tabview--switching'); rollRef.current = { angle: 0, idx: -1 }; requestAnimationFrame(function () { requestAnimationFrame(function () { if (view.current) view.current.classList.remove('cv-tabview--switching'); }); }); }
      // pages sit 8px apart on the track, so the viewport can clip 4px outside its box (room for lips and focus rings) without showing a neighbour
      if (motion === 'slide') tr.style.transform = 'translateX(calc(' + (-100 * Math.max(0, idx)) + '% - ' + (8 * Math.max(0, idx)) + 'px))';
      else if (motion === 'roll') {
        // an n-sided prism on its end: face i sits at i·step about Y, pushed out to the apothem r (from the page width); the
        // track turns so face idx faces front — a negative turn brings the face on the right round to the front
        var n = Math.max(1, tr.children.length), step = 360 / n, st = rollRef.current, W = 0;
        for (var i = 0; i < tr.children.length; i++) W = Math.max(W, tr.children[i].offsetWidth);
        var r = n > 2 ? (W / 2) / Math.tan(Math.PI / n) : 0, target = -Math.max(0, idx) * step;
        if (st.idx >= 0) { var cur = ((st.angle % 360) + 360) % 360, tgt = ((target % 360) + 360) % 360, d = tgt - cur; if (d > 180) d -= 360; if (d < -180) d += 360; st.angle += d; } else st.angle = target;
        st.idx = idx;
        tr.style.transform = 'translateZ(' + (-r) + 'px) rotateY(' + st.angle + 'deg)';
        for (var j = 0; j < tr.children.length; j++) tr.children[j].style.transform = 'rotateY(' + (j * step) + 'deg) translateZ(' + r + 'px)';
      } else { tr.style.transform = ''; for (var k = 0; k < tr.children.length; k++) tr.children[k].style.transform = ''; }
      if (fitActive && vw) { var pane = tr.children[Math.max(0, idx)]; if (pane) vw.style.height = pane.offsetHeight + 'px'; }
      var trackTransition = motion === 'roll' ? 'transform .55s cubic-bezier(.4,0,.2,1)' : 'transform .4s cubic-bezier(.22,.61,.36,1)';
      if (trackLive.current) tr.style.transition = trackTransition;
      else { trackLive.current = true; requestAnimationFrame(function () { if (track.current) track.current.style.transition = trackTransition; if (view.current && fitActive) view.current.style.transition = 'height .3s cubic-bezier(.4,0,.2,1)'; }); }
    });
    var pick = function (i, e) { if (props.onChange && items[i] && i !== idx) props.onChange(items[i].value, e); };
    var onKey = function (e) {
      var n = items.length; if (!n) return; var to = -1;
      if (e.key === 'ArrowRight') to = (idx + 1) % n; else if (e.key === 'ArrowLeft') to = (idx - 1 + n) % n; else if (e.key === 'Home') to = 0; else if (e.key === 'End') to = n - 1;
      if (to < 0) return; e.preventDefault(); pick(to, e);
      var btns = ref.current ? ref.current.querySelectorAll('.cv-tab') : null; if (btns && btns[to]) btns[to].focus();
    };
    var bar = h('div', { ref: ref, className: cx('cv-tabs', props.variant === 'bar' && 'cv-tabs--bar', !hasPages && props.className), style: hasPages ? undefined : props.style, role: 'tablist', 'aria-label': props['aria-label'], onKeyDown: onKey },
      h('span', { ref: thumb, className: cx('cv-tabs__thumb', onItem && onItem.hue && 'cv-tabs__thumb--hued', onItem ? hueCls(onItem.hue) : null), 'aria-hidden': 'true' }),
      items.map(function (it, i) {
        var on = i === idx;
        return h('button', { key: it.value != null ? it.value : i, type: 'button', role: 'tab', 'aria-selected': on ? 'true' : 'false', tabIndex: on || (idx < 0 && i === 0) ? 0 : -1, className: cx('cv-tab', on && 'cv-on', it.hue && 'cv-tab--hued', hueCls(it.hue)),
          onClick: function (e) { pick(i, e); } },
          h('span', { className: 'cv-tab__t', 'data-t': it.label }, it.label), it.count != null ? h('span', { className: 'cv-tab__n' }, it.count) : null);
      }));
    if (!hasPages) return bar;
    return h('div', { className: cx('cv-tabs-view', props.className), style: props.style },
      bar,
      h('div', { ref: view, className: cx('cv-tabview', 'cv-tabview--' + motion, fixed && 'cv-tabview--fixed', fitActive && 'cv-tabview--fit'), style: fixed ? { height: props.height + 'px' } : undefined },
        h('div', { ref: track, className: 'cv-tabview__track' },
          pages.map(function (pg, i) {
            var on = i === idx;
            return h('div', { key: items[i] && items[i].value != null ? items[i].value : i, className: cx('cv-tabview__pane', on && 'cv-on', !on && (i < idx ? 'cv-tabview__pane--before' : 'cv-tabview__pane--after'), props.panelClassName), role: 'tabpanel', 'aria-hidden': on ? 'false' : 'true', inert: on ? undefined : '' }, pg);
          }))));
  }

  /* Dropdown — the trigger only; the Menu is positioned by the consumer. size md | sm; quiet; action (+ instead of chevron);
     mono; block (full width); state warn | block; open */
  function Dropdown(props) {
    var rest = omit(props, ['label', 'children', 'size', 'quiet', 'caret', 'mono', 'block', 'state', 'open', 'className']);
    var cls = cx('cv-dd', props.size === 'sm' && 'cv-dd--sm', props.quiet && 'cv-dd--quiet', props.caret === 'plus' && 'cv-dd--caret-plus', props.mono && 'cv-dd--mono', props.block && 'cv-dd--block',
      props.state === 'warn' && 'cv-dd--warn', props.state === 'error' && 'cv-dd--error', props.open && 'cv-dd--open', props.className);
    return h('button', Object.assign({ type: 'button', className: cls, 'aria-haspopup': 'listbox', 'aria-expanded': props.open ? 'true' : 'false' }, rest),
      props.caret === 'plus' ? h(Icon, { name: 'plus', size: 'sm', stroke: 2, className: 'cv-dd__p' }) : null,
      h('span', { className: 'cv-dd__v' }, props.label != null ? props.label : props.children),
      props.caret === 'plus' ? null : h(Icon, { name: 'chevD', size: 'sm', stroke: 2, className: 'cv-dd__c' }));
  }

  /* Menu — a listbox: items [{label, hint, note, selected, onSelect, disabled}]; mono; direction up|down, align left|right;
     arrow keys move focus, Enter/Space select, Escape calls onClose */
  function Menu(props) {
    var items = props.items || [], React = R();
    var ref = React.useRef(null);
    React.useEffect(function () {
      if (!props.autoFocus || !ref.current) return;
      var el = ref.current.querySelector('.cv-mi--on') || ref.current.querySelector('.cv-mi');
      if (el) { try { el.focus({ preventScroll: true }); } catch (e) { el.focus(); } }
    }, [props.autoFocus]);
    function onKey(e) {
      var root = ref.current; if (!root) return;
      var all = Array.prototype.slice.call(root.querySelectorAll('.cv-mi:not([disabled])'));
      var i = all.indexOf(document.activeElement);
      if (e.key === 'ArrowDown') { e.preventDefault(); (all[i + 1] || all[0]) && (all[i + 1] || all[0]).focus(); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); (all[i - 1] || all[all.length - 1]) && (all[i - 1] || all[all.length - 1]).focus(); }
      else if (e.key === 'Home') { e.preventDefault(); all[0] && all[0].focus(); }
      else if (e.key === 'End') { e.preventDefault(); all[all.length - 1] && all[all.length - 1].focus(); }
      else if (e.key === 'Escape') { e.preventDefault(); if (props.onClose) props.onClose(e); }
      if (props.onKeyDown) props.onKeyDown(e);
    }
    return h('div', { ref: ref, className: cx('cv-menu', props.mono && 'cv-menu--mono', props.direction === 'up' && 'cv-menu--up', props.align === 'right' && 'cv-menu--right', props.className), style: props.style, role: 'listbox', 'aria-label': props['aria-label'], onKeyDown: onKey },
      items.map(function (it, i) {
        return h('button', { key: it.value != null ? it.value : i, type: 'button', role: 'option', 'aria-selected': it.selected ? 'true' : 'false', disabled: it.disabled, className: cx('cv-mi', it.selected && 'cv-mi--on'),
          onClick: function (e) { if (it.onSelect) it.onSelect(it.value, e); if (props.onSelect) props.onSelect(it.value, it, e); } },
          h('span', { className: 'cv-mi__l' }, it.label),
          it.hint ? h('span', { className: 'cv-mi__hint' }, it.hint) : null,
          it.note ? h('span', { className: 'cv-mi__note' }, it.note) : null,
          it.selected ? h(Icon, { name: 'check', stroke: 2.25 }) : null);
      }));
  }

  /* GroupMenu — a listbox whose items come in groups: groups [{label, head, items: [{value, label, hint, checked,
     disabled, onSelect}]}]. A group with a label sits under a small heading with its items one step in; a group with a
     `head` (an item like the others) is topped by that item instead — the one that stands for the whole group — with
     its items hanging under it; groups are parted by a hairline. `multiple` makes it a set of checks: every item carries a box (checked true | false | 'mixed') and a
     pick toggles it while the menu stays open — the consumer keeps the state and closes it. Without `multiple` the
     chosen item is bold with a tick, as in Menu. Arrow keys move focus across the groups, Enter / Space pick, Escape
     calls onClose. Like Menu it does not place itself: the consumer gives position / left / top in style */
  function GroupMenu(props) {
    var groups = props.groups || [], multi = !!props.multiple, React = R();
    var ref = React.useRef(null);
    React.useEffect(function () {
      if (!props.autoFocus || !ref.current) return;
      var el = ref.current.querySelector('.cv-mi--on') || ref.current.querySelector('.cv-mi');
      if (el) { try { el.focus({ preventScroll: true }); } catch (e) { el.focus(); } }
    }, [props.autoFocus]);
    function onKey(e) {
      var root = ref.current; if (!root) return;
      var all = Array.prototype.slice.call(root.querySelectorAll('.cv-mi:not([disabled])'));
      var i = all.indexOf(document.activeElement);
      if (e.key === 'ArrowDown') { e.preventDefault(); (all[i + 1] || all[0]) && (all[i + 1] || all[0]).focus(); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); (all[i - 1] || all[all.length - 1]) && (all[i - 1] || all[all.length - 1]).focus(); }
      else if (e.key === 'Home') { e.preventDefault(); all[0] && all[0].focus(); }
      else if (e.key === 'End') { e.preventDefault(); all[all.length - 1] && all[all.length - 1].focus(); }
      else if (e.key === 'Escape') { e.preventDefault(); if (props.onClose) props.onClose(e); }
      if (props.onKeyDown) props.onKeyDown(e);
    }
    return h('div', { ref: ref, className: cx('cv-menu', 'cv-gmenu', multi && 'cv-gmenu--multi', props.direction === 'up' && 'cv-menu--up', props.align === 'right' && 'cv-menu--right', props.className), style: props.style, role: 'listbox', 'aria-multiselectable': multi ? 'true' : undefined, 'aria-label': props['aria-label'], onKeyDown: onKey },
      groups.map(function (g, gi) {
        var opt = function (it, i, cls) {
          var on = it.checked === true, mixed = it.checked === 'mixed';
          return h('button', { key: it.value != null ? it.value : i, type: 'button', role: 'option', 'aria-selected': on ? 'true' : 'false', 'aria-checked': multi ? (mixed ? 'mixed' : on ? 'true' : 'false') : undefined, disabled: it.disabled, className: cx('cv-mi', on && 'cv-mi--on', cls),
            onClick: function (e) { if (it.onSelect) it.onSelect(it.value, e); if (props.onSelect) props.onSelect(it.value, it, e); } },
            multi ? h('span', { className: cx('cv-gmenu__box', on && 'cv-on', mixed && 'cv-mixed'), 'aria-hidden': 'true' }, on ? h(Icon, { name: 'check', stroke: 3 }) : mixed ? h('span', { className: 'cv-gmenu__dash' }) : null) : null,
            h('span', { className: 'cv-mi__l' }, it.label),
            it.hint ? h('span', { className: 'cv-mi__hint' }, it.hint) : null,
            !multi && on ? h(Icon, { name: 'check', stroke: 2.25 }) : null);
        };
        /* the top of a group: `head` — an item of its own that stands for the whole group (pick it and you pick them
           all), its items hanging under it — or, without one, `label`, a heading that only names the group */
        var name = g.label || (g.head && typeof g.head.label === 'string' ? g.head.label : undefined);
        return h('div', { key: gi, className: cx('cv-gmenu__sec', (g.label || g.head) && 'cv-gmenu__sec--named', g.head && 'cv-gmenu__sec--tree'), role: 'group', 'aria-label': name },
          g.head ? opt(g.head, 'head', 'cv-gmenu__hd') : g.label ? h('div', { className: 'cv-gmenu__h', 'aria-hidden': 'true' }, g.label) : null,
          (g.items || []).map(function (it, i) { return opt(it, i); }));
      }));
  }

  /* Label — 18px. tier: solid (a reference: pastel + edge + soft ink), outline (a fact: mono caps), status (a condition:
     soft tint + hue text, icon optional), neutral (grey), text (no box, a word with a spinner) */
  function Label(props) {
    var tier = props.tier || 'solid', hue = props.hue || (tier === 'neutral' ? 'gray' : 'violet');
    var cls = cx('cv-label', 'cv-label--' + tier, tier !== 'neutral' && tier !== 'text' && hueCls(hue), props.dashed && 'cv-label--dashed', props.soft && 'cv-label--soft', props.tall && 'cv-label--tall',
      props.mono && 'cv-label--mono', props.strike && 'cv-label--strike', props.lift && 'cv-label--lift', props.tip && 'cv-tip', props.onClick && 'cv-label--btn', props.className);
    var icon = props.icon ? h(Icon, { name: props.icon, size: 'sm', stroke: props.icon === 'checkCircle' ? 2.25 : 2 }) : null;
    var attrs = { className: cls, style: props.style, 'data-tip': props.tip, title: props.title };
    if (props.onClick) return h('button', Object.assign({ type: 'button', onClick: props.onClick }, attrs), icon, props.children);
    return h('span', attrs, icon, props.children);
  }

  /* Chip — 24px, a member of a list. variant plain | solid | dashed | mono | more; hue for solid/dashed; onClick; onRemove */
  function Chip(props) {
    var variant = props.variant || 'plain';
    var solid = variant === 'solid' || variant === 'dashed';
    var cls = cx('cv-chip', solid && 'cv-chip--solid', variant === 'dashed' && 'cv-chip--dashed', variant === 'mono' && 'cv-chip--mono', variant === 'more' && 'cv-chip--more',
      solid && hueCls(props.hue || 'green'), props.onClick && 'cv-chip--btn', props.onRemove && 'cv-chip--removable', props.className);
    var x = props.onRemove ? h('button', { type: 'button', className: 'cv-chip__x', 'aria-label': props.removeLabel || '移除', onClick: function (e) { e.stopPropagation(); props.onRemove(e); } }, h(Icon, { name: 'x', size: 'sm', stroke: 2 })) : null;
    if (props.onClick) return h('button', { type: 'button', className: cls, style: props.style, onClick: props.onClick, title: props.title }, props.children, x);
    return h('span', { className: cls, style: props.style, title: props.title }, props.children, x);
  }

  /* Count — a bare number; a hue colours it and makes it bold; large for card titles */
  function Count(props) {
    var n = props.n == null ? 0 : props.n;
    var cls = cx('cv-count', props.large && 'cv-count--lg', props.locate && 'cv-count--locate', props.hue && 'cv-count--hued', hueCls(props.hue), props.tip && 'cv-tip', props.className);
    var attrs = { className: cls, 'data-tip': props.tip, 'aria-label': props['aria-label'] || props.tip, style: props.style };
    /* locate: the number is a way to go and see what it counts — a target mark before it, a control's edge and face */
    var mark = props.locate ? h(Icon, { name: 'locate', size: 'sm', stroke: 2 }) : null;
    if (props.onClick) return h('button', Object.assign({ type: 'button', onClick: props.onClick }, attrs), mark, n);
    return h('span', attrs, mark, n);
  }

  /* Card — the container recipe. variant default | clip | tint (with hue) | code | panel */
  function Card(props) {
    var variant = props.variant || 'default';
    var cls = cx('cv-card', variant === 'clip' && 'cv-card--clip', variant === 'tint' && 'cv-card--tint', variant === 'tint' && hueCls(props.hue || 'green'), variant === 'code' && 'cv-card--code', variant === 'panel' && 'cv-card--panel', props.className);
    return h(props.as || 'div', { className: cls, style: props.style, id: props.id }, props.children);
  }

  /* QrCode — a value drawn as a QR code: an inline SVG, dark modules on white with the four-module quiet zone, black on
     white whatever the theme (a scanner wants contrast, not a palette). size is the rendered width in px; level the error
     correction (L 7% · M 15% · Q 25% · H 30%, more correction = bigger code); a value too long for the level draws an empty
     box with data-overflow (and the overflow text, if given). QrCode.encode(value, level) gives the matrix itself
     ({ size, modules, version, mask, bytes } or null) for a caption or another drawing. */
  function QrCode(props) {
    var React = R(), value = props.value == null ? '' : String(props.value), level = props.level || 'M';
    var qr = React.useMemo(function () { return QR.encode(value, level); }, [value, level]);
    var size = props.size || 240, quiet = props.quiet == null ? 4 : props.quiet;
    if (!qr) return h('div', { className: cx('cv-qr', 'cv-qr--overflow', props.className), style: Object.assign({ width: size, height: size }, props.style || {}), 'data-overflow': 'true', role: 'img', 'aria-label': props['aria-label'] || '' }, props.overflow || null);
    var px = (qr.size + quiet * 2) * 4;
    return h('svg', { className: cx('cv-qr', props.className), style: props.style, viewBox: '0 0 ' + px + ' ' + px, width: size, height: size, role: 'img', 'aria-label': props['aria-label'] || '', shapeRendering: 'crispEdges', 'data-version': qr.version, 'data-modules': qr.size },
      h('rect', { className: 'cv-qr__bg', width: px, height: px }), h('path', { className: 'cv-qr__ink', d: QR.path(qr, 4, quiet) }));
  }
  QrCode.encode = function (value, level) { return QR.encode(value == null ? '' : String(value), level || 'M'); };

  /* SideNav — a sidebar of destinations. mode wide (icon + label, header with title) | narrow (icons only, labels in tips)
     | hidden (folded away, width 0); the width animates between them and the icon column never moves. The header row
     carries an icon, the title and, at its right end, the fold toggle (wide ↔ narrow); folding, the toggle rides the
     shrinking edge in and settles on the icon column where the header icon was (that one fades out), so the narrow rail
     opens from its top. The consumer re-opens a hidden one from outside. A plate slides to the chosen item;
     ↑ / ↓ / Home / End move the choice. An item's icon is a glyph (`icon`) or a picture (`image`, an app icon: 20px,
     rounded); one with neither shows its initial. `iconSize` widens the icon column (default 20): pictures fill it,
     glyphs stay centred on it, and the narrow rail widens to match. A picture with `tint` is a mask painted in the
     item's text colour (a line icon that follows the theme and the chosen state), not a coloured image. Its second line is `sub` (small mono text) or `tags`
     ([{text, hue?, soft?}], a row of labels — platforms, say; solid when given a hue, neutral grey without, soft for
     the ghost look); the floating
     label in narrow mode carries the same. Items may also come in `groups` ([{key?, label?, icon?, pin?: 'bottom', items}]):
     groups after the first are parted by a hairline (dashed when `pin: 'bottom'`, which pushes that group to the bottom of
     the list), and a named group carries an overline heading in wide mode that collapses cleanly in narrow mode. */
  function SideNav(props) {
    var React = R(), hasGroups = Array.isArray(props.groups) && props.groups.length > 0;
    var groups = hasGroups ? props.groups : null, items = [];
    if (hasGroups) groups.forEach(function (g) { (g.items || []).forEach(function (it) { items.push(it); }); });
    else items = props.items || [];
    var mode = ['wide', 'narrow', 'hidden'].indexOf(props.mode) >= 0 ? props.mode : 'wide';
    var ref = React.useRef(null), plate = React.useRef(null), live = React.useRef(false), prevMode = React.useRef(mode), modeRaf = React.useRef(0);
    var idx = -1; items.forEach(function (it, i) { if (it.value === props.value) idx = i; });
    /* narrow mode: the label floats beside the hovered or focused item, outside the list's clipping (a portal to the body) */
    var fly = React.useState(null), setFly = fly[1];
    var showFly = function (it, el) { var r = el.getBoundingClientRect(); setFly({ text: it.label, sub: it.sub, tags: it.tags, top: r.top + r.height / 2, left: r.right + 8 }); };
    var hideFly = function () { setFly(null); };
    React.useEffect(function () { if (mode !== 'narrow') setFly(null); }, [mode]);
    React.useEffect(function () { return function () { if (modeRaf.current) cancelAnimationFrame(modeRaf.current); }; }, []);
    React.useLayoutEffect(function () {
      var root = ref.current, pl = plate.current; if (!root || !pl) return;
      var sync = function () {
        var r = ref.current, p = plate.current; if (!r || !p) return;
        var b = r.querySelector('.cv-snav__item.cv-on');
        if (!b || mode === 'hidden') { p.style.opacity = '0'; return; }
        p.style.opacity = '1'; p.style.height = b.offsetHeight + 'px'; p.style.transform = 'translateY(' + b.offsetTop + 'px)';
      };
      var fullTr = 'width .24s cubic-bezier(.4,0,.2,1), transform .22s cubic-bezier(.4,0,.2,1), height .22s cubic-bezier(.4,0,.2,1), opacity .15s';
      var foldTr = 'width .24s cubic-bezier(.4,0,.2,1), opacity .15s';
      if (!live.current) {
        sync(); live.current = true; prevMode.current = mode;
        requestAnimationFrame(function () { if (plate.current) plate.current.style.transition = fullTr; });
        return;
      }
      if (prevMode.current !== mode) {
        prevMode.current = mode;
        if (modeRaf.current) cancelAnimationFrame(modeRaf.current);
        pl.style.transition = foldTr;
        sync();
        var t0 = typeof performance !== 'undefined' ? performance.now() : Date.now();
        var tick = function () {
          sync();
          var now = typeof performance !== 'undefined' ? performance.now() : Date.now();
          if (now - t0 < 280) modeRaf.current = requestAnimationFrame(tick);
          else { modeRaf.current = 0; if (plate.current) plate.current.style.transition = fullTr; }
        };
        modeRaf.current = requestAnimationFrame(tick);
      } else {
        if (!modeRaf.current) pl.style.transition = fullTr;
        sync();
      }
    });
    var pick = function (i, e) { if (props.onChange && items[i] && !items[i].disabled && i !== idx) props.onChange(items[i].value, e); };
    var onKey = function (e) {
      var n = items.length; if (!n) return;
      var next = idx;
      if (e.key === 'ArrowDown') next = (idx + 1) % n; else if (e.key === 'ArrowUp') next = (idx - 1 + n) % n; else if (e.key === 'Home') next = 0; else if (e.key === 'End') next = n - 1; else return;
      e.preventDefault(); pick(next, e);
      var btns = ref.current ? ref.current.querySelectorAll('.cv-snav__item') : []; if (btns[next]) btns[next].focus();
    };
    var narrow = mode === 'narrow';
    /* the fold toggle sits at the right end of the header row (a tip below it); narrow, it has slid onto the icon
       column and its label floats beside it like the items' */
    var toggle = props.toggle !== false && props.onModeChange ? h('button', { type: 'button', className: cx('cv-snav__tg', !narrow && 'cv-tip'), 'data-tip': narrow ? undefined : '收起侧栏', 'aria-label': narrow ? '展开侧栏' : '收起侧栏', onClick: function (e) { props.onModeChange(narrow ? 'wide' : 'narrow', e); },
      onMouseEnter: narrow ? function (e) { showFly({ label: '展开侧栏' }, e.currentTarget); } : undefined, onMouseLeave: narrow ? hideFly : undefined, onFocus: narrow ? function (e) { showFly({ label: '展开侧栏' }, e.currentTarget); } : undefined, onBlur: narrow ? hideFly : undefined },
      h(Icon, { name: 'panelLeft' })) : null;
    var header = (props.title || props.icon || toggle) ? h('div', { className: 'cv-snav__h' },
      props.icon ? h('span', { className: 'cv-snav__ico' }, h(Icon, { name: props.icon })) : null,
      props.title ? h('span', { className: 'cv-snav__title' }, props.title) : null,
      toggle) : null;
    var ico = Math.max(16, +props.iconSize || 20), narrowW = props.narrowWidth || (ico + 32), wideW = props.width || 220;
    var padX = Math.max(0, (narrowW - ico) / 2);
    var width = mode === 'hidden' ? 0 : narrow ? narrowW : wideW;
    var renderItem = function (it, i) {
      var on = i === idx, label = it.label, act = it.action;
      var btn = h('button', { key: act ? undefined : it.value, type: 'button', className: cx('cv-snav__item', on && 'cv-on', it.disabled && 'cv-snav__item--off'), 'aria-label': narrow ? String(label) : undefined, 'aria-current': on ? 'page' : undefined, disabled: !!it.disabled, tabIndex: on || (idx < 0 && i === 0) ? 0 : -1, onClick: function (e) { pick(i, e); },
        onMouseEnter: narrow ? function (e) { showFly(it, e.currentTarget); } : undefined, onMouseLeave: narrow ? hideFly : undefined, onFocus: narrow ? function (e) { showFly(it, e.currentTarget); } : undefined, onBlur: narrow ? hideFly : undefined },
        h('span', { className: 'cv-snav__ico' }, it.image ? (it.tint ? h('span', { className: 'cv-snav__img cv-snav__img--tint', style: { '--img': 'url("' + it.image + '")' }, 'aria-hidden': 'true' }) : h('img', { className: 'cv-snav__img', src: it.image, alt: '', draggable: false })) : it.icon ? h(Icon, { name: it.icon }) : h('span', { className: 'cv-snav__initial' }, String(label || '?').trim().charAt(0))),
        h('span', { className: 'cv-snav__body' },
          h('span', { className: 'cv-snav__t' }, h('span', { className: 'cv-snav__label' }, label), it.tags && it.tags.length ? tagRow(it.tags) : it.sub ? h('span', { className: 'cv-snav__sub' }, it.sub) : null),
          it.count != null ? h('span', { className: 'cv-snav__count' }, it.count) : null));
      if (!act) return btn;
      var tip = act.tip === false ? undefined : (act.tip || act.label);
      return h('div', { key: it.value, className: 'cv-snav__row' },
        btn,
        h('button', { type: 'button', className: cx('cv-snav__act', !narrow && tip && 'cv-tip'), 'data-tip': narrow ? undefined : tip, 'aria-label': act.label, tabIndex: narrow ? -1 : 0,
          onClick: function (e) { e.stopPropagation(); if (act.onClick) act.onClick(e); } },
          h(Icon, { name: act.icon || 'sliders', size: 'sm' })));
    };
    var cursor = 0;
    return h('nav', { ref: ref, className: cx('cv-snav', 'cv-snav--' + mode, props.className), style: Object.assign({ width: width, '--snav-ico': ico + 'px', '--snav-pad': padX + 'px', '--snav-wide': wideW + 'px', '--snav-w': (mode === 'hidden' ? narrowW : width) + 'px' }, props.style || {}), 'aria-label': props['aria-label'] || props.title, 'aria-hidden': mode === 'hidden' ? 'true' : undefined, inert: mode === 'hidden' ? '' : undefined, onKeyDown: onKey },
      h('div', { className: 'cv-snav__in', style: { width: wideW } },
        header,
        h('div', { className: 'cv-snav__list' },
          h('span', { ref: plate, className: 'cv-snav__plate', 'aria-hidden': 'true' }),
          hasGroups ? groups.map(function (g, gi) {
            var list = g.items || [], pinned = g.pin === 'bottom', named = g.label != null && g.label !== '';
            return h('div', { key: g.key != null ? g.key : gi, className: cx('cv-snav__grp', named && 'cv-snav__grp--named', pinned && 'cv-snav__grp--end'), role: 'group', 'aria-label': typeof g.label === 'string' ? g.label : undefined },
              pinned ? h('span', { className: 'cv-snav__rule', 'aria-hidden': 'true' }) : (gi > 0 ? h('span', { className: 'cv-snav__sep', 'aria-hidden': 'true' }) : null),
              named ? h('div', { className: 'cv-snav__gh', 'aria-hidden': 'true' },
                g.icon ? h('span', { className: 'cv-snav__gh-i' }, h(Icon, { name: g.icon, size: 'sm' })) : null,
                h('span', { className: 'cv-snav__gh-t' }, g.label)) : null,
              list.map(function (it) { var i = cursor++; return renderItem(it, i); }));
          }) : items.map(renderItem)),
        props.children ? h('div', { className: 'cv-snav__foot' }, props.children) : null),
      fly[0] && narrow ? flyTip(fly[0], ref.current) : null);
  }
  function tagRow(tags) {
    /* a tag with a hue is a solid label; one without is the quiet neutral grey */
    return h('span', { className: 'cv-snav__tags' }, tags.map(function (t, i) { return h(Label, { key: i, tier: t.hue ? 'solid' : 'neutral', hue: t.hue, soft: !!t.soft }, t.text); }));
  }
  /* the floating label lives outside the nav's clipping: a portal into the nearest themed ancestor (so it keeps the theme) */
  function flyTip(f, from) {
    var node = h('span', { className: 'cv-snav__fly', role: 'tooltip', style: { top: f.top, left: f.left } }, h('span', { className: 'cv-snav__fly-t' }, f.text), f.tags && f.tags.length ? tagRow(f.tags) : f.sub ? h('span', { className: 'cv-snav__fly-s' }, f.sub) : null);
    var RD = window.ReactDOM, host = from && from.closest ? (from.closest('[data-theme]') || document.body) : (typeof document !== 'undefined' ? document.body : null);
    return RD && RD.createPortal && host ? RD.createPortal(node, host) : node;
  }

  var api = { Icon: Icon, Tip: Tip, Button: Button, IconButton: IconButton, IconTile: IconTile, Input: Input, InlineEdit: InlineEdit, Checkbox: Checkbox, Switch: Switch,
    Segmented: Segmented, Tabs: Tabs, Dropdown: Dropdown, Menu: Menu, GroupMenu: GroupMenu, Label: Label, Chip: Chip, Count: Count, Card: Card, QrCode: QrCode, SideNav: SideNav, icons: ICONS, hues: HUES };
  window.Convertor = Object.assign(window.Convertor || {}, api);
})();

