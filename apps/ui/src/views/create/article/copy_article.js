const send = async ({ text, html }) => {
  try {
    const build = (value, type) => new Blob([value], { type });
    const item = new ClipboardItem({
      "text/plain": build(text, "text/plain"),
      "text/html": build(html, "text/html"),
    });
    await navigator.clipboard.write([item]);
  } catch {
    await navigator.clipboard.writeText(text);
  }
};
