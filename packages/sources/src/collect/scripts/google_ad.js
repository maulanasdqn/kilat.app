(async () => {
  const [, advertiser, creative] = window.location.pathname.match(/\/advertiser\/(AR\d+)\/creative\/(CR\d+)/) || [];
  if (!creative) return null;
  const send = async (name, request) => {
    const answer = await fetch(`/anji/_/rpc/${name}?authuser=`, {
      method: 'POST',
      headers: { 'content-type': 'application/x-www-form-urlencoded' },
      body: `f.req=${encodeURIComponent(JSON.stringify(request))}`,
    }).catch(() => null);
    return answer && answer.ok ? answer.json().catch(() => null) : null;
  };
  const place = { 1: 1, 2: 0, 3: -1 };
  const list = { 2: 40, 3: { 12: { 1: '', 2: true }, 13: { 1: [advertiser] } }, 7: place };
  const [one, all] = await Promise.all([
    send('LookupService/GetCreativeById', { 1: advertiser, 2: creative, 5: place }),
    send('SearchService/SearchCreatives', list),
  ]);
  const ad = one && one[1];
  if (!ad || ad[2] !== creative) return null;
  const row = ((all && all[1]) || []).find((item) => item[2] === creative) || {};
  const readSeconds = (time) => (time && time[1]) || null;
  const markups = (ad[5] || []).map((part) => (part[3] && part[3][2]) || '');
  const pictures = markups.map((markup) => (markup.match(/src="([^"]+)"/) || [])[1]).filter(Boolean);
  return {
    id: creative,
    brand: (ad[22] && ad[22][1]) || row[12] || null,
    image_url: pictures[0] || null,
    started: readSeconds(row[6]),
    last_shown: readSeconds(ad[4]),
  };
})()
