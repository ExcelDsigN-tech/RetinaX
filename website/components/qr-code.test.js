const test = require('node:test');
const assert = require('node:assert/strict');
const QrCode = require('./qr-code.js');

// Reads a symbol back: format bits -> mask, unmask, zigzag read, de-interleave, parse byte mode.
// Independent of the encoder's internals except the published version tables.
const NUM_BLOCKS = [0, 1, 1, 1, 2, 2, 4, 4, 4, 5, 5];
const ECC = [0, 10, 16, 26, 18, 24, 16, 18, 22, 22, 26];
const MASKS = [
  (x, y) => (x + y) % 2 === 0,
  (x, y) => y % 2 === 0,
  (x) => x % 3 === 0,
  (x, y) => (x + y) % 3 === 0,
  (x, y) => (Math.floor(x / 3) + Math.floor(y / 2)) % 2 === 0,
  (x, y) => ((x * y) % 2) + ((x * y) % 3) === 0,
  (x, y) => (((x * y) % 2) + ((x * y) % 3)) % 2 === 0,
  (x, y) => (((x + y) % 2) + ((x * y) % 3)) % 2 === 0,
];

function isFunctionModule(x, y, size, ver) {
  if (x === 6 || y === 6) return true;
  if ((x < 9 && y < 9) || (x >= size - 8 && y < 9) || (x < 9 && y >= size - 8)) return true;
  if (ver >= 7 && ((x >= size - 11 && y < 6) || (y >= size - 11 && x < 6))) return true;
  const align = QrCode.alignmentPositions(ver);
  return align.some((ay, i) =>
    align.some((ax, j) => {
      const last = align.length - 1;
      if ((i === 0 && j === 0) || (i === 0 && j === last) || (i === last && j === 0)) return false;
      return Math.abs(x - ax) <= 2 && Math.abs(y - ay) <= 2;
    })
  );
}

function decode({ size, modules }) {
  const ver = (size - 17) / 4;
  let fmt = 0;
  for (let i = 0; i <= 5; i++) fmt |= (modules[i][8] ? 1 : 0) << i;
  fmt |= (modules[7][8] ? 1 : 0) << 6;
  fmt |= (modules[8][8] ? 1 : 0) << 7;
  fmt |= (modules[8][7] ? 1 : 0) << 8;
  for (let i = 9; i < 15; i++) fmt |= (modules[8][14 - i] ? 1 : 0) << i;
  const data5 = (fmt ^ 0x5412) >>> 10;
  assert.equal(data5 >>> 3, 0, 'error correction level M');
  const mask = data5 & 7;

  const bits = [];
  for (let right = size - 1; right >= 1; right -= 2) {
    if (right === 6) right = 5;
    for (let vert = 0; vert < size; vert++) {
      for (let j = 0; j < 2; j++) {
        const x = right - j;
        const y = ((right + 1) & 2) === 0 ? size - 1 - vert : vert;
        if (!isFunctionModule(x, y, size, ver)) bits.push(modules[y][x] !== MASKS[mask](x, y));
      }
    }
  }
  const raw = [];
  for (let i = 0; i + 8 <= bits.length; i += 8) {
    raw.push(bits.slice(i, i + 8).reduce((a, b) => (a << 1) | (b ? 1 : 0), 0));
  }
  const nb = NUM_BLOCKS[ver];
  const dataLen = QrCode.dataCodewords(ver);
  const shortData = Math.floor(dataLen / nb);
  const numLong = dataLen % nb;
  const blocks = Array.from({ length: nb }, () => []);
  let k = 0;
  for (let i = 0; i < shortData + 1; i++) {
    for (let b = 0; b < nb; b++) {
      if (i < shortData || b >= nb - numLong) blocks[b].push(raw[k++]);
    }
  }
  const data = blocks.flat();
  const dbits = data.flatMap((b) => [7, 6, 5, 4, 3, 2, 1, 0].map((i) => (b >>> i) & 1));
  const read = (start, len) => dbits.slice(start, start + len).reduce((a, b) => (a << 1) | b, 0);
  assert.equal(read(0, 4), 0b0100, 'byte mode');
  const countBits = ver < 10 ? 8 : 16;
  const len = read(4, countBits);
  const out = [];
  for (let i = 0; i < len; i++) out.push(read(4 + countBits + i * 8, 8));
  assert.ok(ECC[ver] > 0);
  return decodeURIComponent(out.map((b) => `%${b.toString(16).padStart(2, '0')}`).join(''));
}

test('version tables match ISO 18004 level M capacities', () => {
  assert.deepEqual(
    [1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map(QrCode.dataCodewords),
    [16, 28, 44, 64, 86, 108, 124, 154, 182, 216]
  );
  assert.deepEqual(QrCode.alignmentPositions(7), [6, 22, 38]);
});

test('round-trips payloads across versions, including the 16-bit length of version 10', () => {
  const samples = [
    'A',
    'Ünïcode ✓',
    'https://retinax.example/verify.html?ref=101&contract=CVISIONREC77RETINAXOPHTHALMOLOGYEHRRECORDDATA000004',
    'x'.repeat(150),
    'y'.repeat(210),
  ];
  samples.forEach((text) => {
    const symbol = QrCode.encode(text);
    assert.equal(decode(symbol), text);
  });
  assert.equal(QrCode.encode('y'.repeat(210)).size, 57);
});

test('rejects payloads larger than version 10 holds', () => {
  assert.throws(() => QrCode.encode('z'.repeat(214)), RangeError);
});

test('finder patterns sit in three corners', () => {
  const { size, modules } = QrCode.encode('ref');
  [
    [0, 0],
    [size - 7, 0],
    [0, size - 7],
  ].forEach(([x, y]) => {
    assert.equal(modules[y][x], true);
    assert.equal(modules[y + 1][x + 1], false);
    assert.equal(modules[y + 3][x + 3], true);
  });
});

test('toSvg labels the image and escapes the label', () => {
  const svg = QrCode.toSvg('ref', 'Code "1" <x>');
  assert.match(svg, /^<svg[^>]+role="img"/);
  assert.match(svg, /aria-label="Code &#34;1&#34; &#60;x&#62;"/);
  assert.match(QrCode.toSvg('ref'), /aria-hidden="true"/);
});
