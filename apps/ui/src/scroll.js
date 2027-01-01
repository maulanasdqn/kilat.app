if (!window.kilatOpenPlace) {
  const findPage = () => document.querySelector("main");
  const findKey = () => "kilat-scroll:" + location.pathname + location.search;
  const inputs = ["wheel", "touchstart", "pointerdown", "keydown"];
  let isBack = performance.getEntriesByType("navigation")[0]?.type !== "navigate";
  let stop = () => {};
  const save = () => {
    if (findPage()) sessionStorage.setItem(findKey(), String(findPage().scrollTop));
  };
  const load = (main, top) => {
    const move = () => main.scrollTo({ top, behavior: "instant" });
    const watch = new ResizeObserver(move);
    const timer = setTimeout(() => stop(), 10000);
    stop = () => {
      watch.disconnect();
      clearTimeout(timer);
      main.style.overflowAnchor = "";
      for (const name of inputs) window.removeEventListener(name, stop, true);
      stop = () => {};
    };
    main.style.overflowAnchor = "none";
    for (const name of inputs) window.addEventListener(name, stop, true);
    for (const part of main.children) watch.observe(part);
    move();
  };
  const replaceMove = (name) => {
    const move = history[name].bind(history);
    history[name] = (state, title, address) => {
      const next = new URL(address ?? "", location.href);
      if (next.pathname !== location.pathname) {
        save();
        isBack = false;
      }
      move(state, title, address);
    };
  };
  replaceMove("pushState");
  replaceMove("replaceState");
  window.addEventListener("pagehide", save);
  window.kilatIsBack = () => isBack;
  window.kilatOpenPlace = () => {
    stop();
    const top = isBack ? Number(sessionStorage.getItem(findKey()) || 0) : 0;
    isBack = true;
    if (!findPage()) return;
    if (top > 0) load(findPage(), top);
    else findPage().scrollTo({ top: 0, behavior: "instant" });
  };
}
window.kilatOpenPlace();
