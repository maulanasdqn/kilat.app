(async () => {
  const MAX_PAGES = 5;
  const MAX_TEXTS = 60;
  const MAX_LETTERS = 400;
  const MAX_ADDRESSES = 40;
  const MAX_BYTES = 3000000;
  const LOAD_MILLIS = 8000;
  const ADDRESS = /[a-z0-9][a-z0-9._%+-]*@[a-z0-9-]+(?:\.[a-z0-9-]+)*\.[a-z]{2,}/gi;
  const FILES = /\.(png|jpe?g|gif|webp|svg|css|js)$/i;
  const SIGNALS = /unsolicited|solicit|advertis|marketing|give, sell|transfer addresses|\b[A-Z]{2},?\s+\d{5}\b/;
  const BLOCKS = 'address, br, div, dd, dt, footer, h1, h2, h3, h4, h5, li, p, section, td, tr';
  const RANKS = [
    ['contact', /contact|get-in-touch|reach-us/i],
    ['about', /about|our-story|who-we-are/i],
    ['other', /terms|legal|imprint|privacy/i],
  ];
  const findKind = (path) => (RANKS.find(([, sign]) => sign.test(path)) || [])[0];
  const listLinks = () => {
    const found = new Map();
    document.querySelectorAll('a[href]').forEach((node) => {
      let link;
      try {
        link = new URL(node.getAttribute('href'), window.location.href);
      } catch (error) {
        return;
      }
      const kind = findKind(link.pathname);
      const url = `${link.origin}${link.pathname}`;
      const isOwn = link.origin === window.location.origin && link.pathname !== window.location.pathname;
      if (kind && isOwn && !found.has(url)) found.set(url, kind);
    });
    const pages = [...found].map(([url, kind]) => ({ url, kind }));
    const order = RANKS.map(([kind]) => kind);
    const picked = order.flatMap((kind) => pages.filter((page) => page.kind === kind).slice(0, 2));
    return picked.slice(0, MAX_PAGES);
  };
  const readPage = async (page) => {
    const stop = new AbortController();
    const timer = setTimeout(() => stop.abort(), LOAD_MILLIS);
    try {
      const answer = await fetch(page.url, { credentials: 'omit', signal: stop.signal });
      const isPage = (answer.headers.get('content-type') || '').includes('text/html');
      if (!answer.ok || !isPage) return null;
      const html = (await answer.text()).slice(0, MAX_BYTES);
      return { ...page, root: new DOMParser().parseFromString(html, 'text/html') };
    } catch (error) {
      return null;
    } finally {
      clearTimeout(timer);
    }
  };
  const readText = (root) => {
    const body = root.body.cloneNode(true);
    body.querySelectorAll('script, style, noscript, template, svg').forEach((node) => node.remove());
    body.querySelectorAll(BLOCKS).forEach((node) => node.after('\n'));
    return body.textContent;
  };
  const readLinked = (root) => [...root.querySelectorAll('a[href^="mailto:" i]')].map((node) => {
    const text = node.getAttribute('href').slice(7).split('?')[0];
    try {
      return decodeURIComponent(text);
    } catch (error) {
      return text;
    }
  });
  const readAddresses = (page, text) => {
    const found = [...readLinked(page.root), text].flatMap((part) => part.match(ADDRESS) || []);
    const own = found.map((address) => address.toLowerCase()).filter((address) => !FILES.test(address));
    return [...new Set(own)].map((address) => ({ address, page: page.kind, url: page.url }));
  };
  const readSignals = (text) => {
    const lines = text.split(/(?<=[.!?])\s+|\n+/).map((line) => line.replace(/\s+/g, ' ').trim());
    return lines.filter((line) => SIGNALS.test(line)).map((line) => line.slice(0, MAX_LETTERS));
  };
  const home = { url: `${window.location.origin}${window.location.pathname}`, kind: 'home', root: document };
  const pages = (await Promise.all(listLinks().map(readPage))).filter(Boolean);
  const order = ['contact', 'home', 'about', 'other'];
  const sorted = [home, ...pages].sort((left, right) => order.indexOf(left.kind) - order.indexOf(right.kind));
  const read = sorted.map((page) => ({ page, text: readText(page.root) }));
  const addresses = read.flatMap(({ page, text }) => readAddresses(page, text));
  const first = addresses.filter((row, place) => addresses.findIndex((one) => one.address === row.address) === place);
  return {
    host: window.location.hostname,
    addresses: first.slice(0, MAX_ADDRESSES),
    texts: [...new Set(read.flatMap(({ text }) => readSignals(text)))].slice(0, MAX_TEXTS),
  };
})()
