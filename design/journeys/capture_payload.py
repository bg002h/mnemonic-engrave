#!/usr/bin/env python3
"""Capture the LOAD PAYLOAD journey's device half, and CHECK it against the host.

The host half (transcript_payload.sh) packs the payload and prints the digest the
operator compares. This drives the emulator through the same flow the transcript
documents -- the boot offer, the digest, the warnings, KEEP, a seed from the
payload, the Load Payload program, UNLOAD, and the machine with nothing loaded --
and writes the 480x320 framebuffer shots build_pdf_payload.py consumes.

It is a check as well as a camera. The digest the device shows is compared with
the one the host printed (out/transcript_payload.txt), the seed screen is checked
to be the payload's mnemonic, the carousel is WALKED to find Load Payload's
position, the unloaded Backup Wallet is checked not to ask "Seed from where?",
and the three home-screen frames the journey calls byte-identical (p04, p14,
p18) are compared byte for byte -- the capture fails if they are not.

    python3 capture_payload.py [--port 8805] [--shot-port 8746] [--emu DIR] [--no-build]

Run ./transcript_payload.sh > out/transcript_payload.txt first. Three legs, each
on a fresh page (skip, decline, load); shots_payload.js is the walk.

Exits non-zero unless every expected shot arrived (and is not empty) and every
check passed, so a partial capture cannot be mistaken for a complete one.
"""
import argparse, asyncio, functools, hashlib, http.server, json, os, re
import socketserver, subprocess, sys, threading, time

W = os.path.dirname(os.path.abspath(__file__))
EMU = os.environ.get("EMU") or os.path.abspath(
    os.path.join(W, "..", "..", "..", "seedhammer", "cmd", "emu"))
SHOTS = os.path.join(W, "shots")
OUT = os.path.join(W, "out")

# Exactly the names build_pdf_payload.py consumes, plus p04/p14/p18, which its
# sha256sum block quotes.
EXPECTED = {
    "skip": ["p17-skip-selected.png", "p18-menu-after-skip.png"],
    "decline": ["p16-digest-declined.png"],
    "load": ["p00-boot.png", "p01-after-load.png", "p02-after-digest.png",
             "p03-after-warnings.png", "p04-main-menu.png",
             "p05-backup-seed-picker.png", "p06-seed-from-payload.png",
             "p09-load-payload-program.png", "p10-load-payload-when-loaded.png",
             "p12-after-unload.png", "p13-unloaded-notice.png",
             "p14-menu-after-unload.png", "p15-no-payload-option.png"],
}
IDENTICAL = ["p04-main-menu.png", "p14-menu-after-unload.png", "p18-menu-after-skip.png"]


def host_digest():
    """The digest `me sysw show` printed, from the transcript. Missing is fatal."""
    p = os.path.join(OUT, "transcript_payload.txt")
    if not os.path.exists(p):
        sys.exit(f"missing {p}\nRun ./transcript_payload.sh > out/transcript_payload.txt first.")
    found = set(re.findall(r"^digest:\s+((?:[0-9a-f]{4} ?){8})\s*$", open(p).read(), re.M))
    if len(found) != 1:
        sys.exit(f"want exactly one distinct digest in {p}, found {sorted(found)}")
    return found.pop().replace(" ", "")


def build_wasm():
    print(f"building emu.wasm in {EMU} ...", flush=True)
    env = dict(os.environ)
    env.setdefault("TMPDIR", "/scratch/code/shibboleth/.tmp")
    r = subprocess.run(["sh", "build.sh"], cwd=EMU, capture_output=True, text=True, env=env)
    if r.returncode != 0:
        sys.exit(f"emu build failed:\n{r.stdout}\n{r.stderr}")
    print((r.stdout.strip().splitlines() or ["built"])[-1], flush=True)


def serve(directory, port):
    handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=directory)

    class Quiet(socketserver.TCPServer):
        allow_reuse_address = True

    try:
        httpd = Quiet(("127.0.0.1", port), handler)
    except OSError as e:
        sys.exit(f"cannot serve {directory} on 127.0.0.1:{port}: {e}\n"
                 f"Something else holds that port -- stop it, or pass --port.")
    httpd.RequestHandlerClass.log_message = lambda *a, **k: None
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    return httpd


