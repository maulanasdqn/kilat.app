const select = (words) => {
  const fields = ["part-text", "part-heading"].map((id) => document.getElementById(id));
  const find = (field) => field.value.toLowerCase().indexOf(words.toLowerCase());
  const field = fields.find((field) => field && words && find(field) >= 0);
  if (!field) return;
  const start = find(field);
  field.focus();
  field.setSelectionRange(start, start + words.length);
  field.scrollTop = (field.scrollHeight * start) / field.value.length - field.clientHeight / 2;
};
