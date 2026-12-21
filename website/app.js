/* ==========================================================================
   RetinaX — Clinical Interactive JS & GSAP + AOS Mega Animations
   ========================================================================== */

const root =
  typeof window !== 'undefined' ? window : typeof globalThis !== 'undefined' ? globalThis : {};
root.RETINAX_CONTRACTS = Object.assign(
  {
    audit: '',
    identity: '',
    key_manager: '',
    vision_records: '',
  },
  root.RETINAX_CONTRACTS || {}
);

root.RETINAX_DEPLOYMENTS = Object.assign(
  {
    testnet: { rpcUrl: 'https://soroban-testnet.stellar.org', contracts: { access_control: '' } },
    mainnet: { rpcUrl: '', contracts: { access_control: '' } },
  },
  root.RETINAX_DEPLOYMENTS || {}
);

if (typeof document !== 'undefined') {
  document.addEventListener('DOMContentLoaded', () => {
    initPageTransitions();
    // 1. Initialize AOS (Animate On Scroll)
    if (typeof AOS !== 'undefined') {
      AOS.init({
        duration: 800,
        easing: 'ease-out-cubic',
        once: true,
        offset: 100,
      });
    }

    // 3. Initialize Interactive Simulators
    initNavigationA11y();
    initDemoTabs();
    initRBACSimulator();
    initZKSimulator();
    initAISimulator();
    initFHIRSimulator();
    initDataFetchSimulator();
    initModal();
    initWallet();
    initGlobalSpinner();
    initThemeToggle();
    const year = document.getElementById('copyright-year');
    if (year) year.textContent = String(new Date().getFullYear());
  });
}

