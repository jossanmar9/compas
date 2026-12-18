// Compàs — interfície (Svelte). Les dades i les regles són al nucli de Rust; ací només es mostren.
// SPDX-License-Identifier: AGPL-3.0-or-later
import '@fontsource/atkinson-hyperlegible-next/400.css';
import '@fontsource/atkinson-hyperlegible-next/700.css';
import './estil.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { avisosEnElNostreIdioma } from './lib/validacio';

avisosEnElNostreIdioma();

mount(App, { target: document.getElementById('app')! });
