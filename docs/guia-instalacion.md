# Guía de instalación de Compàs

Versión 3

Compàs es un programa de escritorio: se instala en un ordenador y los datos se quedan en ese ordenador. No hace falta Internet, ni servidor, ni instalar nada más.

## Requisitos

- **Windows 10 u 11.**
- **Linux de 64 bits** con un escritorio: Ubuntu 22.04 o posterior, Debian 12, Linux Mint 21, Fedora 38 o similares.
- **macOS 11 (Big Sur) o posterior**, en Mac con Intel o Apple Silicon.
- **Android 7 o posterior**, en un móvil o una tableta.
- Unos 30 MB de disco para el programa, más lo que ocupen los datos y las copias.

## Descargar Compàs

Descarga la [última versión](https://github.com/jossanmar9/compas/releases/latest). Elige el archivo de tu sistema:

| Sistema | Archivo |
|---|---|
| Windows | `Compas-X.Y.Z-windows.exe` |
| Debian, Ubuntu, Linux Mint… | `compas_X.Y.Z_amd64.deb` |
| Fedora, openSUSE… | `compas-X.Y.Z.x86_64.rpm` |
| Cualquier Linux, sin instalar | `Compas-X.Y.Z-linux-x86_64.AppImage` |
| macOS | `Compas-X.Y.Z-macos.dmg` |
| Android | `Compas-X.Y.Z-android-arm64.apk` (la mayoría de móviles) o `Compas-X.Y.Z-android.apk` (cualquiera, también los viejos) |

## Windows

1. Abre `Compas-X.Y.Z-windows.exe`.
2. Sigue los pasos. No pide permisos de administrador: se instala para el usuario y crea el acceso en el menú Inicio y en el escritorio.
3. Abre **Compàs**.

### Si Windows avisa

Compàs todavía no está firmado digitalmente, así que la primera vez **Windows SmartScreen** puede decir «Windows protegió su PC». Pulsa **Más información** y después **Ejecutar de todas formas**. Solo lo pide la primera vez.

En algunos ordenadores con Windows 11 el **Control inteligente de aplicaciones** puede bloquear programas no firmados sin dejar abrirlos. Si te pasa, en **Configuración → Privacidad y seguridad → Seguridad de Windows → Control de aplicaciones y navegador → Configuración de Control inteligente de aplicaciones** puedes ponerlo en **Desactivado**. Hazlo solo si confías en el programa: el código de Compàs es público y los paquetes se hacen automáticamente en GitHub a partir de ese código.

La ventana de Compàs usa el componente **WebView2**, que ya traen Windows 10 y 11. Si en un ordenador antiguo no está, el instalador lo descarga (hace falta Internet solo esa vez).

## Linux

### Debian, Ubuntu, Linux Mint y similares (.deb)

Haz doble clic en el archivo `.deb` e instálalo con el instalador de programas, o en un terminal:

```
sudo apt install ./compas_X.Y.Z_amd64.deb
```

Compàs sale en el menú de aplicaciones.

### Fedora, openSUSE y similares (.rpm)

```
sudo dnf install ./compas-X.Y.Z.x86_64.rpm
```

### Cualquier Linux, sin instalar (AppImage)

1. Haz el archivo ejecutable: botón derecho → **Propiedades → Permisos → Permitir ejecutar el archivo como un programa**, o en un terminal `chmod +x Compas-X.Y.Z-linux-x86_64.AppImage`.
2. Ábrelo con doble clic.

La AppImage necesita las bibliotecas WebKitGTK 4.1 y GTK 3, que traen la mayoría de escritorios modernos.

## macOS

1. Abre `Compas-X.Y.Z-macos.dmg`.
2. Arrastra **Compàs** a la carpeta **Aplicaciones**.
3. La primera vez, como no está firmado, macOS puede decir que no lo puede abrir. Haz **clic derecho** (o Control + clic) sobre Compàs en Aplicaciones y elige **Abrir**; después, **Abrir** otra vez. Si aún no te deja, ve a **Ajustes del Sistema → Privacidad y seguridad** y, abajo, pulsa **Abrir igualmente** al lado de Compàs.

## Android

1. En el móvil o la tableta, descarga `Compas-X.Y.Z-android-arm64.apk` de la página de versiones y ábrelo. Si el móvil dice que la aplicación no es compatible (pasa con algunos muy viejos), descarga `Compas-X.Y.Z-android.apk`, que va en todos.
2. Android pedirá permiso para instalar aplicaciones desde el navegador o desde la aplicación de archivos: pulsa **Ajustes**, activa **Permitir de esta fuente** y vuelve atrás.
3. Pulsa **Instalar**. Si Google Play Protect dice que no conoce la aplicación, pulsa **Más detalles → Instalar de todas formas**: Compàs no está en Google Play.

En el móvil, Compàs es el mismo programa, con el menú en el botón **Menú** de arriba. Algunas cosas cambian:

- **Las copias de seguridad** se guardan dentro de la app y no hay carpeta externa. De vez en cuando, ve a **Listas y opciones → Copias de seguridad → Guardar una copia en…** y guárdala en Drive, en el ordenador o donde quieras. Si se pierde el móvil, es la única manera de recuperar los datos.
- **Imprimir** abre el servicio de impresión de Android, que también permite **guardar en PDF**.
- **Los documentos** de la entidad se guardan donde elijas, en lugar de abrirse directamente.
- **Los archivos** (una copia, un Excel para importar, un extracto del banco) se eligen con el selector de Android: pueden estar en el móvil, en Drive o en otros sitios.

Para pasar los datos del ordenador al móvil (o al revés), haz una copia con **Guardar una copia en…** y, en el otro, ábrela con **Abrir una copia…** la primera vez o con **Restaurar desde un archivo…**. No uséis los dos a la vez: cada uno tiene sus datos.

## La primera vez

Al abrir Compàs por primera vez puedes:

- **Continuar con los datos de Compàs 2**, si estaba en este ordenador: Compàs los encuentra y lo dice arriba del todo. Pulsa **Continúa con mis datos**.
- **Abrir una copia** de otro ordenador (un archivo `.db`): **Ya uso Compàs en otro equipo → Abrir una copia…**.
- **Empezar de cero**: el nombre de la entidad, el tipo, el idioma y el usuario administrador.

Lo explica con detalle el **Manual de administración**.

## Dónde se guardan los datos

Todos los datos están en un solo archivo, `compas.db`, en la carpeta de datos del usuario:

| Sistema | Carpeta |
|---|---|
| Windows | `%APPDATA%\Compas` |
| Linux | `~/.local/share/compas` |
| macOS | `~/Library/Application Support/Compas` |
| Android | Dentro de la app (solo se llega con las copias de seguridad) |

Hasta la versión 3.1.1, los datos estaban en una carpeta con el nombre interno del programa (`io.github.jossanmar9.compas`). Al abrir la 3.1.2 o posterior, se mueven solos a la carpeta nueva.

Al lado están el logotipo y la carpeta `copies` con las copias de seguridad automáticas. La ruta exacta sale en **Listas y opciones → Configuración → Sistema**.

Para usar otra carpeta (por ejemplo, en un disco distinto), se puede poner la variable de entorno `COMPAS_DADES` con la carpeta antes de abrir Compàs.

## Actualizar

Descarga la versión nueva e instálala encima, sin desinstalar la anterior. Los datos se conservan.

## Desinstalar

- **Windows:** Configuración → Aplicaciones → Compàs → Desinstalar.
- **Linux:** `sudo apt remove compas` o `sudo dnf remove compas`; la AppImage, borra el archivo.
- **macOS:** arrastra Compàs de Aplicaciones a la papelera.
- **Android:** mantén pulsado el icono → **Desinstalar**. En Android, **los datos se borran con la app**: haz antes una copia de seguridad.

Al desinstalar en el ordenador, **la carpeta de datos no se borra**. Si quieres borrar también los datos, haz antes una copia de seguridad y borra la carpeta a mano.

## Desde Compàs 2

Compàs 3 no necesita PHP ni el lanzador de la versión 2, y guarda los datos en otra carpeta. Instálalo, ábrelo y pulsa **Continúa con mis datos**: los datos y el logotipo se copian y la versión 2 no se toca. Cuando hayas comprobado que todo está bien, puedes desinstalar la versión 2 (su carpeta de datos, `data` dentro de la carpeta del programa, no se borra).

Las dos versiones usan la misma base de datos, pero cada una su copia: lo que hagas en una no se ve en la otra.

## Solución de problemas

**La ventana se queda en blanco (Linux).** Prueba a abrir Compàs desde un terminal con `WEBKIT_DISABLE_COMPOSITING_MODE=1 compas`. Pasa en algunas tarjetas gráficas y máquinas virtuales.

**No se puede abrir porque dice que la base de datos está ocupada.** Compàs ya está abierto (quizá en otra sesión del ordenador). Ciérralo y vuelve a probar.

**He perdido el ordenador.** Instala Compàs en otro y abre la última copia de la carpeta externa (el USB o la nube). Si estaba cifrada, te pedirá la contraseña.

## Para desarrollar

Para compilar Compàs a partir del código, ver la [guía de contribución](../CONTRIBUTING.md) y la [arquitectura](arquitectura.es.md).
