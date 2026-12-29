<div align="center">

<img src="docs/imagens/sidespan.png" width="96" height="96" alt="Sidespan icon">

<h1>Sidespan</h1>

<p><b>Your Android phone or tablet as a second monitor for Windows, over the USB cable.</b></p>

<p>
<a href="https://github.com/ryuudevoper/Sidespan/actions/workflows/ci.yml"><img alt="build" src="https://img.shields.io/github/actions/workflow/status/ryuudevoper/Sidespan/ci.yml?branch=main&label=build&logo=github&style=flat-square"></a>
<a href="LICENSE"><img alt="MIT" src="https://img.shields.io/badge/license-MIT-1f6feb?style=flat-square"></a>
<img alt="Windows 10 / 11" src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-555b66?style=flat-square">
<a href="#linux"><img alt="Linux with Wayland" src="https://img.shields.io/badge/Linux-Wayland-555b66?logo=linux&logoColor=white&style=flat-square"></a>
<img alt="Android 9+" src="https://img.shields.io/badge/Android-9%2B-3ddc84?logo=android&logoColor=white&style=flat-square">
<img alt="Rust" src="https://img.shields.io/badge/Rust-2024-b7410e?logo=rust&logoColor=white&style=flat-square">
<img alt="Kotlin" src="https://img.shields.io/badge/Kotlin-7f52ff?logo=kotlin&logoColor=white&style=flat-square">
<a href="https://github.com/ryuudevoper/Sidespan/releases/latest"><img alt="version" src="https://img.shields.io/github/v/release/ryuudevoper/Sidespan?label=version&color=d97706&style=flat-square"></a>
</p>

<p>
<a href="https://github.com/ryuudevoper/Sidespan/releases/latest"><b>Download</b></a>
&nbsp;·&nbsp;
<a href="#how-to-use">How to use</a>
&nbsp;·&nbsp;
<a href="#faq">FAQ</a>
&nbsp;·&nbsp;
<a href="#build">Build</a>
</p>

<p><a href="README.md">Português</a> &nbsp;|&nbsp; <b>English</b> &nbsp;|&nbsp; <a href="README.es.md">Español</a></p>

<br>
<img src="docs/imagens/sidespan-demo-en.gif" width="860" alt="Animation showing Sidespan: the phone is plugged in, becomes a second monitor and receives a window dragged from the PC">

<p><sub>If Sidespan helped you, leave a star: that is how more people find the project.</sub></p>

</div>

---

Sidespan creates a real monitor in Windows and shows it on your phone. Drag windows over, keep a chat, a video or a dashboard open on the side, and use your fingers as touch. Everything goes through the cable, so Wi-Fi quality does not matter.

You only deal with the PC program: it finds the device, sends what is missing, and opens and closes the screen on the phone. The phone just asks whether it is allowed.

Open source (MIT), no account, no ads and no data collection. In English, Portuguese and Spanish.

<table>
<tr>
<td width="50%"><img src="docs/imagens/encontrado-en.png" alt="Device found, with the Use as monitor button"></td>
<td width="50%"><img src="docs/imagens/depuracao-en.png" alt="Step by step to turn on USB debugging"></td>
</tr>
<tr>
<td colspan="2" align="center"><img src="docs/imagens/uso-en.png" width="70%" alt="Sidespan in use with a Galaxy M52 to the right of the monitor"></td>
</tr>
</table>

## What it does

| Feature | How it works |
|---|---|
| **A real monitor** | Windows sees a second display. Place it to the left, right, above or below. |
| **Up to 120 Hz** | 30, 60 or 120 frames per second, depending on the device screen. |
| **Native resolution** | Pixel-for-pixel image, no black bars and sharp text. 1080p and 720p are also available. |
| **Touch** | Your fingers become touch in Windows: tap, scroll, hold and pinch. |
| **Portrait or landscape** | Portrait works well for chats, code and documents. |
| **Connects on its own** | After the first time, just plug in the cable with Sidespan open. |
| **Light on games** | Compression runs on the graphics card's video circuit, separate from the one that draws the game. |
| **A still screen costs little** | With no motion, almost nothing is sent. |
| **Adapts to the cable** | If the cable cannot keep up, the bitrate drops on its own to stay responsive. |

Measured on a Galaxy M52 with a Radeon RX 7600, at 1920 x 1080 and 120 Hz: about 9 ms from capture on the PC to the image being ready on the phone, not counting the screen itself. Other devices will differ.

## What you need

