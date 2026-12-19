# Logotip i imatge corporativa de Compàs

- `simbol.svg`: el símbol (sis peces de colors que fan un hexàgon). És l'original: totes les altres imatges es fan a partir d'ell.
- `fes-marca.py`: fa els logotips en SVG (horitzontal i vertical, amb lema i sense, en negatiu i d'un sol color), amb el text convertit en traços.
- `fes-kit.py`: fa tota la imatge corporativa en una carpeta: logotips en SVG i PNG, icones i favicon, banners per a xarxes
  (README, GitHub, X, LinkedIn, Facebook, YouTube, publicació quadrada, imatge per a compartir), fotos de perfil,
  cartell A4 amb QR i la guia de marca en PDF.

      pip install fonttools brotli uharfbuzz segno
      python3 eines/logo/fes-kit.py /tmp/marca

  Del resultat es copien al repositori `xarxes/banner-readme-*` (docs/imatges/banner-compas*.png) i
  `xarxes/compartir-*` (docs/imatges/{ca,es}/web-compartir.png).
- `icona-1024.png`: el símbol amb marge, per a les icones de l'aplicació:
  `cd rust/ui && npx tauri icon ../../eines/logo/icona-1024.png -o ../app/icons`
  (després, refés `icons/android/mipmap-*/ic_launcher_foreground.png` amb el símbol al 56 %, perquè Android no el retalle).

Colors: blau #1d4f9c, verd #2e7d32, groc #e8a200, taronja #e9551f, roig #c41f30, lila #6a3d9a; tinta #10233f. Lletres: Public Sans i Atkinson Hyperlegible.
