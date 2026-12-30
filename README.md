<p align="center">
  <img src="Design/LabPanel-icon.png" width="128" alt="LabPanel icon" />
</p>

<h1 align="center">LabPanel</h1>

<p align="center">
  <a href="https://github.com/Aervorn/MacOS_LabPanel/releases/latest"><img src="https://img.shields.io/github/v/release/Aervorn/MacOS_LabPanel?label=version&color=2563EB" alt="Latest version" /></a>
  <img src="https://img.shields.io/badge/macOS-26%2B-1C1B33?logo=apple&logoColor=white" alt="macOS 26+" />
  <img src="https://img.shields.io/badge/Apple%20Silicon%20%26%20Intel-universal-06B6D4" alt="Universal app" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2DD4BF" alt="MIT License" /></a>
</p>

<p align="center">
  🇬🇧 English · <a href="README.fr.md">🇫🇷 Français</a>
</p>

---

LabPanel gathers the web interfaces of your **homelab** in a single native macOS window, one tab per service: UniFi, Synology DSM, Proxmox, Dockhand, AdGuard Home, Nginx Proxy Manager, NUT, Home Assistant, Zigbee2MQTT… or any other address.

Each page stays alive when you switch tabs, keeps its own sign-in, and a dot on each tab tells you at a glance whether the service is responding. The interface is in English and French (it follows your Mac's language), in light or dark mode.

> [!NOTE]
> **Built with the help of AI.** LabPanel is a personal project I built with [Claude](https://claude.ai), Anthropic's AI assistant: my skills alone wouldn't have been enough to code it entirely by myself. I decided what the app should do, made the design choices and tested every version on my own homelab; Claude wrote a large part of the code. Just being upfront about it.

## 📸 Screenshots

<p align="center">
  <img src="docs/home_en.png" width="49%" alt="Tab bar" />
  <img src="docs/plan_en.png" width="49%" alt="The Map (⇧⌘K)" />
</p>
<p align="center">
  <img src="docs/dock_en.png" width="49%" alt="Floating dock" />
  <img src="docs/switcher_en.png" width="49%" alt="Quick switcher (⌘K)" />
</p>
<p align="center">
  <img src="docs/settings_en.png" width="49%" alt="Settings" />
</p>

## ✨ Features

### 🗂️ Moving between services

Three styles to choose from in **Settings › General**:

- **Icons**: tabs at the top, only the open one shows its name. **Names**: every tab shows its name. Tabs that don't fit go into a menu.
- **Dock at the bottom**: a floating glass dock, with icons that grow under the pointer like the macOS Dock and a line under the open service. It hides itself and shows up when the pointer reaches the bottom of the window (the delay can be set), or stays visible over the bottom of the page.

And with any style:

- **Quick switcher (⌘K)**: type a few letters (`prox`, `ha` for Home Assistant, part of an address), Enter, and you're there. A side menu offers the common actions for the highlighted service.
- **The Map (⇧⌘K)**: every service at once, with a thumbnail of the pages already open. Type to filter, drag to reorder the tabs.
- **Side by side**: ⌥-click a tab to show a second service next to the current one (⇧⌘W closes it).
- **⌘1 … ⌘9** to jump to a tab, **⌃⇥ / ⌃⇧⇥** to switch between recently used services.
- Right-click a tab: open beside, reload, go back to the service's home page, fill login, unload, open in your browser, copy the address, edit, hide.
- **Official icons** for each service, from [Dashboard Icons](https://dashboardicons.com) (the collection used by Homarr and Homepage), with their light variant in dark mode. Or any SF Symbol, or your own image.

### 🌐 Pages that stay alive

- Switching tabs **doesn't reload anything**: you find Proxmox, Home Assistant or DSM exactly where you left them. Closing the window only hides the app: click its Dock icon and they're still there.
- **Separate cookies per service**: cookies ignore the port, so without this, two services on the same NAS (DSM on `:5001`, Dockhand on `:3000`) would sign each other out. Sign-ins are kept between launches.
- **Pop-up windows** (Proxmox's noVNC console, DSM viewers…) open in their own window, with the same sign-in.
- **Downloads** (Home Assistant backups, DSM files…) go to your Downloads folder; **file uploads**, JavaScript dialogs and HTTP passwords (Basic/Digest) work as in a browser.
- Back / Forward / Reload, **page zoom per service** in 5% steps (⌘= ⌘− ⌘0), ⌘-click a link to open it in your default browser, and Web Inspector (right-click › Inspect Element).
- Light or dark mode is passed on to pages that support it (Home Assistant, AdGuard, Zigbee2MQTT…).

### 💤 Inactive tabs unloaded

Like Safari or Chrome, LabPanel can unload tabs you haven't looked at for a while (5, 15, 30 minutes or an hour, or never) to free their memory. An unloaded tab appears dimmed and reopens **at the same page** when you come back; cookies are kept, so you stay signed in as long as the service hasn't expired your session. If the Mac runs low on memory, background tabs are unloaded right away.

Each service can be exempted: **Proxmox is by default**, because it ends your session two hours after its page is closed.

### 🔐 Self-signed certificates

Proxmox, DSM and UniFi consoles ship with a self-signed certificate. LabPanel accepts it **for that service's host only**, on by default for these three and optional for the others. It remembers that certificate on the first connection and then accepts no other: if it changes, LabPanel shows both fingerprints and asks for your consent. If a page is blocked by its certificate, the error screen offers a **Trust** button.

### 🔑 Automatic sign-in

For services that keep signing you out (Proxmox…), LabPanel can fill the login form with a username and password stored in your **Mac's keychain**, and submit it if you like. It handles forms built after the page loads (Proxmox), two-step logins (DSM) and forms inside Shadow DOM (Home Assistant).

- The filling script runs in an isolated JavaScript world the page can't see, and the app only gives the login to pages at the service's own address: same protocol, host and port. Two services on the same machine therefore never get each other's login.
- LabPanel only fills by itself when signing in: a password asked for in a service's settings (a Home Assistant integration, a registry in Dockhand…) is left alone.
- If sign-in fails, the form isn't submitted again for two minutes, so a wrong password can't lock your account.
- **Fill Login** (⌥⌘L, or right-click a tab) fills the current page at any time.
- The password is only read from the keychain when a login form shows up. With a development build (built on your Mac), macOS asks for keychain access again after each build, because the signature changes: click **Always Allow**.

### 🟢 Availability

Once a minute (every 15 seconds for a service that's down, and when you come back to the app), LabPanel checks that each service responds: **green** dot if it does, **orange** if its certificate isn't accepted, **red** if nothing answers. The tooltip shows the response time. Can be turned off in Settings.

### ⚙️ Settings

- The nine starting services, plus as many **custom services** as you like. Hide a tab without deleting it, or restore the default services.
- Name, address, **color** and **icon** of each service: official icon (with a search through the 3,000+ icons of Dashboard Icons), [SF Symbol](https://developer.apple.com/sf-symbols/) or an image from your Mac.
- **Clear cookies and data** of one service (signs you out of it only; the saved login is kept).
- **Appearance**: system, light or dark.
- **Language**: system, English or French, applied right away.
- **Shortcuts** of the quick switcher and the Map: any letter with ⌘ or ⌃, or none.

## 🧩 Compatibility

**macOS 26 (Tahoe) or later**, on Apple Silicon and Intel Macs.

Any web interface reachable from your Mac works: local network, VPN (Headscale/Tailscale, WireGuard, UniFi Teleport…) or reverse proxy.

## ⚙️ Getting started

1. On first launch, Settings opens: pick a service and type its address the way you'd type it in a browser (`pve.local:8006`, `192.168.1.1`, `https://ha.example.com`). Without a scheme, `https://` is added for UniFi, DSM, Proxmox and the usual HTTPS ports (443, 5001, 8006, 8443, 9443), `http://` otherwise.
2. Only services with an address get a tab. Sign in as usual: LabPanel remembers it.
3. **Settings (⌘,) › Services** to hide the ones you don't use or add your own; reorder tabs in the Map.

## ⌨️ Keyboard shortcuts

| Shortcut | Action |
|---|---|
| ⌘K | Quick switcher (can be changed in Settings › General) |
| ⇧⌘K | The Map (can be changed in Settings › General) |
| ⌘1 … ⌘9 | Go to tab 1 … 9 |
| ⌃⇥ / ⌃⇧⇥ | Switch between recent services |
| ⇧⌘W | Close the side-by-side view |
| ⌘W / ⌘M | Close the window (pages stay open) / minimize it |
| ⌘R / ⇧⌘R | Reload / reload without cache |
| ⇧⌘H | Back to the service's home page |
| ⌥⌘L | Fill login |
| ⌘[ / ⌘] | Back / forward |
| ⌘= / ⌘− / ⌘0 | Zoom in / out / actual size |
| ⌥⌘O | Open in default browser |
| ⇧⌘C | Copy page address |
| ⌘, | Settings |

## 🔐 Required permissions

| Permission | Why | When |
|---|---|---|
| **Local Network** | Reaching the services on your network. | On first launch: click **Allow**. If you clicked Don't Allow, turn it back on in **System Settings › Privacy & Security › Local Network**. |

## 🔒 Privacy

LabPanel collects nothing and sends nothing about you: no account, no analytics, no tracking. The only network requests are:

- the pages of your services, to the addresses you entered;
- the availability check (one `GET` per minute to each shown service, whose content isn't read);
- official icons and their list, from `cdn.jsdelivr.net` (Dashboard Icons), then kept in the app's cache;
- the update check (the latest release of this GitHub repository, each time the app opens, then every 24 hours) and the download of an update you accept.

Cookies and site data are stored by WebKit in your user Library, separately for each service. Passwords typed into pages are handled by the pages themselves; HTTP passwords are kept in memory for the session only. Logins you save for automatic sign-in are stored in your macOS keychain (“LabPanel – <service>” in Keychain Access), never in LabPanel's settings.

## 📥 Installation

1. Download `LabPanel-x.y.z.dmg` from the [latest release](https://github.com/Aervorn/MacOS_LabPanel/releases/latest).
2. Open it and drag **LabPanel** onto the **Applications** folder.
3. Launch LabPanel from your Applications folder.

> [!WARNING]
> **LabPanel isn't notarized by Apple.** It's signed with the author's own certificate, not with a paid Apple Developer account, so macOS blocks it the first time it's opened. This is expected; you only need to allow it once:
>
> 1. Open LabPanel: macOS says it can't verify it. Click **Done**.
> 2. Open **System Settings › Privacy & Security** and scroll down to the **Security** section.
> 3. Next to the message about LabPanel, click **Open Anyway**, then confirm with your password.
>
> If you prefer the Terminal: `xattr -dr com.apple.quarantine /Applications/LabPanel.app`
>
> You can check that the download is genuine by comparing its SHA-256 checksum (`shasum -a 256 LabPanel-x.y.z.dmg`) with the one given in the release notes.

## 🔄 Updating

LabPanel checks for a new version each time it opens, then every 24 hours (or when you choose **LabPanel › Check for Updates…**). The top bar shows the installed version, with a green dot when it's up to date; a red dot and **Update** followed by a number mean a new version is out: click to see its notes and install it. Nothing is installed without your consent. Updates are signed, and LabPanel refuses any file that wasn't signed by the author. Automatic checking can be turned off in **Settings › Updates**. Your services and sign-ins are kept.

Coming from 0.2.x: your current version offers 0.3.0 like any other update, and your services, sign-ins, saved logins and general settings are carried over.

## 📝 Changelog

### 0.3.5
- **Automatic sign-in**: a login is only given to its service's exact address (protocol, host and port). Until now, two services on the same machine could get each other's login. If a service is no longer filled in, check that its address in Settings is the one of its sign-in page.
- **Self-signed certificates**: LabPanel remembers a service's certificate on the first connection. If it changes, it shows both fingerprints and asks for your consent before accepting it.
- **Updates**: same behavior and messages as in the other apps, with a check each time the app opens, then every 24 hours, even with the window closed. Starting with the next update, LabPanel will come back to the front once it's installed.
- An update no longer loses an address or a login you haven't saved yet in Settings, or a download in progress: LabPanel tells you, and **Restart LabPanel** stays available.
- Messages now show at the bottom of the window, easier to read, including over the pages.
- A page that keeps crashing is no longer reloaded forever: after three tries in five minutes, an error is shown.
- The app is better protected: macOS prevents other programs from injecting code into it or reading its memory.

### 0.3.4
- **Version indicator** in the top bar: a green dot when LabPanel is up to date, a red dot and **Update** when a new version is available. Click it to check for updates or see the new version.
- New **update window** with the release notes, as in the other apps. It only opens when you ask for it.
- Download progress shows in the top bar, and the update stays available if the installation fails.
- With tabs set to **Names**, a tab no longer goes into the “+N” menu when there is room to show it.

### 0.3.3
- **Automatic sign-in** now only fills when signing in, for every service: a password asked for in their settings (for example the account of a Home Assistant integration) is left alone.
- **System** replaces “Automatic” for appearance and language, as in the other apps.
- New **Window** menu: ⌘W closes the window, including pop-ups like the Proxmox console, and ⌘M minimizes it.
- Saving a first login turns on **Fill**, and a change of mode applies without reloading the page.
- Deleting a saved login asks for confirmation.
- Error messages also show in Settings, go away after a few seconds and are translated.
- Deleting a service or restoring the default services works even if the keychain denies access.
- An update that was found stays available if the next check fails.
- Settings are saved more safely, a tab can no longer end up without a name, and links to a document created by the page open in a window.

### 0.3.2
- **Page zoom** now moves in 5% steps instead of 10%.
- **Settings** (⌘,) now opens on the General page; **Edit** on a tab still opens that service.
- Zigbee2MQTT no longer shows a horizontal scroll bar.

### 0.3.1
- The **Trust** button of a certificate error now turns on the option for that service, so the certificate stays accepted.

### 0.3.0
- LabPanel is rebuilt with Tauri (Rust, React, TypeScript), with a new design. Your services, sign-ins, saved logins and general settings are carried over.
- New **Map** (⇧⌘K): every service at a glance, drag to reorder.
- Two services **side by side** (⌥-click).
- ⌃⇥ now switches between recently used services.
- Redesigned Settings with an Updates page; the language applies right away.
- The delay before the dock hides can be set.
- In light mode, official icons use their regular logo.

### 0.2.3
- New, more sober app icon.
- Auto-fill only fills real sign-in forms: it no longer touches other forms of a site (e.g. registry settings or the user search field in Dockhand), and stops once you're signed in until the sign-in page comes back.

### 0.2.2
- Quick switcher shortcut can be changed in **Settings › General** (or turned off), so ⌘K can go to pages that use it, like Dockhand.
- Closing the main window now also closes Settings and About.

### 0.2.1
- New app icon.

### 0.2.0
- Two tab styles: capsule at the top (only the open tab shows its name, option to show them all) or floating dock at the bottom (magnification, auto-hide).
- Quick switcher (⌘K) for services and their common actions.
- Inactive tabs unloaded after a chosen delay or when memory runs low, per-service exemption (on for Proxmox).
- Official service icons (Dashboard Icons) with search, SF Symbols or custom images.
- Interface language picker in Settings.
- Automatic sign-in from the macOS keychain (fill, or fill and submit), with **Fill Login** (⌥⌘L).

### 0.1.0
- First version.
- Tabs in the title bar with service icons and colors, sliding highlight, compact mode, ⌘1…⌘9.
- Nine starting services (UniFi, DSM, Proxmox, Dockhand, AdGuard, NPM, NUT, Home Assistant, Zigbee2MQTT) and custom services.
- Pages kept alive, separate cookies per service, pop-up windows, downloads, file uploads, HTTP passwords.
- Self-signed certificates accepted per service, **Trust** button on certificate errors.
- Availability dot on each tab.
- English and French interface, light/dark/automatic appearance, app icon made for macOS 26, Sparkle updates.

## 🛠️ Building from source

Requirements: macOS 26 or later, Xcode 26 (or its command line tools), [Node.js](https://nodejs.org) 22 or later and [Rust](https://rustup.rs).

```bash
git clone https://github.com/Aervorn/MacOS_LabPanel.git
cd MacOS_LabPanel
npm install
npm run tauri dev
```

Tests: `npm test` and `cargo test -p labpanel-core`. No Apple developer account is needed.

```
src/                        interface (React, TypeScript, CSS)
src-tauri/                  the app: menus, settings, updates
src-tauri/src/web/          service pages (WebKit), dock, keychain, auto sign-in, dialogs
crates/labpanel-core/       UI-free logic (tested) and the English texts (en.json)
Design/                     app icon image, DMG background and the script that generates it
scripts/make-dmg.sh         builds the files of a release
scripts/test-transition.sh  tries the 0.2.3 → 0.3.0 update on your Mac
```

The previous Swift version (0.2.3) is archived in `swift/`, and under the `swift-final` tag.

Interface texts are written in French in the code; add their English translation to `crates/labpanel-core/src/en.json` (`npm test` fails if one is missing).

To build the published files, `scripts/make-dmg.sh` needs Xcode 26, [create-dmg](https://github.com/create-dmg/create-dmg) (`brew install create-dmg`), both Rust targets (`rustup target add aarch64-apple-darwin x86_64-apple-darwin`), a signing certificate whose name is set at the top of the script, and the Tauri update key.

## 🤝 Contributing & issues

Bug reports, ideas and pull requests are welcome!

- **Found a bug?** [Open an issue](https://github.com/Aervorn/MacOS_LabPanel/issues/new) with your macOS version, the service involved (and its version), what you did and what happened.
- **A page that doesn't work in LabPanel but works in Safari?** Say which one: it's often a pop-up, a download or a certificate case to handle.
- **A pull request?** Keep it focused on one change, make sure the tests pass (`npm test`, `cargo test -p labpanel-core`), and add the English translation of any new text.

## ⚠️ Disclaimer

LabPanel is provided **“as is”, without any warranty**. The author can't be held responsible for any data loss or other damage, including through actions taken in the interfaces it displays.

LabPanel isn't affiliated with Ubiquiti, Synology, Proxmox, AdGuard, Home Assistant, Zigbee2MQTT, Nginx Proxy Manager, Network UPS Tools, Dockhand or any other project whose interface it displays. Their names are used only to describe how the app works.

## 📄 License

LabPanel is released under the [MIT License](LICENSE).

LabPanel is built with [Tauri](https://tauri.app) (MIT / Apache 2.0) and [React](https://react.dev) (MIT). Service icons come from [Dashboard Icons](https://github.com/homarr-labs/dashboard-icons) (Apache 2.0); they're downloaded by the app, not shipped with it, and the logos belong to their owners.
