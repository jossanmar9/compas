// Compàs — interfície (Svelte). Les dades i les regles són al nucli de Rust; ací només es mostren.
// SPDX-License-Identifier: AGPL-3.0-or-later
import '@fontsource/atkinson-hyperlegible-next/400.css';
import '@fontsource/atkinson-hyperlegible-next/700.css';
import './estil.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { avisosEnElNostreIdioma } from './lib/validacio';
import { detectaPlataforma } from './lib/fitxers';
import { carregaVista } from './lib/vista.svelte';

avisosEnElNostreIdioma();
// La mida de la lletra i el contrast, des del primer moment
carregaVista();

// Primer se sap si és un mòbil (canvien uns quants botons), després es mostra
detectaPlataforma().finally(() => mount(App, { target: document.getElementById('app')! }));
