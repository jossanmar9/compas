# Manual d'administració de Compàs

Versió 3

## 1. Abans de començar

Este manual és per a l'administrador/a de Compàs: la persona que el posa en marxa, el configura, gestiona els comptes, les còpies de seguretat i la protecció de dades i l'actualitza. Per a la gestió diària (persones, socis, escola, economia, junta…), vegeu el **Manual d'usuari**. Per a instal·lar-lo, la **Guia d'instal·lació**.

> ⚠ **Avís de responsabilitat.** Compàs és programari lliure i es distribueix tal com és, sense cap garantia (llicència AGPL-3.0). L'autor no es fa responsable de la pèrdua de dades ni de cap altre dany, directe o indirecte, que puga derivar-se de l'ús del programa, d'una errada, d'una actualització o d'una configuració incorrecta. Cada entitat és responsable de les seues dades i de fer-ne còpies de seguretat periòdiques en un lloc extern (USB o núvol).

### La primera vegada

La primera vegada que s'obri Compàs ix la pantalla de benvinguda. Hi ha quatre camins:

**A. Ja feies servir Compàs 2 en este ordinador.** Compàs troba les dades de la versió anterior i ho diu dalt de tot. Prem **Continua amb les meues dades**: les dades i el logotip es copien a la versió nova i la carpeta de la versió anterior no es toca. Entra amb el mateix usuari i contrasenya de sempre.

![Compàs troba les dades de la versió anterior](imatges/ca/02-dades-anteriors.webp)

**B. Les dades són en un altre ordinador.** En l'altre ordinador, fes una còpia de seguretat (**Desa una còpia en…**) i porta-la en un USB. En la pantalla de benvinguda, a baix, **Ja faig servir Compàs en un altre equip → Obri una còpia…** i tria el fitxer `.db`.

**C. Començar de zero.**

1. Escriu el **nom de l'entitat**.
2. Tria el **tipus d'entitat**: societat musical, club esportiu, colla, muixeranga, colla castellera, associació cultural, AMPA, falla, gaiata, foguera, comparsa, penya, federació o **altra associació**, si la vostra no és cap d'estes (té els apartats bàsics i activeu els que necessiteu). Compàs hi adapta els noms (socis, fallers i falleres, esportistes, equips…), els apartats que activa, el mes en què comença l'exercici i les categories d'edat. Tot es pot canviar després.
3. Tria l'**idioma** (dalt a la dreta).
4. Crea l'**usuari administrador** i la contrasenya (almenys 8 caràcters).
5. Llig l'**avís de responsabilitat** i marca que l'acceptes.
6. Prem **Comença**.

![Benvinguda i configuració inicial](imatges/ca/01-configuracio-inicial.webp)

Tot seguit, Compàs mostra el **codi de recuperació**. Serveix per a posar una contrasenya nova si l'administrador/a l'oblida, i **només es mostra esta vegada**. Apunta'l en paper i guarda'l amb els papers de l'entitat, no a l'ordinador. Després prem **L'he apuntat**.

A l'inici tens els **Primers passos**: el que convé fer per a deixar Compàs a punt. Cada pas es marca sol quan està fet.

**D. Només vols provar-lo.** A **Vols provar-lo abans?**, tria una societat musical, un club esportiu o una falla. Compàs s'obri amb una entitat inventada, plena de socis, rebuts, activitats i classes, i hi entra sol. Dalt de tot sempre ix un avís que ho recorda. Si ixes, per a tornar a entrar l'usuari és **admin** i la contrasenya **contrasenya1**. Quan acabes, prem **Esborra-les i comença amb la teua entitat**: s'esborren les dades d'exemple i les seues còpies, i tornes a la pantalla de benvinguda.

## 2. Configuració de l'entitat