function initPageTransitions() {
  if (typeof window === 'undefined' || typeof document === 'undefined') return;
  if (window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  document.addEventListener('click', (event) => {
    const link = event.target.closest('a[href]');
    if (!link || link.target === '_blank' || link.origin !== window.location.origin) return;
    const href = link.getAttribute('href');
    if (!href || href.startsWith('#') || href.startsWith('mailto:')) return;
    event.preventDefault();
    document.body.classList.add('page-transitioning');
    window.setTimeout(() => {
      window.location.href = href;
    }, 180);
  });
}

/* ==========================================================================
   Theme preference
   ========================================================================== */
const THEME_STORAGE_KEY = 'retinax-theme';

// Storage can throw (blocked cookies, some private modes), so reads and writes are guarded.
// A missing or invalid stored value is treated as "no preference chosen".
function readStoredTheme() {
  try {
    const value = window.localStorage && window.localStorage.getItem(THEME_STORAGE_KEY);
    return value === 'light' || value === 'dark' ? value : null;
  } catch (_) {
    return null;
  }
}

function writeStoredTheme(theme) {
  try {
    if (window.localStorage) window.localStorage.setItem(THEME_STORAGE_KEY, theme);
  } catch (_) {
    // The theme still applies to this page view; it just will not be remembered.
  }
}

function initThemeToggle() {
  const toggle = document.getElementById('theme-toggle');
  const root = document.documentElement;
  const media = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null;
  const setTheme = (theme) => {
    root.dataset.theme = theme;
    if (toggle) {
      toggle.setAttribute('aria-pressed', String(theme === 'dark'));
      toggle.setAttribute(
        'aria-label',
        theme === 'dark'
          ? i18nText('nav.themeToggleToLight', 'Switch to light mode')
          : i18nText('nav.themeToggleToDark', 'Switch to dark mode')
      );
      toggle.textContent =
        theme === 'dark'
          ? i18nText('nav.themeLight', '☀️ Light mode')
          : i18nText('nav.themeDark', '🌙 Dark mode');
    }
  };

  setTheme(readStoredTheme() || (media && media.matches ? 'dark' : 'light'));

  // Follow OS changes only while the visitor has not chosen a theme themselves.
  if (media && media.addEventListener) {
    media.addEventListener('change', (event) => {
      if (!readStoredTheme()) setTheme(event.matches ? 'dark' : 'light');
    });
  }

  if (toggle)
    toggle.addEventListener('click', () => {
      const theme = root.dataset.theme === 'dark' ? 'light' : 'dark';
      // Animate color changes for a moment so the switch is not jarring. Motion-reduced users get
      // no transition, enforced in styles.css.
      root.classList.add('theme-transition');
      window.setTimeout(() => root.classList.remove('theme-transition'), 300);
      setTheme(theme);
      writeStoredTheme(theme);
    });

  document.addEventListener('retinax:languagechange', () => {
    setTheme(root.dataset.theme === 'dark' ? 'dark' : 'light');
  });
}

/* ==========================================================================
   Toast Notification System for Cross-Contract Calls
   ========================================================================== */
const ToastSystem = {
  container: null,

  init() {
    if (typeof document === 'undefined') return;
    this.container = document.getElementById('toast-container');
    if (!this.container) {
      this.container = document.createElement('div');
      this.container.id = 'toast-container';
      this.container.className = 'toast-container';
      this.container.setAttribute('aria-live', 'polite');
      this.container.setAttribute('aria-atomic', 'true');
      document.body.appendChild(this.container);
    }
  },

  show(message, type = 'pending', duration = 5000) {
    if (typeof document === 'undefined') {
      return { id: `toast-${Date.now()}`, message, type };
    }
    if (!this.container) this.init();

    const toast = document.createElement('div');
    toast.className = `toast toast-${type}`;
    toast.setAttribute('role', 'alert');

    const icon = document.createElement('span');
    icon.className = 'toast-icon';

    const msg = document.createElement('span');
    msg.className = 'toast-message';
    msg.textContent = message;

    const closeBtn = document.createElement('button');
    closeBtn.className = 'toast-close';
    closeBtn.innerHTML = '&times;';
    closeBtn.setAttribute('aria-label', i18nText('common.closeNotification', 'Close notification'));
    closeBtn.addEventListener('click', () => this.dismiss(toast));

    if (type === 'pending') {
      icon.innerHTML = '<span class="loading-spinner"></span>';
    } else if (type === 'success') {
      icon.innerHTML =
        '<svg class="toast-checkmark" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' +
        '<circle class="toast-checkmark-circle" cx="12" cy="12" r="10" pathLength="1"/>' +
        '<polyline class="toast-checkmark-tick" points="7 12.5 10.5 16 17 8.5" pathLength="1"/></svg>';
    } else if (type === 'error') {
      icon.innerHTML = '&#10007;';
    } else if (type === 'warning') {
      icon.innerHTML = '&#9888;';
    }

    toast.appendChild(icon);
    toast.appendChild(msg);
    toast.appendChild(closeBtn);
    this.container.appendChild(toast);

    if (typeof requestAnimationFrame !== 'undefined') {
      requestAnimationFrame(() => {
        toast.classList.add('show');
      });
    } else {
      toast.classList.add('show');
    }

    if (duration > 0) {
      setTimeout(() => this.dismiss(toast), duration);
    }

    return toast;
  },

  dismiss(toast) {
    if (!toast) return;
    if (typeof toast.classList !== 'undefined') {
      toast.classList.remove('show');
    }
    setTimeout(() => {
      if (toast.parentNode) {
        toast.parentNode.removeChild(toast);
      }
    }, 300);
  },

  pending(message) {
    return this.show(message, 'pending', 0);
  },

  success(message, duration = 5000) {
    return this.show(message, 'success', duration);
  },

  error(message, duration = 8000) {
    return this.show(message, 'error', duration);
  },

  warning(message, duration = 6000) {
    return this.show(message, 'warning', duration);
  },
};

/* ==========================================================================
   Cross-Contract Call Manager with Loading States
   ========================================================================== */
const CrossContractCall = {
  activeCalls: new Map(),

  async execute(callId, operation, options = {}) {
    const {
      pendingMsg = i18nText('common.processing', 'Processing...'),
      successMsg = i18nText('common.confirmed', 'Transaction confirmed'),
      errorMsg = i18nText('common.failed', 'Transaction failed'),
      simulateFailure = false,
      failureRate = 0,
    } = options;

    if (this.activeCalls.has(callId)) {
      return { status: 'pending', message: 'Call already in progress' };
    }

    const toast = ToastSystem.pending(pendingMsg);
    this.activeCalls.set(callId, { toast, startTime: Date.now() });

    try {
      const result = await operation();

      if (simulateFailure || (failureRate > 0 && Math.random() < failureRate)) {
        throw new Error('Contract call reverted: insufficient permissions or invalid state');
      }

      this.activeCalls.delete(callId);
      ToastSystem.dismiss(toast);
      ToastSystem.success(successMsg);

      return { status: 'success', result };
    } catch (error) {
      this.activeCalls.delete(callId);
      ToastSystem.dismiss(toast);

      const errorMessage = error.message || String(error);
      const isPartialFailure = errorMessage.includes('revert') || errorMessage.includes('partial');

      if (isPartialFailure) {
        ToastSystem.error(`Partial failure: ${errorMessage}. Some state may have been updated.`);
      } else {
        ToastSystem.error(`${errorMsg}: ${errorMessage}`);
      }

      return { status: 'error', error: errorMessage, isPartialFailure };
    }
  },

  isActive(callId) {
    return this.activeCalls.has(callId);
  },

  cancel(callId) {
    const call = this.activeCalls.get(callId);
    if (call) {
      ToastSystem.dismiss(call.toast);
      this.activeCalls.delete(callId);
      return true;
    }
    return false;
  },
};

/* ==========================================================================
   Micro-Contracts Registry & Action Routing System (Issue #5)
   Handles multiple micro-contracts: audit, identity, key_manager, vision_records
   ========================================================================== */

/**
 * Truncate middle of address or hash for UI display
 */
function truncateMiddle(str, startChars = 6, endChars = 6) {
  if (!str || typeof str !== 'string') return '';
  if (str.length <= startChars + endChars) return str;
  return `${str.slice(0, startChars)}...${str.slice(-endChars)}`;
}

/**
 * Default Stellar/Soroban Contract Addresses for RetinaX Micro-Contracts
 */
const DEFAULT_CONTRACT_REGISTRY = {
  audit: 'CAUDIT7XX4M5K6RETINAXAUDITTRAIL2026PROTOCOLLOGGER00001',
  identity: 'CIDENTITY99RETINAXPATIENTIDPROVIDERENCLAVEAUTH000002',
  key_manager: 'CKEYMGR88RETINAXEPHEMERALROTATIONDELEGATIONKEY000003',
  vision_records: 'CVISIONREC77RETINAXOPHTHALMOLOGYEHRRECORDDATA000004',
  zk_verifier: 'CZKVERIFY66RETINAXGROTH16SNARKPROOFENGINE0000005',
  ai_integration: 'CAIORACLE55RETINAXDIAGNOSTICORACLEROTATION000006',
  fhir: 'CFHIRV4MAP44RETINAXEMRBRIDGELOINCDATACONVERT0000007',
  compliance: 'CCOMPLIANCE33RETINAXGDPRHIPAATRANSITPOLICY000008',
};

/**
 * ContractRegistry: Registry of micro-contract addresses
 */
if (typeof window !== 'undefined') window.DEFAULT_CONTRACT_REGISTRY = DEFAULT_CONTRACT_REGISTRY;

const ContractRegistry = {
  _contracts: new Map(Object.entries(DEFAULT_CONTRACT_REGISTRY)),

  /**
   * Initialize or override contract addresses from config
   * @param {Object} config - Key-value pair of micro-contract names and addresses
   */
  init(config = {}) {
    this._contracts = new Map(Object.entries(DEFAULT_CONTRACT_REGISTRY));
    this.loadFromConfig(config);
    return this;
  },

  /**
   * Load addresses from custom config object or environment
   * @param {Object} config
   */
  loadFromConfig(config = {}) {
    if (typeof config === 'object' && config !== null) {
      for (const [name, address] of Object.entries(config)) {
        if (address) {
          this.set(name, address);
        }
      }
    }
    return this;
  },

  /**
   * Register or update a micro-contract address
   * @param {string} name - Contract key (e.g., 'audit', 'identity', 'key_manager', 'vision_records')
   * @param {string} address - Contract address string
   */
  set(name, address) {
    if (!name || typeof name !== 'string') {
      throw new TypeError('Contract name must be a non-empty string');
    }
    if (!address || typeof address !== 'string') {
      throw new TypeError('Contract address must be a non-empty string');
    }
    const cleanName = name.trim().toLowerCase();
    const cleanAddress = address.trim();
    this._contracts.set(cleanName, cleanAddress);
  },

  /**
   * Get the address for a micro-contract
   * @param {string} name - Micro-contract name
   * @returns {string} Contract address
   */
  get(name) {
    if (!name || typeof name !== 'string') {
      throw new TypeError('Contract name must be a non-empty string');
    }
    const cleanName = name.trim().toLowerCase();
    const addr = this._contracts.get(cleanName);
    if (!addr) {
      throw new Error(`Micro-contract "${name}" is not registered in ContractRegistry`);
    }
    return addr;
  },

  /**
   * Check if a micro-contract is registered
   * @param {string} name
   * @returns {boolean}
   */
  has(name) {
    if (!name || typeof name !== 'string') return false;
    return this._contracts.has(name.trim().toLowerCase());
  },

  /**
   * Get all registered micro-contracts
   * @returns {Object} Map of contract name to address
   */
  getAll() {
    return Object.fromEntries(this._contracts.entries());
  },

  /**
   * Reset registry to defaults
   */
  reset() {
    this._contracts = new Map(Object.entries(DEFAULT_CONTRACT_REGISTRY));
    return this;
  },
};

/**
 * Action-to-Micro-Contract Route Table
 */
const DEFAULT_ACTION_ROUTES = {
  // vision_records actions
  grant_access: 'vision_records',
  revoke_access: 'vision_records',
  get_record: 'vision_records',
  create_record: 'vision_records',
  update_record: 'vision_records',
  'rbac-grant': 'vision_records',
  'patient-record-fetch': 'vision_records',
  'data-fetch': 'vision_records',

  // identity actions
  register_patient: 'identity',
  verify_identity: 'identity',
  get_profile: 'identity',
  update_profile: 'identity',
  'identity-verify': 'identity',
  'patient-auth': 'identity',

  // key_manager actions
  rotate_key: 'key_manager',
  store_key: 'key_manager',
  get_public_key: 'key_manager',
  revoke_key: 'key_manager',
  'key-rotation': 'key_manager',
  delegate_access: 'key_manager',

  // audit actions
  log_event: 'audit',
  get_audit_trail: 'audit',
  verify_audit: 'audit',
  record_access_attempt: 'audit',
  'audit-log': 'audit',
  'compliance-audit': 'audit',

  // zk_verifier actions
  verify_zk_proof: 'zk_verifier',
  'zk-proof': 'zk_verifier',

  // ai_integration actions
  rotate_provider: 'ai_integration',
  'ai-diagnostic': 'ai_integration',
  evaluate_scan: 'ai_integration',

  // fhir converter actions
  convert_fhir: 'fhir',
  'fhir-convert': 'fhir',
};

/**
 * ContractRouter: Routes user actions and RPC calls to the corresponding micro-contract
 */
const ContractRouter = {
  _routes: new Map(Object.entries(DEFAULT_ACTION_ROUTES)),

  /**
   * Register a route mapping an action to a micro-contract
   * @param {string} action
   * @param {string} microContract
   */
  registerRoute(action, microContract) {
    if (!action || typeof action !== 'string') {
      throw new TypeError('Action must be a non-empty string');
    }
    if (!microContract || typeof microContract !== 'string') {
      throw new TypeError('Micro-contract name must be a non-empty string');
    }
    this._routes.set(action.trim().toLowerCase(), microContract.trim().toLowerCase());
  },

  /**
   * Determine the target micro-contract for an action
   * @param {string} action
   * @returns {string} Micro-contract identifier
   */
  getContractForAction(action) {
    if (!action || typeof action !== 'string') {
      throw new TypeError('Action must be a non-empty string');
    }
    const cleanAction = action.trim().toLowerCase();

    // If the action matches directly a registered micro-contract name, route directly
    if (ContractRegistry.has(cleanAction)) {
      return cleanAction;
    }

    const microContract = this._routes.get(cleanAction);
    if (!microContract) {
      throw new Error(`No micro-contract route registered for action: "${action}"`);
    }
    return microContract;
  },

  /**
   * Route an action to its micro-contract name and resolved contract address
   * @param {string} action
   * @returns {{ action: string, microContract: string, contractAddress: string }}
   */
  routeAction(action) {
    const microContract = this.getContractForAction(action);
    const contractAddress = ContractRegistry.get(microContract);
    return {
      action,
      microContract,
      contractAddress,
    };
  },

  /**
   * Get all registered routes
   * @returns {Object}
   */
  getAllRoutes() {
    return Object.fromEntries(this._routes.entries());
  },

  /**
   * Reset routes to defaults
   */
  reset() {
    this._routes = new Map(Object.entries(DEFAULT_ACTION_ROUTES));
    return this;
  },
};

/**
 * SorobanRPC: Dispatches RPC invocations to the designated micro-contract
 */
const SorobanRPC = {
  rpcUrl: 'https://soroban-testnet.stellar.org',
  invocationHistory: [],

  /**
   * Set Soroban RPC endpoint URL
   * @param {string} url
   */
  setRpcUrl(url) {
    if (url && typeof url === 'string') {
      this.rpcUrl = url.trim();
    }
  },

  /**
   * Build Soroban JSON-RPC call payload for an action
   * @param {string} action
   * @param {Object} params
   * @param {Object} options
   * @returns {Object} JSON-RPC request structure
   */
  buildPayload(action, params = {}, options = {}) {
    const { microContract, contractAddress } = ContractRouter.routeAction(action);
    return {
      jsonrpc: '2.0',
      id: options.rpcId || `rpc-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
      method: options.method || 'simulateTransaction',
      params: {
        contractAddress,
        microContract,
        action,
        functionName: options.functionName || action,
        args: params,
        auth: options.auth || null,
        network: options.network || 'testnet',
      },
    };
  },

  /**
   * Invoke a micro-contract action via Soroban RPC
   * @param {string} action - Action or method name
   * @param {Object} params - Arguments for the contract method
   * @param {Object} options - Invocation options (pendingMsg, successMsg, errorMsg, simulateFailure, rpcUrl, etc.)
   * @returns {Promise<Object>} Execution result
   */
  async invoke(action, params = {}, options = {}) {
    const route = ContractRouter.routeAction(action);
    const { microContract, contractAddress } = route;
    const payload = this.buildPayload(action, params, options);

    const callId = options.callId || `call-${action}-${Date.now()}`;
    const pendingMsg = options.pendingMsg || `Invoking [${microContract}]::${action}...`;
    const successMsg =
      options.successMsg ||
      `[${microContract}] Transaction Confirmed (${truncateMiddle(contractAddress, 8, 6)})`;
    const errorMsg = options.errorMsg || `[${microContract}] Transaction Failed`;

    const execution = await CrossContractCall.execute(
      callId,
      async () => {
        // Simulated network delay or real fetch if custom transport is provided
        const delay = typeof options.delay === 'number' ? options.delay : 800;
        await new Promise((resolve) => setTimeout(resolve, delay));

        if (options.simulateFailure) {
          throw new Error(
            `Micro-contract [${microContract}] reverted: simulated transaction failure`
          );
        }

        const response = {
          success: true,
          microContract,
          contractAddress,
          action,
          payload,
          returnValue:
            options.mockResult !== undefined
              ? options.mockResult
              : { status: 'OK', ledger: 1789210 },
          txHash: `0x${Array.from({ length: 32 }, () => Math.floor(Math.random() * 16).toString(16)).join('')}`,
          timestamp: new Date().toISOString(),
        };

        return response;
      },
      {
        pendingMsg,
        successMsg,
        errorMsg,
        simulateFailure: Boolean(options.simulateFailure),
        failureRate: options.failureRate || 0,
      }
    );

    const record = {
      action,
      microContract,
      contractAddress,
      status: execution.status,
      timestamp: Date.now(),
      error: execution.error || null,
    };
    this.invocationHistory.push(record);

    return {
      ...execution,
      microContract,
      contractAddress,
      action,
      payload,
    };
  },

  /**
   * Get history of RPC invocations
   */
  getHistory() {
    return [...this.invocationHistory];
  },

  /**
   * Clear invocation history
   */
  clearHistory() {
    this.invocationHistory = [];
  },
};

// Addresses are supplied by the deployment page through window.RETINAX_CONTRACTS.
// A wallet integration can install window.RetinaXRPC.invokeContract to submit calls.
const CONTRACT_ACTIONS = Object.freeze({
  grant_access: 'vision_records',
  revoke_access: 'vision_records',
  grant_consent: 'vision_records',
  revoke_consent: 'vision_records',
  register_identity: 'identity',
  verify_identity: 'identity',
  rotate_key: 'key_manager',
  append_audit: 'audit',
});

async function invokeContractAction(action, args = {}) {
  const contract = CONTRACT_ACTIONS[action];
  if (!contract) throw new Error(`Unsupported contract action: ${action}`);
  const rpc = window.RetinaXRPC;
  if (!rpc || typeof rpc.invokeContract !== 'function') return null;

  const registry = window.RETINAX_CONTRACTS || {};
  const contractId = registry[contract];
  if (!contractId) throw new Error(`No deployed address configured for ${contract}`);
  return rpc.invokeContract({
    contract,
    contractId,
    action,
    args,
    rpcUrl: window.RETINAX_RPC_URL || '',
  });
}

const _root = typeof window !== 'undefined' ? window : typeof globalThis !== 'undefined' ? globalThis : {};
_root.RetinaXContractActions = CONTRACT_ACTIONS;
_root.invokeRetinaXContractAction = invokeContractAction;
if (typeof window !== 'undefined') {
  window.RetinaXContractActions = CONTRACT_ACTIONS;
  window.invokeRetinaXContractAction = invokeContractAction;
}


// Node/test compatibility: app.js stays the single entry module. The split modules
// (app.wallet.js, app.simulators.js) are classic browser scripts with no exports of
// their own, so they are appended and evaluated inside one function created in this
// module's scope. Their top-level declarations therefore see app.js helpers through
// the closure (like classic scripts see each other through the global scope), each
// file's trailing expose block publishes its API on the shared root, and repeated
// requires re-run everything without leaking global lexical bindings.
if (typeof module !== 'undefined' && module.exports) {
  const fs = require('node:fs');
  const path = require('node:path');
  const sharedRoot = typeof window !== 'undefined' ? window : globalThis;

  Object.assign(sharedRoot, {
    CONTRACT_ACTIONS,
    ContractRegistry,
    ContractRouter,
    CrossContractCall,
    DEFAULT_ACTION_ROUTES,
    DEFAULT_CONTRACT_REGISTRY,
    SorobanRPC,
    ToastSystem,
    truncateMiddle,
    initPageTransitions,
    initThemeToggle,
    readStoredTheme,
    writeStoredTheme,
  });
  sharedRoot.root = root;

  const splitSources = ['app.wallet.js', 'app.simulators.js']
    .map((name) => {
      const file = path.join(__dirname, name);
      return fs.existsSync(file) ? fs.readFileSync(file, 'utf8') : '';
    })
    .join('\n;\n');
  const runSplitModules = new Function('window', 'document', 'globalThis', splitSources);
  runSplitModules(
    sharedRoot,
    typeof document !== 'undefined' ? document : undefined,
    sharedRoot
  );

  module.exports = sharedRoot;
}
