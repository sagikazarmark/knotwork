// Diagnostic only. Serialized into the browser; keep this function self-contained.
// Counts successful API calls, not MutationObserver records or native VDOM edits.
export function installSvgProfile() {
  const selector = '[data-testid=canvas-wrap] svg.canvas path';
  type Write = { node: Element; method: string; attribute: string; connected: boolean; changed: boolean };
  let active = false;
  let before = new Set<Element>();
  let seen = new Set<Element>();
  let writes: Write[] = [];
  const canvasSelector = '[data-testid=canvas-wrap] svg.canvas';
  let children = new Map<Node, Set<Node>>();
  let canvasNodes = new Set<Node>();
  const paths = () => new Set(document.querySelectorAll(selector));
  const link = (parent: Node, child: Node) => {
    const descendants = children.get(parent) ?? new Set<Node>();
    descendants.add(child); children.set(parent, descendants);
  };
  const rememberTree = (node: Node) => {
    if (node instanceof Element && node.matches(canvasSelector)) canvasNodes.add(node);
    for (const child of node.childNodes) {
      link(node, child); rememberTree(child);
    }
  };
  const collect = (records: MutationRecord[]) => {
    // Delivery sees final DOM ancestry: an emptied, removed group no longer
    // reveals its transient paths. Preserve both added and removed edges,
    // across deliveries, and resolve historical containment at end().
    for (const r of records) {
      const target = r.target instanceof Element ? r.target : r.target.parentElement;
      if (target?.closest(canvasSelector)) canvasNodes.add(r.target);
      for (const node of [...r.addedNodes, ...r.removedNodes]) {
        link(r.target, node); rememberTree(node);
      }
    }
  };
  const observer = new MutationObserver(collect);
  const originals = new Map<string, Function>();
  for (const method of ['setAttribute', 'setAttributeNS', 'removeAttribute', 'removeAttributeNS']) {
    const original = (Element.prototype as any)[method];
    originals.set(method, original);
    (Element.prototype as any)[method] = function (...args: any[]) {
      if (!active || this.namespaceURI !== 'http://www.w3.org/2000/svg' || this.localName !== 'path') {
        return original.apply(this, args);
      }
      const ns = method.endsWith('NS') ? (args[0] || null) : null;
      const name = String(args[method.endsWith('NS') ? 1 : 0]);
      // setAttributeNS accepts a qualified name; removeAttributeNS a local name.
      const local = method === 'setAttributeNS' ? name.split(':').at(-1)! : name;
      const read = () => {
        const attr = method.endsWith('NS') ? this.getAttributeNodeNS(ns, local) : this.getAttributeNode(name);
        return attr ? [attr.namespaceURI, attr.name, attr.value] : null;
      };
      const old = JSON.stringify(read());
      const connected = this.isConnected;
      const result = original.apply(this, args);
      writes.push({ node: this, method, attribute: JSON.stringify([ns, local]), connected,
        changed: old !== JSON.stringify(read()) });
      if (this.matches(selector)) seen.add(this);
      return result;
    };
  }
  return {
    begin() {
      if (active) throw Error('SVG profile already active');
      before = paths(); seen = new Set(before); writes = [];
      children = new Map(); canvasNodes = new Set();
      for (const canvas of document.querySelectorAll(canvasSelector)) rememberTree(canvas);
      observer.observe(document, { subtree: true, childList: true });
      active = true;
    },
    end() {
      active = false;
      collect(observer.takeRecords()); observer.disconnect();
      const visited = new Set<Node>();
      const pending = [...canvasNodes];
      while (pending.length) {
        const node = pending.pop()!;
        if (visited.has(node)) continue;
        visited.add(node);
        if (node instanceof Element && node.namespaceURI === 'http://www.w3.org/2000/svg' && node.localName === 'path') seen.add(node);
        for (const child of children.get(node) ?? []) pending.push(child);
      }
      const after = paths();
      for (const node of after) seen.add(node);
      const counts = (selected: Write[]) => {
        const rows = new Map<string, any>();
        for (const w of selected) {
          const ownership = before.has(w.node) ? (after.has(w.node) ? 'retained' : 'removed')
            : after.has(w.node) ? 'new' : seen.has(w.node) ? 'transient' : 'outside-canvas';
          const row = { method: w.method, attribute: w.attribute, connection: w.connected ? 'connected' : 'detached',
            change: w.changed ? 'changed' : 'unchanged', ownership };
          const key = JSON.stringify(row);
          const entry = rows.get(key) ?? { ...row, calls: 0 };
          entry.calls++; rows.set(key, entry);
        }
        return { calls: selected.length, changed: selected.filter(w => w.changed).length,
          unchanged: selected.filter(w => !w.changed).length,
          connected: selected.filter(w => w.connected).length, detached: selected.filter(w => !w.connected).length,
          detachedLaterInserted: selected.filter(w => !w.connected && !before.has(w.node) && seen.has(w.node)).length,
          rows: [...rows.values()] };
      };
      return {
        nodes: { before: before.size, after: after.size,
          retained: [...after].filter(n => before.has(n)).length,
          new: [...after].filter(n => !before.has(n)).length,
          removed: [...before].filter(n => !after.has(n)).length,
          transient: [...seen].filter(n => !before.has(n) && !after.has(n)).length },
        canvasPaths: counts(writes.filter(w => seen.has(w.node))),
        allSvgPaths: counts(writes),
      };
    },
    restore() {
      active = false; observer.disconnect();
      for (const [method, original] of originals) (Element.prototype as any)[method] = original;
    },
  };
}
