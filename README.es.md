<div align="center">

<img src="docs/imagens/sidespan.png" width="96" height="96" alt="Icono de Sidespan">

<h1>Sidespan</h1>

<p><b>Tu móvil o tableta Android como segundo monitor de Windows, por el cable USB.</b></p>

<p>
<a href="https://github.com/ryuudevoper/Sidespan/actions/workflows/ci.yml"><img alt="compilación" src="https://img.shields.io/github/actions/workflow/status/ryuudevoper/Sidespan/ci.yml?branch=main&label=compilaci%C3%B3n&logo=github&style=flat-square"></a>
<a href="LICENSE"><img alt="MIT" src="https://img.shields.io/badge/licencia-MIT-1f6feb?style=flat-square"></a>
<img alt="Windows 10 / 11" src="https://img.shields.io/badge/plataforma-Windows%2010%20%7C%2011-555b66?style=flat-square">
<a href="#linux"><img alt="Linux con Wayland" src="https://img.shields.io/badge/Linux-Wayland-555b66?logo=linux&logoColor=white&style=flat-square"></a>
<img alt="Android 9+" src="https://img.shields.io/badge/Android-9%2B-3ddc84?logo=android&logoColor=white&style=flat-square">
<img alt="Rust" src="https://img.shields.io/badge/Rust-2024-b7410e?logo=rust&logoColor=white&style=flat-square">
<img alt="Kotlin" src="https://img.shields.io/badge/Kotlin-7f52ff?logo=kotlin&logoColor=white&style=flat-square">
<a href="https://github.com/ryuudevoper/Sidespan/releases/latest"><img alt="versión" src="https://img.shields.io/github/v/release/ryuudevoper/Sidespan?label=versi%C3%B3n&color=d97706&style=flat-square"></a>
</p>

<p>
<a href="https://github.com/ryuudevoper/Sidespan/releases/latest"><b>Descargar</b></a>
&nbsp;·&nbsp;
<a href="#cómo-se-usa">Cómo se usa</a>
&nbsp;·&nbsp;
<a href="#dudas-frecuentes">Dudas</a>
&nbsp;·&nbsp;
<a href="#compilar">Compilar</a>
</p>

<p><a href="README.md">Português</a> &nbsp;|&nbsp; <a href="README.en.md">English</a> &nbsp;|&nbsp; <b>Español</b></p>

<br>
<img src="docs/imagens/sidespan-demo-es.gif" width="860" alt="Animación que muestra Sidespan: el móvil se conecta por cable, se vuelve segundo monitor y recibe una ventana arrastrada desde el PC">

<p><sub>Si Sidespan te ayudó, deja una estrella en el repositorio: así lo encuentra más gente.</sub></p>

</div>

---

Sidespan crea un monitor real en Windows y lo muestra en el móvil. Puedes arrastrar ventanas, dejar un chat, un vídeo o un panel abierto al lado y usar los dedos como toque. Todo va por el cable, así que la calidad del Wi-Fi no importa.

Solo usas el programa del PC: encuentra el dispositivo, envía lo que falta y abre y cierra la pantalla en el móvil. En el móvil solo aparece la pregunta de si lo permites.

Código abierto (MIT), sin cuenta, sin anuncios y sin recopilar datos. En español, portugués e inglés.

<table>
<tr>
<td width="50%"><img src="docs/imagens/encontrado-es.png" alt="Dispositivo encontrado, con el botón para usarlo como monitor"></td>
<td width="50%"><img src="docs/imagens/depuracao-es.png" alt="Pasos para activar la Depuración USB"></td>
</tr>
<tr>
<td colspan="2" align="center"><img src="docs/imagens/uso-es.png" width="70%" alt="Sidespan en uso con un Galaxy M52 a la derecha del monitor"></td>
</tr>
</table>

## Qué hace

