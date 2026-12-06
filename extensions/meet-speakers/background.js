// Forwards the Meet page's tiles to Hex's native host (`hex meet-bridge`).
// One host process per browser, started on the first message and again
// after it exits (Hex reinstalled, or the host not yet installed).

const HOST = "anomaly.hex.meet";
let port = null;

chrome.runtime.onMessage.addListener((message) => {
  if (!port) {
    port = chrome.runtime.connectNative(HOST);
    port.onDisconnect.addListener(() => {
      console.warn("Hex meet bridge disconnected:", chrome.runtime.lastError?.message);
      port = null;
    });
  }
  port.postMessage(JSON.parse(message));
});
