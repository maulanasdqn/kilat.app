clearTimeout(window.kilatLate);
document.getElementById("kilat-late")?.remove();
for (const image of document.images) {
  if (image.complete && !image.naturalWidth) image.dispatchEvent(new Event("error"));
}
document.removeEventListener("input", window.kilatType, true);
const words = window.kilatWords ?? new Map();
for (const field of document.querySelectorAll("input, textarea")) {
  if (field.value && field.value !== field.defaultValue && !words.has(field)) words.set(field, field.value);
}
window.kilatWords = new Map();
for (const [field, text] of words) {
  if (!field.isConnected || field.type === "checkbox" || field.type === "file") continue;
  field.value = text;
  field.dispatchEvent(new Event("input", { bubbles: true }));
}
const held = window.kilatHeld ?? new Map();
delete window.kilatHeld;
for (const name of ["submit", "click"]) {
  document.removeEventListener(name, window.kilatHold, true);
}
for (const [target, type] of held) {
  target.removeAttribute("aria-busy");
  await new Promise((done) => setTimeout(done));
  if (!target.isConnected) continue;
  if (type === "submit") target.requestSubmit();
  else target.click();
}
