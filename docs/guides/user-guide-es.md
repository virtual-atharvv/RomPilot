# Guía de usuario de RomPilot (Español)

> [!IMPORTANT]
> **Aviso de pre-alfa (`0` flasheos físicos ejecutados):** las compilaciones de escritorio predeterminadas y `Nightly` mantienen todos los comandos de escritura, desbloqueo y flasheo del dispositivo **estrictamente deshabilitados (`real_flash_enabled: false` — «Escrituras deshabilitadas (seguro para Nightly)»). Puedes conectar tu teléfono de forma segura para un análisis Scout de solo lectura, instalar las `platform-tools` de Google, explorar las fuentes oficiales de ROM e inspeccionar archivos ROM locales con **Suelta y comprueba** sin modificar tu teléfono. Las claves de firma del registro de producción también están sin provisionar ahora mismo, así que las comprobaciones del paquete del registro fallan cerradas como `UnknownDevice` hasta que el propietario complete la ceremonia de claves sin conexión.

Esta guía te lleva desde la descarga de RomPilot hasta leer el análisis de tu dispositivo, el nivel de confianza de Suelta y comprueba y el veredicto de compatibilidad, y explica cómo solucionar problemas de USB/Wi-Fi y proteger tus datos.

---

## 1. Descargar RomPilot y verificar `SHA256SUMS`

1. Descarga el instalador para tu ordenador desde el repositorio oficial de GitHub:
   - Versiones etiquetadas: <https://github.com/virtual-atharvv/RomPilot/releases>
   - Prelanzamientos automatizados `Nightly` (escrituras deshabilitadas): <https://github.com/virtual-atharvv/RomPilot/releases/tag/nightly>
   - Descarga también el archivo `SHA256SUMS` desde la misma página de la versión.
2. **Verifica la suma de comprobación `SHA-256` antes de abrir el instalador:**
   - **Linux:**
     ```bash
     sha256sum -c SHA256SUMS --ignore-missing
     ```
   - **macOS:**
     ```bash
     shasum -a 256 -c SHA256SUMS --ignore-missing
     ```
   - **Windows (PowerShell):**
     ```powershell
     Get-FileHash .\RomPilot-nightly-windows-setup.exe -Algorithm SHA256
     ```
     Compara el hash de 64 caracteres impreso, carácter por carácter, con el nombre de archivo coincidente dentro de `SHA256SUMS` (si los hashes no coinciden, elimina el archivo y vuelve a descargarlo).
3. **Verificación más sólida opcional (procedencia de compilación de GitHub y firmas de lanzamiento):**
   ```bash
   gh attestation verify <downloaded-installer-filename> --owner virtual-atharvv
   ```
   Si `SHA256SUMS.sig` y `ROMPILOT-RELEASE-PUBKEY.pem` se publican en una versión etiquetada:
   ```bash
   openssl pkeyutl -verify -pubin -inkey ROMPILOT-RELEASE-PUBKEY.pem \
     -rawin -in SHA256SUMS -sigfile SHA256SUMS.sig
   ```
4. **Aviso de Windows SmartScreen / macOS Gatekeeper:**
   - Las compilaciones `Nightly` y preliminares sin firmar activan avisos de Windows SmartScreen (*«Windows protegió tu PC»*, *Editor desconocido*) o de macOS Gatekeeper. Incluso los certificados de Windows recién firmados muestran avisos de SmartScreen mientras se construye reputación. **Solo** continúa tras un aviso de SmartScreen después de confirmar que tu hash `SHA256SUMS` y la atestación de GitHub coinciden.
   - Las instrucciones paso a paso para cada sistema operativo (y qué *no* desactivar) están en [`install-notes-unsigned.md`](install-notes-unsigned.md).

---

## 2. Primera ejecución: aceptar la licencia de `platform-tools` y descargarlas

Los Términos del SDK de Android de Google (§3.4) prohíben que las apps de terceros incluyan binarios `adb` y `fastboot` dentro de sus propios instaladores. En su lugar, RomPilot obtiene el paquete oficial de Google de forma segura para ti en la primera ejecución:

