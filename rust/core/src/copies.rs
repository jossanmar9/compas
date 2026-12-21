// Còpies de seguretat (com src/pages/copies.php i src/rotacio.php): els mateixos noms, la mateixa carpeta,
// la mateixa rotació i el mateix xifrat, de manera que les còpies de les dues versions es poden barrejar.
// - Automàtica: la primera vegada que s'entra cada dia, i en tancar el programa si hi ha hagut canvis.
// - Manual: «Fes una còpia ara», o desar-ne una on es vulga.
// - Cada còpia es guarda a <dades>/copies i, si està configurada, també a una carpeta externa (xifrada si es vol).
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::{db, es_base_de_dades_compas, xifrat, Compas, Error, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use chrono::{Datelike, Local, NaiveDateTime};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const ACCIONS_SENSE_CANVIS: [&str; 6] = ["entrada", "eixida", "entrada_fallida", "exporta", "copia_baixada", "copia_feta"];
const ROTACIO_DIES: i64 = 7;
const ROTACIO_SETMANES: i64 = 5;
const ROTACIO_MINIM: usize = 7;
pub const MESOS: [i64; 5] = [1, 3, 6, 12, 24];
/// Configuració que es queda la de l'equip en restaurar (no la de la còpia)
const CONSERVA: [&str; 9] = [
    "copia_externa",
    "copia_mesos",
    "copia_ultima_externa",
    "copia_auto_dia",
    "codi_recuperacio",
    "codi_recuperacio_data",
    "copia_xifra_clau",
    "copia_xifra_sal",
    "copia_xifra_data",
];

fn patro() -> Regex {
    Regex::new(
        r"^compas-\d{8}-\d{6}(?:-\d+)?-(auto|manual|tancament|abans-restaurar|abans-importar|abans-actualitzar|abans-anonimitzar)\.db$",
    )
    .unwrap()
}

#[derive(Debug, Clone, Serialize)]
pub struct Copia {
    pub nom: String,
    pub tipus: String,
    pub mida: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct EstatCopies {
    pub ultima: Option<String>,
    pub externa: Option<String>,
    pub ultima_externa: Option<String>,
    pub error_externa: Option<String>,
    pub mesos: i64,
    pub xifrat: bool,
    pub carpeta: String,
    pub mida_copies: u64,
    pub copies: Vec<Copia>,
    pub pot_restaurar: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConfigCopies {
    pub externa: Option<String>,
    pub mesos: i64,
    pub xifra: bool,
    pub contrasenya: Option<String>,
    pub contrasenya2: Option<String>,
}

/// Data d'una còpia pel nom: «compas-20261021-153000-auto.db»
pub fn data_nom_copia(nom: &str) -> Option<NaiveDateTime> {
    let c = Regex::new(r"compas-(\d{8})-(\d{6})-").unwrap().captures(nom)?;
    NaiveDateTime::parse_from_str(&format!("{}{}", &c[1], &c[2]), "%Y%m%d%H%M%S").ok()
}

/// Quines còpies automàtiques es conserven: totes les dels últims dies, la més nova de cada setmana
/// de les últimes setmanes, la més nova de cada mes dels últims mesos i, en tot cas, les més noves.
pub fn copies_a_mantindre(copies: &[String], mesos: i64, ara: NaiveDateTime) -> HashSet<String> {
    let mut dates: Vec<(&String, NaiveDateTime)> = copies.iter().filter_map(|c| data_nom_copia(c).map(|d| (c, d))).collect();
    dates.sort_by_key(|d| std::cmp::Reverse(d.1));
    let limit_setmanes = ara - chrono::Duration::weeks(ROTACIO_SETMANES);
    let limit_mesos = ara.checked_sub_months(chrono::Months::new(mesos as u32)).unwrap_or(ara);
    let (mut conserva, mut setmanes, mut mesos_vists) = (HashSet::new(), HashSet::new(), HashSet::new());
    for (i, (c, t)) in dates.iter().enumerate() {
        let setmana = (t.iso_week().year(), t.iso_week().week());
        let mes = (t.year(), t.month());
        if i < ROTACIO_MINIM || *t >= ara - chrono::Duration::days(ROTACIO_DIES) {
            conserva.insert((*c).clone());
        }
        if *t >= limit_setmanes && setmanes.insert(setmana) {
            conserva.insert((*c).clone());
        }
        if *t >= limit_mesos && mesos_vists.insert(mes) {
            conserva.insert((*c).clone());
        }
    }
    conserva
}

impl Compas {
    pub fn carpeta_copies(&self) -> Result<PathBuf> {
        let d = self.dades()?.join("copies");
        std::fs::create_dir_all(&d)?;
        Ok(d)
    }

    pub fn carpeta_externa(&self) -> Result<Option<PathBuf>> {
        Ok(self
            .config("copia_externa")?
            .map(|c| PathBuf::from(c.trim_end_matches(['/', '\\']))))
    }

    fn mesos_copies(&self) -> i64 {
        let m = self.config("copia_mesos").ok().flatten().and_then(|v| v.parse().ok()).unwrap_or(12);
        if MESOS.contains(&m) {
            m
        } else {
            12
        }
    }

    fn ultim_canvi(&self) -> Result<i64> {
        let marques = ACCIONS_SENSE_CANVIS.iter().map(|a| format!("'{a}'")).collect::<Vec<_>>().join(",");
        Ok(self.conn.query_row(
            &format!("SELECT COALESCE(MAX(id), 0) FROM auditoria WHERE accio NOT IN ({marques})"),
            [],
            |r| r.get(0),
        )?)
    }

    /// Hi ha canvis en les dades des de l'última còpia?
    pub fn hi_ha_canvis(&self) -> Result<bool> {
        let marca: i64 = self.config("copia_ultim_canvi")?.and_then(|v| v.parse().ok()).unwrap_or(0);
        Ok(self.ultim_canvi()? > marca)
    }

    pub(crate) fn xifrat_actiu(&self) -> Result<bool> {
        Ok(self.config("copia_xifra_clau")?.is_some() && self.config("copia_xifra_sal")?.is_some())
    }

    /// Fa una còpia consistent (VACUUM INTO) i la copia a la carpeta externa. Torna [nom, error de la carpeta externa].
    pub fn fes_copia(&mut self, tipus: &str) -> Result<(String, Option<String>)> {
        let carpeta = self.carpeta_copies()?;
        let base = format!("compas-{}", Local::now().format("%Y%m%d-%H%M%S"));
        let mut nom = format!("{base}-{tipus}.db");
        let mut i = 2;
        while carpeta.join(&nom).exists() {
            nom = format!("{base}-{i}-{tipus}.db");
            i += 1;
        }
        let desti = carpeta.join(&nom);
        // La marca és d'abans de la instantània: el que s'escriga després continua pendent de còpia
        let canvi = self.ultim_canvi()?;
        self.conn.execute("VACUUM INTO ?", [desti.to_string_lossy()])?;
        db::desa_config(&self.conn, "copia_ultim_canvi", Some(&canvi.to_string()))?;
        db::desa_config(
            &self.conn,
            "copia_ultima",
            Some(&Local::now().format("%Y-%m-%d %H:%M:%S").to_string()),
        )?;

        let mut error_externa = None;
        if let Some(ext) = self.carpeta_externa()? {
            let escrivible = ext.is_dir() && std::fs::metadata(&ext).map(|m| !m.permissions().readonly()).unwrap_or(false);
            if !escrivible {
                error_externa = Some(self.tf("copia.err_externa", &[&ext.to_string_lossy()]));
            } else {
                let copiat = if self.xifrat_actiu()? {
                    let clau = self
                        .config("copia_xifra_clau")?
                        .and_then(|c| B64.decode(c).ok())
                        .unwrap_or_default();
                    let sal = self.config("copia_xifra_sal")?.and_then(|c| B64.decode(c).ok()).unwrap_or_default();
                    match <[u8; 32]>::try_from(clau.as_slice()) {
                        Ok(clau) => xifrat::xifra_fitxer(&desti, &ext.join(format!("{nom}{}", xifrat::EXTENSIO)), &clau, &sal).is_ok(),
                        Err(_) => false,
                    }
                } else {
                    std::fs::copy(&desti, ext.join(&nom)).is_ok()
                };
                if copiat {
                    db::desa_config(
                        &self.conn,
                        "copia_ultima_externa",
                        Some(&Local::now().format("%Y-%m-%d %H:%M:%S").to_string()),
                    )?;
                    self.neteja_copies(&ext)?;
                } else {
                    error_externa = Some(self.tf("copia.err_copiar", &[&ext.to_string_lossy()]));
                }
            }
            db::desa_config(&self.conn, "copia_error_externa", error_externa.as_deref())?;
        }
        self.neteja_copies(&carpeta)?;
        let detall = match &error_externa {
            Some(e) => format!("{nom} · {e}"),
            None => nom.clone(),
        };
        self.audita("copia_feta", None, None, Some(&detall))?;
        Ok((nom, error_externa))
    }

    /// «Fes una còpia ara» (cal permís per a gestionar còpies)
    pub fn fes_copia_manual(&mut self) -> Result<(String, Option<String>)> {
        self.requereix("copia.manage")?;
        self.fes_copia("manual")
    }

    /// Esborra les còpies automàtiques que ja no calen; les manuals es conserven sempre
    fn neteja_copies(&self, carpeta: &Path) -> Result<()> {
        let re = Regex::new(r"^compas-.*-(auto|tancament)\.db(\.xifrat)?$").unwrap();
        let auto: Vec<String> = std::fs::read_dir(carpeta)?
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| re.is_match(n))
            .collect();
        let conserva = copies_a_mantindre(&auto, self.mesos_copies(), Local::now().naive_local());
        for c in auto.iter().filter(|c| !conserva.contains(*c)) {
            let _ = std::fs::remove_file(carpeta.join(c));
        }
        Ok(())
    }

    /// La còpia del dia (la primera vegada que s'entra). Torna si se n'ha fet una.
    pub fn copia_automatica(&mut self) -> Result<bool> {
        if self.fitxer().is_none() || !self.installat()? {
            return Ok(false);
        }
        let avui = crate::avui();
        if self.config("copia_auto_dia")?.as_deref() == Some(avui.as_str()) {
            return Ok(false);
        }
        self.fes_copia("auto")?;
        db::desa_config(&self.conn, "copia_auto_dia", Some(&avui))?;
        Ok(true)
    }

    /// En tancar el programa, si hi ha hagut canvis
    pub fn copia_en_tancar(&mut self) -> Result<bool> {
        if self.fitxer().is_none() || !self.installat()? || !self.hi_ha_canvis()? {
            return Ok(false);
        }
        self.fes_copia("tancament")?;
        Ok(true)
    }

    pub fn estat_copies(&self) -> Result<EstatCopies> {
        self.requereix("copia.manage")?;
        let carpeta = self.carpeta_copies()?;
        let re = patro();
        let mut copies: Vec<Copia> = std::fs::read_dir(&carpeta)?
            .flatten()
            .filter_map(|e| {
                let nom = e.file_name().to_string_lossy().to_string();
                let tipus = re.captures(&nom)?[1].to_string();
                Some(Copia {
                    mida: e.metadata().map(|m| m.len()).unwrap_or(0),
                    nom,
                    tipus,
                })
            })
            .collect();
        copies.sort_by(|a, b| b.nom.cmp(&a.nom));
        Ok(EstatCopies {
            ultima: self.config("copia_ultima")?,
            externa: self.carpeta_externa()?.map(|p| p.to_string_lossy().to_string()),
            ultima_externa: self.config("copia_ultima_externa")?,
            error_externa: self.config("copia_error_externa")?,
            mesos: self.mesos_copies(),
            xifrat: self.xifrat_actiu()?,
            carpeta: carpeta.to_string_lossy().to_string(),
            mida_copies: copies.iter().map(|c| c.mida).sum(),
            copies,
            pot_restaurar: self.pot("copia.restaura"),
        })
    }

    /// Fa una còpia i la deixa on diga la persona (per a passar-la a un altre equip)
    pub fn desa_copia_a(&mut self, desti: &Path) -> Result<()> {
        self.requereix("copia.manage")?;
        if desti.exists() {
            std::fs::remove_file(desti)?;
        }
        self.conn.execute("VACUUM INTO ?", [desti.to_string_lossy()])?;
        self.audita("copia_baixada", None, None, desti.file_name().and_then(|n| n.to_str()))
    }

    pub fn elimina_copia(&mut self, nom: &str) -> Result<()> {
        self.requereix("copia.restaura")?;
        let f = self.ruta_copia(nom)?;
        std::fs::remove_file(f)?;
        self.audita("copia_eliminada", None, None, Some(nom))
    }

    fn ruta_copia(&self, nom: &str) -> Result<PathBuf> {
        let nom = Path::new(nom).file_name().and_then(|n| n.to_str()).unwrap_or("");
        let f = self.carpeta_copies()?.join(nom);
        if patro().is_match(nom) && f.is_file() {
            Ok(f)
        } else {
            Err(Error::NoTrobat(self.t("err.no_trobat")))
        }
    }

    pub fn configura_copies(&mut self, c: &ConfigCopies) -> Result<()> {
        self.requereix("config.manage")?;
        let ext = c.externa.as_deref().map(str::trim).filter(|e| !e.is_empty());
        if let Some(e) = ext {
            if !Path::new(e).is_dir() {
                return Err(Error::validacio(Some("externa"), self.tf("copia.err_externa", &[e])));
            }
        }
        if c.xifra && (c.contrasenya.as_deref().is_some_and(|x| !x.is_empty()) || !self.xifrat_actiu()?) {
            let c1 = c.contrasenya.clone().unwrap_or_default();
            self.valida_contrasenya(&c1, c.contrasenya2.as_deref().unwrap_or(""))
                .map_err(|e| Error::validacio(Some("xifra_contrasenya"), format!("{}: {e}", self.t("copia.xifrat"))))?;
            let sal = xifrat::sal_nova();
            let clau = xifrat::deriva_clau(&c1, &sal, xifrat::OPS_INTERACTIVE, xifrat::MEM_INTERACTIVE)?;
            db::desa_config(&self.conn, "copia_xifra_sal", Some(&B64.encode(sal)))?;
            db::desa_config(&self.conn, "copia_xifra_clau", Some(&B64.encode(clau)))?;
            db::desa_config(
                &self.conn,
                "copia_xifra_data",
                Some(&Local::now().format("%Y-%m-%d %H:%M:%S").to_string()),
            )?;
            self.audita("copia_xifrat", None, None, Some("activat"))?;
        } else if !c.xifra && self.xifrat_actiu()? {
            for k in ["copia_xifra_clau", "copia_xifra_sal", "copia_xifra_data"] {
                db::desa_config(&self.conn, k, None)?;
            }
            self.audita("copia_xifrat", None, None, Some("desactivat"))?;
        }
        db::desa_config(&self.conn, "copia_externa", ext)?;
        db::desa_config(&self.conn, "copia_error_externa", None)?;
        let mesos = if MESOS.contains(&c.mesos) { c.mesos } else { 12 };
        db::desa_config(&self.conn, "copia_mesos", Some(&mesos.to_string()))?;
        let carpeta = self.carpeta_copies()?;
        self.neteja_copies(&carpeta)?;
        self.audita("modifica", Some("config"), None, Some("copies"))
    }

    /// Restaura una còpia: de la llista (pel nom) o d'un fitxer (.db, o .xifrat amb la contrasenya).
    /// Abans es fa una còpia de les dades d'ara. Després cal tornar a entrar.
    pub fn restaura(&mut self, origen: &Path, contrasenya: Option<&str>) -> Result<()> {
        self.requereix("copia.restaura")?;
        let fitxer = self
            .fitxer()
            .ok_or_else(|| Error::Fitxer("sense base de dades".into()))?
            .to_path_buf();
        let temporal = self.dades()?.join(format!("restaura-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&temporal);
        // Còpia xifrada: es desxifra amb la contrasenya abans de comprovar-la
        if xifrat::es_xifrat(origen) {
            if !xifrat::desxifra_fitxer(origen, &temporal, contrasenya.unwrap_or(""))? {
                self.audita("copia_desxifrat_fallit", None, None, origen.file_name().and_then(|n| n.to_str()))?;
                return Err(Error::validacio(Some("contrasenya"), self.t("copia.err_contrasenya")));
            }
        } else {
            std::fs::copy(origen, &temporal)?;
        }
        if !es_bd_valida(&temporal) {
            let _ = std::fs::remove_file(&temporal);
            return Err(Error::validacio(None, self.t("copia.no_valida")));
        }
        self.fes_copia("abans-restaurar")?;
        let conserva: Vec<(&str, Option<String>)> = CONSERVA.iter().map(|k| (*k, self.config(k).ok().flatten())).collect();
        let nom = origen.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        // Es tanca la base de dades d'ara i es posa la restaurada al seu lloc
        self.conn = db::en_memoria()?;
        for s in ["-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{s}", fitxer.display()));
        }
        std::fs::rename(&temporal, &fitxer).or_else(|_| std::fs::copy(&temporal, &fitxer).map(|_| ()))?;
        let _ = std::fs::remove_file(&temporal);
        self.conn = db::obri(&fitxer)?;
        for (k, v) in conserva {
            db::desa_config(&self.conn, k, v.as_deref())?;
        }
        db::desa_config(&self.conn, "copia_error_externa", None)?;
        self.posa_usuari(None);
        self.audita("copia_restaurada", None, None, Some(&nom))
    }

    pub fn restaura_de_la_llista(&mut self, nom: &str) -> Result<()> {
        self.requereix("copia.restaura")?;
        let f = self.ruta_copia(nom)?;
        // Es copia abans: la còpia «abans-restaurar» podria rotar-la
        let tmp = self.dades()?.join(format!("llista-{}.db", std::process::id()));
        std::fs::copy(&f, &tmp)?;
        let r = self.restaura(&tmp, None);
        let _ = std::fs::remove_file(&tmp);
        r
    }
}

/// Una base de dades de Compàs amb usuaris, persones i rols
pub fn es_bd_valida(f: &Path) -> bool {
    let mut cap = [0u8; 16];
    let sqlite = std::fs::File::open(f)
        .and_then(|mut x| std::io::Read::read_exact(&mut x, &mut cap))
        .is_ok()
        && &cap == b"SQLite format 3\0";
    sqlite && es_base_de_dades_compas(f)
}

#[cfg(test)]
mod proves {
    use super::*;

    fn d(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    #[test]
    fn rotacio() {
        let ara = d("2026-12-17 12:00");
        // Una còpia cada dia durant un any
        let copies: Vec<String> = (0..365)
            .map(|i| {
                let t = ara - chrono::Duration::days(i);
                format!("compas-{}-auto.db", t.format("%Y%m%d-%H%M%S"))
            })
            .collect();
        let c = copies_a_mantindre(&copies, 12, ara);
        // 7 dies + ~5 setmanes + ~12 mesos, sense repetir
        assert!(c.len() >= 7 + 4 + 10 && c.len() <= 7 + 6 + 13, "{}", c.len());
        assert!(c.contains(&copies[0]) && c.contains(&copies[6]));
        assert!(!c.contains(&copies[364]));
    }
}
