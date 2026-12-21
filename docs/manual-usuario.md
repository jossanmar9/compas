# Manual de usuario de Compàs

Versión 3

## 1. Antes de empezar

Compàs es el programa de gestión de la entidad: personas, socios, cuotas y recibos, remesas y archivos del banco, libro de caja y presupuesto, lotería, subvenciones, actividades, junta y actas, documentos, comunicados y copias de seguridad y, según el tipo de entidad, la escuela, las agrupaciones o los equipos, el repertorio, los instrumentos y uniformes, las licencias, los cargos de fiesta o las entidades federadas. Funciona en un ordenador con **Windows, Linux o macOS**, sin Internet.

Hay tres roles de cuenta:

| Qué se puede hacer | Administrador/a | Usuario/a | Consultor/a |
|---|:---:|:---:|:---:|
| Personas, socios, escuela, agrupaciones y material | ✔ | ✔ | Consulta parcial |
| Actividades, licencias, cargos de fiesta y entidades federadas | ✔ | ✔ | — |
| Cuotas, recibos, remesas, banco, caja, presupuesto, lotería y subvenciones | ✔ | ✔ | — |
| Junta, actas, documentos y comunicados | ✔ | ✔ | — |
| Listados, certificados, exportación e importación | ✔ | ✔ | — |
| Hacer copias de seguridad | ✔ | ✔ | — |
| Cambiar la propia contraseña y el idioma | ✔ | ✔ | ✔ |
| Configuración, módulos, datos del banco y descuentos | ✔ | — | — |
| Cuentas, restaurar copias, carpeta externa, cifrado y protección de datos | ✔ | — | — |

Este manual es para las personas que llevan la gestión diaria. La configuración inicial, las cuentas, las copias, la protección de datos y las actualizaciones están en el **Manual de administración**.

> En algunas capturas, el botón o la zona que hay que usar aparece **marcado en naranja**.

> ⚠ **Aviso de responsabilidad.** Compàs es software libre y se distribuye tal cual, sin ninguna garantía (licencia AGPL-3.0). El autor no se hace responsable de la pérdida de datos ni de ningún otro daño que pueda derivarse del uso del programa. Cada entidad es responsable de sus datos y de hacer copias de seguridad en un lugar externo.

### Abrir y cerrar Compàs

1. Abre **Compàs** desde el menú Inicio (Windows), el menú de aplicaciones (Linux) o la carpeta Aplicaciones (macOS).
2. Se abre la ventana de Compàs. No hace falta Internet ni ningún navegador.
3. Para terminar, **cierra la ventana**. Si ha habido cambios, Compàs hace una copia de seguridad antes de cerrarse.

### Entrar

Escribe tu usuario y la contraseña y pulsa **Entrar**. Abajo puedes elegir el idioma.

![Pantalla de entrada](imatges/es/02-entrada.webp)

Si olvidas la contraseña, el administrador/a te puede poner una nueva. Si quien la ha olvidado es el administrador/a, pulsa **He olvidado la contraseña** y usa el código de recuperación (ver el Manual de administración).

### La primera vez

La primera vez que se abre Compàs, el administrador/a crea la entidad y su cuenta, o trae los datos de la versión anterior o de otro ordenador. Lo explica el **Manual de administración**.

Si antes de decidiros lo queréis probar, en la primera pantalla está **¿Quieres probarlo antes?**: abre Compàs con una entidad inventada (una sociedad musical, un club o una falla) para tocar lo que quieras. Cuando acabes, el botón **Bórralos y empieza con tu entidad** lo borra todo y vuelve a la primera pantalla.

## 2. La pantalla principal

![Inicio](imatges/es/03-inici.webp)

- **¿Qué buscas?** El buscador del inicio encuentra personas, socios (por el número), alumnos (por el NIA), recibos, obras del repertorio, agrupaciones, instrumentos, actividades, subvenciones, documentos y loterías. Escribe un nombre, un DNI, un teléfono, un número de socio o de recibo, el título de una obra… No hace falta poner tildes. **Intro** abre el primer resultado.
- **Botones de las tareas de cada día:** nueva persona, nuevo socio, alta de alumno, cobrar un recibo, generar recibos, entregar lotería, enviar un comunicado y los listados. Solo salen los que puedes hacer y los de los apartados que tiene activados la entidad.
- **Primeros pasos** (solo el administrador/a, mientras haya pendientes): lo que conviene hacer para dejar Compàs a punto. Cada paso se marca solo cuando está hecho y lo puedes ocultar.
- **Avisos:** documentos que caducan, subvenciones con plazos, cesiones vencidas, copias de seguridad… Se puede plegar.
- **Próximas actividades**, **Pendiente** (personas con datos incompletos o sin los derechos de imagen firmados) y **La entidad** (las cifras): haz clic en cualquier cifra para ir a la lista.
- **Cómo ha evolucionado la entidad:** una gráfica con los socios, los alumnos y los músicos de alta a final de cada año. Pasa el ratón por encima de un año para ver las cifras, o abre **Muestra las cifras**.

