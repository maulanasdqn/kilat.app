const list = document.querySelector('meta[name="kilat-parts"]')?.content ?? "";
const row = list.split(" ").find((row) => row.startsWith(`${name}=`));
if (!row) return "here";
try {
    const answer = await fetch(row.slice(name.length + 1));
    if (!answer.ok) return answer.status === 404 ? "old" : "silent";
    await answer.arrayBuffer();
    return "here";
} catch {
    return "silent";
}
