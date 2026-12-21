# Manual de administración de Compàs

Versión 3

## 1. Antes de empezar

Este manual es para el administrador/a de Compàs: la persona que lo pone en marcha, lo configura, gestiona las cuentas, las copias de seguridad y la protección de datos y lo actualiza. Para la gestión diaria (personas, socios, escuela, economía, junta…), ver el **Manual de usuario**. Para instalarlo, la **Guía de instalación**.

> ⚠ **Aviso de responsabilidad.** Compàs es software libre y se distribuye tal cual, sin ninguna garantía (licencia AGPL-3.0). El autor no se hace responsable de la pérdida de datos ni de ningún otro daño, directo o indirecto, que pueda derivarse del uso del programa, de un error, de una actualización o de una configuración incorrecta. Cada entidad es responsable de sus datos y de hacer copias de seguridad periódicas en un lugar externo (USB o nube).

### La primera vez

La primera vez que se abre Compàs sale la pantalla de bienvenida. Hay cuatro caminos:

**A. Ya usabas Compàs 2 en este ordenador.** Compàs encuentra los datos de la versión anterior y lo dice arriba del todo. Pulsa **Continúa con mis datos**: los datos y el logotipo se copian a la versión nueva y la carpeta de la versión anterior no se toca. Entra con el mismo usuario y contraseña de siempre.

![Compàs encuentra los datos de la versión anterior](imatges/es/02-dades-anteriors.webp)

**B. Los datos están en otro ordenador.** En el otro ordenador, haz una copia de seguridad (**Guardar una copia en…**) y llévala en un USB. En la pantalla de bienvenida, abajo, **Ya uso Compàs en otro equipo → Abrir una copia…** y elige el archivo `.db`.

**C. Empezar de cero.**

1. Escribe el **nombre de la entidad**.
2. Elige el **tipo de entidad**: sociedad musical, club deportivo, colla, muixeranga, colla castellera, asociación cultural, AMPA, falla, gaiata, hoguera, comparsa, peña, federación u **otra asociación**, si la vuestra no es ninguna de estas (tiene los apartados básicos y activáis los que necesitéis). Compàs adapta los nombres (socios, falleros y falleras, deportistas, equipos…), los apartados que activa, el mes en que empieza el ejercicio y las categorías de edad. Todo se puede cambiar después.
3. Elige el **idioma** (arriba a la derecha).
4. Crea el **usuario administrador** y la contraseña (al menos 8 caracteres).
5. Lee el **aviso de responsabilidad** y marca que lo aceptas.
6. Pulsa **Empezar**.

![Bienvenida y configuración inicial](imatges/es/01-configuracio-inicial.webp)

A continuación, Compàs muestra el **código de recuperación**. Sirve para poner una contraseña nueva si el administrador/a la olvida, y **solo se muestra esta vez**. Apúntalo en papel y guárdalo con los papeles de la entidad, no en el ordenador. Después pulsa **Lo he apuntado**.

En el inicio tienes los **Primeros pasos**: lo que conviene hacer para dejar Compàs a punto. Cada paso se marca solo cuando está hecho.

**D. Solo quieres probarlo.** En **¿Quieres probarlo antes?**, elige una sociedad musical, un club deportivo o una falla. Compàs se abre con una entidad inventada, llena de socios, recibos, actividades y clases, y entra solo. Arriba del todo siempre sale un aviso que lo recuerda. Si sales, para volver a entrar el usuario es **admin** y la contraseña **contrasenya1**. Cuando acabes, pulsa **Bórralos y empieza con tu entidad**: se borran los datos de ejemplo y sus copias, y vuelves a la pantalla de bienvenida.

## 2. Configuración de la entidad

**Listas y opciones → Configuración** (solo el administrador/a).

![Configuración](imatges/es/46-configuracio.webp)

### Datos y logotipo

Rellena el nombre, el CIF, la dirección, la población, el teléfono, el correo y la web. Salen en los recibos, los certificados, los contratos y los boletines. En **Logotipo de la entidad**, **Elegir una imagen…** (PNG, JPG o WEBP, hasta 3 MB). Pulsa **Guardar**.

### Tipo de entidad y ejercicio

