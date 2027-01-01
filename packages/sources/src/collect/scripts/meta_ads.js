(async () => {
  const SCROLL_MS = __SCROLL_MS__;
  const STEP_MS = 2000;
  const MAX_STILL_STEPS = 4;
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
  const readJson = (text) => {
    if (!text.includes('ad_archive_id')) return;
    try {
      readNode(JSON.parse(text));
    } catch (err) {
      return;
    }
  };
  const readAnswer = (text) => text.replace(/^for \(;;\);/, '').split('\n').forEach(readJson);
  const watchAnswers = () => {
    const open = XMLHttpRequest.prototype.open;
    const send = XMLHttpRequest.prototype.send;
    XMLHttpRequest.prototype.open = function (method, url) {
      this.kilatUrl = String(url);
      return open.apply(this, arguments);
    };
    XMLHttpRequest.prototype.send = function () {
      if (this.kilatUrl && this.kilatUrl.includes('/api/graphql')) {
        this.addEventListener('load', () => readAnswer(this.responseText || ''));
      }
      return send.apply(this, arguments);
    };
  };
  const waitFor = (ms) => new Promise((done) => setTimeout(done, ms));
  const scrollAll = async () => {
    const start = Date.now();
    let stillSteps = 0;
    let lastCount = ads.size;
    while (Date.now() - start < SCROLL_MS && stillSteps < MAX_STILL_STEPS) {
      window.scrollTo(0, document.body.scrollHeight);
      await waitFor(STEP_MS);
      stillSteps = ads.size === lastCount ? stillSteps + 1 : 0;
      lastCount = ads.size;
    }
  };
  document.querySelectorAll('script[type="application/json"]').forEach((tag) => readJson(tag.textContent));
  if (SCROLL_MS > 0) {
    watchAnswers();
    await scrollAll();
  }
  return [...ads.values()];
})()
