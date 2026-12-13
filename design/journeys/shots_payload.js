// The Load Payload journey's device walk. Driven by capture_payload.py, which
// evaluates this file's text in the emulator page and calls run({shotURL, leg, digest}).
// It is NOT loaded by index.html and is not an ES module (the driver wraps it).
//
// Three legs, each on a FRESH PAGE so none inherits another's session:
//
//   skip     boot offer -> SKIP selected -> SKIP -> home            (p17, p18)
//   decline  boot offer -> LOAD -> digest -> BACK -> "Not Loaded"   (p16)
//   load     boot offer -> LOAD -> digest -> warnings -> KEEP -> use the payload
//            -> Load Payload program -> UNLOAD -> notice -> home
//            -> Backup Wallet with nothing loaded                   (the rest)
//
// Every step WAITS FOR THE TEXT the next screen must carry and throws if it
// never appears, so a walk that stood still cannot photograph the wrong screen
// and report success. Rows are selected by tapping them, never by a direction
// key (the device has none).

const sleep = ms => new Promise(r => setTimeout(r, ms));
const squash = s => String(s).replace(/\s+/g, "");

const BACK = [453, 70];
const CONFIRM = [453, 249];
const CAROUSEL_NEXT = [455, 160];
const ROW0 = [245, 146];   // first row of a ChoiceScreen
const ROW1 = [245, 174];   // second row

// The carousel in the order the live device shows it, as shScreen() spells the
// titles (no spaces). Asserted by WALKING it, not trusted.
const LOAD_PAYLOAD_TAPS = 9;

async function waitFor(needle, timeoutMs = 20000) {
  const want = squash(needle);
  const deadline = Date.now() + timeoutMs;
  for (let polls = 0; ; polls++) {
    const text = window.shScreen();
    if (squash(text).includes(want)) return text;
    if (Date.now() >= deadline) {
      throw new Error(`waitFor(${JSON.stringify(needle)}) timed out after ${timeoutMs}ms; ` +
        `screen reads ${JSON.stringify(text)}`);
    }
    await sleep(50);
  }
}

const tap = async ([x, y], settle = 300) => { window.shTap(x, y); await sleep(settle); };

async function post(shotURL, name, dataURL) {
  const r = await fetch(shotURL, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ name, png: dataURL }),
  });
  if (!r.ok) throw new Error(`shot ${name}: server said ${r.status} ${await r.text()}`);
}

async function shot(shotURL, taken, name) {
  const c = document.getElementById("screen");
  if (!c) throw new Error("no #screen canvas");
  const data = c.toDataURL("image/png");
  if (!data || data.length < 1000) {
    throw new Error(`shot ${name}: canvas produced ${data.length} chars, not an image`);
  }
  await post(shotURL, name, data);
  taken.push(name);
}

// Wait for `needle`, then shoot. The text is the LAST DRAWN frame's, so the
// canvas read straight after it is that frame.
async function look(shotURL, taken, name, needle) {
  const text = await waitFor(needle);
  await shot(shotURL, taken, name);
  return text;
}

const HOME = "Hardware:emulator";

async function backToHome() {
  for (let i = 0; i < 6; i++) {
    if (squash(window.shScreen()).includes(squash(HOME))) return;
    if (squash(window.shScreen()).includes("discardtheseed")) {
      // "Hold button to confirm": gui.confirmDelay is a second of wall clock.
      window.shPress(...CONFIRM);
      await sleep(1300);
      window.shRelease(...CONFIRM);
      await sleep(400);
    } else {
      await tap(BACK, 400);
    }
  }
  await waitFor(HOME);
}

async function leg_skip(shotURL, taken) {
  await waitFor("systemwide payload is present");
  await tap(ROW1);                                    // select SKIP, not yet pressed
  await look(shotURL, taken, "p17-skip-selected.png", "systemwide payload is present");
  await tap(CONFIRM);
  await look(shotURL, taken, "p18-menu-after-skip.png", HOME);
  return {};
}

async function leg_decline(shotURL, taken) {
  await waitFor("systemwide payload is present");
  await tap(CONFIRM);                                 // LOAD (the default)
  await waitFor("Payload Digest");
  await tap(BACK);                                    // decline the comparison
  await look(shotURL, taken, "p16-digest-declined.png", "Digest not compared");
  await waitFor("Nothing was loaded");
  return {};
}

