# RUNBOOK — running fork firmware on a locked SeedHammer II

**Status:** drafted 2026-07-26, **not yet executed on hardware.**
**Applies to:** a retail SeedHammer II with secure boot sealed to SeedHammer's
signing key (confirmed 2026-07-26 — the device's home screen does *not* show the
`(UNLOCKED)` suffix).

> ### Run every command block here inside `bash`, not fish
>
> Your login shell is fish, where `for … do … done` and `if … then … fi` are
> **hard syntax errors** — a pasted block executes *nothing*, and a partially
> pasted one can run a destructive command with its guard silently missing.
> Start each session with:
>
> ```sh
> cd /scratch/code/shibboleth/seedhammer && nix develop   # this drops you into bash
> ```
>
> The `--sh2-*` invocations below are single commands and are fish-safe, but the
> habit should be uniform.

> **Read this first.** Steps 1–3 write to **one-time-programmable** memory. They
> cannot be undone, reverted, or cleared — not by SeedHammer, not by Raspberry
> Pi, not by anyone. Steps 4–6 (build, sign, flash) touch only flash and are
> freely retryable. Keep that boundary in mind: **the only irreversible part of
> this procedure is burning your key hash and setting its valid bit.**

---

## 0. Why this is necessary

Retail units are sealed at the factory by an NFC-delivered `lock-boot` debug
command (`gui/gui.go:1624-1631`), which runs `Platform.LockBoot()`
(`cmd/controller/platform_sh2.go:510-518`):

1. `writeOTPValues()` — writes white-label strings and `AddBootKey(signKeyHash)`
   where `signKeyHash = c8314536…319a473b` (`platform_sh2.go:70`);
2. `otp.EnableSecureBoot()` — sets `CRIT1.SECURE_BOOT_ENABLE`;
3. reboots.

After that the RP2350 bootrom will only start images signed by a key whose
SHA-256 appears in a *valid* boot-key slot. Our unsigned build (the flake's
`build-firmware` ends with `picosign sign -clear`, zeroing pubkey+signature)
will not boot.

**The opening this relies on:** RP2350 has **four** boot-key slots
(`driver/otp/otp.go:15`, `NumBootKeySlots = 4`); SeedHammer occupies one, so
**three remain writable**. Critically, `driver/otp/` **never** writes OTP page
locks, `DEBUG_DISABLE`, `KEY_INVALID`, or any BOOTSEL-disable flag — the only
call sites are `EnableSecureBoot`, `AddBootKey`, and the white-label strings.
So PICOBOOT/OTP access over plain USB stays open on a sealed unit. *(Verified by
reading the fork tree, 2026-07-26. Re-verify on your actual device in step 1
before writing anything.)*

## Source caveat