**Llistes i opcions → Configuració** (només l'administrador/a).

![Configuració](imatges/ca/46-configuracio.webp)

### Dades i logotip

Omple el nom, el CIF, l'adreça, la població, el telèfon, el correu i la web. Ixen als rebuts, als certificats, als contractes i als butlletins. A **Logotip de l'entitat**, **Tria una imatge…** (PNG, JPG o WEBP, fins a 3 MB). Prem **Desa**.

### Tipus d'entitat i exercici

Es pot canviar el **tipus d'entitat**: canvien els noms de les pantalles. Si marques **Activa també els apartats i el mes d'inici propis d'este tipus**, s'activen els apartats del tipus nou i es desactiven els que no li calen. Les dades no es toquen mai.

El **mes en què comença l'exercici** decideix com es compten els exercicis: gener per a l'any natural («2026»), setembre per a una temporada esportiva o un curs («2026-2027»), abril per a l'exercici faller o juliol per al fogueril. Compàs el fa servir per als períodes de les quotes, la temporada de les llicències, els càrrecs de festa i les categories d'edat.

L'**idioma per defecte** és el de l'entitat; cada usuari pot triar el seu.

### Mòduls

Cada entitat tria els apartats que fa servir: escola, agrupacions, repertori, instruments, uniformes, quotes i rebuts, loteria, llibre de caixa, subvencions, junta, activitats, documents, comunicats, llicències, càrrecs de festa, entitats federades… Un mòdul desactivat desapareix del menú, de l'inici, dels llistats i de les fitxes, però **no s'esborra cap dada**: si es torna a activar, tot està com estava. Persones, socis, llistats, importació i administració sempre estan actius.

### Mode bàsic

Per a una entitat menuda, o mentre comenceu, marca **Fes servir el mode bàsic**. El menú només mostra el que es fa cada dia i s'amaguen les remeses al banc, els mandats SEPA, el pressupost, quadrar amb el banc, la importació des d'Excel, la protecció de dades avançada i la configuració de cobraments i de subvencions. És per a tota l'entitat. No s'esborra res i es pot desactivar quan es vulga.

### Certificats i fulls de consentiment

Posa qui signa els certificats (normalment el secretari/ària), el càrrec i, si voleu el vistiplau, el president/a. Si es deixa buit, s'agafa de la junta directiva. Hi ha també les **condicions del contracte de cessió** d'instruments o material.

Davall de tot, **Sistema** mostra la versió, la **carpeta de dades** i la mida de la base de dades.

## 3. Dades del banc i descomptes

**Llistes i opcions → Dades bancàries i rebuts** (només l'administrador/a):

- **Dades bancàries de l'entitat:** el NIF i l'IBAN on es cobren els rebuts. Les dona el banc quan es contracta el servei d'adeutaments directes SEPA («remeses» o «quadern 19»). Compàs calcula l'**identificador de creditor**: comprova que és el mateix que t'ha donat el banc. Si el banc rebutja el fitxer, prova l'altre **format**.
- **Descomptes de l'escola:** un percentatge per a qui és soci i un altre per a cada germà a partir del segon. S'apliquen a les classes, no a la matrícula. A la fitxa de l'alumne es pot posar, a més, un descompte propi i qui paga.
- **Text al peu dels rebuts**, si l'entitat en vol posar un.

## 4. Còpies de seguretat

Totes les dades estan en un sol fitxer. Compàs en fa còpies:

| Quan | Tipus |
|---|---|
| La primera vegada que s'obri cada dia | Automàtica |
| En tancar Compàs, si hi ha hagut canvis | En tancar |
| Quan prems **Fes una còpia ara** | Manual |
| Just abans de restaurar una còpia | Abans de restaurar |
| Just abans d'importar dades o de portar les d'un altre equip | Abans d'importar |
| Just abans d'anonimitzar persones | Abans d'anonimitzar |

**Llistes i opcions → Còpies de seguretat**:

![Còpies de seguretat](imatges/ca/48-copies.webp)

### Quantes còpies es guarden

Compàs guarda **totes** les còpies automàtiques dels últims 7 dies, **una per setmana** de les últimes 5 setmanes i **una per mes** fins al límit que tries a **Quant de temps es guarden les còpies automàtiques** (1 any si no es canvia): unes vint còpies. Les manuals i les d'«abans de…» no s'esborren soles. La mateixa rotació es fa a la carpeta externa.

### La carpeta externa (molt important)

Si l'ordinador s'espatlla o el roben, les còpies que hi ha dins es perden amb ell. Cal guardar-les també fora:

1. Connecta un **disc o llapis USB**, o fes servir una carpeta **sincronitzada amb el núvol** (OneDrive, Google Drive, Nextcloud…).
2. A **Carpeta externa**, prem **Tria una carpeta…** i tria-la (o crea'n una, per exemple `Còpies Compàs`).
3. Prem **Desa**.

A partir d'ara, cada còpia es guarda també allí. Si no està disponible (el USB no està connectat) o fa més de 7 dies que no s'hi guarda res, l'inici ho avisa.

### Còpies externes xifrades

Si la carpeta externa és un USB o el núvol, convé xifrar-les: si es perd el USB, ningú podrà obrir les dades sense la contrasenya.

1. Marca **Xifra amb contrasenya les còpies de la carpeta externa**.
2. Escriu una contrasenya (almenys 8 caràcters) dues vegades i prem **Desa**.

Les còpies de la carpeta externa acaben en `.xifrat`; les de l'ordinador no es xifren.

> **Apunta la contrasenya en paper** junt amb el codi de recuperació. Si s'oblida, les còpies xifrades no es poden obrir.

### Guardar, restaurar i eliminar

- **Desa una còpia en…** guarda la còpia que tries on vulgues (per a passar les dades a un altre ordinador, per exemple).
- **Restaura** (en cada còpia de la llista) substitueix totes les dades actuals per les de la còpia. Abans, Compàs guarda una còpia del que hi havia, de manera que sempre es pot tornar arrere. Després cal tornar a entrar.
- **Restaura des d'un fitxer…** obri una còpia guardada fora (un `.db` o un `.xifrat` del USB; si està xifrada, demana la contrasenya).
- **Elimina** esborra una còpia.

> Les còpies contenen dades personals, també de menors. Guarda-les en un lloc segur.

## 5. Usuaris i contrasenyes

### Comptes

**Llistes i opcions → Usuaris** (només l'administrador/a). Crea un compte per persona amb **Nou usuari**: el nom (de 3 a 40 caràcters sense accents: lletres, números, punt, guió i guió baix), la contrasenya, el **rol** i, si vols, l'idioma.

![Usuaris](imatges/ca/47-usuaris.webp)

| Rol | Què pot fer |
|---|---|
| **Administrador/a** | Tot, també la configuració, els comptes, restaurar còpies i la protecció de dades. |
| **Usuari/ària** | La gestió de cada dia: persones, socis, escola, economia, junta, llistats, importació i fer còpies. |
| **Consultor/a** | Només consultar persones, socis, escola, agrupacions i instruments. No veu economia, IBAN ni imports, ni pot exportar, imprimir documents ni fer còpies. |

Obri un compte per a canviar-li el rol, posar-li una **contrasenya nova** si l'ha oblidada, desactivar-lo (desmarca **Actiu**) o eliminar-lo. Sempre ha de quedar almenys un administrador actiu.

Cada persona pot canviar la seua contrasenya i el seu idioma a **El meu compte** (el seu nom d'usuari, al final del menú).

### Si l'administrador/a oblida la contrasenya

1. A la pantalla d'entrada, prem **He oblidat la contrasenya**.
2. Escriu el teu **usuari**, el **codi de recuperació** que vas guardar i la **contrasenya nova** dues vegades.
3. Prem **Canvia la contrasenya**. Entraràs directament.
4. Compàs mostra un **codi de recuperació nou**, perquè l'anterior ja no val. Apunta'l en lloc de l'antic.

**Si no trobes el codi**, prem **No tinc el codi**:

1. Obri la carpeta de dades de Compàs (la pantalla en mostra la ruta).
2. Crea-hi un fitxer buit anomenat `recupera-acces` (a Windows: botó dret → **Nou → Document de text**, i canvia-li el nom).
3. Torna a Compàs i prem **Ja l'he creat**. Ja no demanarà el codi.

El fitxer només val una hora i s'esborra sol en usar-lo. És segur perquè només el pot crear qui ja té accés a l'ordinador.

### Codi de recuperació

Si has perdut el codi o creus que algú l'ha vist, a **Usuaris → Genera un codi nou**. L'anterior deixa de valdre.

### Registre d'activitat

Compàs apunta qui ha creat, modificat, eliminat, imprimit o exportat cada cosa, les entrades (també les fallides) i les recuperacions de l'accés. El registre és dins de la base de dades i, per tant, en les còpies de seguretat.

## 6. Protecció de dades

**Llistes i opcions → Protecció de dades** (només l'administrador/a).

![Protecció de dades](imatges/ca/49-proteccio.webp)

### Dret d'accés i de portabilitat

Si una persona demana quines dades seues guardeu, obri la seua fitxa i prem **Exporta les seues dades (Excel)**. Es fa un fitxer amb les seues dades personals i un full per cada cosa que en penja (soci, rebuts, matrícules, domiciliacions, cessions…). Podeu donar-li'l tal qual.

### Anonimitzar les persones que ja no tenen relació

Les dades personals no s'han de guardar més temps del que cal. Esta pantalla mostra les persones que:

- no tenen res actiu: no són sòcies, alumnes, professores ni membres d'una agrupació, no tenen cap instrument cedit, cap càrrec, cap llicència ni cap rebut per cobrar, i no són tutores ni pagadores d'un alumne d'alta;
- i fa més d'uns anys (**Anys sense relació**, 6 per defecte) que no tenen cap relació amb l'entitat: ni alta, ni baixa, ni rebut, ni inscripció, ni cap altra data.

Marca les que vols i prem **Anonimitza les triades**. Abans, Compàs fa una còpia de seguretat. A cada persona:

- se li lleva el nom (passa a dir-se «Persona anonimitzada #número»), els cognoms, el document, els contactes, l'adreça i la data de naixement;
- es buida el compte del banc de les seues domiciliacions i les observacions;
- s'esborren els seus documents (consentiments, contractes…);
- es queden, sense nom, els rebuts, les entregues de loteria i els moviments, perquè la comptabilitat s'ha de guardar.

No es pot desfer, només tornant a la còpia de seguretat.

> Sis anys és el temps que s'han de conservar la comptabilitat i els justificants. Si teniu dubtes sobre quant de temps heu de guardar les dades, consulteu-ho amb la federació o amb un assessor.

### Registre d'activitats de tractament

**Documents → Registre d'activitats de tractament (RGPD)** fa el document que exigix la normativa, amb les dades reals de l'entitat i els apartats que té activats.

## 7. Actualitzar Compàs

1. Mira a la [pàgina de versions](https://github.com/jossanmar9/compas/releases/latest) si n'hi ha una de nova (la versió que tens ix a **Configuració → Sistema**). Compàs no es connecta a Internet ni ho comprova sol.
2. Baixa el paquet del teu sistema i instal·la'l damunt, sense desinstal·lar l'anterior. Les dades i la configuració es conserven.
3. Obri Compàs. Si la versió nova necessita preparar la base de dades, ho fa sola.

Què porta cada versió és al [registre de canvis](https://github.com/jossanmar9/compas/blob/main/CHANGELOG.md).

### Des de Compàs 2

Compàs 3 és un programa nou, amb una altra carpeta de dades. Instal·la'l i, la primera vegada, prem **Continua amb les meues dades** (vegeu el capítol 1). Quan hages comprovat que tot està bé, pots desinstal·lar la versió 2; la seua carpeta de dades no s'esborra.

## 8. Preguntes freqüents

**L'administrador/a ha oblidat la contrasenya.** **He oblidat la contrasenya**, a la pantalla d'entrada, amb el codi de recuperació o amb el fitxer `recupera-acces` (capítol 5).

**Compàs envia les nostres dades a algun lloc?** No. No es connecta mai a Internet. Tot es queda a l'ordinador i, si la configureu, a la carpeta externa de còpies. Ho explica la [declaració de privacitat](../PRIVACITAT.md).

**Com passe Compàs a un altre ordinador?** A l'ordinador vell, **Desa una còpia en…** (a un USB). A l'ordinador nou, instal·la Compàs i, en la pantalla de benvinguda, **Obri una còpia…**. Si ja estava configurat, **Restaura des d'un fitxer…**.

**On estan les dades?** En `compas.db`, a la carpeta de dades de l'usuari: `%APPDATA%\Compas` a Windows, `~/.local/share/compas` a Linux i `~/Library/Application Support/Compas` a macOS. La ruta exacta ix a **Configuració → Sistema**.

**Podem fer servir Compàs dos persones alhora?** Compàs treballa en un ordinador. Cada persona pot tindre el seu compte en eixe ordinador, però no es pot obrir el mateix fitxer des de dos ordinadors alhora.
