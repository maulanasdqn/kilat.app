if (!navigator.share || !matchMedia("(pointer: coarse)").matches) return "";
const files = [];
if (path) {
    const answer = await fetch(path).catch(() => null);
    if (answer && answer.ok) {
        const blob = await answer.blob();
        const kind = (blob.type.split("/")[1] || "jpeg").replace("jpeg", "jpg");
        files.push(new File([blob], `kilat-post.${kind}`, { type: blob.type }));
    }
}
const hasFiles = files.length > 0 && navigator.canShare && navigator.canShare({ files });
if (path && !hasFiles) return "";
try {
    await navigator.share(hasFiles && text ? { files, text } : hasFiles ? { files } : { text });
    return "shared";
} catch (error) {
    return error.name === "AbortError" ? "closed" : "";
}
