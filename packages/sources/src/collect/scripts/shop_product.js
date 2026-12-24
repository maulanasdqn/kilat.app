(async () => {
  const MAX_CHOICES = 300;
  const MAX_PHOTOS = 5;
  const GONE = [404, 410];
  const path = window.location.pathname.replace(/\/$/, '');
  const answer = await fetch(`${path}.json`, { credentials: 'omit' }).catch(() => null);
  if (!answer) return null;
  if (GONE.includes(answer.status)) return { is_gone: true };
  const found = answer.ok ? await answer.json().catch(() => null) : null;
  if (!found || !found.product) return null;
  const variant = (found.product.variants || [])[0] || {};
  const options = (found.product.options || []).filter((option) => option.name && option.name !== 'Title');
  const choices = options.map((option) => `${option.name}: ${(option.values || []).join(', ')}`);
  const photos = (found.product.images || []).map((image) => image.src).filter(Boolean);
  return {
    price: variant.price || null,
    choices: choices.join('\n').slice(0, MAX_CHOICES),
    photos: photos.slice(0, MAX_PHOTOS),
  };
})()