![Gráfica de la evolución de la entidad](imatges/es/04-inici-grafica.webp)

### El menú

A la izquierda está el menú, organizado por lo que se hace cada día: **Inicio**, **Personas**, **Socios** y los grupos de la escuela, las agrupaciones, la economía, la entidad y los documentos y datos. Haz clic en el título de un grupo para plegarlo o desplegarlo; Compàs lo recuerda. Al final, **Listas y opciones** reúne lo que se prepara una vez y casi no se toca (ver el capítulo 17).

Los nombres del menú cambian según el tipo de entidad: «Escuela de música» en una sociedad musical, «Escuela deportiva» en un club, «Equipos» en lugar de «Agrupaciones», etc.

### La barra de arriba

En todas las pantallas, menos en el inicio, hay:

- **← Atrás:** vuelve a la pantalla anterior.
- **La búsqueda general:** el mismo buscador del inicio, desde cualquier sitio. Pulsa <kbd>Ctrl</kbd>+<kbd>K</kbd> o <kbd>/</kbd> para ir a ella, las flechas para elegir un resultado e **Intro** para abrirlo.
- **? Ayuda:** explica la pantalla en la que estás y qué se puede hacer. También se abre con <kbd>F1</kbd>.

![La búsqueda general](imatges/es/05-cerca.webp)

![La ayuda de la pantalla](imatges/es/06-ajuda.webp)

### Letra más grande y contraste alto

Si la letra es pequeña o cuesta leerla, ve a **Listas y opciones → Tamaño de la letra y contraste** (o haz clic en tu nombre, abajo del menú):

- **Tamaño de la letra:** Normal, Grande, Muy grande o Máximo. Todo crece a la vez: el texto, los botones y el menú. Desde cualquier pantalla también lo cambias con <kbd>Ctrl</kbd>+<kbd>+</kbd> y <kbd>Ctrl</kbd>+<kbd>−</kbd>, y vuelves al normal con <kbd>Ctrl</kbd>+<kbd>0</kbd> (en Mac, <kbd>⌘</kbd> en lugar de <kbd>Ctrl</kbd>).
- **Contraste alto:** texto negro sobre blanco (o blanco sobre negro si el ordenador está en modo oscuro), bordes más marcados, enlaces subrayados y un marco bien visible en el botón o el campo donde estás. Si el sistema ya pide más contraste, Compàs lo activa solo.

Se guarda en este ordenador para cada usuario: cada persona que entra lo tiene como lo dejó.

## 3. Cómo se trabaja con Compàs

### Listas

Cada apartado tiene una lista con un buscador y, a menudo, un filtro (activos, de baja, por cobrar…). Haz clic en una fila para abrir su ficha. El botón de arriba a la derecha (**+ Recibo**, **+ Grupo**, **+ Cesión**…) añade uno nuevo.

### Fichas

La ficha muestra todos los datos de un registro y, debajo, lo que depende de él (los miembros de una agrupación, las matrículas de un alumno, los recibos de una actividad…), con el botón **Añadir** para añadir más. Arriba están **Editar**, **Eliminar** y las acciones propias de cada cosa (imprimir un recibo, el contrato de una cesión, el certificado…).

Encima del título está el **camino**: la lista y, si la tiene, la ficha de la que depende (por ejemplo, «Entregas de papeletas › Lotería de Navidad»). Haz clic para volver.

### Formularios

Los campos con asterisco (*) son obligatorios. Si falta algo o no es correcto, Compàs lo dice debajo del campo, en valenciano o en castellano. Al guardar, vuelves a la ficha o a la pantalla de la que venías.

### Bajas: por qué no se elimina nada

