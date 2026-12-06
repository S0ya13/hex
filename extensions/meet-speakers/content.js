// Sends the call's tiles to Hex, shaped as the Accessibility nodes Hex's
// Google Meet adapter (src/meeting/speakers/meet.rs) reads: each tile's
// classes, and the text below it as static text. Only tiles are sent, never
// the rest of the page. Which class marks a tile, its name or a speaker is
// the adapter's business; this only needs to find the tiles.

const TILE = ".dkjMxf, .Gt2yUd";
const SELF_VIEW = "aGWPv";
const SKIP = new Set(["VIDEO", "CANVAS", "SCRIPT", "STYLE", "svg", "IMG"]);
const MAX_NODES = 4000;
const MIN_GAP_MS = 150;
const HEARTBEAT_MS = 1000;

function node(element, budget) {
  const out = { role: "AXGroup" };
  if (element.classList.length) out.dom_classes = [...element.classList];
  const children = [];
  for (const child of element.childNodes) {
    if (budget.left <= 0) break;
    if (child.nodeType === Node.TEXT_NODE) {
      const text = child.textContent.trim();
      if (text) {
        budget.left -= 1;
        children.push({ role: "AXStaticText", value: text });
      }
    } else if (child.nodeType === Node.ELEMENT_NODE && !SKIP.has(child.tagName)) {
      budget.left -= 1;
      children.push(node(child, budget));
    }
  }
  if (children.length) out.children = children;
  return out;
}

function look() {
  const budget = { left: MAX_NODES };
  const tiles = [...document.querySelectorAll(TILE)]
    // A tile is not looked into for more tiles, as the adapter does.
    .filter((tile) => !tile.parentElement?.closest(TILE))
    .map((tile) => {
      const read = node(tile, budget);
      return tile.closest("." + SELF_VIEW) ? { role: "AXGroup", dom_classes: [SELF_VIEW], children: [read] } : read;
    });
  return JSON.stringify([{ role: "AXWindow", children: tiles }]);
}

let last = "";
let lastSentAt = 0;
let pending = null;

function send(force) {
  pending = null;
  const message = look();
  if (!force && message === last) return;
  last = message;
  lastSentAt = Date.now();
  try {
    chrome.runtime.sendMessage(message);
  } catch {
    // The extension was reloaded: this page's script is orphaned.
    observer.disconnect();
  }
}

function soon() {
  if (pending) return;
  const wait = Math.max(0, MIN_GAP_MS - (Date.now() - lastSentAt));
  pending = setTimeout(() => send(false), wait);
}

const observer = new MutationObserver(soon);
observer.observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ["class"], characterData: true });
setInterval(() => {
  if (document.querySelector(TILE)) send(true);
}, HEARTBEAT_MS);
