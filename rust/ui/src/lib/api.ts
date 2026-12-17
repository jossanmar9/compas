// Les ordres del nucli (src/lib.rs de l'app). Cada error arriba com { tipus, camp, missatge }.
// SPDX-License-Identifier: AGPL-3.0-or-later
import { invoke } from '@tauri-apps/api/core';

export interface ErrorCompas {
  tipus: 'validacio' | 'no_permes' | 'no_trobat' | 'sense_sessio' | 'bd' | 'fitxer';
  camp: string | null;
  missatge: string;
}

export interface Usuari {
  id: number;
  usuari: string;
  idioma: string | null;
  rols: string[];
  capacitats: string[];
}

export interface Estat {
  installat: boolean;
  entitat: string | null;
  tipus_entitat: string;
  idioma: string;
  usuari: Usuari | null;
  versio: string;
}

export interface Persona {
  id?: number | null;
  nom?: string | null;
  cognoms?: string | null;
  data_naixement?: string | null;
  document?: string | null;
  telefon?: string | null;
  email?: string | null;
  adreca?: string | null;
  codi_postal?: string | null;
  poblacio?: string | null;
  provincia?: string | null;
  observacions?: string | null;
  consentiment_imatge?: string | null;
  consentiment_data?: string | null;
  actiu?: boolean | null;
}

export interface Perfil {
  tipus: 'socis' | 'alumnes' | 'professors';
  id: number;
  estat: string | null;
  detall: string | null;
}

export interface PersonaFitxa extends Persona {
  nom_complet: string;
  edat: number | null;
  major_edat: boolean;
  categoria: string | null;
  falten: string[];
  perfils: Perfil[];
  creat: string | null;
  modificat: string | null;
}

export interface Soci {
  id?: number | null;
  persona_id?: number | null;
  numero?: string | null;
  tipus?: string | null;
  data_alta?: string | null;
  data_baixa?: string | null;
  estat?: string | null;
  observacions?: string | null;
}

export interface SociFitxa extends Soci {
  persona: string;
  tipus_nom: string | null;
  telefon: string | null;
  email: string | null;
}

export interface TipusSoci {
  id: number;
  nom: string;
  estat: string;
}

export interface Pagina<T> {
  files: T[];
  total: number;
  pagina: number;
  per_pagina: number;
}

export interface Resum {
  persones: number;
  incompletes: number;
  socis: number;
  altes_any: number;
  baixes_any: number;
  imatge_pendent: number;
}

export interface OpcioTipus {
  clau: string;
  nom: string;
  descripcio: string;
}

export interface ConfiguracioInicial {
  entitat: string;
  tipus_entitat: string;
  idioma: string;
  usuari: string;
  contrasenya: string;
  contrasenya2: string;
  accepta_avis: boolean;
}

export interface UsuariFila {
  id: number;
  usuari: string;
  rol: string;
  actiu: boolean;
  idioma: string | null;
  ultim_acces: string | null;
}

export interface DadesUsuari {
  id?: number | null;
  usuari: string;
  rol: string;
  actiu: boolean;
  idioma: string | null;
  contrasenya?: string | null;
  contrasenya2?: string | null;
}

export interface EstatCodi {
  te_codi: boolean;
  data: string | null;
}

export interface Copia {
  nom: string;
  tipus: string;
  mida: number;
}

export interface EstatCopies {
  ultima: string | null;
  externa: string | null;
  ultima_externa: string | null;
  error_externa: string | null;
  mesos: number;
  xifrat: boolean;
  carpeta: string;
  mida_copies: number;
  copies: Copia[];
  pot_restaurar: boolean;
}

export interface ConfigCopies {
  externa: string | null;
  mesos: number;
  xifra: boolean;
  contrasenya: string | null;
  contrasenya2: string | null;
}

export interface Configuracio {
  valors: Record<string, string>;
  idioma: string;
  tipus_entitat: string;
  mes_exercici: number;
  aplica_moduls: boolean;
}

export interface Modul {
  clau: string;
  actiu: boolean;
}

export interface InfoSistema {
  versio: string;
  sqlite: string;
  carpeta: string;
  mida_bd: number;
}

/* ---------- Entitats genèriques ---------- */

export type Valor = string | number | boolean | null;
export type Fila = Record<string, Valor>;

export type TipusCamp =
  | { tipus: 'text' | 'textarea' | 'number' | 'decimal' | 'date' | 'time' | 'bool' | 'dia' }
  | { tipus: 'select'; valor: string[] }
  | { tipus: 'ref'; valor: string };

export interface CampEsquema {
  nom: string;
  etiqueta: string;
  tipus: TipusCamp;
  req: boolean;
  llista: boolean;
  ajuda: string | null;
  defecte: Valor;
  opcions: [Valor, string][];
}