Las personas, los socios, los alumnos o los miembros que lo dejan **se dan de baja**, no se eliminan: cambia el estado y se pone la fecha de baja. Así se conserva el historial (recibos, matrículas, cargos…) y los números de socio no se vuelven a dar. Compàs no deja eliminar nada que tenga historial.

Cuando hace años que una persona no tiene ninguna relación con la entidad, el administrador/a la puede **anonimizar** (Manual de administración, Protección de datos).

### Deshacer

Después de eliminar algo, de dar de baja a un socio o de marcar un recibo como pagado, anulado o devuelto, sale un aviso con el botón **Deshacer** durante unos segundos. Si lo pulsas, todo vuelve a estar como antes y vuelves a la pantalla donde estabas.

Solo se puede deshacer lo último y si todavía no has hecho ningún otro cambio; si ya lo has hecho, Compàs lo dice. En ese caso, y para cosas de hace más tiempo, están las copias de seguridad (Manual de administración).

## 4. Personas

Cada persona se apunta **una sola vez**, aunque sea socia, alumna, música y madre de un alumno a la vez. Todas las demás fichas (socio, alumno, miembro, profesor…) apuntan a la persona.

![Personas](imatges/es/07-persones.webp)

### Alta de una persona

1. **Personas → Nueva persona** (o el botón del inicio).
2. Rellena el nombre, los apellidos y la fecha de nacimiento (obligatorios). Para los **mayores de edad**, también el DNI o NIE y el teléfono.
3. Si quieres, la dirección, el correo, los **derechos de imagen** y el **IBAN** (al guardarlo, se crea la domiciliación para cobrarle los recibos por el banco).
4. Pulsa **Guardar**.

![Nueva persona](imatges/es/08-persona-nova.webp)

Si ya hay personas parecidas, Compàs te avisa para que no la dupliques.

### La ficha de la persona: todo desde un sitio

La ficha de cada persona es el centro: están sus datos y, a la derecha:

- **Fichas:** si es socia (con el número), alumna, profesora… y los botones para hacerla socia o darla de alta como alumno.
- **¿Qué quieres hacer?:** añadirla a una agrupación, cederle un instrumento, entregarle ropa o uniforme, apuntarla a una actividad, hacerle un recibo, entregarle lotería, darle un cargo en la junta o hacerla profesora. Cada enlace abre el formulario ya con la persona elegida y, al guardar, vuelves a su ficha.
- **Documentos:** la hoja de consentimiento, el certificado de socio, los contratos de cesión y **Exporta sus datos (Excel)**.

![Ficha de una persona](imatges/es/09-persona-fitxa.webp)

Debajo está todo lo que depende de ella: agrupaciones, tutorías, domiciliaciones, recibos, cesiones, inscripciones…

![Lo que depende de una persona](imatges/es/10-persona-fitxes.webp)

### Cuando un menor cumple 18 años

Cuando un alumno o miembro cumple 18 años y no tiene DNI o teléfono, su fila sale marcada en la lista de personas (**faltan datos**) y en **Pendiente** del inicio. Edítalo y complétalo.

### Derechos de imagen

En la ficha de cada persona se pone si autoriza que se publiquen fotos y vídeos en los que aparezca y la fecha de la firma. **Hoja de consentimiento** hace la hoja para firmar (para los menores, la firma el padre, la madre o el tutor/a). En **Listados → Derechos de imagen** tienes quién puede salir en las fotos y las hojas de los que faltan.

### Si una persona pide sus datos

En su ficha, **Exporta sus datos (Excel)** hace un archivo con todo lo que Compàs tiene de ella: los datos personales y una hoja por cada cosa (socio, recibos, matrículas, domiciliaciones…). La exportación queda apuntada en el registro de actividad.

## 5. Socios

### Tipos de socio

Cada entidad tiene sus tipos (ordinario, juvenil, protector, de honor…), en **Listas y opciones → Tipos de socio**. La cuota de cada tipo se pone en las **Tarifas** (capítulo 9).

### Alta de un socio

- Desde la ficha de la persona: **Hacerla socia**.
- O desde **Socios → Nuevo socio**: elige la persona, el tipo y la fecha de alta.

El **número de socio** se pone solo (el siguiente libre); lo puedes cambiar, pero debe ser único. Los números de las bajas no se vuelven a dar.

![Nuevo socio](imatges/es/12-soci-nou.webp)

### Listado de socios

