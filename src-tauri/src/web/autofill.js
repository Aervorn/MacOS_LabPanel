// Repris de swift/LabPanel/Services/Autofill.swift (0.2.3). Depuis la 0.3.3, on ne remplit tout seul qu'à la
// connexion : un formulaire présent à l'arrivée sur la page, une adresse de connexion, ou une vraie fenêtre de
// connexion. Un formulaire apparu après un clic (réglages, intégration, registre…) n'est pas touché.
(() => {
  if (window.__labpanelAutofill) return;
  const channel = window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.labpanelAutofill;
  if (!channel) return;

  const USER_HINT = /user|login|account|e-?mail|identifi|utilisateur|nom/i;
  const SUBMIT_TEXT = /^(log ?in|sign ?in|se connecter|connexion|connect|next|suivant|continuer|continue)$/i;
  // Plus strict que SUBMIT_TEXT : ni « Suivant » ni « Connect », que des formulaires de réglages emploient.
  const LOGIN_TEXT = /^(log ?in|sign ?in|se connecter|connexion|s['’]identifier|anmelden|einloggen|iniciar sesión|accedi|inloggen)$/i;
  const WINDOWS = 'dialog, [role=dialog], [role=alertdialog], .x-window, .modal';
  const TEXT_TYPES = new Set(['', 'text', 'email', 'tel']);
  const SEARCH_HINT = /search|recherche|cherch|filter|filtre|query|find/i;
  const LOGIN_PATH = /(^|[\/#?_.-])(log-?in|sign-?in|signin|connexion|authenticate)([\/#?_.-]|$)/i;
  const NON_DATA_TYPES = new Set(['checkbox', 'radio', 'hidden', 'submit', 'button', 'image', 'reset', 'file', 'range', 'color', 'password']);

  function isUsable(el) {
    if (!el || el.disabled || el.readOnly) return false;
    const rect = el.getBoundingClientRect();
    if (rect.width < 2 || rect.height < 2) return false;
    const style = getComputedStyle(el);
    return style.visibility !== 'hidden' && style.display !== 'none' && style.opacity !== '0';
  }

  // Tous les champs, y compris ceux des shadow roots ouverts.
  function collect(root, inputs, buttons) {
    for (const el of root.querySelectorAll('*')) {
      const tag = el.tagName;
      if (tag === 'INPUT') {
        const type = (el.getAttribute('type') || '').toLowerCase();
        if (type === 'submit' || type === 'button') buttons.push(el); else inputs.push(el);
      } else if (tag === 'BUTTON' || el.getAttribute('role') === 'button' || (tag === 'A' && el.classList.contains('x-btn'))) {
        buttons.push(el);
      }
      if (el.shadowRoot) collect(el.shadowRoot, inputs, buttons);
    }
  }

  function describe(el) {
    return [el.name, el.id, el.getAttribute('autocomplete'), el.placeholder, el.getAttribute('aria-label')].join(' ');
  }

  function typeOf(el) { return (el.getAttribute('type') || '').toLowerCase(); }

  function isSearch(el) {
    const role = (el.getAttribute('role') || '').toLowerCase();
    return typeOf(el) === 'search' || role === 'searchbox' || role === 'combobox'
      || SEARCH_HINT.test(describe(el)) || !!el.closest('[role=search], search');
  }

  // Le bloc qui contient le champ : son formulaire, sinon la fenêtre (dialogue) qui l'entoure, sinon sa racine.
  function scopeOf(el) {
    return el.form || el.closest('form, dialog, [role=dialog], [role=alertdialog], .x-window, .modal') || el.getRootNode();
  }

  function inScope(el, scope) {
    return scope.contains ? scope.contains(el) : el.getRootNode() === scope;
  }

  // `ha-authorize` : la page de connexion de Home Assistant, dont l'adresse (/auth/authorize) ne dit rien.
  function onLoginPath() {
    return LOGIN_PATH.test(location.pathname + location.hash) || !!document.querySelector('ha-authorize');
  }

  // L'app Home Assistant, ou un module affiché dedans : elle se connecte sur une page à part, donc jamais ici.
  function inHomeAssistant() {
    try {
      return !!(document.querySelector('home-assistant') || window.top.document.querySelector('home-assistant'));
    } catch (error) {
      return false; // Page d'un autre site autour de celle-ci.
    }
  }

  function labelOf(button) {
    return ((button.innerText || button.textContent || button.value || '') + '').trim();
  }

  // Une fenêtre de connexion qui revient quand la session expire (Proxmox) : un identifiant, un mot de passe
  // et un bouton « Login », dans le même bloc.
  function looksLikeLogin(user, password, scope, buttons) {
    const zone = password.closest(WINDOWS) || scope;
    return !!user && buttons.some((b) => inScope(b, zone) && LOGIN_TEXT.test(labelOf(b)));
  }

  function findFields(strict) {
    const inputs = [], buttons = [];
    collect(document, inputs, buttons);
    const usable = inputs.filter(isUsable);
    const passwords = usable.filter((el) => el.type === 'password');
    const data = usable.filter((el) => !NON_DATA_TYPES.has(typeOf(el)) && !isSearch(el));
    const texts = data.filter((el) => TEXT_TYPES.has(typeOf(el)));
    const visibleButtons = buttons.filter(isUsable);

    if (passwords.length === 1) {
      // Plusieurs champs mot de passe : changement de mot de passe, on n'y touche pas.
      const password = passwords[0];
      if ((password.getAttribute('autocomplete') || '').toLowerCase() === 'new-password') return null;
      const scope = scopeOf(password);
      const scopedData = data.filter((el) => inScope(el, scope));
      // Un formulaire de connexion : l'identifiant et au plus un autre champ (domaine, code…).
      // Au-delà, c'est un formulaire de réglages (registre, LDAP, notification…).
      if (scopedData.length > 2) return null;
      const scopedTexts = texts.filter((el) => inScope(el, scope));
      let user = null;
      for (const el of scopedTexts) {
        if (el.compareDocumentPosition(password) & Node.DOCUMENT_POSITION_FOLLOWING) user = el;
      }
      if (!user) user = scopedTexts.find((el) => USER_HINT.test(describe(el))) || null;
      // Pas à l'arrivée sur la page : le mot de passe demandé est sans doute celui d'autre chose.
      if (strict && Date.now() > passwordExpected && !onLoginPath()
        && !looksLikeLogin(user, password, scope, visibleButtons)) return null;
      return { user, password, buttons: visibleButtons };
    }
    // Identifiant seul (première étape de DSM 7) : jamais une fois connecté, sauf sur une page de connexion.
    if (passwords.length === 0 && (!strict || onLoginPath()) && data.length > 0 && data.length <= 2) {
      const user = texts.find((el) => (el.getAttribute('autocomplete') || '').toLowerCase() === 'username')
        || texts.find((el) => USER_HINT.test(describe(el)));
      if (user) return { user, password: null, buttons: visibleButtons };
    }
    return null;
  }

  const valueSetter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;

  function setValue(el, value) {
    el.focus();
    valueSetter.call(el, value);
    el.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true, inputType: 'insertText', data: value }));
    el.dispatchEvent(new Event('change', { bubbles: true, composed: true }));
    el.dispatchEvent(new KeyboardEvent('keyup', { bubbles: true, composed: true, key: 'Unidentified' }));
  }

  function pressEnter(el) {
    for (const type of ['keydown', 'keypress', 'keyup']) {
      el.dispatchEvent(new KeyboardEvent(type, {
        bubbles: true, cancelable: true, composed: true, key: 'Enter', code: 'Enter', keyCode: 13, which: 13
      }));
    }
  }

  function submit(fields) {
    const field = fields.password || fields.user;
    const form = field.form;
    if (form && typeof form.requestSubmit === 'function') {
      const formButton = form.querySelector('button[type=submit], input[type=submit], button:not([type])');
      form.requestSubmit(formButton && isUsable(formButton) ? formButton : undefined);
      return;
    }
    const button = fields.buttons.find((b) => SUBMIT_TEXT.test(labelOf(b)));
    if (button) { button.click(); return; }
    pressEnter(field);
  }

  const filled = new WeakSet();
  let busy = false;
  // Connecté : le formulaire rempli a disparu, ou la page s'est ouverte sans formulaire de connexion.
  let signedIn = false;
  let sawLogin = false;
  let pending = null;
  // La page a reçu un clic ou une frappe : un formulaire qui apparaît ensuite a pu être ouvert par l'utilisateur.
  let touched = false;
  for (const type of ['pointerdown', 'keydown']) {
    window.addEventListener(type, (event) => { if (event.isTrusted) touched = true; }, true);
  }
  // Connexion en deux étapes (DSM) : jusqu'à quand attendre le mot de passe après l'identifiant.
  let passwordExpected = 0;

  function checkSignedIn() {
    if (pending && (!pending.isConnected || !isUsable(pending))) {
      if (pending.type !== 'password') passwordExpected = Date.now() + 60000;
      pending = null;
      signedIn = true;
    }
  }

  async function run(force) {
    if (busy) return;
    if (!force) {
      if (inHomeAssistant()) return;
      checkSignedIn();
    }
    const fields = findFields(!force && (signedIn || touched));
    if (!fields) return;
    sawLogin = true;
    const target = fields.password || fields.user;
    if (!force && filled.has(target)) return;
    busy = true;
    try {
      const reply = await channel.postMessage({ kind: 'credentials', force: !!force, step: fields.password ? 'password' : 'username' });
      if (!reply) return;
      if (fields.user && reply.username && (force || !fields.user.value)) setValue(fields.user, reply.username);
      if (fields.password) {
        setValue(fields.password, reply.password);
        passwordExpected = 0;
      }
      filled.add(target);
      pending = target;
      if (reply.submit) setTimeout(() => submit(fields), 300);
    } catch (error) {
      // Pas de réponse de l'app : on n'insiste pas.
    } finally {
      busy = false;
    }
  }

  let watching = false;

  // Au chargement, puis quand l'app annonce un changement (mode, identifiant) : pas besoin de recharger la page.
  async function start() {
    let config = null;
    try {
      config = await channel.postMessage({ kind: 'config' });
    } catch (error) {
      return;
    }
    if (!config || !config.enabled) return;
    if (watching) { run(false); return; }
    watching = true;
    let timer = null;
    const schedule = () => {
      if (timer) return;
      timer = setTimeout(() => { timer = null; run(false); }, 400);
    };
    schedule();
    // Les pages qui construisent leur formulaire après coup (Proxmox, DSM…), et le retour
    // de la fenêtre de connexion quand une session expire.
    new MutationObserver(schedule).observe(document, {
      subtree: true, childList: true, attributes: true, attributeFilter: ['style', 'class', 'hidden']
    });
    // Le shadow DOM échappe à l'observateur : quelques passages de plus après le chargement.
    let polls = 0;
    const poll = setInterval(() => {
      run(false);
      if (++polls >= 15) {
        clearInterval(poll);
        if (!sawLogin) signedIn = true;
      }
    }, 1500);
    window.addEventListener('focus', schedule);
    document.addEventListener('visibilitychange', schedule);
  }

  window.__labpanelAutofill = { run, start };
  start();
})();
