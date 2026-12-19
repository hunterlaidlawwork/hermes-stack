# Phone walkthrough — Hermes on Android, USB and wireless

Everything the human taps on the phone, and every `adb` command, in one place. The client is
[Hermes-Agent-Rs](https://github.com/Hermes-cli-rs/Hermes-Agent-Rs) — the Rust app for Android
and desktop that talks to the same Hermes gateway the official apps use.

Verified on a Samsung Galaxy S25 Ultra (Android 17, 1080×2340) against a gateway on
`https://<host>.<tailnet>.ts.net` served by `tailscale serve`.

Placeholders: `<GATEWAY_HOST>` = the gateway URL (`https://mybox.tailnet-name.ts.net`),
`<APK>` = the release APK file, `<ip>` = the phone's Wi-Fi IP.

---

## 0. What you need

- Android 11+ for wireless debugging (Android 10 and below: USB only, or the `adb tcpip 5555` path).
- A data-capable USB cable for the first install, or wireless debugging already paired.
- `adb` on the computer: Android SDK platform-tools, or `apt install android-tools-adb`.
  Check: `adb version`.
- The gateway running on the host with the web app on (`webapp.enabled: true`, default port
  `9120`) and reachable from the phone. Two ways: same Wi-Fi/LAN, or Tailscale on both with
  `tailscale serve` giving the phone `https://<GATEWAY_HOST>`.
- The phone's token: `~/.hermes/webapp/deployment-token` on the gateway host (see §4).

## 1. Phone taps — enable developer options and debugging

Do these on the phone, in this order.

1. **Developer options**: Settings → About phone → Software information → tap **Build number**
   7 times → enter the PIN. On Samsung it is Settings → About phone → Software information →
   Build number; on Pixel Settings → About phone → Build number.
2. **USB debugging**: Settings → Developer options → **USB debugging** → ON.
3. **Wireless debugging** (Android 11+): Settings → Developer options → **Wireless debugging**
   → ON. Tap **Pair device with pairing code**: the dialog shows the IP:port and a 6-digit
   code; keep it open while you run `adb pair` (§3). The IP:port on this dialog is the
   **pairing** port; the port on the Wireless debugging screen itself is the **connect** port.
   They are different.
4. **Plug in USB** → the phone shows **Allow USB debugging?** → tick **Always allow from this
   computer** → **Allow**.
5. **Uninstall the official Hermes app** (one Hermes per device, §5): Settings → Apps → Hermes →
   Uninstall, or `adb uninstall ai.nousresearch.hermes.mobile`.

## 2. USB install

```sh
adb devices
#   List of devices attached
#   ABCD1234EFGH            device        <- serial is an example
adb install -r Hermes-Agent-Rs-v<X>-android-arm64-v8a.apk
#   Performing Streamed Install
#   Success
adb shell monkey -p ai.hermes.mobile -c android.intent.category.LAUNCHER 1
adb shell dumpsys window | grep -E 'mCurrentFocus'   # optional: confirm what is in front
```

- Serial shown instead of `device`:
  - `unauthorized` → the phone has not accepted the RSA prompt. Unlock it, replug, tap **Allow**.
    If no prompt appears: Developer options → **Revoke USB debugging authorizations**, replug.
  - `offline` → `adb kill-server && adb start-server`, replug the cable.
  - `no permissions` (Linux) → add a udev rule or run with the right group; USB only.
  - nothing listed → the cable is charge-only; try another cable/port.
- `adb install -r` failures:
  - `INSTALL_FAILED_UPDATE_INCOMPATIBLE` → a build signed with a different key is installed
    (debug APK vs release APK, or the official app). `adb uninstall ai.hermes.mobile` then install.
  - `INSTALL_FAILED_VERSION_DOWNGRADE` → `adb install -r -d <APK>`.
  - `INSTALL_FAILED_INSUFFICIENT_STORAGE` → free space; the release APK is ~25 MB, debug ~275 MB.

## 3. Wireless debugging

### Android 11+ — pair with a code (recommended)

Both devices on the same Wi-Fi, no isolated/guest network (client isolation blocks it).

1. Phone: Settings → Developer options → **Wireless debugging** → **Pair device with pairing
   code**. Read `IP:port` and the 6-digit code from the dialog.
2. Computer:

```sh
adb pair <ip>:<pair-port> <6-digit-code>
#   Successfully paired to <ip>:<pair-port> [guid=...]
adb connect <ip>:<port>          # the port shown on the Wireless debugging screen, not the pairing port
#   connected to <ip>:<port>
adb devices
#   <ip>:<port>            device
```

The dialog closes after pairing; the pairing port is then dead, the connect port stays. If the
phone's Wireless debugging toggles off, the connect port changes on the next enable — read it
again and reconnect.

### Android 10 and below, or USB already attached — `tcpip 5555`

```sh
adb tcpip 5555                   # phone must be on USB and authorized
adb connect <ip>:5555
adb devices
#   <ip>:5555              device
adb usb                          # back to USB mode
```

- `adb tcpip 5555` prints `restarting in TCP mode port: 5555`. If it says
  `error: device '<serial>' not found`, USB debugging is not authorized yet.
- Port 5555 not listening: `adb tcpip 5555` never ran, the phone rebooted (it reverts to USB on
  reboot — run it again), or the phone is on a different network. `adb connect <ip>:5555` then
  says `unable to connect to <ip>:5555` or `Connection refused`.
- A VPN on the phone can hide the Wi-Fi IP; Tailscale works instead: use the phone's tailnet IP
  (`tailscale ip -4` on the host does not show it; on the phone: Tailscale app → this device →
  IP).

## 4. Connect the app to the gateway

On the gateway host, the web app is enabled and published:

```yaml
# ~/.hermes/config.yaml (on the gateway host)
webapp:
  enabled: true
  public_url: https://<GATEWAY_HOST>      # e.g. https://mybox.tailnet-name.ts.net
gateway:
  multiplex_profiles: true               # /p/<profile>/... routes for the phone
```

```sh
tailscale serve status                   # https://<GATEWAY_HOST> -> http://127.0.0.1:9120
tailscale serve --bg 9120                # if not served yet (tailnet only)
curl -s -o /dev/null -w '%{http_code}\n' https://<GATEWAY_HOST>/api/status     # 200
curl -s -o /dev/null -w '%{http_code}\n' https://<GATEWAY_HOST>/api/sessions   # 401 without a token
```

The token the app uses is the **deployment (session) token**:

```sh
# on the gateway host
cat ~/.hermes/webapp/deployment-token      # 42 chars, mode 0600; do not paste it in chat
```

Check it works:

```sh
TOK=$(cat ~/.hermes/webapp/deployment-token)
curl -s -o /dev/null -w '%{http_code}\n' -H "Authorization: Bearer $TOK" https://<GATEWAY_HOST>/api/sessions   # 200
```

Do not confuse it with `~/.hermes/webapp/session-token` (401 on `/api/sessions`) or with
`API_SERVER_KEY`, which is the OpenAI-compatible provider key (a different job).

In the app: **Settings → Connection**:

| Field | Value |
|---|---|
| Hermes address | `https://<GATEWAY_HOST>` |
| Session token | the deployment token, or **Paste token** from the clipboard, or **Scan QR** |

- **Scan QR** reads a QR of `{"url": "<GATEWAY_HOST>", "session_token": "<token>"}` or a plain
  URL + token. Good for getting a long token onto the phone without typing.
- Tap **Connect**. State should read **Connected** and **Chats** should list the gateway's
  sessions. If it stays on **Connecting…**, see the table in §8.
- The address and the token survive a relaunch (stored in the app's private files), so this is
  a one-time step per phone.

## 5. One Hermes per device

Both apps install under the label **Hermes**. Keep one.

```sh
adb uninstall ai.nousresearch.hermes.mobile     # official app — this signs you out of it
adb shell pm list packages | grep -i hermes
#   package:ai.hermes.mobile                    # the Rust app, what you want
```

Uninstalling is a deliberate, destructive action: confirm with the user first. It removes the
official app's local data only; gateway sessions, profiles and settings are untouched (they
live on the gateway).

## 6. Mirror the phone on the desktop (scrcpy + platform-dev)

With USB debugging authorised (or wireless paired), the phone is a window on the desktop and the
CLI drives it.

**scrcpy 5.x** — the apt build is 1.25 and fails on Android 17 with
`NoSuchMethodException ... SurfaceControl.createDisplay`. Unpack the scrcpy 5.1 Linux release into
`~/.local/opt/scrcpy` once:

```sh
mkdir -p ~/.local/opt/scrcpy
# unpack scrcpy, scrcpy-server, adb and its libs from the scrcpy 5.1 Linux x86_64 tarball there
~/.local/opt/scrcpy/scrcpy --version        # scrcpy 5.1 <https://github.com/Genymobile/scrcpy>
```

`platform-dev` resolves scrcpy from `~/.local/opt/scrcpy/scrcpy` before PATH and warns when the
resolved build is older than 2.x. `adb` resolves from the Android SDK platform-tools,
`~/.local/opt/scrcpy/adb`, then PATH.

**Rust CLI** (`platform-dev-rs`; `sh install.sh` installs the binary, the skills and the `phone`
Hermes plugin):

```sh
platform-dev phone devices                 # marks the default phone (*); USB over wireless, phone over Quest
platform-dev phone launch                  # start ai.hermes.mobile, adb reverse :9120, mirror with scrcpy
platform-dev phone launch --app com.example.app --no-reverse
platform-dev phone mirror --serial R5CY…   # mirror only (never hardcode a personal serial in scripts)
platform-dev phone reverse --port 9120     # USB fallback: phone 127.0.0.1:9120 -> host 127.0.0.1:9120
platform-dev phone reverse --list
platform-dev phone screenshot --out ~/phone.png
platform-dev phone logcat --lines 300 --tag Hermes
platform-dev phone wireless-pair <ip>:<pair-port> <6-digit-code> --connect <ip>:<connect-port>
platform-dev phone install-apk Hermes-Agent-Rs-v<X>-android-arm64-v8a.apk
platform-dev phone launch --dry-run        # print the exact adb/scrcpy commands
```

**Launcher** — `~/.local/bin/hermes-android-launch` is a thin wrapper around
`platform-dev phone launch`; the desktop entry
`~/.local/share/applications/com.hunter.hermes-agent-android.desktop` ("Hermes Agent (Android)",
with the green APK badge icon) runs `platform-dev phone launch` directly.

**In Hermes** — the `phone` plugin adds `hermes phone …` and `/phone …`, a **Phone** page in the
sidebar (`/phone`) with Launch / Mirror / Reverse / Screenshot / Logcat actions, routes under
`/api/plugins/phone/*`, and a native desktop page. The Rust Hermes app's Phone screen runs the same
CLI.

**Gateway over USB** — `adb reverse tcp:9120 tcp:9120` (done automatically by `phone launch`) makes
the gateway on the host reachable from the phone at `http://127.0.0.1:9120`. In the app use
`http://127.0.0.1:9120` with the same deployment token when Wi-Fi/Tailscale is unavailable.

**Troubleshooting** — `NoSuchMethodException ... SurfaceControl.createDisplay` means the old apt
scrcpy 1.25 is being used: check `~/.local/opt/scrcpy/scrcpy --version`. `no usable phone attached`
means USB debugging is not authorised (`unauthorized` in `platform-dev phone devices`) or only a
headset is attached; pass `--serial`.

## 7. Screenshots and logs

```sh
adb exec-out screencap -p > screen.png                 # PNG of the current screen
adb shell screencap -p /sdcard/s.png && adb pull /sdcard/s.png
adb logcat -d -t 300 | grep -i -E 'hermes|panic|eframe|rustls'   # app + TLS lines
adb logcat -d -b crash                                  # crash buffer
adb logcat -c                                           # clear before reproducing
adb shell dumpsys window | grep mCurrentFocus           # which activity is in front
```

Look for: `ai.hermes.mobile/android.app.NativeActivity` as the activity, process
`ai.hermes.mobile` alive, and no `panicked at` line. A TLS line such as
`Could not automatically determine the process-level CryptoProvider` means the APK is older than
the rustls fix — install the current release rather than retyping the token.

## 8. Optional — Quest / Jarvis

Only if asked; the phone setup does not need it.

- **Jarvis cockpit (WebXR PWA)**: on the host that runs the gateway,
  `jarvis serve --port 7777 --web` (see the jarvis-vr-rs README; `--token` for non-loopback
  binds, Hermes bridge on when a gateway token is found). Open `http://<host>:7777/` in the
  Meta Quest browser and install it as a PWA. The cockpit's HERMES panel reaches the gateway
  through the hub, so the token stays in the hub.
- **Quest over adb**: enable Developer Mode in the Meta Horizon app, connect USB, accept
  **Allow USB debugging**, then `adb devices` shows the headset; `adb install -r` works the same
  as on a phone.
- **PCVR streaming** (WiVRn): see the `wivrn-pcvr` skill; it is a separate setup from Hermes.
- **Phone in the headset**: not required; the Android app is the phone path.

## 9. Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `adb devices` lists the phone as `unauthorized` | RSA prompt not accepted | Unlock, replug, tap **Always allow**; else **Revoke USB debugging authorizations** and replug |
| `adb devices` lists `offline` | stale adb daemon / cable | `adb kill-server && adb start-server`, replug |
| `adb devices` empty over USB | charge-only cable, bad port, udev (Linux) | another cable/port; udev rule or `lsusb` |
| `adb pair` says `Failed: Wrong password or connection was dropped` | code expired or wrong port | reopen **Pair device with pairing code**; pair port changes each time |
| `adb connect` says `unable to connect` / `Connection refused` | wrong port, wireless debugging off, different network, AP isolation | read the port from the **Wireless debugging** screen; same Wi-Fi; turn off guest isolation; VPN off |
| `adb connect <ip>:5555` refused | `adb tcpip 5555` not run, or phone rebooted | USB first, `adb tcpip 5555`, then connect |
| `adb install -r` → `INSTALL_FAILED_UPDATE_INCOMPATIBLE` | different signing key installed | `adb uninstall <package>`, install again |
| App stuck on **Connecting…** | gateway URL not reachable, wrong token, or an old APK with the rustls panic | `curl https://<GATEWAY_HOST>/api/status` from a browser on the phone; check the token with the bearer curl in §4; check `adb logcat` |
| App shows 401/403 from the gateway | used `session-token` or the API server key instead of the deployment token | use `~/.hermes/webapp/deployment-token` |
| `/` returns 302 in a browser, `/api/status` 200 | normal: `/` redirects to the dashboard login | the app uses the token, not a browser login |
| Two Hermes icons, wrong one opens | official app still installed | uninstall `ai.nousresearch.hermes.mobile` |
| Sessions missing after connecting | app is on another profile / gateway multiplexing off | `gateway.multiplex_profiles: true`, restart the gateway, reconnect |

## 10. Uninstall

```sh
adb uninstall ai.hermes.mobile
```

Nothing on the gateway is removed: sessions, profiles, settings and tokens live there.