**Socios** muestra el número, el nombre, el tipo, la fecha de alta y el teléfono, con filtros por estado y tipo. **Hoja de alta de socio** hace el modelo para imprimir con los tipos, las cuotas y la orden de domiciliación.

![Socios](imatges/es/11-socis.webp)

### Baja de un socio

Abre el socio, **Editar**, pon el estado **Baja** y la fecha. Si tenía recibos por cobrar, siguen pendientes.

## 6. La escuela

(En una sociedad musical, «Escuela de música»; en un club, «Escuela deportiva»; en una asociación cultural, talleres; en una AMPA, extraescolares.)

### 6.1 Preparar el curso

En **Listas y opciones → Escuela** están:

1. **Cursos académicos**: el curso (2026/2027) con las fechas y cuál es el actual. Dentro del curso, los **periodos de evaluación** (trimestres).
2. **Asignaturas**: lenguaje musical, instrumentos, conjuntos…
3. **Aulas**.

Después, en **Escuela → Profesorado**, el profesorado (desde la ficha de la persona, **Hazla profesora o profesor**). Hay que apuntar si tiene el **certificado de delitos de naturaleza sexual**: si falta alguno, sale un aviso en el inicio.

### 6.2 Grupos y horario

**Escuela → Grupos → + Grupo**: la asignatura, el nombre (1.º A, Grupo 2…), el curso, el profesor/a, el aula y las plazas. Dentro del grupo, el **horario** (día, hora de inicio y de fin) y el alumnado inscrito.

![Grupos](imatges/es/15-grups.webp)

**Escuela → Horario** muestra toda la semana, y se puede filtrar por profesor/a o por aula.

![Horario](imatges/es/16-horari.webp)

### 6.3 Alta de un alumno

**Alta de alumno** (en el inicio o en **Escuela → Alumnado**) lo hace todo en una pantalla:

1. **Quién se apunta**: los datos del alumno (o elígelo, si ya está en Compàs) y el NIA.
2. **La familia**: la madre, el padre o el tutor/a legal (o elígelos, si ya están), quién es el principal y quién paga.
3. **Los grupos** del curso actual.

![Alta de alumno](imatges/es/13-alta-alumne.webp)

Pulsa **Da de alta** y Compàs crea la persona, la ficha de alumno, las tutorías, la matrícula y las inscripciones en los grupos.

La ficha del alumno muestra los tutores, las matrículas de cada curso (con los grupos) y las notas.

![Ficha de alumno](imatges/es/14-alumne-fitxa.webp)

Cuando un alumno deja la escuela, edita la ficha de alumno y pon el estado **Baja** y la fecha.

### 6.4 Calificaciones

**Escuela → Calificaciones**: elige el grupo y la evaluación, escribe la nota y las observaciones de cada alumno y pulsa **Guardar**. Mientras haya cambios sin guardar, Compàs lo indica al lado del botón.

![Calificaciones](imatges/es/17-notes.webp)

### 6.5 Boletines

**Escuela → Boletines**: elige la evaluación y de quién (todo el alumnado, un grupo o un alumno), escribe un texto para el pie si quieres y pulsa **Preparar los boletines**. Se muestran en A4, con el logotipo y los datos de la entidad, para imprimir o guardar en PDF.

![Boletines](imatges/es/18-butlletins.webp)

### 6.6 Pasar al curso siguiente

Abre el curso actual (**Listas y opciones → Cursos académicos**) y pulsa **Pasa al curso siguiente**. Elige qué se copia: los periodos, los grupos (con el profesorado, el aula y el horario) y, si quieres, matricula ya a los alumnos que continúan. Las notas no se copian nunca.

![Pasar de curso](imatges/es/19-passa-curs.webp)

## 7. Agrupaciones y repertorio

(En un club, «Equipos»; en una colla, «Secciones»; en una comparsa, «Escuadras».)

### Agrupaciones y miembros

**Agrupaciones** tiene la banda, la coral, la orquesta… Dentro de cada una, los **miembros** con el instrumento o voz y la función (miembro, director/a titular…). Para añadir a alguien: **Añadir** en la ficha de la agrupación, o **Añádela a una agrupación** desde la ficha de la persona.

![Ficha de una agrupación](imatges/es/20-agrupacio.webp)

**Hoja de asistencia (Excel)** hace una hoja para marcar con una X quién viene a cada ensayo, con el total y el porcentaje de cada miembro.

### Repertorio