| Función | Cómo funciona |
|---|---|
| **Un monitor real** | Windows ve una segunda pantalla. Colócala a la izquierda, a la derecha, arriba o abajo. |
| **Hasta 120 Hz** | 30, 60 o 120 fotogramas por segundo, según la pantalla del dispositivo. |
| **Resolución nativa** | Imagen punto a punto, sin franjas negras y con texto nítido. También en 1080p y 720p. |
| **Toque** | Los dedos funcionan como toque en Windows: tocar, desplazar, mantener y pellizcar. |
| **Vertical u horizontal** | En vertical va bien para chats, código y documentos. |
| **Se conecta solo** | Después de la primera vez, basta con conectar el cable con Sidespan abierto. |
| **Ligero para juegos** | La compresión usa el circuito de vídeo de la tarjeta, separado del que dibuja el juego. |
| **La pantalla quieta no pesa** | Sin movimiento, casi no se envía nada. |
| **Se adapta al cable** | Si el cable no da abasto, la tasa baja sola para mantener la respuesta rápida. |

Medido en un Galaxy M52 con una Radeon RX 7600, a 1920 x 1080 y 120 Hz: unos 9 ms entre la captura en el PC y la imagen lista en el móvil, sin contar la propia pantalla. En otros dispositivos el número cambia.

## Qué necesitas

