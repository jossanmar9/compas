# Manual d'usuari de Compàs

Versió 3

## 1. Abans de començar

Compàs és el programa de gestió de l'entitat: persones, socis, quotes i rebuts, remeses i fitxers del banc, llibre de caixa i pressupost, loteria, subvencions, activitats, junta i actes, documents, comunicats i còpies de seguretat i, segons el tipus d'entitat, l'escola, les agrupacions o els equips, el repertori, els instruments i uniformes, les llicències, els càrrecs de festa o les entitats federades. Funciona en un ordinador amb **Windows, Linux o macOS**, sense Internet.

Hi ha tres rols de compte:

| Què es pot fer | Administrador/a | Usuari/ària | Consultor/a |
|---|:---:|:---:|:---:|
| Persones, socis, escola, agrupacions i material | ✔ | ✔ | Consulta parcial |
| Activitats, llicències, càrrecs de festa i entitats federades | ✔ | ✔ | — |
| Quotes, rebuts, remeses, banc, caixa, pressupost, loteria i subvencions | ✔ | ✔ | — |
| Junta, actes, documents i comunicats | ✔ | ✔ | — |
| Llistats, certificats, exportació i importació | ✔ | ✔ | — |
| Fer còpies de seguretat | ✔ | ✔ | — |
| Canviar la pròpia contrasenya i l'idioma | ✔ | ✔ | ✔ |
| Configuració, mòduls, dades del banc i descomptes | ✔ | — | — |
| Comptes, restaurar còpies, carpeta externa, xifrat i protecció de dades | ✔ | — | — |

Este manual és per a les persones que porten la gestió diària. La configuració inicial, els comptes, les còpies, la protecció de dades i les actualitzacions són al **Manual d'administració**.

> En algunes captures, el botó o la zona que cal fer servir apareix **marcat en taronja**.

> ⚠ **Avís de responsabilitat.** Compàs és programari lliure i es distribueix tal com és, sense cap garantia (llicència AGPL-3.0). L'autor no es fa responsable de la pèrdua de dades ni de cap altre dany que puga derivar-se de l'ús del programa. Cada entitat és responsable de les seues dades i de fer-ne còpies de seguretat en un lloc extern.

### Obrir i tancar Compàs

1. Obri **Compàs** des del menú Inici (Windows), el menú d'aplicacions (Linux) o la carpeta Aplicacions (macOS).
2. S'obri la finestra de Compàs. No cal Internet ni cap navegador.
3. Per a acabar, **tanca la finestra**. Si hi ha hagut canvis, Compàs fa una còpia de seguretat abans de tancar-se.

### Entrar

Escriu el teu usuari i la contrasenya i prem **Entra**. A baix pots triar l'idioma.