The command sequence below is adapted from a **third-party community guide** —
[Gangleri42/seedhammer `docs/howto-bootkey-and-signing.md`](https://github.com/Gangleri42/seedhammer/blob/main/docs/howto-bootkey-and-signing.md).
It is **not** official SeedHammer documentation; seedhammer.com's firmware-upgrade
page does not mention secure boot at all. Our own R0 review flagged this class of
claim as "unknowable for retail units without physical access"
(`design/agent-reports/seedhammer-engrave-spec-R0-review.md:58`). You now have
the access — **step 1 is the empirical check that replaces that assumption.**
Do not skip it.

---

## Prerequisites

- **Toolchain.** None of `nix`, `go`, `tinygo`, `picotool` are installed on the
  current workstation. ✅ **RESOLVED 2026-07-26** — Nix installed; `nix develop`
  in the fork provides picotool **2.2.0-a4**, TinyGo **0.41.1**, the RPi openocd
  fork, and Go 1.26.
  **Use the official nixos.org Nix, NOT `pacman -S nix`** — the CachyOS
  `cachyos-extra-v3/nix` build segfaults on every invocation (libstdc++ static
  init → glibc `__newlocale` → `operator delete[]` into `libmimalloc.so.3`).
  Same version 2.35.1 from upstream works fine.
- **The OTP shell, for `refugium-otp.sh` and the Refugium steps (E3a, 2026-10-05).**
  Run them in **this repo's** shell, not the fork's:
  `SEEDHAMMER_DIR=/path/to/seedhammer nix develop .#otp`. It provides picotool
  **2.3.1** (pinned in `flake.lock`, with this repo's `seal --clear` fix applied;
  see `design/PICOTOOL_PIN.md`), plus openssl, jq, python3, xxd, tinygo and go.
  `scripts/refugium-otp.sh` refuses any other picotool.
  `scripts/pico2-bootkey-rehearsal.sh` accepts 2.2.0-a4 or 2.3.1, so the SH2
  steps below that sign an image the fork's build already sealed work from
  either shell.
  `SEEDHAMMER_DIR` points at the fork checkout, which provides `cmd/picosign`.
  **Hold lifted 2026-10-07 (F-701):** Bench R4 booted a blinky sealed by the patched 2.3.1 (`seal --sign --clear`, then `picosign`) on Pico 2 `66D3D60FF20ABF2F`, and again after R6 and R9 (`design/HARDWARE_RESULT_2026-10-06_e3a.md`, PR 15). The patched 2.3.1 may now seal real SeedHammer firmware, and the fork may move to this picotool.
  Whichever shell signs, `sign-firmware.sh` refuses an image whose load map
  lacks the `Clear 0x20000000->0x20082000` entry.
- **A rehearsal board.** A plain **Pico 2** (~$5) — *not* a Pico 2 W as the
  primary: on the W the LED sits behind the CYW43 chip, so the rehearsal blinky
  gives no visible pass signal. Package (RP2350A vs B) is irrelevant here; the
  OTP layout is identical, and our firmware cannot run meaningfully on any Pico
  anyway. Do the whole OTP dance there first — a mistake costs $5 instead of a
  SeedHammer II boot slot. See `scripts/pico2-bootkey-rehearsal.sh`.
- **USB-C cable.** No debug probe is required; everything is PICOBOOT over USB.
- **udev rule, numbered BELOW 73.** picotool needs USB access:
  `/etc/udev/rules.d/60-picotool.rules` containing
  `SUBSYSTEM=="usb", ATTRS{idVendor}=="2e8a", MODE="0660", TAG+="uaccess"`.
  The number is load-bearing: systemd's `73-seat-late.rules` is what converts
  `TAG+="uaccess"` into an ACL for your session, and udev processes files in
  sort order — a `99-` file tags the device too late and the ACL never appears.
  The symptom is picotool saying the device *"appears to be in BOOTSEL mode, but
  picotool was unable to connect"*. Verify with `getfacl` on the device node:
  you should see a `user:<you>:rw-` entry.

> **Reproducible build confirmed (2026-07-26).** A local
> `env VERSION=66d3121691ecf325b35e44285c1b2e7cf5250cce nix run .#build-firmware`
> produced an image byte-identical to the CI artifact for the same commit —
> sha256 `0e576b452f641168a42c28339845a568e5a3ac920d670fb7bef024ccf4c4f9dc`.
> The firmware you sign is verifiably the artifact CI built from a readable
> commit, not something only your machine can produce.
>
> Note `VERSION` must be pinned to the commit SHA to match CI; `build-firmware`
> otherwise defaults to `git describe`, and the version string is compiled in via
> `-ldflags`. In fish use `env VERSION=… nix run …` (fish has no `VAR=val cmd`).

---

## State these gates depend on — and what deletes it (F-621)

Two directories carry data the `--sh2-*` gates cannot work without, **both
gitignored**, and one of which every other document in this project calls
disposable. Deleting either does not weaken a gate silently — both fail closed —
but it does strand you mid-procedure.

| directory | holds | what breaks without it |
| --- | --- | --- |
| `rehearsal-work/` | the three rehearsal keys | `reject_rehearsal_key` dies `CANNOT CHECK`; it compares your key against **all three** and refuses to guess with one absent |
| `$SH2_DIR` (see below) | the board's CHIPID pin | `--sh2-verify-slot` / `--sh2-verify-valid` die `no SeedHammer II pinned` |

**Do not delete `rehearsal-work/` while any board remains to be burned.** It is
disposable with respect to the *rehearsal*, not with respect to this runbook.
(`ALLOW_UNCHECKED_KEY=1` exists as an escape hatch, but it turns a real guard off
— prefer keeping the directory.)

### One `SH2_DIR` per board — required from the second SeedHammer onward

The CHIPID pin is what stops a different board answering for yours, and **every**
`--sh2-*` mode refuses a mismatch — including `--sh2-precheck`, which creates the
pin only when the file is *absent*. So a pin left over from board 1 blocks board
2 at the very first read-only step.

`SH2_DIR` is the only place that state lives, and it is env-overridable, so give
each board its own directory rather than hand-deleting the pin:

```sh
export SH2_DIR=~/.sh2/boards/<script-form-chipid>     # e.g. 6f463e8d0bf609f5
```

Keep it outside any repo so a `git clean` cannot take it. Forgetting to export it
fails closed (`no SeedHammer II pinned`), never silently.

> **Two spellings of the same CHIPID, and they are not interchangeable.**
> `picotool info -a` prints `0x09f50bf63e8d6f46`; this script reassembles OTP
> rows into a **word-reversed** form `6f463e8d0bf609f5`; the USB serial that
> `--ser` wants is the picotool form, uppercased, without `0x`.

---

## Step 1 — Verify device state (READ ONLY, do this first)

> **Honest status of these gates.** `--sh2-precheck` has been run against your
> actual SeedHammer and passed. `--sh2-verify-slot` and `--sh2-verify-valid`
> have **not** — they refuse any board without SeedHammer's key in slot 0, so the
> Pico could not exercise them, and they need a burned spare slot that does not
> exist yet. Their underlying reader (`read_slot` / `verify_slot_or_die`) *is*
> hardware-proven, via rehearsal phases 1c and 4c, and the wrappers are covered
> by 39 offline checks — but their success path will run for the first time on
> your machine. Every failure mode they have is a `die` costing zero OTP, so the
> risk is being stalled at a gate, not being misled past one.
>
> **Free hardening before step 2:** run
> `--sh2-verify-slot 1 --key ~/.sh2/sh2-boot-key.pem` against the still-pristine
> device. It must die with `SLOT 1 READBACK MISMATCH` showing all-zeros against
> your hash. That exercises the entire wrapper chain on the real machine, with
> only the final comparison differing from the post-burn success path. (Ignore
> its "permanently unusable" wording in this context — nothing has been burned.)

> **Run this the day you get the machine — not the day you burn OTP.** It writes
> nothing, and it is the only way to learn, short of an irreversible write,
> whether your retail unit carries OTP page locks or other factory provisioning
> that would make this whole procedure impossible. It is also the first time the
> OTP parsers meet real picotool output rather than stubs derived from the same
> source reading they were written from — they fail closed, so a mismatch is a
> loud error, not a wrong answer. See `FIRMWARE-QUICKSTART.txt` section 0a.
> Re-run it again immediately before step 2, so the state you act on is the
> state you just read.

Enter BOOTSEL: hold the button on the control board while connecting USB. (The
manual calls it the firmware button; on the unit used here, 2026-08-03, it is
physically labelled **reset**. Only the moment of power-up matters — there is no
need to keep holding it.)

**Confirm you are actually in BOOTSEL rather than trusting the label:** `lsusb`
must show `2e8a:000f ... RP2350 Boot`, and `picotool info` must report
`target chip: RP2350`. That device ID *is* the bootrom's BOOTSEL identity —
normally-booted firmware cannot present it, and OTP is unreadable outside
BOOTSEL. Both succeeding is proof.

**Unplug every other RP2350 board first** — especially the consumed rehearsal
Pico. A wrong-but-plausible device answers these reads with exactly the values
you expect to see.

```sh
cd /scratch/code/shibboleth/seedhammer
nix develop --command \
  ../mnemonic-engrave/scripts/pico2-bootkey-rehearsal.sh --sh2-precheck
```

`--sh2-precheck` is **read-only** — it contains no `otp load`, no `otp set`, no
`picotool load`. It asserts, and STOPs on any failure:

- slot 0 holds `c8314536…319a473b` (`signKeyHash`, `platform_sh2.go:70`) — i.e.
  this really is a SeedHammer II, and the official-firmware recovery path is intact
- it **pins this device's CHIPID**, which step 2 and step 3 re-check
- `SECURE_BOOT_ENABLE` = 1, `KEY_VALID` = `0x1` (slot 0 only), `KEY_INVALID` = 0
- spare slots 1–3 empty across **all 16 rows each**
- OTP page **permissions** allow Secure writes. These rows are read **without
  `-e`** at full 24 bits (they are `ecc=false`, and an ECC read would mask away
  the third lock copy). **They are not expected to be zero:** a retail
  SeedHammer II reads `PAGE1_LOCK1 = PAGE2_LOCK1 = 0x040404` — a byte replicated
  3-way, decoding to `LOCK_S=0` ("page is fully accessible by Secure software"),
  `LOCK_BL=0` ("bootloader permits user reads and writes") and `LOCK_NS=1`
  (Non-secure restricted to reads). picotool writes as Secure software, so that
  state is fully writable. Only `LOCK_S`/`LOCK_BL` non-zero, or `KEY_R`/`KEY_W`
  set in the `LOCK0` rows, disqualifies the device. *(An earlier draft demanded
  all-zero and would have declared a working retail unit permanently unusable —
  caught on real hardware 2026-08-03.)*
- raw redundant-row readback of `CRIT1` (×8) and `BOOT_FLAGS1` (×3), so a partial
  write is visible

> **Never send the NFC `lock-boot` debug command to this unit.** On SeedHammer's retail firmware it is the
> factory provisioning path (`LockBoot()`). The Refugium build already excluded that command before the
> default build removed it. Older default builds and retail firmware can execute it. On either,
> an exact match for the existing key hash reuses its slot, but the operation can still burn
> white-label OTP rows. Never rely on the slot check to make this safe.

It is the same `read_slot` / `verify_slot_or_die` / `check_page_locks` code the
Pico rehearsal exercises — deliberately, so the tool used here is the tool the
rehearsal proved. **Do not hand-verify byte-swapped hex.**

> The page-lock check is *necessary but not sufficient*: picotool discovers most
> lock conditions only at write time (its own source carries a
> `// todo pre-check page lock`). The first genuine proof that a sealed device
> accepts a spare-slot write is the write itself, in step 2 — which is why the
> Pico rehearsal must be completed first.

## Step 2 — Generate your key and burn its hash (IRREVERSIBLE)

**Name the real key distinctly from any rehearsal key.** The rehearsal generates
its own `my-key.pem` inside `rehearsal-work/`, a directory this project documents
as disposable — burning that key's hash here would strand the slot the moment it
is deleted. The SH2 tooling refuses any key matching a rehearsal key, but don't
rely on that; use a different name and back it up.

```sh
mkdir -p ~/.sh2 && chmod 700 ~/.sh2
openssl ecparam -name secp256k1 -genkey -noout -out ~/.sh2/sh2-boot-key.pem
chmod 600 ~/.sh2/sh2-boot-key.pem
# Encrypted at rest is better -- this key gates firmware for a device holding
# your backups and must survive for the life of the machine. With a long password:
#   openssl pkcs8 -topk8 -v2 aes-256-cbc -iter 1000000 \
#     -in ~/.sh2/sh2-boot-key.pem -out ~/.sh2/sh2-boot-key.enc.pem
# Check the copy: this must print the same fingerprint as the key itself:
#   openssl ec -in ~/.sh2/sh2-boot-key.enc.pem -pubout -conv_form uncompressed \
#     -outform DER | tail -c 64 | sha256sum
# To restore it:
#   openssl ec -in sh2-boot-key.enc.pem -out ~/.sh2/sh2-boot-key.pem
# The copy begins with "BEGIN ENCRYPTED PRIVATE KEY". An older backup copy made
# with `openssl ec -aes256` begins with "BEGIN EC PRIVATE KEY", and its password is
# quick to guess: make a new copy, check it, and only then destroy the old copy.
# Give the new copy another name, -out ~/.sh2/sh2-boot-key.enc2.pem, and use
# that name in the check and when you restore it: the old copy may have the name
# in the command above, which would overwrite it before the new one is checked.
# The working key sh2-boot-key.pem begins with that line too: keep it.
```

> **Not inside any git repo.** The seedhammer fork's `.gitignore` covers only
> `seedhammerii-*.uf2` and `_artifacts`, and its remote is **public**. A key
> generated there is one `git add -A` from being published — and a published
> boot key that is permanently valid on your engraver cannot be un-burned.
> Record its fingerprint (`openssl ec -in ~/.sh2/sh2-boot-key.pem -pubout
> -conv_form uncompressed -outform DER | tail -c 64 | sha256sum`) so you can
> always tell it apart from a rehearsal key.

Back it up **now**, off this machine. Losing it means you can never sign another
firmware update for this device and are left with only SeedHammer's official
releases (which is why step 7 exists as a *don't*).

Build the firmware **now**, before the irreversible steps — `picotool seal` needs
a real RP2350 image, and you do not want to discover a missing file mid-procedure:

```sh
env VERSION=$(git rev-parse HEAD) nix run .#build-firmware
```

Generate and validate the OTP json (this touches **no device**):

```sh
nix develop --command ../mnemonic-engrave/scripts/pico2-bootkey-rehearsal.sh \
  --make-otp-json --key ~/.sh2/sh2-boot-key.pem --slot 1 --out ~/.sh2/otp-bootkey-846aa289-slot1.json
```

> **Name it after the KEY and SLOT, never after a board** (F-620). The file's
> content is a boot-key hash plus a slot number — both board-independent — so
> two boards burned with the same key into the same slot take *byte-identical*
> files. A board-shaped filename implies a binding the file does not have, and
> invites someone to trust the name instead of `--ser`. `846aa289` is the first
> 4 bytes of the key fingerprint.
>
> **The ONLY thing that binds a write to a board is `--ser`** (F-618/I-2).
> Append it to every irreversible command; the RP2350 exposes its CHIPID as the
> USB serial, so `cat /sys/bus/usb/devices/<port>/serial` gives you the exact
> uppercase string. A wrong serial is a refusal (exit 249), never a silent
> write to the wrong board. This matters from the SECOND SeedHammer onward,
> because the "slot 0 holds SeedHammer's key" tripwire is then satisfied by
> every board you own and stops discriminating.

That asserts, before the file can ever be loaded: exactly one top-level key, the
correct slot, 32 entries, no `crit1`/`boot_flags1`, and byte-equality with an
independently openssl-derived hash. Dropping `crit1`/`boot_flags1` is not
cosmetic — loading the raw `picotool seal` output would set the key hash **and**
`KEY_VALID` **and** `SECURE_BOOT_ENABLE` in one shot, sealing the device before a
single row had been verified.

Now the first irreversible write:

```sh
picotool otp load ~/.sh2/otp-bootkey-846aa289-slot1.json --ser <THIS BOARD'S SERIAL>
```

> **This is the one command with an unrecoverable interruption window.** It
> programs 16 rows; an interruption leaves rows `0..k` burned and the rest
> blank, and **re-running it cannot repair that** — the bootrom refuses any
> write to an already-programmed ECC row, identical value or not. That slot is
> then spent. `--sh2-verify-slot` below detects the state correctly, but the
> only remedy is the next free slot.
>
> So before running it: short cable straight into the machine, no hub, laptop on
> AC with sleep disabled, and don't touch the bench until step 3 completes.
>
> **Prefer a non-PD 5 V source for the burn** — a USB-A port with an A-to-C
> cable. The SeedHammer puts an AP33772S USB-PD sink between the connector and
> the system (`platform_sh2.go:211`); PD renegotiation or a hard reset can drop
> VBUS with no firmware involvement while the chip sits in BOOTSEL. A USB-A
> source has no PD state machine at all, and reproduces the electrical
> conditions under which the Pico rehearsal succeeded. This device already
> logged one `device descriptor read/64, error -71` during enumeration.
> **What `otp load` actually prints, and why it proves nothing** (corrected
> 2026-09-17 from the board-2 burn, F-616 — this paragraph previously said the
> output was *absent*, which is the opposite of what happens). Loading a JSON
> file echoes the whole 32-byte key hash, like this:
>
> ```
> bootkey1:
>   0x84, 0x6a, 0xa2, 0x89, ... 0xab, 0xb4,
> ```
>
> That dump is printed **before** the write and then the call returns past
> picotool's own read-back, so it is *input being echoed*, not memory being
> confirmed. Expect a confident-looking hex block exactly where you might expect
> silence, and do not read it as success. **Step 3's `--sh2-verify-slot` is the
> only thing that proves the rows landed.**

## Step 3 — Verify, then mark the slot valid (IRREVERSIBLE)

**The verification is the gate. It is mechanical, and it is not optional.**

```sh
cd /scratch/code/shibboleth/seedhammer
nix develop --command ../mnemonic-engrave/scripts/pico2-bootkey-rehearsal.sh \
  --sh2-verify-slot 1 --key ~/.sh2/sh2-boot-key.pem
```

Read-only. It re-checks the pinned CHIPID (so a different board cannot answer for
your SeedHammer), re-confirms slot 0 still holds SeedHammer's key, then reads all
16 rows of slot 1, byte-swaps, reassembles, and requires an exact match against
the openssl-derived hash. It is the same code the Pico rehearsal proves in phases
1c and 4c.

**If it mismatches, STOP.** The slot is not yet valid, so the device still boots
normally — move to slot 2 (`--slot 2`, then `0x4` below). You have three slots;
treat each as one attempt.

Only once it passes:

```sh
picotool otp set -s BOOT_FLAGS1.KEY_VALID 0x2 --ser <THIS BOARD'S SERIAL>   # slot 1 (slot 2 = 0x4, slot 3 = 0x8)
```

Then **close the loop with the read-only post-write check** — not a bare
`picotool otp get`:

```sh
cd /scratch/code/shibboleth/seedhammer
nix develop --command ../mnemonic-engrave/scripts/pico2-bootkey-rehearsal.sh \
  --sh2-verify-valid 1 --key ~/.sh2/sh2-boot-key.pem
```

`otp set` writes all three redundant `BOOT_FLAGS1` copies in **one** PICOBOOT
command. An interruption inside it can leave 2 of 3 programmed — at which point
picotool's majority vote prints **the value you expected** alongside a
`(WARNING - REDUNDANT ROWS AREN'T EQUAL)`, so a bare `otp get` passes while the
redundancy protecting "trust your key" is permanently degraded.
`--sh2-verify-valid` fails closed on that warning, requires `KEY_VALID` to be
exactly `0x1 | slot-bit` (slot 1 → `3`, slot 2 → `5`, slot 3 → `9`), requires
`KEY_INVALID == 0`, and requires all three copies to agree.

**If `KEY_VALID` reads low, the write was interrupted.** Re-run the identical
`otp set -s` command — it only ever *sets* bits, so repeating it is safe and
costs nothing. Do **not** burn another slot, and do **not** start re-signing:
step 3's readback already proved your hash is correct.

Use `otp set -s` (OR-in), never `otp load`, for this field — `otp load` attempts
to clear bits and will fail.

## Step 4 — Build (retryable)

```sh
cd /scratch/code/shibboleth/seedhammer
env VERSION=$(git rev-parse HEAD) nix run .#build-firmware
# → seedhammerii-$(git rev-parse HEAD).uf2
# VERSION must be pinned: without it build-firmware falls back to `git describe`
# and produces a filename steps 5 and 6 will not find.
```

## Step 5 — Sign with your key (retryable)

**Ordering matters.** The signed hash covers the block including the public key
but excluding the signature, so the real pubkey must be embedded *before* the
hash is computed. `picosign sign` writes pubkey+signature as one 128-byte region
(`cmd/picosign/main.go:119-165`), so the sequence is: embed pubkey with a dummy
signature → hash → sign the hash → embed the real signature.

**Use the script — it proves the result rather than assuming it:**

```sh
cd /scratch/code/shibboleth/seedhammer
nix develop --command ../mnemonic-engrave/scripts/sign-firmware.sh \
    $PWD/seedhammerii-$(git rev-parse HEAD).uf2 ~/.sh2/sh2-boot-key.pem
```

`scripts/sign-firmware.sh` runs the sequence above and then does two things the
raw commands cannot:

1. **Asserts the digest is unchanged** after embedding the signature. That is
   the ordering assumption made testable — if the digest moved, the signature
   would be inside the hashed region and *no* signature could ever verify.
2. **Verifies the signature against the digest with openssl**, offline. Combined
   with `picotool info -a` reporting `signature: verified`, you know the image is
   correctly signed *before* flashing, instead of learning it from a device that
   refuses to boot.

✅ **Validated 2026-07-26** end-to-end on both branches — a freshly built blinky
(no SIGNATURE section → seal path) and the real 2.4 MB firmware image (section
already present). Both reached `signature: verified`.

<details>
<summary>The underlying sequence, for reference</summary>

`picosign sign` writes pubkey+signature as one 128-byte region
(`cmd/picosign/main.go:119-165`), and the signed hash covers the block including
the public key but excluding the signature — hence: embed pubkey with a dummy
signature → hash → sign the hash → embed the real signature → expect exactly TWO
metadata blocks (three means the image was sealed twice; rebuild).

Note the hex helper: `nix develop` *prepends* to PATH rather than purging it, so
`xxd` in ad-hoc commands silently resolves to the host `/usr/bin/xxd` and is not
provided by the devshell. The script uses `od` from nix coreutils instead, so it
does not depend on host tooling.
</details>

Three metadata blocks means the image got sealed twice — rebuild from step 4.

Nothing here touches OTP. Get it wrong as many times as you need.

## Step 6 — Flash

```sh
FW=$PWD/seedhammerii-$(git rev-parse HEAD).uf2
picotool load --verify ${FW%.uf2}.signed.uf2      # the SIGNED file, not the input
picotool reboot
```

> ### Judge the boot on MACHINE power, never on the laptop
>
> `Init()` runs `monitorPowerSupply` **before** it configures the LCD
> (`cmd/controller/platform_sh2.go:224-251`). That code demands a 20–28 V USB-PD
> contract and, on failure, calls `rebootIntoBOOTSEL()`
> (`platform_sh2.go:428-441`) — deliberately, for exactly the "plugged into a
> flashing computer" case.
>
> So on a laptop port that cannot source 20 V, **correctly signed firmware that
> the bootrom ACCEPTED still gives you a dark screen and a device that
> re-enumerates as `RP2350 Boot`** — pixel-identical to a signature rejection.
>
> After `picotool reboot`: **unplug from the computer and power the machine from
> its normal supply before judging anything.** A dark screen while tethered means
> nothing. This also means the Pico rehearsal's "still enumerable = rejected"
> reasoning does **not** transfer to the SeedHammer.

**Expected result (on machine power):** normal startup screen, with `(UNLOCKED)`
appended to the version line.

> ### If it does NOT boot — do NOT burn another slot
>
> Step 3's readback already **proved** the burned hash is correct, so a boot
> failure here is a **signing or image** problem, not a slot problem. Those are
> retryable at zero OTP cost:
>
> 0. **Did you flash the `.signed.uf2`?** `sign-firmware.sh` never modifies its
>    input — it writes a new file. Flashing the build output directly flashes an
>    image whose signature `build-firmware` deliberately zeroed, which cannot
>    boot on a sealed device. And **did you judge it on machine power?** See the
>    box above.
> 1. Re-run step 5 and re-flash. **Note what this is NOT:** the RP2350 bootrom
>    performs no ECDSA canonicality check — verified against
>    `raspberrypi/pico-bootrom-rp2350` (`arm8_sig.c` into the pinned `sweet-b`
>    commit, whose only scalar test is `0 < k < n`). Roughly half of all openssl
>    signatures are high-`s` (measured: 53.2% of 500) and they verify fine. A
>    boot failure here is **never** a high-`s` artifact — look at real causes:
>    wrong key, wrong image, a corrupted UF2, or the metadata-block count.
> 2. Re-flash and reboot.
> 3. Official SeedHammer firmware remains bootable throughout — flash a release
>    UF2 to get a working machine back while you debug.
>
> The Recovery section's "move to the next free slot" advice applies **only** when
> step 3's verification actually failed. Burning a second slot for a boot failure
> that step 3 passed will consume your spares without fixing anything.

**That suffix is expected and is not a failure.** `isSecureBootEnabled()`
(`platform_sh2.go:712-741`) returns true only when secure boot is on **and**
SeedHammer's key is the *sole* valid key (`nvalid == 1`). With two valid keys the
condition is false, so `FeatureSecureBoot` is cleared and `gui/gui.go:2717-2719`
appends the suffix. The device is still enforcing signature checks — it now
simply trusts two keys instead of one. You permanently lose the on-screen
attestation as a quick integrity indicator; budget for that.

## Step 7 — DO NOT revoke SeedHammer's key

The community guide offers a final `otp set` on `BOOT_FLAGS1.KEY_INVALID` to
revoke slot 0. **Don't** — and the exact command is deliberately not written out
here, because it is the single most destructive line in this document and there
is no reason for it to sit in your paste buffer. Leaving slot 0 valid keeps
official SeedHammer releases bootable, which is your only recovery path if a fork
build ever fails to start.
Revoking is permanent and removes that path.

---

## Refugium steps (E3b)

*Prepared by plan E3a (`design/IMPLEMENTATION_PLAN_e3a_refugium_otp.md`). Not run yet: E3b runs
after E4 (the key model) and after H0 has recorded SeedHammer #1's retail values. **No write to a
SeedHammer happens before E4.***

These steps put a SeedHammer II into the Refugium expected OTP state (UI spec §4.4) with
`scripts/refugium-otp.sh`, in `nix develop .#otp`. Every command is bound to one board by
`--ser`: its CHIPID, CHIPID3..0, 16 uppercase hex characters. Exactly one RP2350 may be in BOOTSEL.
Pass `--log <file>` on every step and keep the files.

**Go-ahead.** Each IRREVERSIBLE step needs Brian's typed go-ahead, and it must name the CHIPID and
the step, e.g. *"go: disable-otp-boot on 09F50BF63E8D6F46"*. A go-ahead for one step or one board
does not carry over to another. Each write is a dry run until `--execute`. With `--execute` the tool
also asks for `BURN <step> <CHIPID>` to be typed at its prompt.

0. **Record the unit (H0, read only).** Run `refugium-otp.sh capture --ser S --out <file>.json`. A
   reviewed PR then commits the capture under `design/hardware/captures/` and adds its entry to
   `design/hardware/retail-otp.json`. Until then every retail `check` refuses with "no recorded
   retail values".
1. **Pre-check (read only).** Run
   `refugium-otp.sh check --profile retail --ser S --slot1 valid --disable-otp-boot 0 --key-invalid 0`.
   It must end `RESULT: PASS`. Anything else: stop.
2. **`refugium-otp.sh disable-otp-boot --profile retail --ser S --execute`** (IRREVERSIBLE; go-ahead
   names this step and S). It sets BOOT_FLAGS0.DISABLE_OTP_BOOT in all three copies and then runs
   the full check itself (`post-write check: PASS`).
3. **Optional:
   `refugium-otp.sh invalidate-spare-keys --profile retail --ser S --execute`** (IRREVERSIBLE).
   - Run it only if `refugium-wallet`'s `IMPLEMENTATION_PLAN_mr_gui_v1.md` §9 item 14 allows it on
     a test board.
   - It sets KEY_INVALID 0xC. **Slots 2 and 3 can never hold a key after this.**
   - After it, R's `--sh2-precheck` and `--sh2-verify-valid` need `--expect-key-invalid c`.
4. **Final check (read only).** Run
   `refugium-otp.sh check --profile retail --ser S --slot1 valid --disable-otp-boot 1 --key-invalid 0`.
   Use `--key-invalid c` if step 3 ran. It must end `RESULT: PASS`.

**Exit codes.**

| exit | meaning | what to do |
|---|---|---|
| 0 | pass | continue |
| 1 | usage or environment (wrong picotool, no board, two boards, wrong `--ser`, wrong confirmation) | fix and re-run; nothing was written |
| 2 | state refused | stop; nothing was written by OTP |
| 3 | an `otp set` was issued and something after it failed | see below |

**Exit 4** comes only from `check` with `REFUGIUM_OTP_RETAIL_JSON_TEST_ONLY` set: it matched a
test entry and is never a pass. Unset the variable; it must never be set at a sitting.

**On exit 3**, re-run **the same command once**. It only adds bits, and it heals a copy the
interrupted write missed.

- That one re-run is pre-authorised by the step's go-ahead.
- A second re-run needs a new go-ahead.
- If the re-run exits non-zero for **any** reason, stop. Do not use this board for seeds.

`erase-range` (16 MB, alias probe first) and `save-range` are part of lane S's provisioning
sitting, not of these steps. An `erase-range` refusal means the engraver is an unknown image
(condemned).

---

## Recovery

- **Fork firmware won't boot / bad signature** → re-enter BOOTSEL and flash an
  official `seedhammerii-vX.Y.Z.uf2`. Works as long as step 7 was respected.
- **Wrong hash burned into a slot** — *i.e. `--sh2-verify-slot` actually FAILED* →
  that slot is dead forever. Move to the next free slot (you start with three).
  The device is unaffected until a valid bit is set. **This does not apply to a
  boot failure after a passing verification** — see step 6, which is a re-signable
  problem and must not cost you a slot.
- **Lost `sh2-boot-key.pem`** → you can no longer sign updates for your slot.
  Official firmware still boots. Burn a fresh key into the next slot.

## Open items to resolve before executing

1. ✅ **DONE 2026-08-03 — the Pico 2 rehearsal was executed and passed, phases
   0→6.** See `design/REHEARSAL_RESULT_2026-08-03.md`. Board CHIPID
   `bf2ff20ad60f66d3`, consumed as designed. The reject→accept A/B held on real
   silicon, the real 2.4 MB firmware was accepted, and the factory key still
   booted afterwards. *(Original text follows.)* Rehearse the entire flow on a
   plain Pico 2 first. Non-negotiable.
   Boards ordered 2026-07-26 (one Pico 2 + one Pico 2 W as spare); run
   `scripts/pico2-bootkey-rehearsal.sh` phases 0→6 to completion. Remember the
   board is *consumed* — a full run burns 2 of its 4 slots and seals it.
   **Phase 3 (negative control) is not optional:** it proves the sealed board
   *rejects* an image signed with a not-yet-burned key. Only then does the same
   image booting in phase 5 — after the key burn, the single variable — prove
   anything. Skipping it means a board that was never really sealed would sail
   through with a green result.
2. ✅ **RESOLVED 2026-07-26 — picotool field names verified** against the
   installed **picotool 2.2.0-a4** (`picotool otp list`):
   `CRIT1.SECURE_BOOT_ENABLE` = bit 0; `BOOT_FLAGS1.KEY_VALID` = bits 0-3;
   `BOOT_FLAGS1.KEY_INVALID` = bits 8-11; `BOOTKEY0_0` at row `0x0080`
   (16 rows per key). `KEY_VALID` being 4 bits independently corroborates
   4 boot-key slots, matching `driver/otp/otp.go:15` `NumBootKeySlots = 4` and
   the `BOOTKEY0_0 = 0x080` constant at `otp.go:20`. The names used throughout
   this runbook are correct for this picotool version.
3. ⬜ Decide whether to build from the fork `main` merge commit `66d3121`
   (upstream v1.4.3 + our features, CI-green and reproducible) or to tag a fork
   release first.
4. ✅ **RESOLVED 2026-08-03 on real silicon.** A sealed board DOES accept OTP
   writes to a spare slot: rehearsal phase 4 burned slot 1 on a board sealed in
   phase 1, `KEY_VALID` went 0x1 → 0x3, and the 16-row readback matched. This was
   the load-bearing assumption of the entire procedure and it is now demonstrated
   rather than inferred — on a Pico, not on the SeedHammer, but the SeedHammer's
   page permissions were confirmed identical by `--sh2-precheck`.
   *(Original text follows.)* Still unverified on real hardware: that a sealed
   device accepts OTP writes to a spare slot. Our code read says yes (`driver/otp/` never writes
   page locks, `DEBUG_DISABLE`, or `KEY_INVALID`), and the community guide agrees
   — but this is the one assumption the whole procedure rests on and it has never
   been executed.
   **Correction (2026-07-26):** an earlier draft claimed rehearsal phase 2 was
   this test. It is not — phase 2 only *reads* (page locks + slot state), and a
   read cannot prove writability. The first genuine sealed-board write is
   rehearsal **phase 4**, which is itself irreversible. Page locks are a
   necessary-not-sufficient precheck; run them on the SH2 in step 1, and accept
   that the definitive answer only arrives at the moment of the real write.
5. ✅ **RESOLVED 2026-07-26 — the official-firmware fallback is real.** Verified
   offline against `seedhammerii-v1.4.3.uf2`: `picotool info -a` reports
   `signature: verified`, and SHA-256 of its embedded uncompressed pubkey is
   `c8314536…319a473b`, matching `signKeyHash` (`platform_sh2.go:70`); its
   X-coordinate also matches the flake's `copy-signature` constant. Official
   releases ship signed by the slot-0 key, so leaving slot 0 valid genuinely
   preserves a bootable recovery path. (Note our *own* build ships with a zeroed
   signature by design — `picosign sign -clear` — so it is not evidence either
   way about upstream releases.)