async def drive(port, shot_port, digest):
    from playwright.async_api import async_playwright
    src = open(os.path.join(W, "shots_payload.js")).read()
    url = f"http://127.0.0.1:{port}/index.html"
    results = {}
    async with async_playwright() as pw:
        browser = await pw.chromium.launch()
        for leg in ("skip", "decline", "load"):
            page = await browser.new_page()
            errors = []
            page.on("console", lambda m: errors.append(m.text) if m.type == "error" else None)
            page.on("pageerror", lambda e: errors.append(str(e)))
            await page.goto(url)
            await page.wait_for_function("window.shScreen !== undefined", timeout=60_000)
            await page.wait_for_function("window.shTargets !== undefined", timeout=60_000)
            await page.wait_for_timeout(2500)
            print(f"--- leg {leg} ---", flush=True)
            try:
                results[leg] = await page.evaluate(
                    "async (opts) => {" + src + "\nreturn await run(opts);}",
                    {"shotURL": f"http://127.0.0.1:{shot_port}/", "leg": leg, "digest": digest})
            except Exception as e:
                print(f"DRIVER FAILED on leg {leg}: {e}", file=sys.stderr)
                if errors:
                    print("page errors:", errors[:5], file=sys.stderr)
                await browser.close()
                sys.exit(1)
            await page.close()
            if errors:
                print("page errors (non-fatal):", errors[:5], file=sys.stderr)
        await browser.close()
    return results


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=8805)
    ap.add_argument("--shot-port", type=int, default=8746)
    ap.add_argument("--emu", default=None, help="the fork's cmd/emu (default: the sibling checkout)")
    ap.add_argument("--no-build", action="store_true")
    a = ap.parse_args()

    global EMU
    if a.emu:
        EMU = os.path.abspath(a.emu)
    if not os.path.isdir(EMU):
        sys.exit(f"no emulator at {EMU}\nPass --emu <fork>/cmd/emu or set EMU=.")

    digest = host_digest()
    print(f"host digest: {digest}\nemulator: {EMU}")
    if not a.no_build:
        build_wasm()
    os.makedirs(SHOTS, exist_ok=True)
    for names in EXPECTED.values():       # no shot of a previous run may satisfy this one
        for n in names:
            p = os.path.join(SHOTS, n)
            if os.path.exists(p):
                os.remove(p)

    shot = subprocess.Popen(
        [sys.executable, os.path.join(W, "shot_server.py"), SHOTS, str(a.shot_port),
         f"http://127.0.0.1:{a.port}"],
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    httpd = serve(EMU, a.port)
    time.sleep(1.0)
    if shot.poll() is not None:
        sys.exit(f"shot_server.py exited immediately ({shot.returncode}); "
                 f"is 127.0.0.1:{a.shot_port} already in use?")
    try:
        res = asyncio.run(drive(a.port, a.shot_port, digest))
    finally:
        httpd.shutdown()
        shot.terminate()
        try:
            out, _ = shot.communicate(timeout=5)
        except subprocess.TimeoutExpired:
            shot.kill(); out = ""
        if out:
            print(out.strip())

    def bad(n):
        p = os.path.join(SHOTS, n)
        return not os.path.exists(p) or os.path.getsize(p) < 512

    missing = [n for names in EXPECTED.values() for n in names if bad(n)]
    if missing:
        sys.exit(f"capture INCOMPLETE -- missing or empty: {missing}")

    hashes = {n: hashlib.sha256(open(os.path.join(SHOTS, n), "rb").read()).hexdigest()
              for n in IDENTICAL}
    if len(set(hashes.values())) != 1:
        sys.exit("the home screen is NOT byte-identical across loaded / unloaded / never-loaded "
                 f"(the journey says it is, and F-155 depends on it): {hashes}")

    with open(os.path.join(SHOTS, "payload-result.json"), "w") as f:
        json.dump(res, f, indent=2)
    for leg, r in res.items():
        print(f"leg {leg}: {len(r['shots'])} shots, {r['elapsedSec']}s")
    print("carousel:", res["load"]["carousel"])
    print("home screen sha256 (p04 = p14 = p18):", next(iter(hashes.values())))
    print("all legs passed; device digest matched the host's.")


if __name__ == "__main__":
    main()