Se puede cambiar el **tipo de entidad**: cambian los nombres de las pantallas. Si marcas **Activa también los apartados y el mes de inicio propios de este tipo**, se activan los apartados del tipo nuevo y se desactivan los que no le hacen falta. Los datos no se tocan nunca.

El **mes en que empieza el ejercicio** decide cómo se cuentan los ejercicios: enero para el año natural («2026»), septiembre para una temporada deportiva o un curso («2026-2027»), abril para el ejercicio fallero o julio para el foguerer. Compàs lo usa para los periodos de las cuotas, la temporada de las licencias, los cargos de fiesta y las categorías de edad.

El **idioma por defecto** es el de la entidad; cada usuario puede elegir el suyo.

### Módulos

Cada entidad elige los apartados que usa: escuela, agrupaciones, repertorio, instrumentos, uniformes, cuotas y recibos, lotería, libro de caja, subvenciones, junta, actividades, documentos, comunicados, licencias, cargos de fiesta, entidades federadas… Un módulo desactivado desaparece del menú, del inicio, de los listados y de las fichas, pero **no se borra ningún dato**: si se vuelve a activar, todo está como estaba. Personas, socios, listados, importación y administración siempre están activos.

### Modo básico

Para una entidad pequeña, o mientras empezáis, marca **Usar el modo básico**. El menú solo muestra lo que se hace cada día y se ocultan las remesas al banco, los mandatos SEPA, el presupuesto, cuadrar con el banco, la importación desde Excel, la protección de datos avanzada y la configuración de cobros y de subvenciones. Es para toda la entidad. No se borra nada y se puede desactivar cuando se quiera.

### Certificados y hojas de consentimiento

Pon quién firma los certificados (normalmente el secretario/a), el cargo y, si queréis el visto bueno, el presidente/a. Si se deja vacío, se toma de la junta directiva. Están también las **condiciones del contrato de cesión** de instrumentos o material.

Abajo del todo, **Sistema** muestra la versión, la **carpeta de datos** y el tamaño de la base de datos.

## 3. Datos del banco y descuentos

**Listas y opciones → Datos bancarios y recibos** (solo el administrador/a):

- **Datos bancarios de la entidad:** el NIF y el IBAN donde se cobran los recibos. Los da el banco cuando se contrata el servicio de adeudos directos SEPA («remesas» o «cuaderno 19»). Compàs calcula el **identificador de acreedor**: comprueba que es el mismo que te ha dado el banco. Si el banco rechaza el archivo, prueba el otro **formato**.
- **Descuentos de la escuela:** un porcentaje para quien es socio y otro para cada hermano a partir del segundo. Se aplican a las clases, no a la matrícula. En la ficha del alumno se puede poner, además, un descuento propio y quién paga.
- **Texto al pie de los recibos**, si la entidad quiere poner uno.

## 4. Copias de seguridad

Todos los datos están en un solo archivo. Compàs hace copias:

| Cuándo | Tipo |
|---|---|
| La primera vez que se abre cada día | Automática |
| Al cerrar Compàs, si ha habido cambios | Al cerrar |
| Cuando pulsas **Hacer una copia ahora** | Manual |
| Justo antes de restaurar una copia | Antes de restaurar |
| Justo antes de importar datos o de traer los de otro equipo | Antes de importar |
| Justo antes de anonimizar personas | Antes de anonimizar |

**Listas y opciones → Copias de seguridad**:

![Copias de seguridad](imatges/es/48-copies.webp)

### Cuántas copias se guardan

Compàs guarda **todas** las copias automáticas de los últimos 7 días, **una por semana** de las últimas 5 semanas y **una por mes** hasta el límite que elijas en **Cuánto tiempo se guardan las copias automáticas** (1 año si no se cambia): unas veinte copias. Las manuales y las de «antes de…» no se borran solas. La misma rotación se hace en la carpeta externa.

### La carpeta externa (muy importante)

Si el ordenador se estropea o lo roban, las copias que hay dentro se pierden con él. Hay que guardarlas también fuera:

1. Conecta un **disco o lápiz USB**, o usa una carpeta **sincronizada con la nube** (OneDrive, Google Drive, Nextcloud…).
2. En **Carpeta externa**, pulsa **Elegir una carpeta…** y elígela (o crea una, por ejemplo `Copias Compàs`).
3. Pulsa **Guardar**.