1. Abre RomPilot y ve a **1. Conectar y escanear**.
2. En el banner **Google Android SDK Platform-Tools (r37.0.3)** en la parte superior:
   - Revisa los términos del Android SDK de Google (<https://developer.android.com/studio/terms>).
   - Marca la casilla que confirma que aceptas los términos de la licencia del Android SDK de Google.
   - Haz clic en **Descargar y verificar Google Platform-Tools (r37.0.3)**.
3. RomPilot descarga el .zip fijado `r37.0.3` por HTTPS directamente desde `dl.google.com`, verifica el tamaño exacto en bytes y el `SHA-256` antes de extraer, bloquea enlaces simbólicos y rutas transversales, y guarda `adb` y `fastboot` dentro de su directorio privado de datos de la app. Nunca ejecuta binarios `adb` del entorno de tu carpeta de trabajo actual.
4. Una vez completado, la insignia de estado cambia a **Platform-Tools (37.0.3): instaladas y verificadas**, y comienza la consulta automática de dispositivos cada 2 segundos.

---

## 3. Conectar tu teléfono (cable USB o Wi-Fi)

Elige el método de conexión que le venga bien a tu teléfono. **No necesitas Wi-Fi si tienes un cable USB de datos, y siempre necesitarás un cable USB más tarde para las acciones del gestor de arranque (`fastboot`).**

### Opción A: conectar con un cable USB (funciona en `< Android 11` y en Android 11+)

1. En tu teléfono, abre **Ajustes -> Acerca del teléfono** y toca **Número de compilación** 7 veces hasta que las opciones de desarrollador estén activadas.
2. Abre **Ajustes -> Sistema -> Opciones de desarrollador** (o **Ajustes adicionales -> Opciones de desarrollador** según la marca) y activa **Depuración USB**.
3. Conecta el teléfono directamente a un puerto USB de tu ordenador con un **cable USB de datos** (evita concentradores USB sin alimentación y cables de solo carga).
4. Desbloquea la pantalla de tu teléfono. Cuando aparezca el aviso **«¿Permitir depuración USB?»**, toca **Permitir**.
5. Si tu teléfono está conectado a la vez por USB y por Wi-Fi, RomPilot deduplica las dos entradas automáticamente y prefiere la conexión **USB**.

### Opción B: conectar por Wi-Fi (solo `Android 11+`)

> La depuración inalámbrica solo funciona dentro de Android arrancado y es estrictamente para análisis de solo lectura. El desbloqueo del gestor de arranque y el flasheo siempre ocurren fuera de Android mediante un **cable USB**.

1. Pon tu teléfono y tu ordenador en la misma red Wi-Fi (red doméstica/punto de acceso sin aislamiento AP/cliente).
2. En tu teléfono (`Android 11+`), abre **Opciones de desarrollador -> Depuración inalámbrica** y actívala.
3. Elige uno de los dos métodos de emparejamiento en RomPilot en **Opción 2: conectar por Wi-Fi (QR y código de emparejamiento en Android 11+)**:
   - **Emparejar por código QR:** haz clic en **Generar QR de emparejamiento**, toca **Emparejar dispositivo con código QR** en tu teléfono para escanearlo, y luego haz clic en **Buscar y emparejar teléfono por QR**.
   - **Emparejar con código de 6 dígitos:** toca **Emparejar dispositivo con código de emparejamiento** en tu teléfono, introduce la `IP:puerto` mostrada y el código de 6 dígitos en RomPilot (opcionalmente añade la `IP:puerto` principal de conexión de la depuración inalámbrica si falla la conexión automática mDNS) y haz clic en **Emparejar con código**.

### Opción C: alternativas sin cable / sin conexión

- **Android Scout en el dispositivo (`CanIFlash`):** instala `CanIFlash` (`apps/android-scout`), toca **Copiar informe** o **Compartir informe redactado**, y pega o carga la salida en **Opción 3: importar informe de Android Scout en el dispositivo (CanIFlash / JSON)** en RomPilot.
- **Volcado sin procesar de `getprop`:** pega la salida de `adb shell getprop` en **Opción 4: pegar volcado sin procesar de adb shell getprop**. RomPilot extrae localmente los campos de dispositivo permitidos y elimina números de serie, IMEI, MAC e ID de compilación.

> [!TIP]
> **Higiene de sesión:** cuando termines de escanear, desactiva la **depuración USB** y la **depuración inalámbrica** en las opciones de desarrollador de tu teléfono.

---

## 4. Ejecutar un análisis Scout de solo lectura

1. Mira **Consulta de dispositivos en vivo (cada 2 s)** en **1. Conectar y escanear**. Selecciona tu dispositivo conectado cuando su insignia muestre **Dispositivo** (listo).
2. Haz clic en **Escanear dispositivo seleccionado**.
   - RomPilot apunta solo a tu dispositivo elegido usando `-s` y ejecuta estrictamente consultas `getprop` / de batería de solo lectura. Nunca activa `adb tcpip`, nunca instala controladores ocultos y ejecuta **cero** comandos de escritura.
3. Sonda opcional del gestor de arranque: si arrancaste tu teléfono en modo gestor de arranque (`fastboot`) por USB, haz clic en **Inspeccionar gestor de arranque USB (solo lectura)** para leer el codename `product`, el estado `unlocked`, la ranura activa y el índice anti-restauración (`S2`, `S6`).
4. Revisa la tarjeta **Informe Scout redactado**:
   - Comprueba `Verificación de solo lectura: Sí`, **Codename**, **Modelo**, **SKU**, **Android / parche de seguridad**, **Gestor de arranque desbloqueado** y **Batería / ranuras A/B**.
   - ¿Necesitas ayuda en un foro o en un rastreador de incidencias? Haz clic en **Compartir informe redactado** para copiar o descargar un resumen Markdown con los números de serie del hardware, IMEI, direcciones IP de la LAN y rutas personales del SO eliminados automáticamente.

---

## 5. Buscar compilaciones oficiales e inspeccionar archivos con Suelta y comprueba (`L3` / `L2` / `L1` / `L0`)

### Explorar las fuentes oficiales de ROM (**2. Fuentes de ROM**)

1. Abre **2. Fuentes de ROM**. Tu codename escaneado se rellena automáticamente.
2. Haz clic en **Buscar fuentes oficiales de ROM** para consultar feeds HTTPS oficiales permitidos (LineageOS, crDroid, `/e/OS` y enlaces de GrapheneOS/CalyxOS de Pixel). Los feeds que fallan siempre se muestran limpiamente como `Unavailable` (nunca afirmando falsamente que «no existe ninguna ROM»).
3. **Compilaciones de Telegram:**
   - **Ruta A:** si descargaste una ROM en tu propia app de Telegram, suelta ese archivo local directamente en **3. Suelta y comprueba**. RomPilot nunca hace scraping de canales de Telegram (`t.me/s/`).
   - **Ruta B:** si un mantenedor proporciona un manifiesto `rompilot.json` firmado, verifícalo contra las claves de editor fijadas. Incluso cuando es válido, RomPilot muestra la insignia **`Firmado por <editor> — NO avalado como seguro`** (una firma del editor prueba el origen solo, no la seguridad en el dispositivo).

### Inspeccionar una ROM local, un .zip de fastboot, una recuperación o una imagen (**3. Suelta y comprueba**)

1. Abre **3. Suelta y comprueba**. Elige **Objetivo: teléfono escaneado** (recomendado después de escanear) u **Objetivo sin conexión (sin teléfono conectado)** para comprobar los metadatos contra un codename escrito manualmente.
2. Arrastra y suelta tu `.zip` o `.img` local en la zona de soltar, o introduce su ruta de archivo.
   - Opcional (necesario para alcanzar `L2`): pega la **URL HTTPS oficial de la fuente** y el **SHA-256 oficial esperado** (64 caracteres hex).
   - Opcional **Comprobación de coherencia del conjunto complementario/de recuperación**: expande esta sección si también planeas flashear GApps, firmware, kernel o imágenes de recuperación `.img`/`.zip` junto a la ROM. Ambos archivos deben superar la comprobación juntos (`Conjunto coherente`).
3. Haz clic en **Preparar e inspeccionar archivo local (solo lectura)**. RomPilot copia el archivo a una ubicación privada de preparación de solo lectura `0700`, calcula un `SHA-256` en una sola pasada, aplica los límites contra bombas .zip, rutas transversales y enlaces simbólicos, y asigna uno de cuatro niveles de confianza:

| Nivel de confianza | Significado | Elegibilidad de flasheo |
|---|---|---|
| **`L3 Verificado`** | Coincide con una entrada firmada del registro de RomPilot o una firma de proyecto fijada | **Vía guiada permitida** (una vez activadas las claves de producción y las puertas de hardware) |
| **`L2 Coincide con la fuente`** | El `SHA-256` exacto preparado coincide con un hash publicado por una fuente oficial HTTPS | **Vía guiada permitida** (con la fuente oficial mostrada) |
| **`L1 Encaja, origen desconocido`** | Los metadatos del dispositivo coinciden con tu teléfono, pero ninguna firma verificada ni hash oficial HTTPS avala los bytes (incluye compilaciones comunitarias/Telegram o .zip editados) | **Solo vía experta** — bloqueado en instalaciones guiadas; lleva una advertencia de privacidad de acceso total |
| **`L0 Rechazado`** | Codename/modelo incorrecto, complemento/recuperación incoherente, `.img` sin procesar sin hash L2/L3, bomba .zip, ruta transversal, enlace simbólico o archivo ilegible | **Nunca permitido — sin anulación** |

> [!WARNING]
> **Límite honesto de la inspección de archivos:** una comprobación de archivo puede mostrar que un archivo *dice* ser para tu teléfono y que coincide con un hash publicado. No puede probar que una ROM desconocida esté libre de malware.

---

## 6. Lee tu veredicto de compatibilidad (**4. Confianza y verificación**)

Abre **4. Confianza y verificación** para inspeccionar tu veredicto general del dispositivo y las herramientas locales de verificación:

| Veredicto | Qué significa | Qué hacer después |
|---|---|---|
| **`Supported`** | Existe una receta firmada y mantenida en el registro y el teléfono cumple los requisitos | Revisa los detalles de la receta (disponibles una vez completadas las claves de producción y la atestación en hardware) |
| **`NeedsPrerequisite`** | Desbloquear/flashear solo es posible tras un paso obligatorio (desbloqueo OEM, espera de aprobación del fabricante, actualización de firmware o carga >= 60 %) | Completa primero los pasos requeridos listados |
| **`UnlockBlocked`** | El fabricante del teléfono o la variante del operador bloquea el desbloqueo del gestor de arranque (p. ej., Samsung One UI 8+, Huawei/Honor/vivo/ASUS o SKU de operador bloqueados) | **Detente.** No intentes exploits ni flasheos forzados |
| **`NoVerifiedRom`** | El gestor de arranque puede ser desbloqueable, pero ninguna ROM verificada en el registro alcanza el listón de seguridad de RomPilot | **Detente** (o inspecciona las fuentes oficiales sin conexión mediante Suelta y comprueba sin flashear en compilaciones predeterminadas) |
| **`UnknownDevice`** | RomPilot no puede identificar el teléfono con certeza, o las claves fijadas de producción aún no están provisionadas | **Detente.** No se escribe nada |

También puedes ejecutar **Verificar SHA-256 local de ROM / restauración de stock** o exportar una **página pública de preparación por codename (`.md`)** redactada desde esta pestaña.

---

## 7. Solución de problemas de USB, Wi-Fi y controladores

### Cables USB de solo carga frente a cables USB de datos
- **Síntoma:** el teléfono se carga al conectarlo, la pantalla de bloqueo no muestra ningún aviso de depuración USB y `adb devices` no lista nada.
- **Solución:** muchos cables de carga incluidos solo conectan los hilos de alimentación (`5V` / `GND`) y omiten los hilos de datos (`D+` / `D-`). Cambia a un **cable USB de datos** verificado (o un cable de datos OEM), evita concentradores USB y puertos de extensión del panel frontal, y conéctate directamente a un puerto USB trasero/principal del PC. Revisa la cortina de notificaciones del teléfono y asegúrate de que el modo USB no esté bloqueado por un modo restringido por USB.

### Permisos USB en Linux (`no permissions` / `udev` y `plugdev`)
- **Síntoma:** RomPilot muestra **Se requiere permiso USB en Linux (`no permissions`)**.
- **Solución:** instala las reglas `udev` de Android para tu distribución, concede acceso al dispositivo a tu usuario normal y reinicia el servidor ADB. Ejecuta `adb` como tu usuario normal — nunca con `sudo` ni como `root`.
- **Debian / Ubuntu** (`android-sdk-platform-tools-common`, grupo `plugdev`):
  ```bash
  sudo apt install -y android-sdk-platform-tools-common
  sudo usermod -aG plugdev "$USER"
  # Cierra sesión y vuelve a iniciarla para que se aplique el nuevo grupo; luego ejecuta:
  adb kill-server && adb devices
  ```
- **Fedora 42+** (`android-tools`; `systemd-udev` incluye las reglas `udev` de Android usando ACL `uaccess`, por lo que no hace falta el grupo `plugdev` ni `adbusers` — permanece conectado en una sesión de escritorio local):
  ```bash
  sudo dnf install -y android-tools systemd-udev
  sudo udevadm control --reload-rules && sudo udevadm trigger
  adb kill-server && adb devices
  ```
- **Arch Linux** (`android-tools` + `android-udev`, grupo `adbusers`):
  ```bash
  sudo pacman -S --needed android-tools android-udev
  sudo usermod -aG adbusers "$USER"
  # Cierra sesión y vuelve a iniciarla para que se aplique el nuevo grupo; luego ejecuta:
  sudo udevadm control --reload-rules && sudo udevadm trigger
  adb kill-server && adb devices
  ```
- **openSUSE (Tumbleweed / Leap 16+)** (`android-tools` + `android-udev-rules`, grupo `adbusers`):
  ```bash
  sudo zypper install -y android-tools android-udev-rules
  sudo usermod -aG adbusers "$USER"
  # Cierra sesión y vuelve a iniciarla para que se aplique el nuevo grupo; luego ejecuta:
  sudo udevadm control --reload-rules && sudo udevadm trigger
  adb kill-server && adb devices
  ```
- **¿Sigues viendo `no permissions`?** Vuelve a conectar el teléfono después de recargar las reglas y acepta el aviso **Permitir depuración USB**. Confirma la pertenencia a tu grupo con `id` (`plugdev` en Debian/Ubuntu, `adbusers` en Arch/openSUSE; Fedora usa `uaccess` sin un grupo adicional).

### Controladores OEM USB y Fastboot en Windows
- **Síntoma:** no aparece nada en `ADB Devices` ni en **Inspeccionar gestor de arranque USB (solo lectura)** en Windows.
- **Por qué:** RomPilot **nunca** incluye, descarga ni instala silenciosamente controladores de núcleo o USB, y nunca te pide desactivar la exigencia de firma de controladores de Windows. Instala solo el **controlador oficial** del fabricante de tu teléfono; no uses paquetes de controladores reempaquetados de terceros ni sitios de controladores «todo en uno».
- **Solución — comprueba ambos modos USB en el Administrador de dispositivos:**
  1. Conecta el teléfono con un cable USB de datos verificado. Abre el **Administrador de dispositivos** (clic derecho en el botón **Inicio** → **Administrador de dispositivos**, o pulsa `Win+X` → **Administrador de dispositivos**) y expande **Dispositivo Android**, **Dispositivos portátiles** y **Otros dispositivos**.
  2. **Estado ADB (teléfono arrancado en Android, Opciones de desarrollador → Depuración USB activada y autorizada):** una conexión sana no tiene triángulo amarillo de advertencia y suele aparecer como **Android Composite ADB Interface** o **Android ADB Interface**. Haz clic derecho → **Propiedades** y confirma que el estado del dispositivo indica que funciona correctamente. Si en su lugar aparece como un dispositivo **Android** genérico en **Otros dispositivos** con un triángulo amarillo — o `ADB Devices` sigue vacío — instala el controlador oficial abajo indicado. Si `adb devices` dice `unauthorized`, consulta la sección siguiente.
  3. **Estado Bootloader / Fastboot (teléfono arrancado en modo Fastboot/gestor de arranque y conectado por USB):** una conexión sana suele aparecer como **Android Bootloader Interface** sin triángulo de advertencia. Si **Inspeccionar gestor de arranque USB (solo lectura)** sigue sin detectar el teléfono, busca en **Otros dispositivos** un dispositivo desconocido/Android con triángulo amarillo e instala el controlador oficial. Comprueba ambos estados porque Windows puede usar controladores distintos para ADB y Fastboot.
  4. Para instalar un controlador descargado, haz clic derecho en el dispositivo marcado → **Actualizar controlador** → **Examinar mi PC en busca de controladores** y selecciona la carpeta extraída del controlador oficial (o ejecuta el instalador del fabricante según sus instrucciones). Revisa también **Windows Update → Ver actualizaciones opcionales → Actualizaciones de controladores** después de conectar el teléfono. Vuelve a conectar el teléfono y confirma que el triángulo amarillo ha desaparecido.

**Fuentes oficiales de controladores por fabricante:**

| Marca | Fuente oficial | Notas |
|---|---|---|
| Google Pixel | [Google USB Driver](https://developer.android.com/studio/run/win-usb) | Descarga y descomprime el ZIP para usar **Examinar mi PC en busca de controladores**, o instala **Google USB Driver** desde el SDK Manager de Android Studio. En el Administrador de dispositivos, ADB suele mostrar **Android Composite ADB Interface** y Fastboot muestra **Android Bootloader Interface**. |
| Motorola | [Motorola USB Drivers / Device Manager](https://en-us.support.motorola.com/app/usb-drivers) | Descarga el controlador oficial de Motorola para Windows. Los nombres en el Administrador de dispositivos varían según la versión del controlador, pero tanto ADB como Fastboot deben aparecer sin triángulo amarillo (a menudo **Android Composite ADB Interface** o **Android Bootloader Interface**). |
| OnePlus | [OnePlus USB connection & driver support](https://www.oneplus.com/support/answer/detail/op630) | Con el teléfono en **Transferencia de archivos**, el instalador oficial del controlador OnePlus puede aparecer como una unidad de CD virtual en el Explorador de archivos. La página de soporte también enlaza las instrucciones manuales de controladores de OnePlus cuando están disponibles. |
| Xiaomi | [Xiaomi Boot Loader Lock FAQ](https://www.mi.com/global/support/faq/details/KA-07238) y [Mi Unlock tool](https://en.miui.com/unlock/) | Las preguntas frecuentes de Xiaomi indican abrir el módulo de controladores de la herramienta oficial Mi Unlock (menú superior derecho → **Drivers**) si Windows no detecta el teléfono. Instalar el controlador no requiere desbloquear el gestor de arranque; no lo desbloquees solo para un análisis de solo lectura. |
| Samsung | [Samsung Android USB Driver for Windows](https://developer.samsung.com/android-usb-driver) | Instala el controlador oficial de Samsung. ADB suele mostrar **Samsung Android ADB Interface** o **Android ADB Interface**. Los teléfonos Galaxy usan modo Download/Odin en lugar de Fastboot, y RomPilot no flashea mediante Odin ni modo Download. |

**Si el teléfono sigue sin aparecer:** vuelve a comprobar **Opciones de desarrollador → Depuración USB**, establece la notificación USB en **Transferencia de archivos**, prueba un puerto USB trasero/principal con un cable de datos verificado y evita concentradores. Vuelve a conectar tras instalar el controlador y reinicia `adb` si es necesario; no desactives la exigencia de firma de controladores ni instales paquetes de controladores desconocidos.

### `unauthorized` o `authorizing`
- **Síntoma:** el dispositivo aparece con la insignia `unauthorized` o `authorizing`.
- **Solución:** desbloquea la pantalla del teléfono y toca **Permitir** en *«¿Permitir depuración USB?»*. Si no aparece ningún aviso, abre **Opciones de desarrollador**, desactiva y vuelve a activar la **depuración USB**, toca **Revocar autorizaciones de depuración USB**, vuelve a conectar el cable y acepta el nuevo aviso.

### `offline`
- **Síntoma:** el dispositivo aparece como `offline`.
- **Solución:**
  - **USB:** desconecta y vuelve a conectar el cable, prueba otro puerto, o desactiva y vuelve a activar la **depuración USB**.
  - **Wi-Fi:** confirma que tu teléfono y tu PC están en el mismo SSID Wi-Fi (sin aislamiento AP), desactiva y vuelve a activar la **depuración inalámbrica**, y empareja de nuevo si cambió el puerto dinámico.

### `< Android 11` (solo USB) frente a `Android 11+` (USB e inalámbrico)
- **Los teléfonos con Android 10 o anterior (`< Android 11`)** no incluyen el menú integrado de depuración inalámbrica de Android con QR / código de 6 dígitos. Usa la **Opción A (cable USB)** en teléfonos `< Android 11`.
- **Los teléfonos con Android 11 o más reciente (`Android 11+`)** admiten tanto el **cable USB (`UsbAdb`)** como la **conexión Wi-Fi (`WirelessAdb`)** para análisis Scout de solo lectura, y siguen requiriendo un **cable USB** para cualquier operación de gestor de arranque/fastboot.

### `recovery` o `sideload`
- Si tu teléfono ya está arrancado en Recovery o ADB Sideload, RomPilot muestra `recovery` / `sideload` solo como indicador de estado y no intenta un análisis de propiedades de Android arrancado.

---

## 8. Advertencias críticas de borrado de datos y copia de seguridad

> [!CAUTION]
> **Qué borra TODOS los datos de tu teléfono:**
> - **Desbloquear el gestor de arranque** (`fastboot flashing unlock` / `fastboot oem unlock`) **borra cada byte de los datos de usuario** del dispositivo como requisito de seguridad del hardware.
> - **Restaurar el firmware de fábrica** o **realizar un restablecimiento de fábrica** también **borra todos los datos de usuario**.
> - **Efectos secundarios del gestor de arranque desbloqueado:** algunas apps de banca, pagos (UPI / Google Wallet), identificación gubernamental y streaming DRM se niegan a funcionar con el gestor de arranque desbloqueado. Comprueba las apps críticas antes de desbloquear.
> - **Nunca vuelvas a bloquear el gestor de arranque** con software personalizado o dañado instalado (`S7`), ya que volver a bloquearlo puede dañar permanentemente el teléfono.

### Qué respalda RomPilot frente a qué NO respalda

| Alcance | ¿Incluido? | Detalles exactos |
|---|---|---|
| **Archivos multimedia y de almacenamiento compartido** | **Sí** (copia Vault planificada: `crates/vault`) | Solo `/sdcard/DCIM`, `/sdcard/Pictures`, `/sdcard/Documents` y `/sdcard/Download` |
| **Apps de Android instaladas y datos de apps** | **NO** | Las apps, los guardados locales de juegos, los chats sin conexión y las bases de datos de apps **NO** se respaldan |
| **Ajustes del sistema y emparejamientos Wi-Fi / Bluetooth** | **NO** | Las preferencias del dispositivo, los ajustes de la pantalla de bloqueo y las redes guardadas **NO** se respaldan |
| **Cuentas con sesión iniciada** | **NO** | Google, perfiles de trabajo e inicios de sesión de terceros **NO** se respaldan |
| **Secretos del almacén de claves de hardware y 2FA** | **NO** | Las semillas de autenticación, las claves de acceso, las vinculaciones bancarias y las claves con respaldo de hardware **NO** se respaldan — ¡exporta/transfiere tus códigos 2FA antes de desbloquear! |

### Estado de escrituras deshabilitadas en compilaciones predeterminadas y `Nightly`

- Cada compilación de lanzamiento predeterminada y cada compilación automatizada `Nightly` se compila con `default = []` (`real_flash_enabled: false`), mostrando **Escrituras del dispositivo: Escrituras deshabilitadas (seguro para Nightly)**.
- **Cero (`0`)** escrituras pueden enviarse a tu teléfono desde compilaciones predeterminadas o `Nightly`, y **`0` teléfonos físicos han sido flasheados** con RomPilot hasta ahora. Los flujos de flasheo (`Paso 5`) están aislados estrictamente tras compilaciones de prueba optativas `--features test-flash` en espera de pruebas en hardware y de las puertas de firma del propietario/externas.
