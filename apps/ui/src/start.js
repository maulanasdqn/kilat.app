const fields = document.querySelectorAll("input, textarea");
for (const field of fields) {
  const isWritten = field.value && field.value !== field.defaultValue;
  if (isWritten) field.dispatchEvent(new Event("input", { bubbles: true }));
}
const held = window.kilatHeld;
delete window.kilatHeld;
for (const name of ["submit", "click"]) {
  document.removeEventListener(name, window.kilatHold, true);
}
if (held?.target.isConnected) {
  held.target.removeAttribute("aria-busy");
  await new Promise((done) => setTimeout(done));
  if (held.type === "submit") held.target.requestSubmit();
  else held.target.click();
}