A partir de ahora, cada copia se guarda también allí. Si no está disponible (el USB no está conectado) o hace más de 7 días que no se guarda nada, el inicio lo avisa.

### Copias externas cifradas

Si la carpeta externa es un USB o la nube, conviene cifrarlas: si se pierde el USB, nadie podrá abrir los datos sin la contraseña.

1. Marca **Cifra con contraseña las copias de la carpeta externa**.
2. Escribe una contraseña (al menos 8 caracteres) dos veces y pulsa **Guardar**.

Las copias de la carpeta externa terminan en `.xifrat`; las del ordenador no se cifran.

> **Apunta la contraseña en papel** junto con el código de recuperación. Si se olvida, las copias cifradas no se pueden abrir.

### Guardar, restaurar y eliminar

- **Guardar una copia en…** guarda la copia que elijas donde quieras (para pasar los datos a otro ordenador, por ejemplo).
- **Restaurar** (en cada copia de la lista) sustituye todos los datos actuales por los de la copia. Antes, Compàs guarda una copia de lo que había, así que siempre se puede volver atrás. Después hay que volver a entrar.
- **Restaurar desde un archivo…** abre una copia guardada fuera (un `.db` o un `.xifrat` del USB; si está cifrada, pide la contraseña).
- **Eliminar** borra una copia.

> Las copias contienen datos personales, también de menores. Guárdalas en un lugar seguro.

## 5. Usuarios y contraseñas

### Cuentas

**Listas y opciones → Usuarios** (solo el administrador/a). Crea una cuenta por persona con **Nuevo usuario**: el nombre (de 3 a 40 caracteres sin tildes: letras, números, punto, guion y guion bajo), la contraseña, el **rol** y, si quieres, el idioma.

![Usuarios](imatges/es/47-usuaris.webp)

| Rol | Qué puede hacer |
|---|---|
| **Administrador/a** | Todo, también la configuración, las cuentas, restaurar copias y la protección de datos. |
| **Usuario/a** | La gestión de cada día: personas, socios, escuela, economía, junta, listados, importación y hacer copias. |
| **Consultor/a** | Solo consultar personas, socios, escuela, agrupaciones e instrumentos. No ve economía, IBAN ni importes, ni puede exportar, imprimir documentos ni hacer copias. |

Abre una cuenta para cambiarle el rol, ponerle una **contraseña nueva** si la ha olvidado, desactivarla (desmarca **Activo**) o eliminarla. Siempre debe quedar al menos un administrador activo.

Cada persona puede cambiar su contraseña y su idioma en **Mi cuenta** (su nombre de usuario, al final del menú).

### Si el administrador/a olvida la contraseña

1. En la pantalla de entrada, pulsa **He olvidado la contraseña**.
2. Escribe tu **usuario**, el **código de recuperación** que guardaste y la **contraseña nueva** dos veces.
3. Pulsa **Cambia la contraseña**. Entrarás directamente.
4. Compàs muestra un **código de recuperación nuevo**, porque el anterior ya no vale. Apúntalo en lugar del antiguo.

**Si no encuentras el código**, pulsa **No tengo el código**:

1. Abre la carpeta de datos de Compàs (la pantalla muestra la ruta).
2. Crea en ella un archivo vacío llamado `recupera-acces` (en Windows: botón derecho → **Nuevo → Documento de texto**, y cámbiale el nombre).
3. Vuelve a Compàs y pulsa **Ya lo he creado**. Ya no pedirá el código.

El archivo solo vale una hora y se borra solo al usarlo. Es seguro porque solo lo puede crear quien ya tiene acceso al ordenador.

### Código de recuperación

Si has perdido el código o crees que alguien lo ha visto, en **Usuarios → Genera un código nuevo**. El anterior deja de valer.

### Registro de actividad

Compàs apunta quién ha creado, modificado, eliminado, impreso o exportado cada cosa, las entradas (también las fallidas) y las recuperaciones del acceso. El registro está dentro de la base de datos y, por tanto, en las copias de seguridad.

## 6. Protección de datos

**Listas y opciones → Protección de datos** (solo el administrador/a).

![Protección de datos](imatges/es/49-proteccio.webp)

