<div align="center">
<img src="packaging/linux/iphone-master.svg" width="112" alt="">

# iPhone Master

**Tu iPhone, entero, desde Linux. Por cable y sin jailbreak.**

Pantalla en directo con ratón y teclado, AirDrop, iCloud, archivos, copias, restauración
y las herramientas que Apple reserva a Xcode, en una sola app nativa.

Rust · Qt 6 · MIT
</div>

![Resumen del iPhone](docs/resumen.png)

## Qué hace

| Sección | |
|---|---|
| **Resumen** | Batería real (salud, ciclos, capacidad), almacenamiento y un informe con miles de datos del iPhone, con buscador y exportación a JSON. Modo recuperación, DFU, reinstalar iOS y restaurar de fábrica. |
| **Pantalla** | Vídeo HEVC en directo por USB. El ratón es el dedo y el teclado escribe en el iPhone. Capturas PNG, grabación MP4, giro y pantalla completa. |
| **AirDrop** | Envía y recibe con cualquier iPhone, iPad o Mac cercano. |
| **Aplicaciones** | Firma e instala archivos `.ipa` con tu propia cuenta de Apple. |
| **Archivos** | Fotos, descargas y documentos de las apps: subir, guardar, crear carpetas y borrar. |
| **Copias** | Copias de seguridad locales. |
| **Cuenta Apple** | Fotos de iCloud, iCloud Drive, almacenamiento y tus dispositivos en un mapa, con su batería. Puedes hacerlos sonar. |
| **Consola** | El registro interno de iOS en directo, guardado en un `.log`. |

### Extra

| | |
|---|---|
| **Todas las apps** | También las ocultas del sistema. Ábrelas, borra las tuyas y activa JIT. |
| **Procesos** | Todo lo que se está ejecutando, y cerrarlo. |
| **Pantalla de inicio** | Mueve iconos, guarda la distribución y recupérala. |
| **Apple Intelligence** | Habla con el modelo que funciona dentro del iPhone. |
| **Portapapeles compartido** | Copia en uno y pega en el otro, texto e imágenes. |
| **Ubicación simulada** | Elige en el mapa dónde cree estar el iPhone. |
| **Ajustes ocultos** | Liquid Glass, bordes de depuración, filtros de color y tamaño del texto. |
| **Mala red y calor** | Simula 2G, pérdidas de red o un iPhone caliente. |
| **Monitor en vivo** | CPU, memoria, FPS y energía de cada proceso. |
| **Vigilante de red** | Con qué servidores habla cada app. Solo direcciones y nombres, nunca el contenido. |
| **Informes de fallos** | Qué se ha cerrado solo, cuándo y por qué. |

## Límites

Sin jailbreak manda iOS. Esto es lo que **no** se puede hacer:

- Borrar las apps del sistema, ni abrir las que no tienen pantalla propia.
- Activar JIT en cualquier app: iOS solo lo permite en las firmadas para desarrollo (una cuenta gratuita vale).
  [LiveContainer](https://github.com/LiveContainer/LiveContainer) con JIT puede ejecutar otras `.ipa` dentro de él.
- Saltarse los límites de una cuenta gratuita de Apple: 3 apps a la vez, 10 identificadores nuevos
  por semana y firmas que caducan a los 7 días.

Probado solo en Arch Linux (Wayland) con un iPhone 17 Pro e iOS 27. La interfaz está en español.

## Instalar

En Arch Linux:

```sh
sudo pacman -S --needed rustup clang cmake qt6-base qt6-declarative qt6-svg usbmuxd \
    gst-plugins-base gst-plugins-good gst-plugins-bad gst-libav gst-plugin-qml6
rustup default stable
```

```sh
git clone https://github.com/macorredor270/iphone-master.git
cd iphone-master
cargo build --release
./packaging/linux/install.sh
```

El último paso copia la app a `~/.local/bin` y la añade al menú (rofi, wofi, GNOME, KDE…).
`./packaging/linux/install.sh remove` la quita.

Conecta el iPhone, desbloquéalo y pulsa **Confiar**. Para la pantalla y casi todo **Extra** hace
falta el modo desarrollador: **Extra › Preparar iPhone** te guía.

### Opcional

| Para | Hace falta |
|---|---|
| Instalar `.ipa` | [xtool](https://github.com/xtool-org/xtool), con la sesión iniciada |
| AirDrop | [owly](https://github.com/t4t5/owly): `cd packaging/owly && makepkg -si` |
| AirDrop sin perder el Wi-Fi | NetworkManager con iwd, `iw` y `sudo packaging/iwd/install.sh` |
| Restaurar iOS | `idevicerestore` e `irecovery` |
| Portapapeles compartido | `wl-clipboard` |
| Decodificar el vídeo en la GPU | NVIDIA usa `nvh265dec`; con otras, GStreamer elige el decodificador |

`packaging/iwd/install.sh` cambia la configuración Wi-Fi del sistema. Si la conexión no vuelve en 30
segundos se deshace solo, y `sudo packaging/iwd/install.sh remove` lo quita.

### Apple Intelligence

Apple solo deja usar su modelo a una app que esté dentro del iPhone. `companion/` es esa app: escucha
solo dentro del teléfono y el PC llega a ella por el cable. Se instala desde **Extra › Apple
Intelligence**, firmada con xtool o a través de LiveContainer. Para compilarla tú:

```sh
cd companion
xtool dev build --ipa -c release
cp xtool/Companion.ipa ../crates/app/assets/companion.ipa
```

## Privacidad

No hay servidores propios, telemetría ni anuncios. La app solo se conecta a:

| Servidor | Cuándo |
|---|---|
| `idmsa.apple.com`, `*.icloud.com` | Si inicias sesión en Cuenta Apple |
| `tile.openstreetmap.org` | Al ver un mapa |
| `raw.githubusercontent.com` | Al pulsar el botón que descarga la imagen de desarrollador |

Los programas opcionales (xtool, idevicerestore) se conectan por su cuenta a Apple.

La contraseña de Apple no se guarda ni se envía: se comprueba con SRP-6a. La sesión queda en
`~/.local/share/iphone-master/icloud-session.json`, legible solo por tu usuario.

El informe del iPhone, los registros y las copias contienen datos personales. Revísalos antes de
compartirlos.

## Cómo está hecho

| Carpeta | |
|---|---|
| `crates/app` | Interfaz QML, puente con Rust y vídeo con GStreamer |
| `crates/ios-core` | Todo lo que va por USB: pantalla, control, archivos, copias, recuperación y `lab/` (Extra) |
| `crates/ios-icloud` | Inicio de sesión, fotos, Drive y dispositivos |
| `crates/ios-airdrop` | AirDrop sobre owly y elección del canal Wi-Fi |
| `crates/ios-sideload` | Firma e instalación con xtool |
| `companion` | App de iOS en Swift |
| `packaging` | Menú de aplicaciones, owly e iwd |

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Gracias a

[idevice](https://github.com/jkcoxson/idevice), [cxx-qt](https://github.com/KDAB/cxx-qt),
[GStreamer](https://gstreamer.freedesktop.org), [xtool](https://github.com/xtool-org/xtool),
[owly](https://github.com/t4t5/owly), [libimobiledevice](https://libimobiledevice.org),
[DeveloperDiskImage](https://github.com/doronz88/DeveloperDiskImage) y
[OpenStreetMap](https://www.openstreetmap.org/copyright) (© sus colaboradores).

## Licencia

[MIT](LICENSE). Proyecto independiente, sin relación con Apple. iPhone, AirDrop, iCloud y Apple
Intelligence son marcas de Apple Inc. Úsalo solo con dispositivos tuyos.