export interface Esquema {
  nom: string;
  titol: string;
  titol1: string;
  camps: CampEsquema[];
  filtres: [string, string][];
  /** [entitat filla, camp que apunta ací, títol] */
  fills: [string, string, string][];
  persona: boolean;
  pot_editar: boolean;
  /** Columnes calculades: [nom, etiqueta] */
  extres: [string, string][];
}

export interface FiltreLlista {
  cerca?: string;
  filtre?: string;
  pagina?: number;
  pare?: [string, number];
  totes?: boolean;
}

/* ---------- Escola ---------- */

export interface Opcio { id: number; nom: string }
export interface Nota { alumne_id: number; alumne: string; nota: string | null; observacions: string | null }
export interface FullNotes { grups: Opcio[]; grup: number | null; curs_id: number | null; periodes: Opcio[]; periode: number | null; notes: Nota[] }
export interface Sessio { dia: number; hora_inici: string; hora_fi: string; grup_id: number; assignatura: string; grup: string; professor: string | null; aula: string | null }
export interface Horari { dies: [number, string, Sessio[]][]; buit: boolean }
export interface OpcionsButlleti { periodes: Opcio[]; grups: Opcio[]; alumnes: Opcio[]; peu: string }
export interface DemandaButlleti { curs: number; periode: number | null; ambit: string; grup: number | null; alumne: number | null; peu: string | null }
export interface Butlleti { nom: string; data_naixement: string | null; nia: string | null; files: { assignatura: string; grup: string; professor: string | null; notes: (string | null)[] }[]; observacions: [string, string][] }
export interface Butlletins { curs: string; periode: string; periodes: string[]; actual: number | null; peu: string; entitat: string; dades_entitat: string[]; avui: string; butlletins: Butlleti[] }
export interface GrupAlta { id: number; assignatura: string; nom: string; horari: [number, string][]; alumnes: number }
export interface PreparaAlta { curs: Opcio | null; grups: GrupAlta[]; persona: Opcio | null; persona_naixement: string | null; ja_alumne: number | null }
export interface DadesAlta {
  persona_id: number | null;
  alumne: Persona;
  nia: string | null;
  tutor_mode: string;
  tutor_id: number | null;
  tutor: Persona;
  relacio: string;
  mateixa_casa: boolean;
  grups: number[];
  data_alta: string | null;
}
export interface PreparaPas { curs: string; nom: string; data_inici: string | null; data_fi: string | null; periodes: number; grups: number; horaris: number; matricules: number }
export interface DadesPas { nom: string; data_inici: string | null; data_fi: string | null; periodes: boolean; grups: boolean; professors: boolean; horaris: boolean; matricules: boolean; actual: boolean; tanca: boolean }

