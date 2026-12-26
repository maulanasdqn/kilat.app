const HIDE_MILLIS = 30 * 24 * 60 * 60 * 1000;
const NOTE = "kilat-reminders-later";
const agent = navigator.userAgent;
const isApple = /iPhone|iPad|iPod/.test(agent) || (agent.includes("Macintosh") && navigator.maxTouchPoints > 1);
const isHome = matchMedia("(display-mode: standalone)").matches || navigator.standalone === true;
const canSend = "serviceWorker" in navigator && "PushManager" in window && "Notification" in window;
const hasMouse = matchMedia("(hover: hover) and (pointer: fine)").matches;
const findState = () => {
    if (hasMouse) return "closed";
    if (!canSend) return isApple && !isHome ? "install" : "closed";
    return Notification.permission === "denied" ? "blocked" : "ask";
};
const isHidden = () => {
    try {
        return Date.now() - Number(localStorage.getItem(NOTE) || 0) < HIDE_MILLIS;
    } catch {
        return false;
    }
};
const findPhone = async () => {
    if (!canSend || Notification.permission !== "granted") return null;
    const worker = await navigator.serviceWorker.getRegistration("/");
    return worker ? worker.pushManager.getSubscription() : null;
};
const findLook = async () => {
    const phone = await findPhone().catch(() => null);
    const address = phone ? phone.endpoint : null;
    return { state: findState(), address, is_home: isHome, is_hidden: isHidden() };
};
const readKey = (text) => {
    const padded = text.replace(/-/g, "+").replace(/_/g, "/");
    return Uint8Array.from(atob(padded), (letter) => letter.charCodeAt(0));
};
const isSameKey = (phone, key) => {
    const saved = new Uint8Array(phone.options.applicationServerKey || []);
    return saved.length === key.length && saved.every((value, place) => value === key[place]);
};
const start = async (publicKey) => {
    const answer = await Notification.requestPermission();
    if (answer !== "granted") return { state: findState(), phone: null };
    await navigator.serviceWorker.register("/reminders.js", { scope: "/" });
    const worker = await navigator.serviceWorker.ready;
    const key = readKey(publicKey);
    let phone = await worker.pushManager.getSubscription();
    if (phone && !isSameKey(phone, key)) {
        await phone.unsubscribe();
        phone = null;
    }
    phone = phone || (await worker.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: key }));
    const { endpoint, keys } = phone.toJSON();
    return { state: "ask", phone: { address: endpoint, public_key: keys.p256dh, secret: keys.auth } };
};
const stop = async () => {
    const phone = await findPhone();
    if (phone) await phone.unsubscribe();
};
const hide = () => {
    try {
        localStorage.setItem(NOTE, String(Date.now()));
    } catch {
        return;
    }
};
