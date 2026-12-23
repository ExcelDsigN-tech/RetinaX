/* ==========================================================================
   RetinaX — Transaction History Component (transaction-history.js)
   Displays recent contract invocations for the connected wallet.

   Fetches from Soroban RPC invocation history or accepts entries prop.
   Renders with audit-log-table patterns.

   The component does not fetch data itself. Set the `entries` property to render
   them; app.js sets it from SorobanRPC.getHistory() after every invocation.

   Entry shape (from SorobanRPC.invocationHistory):
     { action, microContract, contractAddress, status, timestamp, error }
   ========================================================================== */

(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.TransactionHistory = factory();
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  /**
   * Translate through window.RetinaXI18n when the loader is present; otherwise use the
   * English fallback. `{name}` placeholders are filled from `vars` in both cases.
   */
  function tr(key, fallback, vars) {
    const i18n = typeof self !== 'undefined' ? self.RetinaXI18n : undefined;
    const text = i18n && typeof i18n.t === 'function' ? i18n.t(key, vars, fallback) : fallback;
    return String(text).replace(/\{(\w+)\}/g, function (match, name) {
      return vars && Object.prototype.hasOwnProperty.call(vars, name) ? String(vars[name]) : match;
    });
  }

  /** Escape text for insertion into the static shell markup. */
  function esc(value) {
    return String(value).replace(/[&<>"']/g, function (ch) {
      return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[ch];
    });
  }

  /** Translate and escape. */
  function trh(key, fallback, vars) {
    return esc(tr(key, fallback, vars));
  }

  const ElementBase = typeof HTMLElement !== 'undefined' ? HTMLElement : function () {};
  const DEFAULT_PAGE_SIZE = 10;

  // Ledger timestamps are in seconds. Larger values are treated as milliseconds.
  const MILLISECONDS_THRESHOLD = 1e12;
  const DAY_SECONDS = 86400;

  function toSeconds(timestamp) {
    const value = Number(timestamp);
    if (!Number.isFinite(value) || value < 0) return null;
    return value >= MILLISECONDS_THRESHOLD ? value / 1000 : value;
  }

  // Turns a YYYY-MM-DD value from a date input into the first and last second of that UTC day.
  function dayBounds(value) {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(String(value || ''))) return null;
    const start = Date.parse(`${value}T00:00:00Z`) / 1000;
    if (Number.isNaN(start)) return null;
    return { start, end: start + DAY_SECONDS - 1 };
  }

  /** Formats a ledger timestamp as "YYYY-MM-DD HH:MM:SS UTC". Returns "-" for invalid input. */
  function formatTimestamp(timestamp) {
    const seconds = toSeconds(timestamp);
    if (seconds === null) return '-';
    const date = new Date(seconds * 1000);
    if (Number.isNaN(date.getTime())) return '-';
    return `${date.toISOString().slice(0, 19).replace('T', ' ')} UTC`;
  }

  /** Filters entries by a free-text search on action or actor, and by an inclusive UTC date range. */
  function filterEntries(entries, options) {
    const { search = '', from = '', to = '' } = options || {};
    const query = String(search).trim().toLowerCase();
    const fromBounds = dayBounds(from);
    const toBounds = dayBounds(to);
    const list = Array.isArray(entries) ? entries.filter(Boolean) : [];

    return list
      .filter((entry) => {
        const seconds = toSeconds(entry.timestamp);
        if (fromBounds && (seconds === null || seconds < fromBounds.start)) return false;
        if (toBounds && (seconds === null || seconds > toBounds.end)) return false;
        if (!query) return true;
        const fields = [entry.action, entry.microContract, entry.contractAddress];
        return fields.some((field) =>
          String(field ?? '')
            .toLowerCase()
            .includes(query)
        );
      })
      .sort((a, b) => (Number(b.timestamp) || 0) - (Number(a.timestamp) || 0));
  }

  /** Returns one page of items. */
  function paginate(items, page, pageSize) {
    const size = Math.max(1, Math.floor(pageSize) || DEFAULT_PAGE_SIZE);
    const list = Array.isArray(items) ? items : [];
    const pageCount = Math.max(1, Math.ceil(list.length / size));
    const current = Math.min(Math.max(1, Math.floor(page) || 1), pageCount);
    const start = (current - 1) * size;
    return {
      items: list.slice(start, start + size),
      page: current,
      pageCount,
      total: list.length,
    };
  }

  /** Maps a status to a human-readable, translated label. */
  function statusLabel(status) {
    const map = {
      success: ['components.tx.statusSuccess', 'Confirmed'],
      error: ['components.tx.statusError', 'Failed'],
      pending: ['components.tx.statusPending', 'Pending'],
    };
    const known = map[String(status).toLowerCase()];
    return known ? tr(known[0], known[1]) : String(status);
  }

  /** Truncate middle of address/hash for UI display */
  function truncateMiddle(str, startChars = 6, endChars = 6) {
    if (!str || typeof str !== 'string') return '';
    if (str.length <= startChars + endChars) return str;
    return `${str.slice(0, startChars)}...${str.slice(-endChars)}`;
  }

  /** Gets a color class for the status. */
  function statusClass(status) {
    const map = { success: 'success', error: 'error', pending: 'pending' };
    return map[String(status).toLowerCase()] || 'default';
  }

  class TransactionHistory extends ElementBase {
    constructor() {
      super();
      this._entries = [];
      this._filters = { search: '', from: '', to: '' };
      this._page = 1;
      this._body = null;
      this._pageInfo = null;
      this._prev = null;
      this._next = null;
      this._onLanguageChange = () => this.rebuild();
    }

    get entries() {
      return this._entries;
    }

    set entries(value) {
      this._entries = Array.isArray(value) ? value : [];
      this._page = 1;
      this.refresh();
    }

    connectedCallback() {
      if (!this._body) this.buildShell();
      document.addEventListener('retinax:languagechange', this._onLanguageChange);
      this.refresh();
    }

    disconnectedCallback() {
      document.removeEventListener('retinax:languagechange', this._onLanguageChange);
    }

    // Rebuilds the controls in the current language, keeping the visitor's filters.
    rebuild() {
      this.buildShell();
      this.querySelector('.transaction-history__search').value = this._filters.search;
      this.querySelector('.transaction-history__from').value = this._filters.from;
      this.querySelector('.transaction-history__to').value = this._filters.to;
      this.refresh();
    }

    // Builds the controls once. Only the rows, summary, and pager are re-rendered afterwards,
    // so the search field keeps focus while the visitor types.
    buildShell() {
      this.innerHTML =
        '<div class="transaction-history">' +
        '<form class="transaction-history__filters" role="search">' +
        '<label>' +
        trh('components.tx.search', 'Search action or contract') +
        '<input type="search" class="transaction-history__search" placeholder="' +
        trh('components.tx.searchPlaceholder', 'e.g. grant_access') +
        '">' +
        '</label>' +
        '<label>' +
        trh('components.common.from', 'From') +
        '<input type="date" class="transaction-history__from"></label>' +
        '<label>' +
        trh('components.common.to', 'To') +
        '<input type="date" class="transaction-history__to"></label>' +
        '</form>' +
        '<p class="transaction-history__summary" aria-live="polite"></p>' +
        '<div class="transaction-history__scroll"><table>' +
        '<caption>' +
        trh('components.tx.caption', 'Contract Invocations') +
        '</caption>' +
        '<thead><tr>' +
        '<th scope="col">' +
        trh('components.common.timestamp', 'Timestamp') +
        '</th><th scope="col">' +
        trh('components.common.action', 'Action') +
        '</th>' +
        '<th scope="col">' +
        trh('components.tx.microContract', 'Micro-Contract') +
        '</th><th scope="col">' +
        trh('components.tx.contract', 'Contract') +
        '</th>' +
        '<th scope="col">' +
        trh('components.tx.status', 'Status') +
        '</th>' +
        '</tr></thead>' +
        '<tbody class="transaction-history__body"></tbody>' +
        '</table></div>' +
        '<nav class="transaction-history__pager" aria-label="' +
        trh('components.tx.pagesLabel', 'Transaction history pages') +
        '">' +
        '<button type="button" class="transaction-history__prev">' +
        trh('components.common.previous', 'Previous') +
        '</button>' +
        '<span class="transaction-history__page-info" aria-live="polite"></span>' +
        '<button type="button" class="transaction-history__next">' +
        trh('components.common.next', 'Next') +
        '</button>' +
        '</nav>' +
        '</div>';

      this._body = this.querySelector('.transaction-history__body');
      this._summary = this.querySelector('.transaction-history__summary');
      this._pageInfo = this.querySelector('.transaction-history__page-info');
      this._prev = this.querySelector('.transaction-history__prev');
      this._next = this.querySelector('.transaction-history__next');

      // Filters apply live, so Enter should not submit the form and reload the page.
      this.querySelector('.transaction-history__filters').addEventListener('submit', (event) => {
        event.preventDefault();
      });
      this.querySelector('.transaction-history__search').addEventListener('input', (event) => {
        this.setFilter('search', event.target.value);
      });
      this.querySelector('.transaction-history__from').addEventListener('input', (event) => {
        this.setFilter('from', event.target.value);
      });
      this.querySelector('.transaction-history__to').addEventListener('input', (event) => {
        this.setFilter('to', event.target.value);
      });
      this._prev.addEventListener('click', () => this.changePage(-1));
      this._next.addEventListener('click', () => this.changePage(1));
    }

    setFilter(name, value) {
      this._filters[name] = value;
      this._page = 1;
      this.refresh();
    }

    changePage(delta) {
      this._page += delta;
      this.refresh();
    }

    refresh() {
      if (!this._body) return;
      const filtered = filterEntries(this._entries, this._filters);
      const view = paginate(filtered, this._page, DEFAULT_PAGE_SIZE);
      this._page = view.page;

      this._body.textContent = '';
      if (view.items.length === 0) {
        this._body.appendChild(this.buildEmptyRow());
      } else {
        view.items.forEach((entry) => this._body.appendChild(this.buildRow(entry)));
      }

      if (view.total === 0) {
        this._summary.textContent = tr(
          'components.tx.noMatch',
          'No matching contract invocations found.'
        );
      } else {
        this._summary.textContent =
          view.total === 1
            ? tr('components.tx.countOne', '1 invocation')
            : tr('components.tx.countMany', '{count} invocations', { count: view.total });
      }
      this._pageInfo.textContent = tr('components.common.pageOf', 'Page {page} of {pageCount}', {
        page: view.page,
        pageCount: view.pageCount,
      });
      this._prev.disabled = view.page <= 1;
      this._next.disabled = view.page >= view.pageCount;
    }

    buildRow(entry) {
      const row = document.createElement('tr');
      const cells = [
        [tr('components.common.timestamp', 'Timestamp'), formatTimestamp(entry.timestamp)],
        [tr('components.common.action', 'Action'), entry.action || '-'],
        [tr('components.tx.microContract', 'Micro-Contract'), entry.microContract || '-'],
        [
          tr('components.tx.contract', 'Contract'),
          entry.contractAddress ? truncateMiddle(String(entry.contractAddress)) : '-',
        ],
      ];
      cells.forEach(([label, value]) => {
        const cell = document.createElement('td');
        cell.setAttribute('data-label', label);
        // textContent keeps invocation data as plain text, never as markup.
        cell.textContent = String(value);
        row.appendChild(cell);
      });

      const statusCell = document.createElement('td');
      statusCell.setAttribute('data-label', tr('components.tx.status', 'Status'));
      const badge = document.createElement('span');
      badge.className = `status-${statusClass(entry.status)}`;
      badge.textContent = statusLabel(entry.status);
      statusCell.appendChild(badge);
      row.appendChild(statusCell);
      return row;
    }

    buildEmptyRow() {
      const row = document.createElement('tr');
      const cell = document.createElement('td');
      cell.colSpan = 5;
      cell.className = 'transaction-history__empty';
      cell.textContent = tr('components.tx.empty', 'No contract invocations to show.');
      row.appendChild(cell);
      return row;
    }
  }

  if (typeof customElements !== 'undefined' && !customElements.get('transaction-history')) {
    customElements.define('transaction-history', TransactionHistory);
  }

  /* ------------------------------------------------------------------------
     Consent timeline (#639): grants, revocations and reads on a time axis, with
     "who had access on <date>". Entries use the audit shape
     { actor, action, target, timestamp, result, expiresAt? }.
     ------------------------------------------------------------------------ */
  const FAILED_RESULTS = ['denied', 'error', 'failed', 'fail'];

  /** Classifies an audit action as 'grant', 'revoke', 'read', or null when it is not consent related. */
  function consentKind(action) {
    const name = String(action || '').toLowerCase();
    if (/revoke|expire/.test(name)) return 'revoke';
    if (/grant/.test(name)) return 'grant';
    if (/^(get|read|view)_/.test(name)) return 'read';
    return null;
  }

  /** Consent-related events in time order. A grant or revoke names the grantee in `target`; a read is by `actor`. */
  function consentEvents(entries) {
    const list = Array.isArray(entries) ? entries.filter(Boolean) : [];
    return list
      .map((entry) => {
        const kind = consentKind(entry.action);
        const seconds = toSeconds(entry.timestamp);
        if (!kind || seconds === null) return null;
        const failed = FAILED_RESULTS.includes(String(entry.result || '').toLowerCase());
        return {
          kind,
          seconds,
          who: String(kind === 'read' ? entry.actor || '' : entry.target || ''),
          detail: String(kind === 'read' ? entry.target || '' : entry.actor || ''),
          action: String(entry.action),
          failed,
          expiresAt: toSeconds(entry.expiresAt),
        };
      })
      .filter(Boolean)
      .sort((a, b) => a.seconds - b.seconds);
  }

  /**
   * Who held access at the end of the given UTC day (YYYY-MM-DD). Failed grants and revokes
   * change nothing, and a grant stops counting after its expiresAt.
   * Returns [{ who, since }] sorted by who, or null for an invalid date.
   */
  function accessAt(entries, date) {
    const bounds = dayBounds(date);
    if (!bounds) return null;
    const holders = new Map();
    consentEvents(entries).forEach((event) => {
      if (event.seconds > bounds.end || event.failed || !event.who) return;
      if (event.kind === 'grant') holders.set(event.who, event);
      else if (event.kind === 'revoke') holders.delete(event.who);
    });
    return Array.from(holders.values())
      .filter((grant) => grant.expiresAt === null || grant.expiresAt > bounds.end)
      .map((grant) => ({ who: grant.who, since: grant.seconds }))
      .sort((a, b) => a.who.localeCompare(b.who));
  }

  function utcDate(seconds) {
    return new Date(seconds * 1000).toISOString().slice(0, 10);
  }

  function kindLabel(kind, failed) {
    const labels = {
      grant: tr('components.consent.grant', 'Access granted'),
      revoke: tr('components.consent.revoke', 'Access revoked'),
      read: tr('components.consent.read', 'Record read'),
    };
    return failed
      ? tr('components.consent.failed', '{event} (denied)', { event: labels[kind] })
      : labels[kind];
  }

  const SVG_NS = 'http://www.w3.org/2000/svg';
  const AXIS = { width: 600, height: 90, left: 20, right: 580, y: 50 };

  function svgEl(name, attrs) {
    const el = document.createElementNS(SVG_NS, name);
    Object.keys(attrs).forEach((key) => el.setAttribute(key, String(attrs[key])));
    return el;
  }

  // Shape as well as colour tells the kinds apart: circle = grant, square = revoke, triangle = read.
  function marker(kind, x, y, failed) {
    let el;
    if (kind === 'grant') el = svgEl('circle', { cx: x, cy: y, r: 7 });
    else if (kind === 'revoke') el = svgEl('rect', { x: x - 6, y: y - 6, width: 12, height: 12 });
    else el = svgEl('polygon', { points: `${x},${y - 8} ${x + 7},${y + 6} ${x - 7},${y + 6}` });
    el.setAttribute('class', `consent-timeline__mark consent-timeline__mark--${kind}`);
    if (failed) el.setAttribute('fill', 'none');
    return el;
  }

  class ConsentTimeline extends ElementBase {
    constructor() {
      super();
      this._entries = [];
      this._date = '';
      this._onLanguageChange = () => this.build();
    }

    get entries() {
      return this._entries;
    }

    set entries(value) {
      this._entries = Array.isArray(value) ? value : [];
      const events = consentEvents(this._entries);
      this._date = events.length ? utcDate(events[events.length - 1].seconds) : '';
      if (this.isConnected) this.build();
    }

    connectedCallback() {
      document.addEventListener('retinax:languagechange', this._onLanguageChange);
      this.build();
    }

    disconnectedCallback() {
      document.removeEventListener('retinax:languagechange', this._onLanguageChange);
    }

    build() {
      this.innerHTML =
        '<div class="consent-timeline">' +
        '<label class="consent-timeline__picker">' +
        trh('components.consent.pick', 'Who had access on') +
        ' <input type="date" class="consent-timeline__date"></label>' +
        '<div class="consent-timeline__result" aria-live="polite"></div>' +
        '<div class="consent-timeline__axis" aria-hidden="true"></div>' +
        '<ul class="consent-timeline__legend" aria-hidden="true">' +
        '<li><span class="consent-timeline__key consent-timeline__key--grant"></span>' +
        trh('components.consent.grant', 'Access granted') +
        '</li><li><span class="consent-timeline__key consent-timeline__key--revoke"></span>' +
        trh('components.consent.revoke', 'Access revoked') +
        '</li><li><span class="consent-timeline__key consent-timeline__key--read"></span>' +
        trh('components.consent.read', 'Record read') +
        '</li></ul>' +
        '<div class="consent-timeline__scroll"><table>' +
        '<caption>' +
        trh('components.consent.caption', 'Consent events') +
        '</caption><thead><tr>' +
        '<th scope="col">' +
        trh('components.common.timestamp', 'Timestamp') +
        '</th><th scope="col">' +
        trh('components.consent.event', 'Event') +
        '</th><th scope="col">' +
        trh('components.consent.who', 'Who') +
        '</th><th scope="col">' +
        trh('components.consent.detail', 'By / record') +
        '</th></tr></thead><tbody class="consent-timeline__body"></tbody></table></div>' +
        '</div>';

      const input = this.querySelector('.consent-timeline__date');
      input.value = this._date;
      input.addEventListener('input', (event) => {
        this._date = event.target.value;
        this.renderAccess();
        this.renderAxis();
      });
      this.renderRows();
      this.renderAccess();
      this.renderAxis();
    }

    renderRows() {
      const body = this.querySelector('.consent-timeline__body');
      const events = consentEvents(this._entries);
      if (events.length === 0) {
        const row = document.createElement('tr');
        const cell = document.createElement('td');
        cell.colSpan = 4;
        cell.textContent = tr('components.consent.empty', 'No consent events to show.');
        row.appendChild(cell);
        body.appendChild(row);
        return;
      }
      events.forEach((event) => {
        const row = document.createElement('tr');
        [
          formatTimestamp(event.seconds),
          kindLabel(event.kind, event.failed),
          event.who,
          event.detail,
        ]
          .map((value) => value || '-')
          .forEach((value) => {
            const cell = document.createElement('td');
            cell.textContent = value;
            row.appendChild(cell);
          });
        body.appendChild(row);
      });
    }

    renderAccess() {
      const box = this.querySelector('.consent-timeline__result');
      box.textContent = '';
      const holders = accessAt(this._entries, this._date);
      if (holders === null) {
        box.textContent = tr('components.consent.pickPrompt', 'Pick a date to see who had access.');
        return;
      }
      if (holders.length === 0) {
        box.textContent = tr('components.consent.nobody', 'Nobody had access on {date}.', {
          date: this._date,
        });
        return;
      }
      const heading = document.createElement('p');
      heading.textContent = tr('components.consent.holders', 'Access on {date}:', {
        date: this._date,
      });
      const list = document.createElement('ul');
      holders.forEach((holder) => {
        const item = document.createElement('li');
        item.textContent = tr('components.consent.since', '{who} (since {since})', {
          who: holder.who,
          since: formatTimestamp(holder.since),
        });
        list.appendChild(item);
      });
      box.appendChild(heading);
      box.appendChild(list);
    }

    renderAxis() {
      const box = this.querySelector('.consent-timeline__axis');
      box.textContent = '';
      const events = consentEvents(this._entries);
      if (events.length === 0) return;
      const first = events[0].seconds;
      const last = events[events.length - 1].seconds;
      const span = Math.max(1, last - first);
      const xOf = (seconds) =>
        AXIS.left +
        ((Math.min(Math.max(seconds, first), last) - first) / span) * (AXIS.right - AXIS.left);

      const svg = svgEl('svg', {
        viewBox: `0 0 ${AXIS.width} ${AXIS.height}`,
        class: 'consent-timeline__svg',
        focusable: 'false',
      });
      svg.appendChild(
        svgEl('line', {
          x1: AXIS.left,
          x2: AXIS.right,
          y1: AXIS.y,
          y2: AXIS.y,
          class: 'consent-timeline__line',
        })
      );
      events.forEach((event) => {
        const mark = marker(event.kind, xOf(event.seconds), AXIS.y, event.failed);
        const title = svgEl('title', {});
        title.textContent = `${formatTimestamp(event.seconds)}: ${kindLabel(event.kind, event.failed)}, ${event.who}`;
        mark.appendChild(title);
        svg.appendChild(mark);
      });
      const bounds = dayBounds(this._date);
      if (bounds) {
        const x = xOf(bounds.end);
        svg.appendChild(
          svgEl('line', { x1: x, x2: x, y1: 15, y2: 80, class: 'consent-timeline__cursor' })
        );
      }
      [first, last].forEach((seconds, i) => {
        const label = svgEl('text', {
          x: i === 0 ? AXIS.left : AXIS.right,
          y: 82,
          'text-anchor': i === 0 ? 'start' : 'end',
          class: 'consent-timeline__tick',
        });
        label.textContent = utcDate(seconds);
        svg.appendChild(label);
      });
      box.appendChild(svg);
    }
  }

  if (typeof customElements !== 'undefined' && !customElements.get('consent-timeline')) {
    customElements.define('consent-timeline', ConsentTimeline);
  }

  return {
    TransactionHistory,
    ConsentTimeline,
    consentKind,
    consentEvents,
    accessAt,
    filterEntries,
    paginate,
    formatTimestamp,
    statusLabel,
    statusClass,
    DEFAULT_PAGE_SIZE,
    truncateMiddle,
  };
});