export const api = {
  estat: () => invoke<Estat>('estat'),
  textos: () => invoke<Record<string, string>>('textos'),
  triaIdioma: (idioma: string) => invoke<Estat>('tria_idioma', { idioma }),
  tipusEntitat: () => invoke<OpcioTipus[]>('tipus_entitat'),
  configura: (dades: ConfiguracioInicial) => invoke<string>('configura', { dades }),
  entra: (usuari: string, contrasenya: string) => invoke<Usuari>('entra', { usuari, contrasenya }),
  surt: () => invoke<void>('surt'),
  canviaContrasenya: (actual: string, nova: string, nova2: string) => invoke<void>('canvia_contrasenya', { actual, nova, nova2 }),
  resum: () => invoke<Resum>('resum'),
  persones: (filtre: { cerca?: string; filtre?: string; pagina?: number }) => invoke<Pagina<PersonaFitxa>>('persones', { filtre }),
  persona: (id: number) => invoke<PersonaFitxa>('persona', { id }),
  desaPersona: (persona: Persona) => invoke<number>('desa_persona', { persona }),
  eliminaPersona: (id: number) => invoke<void>('elimina_persona', { id }),
  semblants: (persona: Persona) => invoke<PersonaFitxa[]>('persones_semblants', { persona }),
  socis: (filtre: { cerca?: string; estat?: string; tipus?: string; pagina?: number }) => invoke<Pagina<SociFitxa>>('socis', { filtre }),
  soci: (id: number) => invoke<SociFitxa>('soci', { id }),
  sociDe: (personaId: number) => invoke<SociFitxa | null>('soci_de', { personaId }),
  desaSoci: (soci: Soci) => invoke<number>('desa_soci', { soci }),
  baixaSoci: (id: number, data?: string) => invoke<void>('baixa_soci', { id, data: data ?? null }),
  eliminaSoci: (id: number) => invoke<void>('elimina_soci', { id }),
  tipusSocis: () => invoke<TipusSoci[]>('tipus_socis'),
  seguentNumero: () => invoke<string>('seguent_numero_soci'),
  importaDades: (fitxer: string) => invoke<Estat>('importa_dades', { fitxer }),
  carpetaDades: () => invoke<string>('carpeta_dades'),
  // Usuaris i recuperació
  usuaris: () => invoke<UsuariFila[]>('usuaris'),
  desaUsuari: (usuari: DadesUsuari) => invoke<number>('desa_usuari', { usuari }),
  eliminaUsuari: (id: number) => invoke<void>('elimina_usuari', { id }),
  estatCodi: () => invoke<EstatCodi>('estat_codi'),
  generaCodi: () => invoke<string>('genera_codi'),
  fitxerRecuperacio: () => invoke<boolean>('fitxer_recuperacio'),
  recuperaAcces: (dades: { usuari: string; codi: string | null; contrasenya: string; contrasenya2: string }) =>
    invoke<string>('recupera_acces', { dades }),
  // Còpies de seguretat
  estatCopies: () => invoke<EstatCopies>('estat_copies'),
  fesCopia: () => invoke<[string, string | null]>('fes_copia'),
  desaCopiaA: (desti: string) => invoke<void>('desa_copia_a', { desti }),
  eliminaCopia: (nom: string) => invoke<void>('elimina_copia', { nom }),
  configuraCopies: (config: ConfigCopies) => invoke<void>('configura_copies', { config }),
  restauraFitxer: (fitxer: string, contrasenya: string | null) => invoke<void>('restaura_fitxer', { fitxer, contrasenya }),
  restauraCopia: (nom: string) => invoke<void>('restaura_copia', { nom }),
  esXifrat: (fitxer: string) => invoke<boolean>('es_xifrat', { fitxer }),
  // Configuració
  configuracio: () => invoke<Configuracio>('configuracio'),
  desaConfiguracio: (config: Configuracio) => invoke<Estat>('desa_configuracio', { config }),
  moduls: () => invoke<Modul[]>('moduls'),
  desaModuls: (actius: string[]) => invoke<void>('desa_moduls', { actius }),
  logo: () => invoke<string | null>('logo'),
  desaLogo: (fitxer: string) => invoke<void>('desa_logo', { fitxer }),
  esborraLogo: () => invoke<void>('esborra_logo'),
  infoSistema: () => invoke<InfoSistema>('info_sistema'),
  // Entitats genèriques
  esquema: (entitat: string) => invoke<Esquema>('esquema', { entitat }),
  llista: (entitat: string, filtre: FiltreLlista) => invoke<Pagina<Fila>>('llista', { entitat, filtre }),
  fila: (entitat: string, id: number) => invoke<Fila>('fila', { entitat, id }),
  desaFila: (entitat: string, id: number | null, dades: Fila) => invoke<number>('desa_fila', { entitat, id, dades }),
  eliminaFila: (entitat: string, id: number) => invoke<void>('elimina_fila', { entitat, id }),
  opcionsRef: (entitat: string) => invoke<[number, string][]>('opcions_ref', { entitat }),
  cursActual: () => invoke<number | null>('curs_actual'),
  // Escola
  fullNotes: (grup: number | null, periode: number | null) => invoke<FullNotes>('full_notes', { grup, periode }),
  desaNotes: (grup: number, periode: number, notes: Nota[]) => invoke<void>('desa_notes', { grup, periode, notes }),
  horari: (curs: number | null, professor: number | null, aula: number | null) => invoke<Horari>('horari', { curs, professor, aula }),
  opcionsButlleti: (curs: number) => invoke<OpcionsButlleti>('opcions_butlleti', { curs }),
  butlletins: (demanda: DemandaButlleti) => invoke<Butlletins>('butlletins', { demanda }),
  preparaAlta: (persona: number | null) => invoke<PreparaAlta>('prepara_alta', { persona }),
  altaAlumne: (dades: DadesAlta) => invoke<{ alumne_id: number; missatge: string }>('alta_alumne', { dades }),
  preparaPasCurs: (curs: number) => invoke<PreparaPas>('prepara_pas_curs', { curs }),
  passaCurs: (curs: number, dades: DadesPas) => invoke<{ curs_id: number; missatge: string }>('passa_curs', { curs, dades }),
};

/** Normalitza qualsevol error (també els que no venen del nucli) */
export function comError(e: unknown): ErrorCompas {
  if (e && typeof e === 'object' && 'missatge' in e) return e as ErrorCompas;
  return { tipus: 'bd', camp: null, missatge: String(e) };
}