- Windows 10 (21H2) u 11 de 64 bits, con tarjeta gráfica AMD, NVIDIA o Intel que comprima H.264 o H.265.
- Móvil o tableta con Android 9 o posterior.
- Un cable USB que transmita datos. Algunos cables de cargador solo cargan.
- [Parsec Virtual Display Driver](https://github.com/nomi-san/parsec-vdd#picking-a-driver) 0.45, que crea la pantalla virtual. Es gratuito, de Parsec, y no viene con Sidespan. Si falta, el programa avisa y muestra dónde descargarlo.
- **En Linux:** una sesión Wayland con KDE Plasma 6.7 o posterior, o GNOME 46 o posterior (el portal del escritorio crea la pantalla virtual, entrega la captura y recibe el toque), el `adb` del sistema (`android-tools` en Arch) y las bibliotecas de FFmpeg. X11 y los compositores wlroots todavía no son compatibles.

## Instalar

En la página [Releases](https://github.com/ryuudevoper/Sidespan/releases/latest):

| Archivo | Para quién |
|---|---|
| `Sidespan-x.y.z-setup.exe` | Instalador con acceso directo en Inicio y desinstalación desde Windows. |
| `Sidespan-x.y.z-win-x64.zip` | Portátil: extrae la carpeta y abre `Sidespan.exe`. |

`SHA256SUMS.txt` sirve para comprobar que el archivo descargado es el mismo que se publicó.

Como el ejecutable aún no tiene firma digital, SmartScreen puede mostrar "Windows protegió su PC". Haz clic en "Más información" y en "Ejecutar de todas formas", o compílalo tú mismo.

## Cómo se usa

1. Activa la **Depuración USB** en el móvil, una sola vez. Sidespan muestra la ruta con los nombres de los menús de tu marca.
2. Conecta el cable y autoriza el ordenador en el móvil.
3. En el PC, haz clic en **Usar como monitor**.
4. En el móvil, toca **Permitir**. Marca "Permitir siempre este ordenador" para que no vuelva a preguntar.

Para abrir el menú en el móvil durante el uso, desliza desde el borde y toca atrás.

La primera vez, el botón **Activar** con la resolución de tu dispositivo pide permiso de administrador. Solo sirve para registrar esa resolución en el controlador de la pantalla virtual.

## Dudas frecuentes

**El móvil no aparece.** Casi siempre es el cable. Prueba otro, mejor si es uno que copia archivos entre el móvil y el PC.

**Todo se ve pequeño.** En Configuración > Sistema > Pantalla, selecciona la segunda pantalla y aumenta la escala.

**Netflix y otros servicios se ven en negro.** Su protección contra copia impide capturar la pantalla. Usa la app del propio móvil.

**¿Sale sonido en el móvil?** No, el sonido sigue en el PC.

**¿Funciona por Wi-Fi o con iPhone?** No. Sidespan está hecho para Android por cable.

**¿Qué deja en el móvil?** Un componente de menos de 100 KB, sin icono y sin permisos. El botón **Quitar del móvil** lo borra.

## Seguridad y privacidad

- Nada sale del cable: Sidespan no abre puertos de red ni se conecta a internet.
- El móvil pregunta antes de convertirse en monitor y solo acepta conexiones que llegan por la Depuración USB.
- Los ajustes y la lista de dispositivos ya usados quedan solo en el PC, en `%APPDATA%\Sidespan`.
- La Depuración USB da acceso al móvil a los ordenadores autorizados. Autoriza solo los tuyos y desactívala cuando no la uses.

## Compilar

Necesitas [Rust](https://rustup.rs) y el Android SDK (de ahí sale `adb.exe`), con `ANDROID_HOME` apuntando a él.

```powershell
git clone https://github.com/ryuudevoper/Sidespan.git
cd Sidespan
.\montar.ps1
```

El resultado queda en `pronto\Sidespan`. Para compilar también el componente del móvil, usa `.\montar.ps1 -Android` (necesita JDK 21).

### Linux

Necesitas Rust, `adb` (platform-tools) y las bibliotecas de desarrollo de PipeWire y FFmpeg (en Arch: `pipewire libpipewire ffmpeg pkgconf clang`).

```bash
git clone https://github.com/ryuudevoper/Sidespan.git
cd Sidespan
./montar-linux.sh
./pronto/Sidespan-linux-x64/instalar.sh
```

`instalar.sh` instala el programa en `~/.local/bin/sidespan`, junto con el icono y el acceso en el menú de aplicaciones. El paquete también queda en `pronto/Sidespan-linux-x64.tar.gz`. En Linux la posición de la pantalla virtual la elige el gestor de pantallas del escritorio, y el ajuste "Vertical" alterna entre horizontal y vertical. El toque va por el portal del escritorio; en KDE actúa como puntero (clic, arrastrar y desplazar con dos dedos). Por ahora, el portal pide permiso en cada conexión y cuando cambias la orientación.

## Contribuir

Los errores y las ideas son bienvenidos en las [issues](https://github.com/ryuudevoper/Sidespan/issues). Los informes de otros móviles y tarjetas gráficas ayudan mucho. Antes de abrir un pull request, lee [CONTRIBUTING.md](CONTRIBUTING.md). Para fallos de seguridad, sigue [SECURITY.md](SECURITY.md).

## Créditos

- [Parsec Virtual Display Driver](https://github.com/nomi-san/parsec-vdd): controlador de la pantalla virtual y documentación de uso.
- [egui](https://github.com/emilk/egui) (MIT o Apache 2.0): interfaz.
- [windows-rs](https://github.com/microsoft/windows-rs) (MIT o Apache 2.0): acceso a las funciones de Windows.
- [Phosphor Icons](https://phosphoricons.com) (MIT): iconos.
- [Android Debug Bridge](https://developer.android.com/tools/adb): comunicación por el cable.
- [Murilo Mota](https://github.com/omurilomota): compatibilidad con Linux.

## Licencia

MIT. Consulta [LICENSE](LICENSE). Creado por RyuuDev, distribuido por [Nyxz](https://nyxz.vip/es/). Las licencias de los componentes están en [LICENCAS.txt](LICENCAS.txt).

## Colaboradores

<!-- contribuidores:inicio -->
<a href="https://github.com/ryuudevoper"><img src="https://avatars.githubusercontent.com/u/89826548?s=96" width="48" height="48" alt="ryuudevoper" title="ryuudevoper"></a>
<a href="https://github.com/omurilomota"><img src="https://avatars.githubusercontent.com/u/193726647?s=96" width="48" height="48" alt="omurilomota" title="omurilomota"></a>
<!-- contribuidores:fim -->
