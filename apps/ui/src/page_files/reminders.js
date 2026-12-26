const PHONE_PATH = "/api/v1/account/phone";

const readMessage = (event) => {
    try {
        return event.data.json();
    } catch {
        return { title: "Time to post", text: "Open kilat to see your post", path: "/publish", tag: "kilat" };
    }
};

const openPage = async (path) => {
    const address = new URL(path, self.location.origin).href;
    const pages = await self.clients.matchAll({ type: "window", includeUncontrolled: true });
    for (const page of pages) {
        try {
            const opened = await page.navigate(address);
            return await (opened || page).focus();
        } catch {
            continue;
        }
    }
    return self.clients.openWindow(address);
};

const savePhone = async (event) => {
    const options = event.oldSubscription && event.oldSubscription.options;
    const found = event.newSubscription || (options && (await self.registration.pushManager.subscribe(options)));
    if (!found) return;
    const { endpoint, keys } = found.toJSON();
    const body = JSON.stringify({ address: endpoint, public_key: keys.p256dh, secret: keys.auth });
    const headers = { "content-type": "application/json" };
    await fetch(PHONE_PATH, { method: "PUT", credentials: "same-origin", headers, body });
};

self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", (event) => event.waitUntil(self.clients.claim()));
self.addEventListener("push", (event) => {
    const { title, text, path, tag } = readMessage(event);
    const options = { body: text, tag, icon: "/icon-192.png", badge: "/badge.png", data: { path } };
    event.waitUntil(self.registration.showNotification(title, options));
});
self.addEventListener("notificationclick", (event) => {
    event.notification.close();
    event.waitUntil(openPage(event.notification.data.path));
});
self.addEventListener("pushsubscriptionchange", (event) => event.waitUntil(savePhone(event)));
