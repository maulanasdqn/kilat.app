if (!window.kilatKeys) {
  window.kilatKeys = true;
  const FIELDS = 'input, textarea, select, [contenteditable="true"]';

  document.addEventListener('keydown', (event) => {
    const hasOther = event.ctrlKey || event.metaKey || event.altKey;
    if (hasOther || event.repeat || event.isComposing || event.key.length !== 1) return;
    if (event.target.closest?.(FIELDS) || document.querySelector('[role="dialog"]')) return;
    const buttons = [...document.querySelectorAll('[aria-keyshortcuts]')];
    const key = event.key.toUpperCase();
    const button = buttons.find((one) => {
      const isWanted = one.getAttribute('aria-keyshortcuts') === key && !one.disabled;
      return isWanted && one.getClientRects().length > 0;
    });
    if (!button) return;
    event.preventDefault();
    button.focus({ preventScroll: true });
    button.click();
  });
}
