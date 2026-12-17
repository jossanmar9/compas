// Usuaris del programa, rols i recuperació de l'accés (com src/pages/admin.php i recuperacio.php)
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::{db, genera_codi_recuperacio, hash_contrasenya, net, nom_usuari_valid, verifica_contrasenya, Compas, Error, Result};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

pub const ROLS: [&str; 3] = ["admin", "administratiu", "consultor"];
/// Recuperació sense codi: un fitxer «recupera-acces» a la carpeta de dades, vàlid una hora
pub const FITXER_RECUPERACIO: &str = "recupera-acces";
pub const RECUPERACIO_MINUTS: u64 = 60;
const RECUPERACIO_INTENTS: i64 = 5;
const RECUPERACIO_ESPERA: i64 = 60;

#[derive(Debug, Clone, Serialize)]
pub struct UsuariFila {
    pub id: i64,
    pub usuari: String,
    pub rol: String,
    pub actiu: bool,
    pub idioma: Option<String>,
    pub ultim_acces: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct DadesUsuari {
    pub id: Option<i64>,
    pub usuari: String,
    pub rol: String,
    pub actiu: bool,
    pub idioma: Option<String>,
    /// Buida en una edició: no es canvia
    pub contrasenya: Option<String>,
    pub contrasenya2: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EstatCodi {
    pub te_codi: bool,
    pub data: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Recuperacio {
    pub usuari: String,
    pub codi: Option<String>,
    pub contrasenya: String,
    pub contrasenya2: String,
}

impl Compas {
    pub fn usuaris(&self) -> Result<Vec<UsuariFila>> {
        self.requereix("usuaris.manage")?;
        let mut st = self.conn.prepare(
            "SELECT u.id, u.usuari, (SELECT r.clau FROM usuari_rols ur JOIN rols r ON r.id = ur.rol_id WHERE ur.usuari_id = u.id ORDER BY r.id LIMIT 1), \
             u.actiu, u.idioma, u.ultim_acces FROM usuaris u ORDER BY u.usuari COLLATE NOCASE",
        )?;
        let v = st
            .query_map([], |r| {
                Ok(UsuariFila {
                    id: r.get(0)?,
                    usuari: r.get(1)?,
                    rol: r.get::<_, Option<String>>(2)?.unwrap_or_else(|| "administratiu".into()),
                    actiu: r.get::<_, i64>(3)? != 0,
                    idioma: r.get(4)?,
                    ultim_acces: r.get(5)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        Ok(v)
    }

    /// Hi ha d'haver sempre algun usuari actiu que puga gestionar usuaris
    fn queda_administrador(&self) -> Result<bool> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM usuaris u JOIN usuari_rols ur ON ur.usuari_id = u.id JOIN rol_capacitats rc ON rc.rol_id = ur.rol_id \
             WHERE u.actiu = 1 AND rc.capacitat = 'usuaris.manage'",
            [],
            |r| r.get::<_, i64>(0),
        )? > 0)
    }

    fn rol_usuari(&self, id: i64) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row(
                "SELECT r.clau FROM usuari_rols ur JOIN rols r ON r.id = ur.rol_id WHERE ur.usuari_id = ? ORDER BY r.id LIMIT 1",
                [id],
                |r| r.get(0),
            )
            .optional()?)
    }

    pub fn desa_usuari(&mut self, d: &DadesUsuari) -> Result<i64> {
        self.requereix("usuaris.manage")?;
        let nom = d.usuari.trim();
        if !nom_usuari_valid(nom) {
            return Err(Error::validacio(Some("usuari"), self.t("err.nom_usuari")));
        }
        let repetit: bool = self
            .conn
            .query_row("SELECT 1 FROM usuaris WHERE usuari = ? AND id IS NOT ?", params![nom, d.id], |_| {
                Ok(true)
            })
            .optional()?
            .unwrap_or(false);
        if repetit {
            return Err(Error::validacio(Some("usuari"), self.t("err.usuari_repetit")));
        }
        let c1 = net(&d.contrasenya);
        if d.id.is_none() || c1.is_some() {
            self.valida_contrasenya(c1.as_deref().unwrap_or(""), d.contrasenya2.as_deref().unwrap_or(""))?;
        }
        let rol = if ROLS.contains(&d.rol.as_str()) {
            d.rol.as_str()
        } else {
            "administratiu"
        };
        let idioma = d.idioma.as_deref().filter(|l| *l == "ca" || *l == "es");
        let tx = self.conn.unchecked_transaction()?;
        let id = match d.id {
            Some(id) => {
                if tx.execute(
                    "UPDATE usuaris SET usuari = ?, actiu = ?, idioma = ? WHERE id = ?",
                    params![nom, d.actiu as i64, idioma, id],
                )? == 0
                {
                    return Err(Error::NoTrobat(self.t("err.no_trobat")));
                }
                if let Some(c) = &c1 {
                    tx.execute("UPDATE usuaris SET contrasenya = ? WHERE id = ?", params![hash_contrasenya(c)?, id])?;
                }
                id
            }
            None => {
                tx.execute(
                    "INSERT INTO usuaris(usuari, contrasenya, actiu, idioma) VALUES(?,?,?,?)",
                    params![nom, hash_contrasenya(c1.as_deref().unwrap_or(""))?, d.actiu as i64, idioma],
                )?;
                tx.last_insert_rowid()
            }
        };
        tx.execute("DELETE FROM usuari_rols WHERE usuari_id = ?", [id])?;
        tx.execute(
            "INSERT INTO usuari_rols(usuari_id, rol_id) SELECT ?, id FROM rols WHERE clau = ?",
            params![id, rol],
        )?;
        if !self.queda_administrador()? {
            return Err(Error::validacio(Some("rol"), self.t("err.ultim_admin")));
        }
        tx.commit()?;
        let detall = format!("{nom}{}", if c1.is_some() && d.id.is_some() { " (contrasenya)" } else { "" });
        self.audita(
            if d.id.is_some() { "modifica" } else { "crea" },
            Some("usuaris"),
            Some(id),
            Some(&detall),
        )?;
        // Si s'ha canviat a si mateix, s'actualitzen els seus permisos
        if self.usuari().is_some_and(|u| u.id == id) {
            let u = self.carrega_usuari(id)?;
            self.posa_usuari(Some(u));
        }
        Ok(id)
    }

    pub fn elimina_usuari(&mut self, id: i64) -> Result<()> {
        let propi = self.requereix("usuaris.manage")?.id;
        if propi == id {
            return Err(Error::validacio(None, self.t("err.eliminar_propi")));
        }
        let nom: Option<String> = self
            .conn
            .query_row("SELECT usuari FROM usuaris WHERE id = ?", [id], |r| r.get(0))
            .optional()?;
        let nom = nom.ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM usuaris WHERE id = ?", [id])?;
        if !self.queda_administrador()? {
            return Err(Error::validacio(None, self.t("err.ultim_admin")));
        }
        tx.commit()?;
        self.audita("elimina", Some("usuaris"), Some(id), Some(&nom))
    }

    /* ---------------- Codi de recuperació ---------------- */

    pub fn estat_codi(&self) -> Result<EstatCodi> {
        Ok(EstatCodi {
            te_codi: self.config("codi_recuperacio")?.is_some(),
            data: self.config("codi_recuperacio_data")?,
        })
    }

    /// Un codi nou (l'anterior deixa de valdre). Es mostra una sola vegada.
    pub fn genera_codi(&mut self) -> Result<String> {
        self.requereix("usuaris.manage")?;
        let codi = genera_codi_recuperacio(&self.conn)?;
        self.audita("codi_recuperacio", None, None, None)?;
        Ok(codi)
    }

    /// Hi ha un fitxer «recupera-acces» recent a la carpeta de dades? (el caducat s'esborra)
    pub fn fitxer_recuperacio(&self) -> Option<std::path::PathBuf> {
        let dir = self.dades().ok()?;
        for e in std::fs::read_dir(&dir).ok()?.flatten() {
            let nom = e.file_name().to_string_lossy().to_lowercase();
            if nom == FITXER_RECUPERACIO || nom == format!("{FITXER_RECUPERACIO}.txt") || nom == format!("{FITXER_RECUPERACIO}.txt.txt") {
                let recent = e
                    .metadata()
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.elapsed().ok())
                    .is_some_and(|d| d.as_secs() <= RECUPERACIO_MINUTS * 60);
                if recent {
                    return Some(e.path());
                }
                let _ = std::fs::remove_file(e.path()); // caducat: no ha de quedar com una porta oberta
            }
        }
        None
    }

    /// «He oblidat la contrasenya»: un administrador posa una contrasenya nova amb el codi (o amb el fitxer).
    /// Entra i torna un codi nou (el que s'ha fet servir ja no val).
    pub fn recupera_acces(&mut self, r: &Recuperacio) -> Result<String> {
        let ara = chrono::Local::now().timestamp();
        let fallides: i64 = self.config("recupera_fallides")?.and_then(|v| v.parse().ok()).unwrap_or(0);
        let darrer: i64 = self.config("recupera_darrer")?.and_then(|v| v.parse().ok()).unwrap_or(0);
        if fallides >= RECUPERACIO_INTENTS && ara - darrer < RECUPERACIO_ESPERA {
            return Err(Error::validacio(
                None,
                self.tf("recup.massa_intents", &[&RECUPERACIO_ESPERA.to_string()]),
            ));
        }
        let fitxer = self.fitxer_recuperacio();
        let u: Option<i64> = if nom_usuari_valid(&r.usuari) {
            self.conn
                .query_row("SELECT id FROM usuaris WHERE usuari = ? AND actiu = 1", [&r.usuari], |x| x.get(0))
                .optional()?
        } else {
            None
        };
        let es_admin = match u {
            Some(id) => self.rol_usuari(id)?.as_deref() == Some("admin"),
            None => false,
        };
        let codi_bo = fitxer.is_none()
            && match (self.config("codi_recuperacio")?, &r.codi) {
                (Some(resum), Some(c)) => verifica_contrasenya(&normalitza_codi(c), &resum),
                _ => false,
            };
        if !es_admin || !(fitxer.is_some() || codi_bo) {
            db::desa_config(
                &self.conn,
                "recupera_fallides",
                Some(&(if fallides >= RECUPERACIO_INTENTS { 1 } else { fallides + 1 }).to_string()),
            )?;
            db::desa_config(&self.conn, "recupera_darrer", Some(&ara.to_string()))?;
            let nom: String = r.usuari.chars().take(60).collect();
            self.conn.execute(
                "INSERT INTO auditoria(accio, usuari, detall) VALUES('recuperacio_fallida', ?, ?)",
                params![nom, if fitxer.is_some() { "fitxer" } else { "codi" }],
            )?;
            return Err(Error::validacio(None, self.t("recup.err_dades")));
        }
        self.valida_contrasenya(&r.contrasenya, &r.contrasenya2)?;
        let id = u.unwrap_or_default();
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE usuaris SET contrasenya = ? WHERE id = ?",
            params![hash_contrasenya(&r.contrasenya)?, id],
        )?;
        let codi = genera_codi_recuperacio(&tx)?;
        db::desa_config(&tx, "recupera_fallides", Some("0"))?;
        tx.commit()?;
        if let Some(f) = &fitxer {
            let _ = std::fs::remove_file(f);
        }
        let usuari = self.carrega_usuari(id)?;
        self.posa_usuari(Some(usuari));
        self.audita(
            "recuperacio_contrasenya",
            Some("usuaris"),
            Some(id),
            Some(if fitxer.is_some() { "fitxer" } else { "codi" }),
        )?;
        Ok(codi)
    }
}

pub fn normalitza_codi(c: &str) -> String {
    c.to_uppercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}
