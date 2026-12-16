// The register script of an app on aba-kit (`aba_kit::pwa`), served at /aba/pwa.js and loaded
// by the page's head with `<script src="/aba/pwa.js" defer>`: an external file, so the
// CSP needs no inline script. It registers the service worker and, for an app with Web Push,
// gives the page side of it as `window.AbaPwa`:
//
//   AbaPwa.ready                a promise of the worker's registration
//   AbaPwa.push.supported       whether this browser can show pushed notifications at all
//   AbaPwa.push.subscribed()    a promise of whether this device is subscribed
//   AbaPwa.push.enable({ key, url })
//       call it from a click handler: asks the permission, subscribes with the server's public
//       VAPID key (base64url) and sends the subscription JSON to `url` (a POST on this app);
//       resolves with the permission ('granted', 'denied' or 'default'; the last two subscribe
//       nothing)
//   AbaPwa.push.disable({ url })  sends { endpoint } to `url`, then unsubscribes
//
// A site that cannot link the crate copies this file as it is and edits the lines between the
// two `aba:settings` markers.
(() => {
  // aba:settings:begin (the lines an app edits)
  const SW_PATH = '/sw.js';
  // aba:settings:end
  if (!('serviceWorker' in navigator)) return;

  const ready = navigator.serviceWorker
    .register(SW_PATH, { scope: '/' })
    .then(() => navigator.serviceWorker.ready);
  ready.catch(() => {});

  // The server's public key (base64url) as the bytes the browser wants.
  const keyBytes = (text) => {
    const padded = (text + '='.repeat((4 - (text.length % 4)) % 4))
      .replace(/-/g, '+').replace(/_/g, '/');
    return Uint8Array.from(atob(padded), (c) => c.charCodeAt(0));
  };

  const post = async (url, body) => {
    const response = await fetch(url, {
      method: 'POST',
      credentials: 'same-origin',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    });
    if (!response.ok) {
      const answer = await response.json().catch(() => ({}));
      throw new Error(answer.code || String(response.status));
    }
  };

  const push = {
    supported: 'PushManager' in window && 'Notification' in window,
    async subscribed() {
      const registration = await ready;
      return (await registration.pushManager.getSubscription()) !== null;
    },
    async enable({ key, url }) {
      // First, while the click still counts: a browser asks only for a person's tap.
      const permission = await Notification.requestPermission();
      if (permission !== 'granted') return permission;
      const registration = await ready;
      const options = { userVisibleOnly: true, applicationServerKey: keyBytes(key) };
      let subscription;
      try {
        subscription = await registration.pushManager.subscribe(options);
      } catch (error) {
        // A subscription made with another server key blocks a new one: drop it, try once more.
        if (!error || error.name !== 'InvalidStateError') throw error;
        const old = await registration.pushManager.getSubscription();
        if (old) await old.unsubscribe();
        subscription = await registration.pushManager.subscribe(options);
      }
      try {
        await post(url, subscription.toJSON());
      } catch (error) {
        // The server never learned of it: do not keep one it cannot use.
        await subscription.unsubscribe().catch(() => {});
        throw error;
      }
      return permission;
    },
    async disable({ url }) {
      const registration = await ready;
      const subscription = await registration.pushManager.getSubscription();
      if (!subscription) return;
      await post(url, { endpoint: subscription.endpoint });
      await subscription.unsubscribe();
    },
  };

  window.AbaPwa = { ready, push };
})();
