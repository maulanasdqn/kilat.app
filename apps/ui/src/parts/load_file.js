const list = document.querySelector('meta[name="kilat-parts"]')?.content ?? "";
const row = list.split(" ").find((row) => row.startsWith(`${name}=`));
if (!row) return "here";
const files = (globalThis.kilatFiles ??= {});
const load = async (signal) => {
    try {
        const answer = await fetch(row.slice(name.length + 1), { signal });
        if (!answer.ok) return answer.status === 404 ? "old" : "silent";
        await answer.arrayBuffer();
        return "here";
    } catch {
        return "silent";
    }
};
if (isWanted) {
    const isSame = files.early?.name === name;
    if (!isSame) files.early?.stop.abort();
    files.wanted = isSame ? files.early.answer : load();
    return await files.wanted;
}
for (;;) {
    await files.wanted;
    const stop = new AbortController();
    const answer = load(stop.signal);
    files.early = { name, stop, answer };
    const state = await answer;
    if (files.early?.stop === stop) files.early = null;
    if (!stop.signal.aborted) return state;
}
