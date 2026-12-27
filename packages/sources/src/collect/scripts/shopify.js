(async () => {
  const MAX_PRODUCTS = 250;
  const MAX_PAGES = 1;
  const MAX_DESCRIPTION = 500;
  const readJson = async (path) => {
    const answer = await fetch(path, { credentials: 'omit' });
    if (!answer.ok) return null;
    return answer.json().catch(() => null);
  };
  const readHandle = (href) => {
    const part = (href || '').split('/products/')[1];
    return part ? part.split(/[?#/]/)[0] : null;
  };
  const readRanks = async () => {
    const answer = await fetch('/collections/all?sort_by=best-selling', { credentials: 'omit' });
    if (!answer.ok) return [];
    const page = new DOMParser().parseFromString(await answer.text(), 'text/html');
    const root = page.querySelector('main') || page.body;
    const handles = [];
    root.querySelectorAll('a[href*="/products/"]').forEach((link) => {
      const handle = readHandle(link.getAttribute('href'));
      if (handle && !handles.includes(handle)) handles.push(handle);
    });
    return handles;
  };
  const answer = await fetch('/meta.json', { credentials: 'omit' }).catch(() => null);
  if (!answer) return null;
  if (!answer.ok && ![404, 410].includes(answer.status)) return null;
  const meta = answer.ok ? await answer.json().catch(() => null) : null;
  if (!meta || !meta.myshopify_domain) return { shop: null, products: [], is_other_site: true };
  const readProducts = async () => {
    const rows = [];
    for (let page = 1; page <= MAX_PAGES; page += 1) {
      const answer = await readJson(`/products.json?limit=${MAX_PRODUCTS}&page=${page}`);
      const found = (answer && answer.products) || [];
      rows.push(...found);
      if (found.length < MAX_PRODUCTS) break;
    }
    return rows;
  };
  const items = await readProducts();
  const ranks = await readRanks();
  const origin = window.location.origin;
  const readText = (html) => {
    if (!html) return null;
    const page = new DOMParser().parseFromString(html.replace(/</g, ' <'), 'text/html');
    page.querySelectorAll('script, style').forEach((node) => node.remove());
    const text = (page.body.textContent || '').replace(/\s+/g, ' ').trim();
    return text.slice(0, MAX_DESCRIPTION) || null;
  };
  const buildProduct = (item) => {
    const variant = (item.variants || [])[0] || {};
    const image = (item.images || [])[0] || {};
    const rank = ranks.indexOf(item.handle) + 1;
    return {
      title: item.title,
      url: `${origin}/products/${item.handle}`,
      price: variant.price || null,
      image: image.src || null,
      launched_at: item.published_at || item.created_at || null,
      product_type: item.product_type || null,
      description: readText(item.body_html),
      rank: rank > 0 ? rank : null,
    };
  };
  const MAX_SCRIPTS = 300;
  const MAX_LINKS = 60;
  const PIXEL_SPAN = 60000;
  const MARKS = ['fbq(', 'ttq.load', 'gtag(', 'pintrk(', 'snaptr(', 'twq(', 'uetq', 'rdt('];
  const SOCIAL_HOSTS = /(instagram|facebook|tiktok|youtube|pinterest|twitter|linkedin|threads|snapchat)\.(com|net)|\/\/(www\.)?x\.com/i;
  const PIXEL_PATTERN = /"configuration":"((?:[^"\\]|\\.)*)","eventPayloadVersion"[^}]*?"type":"\w+"(?:,"apiClientId":(\d+))?/g;
  const listUnique = (items) => [...new Set(items.filter(Boolean))];
  const readAddress = (url) => {
    try {
      const address = new URL(url, origin);
      return address.host + address.pathname;
    } catch (error) {
      return null;
    }
  };
  const readPixelKey = (match) => {
    try {
      const keys = Object.keys(JSON.parse(JSON.parse(`"${match[1]}"`)) || {});
      return `${match[2] || ''}:${keys.join('|')}`;
    } catch (error) {
      return `${match[2] || ''}:`;
    }
  };
  const readStack = () => {
    const scripts = [...document.scripts];
    const loaded = performance.getEntriesByType('resource')
      .filter((entry) => entry.initiatorType === 'script')
      .map((entry) => entry.name);
    const sources = scripts.map((node) => node.src).concat(loaded);
    const inline = scripts.filter((node) => !node.src).map((node) => node.textContent || '').join(' ');
    const start = inline.indexOf('webPixelsConfigList');
    const pixels = start < 0 ? '' : inline.slice(start, start + PIXEL_SPAN);
    const links = [...document.querySelectorAll('a[href]')].map((link) => link.href);
    const theme = (window.Shopify && window.Shopify.theme) || {};
    return {
      script_urls: listUnique(sources.map(readAddress)).slice(0, MAX_SCRIPTS),
      marks: MARKS.filter((mark) => inline.includes(mark)),
      pixel_keys: listUnique([...pixels.matchAll(PIXEL_PATTERN)].map(readPixelKey)),
      social_urls: listUnique(links.filter((href) => SOCIAL_HOSTS.test(href))).slice(0, MAX_LINKS),
      theme: theme.schema_name || theme.name || null,
    };
  };
  return {
    stack: readStack(),
    shop: {
      domain: meta.domain || window.location.hostname,
      name: meta.name || window.location.hostname,
      currency: meta.currency || null,
      country: meta.country || null,
      description: meta.description || null,
      product_count: meta.published_products_count ?? null,
      ship_country_count: Array.isArray(meta.ships_to_countries) ? meta.ships_to_countries.length : null,
    },
    products: items.map(buildProduct),
  };
})()
