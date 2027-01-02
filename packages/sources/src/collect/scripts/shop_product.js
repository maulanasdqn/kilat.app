(async () => {
  const MAX_CHOICES = 300;
  const MAX_PHOTOS = 5;
  const MAX_DESCRIPTION = 500;
  const MAX_DETAILS = 1500;
  const GONE = [404, 410];
  const readSizes = READ_SIZES;
  const path = window.location.pathname.replace(/\/$/, '');
  const answer = await fetch(`${path}.json`, { credentials: 'omit' }).catch(() => null);
  if (!answer) return null;
  if (GONE.includes(answer.status)) return { is_gone: true };
  const found = answer.ok ? await answer.json().catch(() => null) : null;
  if (!found || !found.product) return null;
  const live = await fetch(`${path}.js`, { credentials: 'omit' }).catch(() => null);
  const shown = live && live.ok ? await live.json().catch(() => null) : null;
  const rows = (shown && shown.variants) || [];
  const stock = rows.length > 0 ? new Map(rows.map((size) => [size.id, size.available])) : null;
  const options = (found.product.options || []).filter((option) => option.name && option.name !== 'Title');
  const choices = options.map((option) => `${option.name}: ${(option.values || []).join(', ')}`);
  const photos = (found.product.images || []).map((image) => image.src).filter(Boolean);
  const page = new DOMParser().parseFromString((found.product.body_html || '').replace(/</g, ' <'), 'text/html');
  page.querySelectorAll('script, style').forEach((node) => node.remove());
  const description = (page.body.textContent || '').replace(/\s+/g, ' ').trim();
  const readWords = (text, limit) => (text.length > limit ? text.slice(0, limit + 1).replace(/\s+\S*$/, '') : text);
  return {
    title: found.product.title || null,
    url: `${window.location.origin}/products/${found.product.handle}`,
    image: photos[0] || null,
    description: description.slice(0, MAX_DESCRIPTION) || null,
    details: readWords(description, MAX_DETAILS) || null,
    launched_at: found.product.published_at || found.product.created_at || null,
    ...readSizes(found.product.variants, stock),
    choices: choices.join('\n').slice(0, MAX_CHOICES),
    photos: photos.slice(0, MAX_PHOTOS),
  };
})()
