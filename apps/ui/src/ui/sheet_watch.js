if (!window.kilatSheets) {
  const sheets = [];
  const push = history.pushState.bind(history);
  const FIELDS = 'a[href], button, input, select, textarea, summary, [tabindex="0"]';
  let entries = 0;
  let address = null;

  const count = () => sheets.filter((sheet) => sheet.canClose).length;
  const findTop = () => sheets[sheets.length - 1];
  const close = (sheet) => { try { sheet.send('close'); } catch {} };
  const listFields = (node) => [...node.querySelectorAll(FIELDS)]
    .filter((field) => !field.disabled && field.getClientRects().length > 0);

  history.pushState = (...values) => {
    if (entries === 0) return push(...values);
    entries = 0;
    return history.replaceState(...values);
  };

  const removeExtraSteps = () => {
    const extra = entries - count();
    if (extra <= 0) return;
    entries -= extra;
    address = [history.state, location.href];
    history.go(-extra);
  };

  window.addEventListener('popstate', () => {
    if (address) {
      const [state, href] = address;
      address = null;
      if (href !== location.href) history.replaceState(state, '', href);
      return;
    }
    if (entries === 0) return;
    entries -= 1;
    const top = sheets.filter((sheet) => sheet.canClose).pop();
    if (top) close(top);
  }, true);

  const findHeading = () => document.querySelector('main h1');
  const moveTo = (node) => {
    if (!node) return;
    node.tabIndex = -1;
    node.focus({ preventScroll: true });
  };

  const moveInside = (event, node) => {
    const fields = listFields(node);
    const now = document.activeElement;
    const [first, last] = [fields[0] || node, fields[fields.length - 1] || node];
    const isOutside = !node.contains(now) || now === node;
    if (event.shiftKey ? isOutside || now === first : isOutside || now === last) {
      event.preventDefault();
      (event.shiftKey ? last : first).focus();
    }
  };

  document.addEventListener('keydown', (event) => {
    const top = findTop();
    if (!top || top.isPage || event.isComposing) return;
    if (event.key === 'Tab') moveInside(event, top.node);
    if (event.key !== 'Escape' || !top.canClose) return;
    event.preventDefault();
    close(top);
  }, true);

  const restore = (sheet) => {
    const now = document.activeElement;
    const isFree = !now || now === document.body;
    if (!isFree) return;
    if (sheet.isPage) moveTo(findHeading());
    else if (sheet.opener?.isConnected) sheet.opener.focus({ preventScroll: true });
  };

  const restoreClosed = () => {
    const closed = sheets.filter((sheet) => !sheet.node.isConnected);
    if (closed.length === 0) return;
    closed.forEach((sheet) => sheets.splice(sheets.indexOf(sheet), 1));
    closed.reverse().forEach(restore);
    setTimeout(removeExtraSteps, 60);
  };
  new MutationObserver(restoreClosed).observe(document.body, { childList: true, subtree: true });

  let clicked = null;
  document.addEventListener('click', (event) => {
    clicked = event.target.closest?.('button, a[href]');
  }, true);

  window.kilatSheets = {
    open(kind, canClose, send) {
      const node = [...document.querySelectorAll(`[data-${kind}="new"]`)].pop();
      if (!node) return;
      const isPage = kind === 'step';
      node.dataset[kind] = 'open';
      const now = document.activeElement;
      const opener = !now || now === document.body ? clicked : now;
      sheets.push({ node, isPage, canClose, send, opener });
      if (isPage) moveTo(findHeading());
      else if (!node.contains(now)) moveTo(node);
      else node.tabIndex = -1;
      if (entries >= count()) return;
      entries += 1;
      push(history.state, '', location.href);
    },
  };
}