**Repertorio** es el catálogo del archivo musical: título, tipo de obra, compositor/a, arreglista, agrupaciones que la tocan, número de archivo, ubicación, estado y si está digitalizada. Se puede buscar, filtrar, ordenar, imprimir, exportar a CSV e importar desde Excel. Compàs no guarda las partituras, solo el catálogo.

![Repertorio](imatges/es/21-repertori.webp)

## 8. Instrumentos, material y uniformes

### Inventario

**Inventario** tiene los instrumentos y el material con el número, la marca, el modelo, el estado y los mantenimientos (reparaciones, revisiones).

### Ceder un instrumento

Desde la ficha de la persona (**Cédele un instrumento**) o desde **Cesiones → + Cesión**: el instrumento, la persona, la fecha de entrega, la fecha prevista de devolución, el estado y la fianza.

![Nueva cesión](imatges/es/22-cessio-nova.webp)

**Contrato de cesión** hace el documento para firmar; si quien lo recibe es menor, salen los datos del padre, la madre o el tutor/a. Cuando lo devuelvan, edita la cesión y pon la fecha de devolución y el estado. Las cesiones vencidas salen en los avisos del inicio.

![Cesiones](imatges/es/23-cessions.webp)

### Uniformes

**Uniformes** tiene cada artículo (polo, camisa, chaqueta…) con las tallas y el precio. Dentro de cada artículo, las **compras** (lo que entra de cada talla) y las **entregas** (venta o préstamo a una persona). Compàs calcula lo que queda de cada talla.

![Uniformes](imatges/es/24-uniformes.webp)

## 9. Economía: cuotas, recibos y remesas

![Resumen económico](imatges/es/25-economia.webp)

**Economía → Resumen económico** muestra lo que hay por cobrar, lo cobrado este año, los recibos domiciliados pendientes de remesa, los devueltos por el banco, quién debe dinero y el resumen por periodo. Debajo, una gráfica con los **ingresos y gastos de cada año** según el libro de caja.

![Ingresos y gastos por año](imatges/es/26-economia-grafica.webp)

### 9.1 Tarifas

En **Listas y opciones → Tarifas**, el precio de cada cosa: la cuota de socio (por tipo y periodicidad: mensual, trimestral, anual…), la matrícula y las clases de cada asignatura.

![Tarifas](imatges/es/27-tarifes.webp)

Los datos del banco de la entidad (para las remesas) y los descuentos (de socio y de hermanos en la escuela) los pone el administrador/a en **Listas y opciones → Datos bancarios y recibos**.

### 9.2 Generar los recibos

**Genera recibos** (en el inicio o en **Recibos**):

1. Elige qué: **Cuotas de socio**, **Escuela** o **Inscripciones a una actividad**.
2. Elige el año y el periodo (o la actividad).
3. **Previsualiza**: verás cada recibo, el importe, los descuentos y los que ya existían (no se repiten).
4. **Crea N recibos**.

![Genera recibos](imatges/es/28-genera-rebuts.webp)

Se hace un recibo por socio, uno por familia en la escuela (con todos los hijos) y uno por inscripción. Los de las personas con domiciliación se cobrarán por el banco; el resto, en mano o por transferencia.

### 9.3 Cobrar en mano

En **Recibos** (filtro **Con dinero por cobrar**), abre el recibo y pulsa **Pagado**: elige la forma de pago y la fecha. **Imprime el recibo** hace el justificante. Desde el resumen económico, **Imprime los recibos por cobrar en mano** los hace todos de una vez.

![Recibos por cobrar](imatges/es/29-rebuts.webp)

### 9.4 Domiciliaciones

Una domiciliación (mandato SEPA) es el permiso de la persona para cobrarle por el banco: el IBAN (Compàs lo comprueba) y la fecha de firma. Se crea sola al poner el IBAN a la persona, o en **Economía → Domiciliaciones**. **Imprime la orden de domiciliación** hace la hoja para firmar.

### 9.5 Remesas: cobrar por el banco

1. **Economía → Remesas bancarias**: salen los recibos domiciliados pendientes (también los devueltos, para volver a pasarlos).
2. Marca los que quieres cobrar, pon la fecha de cobro y pulsa **Prepara la remesa**.
3. En la remesa, **Descarga el archivo para el banco (XML)** y súbelo a la banca electrónica de la entidad.
4. Cuando el banco la haya cobrado, **Márcala como cobrada**: los recibos pasan a pagados y la remesa entra en el libro de caja.

