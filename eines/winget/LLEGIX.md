# Compàs a winget

[winget](https://learn.microsoft.com/windows/package-manager/) és el gestor de paquets de Windows 10 i 11. Quan Compàs hi siga, qualsevol el podrà instal·lar i actualitzar amb:

```
winget install jossanmar9.Compas
winget upgrade jossanmar9.Compas
```

## La primera vegada (a mà, una sola vegada)

1. Prepara el manifest de la versió publicada (cal Python i la ferramenta `gh` amb sessió iniciada):

   ```
   python3 eines/winget/fes-manifest.py 3.2.1
   ```

   Fa la carpeta `eines/winget/manifests/j/jossanmar9/Compas/3.2.1/` amb quatre fitxers. Els manifests de la 3.2.0 ja hi són com a exemple.

2. A un Windows, instal·la l'eina oficial de Microsoft per a enviar paquets:

   ```
   winget install Microsoft.WingetCreate
   ```

3. Fes un token *clàssic* de GitHub (no dels nous «fine-grained») amb el permís `public_repo`: GitHub → Settings → Developer settings → Personal access tokens → Tokens (classic). No el pegues mai en cap xat ni el guardes al repositori.

4. Envia el manifest (des de la carpeta del repositori):

   ```
   wingetcreate submit --token EL_TEU_TOKEN eines\winget\manifests\j\jossanmar9\Compas\3.2.1
   ```

   Això obri una sol·licitud (*pull request*) a [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs). Els robots de Microsoft instal·len el programa en una màquina de prova; si tot va bé, una persona de l'equip l'accepta (sol tardar d'un dia a una setmana). Si demanen algun canvi, ho diuen en la mateixa sol·licitud.

## Les versions següents (automàtic)

Quan Compàs ja estiga a winget, el treball «Publica» avisa winget de cada versió nova (el pas `winget` del final de `.github/workflows/publica.yml`). Només cal fer-ho una vegada:

1. Fes un *fork* de [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) amb el teu compte (botó «Fork»).
2. Al repositori de Compàs: Settings → Secrets and variables → Actions → New repository secret. Nom: `WINGET_TOKEN`. Valor: el token clàssic del pas 3 d'abans.

Sense el secret, el pas no fa res i la publicació continua igual.