- Windows 10 (21H2) or 11, 64-bit, with an AMD, NVIDIA or Intel graphics card that encodes H.264 or H.265.
- A phone or tablet with Android 9 or newer.
- A USB cable that carries data. Some charger cables only charge.
- [Parsec Virtual Display Driver](https://github.com/nomi-san/parsec-vdd#picking-a-driver) 0.45, which creates the virtual display. It is free, made by Parsec, and not bundled with Sidespan. If it is missing, the program tells you and shows where to get it.
- **On Linux:** a Wayland session with KDE Plasma 6.7 or newer, or GNOME 46 or newer (the desktop portal creates the virtual monitor, delivers the capture and receives touch input), the system `adb` (`android-tools` on Arch) and the FFmpeg libraries. X11 and wlroots compositors are not supported yet.

## Install

On the [Releases](https://github.com/ryuudevoper/Sidespan/releases/latest) page:

| File | For |
|---|---|
| `Sidespan-x.y.z-setup.exe` | Installer with a Start menu shortcut and Windows uninstall. |
| `Sidespan-x.y.z-win-x64.zip` | Portable: extract the folder and open `Sidespan.exe`. |

Use `SHA256SUMS.txt` to check that the file you downloaded is the one that was published.

The executable is not digitally signed yet, so SmartScreen may show "Windows protected your PC". Click "More info" and "Run anyway", or build it yourself.

## How to use

1. Turn on **USB debugging** on the phone, only once. Sidespan shows the path using your brand's menu names.
2. Plug in the cable and allow the computer on the phone.
3. On the PC, click **Use as monitor**.
4. On the phone, tap **Allow**. Tick "Always allow this computer" to skip the question next time.

To open the menu on the phone while in use, swipe from the edge and tap back.

The first time, the **Enable** button with your device's resolution asks for administrator permission. It is only used to register that resolution in the virtual display driver.

## FAQ

**The phone does not show up.** Most of the time it is the cable. Try another one, ideally one that copies files between the phone and the PC.

**Everything is too small.** In Settings > System > Display, select the second display and increase the scale.

**Netflix and similar services show a black image.** Their copy protection blocks screen capture. Use the phone's own app.

**Is there sound on the phone?** No, sound stays on the PC.

**Does it work over Wi-Fi or with an iPhone?** No. Sidespan is made for Android over the cable.

**What does it leave on the phone?** A component under 100 KB, with no icon and no permissions. The **Remove from phone** button deletes it.

## Security and privacy

- Nothing leaves the cable: Sidespan opens no network ports and never connects to the internet.
- The phone asks before becoming a monitor, and only accepts connections that arrive through USB debugging.
- Settings and the list of devices already used stay on the PC, in `%APPDATA%\Sidespan`.
- USB debugging gives authorized computers access to the phone. Allow only your own, and turn it off when you are not using it.

## Build

You need [Rust](https://rustup.rs) and the Android SDK (which provides `adb.exe`), with `ANDROID_HOME` pointing to it.

```powershell
git clone https://github.com/ryuudevoper/Sidespan.git
cd Sidespan
.\montar.ps1
```

The result is in `pronto\Sidespan`. To build the phone component as well, use `.\montar.ps1 -Android` (needs JDK 21).

```
pc/           Windows program, in Rust
  src/captura.rs        virtual display capture
  src/codificador.rs    H.265 and H.264 encoding on the graphics card
  src/transmissao.rs    pacing, cable adaptation and recovery
  src/gerente.rs        device detection and connection
android/      phone component, in Kotlin, no libraries
instalador/   installer script (Inno Setup)
```

### Linux

You need Rust, `adb` (platform-tools) and the PipeWire and FFmpeg development libraries (on Arch: `pipewire libpipewire ffmpeg pkgconf clang`).

```bash
git clone https://github.com/ryuudevoper/Sidespan.git
cd Sidespan
./montar-linux.sh
./pronto/Sidespan-linux-x64/instalar.sh
```

`instalar.sh` installs the binary as `~/.local/bin/sidespan`, plus the icon and the app-menu entry. The package is also written to `pronto/Sidespan-linux-x64.tar.gz`. On Linux the virtual monitor's position is chosen by the desktop's display manager, and the "Portrait" setting switches between landscape and portrait. Touch goes through the desktop portal; on KDE it acts as a pointer (click, drag, and two-finger scroll). For now, the portal asks for permission on every connection and when you change the orientation.

## Contributing

Bugs and ideas are welcome in the [issues](https://github.com/ryuudevoper/Sidespan/issues), in English, Portuguese or Spanish. Reports from other phones and graphics cards help a lot. Before opening a pull request, read [CONTRIBUTING.md](CONTRIBUTING.md). For security issues, follow [SECURITY.md](SECURITY.md).

## Credits

- [Parsec Virtual Display Driver](https://github.com/nomi-san/parsec-vdd): virtual display driver and documentation on how to use it.
- [egui](https://github.com/emilk/egui) (MIT or Apache 2.0): interface.
- [windows-rs](https://github.com/microsoft/windows-rs) (MIT or Apache 2.0): access to Windows functions.
- [Phosphor Icons](https://phosphoricons.com) (MIT): icons.
- [Android Debug Bridge](https://developer.android.com/tools/adb): communication over the cable.
- [Murilo Mota](https://github.com/omurilomota): Linux support.

## License

MIT. See [LICENSE](LICENSE). Created by RyuuDev, distributed by [Nyxz](https://nyxz.vip/en/). Component licenses are in [LICENCAS.txt](LICENCAS.txt).

## Contributors

<!-- contribuidores:inicio -->
<a href="https://github.com/ryuudevoper"><img src="https://avatars.githubusercontent.com/u/89826548?s=96" width="48" height="48" alt="ryuudevoper" title="ryuudevoper"></a>
<a href="https://github.com/omurilomota"><img src="https://avatars.githubusercontent.com/u/193726647?s=96" width="48" height="48" alt="omurilomota" title="omurilomota"></a>
<!-- contribuidores:fim -->
