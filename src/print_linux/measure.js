// Measures the print page for paper (`render.rs`), in CSS pixels from the document's top
// left: how wide and tall it is, what must not be cut between pages (each line of text,
// pictures, and blocks that ask to stay whole or with what follows), and each visible word
// and link, for the PDF's text layer and its links. Emails sit in shadow roots, so those are
// walked too. Run by the app; the page's own scripts never run. Answers JSON.
(function () {
  var root = document.scrollingElement || document.documentElement;
  var body = document.body;
  var sx = window.scrollX, sy = window.scrollY;
  var out = {
    w: Math.max(root.scrollWidth, body ? body.scrollWidth : 0),
    // The document's own height, not the view's (which scrollHeight never goes under).
    h: Math.max(document.documentElement.getBoundingClientRect().bottom + window.scrollY,
                body ? body.getBoundingClientRect().bottom + window.scrollY : 0),
    lines: [], keep: [], after: [], words: [], links: []
  };
  var round = function (n) { return Math.round(n * 100) / 100; };
  var range = document.createRange();
  var skip = { STYLE: 1, SCRIPT: 1, TEMPLATE: 1, HEAD: 1, TITLE: 1, NOSCRIPT: 1, META: 1, LINK: 1 };
  var whole = { IMG: 1, SVG: 1, svg: 1, VIDEO: 1, CANVAS: 1, PICTURE: 1, OBJECT: 1, EMBED: 1,
                INPUT: 1, BUTTON: 1, SELECT: 1, TEXTAREA: 1 };
  // Whether text in `el` can be seen: shown, not transparent, not zero-sized. Hidden
  // preheaders and tracking text stay out of the text layer.
  var seen = new Map();
  var visible = function (el) {
    if (!el || el.nodeType !== 1) return true;
    if (seen.has(el)) return seen.get(el);
    var cs = getComputedStyle(el);
    var ok = cs.visibility === 'visible' && parseFloat(cs.opacity) > 0 &&
      cs.color !== 'rgba(0, 0, 0, 0)' && cs.color !== 'transparent' &&
      parseFloat(cs.fontSize) >= 1;
    if (ok) {
      var parent = el.parentNode;
      if (parent && parent.nodeType === 11) parent = parent.host;
      ok = visible(parent);
    }
    seen.set(el, ok);
    return ok;
  };
  var box = function (r) { return [round(r.top + sy), round(r.bottom + sy)]; };
  var stack = [document.documentElement];
  while (stack.length) {
    var node = stack.pop();
    if (node.nodeType === 3) {
      var text = node.data;
      if (!/\S/.test(text)) continue;
      var el = node.parentNode;
      if (el && el.nodeType === 11) el = el.host;
      range.selectNodeContents(node);
      var rects = range.getClientRects();
      for (var i = 0; i < rects.length; i++) {
        var r = rects[i];
        if (r.width >= 1 && r.height >= 1) out.lines.push(box(r));
      }
      if (!visible(el)) continue;
      var size = parseFloat(getComputedStyle(el).fontSize);
      var word = /\S+/g, m;
      while ((m = word.exec(text))) {
        range.setStart(node, m.index);
        range.setEnd(node, m.index + m[0].length);
        var b = range.getBoundingClientRect();
        if (b.width < 1 || b.height < 1) continue;
        out.words.push([round(b.left + sx), round(b.top + sy), round(b.width), round(b.height),
                        round(size), m[0]]);
      }
      continue;
    }
    if (node.nodeType !== 1 && node.nodeType !== 11) continue;
    if (node.nodeType === 1) {
      if (skip[node.tagName]) continue;
      var cs = getComputedStyle(node);
      if (cs.display === 'none') continue;
      if (whole[node.tagName]) {
        var rb = node.getBoundingClientRect();
        if (rb.height >= 1) out.keep.push(box(rb));
        if (node.tagName !== 'BUTTON') continue;
      }
      var inside = cs.breakInside || cs.pageBreakInside;
      if (inside === 'avoid' || inside === 'avoid-page') {
        var ri = node.getBoundingClientRect();
        if (ri.height >= 1) out.keep.push(box(ri));
      }
      var after = cs.breakAfter || cs.pageBreakAfter;
      if (after === 'avoid' || after === 'avoid-page') {
        var ra = node.getBoundingClientRect();
        if (ra.height >= 1) out.after.push(box(ra));
      }
      if (node.tagName === 'A' && node.href && /^(https?|mailto):/i.test(node.href)) {
        var lr = node.getClientRects();
        for (var j = 0; j < lr.length; j++) {
          var l = lr[j];
          if (l.width >= 1 && l.height >= 1)
            out.links.push([round(l.left + sx), round(l.top + sy), round(l.width), round(l.height), node.href]);
        }
      }
    }
    // Children last first, so the walk (and the words) go in reading order; an email's
    // shadow root before them.
    for (var c = node.childNodes.length - 1; c >= 0; c--) stack.push(node.childNodes[c]);
    if (node.shadowRoot) stack.push(node.shadowRoot);
  }
  return JSON.stringify(out);
})()
