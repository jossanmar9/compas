// Compàs: Gestió lliure per a associacions — nucli en Rust
// Copyright (C) 2026 José Vicente Sanjuan
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// El nucli fa tota la feina (base de dades, entrada, permisos, validacions) i l'app (Tauri) només el crida.
// La base de dades és la mateixa que la de la versió PHP: les dues poden obrir les mateixes dades.

pub mod associacio;
pub mod banc;
pub mod caixa;
pub mod cerca;
pub mod configuracio;
pub mod copies;
pub mod db;
pub mod desfer;
pub mod documents;
pub mod economia;
pub mod entitats;
pub mod error;
pub mod escola;
pub mod fulls;
pub mod importacio;
pub mod informes;
pub mod loteria;
pub mod pagines;
pub mod persones;
pub mod pressupost;
pub mod rgpd;
pub mod socis;
pub mod textos;
pub mod usuaris;
pub mod xifrat;
pub mod xlsx;

pub use error::{Error, Result};

use rand::Rng;
use regex::Regex;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use textos::Textos;

pub const VERSIO: &str = env!("CARGO_PKG_VERSION");
pub const MIN_CONTRASENYA: usize = 8;
pub const MAJORIA_EDAT: i32 = 18;
pub const PER_PAGINA: i64 = 50;
const CODI_ALFABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789"; // sense 0/O ni 1/I
/// Després de 5 intents fallits, 30 segons sense poder entrar (com la versió PHP)
const MAX_INTENTS: i64 = 5;
const BLOQUEIG_SEGONS: i64 = 30;

#[derive(Debug, Clone, Serialize)]
pub struct Usuari {
    pub id: i64,
    pub usuari: String,
    pub idioma: Option<String>,
    pub rols: Vec<String>,
    pub capacitats: HashSet<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConfiguracioInicial {
    pub entitat: String,
    pub tipus_entitat: String,
    pub idioma: String,
    pub usuari: String,
    pub contrasenya: String,
    pub contrasenya2: String,
    pub accepta_avis: bool,
}

/// Estat general per a la interfície
#[derive(Debug, Clone, Serialize)]
pub struct Estat {
    pub installat: bool,
    pub entitat: Option<String>,
    pub tipus_entitat: String,
    pub idioma: String,
    pub usuari: Option<Usuari>,
    pub versio: String,
    /// Mode bàsic: el menú amaga el que una entitat menuda no fa servir (remeses, mandats, pressupost…)
    pub basic: bool,
    /// Són les dades d'exemple («Prova-ho amb dades d'exemple»)
    pub exemple: bool,
}

pub struct Compas {
    pub(crate) conn: Connection,
    usuari: Option<Usuari>,
    idioma_triat: Option<String>,
    /// On és la base de dades (None: en memòria, per a les proves). La carpeta de dades és la que la conté.
    fitxer: Option<PathBuf>,
    /// Per a desfer l'última cosa esborrada o donada de baixa (vegeu desfer.rs)
    pub(crate) desfer: Option<desfer::PuntDesfer>,
}

impl Compas {
    pub fn obri(fitxer: &Path) -> Result<Self> {
        if let Some(d) = fitxer.parent() {
            std::fs::create_dir_all(d)?;
        }
        Ok(Compas {
            conn: db::obri(fitxer)?,
            usuari: None,
            idioma_triat: None,
            fitxer: Some(fitxer.to_path_buf()),
            desfer: None,
        })
    }

    pub fn en_memoria() -> Result<Self> {
        Ok(Compas {
            conn: db::en_memoria()?,
            usuari: None,
            idioma_triat: None,
            fitxer: None,
            desfer: None,
        })
    }

    /// La carpeta de dades (la de compas.db): còpies, logotip…
    pub fn dades(&self) -> Result<PathBuf> {
        self.fitxer
            .as_ref()
            .and_then(|f| f.parent().map(Path::to_path_buf))
            .ok_or_else(|| Error::Fitxer("sense carpeta de dades".into()))
    }

