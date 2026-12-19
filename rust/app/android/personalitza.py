#!/usr/bin/env python3
"""
Personalitza el projecte d'Android que genera «tauri android init» (rust/app/gen/android), que no es guarda a Git:
 - les icones de Compàs (rust/app/icons/android)
 - un pont perquè la interfície puga imprimir o guardar en PDF amb el servei d'impressió d'Android
   (en Android, window.print() no fa res): window.CompasAndroid.imprimeix(titol)
Ús (des de rust/app, després de «tauri android init»): python3 android/personalitza.py
SPDX-License-Identifier: AGPL-3.0-or-later
"""
import re
import shutil
import sys
from pathlib import Path

APP = Path(__file__).resolve().parent.parent
GEN = APP / 'gen' / 'android'
if not GEN.exists():
    sys.exit('Falta gen/android: fes abans «tauri android init»')

# Icones
res = GEN / 'app' / 'src' / 'main' / 'res'
for d in (APP / 'icons' / 'android').iterdir():
    if d.is_dir():
        shutil.copytree(d, res / d.name, dirs_exist_ok=True)

# El pont d'impressió en MainActivity.kt
act = next(GEN.glob('app/src/main/java/**/MainActivity.kt'))
s = act.read_text()
if 'CompasAndroid' not in s:
    imports = ['android.content.Context', 'android.print.PrintAttributes', 'android.print.PrintManager',
               'android.webkit.JavascriptInterface', 'android.webkit.WebView']
    s = re.sub(r'^(package [^\n]+\n)', lambda m: m.group(1) + '\n' + ''.join(f'import {i}\n' for i in imports), s, count=1)
    pont = '''
  private var vista: WebView? = null

  // Compàs: imprimir o guardar en PDF (window.print() no fa res dins d'una app d'Android)
  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    vista = webView
    webView.addJavascriptInterface(PontCompas(), "CompasAndroid")
  }

  inner class PontCompas {
    @JavascriptInterface
    fun imprimeix(titol: String) {
      runOnUiThread {
        val w = vista ?: return@runOnUiThread
        val nom = if (titol.isBlank()) "Compàs" else titol
        val impressio = getSystemService(Context.PRINT_SERVICE) as PrintManager
        impressio.print(nom, w.createPrintDocumentAdapter(nom),
          PrintAttributes.Builder().setMediaSize(PrintAttributes.MediaSize.ISO_A4).build())
      }
    }
  }
'''
    i = s.rstrip().rfind('}')
    s = s[:i] + pont + '}\n'
    act.write_text(s)
print(f'Personalitzat: {act.relative_to(APP)}')
print(act.read_text())
