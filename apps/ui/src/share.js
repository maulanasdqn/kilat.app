if (!navigator.share || !matchMedia("(pointer: coarse)").matches) return "";
const loadFile = async (path, place) => {
    const answer = await fetch(path).catch(() => null);
    if (!answer || !answer.ok) return null;
    const blob = await answer.blob();
    const kind = (blob.type.split("/")[1] || "jpeg").replace("jpeg", "jpg");
    const name = paths.length > 1 ? `kilat-post-${place + 1}` : "kilat-post";
    return new File([blob], `${name}.${kind}`, { type: blob.type });
};
const files = (await Promise.all(paths.map(loadFile))).filter(Boolean);
const hasAll = files.length > 0 && files.length === paths.length;
const hasFiles = hasAll && navigator.canShare && navigator.canShare({ files });
if (paths.length > 0 && !hasFiles) return "";
try {
    await navigator.share(hasFiles && text ? { files, text } : hasFiles ? { files } : { text });
    return "shared";
} catch (error) {
    return error.name === "AbortError" ? "closed" : "";
}