    pub fn fitxer(&self) -> Option<&Path> {
        self.fitxer.as_deref()
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    pub fn config(&self, clau: &str) -> Result<Option<String>> {
        db::config(&self.conn, clau)
    }

    pub fn tipus_entitat(&self) -> String {
        self.config("tipus_entitat")
            .ok()
            .flatten()
            .unwrap_or_else(|| "societat_musical".into())
    }

    /// Idioma: el que ha triat la persona, el seu, el de l'entitat o el valencià
    pub fn idioma(&self) -> &'static str {
        let l = self
            .idioma_triat
            .clone()
            .or_else(|| self.usuari.as_ref().and_then(|u| u.idioma.clone()))
            .or_else(|| self.config("idioma").ok().flatten())
            .unwrap_or_else(|| "ca".into());
        textos::idioma_valid(&l)
    }

    pub fn tria_idioma(&mut self, l: &str) {
        self.idioma_triat = Some(textos::idioma_valid(l).to_string());
    }

    pub fn textos(&self) -> Textos {
        Textos::new(self.idioma(), &self.tipus_entitat())
    }

    pub fn t(&self, clau: &str) -> String {
        self.textos().t(clau)
    }

    pub fn tf(&self, clau: &str, args: &[&str]) -> String {
        self.textos().tf(clau, args)
    }

    pub fn installat(&self) -> Result<bool> {
        Ok(self.conn.query_row("SELECT COUNT(*) FROM usuaris", [], |r| r.get::<_, i64>(0))? > 0)
    }

    pub fn estat(&self) -> Result<Estat> {
        Ok(Estat {
            installat: self.installat()?,
            entitat: self.config("societat_nom")?,
            tipus_entitat: self.tipus_entitat(),
            idioma: self.idioma().to_string(),
            usuari: self.usuari.clone(),
            versio: VERSIO.to_string(),
            basic: self.config("mode_basic")?.is_some_and(|v| v == "1"),
            exemple: self.config("dades_exemple")?.is_some_and(|v| v == "1"),
        })
    }

    /* ---------------- Permisos ---------------- */

    pub fn usuari(&self) -> Option<&Usuari> {
        self.usuari.as_ref()
    }

    pub(crate) fn posa_usuari(&mut self, u: Option<Usuari>) {
        self.usuari = u;
    }

    pub fn pot(&self, capacitat: &str) -> bool {
        self.usuari.as_ref().is_some_and(|u| u.capacitats.contains(capacitat))
    }

    pub(crate) fn requereix(&self, capacitat: &str) -> Result<&Usuari> {
        let u = self.usuari.as_ref().ok_or_else(|| Error::SenseSessio(self.t("err.sessio")))?;
        if !u.capacitats.contains(capacitat) {
            return Err(Error::NoPermes(self.t("err.permis")));
        }
        Ok(u)
    }

    pub(crate) fn audita(&self, accio: &str, entitat: Option<&str>, id: Option<i64>, detall: Option<&str>) -> Result<()> {
        let (uid, nom) = match &self.usuari {
            Some(u) => (Some(u.id), Some(u.usuari.clone())),
            None => (None, None),
        };
        self.conn.execute(
            "INSERT INTO auditoria(usuari_id, usuari, accio, entitat, element_id, detall) VALUES(?,?,?,?,?,?)",
            params![uid, nom, accio, entitat, id, detall],
        )?;
        Ok(())
    }