async function leg_load(shotURL, taken, digest) {
  await look(shotURL, taken, "p00-boot.png", "systemwide payload is present");
  await tap(CONFIRM);                                 // LOAD, the default
  const dig = await look(shotURL, taken, "p01-after-load.png", "Payload Digest");
  if (!squash(dig).includes(digest)) {
    throw new Error(`the digest screen does not show ${digest}; it reads ${JSON.stringify(dig)}`);
  }
  await tap(CONFIRM);                                 // the operator compared it
  await look(shotURL, taken, "p02-after-digest.png", "Payload Warnings");
  await tap(CONFIRM);
  await look(shotURL, taken, "p03-after-warnings.png", "Keep this payload loaded?");
  await tap(CONFIRM);                                 // KEEP (row 0, the default)
  await waitFor("Loaded. It holds");                  // the boot offer lands in Load Payload
  await tap(BACK);
  await look(shotURL, taken, "p04-main-menu.png", HOME);

  // What a loaded payload changes: the seed picker gains a source.
  await tap(CONFIRM);                                 // Backup Wallet, the first entry
  await look(shotURL, taken, "p05-backup-seed-picker.png", "FROM PAYLOAD");
  await tap(CONFIRM);                                 // FROM PAYLOAD is the default
  const words = await look(shotURL, taken, "p06-seed-from-payload.png", "12:ABOUT");
  if (!squash(words).includes("1:ABANDON") || !squash(words).includes("11:ABANDON")) {
    throw new Error(`the seed screen is not the payload's mnemonic: ${JSON.stringify(words)}`);
  }
  await backToHome();

  // The program, by position. Walk the whole carousel and record it.
  const carousel = [];
  const title = () => squash(window.shScreen()).split(squash("Firmware:"))[0];
  carousel.push(title());
  for (let i = 0; i < 24; i++) {
    await tap(CAROUSEL_NEXT, 350);
    const t = title();
    if (t === carousel[0]) break;
    carousel.push(t);
  }
  if (carousel[LOAD_PAYLOAD_TAPS] !== "LoadPayload") {
    throw new Error(`Load Payload is not at index ${LOAD_PAYLOAD_TAPS} of ${JSON.stringify(carousel)}`);
  }
  // Land on it: the walk above wrapped to entry 1.
  for (let i = 0; i < LOAD_PAYLOAD_TAPS; i++) await tap(CAROUSEL_NEXT, 350);
  await look(shotURL, taken, "p09-load-payload-program.png", "LoadPayload");
  await tap(CONFIRM);
  const menu = await look(shotURL, taken, "p10-load-payload-when-loaded.png", "LOAD AGAIN");
  if (!squash(menu).includes("UNLOAD")) throw new Error(`no UNLOAD on ${JSON.stringify(menu)}`);
  await tap(ROW1);                                    // select UNLOAD
  await tap(CONFIRM);
  await look(shotURL, taken, "p12-after-unload.png", "Unload it?");
  await tap(ROW1);                                    // the confirmation's UNLOAD (row 0 is BACK)
  await tap(CONFIRM);
  await look(shotURL, taken, "p13-unloaded-notice.png", "Payload Unloaded");
  await tap(CONFIRM);                                 // dismiss; the carousel is where it was
  await waitFor(HOME);
  // The home screen is the carousel, and it shows the entry it is ON. The
  // journey's claim is that the frame is byte-identical to p04 and p18, which
  // were taken on entry 1, so go round to entry 1 (the walk above did the same).
  for (let i = 0; i < carousel.length - LOAD_PAYLOAD_TAPS; i++) await tap(CAROUSEL_NEXT, 350);
  await look(shotURL, taken, "p14-menu-after-unload.png", carousel[0]);

  // UNLOADED: the "from where?" question is not asked at all.
  await tap(CONFIRM);                                 // Backup Wallet again
  const after = await waitFor("Seed");
  if (squash(after).includes("Seedfromwhere")) {
    throw new Error(`the picker was offered with nothing loaded: ${JSON.stringify(after)}`);
  }
  await look(shotURL, taken, "p15-no-payload-option.png", "Seed");
  return { carousel };
}

async function run({ shotURL, leg, digest }) {
  const t0 = Date.now();
  const taken = [];
  let extra;
  if (leg === "skip") extra = await leg_skip(shotURL, taken);
  else if (leg === "decline") extra = await leg_decline(shotURL, taken);
  else if (leg === "load") extra = await leg_load(shotURL, taken, digest);
  else throw new Error(`unknown leg ${leg}`);
  return { leg, shots: taken, elapsedSec: Math.round((Date.now() - t0) / 100) / 10, ...extra };
}
