const test = require('node:test');
const assert = require('node:assert/strict');
const {
  filterEntries,
  paginate,
  formatTimestamp,
  statusLabel,
  statusClass,
  truncateMiddle,
} = require('./transaction-history.js');

const entries = [
  {
    action: 'grant_access',
    microContract: 'access_control',
    contractAddress: 'CAAA',
    status: 'success',
    timestamp: Date.UTC(2026, 9, 1, 12),
  },
  {
    action: 'verify_proof',
    microContract: 'zk_verifier',
    contractAddress: 'CBBB',
    status: 'error',
    timestamp: Date.UTC(2026, 9, 3, 8),
  },
  {
    action: 'add_record',
    microContract: 'vision_records',
    contractAddress: 'CCCC',
    status: 'pending',
    timestamp: Date.UTC(2026, 9, 5, 23),
  },
];

test('date filters keep only entries inside the inclusive UTC range (#579)', () => {
  // The regex used to be written as \\d inside a literal and never matched a date.
  const result = filterEntries(entries, { from: '2026-10-02', to: '2026-10-05' });
  assert.deepEqual(
    result.map((e) => e.action),
    ['add_record', 'verify_proof']
  );
});

test('search matches action, micro-contract or address, newest first', () => {
  assert.deepEqual(
    filterEntries(entries, { search: 'zk_' }).map((e) => e.action),
    ['verify_proof']
  );
  assert.deepEqual(
    filterEntries(entries, { search: 'cccc' }).map((e) => e.action),
    ['add_record']
  );
  assert.equal(filterEntries(entries, {})[0].action, 'add_record');
});

test('statusLabel and statusClass map known statuses and pass unknown ones through', () => {
  assert.equal(statusLabel('success'), 'Confirmed');
  assert.equal(statusLabel('ERROR'), 'Failed');
  assert.equal(statusLabel('pending'), 'Pending');
  assert.equal(statusLabel('queued'), 'queued');
  assert.equal(statusClass('success'), 'success');
  assert.equal(statusClass('queued'), 'default');
});

test('paginate clamps the page and formatTimestamp handles milliseconds', () => {
  const view = paginate([1, 2, 3], 9, 2);
  assert.deepEqual(view, { items: [3], page: 2, pageCount: 2, total: 3 });
  assert.equal(formatTimestamp(Date.UTC(2026, 9, 1, 12)), '2026-10-01 12:00:00 UTC');
  assert.equal(formatTimestamp('bad'), '-');
  assert.equal(truncateMiddle('GABCDEFGHIJKLMNOP'), 'GABCDE...KLMNOP');
});

/* Consent timeline (#639) */
const { consentKind, consentEvents, accessAt } = require('./transaction-history.js');

const day = (d, h = 12) => Date.UTC(2026, 2, d, h) / 1000;
const audit = [
  { actor: 'GPATIENT', action: 'grant_access', target: 'GCLINIC', result: 'ok', timestamp: day(2) },
  { actor: 'GPATIENT', action: 'grant_access', target: 'GLAB', result: 'ok', timestamp: day(5) },
  { actor: 'GCLINIC', action: 'get_record', target: 'record:7', result: 'ok', timestamp: day(6) },
  {
    actor: 'GSTRANGER',
    action: 'get_record',
    target: 'record:7',
    result: 'denied',
    timestamp: day(7),
  },
  { actor: 'GPATIENT', action: 'revoke_access', target: 'GLAB', result: 'ok', timestamp: day(10) },
  {
    actor: 'GPATIENT',
    action: 'grant_access',
    target: 'GEVIL',
    result: 'denied',
    timestamp: day(11),
  },
  {
    actor: 'GPATIENT',
    action: 'grant_access',
    target: 'GTEMP',
    result: 'ok',
    timestamp: day(12),
    expiresAt: day(14),
  },
  { actor: 'GADMIN', action: 'register_user', target: 'GPATIENT', result: 'ok', timestamp: day(1) },
];

test('consentKind classifies grants, revocations, expiries and reads', () => {
  assert.equal(consentKind('grant_access'), 'grant');
  assert.equal(consentKind('grant_consent'), 'grant');
  assert.equal(consentKind('revoke_access'), 'revoke');
  assert.equal(consentKind('consent_expired'), 'revoke');
  assert.equal(consentKind('get_record'), 'read');
  assert.equal(consentKind('register_user'), null);
  assert.equal(consentKind(undefined), null);
});

test('consentEvents keeps consent events in time order and names who they concern', () => {
  const events = consentEvents([...audit].reverse());
  assert.equal(events.length, 7);
  assert.deepEqual(
    events.map((e) => e.who),
    ['GCLINIC', 'GLAB', 'GCLINIC', 'GSTRANGER', 'GLAB', 'GEVIL', 'GTEMP']
  );
  assert.equal(events[3].failed, true);
  assert.equal(events[2].detail, 'record:7');
  assert.deepEqual(consentEvents(null), []);
  assert.deepEqual(consentEvents([{ action: 'grant_access', timestamp: 'bad' }]), []);
});

test('accessAt answers who could see the records on a given date', () => {
  const names = (date) => accessAt(audit, date).map((h) => h.who);
  assert.deepEqual(names('2026-03-01'), []);
  assert.deepEqual(names('2026-03-02'), ['GCLINIC'], 'a grant counts from its own day');
  assert.deepEqual(names('2026-03-06'), ['GCLINIC', 'GLAB']);
  assert.deepEqual(names('2026-03-10'), ['GCLINIC'], 'revoked grantee drops out');
  assert.deepEqual(names('2026-03-11'), ['GCLINIC'], 'a denied grant changes nothing');
  assert.deepEqual(names('2026-03-13'), ['GCLINIC', 'GTEMP']);
  assert.deepEqual(names('2026-03-14'), ['GCLINIC'], 'grant stops at expiresAt');
  assert.equal(accessAt(audit, '2026-03-06')[1].since, day(5));
});

test('accessAt treats re-grants after a revoke as access again and rejects bad dates', () => {
  const regrant = audit.concat({
    actor: 'GPATIENT',
    action: 'grant_access',
    target: 'GLAB',
    result: 'ok',
    timestamp: day(20),
  });
  assert.deepEqual(
    accessAt(regrant, '2026-03-20').map((h) => h.who),
    ['GCLINIC', 'GLAB']
  );
  assert.equal(accessAt(audit, ''), null);
  assert.equal(accessAt(audit, '03/06/2026'), null);
  assert.deepEqual(accessAt([], '2026-03-06'), []);
});

test('accessAt accepts millisecond timestamps', () => {
  const ms = [{ actor: 'P', action: 'grant_access', target: 'GCLINIC', timestamp: day(2) * 1000 }];
  assert.deepEqual(
    accessAt(ms, '2026-03-02').map((h) => h.who),
    ['GCLINIC']
  );
});
