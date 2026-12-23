const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const baseCss = fs.readFileSync(path.join(__dirname, 'components', 'base.css'), 'utf8');
const html = fs.readFileSync(path.join(__dirname, 'index.html'), 'utf8');

function luminance(hex) {
  const n = parseInt(hex.replace('#', ''), 16);
  const [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((c) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a, b) {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

function block(selector) {
  const escaped = selector.replace(/[[\]"]/g, (c) => `\\${c}`);
  const match = baseCss.match(new RegExp(`${escaped}\\s*\\{([^}]+)\\}`));
  assert.ok(match, `missing ${selector}`);
  return match[1];
}

function token(body, name) {
  const match = body.match(new RegExp(`${name}\\s*:\\s*(#[0-9a-fA-F]{6})`));
  assert.ok(match, `missing ${name}`);
  return match[1];
}

test('low-vision palettes meet WCAG AAA (7:1) in light and dark themes (#638)', () => {
  const light = block(':root[data-vision="low"]');
  const dark = block(':root[data-vision="low"][data-theme="dark"]');
  [light, dark].forEach((body) => {
    const ratio = contrast(token(body, '--lv-fg'), token(body, '--lv-bg'));
    assert.ok(ratio >= 7, `expected >= 7:1, got ${ratio.toFixed(2)}:1`);
  });
});

test('low-vision mode enlarges type, repaints every element and stops motion', () => {
  const root = block(':root[data-vision="low"]');
  const size = Number(root.match(/font-size:\s*(\d+)%/)[1]);
  assert.ok(size >= 125, 'root font size should grow');
  const repaint = baseCss.match(/:root\[data-vision="low"\] body \*::after \{([^}]+)\}/)[1];
  ['color: var(--lv-fg) !important', 'background-color: var(--lv-bg) !important'].forEach((rule) =>
    assert.ok(repaint.includes(rule), rule)
  );
  assert.match(repaint, /animation: none !important/);
  assert.match(repaint, /transition: none !important/);
  assert.match(
    repaint,
    /overflow-wrap: anywhere/,
    'long words wrap instead of being cut off at 200% zoom'
  );
});

test('index.html exposes the switch as a toggle button', () => {
  assert.match(
    html,
    /<button[^>]*id="low-vision-toggle"[^>]*type="button"[^>]*aria-pressed="false"/
  );
});

function loadApp({ stored, prefersMore, storageThrows } = {}) {
  const store = new Map(stored ? [['retinax-low-vision', stored]] : []);
  const listeners = {};
  const toggle = {
    attrs: {},
    setAttribute(name, value) {
      this.attrs[name] = value;
    },
    addEventListener(type, fn) {
      this.click = fn;
    },
  };
  const documentElement = { dataset: {}, classList: { add() {}, remove() {} } };
  const localStorage = {
    getItem(key) {
      if (storageThrows) throw new Error('blocked');
      return store.has(key) ? store.get(key) : null;
    },
    setItem(key, value) {
      if (storageThrows) throw new Error('blocked');
      store.set(key, value);
    },
  };
  const window = {
    localStorage,
    matchMedia: (query) => ({
      matches: query === '(prefers-contrast: more)' && Boolean(prefersMore),
      addEventListener: (type, fn) => {
        listeners[query] = fn;
      },
    }),
  };
  const document = {
    documentElement,
    addEventListener() {},
    getElementById: (id) => (id === 'low-vision-toggle' ? toggle : null),
  };
  const context = { window, document, Map, Object, Error };
  vm.runInNewContext(fs.readFileSync(path.join(__dirname, 'app.js'), 'utf8'), context);
  context.initLowVisionToggle();
  return { root: documentElement, toggle, store, listeners };
}

test('defaults to off, and on when the OS asks for more contrast', () => {
  const off = loadApp();
  assert.equal(off.root.dataset.vision, undefined);
  assert.equal(off.toggle.attrs['aria-pressed'], 'false');

  const on = loadApp({ prefersMore: true });
  assert.equal(on.root.dataset.vision, 'low');
  assert.equal(on.toggle.attrs['aria-pressed'], 'true');
});

test('clicking toggles the mode and remembers the choice', () => {
  const app = loadApp();
  app.toggle.click();
  assert.equal(app.root.dataset.vision, 'low');
  assert.equal(app.store.get('retinax-low-vision'), 'on');
  app.toggle.click();
  assert.equal(app.root.dataset.vision, undefined);
  assert.equal(app.store.get('retinax-low-vision'), 'off');
});

test('a stored choice wins over prefers-contrast, including later OS changes', () => {
  const app = loadApp({ stored: 'off', prefersMore: true });
  assert.equal(app.root.dataset.vision, undefined);
  app.listeners['(prefers-contrast: more)']({ matches: true });
  assert.equal(app.root.dataset.vision, undefined);

  const free = loadApp();
  free.listeners['(prefers-contrast: more)']({ matches: true });
  assert.equal(free.root.dataset.vision, 'low', 'follows the OS while no choice is stored');
});

test('still works for the page view when storage is blocked', () => {
  const app = loadApp({ storageThrows: true });
  app.toggle.click();
  assert.equal(app.root.dataset.vision, 'low');
});