![Remesas](imatges/es/30-remeses.webp)

![Una remesa](imatges/es/31-remesa.webp)

Si el banco devuelve algún recibo, márcalo como **Devuelto por el banco** desde el recibo, o hazlo de golpe con el archivo del banco (9.6).

### 9.6 Archivos del banco: cuadrar la cuenta y recibos devueltos

Compàs puede leer los archivos que da la web del banco, sin conectarse a ningún sitio:

- **El extracto de la cuenta**, en formato **Norma 43** (también llamado «Cuaderno 43» o «AEB 43») o en **XML camt.053**. En la banca electrónica suele estar en «Extractos», «Descargar movimientos» o «Ficheros».
- **El aviso de devoluciones** en XML (**camt.054** o **pain.002**). También sirve el mismo extracto.

Abre **Libro de caja → Cuadra con el banco** (o **Remesas → Lee las devoluciones del banco**) y pulsa **Abre un archivo del banco**.

![Archivos del banco](imatges/es/32-banc.webp)

Compàs te dice:

- **Ya están en Compàs:** los movimientos del banco que ya están en el libro de caja (mismo importe y fecha próxima). Las remesas se reconocen por el total.
- **No están en Compàs:** comisiones, transferencias, pagos… Elige la categoría en cada uno y pulsa **Añade al libro de caja**.
- **Recibos devueltos:** los recibos domiciliados que el banco ha devuelto, con el motivo (por ejemplo, «no había saldo suficiente»). Pulsa **Marca como devueltos**: volverán a estar por cobrar y el motivo queda apuntado en el recibo.
- **El saldo:** el del banco al final del extracto y el que dice Compàs. Si no cuadra, mira los movimientos que faltan o los que **están en Compàs pero no en el extracto**. Para comparar el saldo hay que haber apuntado el saldo del 1 de enero en el libro de caja.

![Movimientos del extracto](imatges/es/33-banc-moviments.webp)

No se cambia nada hasta que tú lo eliges. El archivo no se guarda.

## 10. Libro de caja, presupuesto y subvenciones

### 10.1 Libro de caja

**Economía → Libro de caja** tiene todos los ingresos y gastos del año, con el saldo, separados por **banco** y **caja** (efectivo). Los recibos cobrados, las remesas, la lotería y los cobros de subvenciones entran solos. El resto (facturas, compras, donativos…) se apunta con **Nuevo movimiento**: fecha, ingreso o gasto, cuenta, categoría, concepto, importe y, si quieres, el proveedor, el NIF y el número de factura.

![Libro de caja](imatges/es/34-caixa.webp)

**Saldo inicial de …** guarda lo que había en el banco y en la caja el 1 de enero. Debajo está el resumen por categorías para la asamblea, y **CSV** lo exporta. Las categorías las elige la entidad (**Categorías**).

### 10.2 Presupuesto

**Economía → Presupuesto**: para cada categoría del libro de caja, escribe lo que prevés ingresar y gastar en el año. Al lado, Compàs pone lo que ya se ha ingresado o gastado y una barra con **cómo va** (en rojo, los gastos que ya pasan de lo previsto). Arriba, los totales y el resultado previsto y real.

![Presupuesto](imatges/es/35-pressupost.webp)

Para no empezar de cero, **Rellena a partir del año anterior** pone el presupuesto del año anterior o, si no lo había, lo que se ingresó y gastó (redondeado). Revisa los importes y pulsa **Guarda el presupuesto**.

### 10.3 Subvenciones

**Economía → Subvenciones**: cada subvención con el organismo, la convocatoria, el ejercicio, el estado, los plazos (para pedirla y para justificarla) y los importes. Dentro:

- **Cómo se justifica:** los requisitos que pide el organismo, con casillas que se marcan a medida que se hacen.
- **Cobros:** lo que paga el organismo (entran en el libro de caja).
- **Gastos imputados:** los gastos del libro de caja que justifican la subvención.
- **Relación de gastos** (PDF o CSV) para la justificación y **Copia para el año siguiente**.

![Subvención](imatges/es/38-subvencio.webp)

Los plazos que se acercan salen en los avisos del inicio.

## 11. Lotería

**Economía → Lotería** tiene cada sorteo. Ábrelo para ver el resumen:

