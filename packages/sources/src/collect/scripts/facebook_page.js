(() => {
  const patterns = [/"associated_page_id":"(\d+)"/, /"delegate_page_id":"(\d+)"/, /"pageID":"(\d+)"/];
  const html = document.documentElement.innerHTML;
  const found = patterns.map((pattern) => html.match(pattern)).find((match) => match);
  return { page_id: found ? found[1] : null };
})()
