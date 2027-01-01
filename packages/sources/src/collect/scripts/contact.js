(async () => {
  const MAX_PAGES = 5;
  const MAX_TEXTS = 60;
  const MAX_LETTERS = 400;
  const MAX_ADDRESSES = 40;
  const MAX_NAME = 80;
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
  const GUESSES = ['/pages/contact', '/pages/contact-us'];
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
      const isHome = new URL(answer.url).pathname === '/';
      if (!answer.ok || !isPage || isHome) return null;
      const html = (await answer.text()).slice(0, MAX_BYTES);
      return { ...page, root: new DOMParser().parseFromString(html, 'text/html') };
    } catch (error) {
      return null;
    } finally {
      clearTimeout(timer);
    }
  };
  const readName = () => {
    const tag = document.querySelector('meta[property="og:site_name"]');
    const own = tag && (tag.getAttribute('content') || '').trim();
    if (own) return own.slice(0, MAX_NAME);
    const readPlain = (text) => text.toLowerCase().replace(/[^a-z0-9]/g, '');
    const host = readPlain(window.location.hostname.replace(/^www\./, '').split('.')[0]);
    const parts = document.title.split(/\s+[|\u2013\u2014\u00b7:-]\s+/).map((part) => part.trim()).filter(Boolean);
    const isOwn = (part) => readPlain(part) && (host.includes(readPlain(part)) || readPlain(part).includes(host));
    return (parts.find(isOwn) || parts[0] || '').slice(0, MAX_NAME) || null;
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
  const readAll = async (list) => {
    const pages = (await Promise.all(list.map(readPage))).filter(Boolean);
    return pages.map((page) => ({ page, text: readText(page.root) }));
  };
  const listAddresses = (rows) => rows.flatMap(({ page, text }) => readAddresses(page, text));
  const listGuesses = (links) => {
    const pages = GUESSES.map((path) => ({ url: `${window.location.origin}${path}`, kind: 'contact' }));
    return pages.filter((page) => page.url !== home.url && !links.some((link) => link.url === page.url));
  };
  const links = listLinks();
  const linked = [{ page: home, text: readText(document) }, ...(await readAll(links))];
  const domain = window.location.hostname.replace(/^www\./, '');
  const hasOwn = listAddresses(linked).some((row) => row.address.endsWith(`@${domain}`));
  const guessed = hasOwn ? [] : await readAll(listGuesses(links));
  const order = ['contact', 'home', 'about', 'other'];
  const read = [...linked, ...guessed];
  read.sort((left, right) => order.indexOf(left.page.kind) - order.indexOf(right.page.kind));
  const addresses = listAddresses(read);
  const first = addresses.filter((row, place) => addresses.findIndex((one) => one.address === row.address) === place);
  return {
    host: window.location.hostname,
    name: readName(),
    addresses: first.slice(0, MAX_ADDRESSES),
    texts: [...new Set(read.flatMap(({ text }) => readSignals(text)))].slice(0, MAX_TEXTS),
  };
})()
