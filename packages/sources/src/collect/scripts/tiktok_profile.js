(() => {
  const tag = document.getElementById('__UNIVERSAL_DATA_FOR_REHYDRATION__');
  if (!tag) return null;
  const scope = JSON.parse(tag.textContent).__DEFAULT_SCOPE__ || {};
  const account = (scope['webapp.user-detail'] || {}).userInfo;
  if (!account || !account.user) return null;
  const exact = account.statsV2 || {};
  const rounded = account.stats || {};
  const readCount = (name) => {
    const value = Number(exact[name] ?? rounded[name]);
    return Number.isFinite(value) ? value : null;
  };
  return {
    handle: account.user.uniqueId || null,
    nickname: account.user.nickname || null,
    is_verified: Boolean(account.user.verified),
    follower_count: readCount('followerCount'),
    like_count: readCount('heartCount'),
    video_count: readCount('videoCount'),
  };
})()
