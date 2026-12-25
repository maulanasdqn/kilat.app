const copyText = (text) => {
    const area = document.createElement("textarea");
    const old = document.activeElement;
    area.value = text;
    area.style.cssText = "position:fixed;top:0;opacity:0";
    document.body.append(area);
    area.select();
    let isCopied = false;
    try { isCopied = document.execCommand("copy"); } catch {}
    area.remove();
    old?.focus?.({ preventScroll: true });
    if (isCopied || !navigator.clipboard) return Promise.resolve(isCopied);
    return navigator.clipboard.writeText(text).then(() => true, () => false);
};
const saveFile = ([path, name]) => {
    const link = document.createElement("a");
    link.href = path;
    link.download = name;
    link.click();
};
const saveAll = async (files) => {
    for (const file of files) {
        saveFile(file);
        await new Promise((done) => setTimeout(done, 300));
    }
};