### Derecho de acceso y de portabilidad

Si una persona pide qué datos suyos guardáis, abre su ficha y pulsa **Exporta sus datos (Excel)**. Se hace un archivo con sus datos personales y una hoja por cada cosa que depende de ella (socio, recibos, matrículas, domiciliaciones, cesiones…). Podéis dárselo tal cual.

### Anonimizar a las personas que ya no tienen relación

Los datos personales no deben guardarse más tiempo del necesario. Esta pantalla muestra a las personas que:

- no tienen nada activo: no son socias, alumnas, profesoras ni miembros de una agrupación, no tienen ningún instrumento cedido, ningún cargo, ninguna licencia ni ningún recibo por cobrar, y no son tutoras ni pagadoras de un alumno de alta;
- y hace más de unos años (**Años sin relación**, 6 por defecto) que no tienen ninguna relación con la entidad: ni alta, ni baja, ni recibo, ni inscripción, ni ninguna otra fecha.

Marca las que quieras y pulsa **Anonimiza las elegidas**. Antes, Compàs hace una copia de seguridad. A cada persona:

- se le quita el nombre (pasa a llamarse «Persona anonimizada #número»), los apellidos, el documento, los contactos, la dirección y la fecha de nacimiento;
- se vacía la cuenta del banco de sus domiciliaciones y las observaciones;
- se borran sus documentos (consentimientos, contratos…);
- se quedan, sin nombre, los recibos, las entregas de lotería y los movimientos, porque la contabilidad debe guardarse.

No se puede deshacer, solo volviendo a la copia de seguridad.

> Seis años es el tiempo que deben conservarse la contabilidad y los justificantes. Si tenéis dudas sobre cuánto tiempo debéis guardar los datos, consultadlo con la federación o con un asesor.

### Registro de actividades de tratamiento

**Documentos → Registro de actividades de tratamiento (RGPD)** hace el documento que exige la normativa, con los datos reales de la entidad y los apartados que tiene activados.

## 7. Actualizar Compàs

1. Mira en la [página de versiones](https://github.com/jossanmar9/compas/releases/latest) si hay una nueva (la versión que tienes sale en **Configuración → Sistema**). Compàs no se conecta a Internet ni lo comprueba solo.
2. Descarga el paquete de tu sistema e instálalo encima, sin desinstalar el anterior. Los datos y la configuración se conservan.
3. Abre Compàs. Si la versión nueva necesita preparar la base de datos, lo hace sola.

Qué trae cada versión está en el [registro de cambios](https://github.com/jossanmar9/compas/blob/main/CHANGELOG.md).

### Desde Compàs 2

Compàs 3 es un programa nuevo, con otra carpeta de datos. Instálalo y, la primera vez, pulsa **Continúa con mis datos** (ver el capítulo 1). Cuando hayas comprobado que todo está bien, puedes desinstalar la versión 2; su carpeta de datos no se borra.

## 8. Preguntas frecuentes

**El administrador/a ha olvidado la contraseña.** **He olvidado la contraseña**, en la pantalla de entrada, con el código de recuperación o con el archivo `recupera-acces` (capítulo 5).

**¿Compàs envía nuestros datos a algún sitio?** No. No se conecta nunca a Internet. Todo se queda en el ordenador y, si la configuráis, en la carpeta externa de copias. Lo explica la [declaración de privacidad](../PRIVACITAT.md#privacidad-de-compàs).

**¿Cómo paso Compàs a otro ordenador?** En el ordenador viejo, **Guardar una copia en…** (a un USB). En el ordenador nuevo, instala Compàs y, en la pantalla de bienvenida, **Abrir una copia…**. Si ya estaba configurado, **Restaurar desde un archivo…**.

**¿Dónde están los datos?** En `compas.db`, en la carpeta de datos del usuario: `%APPDATA%\Compas` en Windows, `~/.local/share/compas` en Linux y `~/Library/Application Support/Compas` en macOS. La ruta exacta sale en **Configuración → Sistema**.

**¿Podemos usar Compàs dos personas a la vez?** Compàs trabaja en un ordenador. Cada persona puede tener su cuenta en ese ordenador, pero no se puede abrir el mismo archivo desde dos ordenadores a la vez.