    pub(crate) fn carrega_usuari(&self, id: i64) -> Result<Usuari> {
        let (usuari, idioma): (String, Option<String>) =
            self.conn.query_row("SELECT usuari, idioma FROM usuaris WHERE id = ?", [id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?;
        let mut st = self
            .conn
            .prepare("SELECT r.clau FROM usuari_rols ur JOIN rols r ON r.id = ur.rol_id WHERE ur.usuari_id = ?")?;
        let rols: Vec<String> = st.query_map([id], |r| r.get(0))?.collect::<std::result::Result<_, _>>()?;
        let mut st = self.conn.prepare(
            "SELECT DISTINCT rc.capacitat FROM usuari_rols ur JOIN rol_capacitats rc ON rc.rol_id = ur.rol_id WHERE ur.usuari_id = ?",
        )?;
        let capacitats = st.query_map([id], |r| r.get(0))?.collect::<std::result::Result<_, _>>()?;
        Ok(Usuari {
            id,
            usuari,
            idioma,
            rols,
            capacitats,
        })
    }

    /* ---------------- Configuració inicial ---------------- */

    /// Crea l'entitat i l'administrador/a. Torna el codi de recuperació, que només es mostra esta vegada.
    pub fn configura(&mut self, c: &ConfiguracioInicial) -> Result<String> {
        if self.installat()? {
            return Err(Error::validacio(None, self.t("err.ja_installat")));
        }
        self.tria_idioma(&c.idioma);
        let idioma = textos::idioma_valid(&c.idioma);
        let entitat = c.entitat.trim();
        if entitat.is_empty() {
            return Err(Error::validacio(Some("entitat"), self.t("err.dades_inicials")));
        }
        if !nom_usuari_valid(&c.usuari) {
            return Err(Error::validacio(Some("usuari"), self.t("err.nom_usuari")));
        }
        self.valida_contrasenya(&c.contrasenya, &c.contrasenya2)?;
        if !c.accepta_avis {
            return Err(Error::validacio(Some("accepta_avis"), self.t("avis_resp.cal_acceptar")));
        }
        let paquet = textos::paquet(idioma);
        let tipus = if paquet.tipus.contains_key(&c.tipus_entitat) {
            c.tipus_entitat.as_str()
        } else {
            "societat_musical"
        };
        let info = &paquet.tipus[tipus];

        let tx = self.conn.unchecked_transaction()?;
        db::desa_config(&tx, "societat_nom", Some(entitat))?;
        db::desa_config(&tx, "idioma", Some(idioma))?;
        // El tipus d'entitat: mòduls, mes d'inici de l'exercici i categories d'edat (com aplica_tipus de PHP)
        db::desa_config(&tx, "tipus_entitat", Some(tipus))?;
        let desactivats = info.moduls_desactivats.join(",");
        db::desa_config(
            &tx,
            "moduls_desactivats",
            if desactivats.is_empty() { None } else { Some(&desactivats) },
        )?;
        db::desa_config(&tx, "mes_exercici", Some(&info.mes_exercici.to_string()))?;
        if tx.query_row("SELECT COUNT(*) FROM categories", [], |r| r.get::<_, i64>(0))? == 0 {
            for (i, cat) in info.categories.iter().enumerate() {
                tx.execute(
                    "INSERT INTO categories(nom, edat_min, edat_max, ordre) VALUES(?, ?, ?, ?)",
                    params![cat.nom, cat.edat_min, cat.edat_max, (i as i64 + 1) * 10],
                )?;
            }
        }
        db::sembra_tipus_socis(&tx, idioma)?;
        db::sembra_formes_pagament(&tx, idioma)?;
        db::sembra_categories_caixa(&tx)?;
        let ara = chrono::Local::now().format("%Y-%m-%d %H:%M").to_string();
        db::desa_config(&tx, "avis_responsabilitat", Some(&format!("{ara}|{}", c.usuari)))?;
        tx.execute(
            "INSERT INTO usuaris(usuari, contrasenya, idioma) VALUES(?, ?, ?)",
            params![c.usuari, hash_contrasenya(&c.contrasenya)?, idioma],
        )?;
        let id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO usuari_rols(usuari_id, rol_id) SELECT ?, id FROM rols WHERE clau = 'admin'",
            [id],
        )?;
        let codi = genera_codi_recuperacio(&tx)?;
        tx.commit()?;
        self.usuari = Some(self.carrega_usuari(id)?);
        self.audita("instal·lacio", None, None, Some(entitat))?;
        Ok(codi)
    }

    pub fn valida_contrasenya(&self, c1: &str, c2: &str) -> Result<()> {
        if c1.chars().count() < MIN_CONTRASENYA {
            return Err(Error::validacio(
                Some("contrasenya"),
                self.tf("err.contrasenya_curta", &[&MIN_CONTRASENYA.to_string()]),
            ));
        }
        if c1 != c2 {
            return Err(Error::validacio(Some("contrasenya2"), self.t("err.contrasenyes")));
        }
        Ok(())
    }

    /* ---------------- Entrada ---------------- */

    pub fn entra(&mut self, usuari: &str, contrasenya: &str) -> Result<Usuari> {
        let ara = chrono::Local::now().timestamp();
        let intents: i64 = self.config("entrada_fallides")?.and_then(|v| v.parse().ok()).unwrap_or(0);
        let darrer: i64 = self.config("entrada_darrer")?.and_then(|v| v.parse().ok()).unwrap_or(0);
        if intents >= MAX_INTENTS && ara - darrer < BLOQUEIG_SEGONS {
            return Err(Error::validacio(None, self.t("err.massa_intents")));
        }
        let fila: Option<(i64, String)> = if nom_usuari_valid(usuari) {
            self.conn
                .query_row(
                    "SELECT id, contrasenya FROM usuaris WHERE usuari = ? AND actiu = 1",
                    [usuari],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?
        } else {
            None
        };
        if let Some((id, resum)) = fila {
            if verifica_contrasenya(contrasenya, &resum) {
                db::desa_config(&self.conn, "entrada_fallides", None)?;
                self.conn
                    .execute("UPDATE usuaris SET ultim_acces = datetime('now','localtime') WHERE id = ?", [id])?;
                let u = self.carrega_usuari(id)?;
                self.usuari = Some(u.clone());
                self.idioma_triat = None;
                self.audita("entrada", None, None, None)?;
                return Ok(u);
            }
        }
        db::desa_config(
            &self.conn,
            "entrada_fallides",
            Some(&(if intents >= MAX_INTENTS { 1 } else { intents + 1 }).to_string()),
        )?;
        db::desa_config(&self.conn, "entrada_darrer", Some(&ara.to_string()))?;
        let nom: String = usuari.chars().take(60).collect();
        self.conn.execute(
            "INSERT INTO auditoria(accio, usuari, detall) VALUES('entrada_fallida', ?, 'app')",
            [nom],
        )?;
        Err(Error::validacio(None, self.t("err.entrada")))
    }

    pub fn surt(&mut self) -> Result<()> {
        if self.usuari.is_some() {
            self.audita("eixida", None, None, None)?;
        }
        self.usuari = None;
        Ok(())
    }

    /// Canvia la contrasenya de qui ha entrat (cal l'actual)
    pub fn canvia_contrasenya(&mut self, actual: &str, nova: &str, nova2: &str) -> Result<()> {
        let id = self.usuari.as_ref().ok_or_else(|| Error::SenseSessio(self.t("err.sessio")))?.id;
        let resum: String = self
            .conn
            .query_row("SELECT contrasenya FROM usuaris WHERE id = ?", [id], |r| r.get(0))?;
        if !verifica_contrasenya(actual, &resum) {
            return Err(Error::validacio(Some("actual"), self.t("err.contrasenya_actual")));
        }
        self.valida_contrasenya(nova, nova2)?;
        self.conn.execute(
            "UPDATE usuaris SET contrasenya = ? WHERE id = ?",
            params![hash_contrasenya(nova)?, id],
        )?;
        self.audita("contrasenya", None, None, None)
    }
}

/// Xifres per a la pantalla d'inici
#[derive(Debug, Clone, Serialize)]
pub struct Resum {
    pub persones: i64,
    pub incompletes: i64,
    pub socis: i64,
    pub altes_any: i64,
    pub baixes_any: i64,
    pub imatge_pendent: i64,
}

impl Compas {
    pub fn resum(&self) -> Result<Resum> {
        self.requereix("persones.view")?;
        let n = |sql: &str| -> Result<i64> { Ok(self.conn.query_row(sql, [], |r| r.get(0))?) };
        let any = &avui()[..4];
        Ok(Resum {
            persones: n("SELECT COUNT(*) FROM persones WHERE actiu = 1")?,
            incompletes: n(&format!("SELECT COUNT(*) FROM persones t WHERE t.actiu = 1 AND {}", persones::INCOMPLETA_SQL))?,
            socis: n("SELECT COUNT(*) FROM socis WHERE estat = 'actiu'")?,
            altes_any: n(&format!("SELECT COUNT(*) FROM socis WHERE substr(data_alta, 1, 4) = '{any}'"))?,
            baixes_any: n(&format!("SELECT COUNT(*) FROM socis WHERE estat = 'baixa' AND substr(data_baixa, 1, 4) = '{any}'"))?,
            imatge_pendent: n("SELECT COUNT(*) FROM persones WHERE consentiment_imatge = 'pendent' AND id IN (SELECT persona_id FROM alumnes WHERE estat = 'actiu')")?,
        })
    }
}

/// Comprova que un fitxer és una base de dades de Compàs amb algun usuari (abans d'obrir-la com a pròpia)
pub fn es_base_de_dades_compas(fitxer: &Path) -> bool {
    let Ok(c) = Connection::open_with_flags(fitxer, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY) else {
        return false;
    };
    c.query_row("SELECT COUNT(*) FROM usuaris", [], |r| r.get::<_, i64>(0))
        .map(|n| n > 0)
        .unwrap_or(false)
        && c.query_row("SELECT COUNT(*) FROM config", [], |r| r.get::<_, i64>(0)).is_ok()
}

pub fn nom_usuari_valid(nom: &str) -> bool {
    Regex::new(r"^[a-zA-Z0-9._-]{3,40}$").unwrap().is_match(nom)
}

/// Resum compatible amb password_hash() de PHP ($2y$, bcrypt)
pub fn hash_contrasenya(c: &str) -> Result<String> {
    bcrypt::hash_with_result(c, 10)
        .map(|h| h.format_for_version(bcrypt::Version::TwoY))
        .map_err(|e| Error::Bd(e.to_string()))
}

pub fn verifica_contrasenya(c: &str, resum: &str) -> bool {
    bcrypt::verify(c, resum).unwrap_or(false)
}

/// 16 caràcters en grups de 4; només se'n guarda el resum (com genera_codi_recuperacio de PHP)
pub(crate) fn genera_codi_recuperacio(conn: &Connection) -> Result<String> {
    let mut rng = rand::rngs::OsRng;
    let codi: String = (0..16)
        .map(|_| CODI_ALFABET[rng.gen_range(0..CODI_ALFABET.len())] as char)
        .collect();
    db::desa_config(conn, "codi_recuperacio", Some(&hash_contrasenya(&codi)?))?;
    db::desa_config(
        conn,
        "codi_recuperacio_data",
        Some(&chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()),
    )?;
    Ok(codi
        .as_bytes()
        .chunks(4)
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect::<Vec<_>>()
        .join("-"))
}

/// Text net: sense espais als extrems, i buit → None
pub(crate) fn net(v: &Option<String>) -> Option<String> {
    v.as_ref().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub(crate) fn avui() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Data AAAA-MM-DD vàlida
pub(crate) fn data_valida(d: &str) -> bool {
    chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok() && d.len() == 10
}

/// Resultat d'un llistat per pàgines
#[derive(Debug, Clone, Serialize)]
pub struct Pagina<T> {
    pub files: Vec<T>,
    pub total: i64,
    pub pagina: i64,
    pub per_pagina: i64,
    /// Suma de la columna d'imports (si la llista en té)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suma: Option<f64>,
}