- **Papeletas:** las hechas, las repartidas, las devueltas sin vender, las vendidas, las que todavía están fuera y las que hay en la caja.
- **Dinero:** lo que deberíamos cobrar, lo cobrado (por forma de pago), lo que falta, lo que hay que pagar a la administración y el beneficio previsto.

![Lotería](imatges/es/36-loteria.webp)

### Entregar papeletas

En **Entregar papeletas**, elige a quién (o marca **Venta en la caja**), cuántas y, si quieres, desde qué número. Si lo dejas vacío, se dan las siguientes que quedan. Pulsa **Entrega**.

![Entregar papeletas](imatges/es/37-loteria-entrega.webp)

Si te has equivocado, después de entregar sale el botón **Deshacer**: borra la última entrega, siempre que todavía no se haya apuntado ningún dinero ni ninguna papeleta devuelta.

### Cuando vuelven

Abre la entrega (en la lista de **Entregas de papeletas**) y apunta las papeletas devueltas, el importe pagado, la forma de pago y la fecha. El dinero entra en el libro de caja.

### Imprimir las papeletas

**Imprime todas las papeletas** hace las participaciones con el número, el importe y el texto del sorteo, para recortar.

## 12. Junta directiva y actas

**Entidad → Junta directiva** muestra la junta actual y el historial. **Añade un cargo** (o **Dale un cargo en la junta** desde la persona) apunta el cargo y la fecha de inicio; cuando alguien lo deja, pon la fecha de fin. Si se acerca la renovación según los años de mandato, sale un aviso. **Certificado de la composición de la junta** hace el documento para el registro o el banco.

![Junta directiva](imatges/es/39-junta.webp)

**Reuniones y actas**: cada reunión de junta o asamblea con la fecha, el orden del día, los asistentes y los acuerdos. Desde la reunión, **Convocatoria**, **Acta** y **Certificado del acuerdo** para imprimir.

## 13. Actividades e inscripciones

**Entidad → Actividades**: cenas, salidas, viajes, actos, competiciones, talleres… con la fecha, la hora, el lugar, el precio por plaza, las plazas y la fecha límite de inscripción.

Dentro de la actividad, las **inscripciones** (quién se apunta y cuántas plazas). Compàs avisa cuando se llenan. **Lista de inscritos** la hace para imprimir y **Crea los recibos** hace un recibo por inscripción.

![Actividad](imatges/es/40-activitat.webp)

## 14. Comunicados y documentos

### Comunicados

Compàs **no envía correos**: prepara las direcciones para que las pegues en el correo de la entidad.

1. **Entidad → Comunicados**: elige a quién (socios, junta, profesorado, familias de la escuela, un grupo, una agrupación…).
2. **Copia las direcciones** y pégalas en el campo **CCO** (copia oculta) del correo.
3. Si quieres, **Registra el comunicado** (fecha, asunto y a quién) para saber qué se ha enviado.

![Comunicados](imatges/es/41-comunicats.webp)

Debajo sale quién no tiene correo, para avisarles de otra manera.

### Documentos de la entidad

**Entidad → Documentos**: estatutos, reglamento, actas firmadas, CIF, pólizas, contratos… con el archivo (PDF, imagen, hoja de cálculo) guardado dentro de Compàs y, por tanto, en las copias de seguridad. Si tiene **fecha de caducidad**, Compàs avisa antes.

![Documentos](imatges/es/42-documents.webp)

**Registro de actividades de tratamiento (RGPD)** hace el documento que exige la normativa de protección de datos, con los datos reales de la entidad.

## 15. Otros tipos de entidad

- **Categorías de edad** (Listas y opciones → Categorías): prebenjamín, alevín, cadete… o infantil y mayor. La categoría de cada persona se calcula sola con la edad que cumple en el ejercicio.
- **Licencias** (clubes): licencia federativa de cada temporada con el equipo, el número, la caducidad y la revisión médica. Aviso un mes antes de que caduquen.
- **Cargos de fiesta** (fallas, gaiatas, hogueras, comparsas): Fallera Mayor, Bellea, Madrina, capitanía… de cada ejercicio, con el historial y el certificado.
- **Entidades federadas** (federaciones): cada entidad con el CIF, el representante y la cuota anual, que se cobra con recibos.

## 16. Listados, certificados e importación

### Listados

**Documentos y datos → Listados e informes**: alumnos de un grupo (con los teléfonos de los tutores), socios por número, músicos por instrumento, derechos de imagen, etiquetas para las circulares, antigüedad e insignias (25 y 50 años) y los datos para la memoria anual. Todo se puede imprimir, guardar en PDF o exportar a CSV.