![Pantalla d'entrada](imatges/ca/02-entrada.webp)

Si oblides la contrasenya, l'administrador/a te'n pot posar una de nova. Si qui l'ha oblidada és l'administrador/a, prem **He oblidat la contrasenya** i fes servir el codi de recuperació (vegeu el Manual d'administració).

### La primera vegada

La primera vegada que s'obri Compàs, l'administrador/a crea l'entitat i el seu compte, o porta les dades de la versió anterior o d'un altre ordinador. Ho explica el **Manual d'administració**.

Si abans de decidir-vos el voleu provar, en la primera pantalla hi ha **Vols provar-lo abans?**: obri Compàs amb una entitat inventada (una societat musical, un club o una falla) per a tocar el que vulgues. Quan acabes, el botó **Esborra-les i comença amb la teua entitat** ho esborra tot i torna a la primera pantalla.

## 2. La pantalla principal

![Inici](imatges/ca/03-inici.webp)

- **Què busques?** El buscador de l'inici troba persones, socis (pel número), alumnes (pel NIA), rebuts, obres del repertori, agrupacions, instruments, activitats, subvencions, documents i loteries. Escriu un nom, un DNI, un telèfon, un número de soci o de rebut, el títol d'una obra… No cal posar accents. **Intro** obri el primer resultat.
- **Botons de les tasques de cada dia:** nova persona, nou soci, alta d'alumne, cobrar un rebut, generar rebuts, entregar loteria, enviar un comunicat i els llistats. Només ixen els que pots fer i els dels apartats que té activats l'entitat.
- **Primers passos** (només l'administrador/a, mentre n'hi haja de pendents): el que convé fer per a deixar Compàs a punt. Cada pas es marca sol quan està fet i el pots amagar.
- **Avisos:** documents que caduquen, subvencions amb terminis, cessions vençudes, còpies de seguretat… Es pot plegar.
- **Pròximes activitats**, **Pendent** (persones amb dades incompletes o sense els drets d'imatge signats) i **L'entitat** (les xifres): fes clic en qualsevol xifra per a anar a la llista.
- **Com ha evolucionat l'entitat:** una gràfica amb els socis, els alumnes i els músics d'alta a final de cada any. Passa el ratolí per damunt d'un any per a vore les xifres, o obri **Mostra les xifres**.

![Gràfica de l'evolució de l'entitat](imatges/ca/04-inici-grafica.webp)

### El menú

A l'esquerra hi ha el menú, organitzat pel que es fa cada dia: **Inici**, **Persones**, **Socis** i els grups de l'escola, les agrupacions, l'economia, l'entitat i els documents i dades. Fes clic en el títol d'un grup per a plegar-lo o desplegar-lo; Compàs ho recorda. Al final, **Llistes i opcions** reunix el que es prepara una vegada i quasi no es toca (vegeu el capítol 17).

Els noms del menú canvien segons el tipus d'entitat: «Escola de música» en una societat musical, «Escola esportiva» en un club, «Equips» en lloc d'«Agrupacions», etc.

### La barra de dalt

En totes les pantalles, menys a l'inici, hi ha:

- **← Arrere:** torna a la pantalla d'abans.
- **La cerca general:** el mateix buscador de l'inici, des de qualsevol lloc. Prem <kbd>Ctrl</kbd>+<kbd>K</kbd> o <kbd>/</kbd> per a anar-hi, les fletxes per a triar un resultat i **Intro** per a obrir-lo.
- **? Ajuda:** explica la pantalla on estàs i què es pot fer. També s'obri amb <kbd>F1</kbd>.

![La cerca general](imatges/ca/05-cerca.webp)

![L'ajuda de la pantalla](imatges/ca/06-ajuda.webp)

### Lletra més gran i contrast alt

Si la lletra és menuda o costa de llegir, ves a **Llistes i opcions → Mida de la lletra i contrast** (o fes clic en el teu nom, baix del menú):

- **Mida de la lletra:** Normal, Gran, Molt gran o Màxima. Tot creix junt: el text, els botons i el menú. Des de qualsevol pantalla també la canvies amb <kbd>Ctrl</kbd>+<kbd>+</kbd> i <kbd>Ctrl</kbd>+<kbd>−</kbd>, i tornes a la normal amb <kbd>Ctrl</kbd>+<kbd>0</kbd> (en Mac, <kbd>⌘</kbd> en lloc de <kbd>Ctrl</kbd>).
- **Contrast alt:** text negre sobre blanc (o blanc sobre negre si l'ordinador està en mode fosc), vores més marcades, enllaços subratllats i un marc ben visible en el botó o el camp on estàs. Si el sistema ja demana més contrast, Compàs l'activa sol.

Es guarda en este ordinador per a cada usuari: cada persona que entra el té com l'ha deixat.

## 3. Com es treballa amb Compàs

### Llistes

Cada apartat té una llista amb un cercador i, sovint, un filtre (actius, de baixa, per cobrar…). Fes clic en una fila per a obrir-ne la fitxa. El botó de dalt a la dreta (**+ Rebut**, **+ Grup**, **+ Cessió**…) n'afig un de nou.

### Fitxes

La fitxa mostra totes les dades d'un registre i, davall, el que en penja (els membres d'una agrupació, les matrícules d'un alumne, els rebuts d'una activitat…), amb el botó **Afig** per a afegir-ne. Dalt hi ha **Edita**, **Elimina** i les accions pròpies de cada cosa (imprimir un rebut, el contracte d'una cessió, el certificat…).

Damunt del títol hi ha el **camí**: la llista i, si en té, la fitxa de la qual penja (per exemple, «Entregues de paperets › Loteria de Nadal»). Fes-hi clic per a tornar-hi.

### Formularis

Els camps amb asterisc (*) són obligatoris. Si falta alguna cosa o no és correcta, Compàs ho diu davall del camp, en valencià o en castellà. En desar, tornes a la fitxa o a la pantalla d'on venies.

### Baixes: per què no s'elimina res

Les persones, els socis, els alumnes o els membres que ho deixen **es donen de baixa**, no s'eliminen: canvia l'estat i es posa la data de baixa. Així es conserva l'historial (rebuts, matrícules, càrrecs…) i els números de soci no es tornen a donar. Compàs no deixa eliminar res que tinga historial.

Quan fa anys que una persona no té cap relació amb l'entitat, l'administrador/a la pot **anonimitzar** (Manual d'administració, Protecció de dades).

### Desfer

Després d'eliminar alguna cosa, de donar de baixa un soci o de marcar un rebut com a pagat, anul·lat o retornat, ix un avís amb el botó **Desfés** durant uns segons. Si el prems, tot torna a estar com abans i tornes a la pantalla on estaves.

Només es pot desfer l'última cosa i si encara no has fet cap altre canvi; si ja n'has fet, Compàs ho diu. En eixe cas, i per a coses de fa més temps, hi ha les còpies de seguretat (Manual d'administració).

## 4. Persones

Cada persona s'apunta **una sola vegada**, encara que siga sòcia, alumna, música i mare d'un alumne alhora. Totes les altres fitxes (soci, alumne, membre, professor…) apunten a la persona.

![Persones](imatges/ca/07-persones.webp)

### Alta d'una persona

1. **Persones → Nova persona** (o el botó de l'inici).
2. Omple el nom, els cognoms i la data de naixement (obligatoris). Per als **majors d'edat**, també el DNI o NIE i el telèfon.
3. Si vols, l'adreça, el correu, els **drets d'imatge** i l'**IBAN** (en desar-lo, es crea la domiciliació per a cobrar-li els rebuts pel banc).
4. Prem **Desa**.

![Nova persona](imatges/ca/08-persona-nova.webp)

Si ja hi ha persones semblants, Compàs t'avisa perquè no la dupliques.

### La fitxa de la persona: tot des d'un lloc

La fitxa de cada persona és el centre: hi ha les seues dades i, a la dreta:

- **Fitxes:** si és sòcia (amb el número), alumna, professora… i els botons per a fer-la sòcia o donar-la d'alta com a alumne.
- **Què vols fer?:** afegir-la a una agrupació, cedir-li un instrument, lliurar-li roba o uniforme, apuntar-la a una activitat, fer-li un rebut, entregar-li loteria, donar-li un càrrec a la junta o fer-la professora. Cada enllaç obri el formulari ja amb la persona triada i, en desar, tornes a la seua fitxa.
- **Documents:** el full de consentiment, el certificat de soci, els contractes de cessió i **Exporta les seues dades (Excel)**.

![Fitxa d'una persona](imatges/ca/09-persona-fitxa.webp)

Davall hi ha tot el que en penja: agrupacions, tutories, domiciliacions, rebuts, cessions, inscripcions…

![El que penja d'una persona](imatges/ca/10-persona-fitxes.webp)

### Quan un menor fa 18 anys

Quan un alumne o membre fa 18 anys i no té DNI o telèfon, la seua fila ix marcada a la llista de persones (**falten dades**) i a **Pendent** de l'inici. Edita'l i completa-ho.

### Drets d'imatge

A la fitxa de cada persona es posa si autoritza que es publiquen fotos i vídeos on aparega i la data de la signatura. **Full de consentiment** fa el full per a signar (per als menors, el signa el pare, la mare o el tutor/a). A **Llistats → Drets d'imatge** tens qui pot eixir en les fotos i els fulls dels que falten.

### Si una persona demana les seues dades

A la seua fitxa, **Exporta les seues dades (Excel)** fa un fitxer amb tot el que Compàs té d'ella: les dades personals i un full per cada cosa (soci, rebuts, matrícules, domiciliacions…). L'exportació queda apuntada en el registre d'activitat.

## 5. Socis

### Tipus de soci

Cada entitat té els seus tipus (ordinari, juvenil, protector, d'honor…), a **Llistes i opcions → Tipus de soci**. La quota de cada tipus es posa a les **Tarifes** (capítol 9).

### Alta d'un soci

- Des de la fitxa de la persona: **Fes-la sòcia**.
- O des de **Socis → Nou soci**: tria la persona, el tipus i la data d'alta.

El **número de soci** es posa sol (el següent lliure); el pots canviar, però ha de ser únic. Els números de les baixes no es tornen a donar.

![Nou soci](imatges/ca/12-soci-nou.webp)

### Llistat de socis

**Socis** mostra el número, el nom, el tipus, la data d'alta i el telèfon, amb filtres per estat i tipus. **Full d'alta de soci** fa el model per a imprimir amb els tipus, les quotes i l'ordre de domiciliació.

![Socis](imatges/ca/11-socis.webp)

### Baixa d'un soci

Obri el soci, **Edita**, posa l'estat **Baixa** i la data. Si tenia rebuts per cobrar, continuen pendents.

## 6. L'escola

(En una societat musical, «Escola de música»; en un club, «Escola esportiva»; en una associació cultural, tallers; en una AMPA, extraescolars.)

### 6.1 Preparar el curs

A **Llistes i opcions → Escola** hi ha:

1. **Cursos acadèmics**: el curs (2026/2027) amb les dates i quin és l'actual. Dins del curs, els **períodes d'avaluació** (trimestres).
2. **Assignatures**: llenguatge musical, instruments, conjunts…
3. **Aules**.

Després, a **Escola → Professorat**, el professorat (des de la fitxa de la persona, **Fes-la professora o professor**). Cal apuntar si té el **certificat de delictes de naturalesa sexual**: si en falta algun, ix un avís a l'inici.

### 6.2 Grups i horari

**Escola → Grups → + Grup**: l'assignatura, el nom (1r A, Grup 2…), el curs, el professor/a, l'aula i les places. Dins del grup, l'**horari** (dia, hora d'inici i de fi) i l'alumnat inscrit.

![Grups](imatges/ca/15-grups.webp)

**Escola → Horari** mostra tota la setmana, i es pot filtrar per professor/a o per aula.

![Horari](imatges/ca/16-horari.webp)

### 6.3 Alta d'un alumne

**Alta d'alumne** (a l'inici o a **Escola → Alumnat**) ho fa tot en una pantalla:

1. **Qui s'apunta**: les dades de l'alumne (o tria'l, si ja és a Compàs) i el NIA.
2. **La família**: la mare, el pare o el tutor/a legal (o tria'ls, si ja hi són), qui és el principal i qui paga.
3. **Els grups** del curs actual.

![Alta d'alumne](imatges/ca/13-alta-alumne.webp)

Prem **Dona d'alta** i Compàs crea la persona, la fitxa d'alumne, les tutories, la matrícula i les inscripcions als grups.

La fitxa de l'alumne mostra els tutors, les matrícules de cada curs (amb els grups) i les notes.

![Fitxa d'alumne](imatges/ca/14-alumne-fitxa.webp)

Quan un alumne deixa l'escola, edita la fitxa d'alumne i posa l'estat **Baixa** i la data.

### 6.4 Qualificacions

**Escola → Qualificacions**: tria el grup i l'avaluació, escriu la nota i les observacions de cada alumne i prem **Desa**. Mentre hi haja canvis sense desar, Compàs ho indica al costat del botó.

![Qualificacions](imatges/ca/17-notes.webp)

### 6.5 Butlletins

**Escola → Butlletins**: tria l'avaluació i de qui (tot l'alumnat, un grup o un alumne), escriu un text per al peu si vols i prem **Prepara els butlletins**. Es mostren en A4, amb el logotip i les dades de l'entitat, per a imprimir o guardar en PDF.

![Butlletins](imatges/ca/18-butlletins.webp)

### 6.6 Passar al curs següent

Obri el curs actual (**Llistes i opcions → Cursos acadèmics**) i prem **Passa al curs següent**. Tria què es copia: els períodes, els grups (amb el professorat, l'aula i l'horari) i, si vols, matricula ja els alumnes que continuen. Les notes no es copien mai.

![Passar de curs](imatges/ca/19-passa-curs.webp)

## 7. Agrupacions i repertori

(En un club, «Equips»; en una colla, «Seccions»; en una comparsa, «Esquadres».)

### Agrupacions i membres

**Agrupacions** té la banda, la coral, l'orquestra… Dins de cada una, els **membres** amb l'instrument o veu i la funció (membre, director/a titular…). Per a afegir-hi algú: **Afig** a la fitxa de l'agrupació, o **Afig-la a una agrupació** des de la fitxa de la persona.

![Fitxa d'una agrupació](imatges/ca/20-agrupacio.webp)

**Full d'assistència (Excel)** fa un full per a marcar amb una X qui ve a cada assaig, amb el total i el percentatge de cada membre.

### Repertori

**Repertori** és el catàleg de l'arxiu musical: títol, tipus d'obra, compositor/a, arranjador/a, agrupacions que la toquen, número d'arxiu, ubicació, estat i si està digitalitzada. Es pot buscar, filtrar, ordenar, imprimir, exportar a CSV i importar des d'Excel. Compàs no guarda les partitures, només el catàleg.

![Repertori](imatges/ca/21-repertori.webp)

## 8. Instruments, material i uniformes

### Inventari

**Inventari** té els instruments i el material amb el número, la marca, el model, l'estat i els manteniments (reparacions, revisions).

### Cedir un instrument

Des de la fitxa de la persona (**Cedix-li un instrument**) o des de **Cessions → + Cessió**: l'instrument, la persona, la data d'entrega, la data prevista de devolució, l'estat i la fiança.

![Nova cessió](imatges/ca/22-cessio-nova.webp)

**Contracte de cessió** fa el document per a signar; si qui el rep és menor, hi ixen les dades del pare, la mare o el tutor/a. Quan el tornen, edita la cessió i posa la data de devolució i l'estat. Les cessions vençudes ixen als avisos de l'inici.

![Cessions](imatges/ca/23-cessions.webp)

### Uniformes

**Uniformes** té cada article (polo, camisa, jaqueta…) amb les talles i el preu. Dins de cada article, les **compres** (el que entra de cada talla) i els **lliuraments** (venda o préstec a una persona). Compàs calcula el que queda de cada talla.

![Uniformes](imatges/ca/24-uniformes.webp)

## 9. Economia: quotes, rebuts i remeses

![Resum econòmic](imatges/ca/25-economia.webp)

**Economia → Resum econòmic** mostra el que hi ha per cobrar, el que s'ha cobrat este any, els rebuts domiciliats pendents de remesa, els retornats pel banc, qui deu diners i el resum per període. Davall, una gràfica amb els **ingressos i despeses de cada any** segons el llibre de caixa.

![Ingressos i despeses per any](imatges/ca/26-economia-grafica.webp)

### 9.1 Tarifes

A **Llistes i opcions → Tarifes**, el preu de cada cosa: la quota de soci (per tipus i periodicitat: mensual, trimestral, anual…), la matrícula i les classes de cada assignatura.

![Tarifes](imatges/ca/27-tarifes.webp)

Les dades del banc de l'entitat (per a les remeses) i els descomptes (de soci i de germans a l'escola) els posa l'administrador/a a **Llistes i opcions → Dades bancàries i rebuts**.

### 9.2 Generar els rebuts

**Genera rebuts** (a l'inici o a **Rebuts**):

1. Tria què: **Quotes de soci**, **Escola** o **Inscripcions a una activitat**.
2. Tria l'any i el període (o l'activitat).
3. **Previsualitza**: veuràs cada rebut, l'import, els descomptes i els que ja existien (no es repeteixen).
4. **Crea N rebuts**.

![Genera rebuts](imatges/ca/28-genera-rebuts.webp)

Es fa un rebut per soci, un per família a l'escola (amb tots els fills) i un per inscripció. Els de les persones amb domiciliació es cobraran pel banc; la resta, en mà o per transferència.

### 9.3 Cobrar en mà

A **Rebuts** (filtre **Amb diners per cobrar**), obri el rebut i prem **Pagat**: tria la forma de pagament i la data. **Imprimeix el rebut** fa el justificant. Des del resum econòmic, **Imprimeix els rebuts per cobrar en mà** els fa tots d'una vegada.

![Rebuts per cobrar](imatges/ca/29-rebuts.webp)

### 9.4 Domiciliacions

Una domiciliació (mandat SEPA) és el permís de la persona per a cobrar-li pel banc: l'IBAN (Compàs el comprova) i la data de signatura. Es crea sola en posar l'IBAN a la persona, o a **Economia → Domiciliacions**. **Imprimeix l'ordre de domiciliació** fa el full per a signar.

### 9.5 Remeses: cobrar pel banc

1. **Economia → Remeses bancàries**: ixen els rebuts domiciliats pendents (també els retornats, per a tornar-los a passar).
2. Marca els que vols cobrar, posa la data de cobrament i prem **Prepara la remesa**.
3. A la remesa, **Descarrega el fitxer per al banc (XML)** i puja'l a la banca electrònica de l'entitat.
4. Quan el banc l'haja cobrada, **Marca-la com a cobrada**: els rebuts passen a pagats i la remesa entra al llibre de caixa.

![Remeses](imatges/ca/30-remeses.webp)

![Una remesa](imatges/ca/31-remesa.webp)

Si el banc torna algun rebut, marca'l com a **Retornat pel banc** des del rebut, o fes-ho de colp amb el fitxer del banc (9.6).

### 9.6 Fitxers del banc: quadrar el compte i rebuts retornats

Compàs pot llegir els fitxers que dona la web del banc, sense connectar-se enlloc:

- **L'extracte del compte**, en format **Norma 43** (també dit «Cuaderno 43» o «AEB 43») o en **XML camt.053**. A la banca electrònica sol estar a «Extractes», «Descarregar moviments» o «Fitxers».
- **L'avís de devolucions** en XML (**camt.054** o **pain.002**). També serveix el mateix extracte.

Obri **Llibre de caixa → Quadra amb el banc** (o **Remeses → Llig les devolucions del banc**) i prem **Obri un fitxer del banc**.

![Fitxers del banc](imatges/ca/32-banc.webp)

Compàs et diu:

- **Ja són a Compàs:** els moviments del banc que ja estan al llibre de caixa (mateix import i data pròxima). Les remeses es reconeixen pel total.
- **No són a Compàs:** comissions, transferències, pagaments… Tria la categoria en cada un i prem **Afig al llibre de caixa**.
- **Rebuts retornats:** els rebuts domiciliats que el banc ha tornat, amb el motiu (per exemple, «no hi havia diners suficients»). Prem **Marca com a retornats**: tornaran a estar per cobrar i el motiu queda apuntat al rebut.
- **El saldo:** el del banc al final de l'extracte i el que diu Compàs. Si no quadra, mira els moviments que falten o els que **són a Compàs però no a l'extracte**. Per a comparar el saldo cal haver apuntat el saldo de l'1 de gener al llibre de caixa.

![Moviments de l'extracte](imatges/ca/33-banc-moviments.webp)

No es canvia res fins que tu ho tries. El fitxer no es guarda.

## 10. Llibre de caixa, pressupost i subvencions

### 10.1 Llibre de caixa

**Economia → Llibre de caixa** té tots els ingressos i despeses de l'any, amb el saldo, separats per **banc** i **caixa** (efectiu). Els rebuts cobrats, les remeses, la loteria i els cobraments de subvencions hi entren sols. La resta (factures, compres, donatius…) s'apunta amb **Nou moviment**: data, ingrés o despesa, compte, categoria, concepte, import i, si vols, el proveïdor, el NIF i el número de factura.

![Llibre de caixa](imatges/ca/34-caixa.webp)

**Saldo inicial de …** guarda el que hi havia al banc i a la caixa l'1 de gener. Davall hi ha el resum per categories per a l'assemblea, i **CSV** l'exporta. Les categories les tria l'entitat (**Categories**).

### 10.2 Pressupost

**Economia → Pressupost**: per a cada categoria del llibre de caixa, escriu el que preveus ingressar i gastar en l'any. Al costat, Compàs posa el que ja s'ha ingressat o gastat i una barra amb **com va** (en roig, les despeses que ja passen del previst). Dalt, els totals i el resultat previst i real.

![Pressupost](imatges/ca/35-pressupost.webp)

Per a no començar de zero, **Omple a partir de l'any anterior** posa el pressupost de l'any d'abans o, si no n'hi havia, el que es va ingressar i gastar (arredonit). Revisa els imports i prem **Desa el pressupost**.

### 10.3 Subvencions

**Economia → Subvencions**: cada subvenció amb l'organisme, la convocatòria, l'exercici, l'estat, els terminis (per a demanar-la i per a justificar-la) i els imports. Dins:

- **Com es justifica:** els requisits que demana l'organisme, amb caselles que es marquen a mesura que es fan.
- **Cobraments:** el que paga l'organisme (entren al llibre de caixa).
- **Despeses imputades:** les despeses del llibre de caixa que justifiquen la subvenció.
- **Relació de despeses** (PDF o CSV) per a la justificació i **Copia per a l'any següent**.

![Subvenció](imatges/ca/38-subvencio.webp)

Els terminis que s'acosten ixen als avisos de l'inici.

## 11. Loteria

**Economia → Loteria** té cada sorteig. Obri'l per a vore el resum:

- **Paperets:** els fets, els repartits, els tornats sense vendre, els venuts, els que encara són fora i els que hi ha a la caixa.
- **Diners:** el que hauríem de cobrar, el cobrat (per forma de pagament), el que falta, el que s'ha de pagar a l'administració i el benefici previst.

![Loteria](imatges/ca/36-loteria.webp)

### Entregar paperets

A **Entregar paperets**, tria a qui (o marca **Venda a la caixa**), quants i, si vols, des de quin número. Si el deixes buit, es donen els següents que queden. Prem **Entrega**.

![Entregar paperets](imatges/ca/37-loteria-entrega.webp)

Si t'has equivocat, després d'entregar ix el botó **Desfés**: esborra l'última entrega, sempre que encara no s'hi haja apuntat cap diner ni cap paperet tornat.

### Quan tornen

Obri l'entrega (a la llista d'**Entregues de paperets**) i apunta els paperets tornats, l'import pagat, la forma de pagament i la data. Els diners entren al llibre de caixa.

### Imprimir els paperets

**Imprimeix tots els paperets** fa les participacions amb el número, l'import i el text del sorteig, per a retallar.

## 12. Junta directiva i actes

**Entitat → Junta directiva** mostra la junta actual i l'historial. **Afig un càrrec** (o **Dona-li un càrrec a la junta** des de la persona) apunta el càrrec i la data d'inici; quan algú ho deixa, posa la data de fi. Si s'acosta la renovació segons els anys de mandat, ix un avís. **Certificat de la composició de la junta** fa el document per al registre o el banc.

![Junta directiva](imatges/ca/39-junta.webp)

**Reunions i actes**: cada reunió de junta o assemblea amb la data, l'ordre del dia, els assistents i els acords. Des de la reunió, **Convocatòria**, **Acta** i **Certificat de l'acord** per a imprimir.

## 13. Activitats i inscripcions

**Entitat → Activitats**: sopars, eixides, viatges, actes, competicions, tallers… amb la data, l'hora, el lloc, el preu per plaça, les places i la data límit d'inscripció.

Dins de l'activitat, les **inscripcions** (qui s'hi apunta i quantes places). Compàs avisa quan s'omplin. **Llista d'inscrits** la fa per a imprimir i **Crea els rebuts** fa un rebut per inscripció.

![Activitat](imatges/ca/40-activitat.webp)

## 14. Comunicats i documents

### Comunicats

Compàs **no envia correus**: prepara les adreces perquè les enganxes en el correu de l'entitat.

1. **Entitat → Comunicats**: tria a qui (socis, junta, professorat, famílies de l'escola, un grup, una agrupació…).
2. **Copia les adreces** i enganxa-les al camp **CCO** (còpia oculta) del correu.
3. Si vols, **Registra el comunicat** (data, assumpte i a qui) per a saber què s'ha enviat.

![Comunicats](imatges/ca/41-comunicats.webp)

Davall ix qui no té correu, per a avisar-los d'una altra manera.

### Documents de l'entitat

**Entitat → Documents**: estatuts, reglament, actes signades, CIF, pòlisses, contractes… amb el fitxer (PDF, imatge, full de càlcul) guardat dins de Compàs i, per tant, en les còpies de seguretat. Si té **data de caducitat**, Compàs avisa abans.

![Documents](imatges/ca/42-documents.webp)

**Registre d'activitats de tractament (RGPD)** fa el document que exigix la normativa de protecció de dades, amb les dades reals de l'entitat.

## 15. Altres tipus d'entitat

- **Categories d'edat** (Llistes i opcions → Categories): prebenjamí, aleví, cadet… o infantil i major. La categoria de cada persona es calcula sola amb l'edat que fa en l'exercici.
- **Llicències** (clubs): llicència federativa de cada temporada amb l'equip, el número, la caducitat i la revisió mèdica. Avís un mes abans que caduquen.
- **Càrrecs de festa** (falles, gaiates, fogueres, comparses): Fallera Major, Bellesa, Madrina, capitania… de cada exercici, amb l'historial i el certificat.
- **Entitats federades** (federacions): cada entitat amb el CIF, el representant i la quota anual, que es cobra amb rebuts.

## 16. Llistats, certificats i importació

### Llistats

**Documents i dades → Llistats i informes**: alumnes d'un grup (amb els telèfons dels tutors), socis per número, músics per instrument, drets d'imatge, etiquetes per a les circulars, antiguitat i insígnies (25 i 50 anys) i les dades per a la memòria anual. Tot es pot imprimir, guardar en PDF o exportar a CSV.

![Llistats](imatges/ca/43-llistats.webp)

Els **certificats** (de soci, de matrícula, d'agrupació, de càrrec de festa) es fan des de la fitxa de cada un, amb el botó **Certificat**.

### Importar des d'Excel o LibreOffice

**Documents i dades → Importa dades** porta persones, socis, alumnat o obres del repertori des d'un fitxer Excel (.xlsx), LibreOffice (.ods) o CSV:

1. Tria què vols importar i el fitxer (si no en tens, baixa una **plantilla**).
2. Digues què és cada columna (Compàs ho endevina quan els títols s'hi assemblen).
3. **Següent**: revisa cada fila amb el que es farà, les persones que ja hi són (no es dupliquen) i els errors. Després, **Importa**.

![Importa dades](imatges/ca/44-importa.webp)

Abans d'importar es fa una còpia de seguretat.

## 17. Llistes i opcions

**Llistes i opcions** (al final del menú) reunix el que es prepara una vegada i després quasi no es toca: la configuració de l'entitat, els tipus de soci, les categories, les dades bancàries, les tarifes, les formes de pagament, les categories de caixa, els organismes de les subvencions, els cursos, les assignatures, les aules, els tipus d'obra, els usuaris, les còpies de seguretat i la protecció de dades. Cada enllaç diu per a què serveix.

![Llistes i opcions](imatges/ca/45-ajustos.webp)

## 18. Còpies de seguretat

Compàs fa una còpia **cada dia** (la primera vegada que s'obri) i **en tancar** si hi ha hagut canvis. Si l'administrador/a ha triat una **carpeta externa** (un USB o una carpeta del núvol), cada còpia es guarda també allí. **Llistes i opcions → Còpies de seguretat → Fes una còpia ara** en fa una quan vulgues, i **Desa una còpia en…** la guarda on tries.

![Còpies de seguretat](imatges/ca/48-copies.webp)

Restaurar una còpia ho fa l'administrador/a (Manual d'administració).

## 19. El teu compte

Fes clic en el teu nom d'usuari, al final del menú, per a anar a **El meu compte**: hi pots triar l'idioma i canviar la contrasenya (com a mínim 8 caràcters).

![El meu compte](imatges/ca/50-compte.webp)

## 20. Dreceres de teclat

| Tecla | Què fa |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>K</kbd> o <kbd>/</kbd> | Va a la cerca general |
| <kbd>↑</kbd> <kbd>↓</kbd> i <kbd>Intro</kbd> | Trien i obrin un resultat de la cerca |
| <kbd>Esc</kbd> | Tanca la cerca o el menú |
| <kbd>F1</kbd> | Obri o tanca l'ajuda de la pantalla |
| <kbd>Tab</kbd> | Passa al camp o botó següent |

Compàs es pot fer servir només amb el teclat i amb lectors de pantalla (NVDA, Narrador, Orca, VoiceOver): cada camp diu el seu nom i els errors s'anuncien sols.

## 21. Preguntes freqüents

**He donat de baixa algú per error.** Edita la fitxa i torna a posar l'estat **Actiu** (i esborra la data de baixa).

**Un rebut està mal fet.** Si encara no s'ha cobrat, **Anul·la'l** i fes-ne un altre. Si ja s'ha cobrat, **Desfés el pagament** primer.

**He entregat paperets de loteria a qui no tocava.** Prem **Desfés** just després, o obri l'entrega i elimina-la si encara no té diners ni paperets tornats.

**El banc m'ha tornat rebuts.** Baixa l'avís de devolucions o l'extracte i obri'l a **Fitxers del banc** (9.6), o marca cada rebut com a **Retornat pel banc**.

**El saldo del banc no quadra.** Obri l'extracte a **Fitxers del banc**: veuràs què falta a Compàs i què hi ha a Compàs que no és al banc.

**On són les meues dades?** En un sol fitxer, `compas.db`, a la carpeta de dades de l'usuari. La ruta exacta ix a **El meu compte** i a **Configuració**.

**Puc fer servir Compàs en dos ordinadors?** Compàs treballa en un ordinador. Per a passar les dades a un altre, fes una còpia (**Desa una còpia en…**) i obri-la en l'altre. No el feu servir en dos ordinadors alhora amb el mateix fitxer.

**Compàs envia alguna cosa a Internet?** No. No es connecta mai a Internet.
