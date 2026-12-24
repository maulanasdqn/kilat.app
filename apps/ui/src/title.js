const turn = (window.kilatTitle || 0) + 1;
window.kilatTitle = turn;
const first = document.activeElement;
for (let count = 0; count < 40 && window.kilatTitle === turn; count += 1) {
  const title = document.querySelector('main h1');
  const now = document.activeElement;
  const isFree = !now || now === document.body || now === first || now.tagName === 'H1';
  if (!isFree || document.querySelector('[data-sheet]')) break;
  if (title && title !== now) {
    title.tabIndex = -1;
    title.focus({ preventScroll: true });
  }
  await new Promise((done) => setTimeout(done, 100));
}