![Listados](imatges/es/43-llistats.webp)

Los **certificados** (de socio, de matrícula, de agrupación, de cargo de fiesta) se hacen desde la ficha de cada uno, con el botón **Certificado**.

### Importar desde Excel o LibreOffice

**Documentos y datos → Importar datos** trae personas, socios, alumnado u obras del repertorio desde un archivo Excel (.xlsx), LibreOffice (.ods) o CSV:

1. Elige qué quieres importar y el archivo (si no lo tienes, descarga una **plantilla**).
2. Di qué es cada columna (Compàs lo adivina cuando los títulos se parecen).
3. **Siguiente**: revisa cada fila con lo que se hará, las personas que ya están (no se duplican) y los errores. Después, **Importa**.

![Importar datos](imatges/es/44-importa.webp)

Antes de importar se hace una copia de seguridad.

## 17. Listas y opciones

**Listas y opciones** (al final del menú) reúne lo que se prepara una vez y después casi no se toca: la configuración de la entidad, los tipos de socio, las categorías, los datos bancarios, las tarifas, las formas de pago, las categorías de caja, los organismos de las subvenciones, los cursos, las asignaturas, las aulas, los tipos de obra, los usuarios, las copias de seguridad y la protección de datos. Cada enlace dice para qué sirve.

![Listas y opciones](imatges/es/45-ajustos.webp)

## 18. Copias de seguridad

Compàs hace una copia **cada día** (la primera vez que se abre) y **al cerrar** si ha habido cambios. Si el administrador/a ha elegido una **carpeta externa** (un USB o una carpeta de la nube), cada copia se guarda también allí. **Listas y opciones → Copias de seguridad → Hacer una copia ahora** hace una cuando quieras, y **Guardar una copia en…** la guarda donde elijas.

![Copias de seguridad](imatges/es/48-copies.webp)

Restaurar una copia lo hace el administrador/a (Manual de administración).

## 19. Tu cuenta

Haz clic en tu nombre de usuario, al final del menú, para ir a **Mi cuenta**: puedes elegir el idioma y cambiar la contraseña (como mínimo 8 caracteres).

![Mi cuenta](imatges/es/50-compte.webp)

## 20. Atajos de teclado

| Tecla | Qué hace |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>K</kbd> o <kbd>/</kbd> | Va a la búsqueda general |
| <kbd>↑</kbd> <kbd>↓</kbd> e <kbd>Intro</kbd> | Eligen y abren un resultado de la búsqueda |
| <kbd>Esc</kbd> | Cierra la búsqueda o el menú |
| <kbd>F1</kbd> | Abre o cierra la ayuda de la pantalla |
| <kbd>Tab</kbd> | Pasa al campo o botón siguiente |

Compàs se puede usar solo con el teclado y con lectores de pantalla (NVDA, Narrador, Orca, VoiceOver): cada campo dice su nombre y los errores se anuncian solos.

## 21. Preguntas frecuentes

**He dado de baja a alguien por error.** Edita la ficha y vuelve a poner el estado **Activo** (y borra la fecha de baja).

**Un recibo está mal hecho.** Si todavía no se ha cobrado, **Anúlalo** y haz otro. Si ya se ha cobrado, **Deshaz el pago** primero.

**He entregado papeletas de lotería a quien no tocaba.** Pulsa **Deshacer** justo después, o abre la entrega y elimínala si todavía no tiene dinero ni papeletas devueltas.

**El banco me ha devuelto recibos.** Descarga el aviso de devoluciones o el extracto y ábrelo en **Archivos del banco** (9.6), o marca cada recibo como **Devuelto por el banco**.

**El saldo del banco no cuadra.** Abre el extracto en **Archivos del banco**: verás qué falta en Compàs y qué hay en Compàs que no está en el banco.

**¿Dónde están mis datos?** En un solo archivo, `compas.db`, en la carpeta de datos del usuario. La ruta exacta sale en **Mi cuenta** y en **Configuración**.

**¿Puedo usar Compàs en dos ordenadores?** Compàs trabaja en un ordenador. Para pasar los datos a otro, haz una copia (**Guardar una copia en…**) y ábrela en el otro. No lo uséis en dos ordenadores a la vez con el mismo archivo.

**¿Compàs envía algo a Internet?** No. No se conecta nunca a Internet.
