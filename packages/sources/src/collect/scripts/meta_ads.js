(() => {
  const ads = new Map();
  const findFirst = (list, fallback) => (Array.isArray(list) && list.length > 0 ? list[0] : fallback);
  const buildAd = (node) => {
    const snapshot = node.snapshot;
    const card = findFirst(snapshot.cards, {});
    const video = findFirst(snapshot.videos, card);
    const image = findFirst(snapshot.images, card);
    return {
      id: node.ad_archive_id,
      brand: snapshot.page_name || node.page_name || null,
      title: snapshot.title || card.title || null,
      body: (snapshot.body && snapshot.body.text) || card.body || null,
      landing_url: snapshot.link_url || card.link_url || null,
      cta: snapshot.cta_text || card.cta_text || null,
      video_url: video.video_hd_url || video.video_sd_url || null,
      image_url: image.original_image_url || image.resized_image_url || video.video_preview_image_url || null,
      start_date: node.start_date || null,
      platforms: node.publisher_platform || [],
      categories: snapshot.page_categories || [],
    };
  };
  const readNode = (node) => {
    if (!node || typeof node !== 'object') return;
    if (node.ad_archive_id && node.snapshot) {
      ads.set(node.ad_archive_id, buildAd(node));
      return;
    }
    Object.values(node).forEach(readNode);
  };
  document.querySelectorAll('script[type="application/json"]').forEach((tag) => {
    if (!tag.textContent.includes('ad_archive_id')) return;
    try {
      readNode(JSON.parse(tag.textContent));
    } catch (err) {
      return;
    }
  });
  return [...ads.values()];
})()
