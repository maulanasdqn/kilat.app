(async () => {
  const MAX_PRODUCTS = 60;
  const MAX_COLORS = 4;
  const MIN_SPREAD = 24;
  const MAX_TEXTS = 200;
  const MAX_LETTERS = 600;
  const readJson = async (path) => {
    const answer = await fetch(path, { credentials: 'omit' }).catch(() => null);
    if (!answer || !answer.ok) return null;
    return answer.json().catch(() => null);
  };
  const readMeta = (name) => {
    const tag = document.querySelector(`meta[property="${name}"], meta[name="${name}"]`);
    return (tag && tag.getAttribute('content')) || null;
  };
  const readLinked = () => {
    const nodes = [];
    document.querySelectorAll('script[type="application/ld+json"]').forEach((tag) => {
      try {
        const value = JSON.parse(tag.textContent);
        nodes.push(...[].concat(value['@graph'] || value));
      } catch (error) {
        return;
      }
    });
    return nodes.filter(Boolean);
  };
  const isType = (node, name) => [].concat(node['@type'] || []).includes(name);
  const toUrl = (value) => {
    const text = value && typeof value === 'object' ? value.url || value.contentUrl : value;
    try {
      return text ? new URL(text, window.location.href).href : null;
    } catch (error) {
      return null;
    }
  };
  const toHex = (text) => {
    const parts = (text || '').match(/[\d.]+/g);
    if (!parts || parts.length < 3 || Number(parts[3] ?? 1) < 0.5) return null;
    const [red, green, blue] = parts.map(Number);
    if (Math.max(red, green, blue) - Math.min(red, green, blue) < MIN_SPREAD) return null;
    return `#${[red, green, blue].map((part) => Math.round(part).toString(16).padStart(2, '0')).join('')}`;
  };
  const readColors = () => {
    const counts = new Map();
    const parts = 'header, footer, nav, button, a, h1, h2, [class*="btn"], [class*="button"]';
    [...document.querySelectorAll(parts)].slice(0, 600).forEach((node) => {
      const style = window.getComputedStyle(node);
      const weight = node.matches('a, h1, h2') ? 1 : 3;
      [toHex(style.backgroundColor), toHex(style.color)].filter(Boolean).forEach((color) => {
        counts.set(color, (counts.get(color) || 0) + weight);
      });
    });
    return [...counts].sort((left, right) => right[1] - left[1]).slice(0, MAX_COLORS).map(([color]) => color);
  };
  const readTexts = () => {
    const nodes = [...document.querySelectorAll('h1, h2, h3, p, li, blockquote, [class*="hero" i] span')];
    const shown = nodes.filter((node) => node.checkVisibility() && !node.closest('nav, form, noscript'));
    const texts = shown.map((node) => node.textContent.replace(/\s+/g, ' ').trim().slice(0, MAX_LETTERS));
    return [...new Set(texts.filter(Boolean))].slice(0, MAX_TEXTS);
  };
  const findLogo = (linked) => {
    const owner = linked.find((node) => node.logo && (isType(node, 'Organization') || isType(node, 'Store')));
    const image = document.querySelector('header img[class*="logo" i], header img[alt*="logo" i], a[href="/"] img');
    const icon = document.querySelector('link[rel="apple-touch-icon"], link[rel~="icon"][sizes], link[rel~="icon"]');
    return toUrl(owner && owner.logo) || (image && image.currentSrc) || toUrl(icon && icon.href);
  };
  const linked = readLinked();
  const catalog = await readJson(`/products.json?limit=${MAX_PRODUCTS}`);
  const meta = catalog ? await readJson('/meta.json') : null;
  const shopItems = ((catalog && catalog.products) || []).map((item) => ({
    title: item.title,
    type: item.product_type || null,
  }));
  const linkedItems = linked.filter((node) => isType(node, 'Product')).map((node) => ({
    title: node.name,
    type: typeof node.category === 'string' ? node.category : null,
  }));
  const headings = [...document.querySelectorAll('h1, h2, h3')].map((node) => ({ title: node.textContent, type: null }));
  const found = [...shopItems, ...linkedItems];
  return {
    name: (meta && meta.name) || readMeta('og:site_name') || null,
    title: document.title || null,
    description: readMeta('description') || readMeta('og:description') || (meta && meta.description) || null,
    language: document.documentElement.lang || null,
    country: (meta && meta.country) || null,
    logo: findLogo(linked),
    colors: readColors(),
    texts: readTexts(),
    products: (found.length ? found : headings).slice(0, MAX_PRODUCTS),
  };
})()
