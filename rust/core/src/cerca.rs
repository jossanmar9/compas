// Cerca general (persones, socis, alumnes, rebuts, obres, instruments, activitats…) i primers passos d'una entitat nova
// Copyright (C) 2026 José Vicente Sanjuan
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::documents::Camps;
use crate::economia::{data_llegible_zero as dl, euros};
use crate::{Compas, Result};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ResultatCerca {
    /// Què és (el text ja traduït: «Persona», «Rebut»…)
    pub tipus: String,
    pub titol: String,
    pub detall: Option<String>,
    pub ruta: String,
    pub params: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Pas {
    pub clau: &'static str,
    pub titol: String,
    pub text: String,
    pub fet: bool,
    pub ruta: String,
    pub params: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PrimersPassos {
    pub passos: Vec<Pas>,
    pub amagats: bool,
}

const PER_TIPUS: i64 = 6;

fn params(p: &[(&str, String)]) -> Vec<(String, String)> {
    p.iter().map(|(a, b)| (a.to_string(), b.clone())).collect()
}

impl Compas {
    /// Busca en tot el que pot veure la persona que ha entrat. Cada paraula ha d'aparéixer (sense accents ni majúscules)
    pub fn cerca_global(&self, text: &str) -> Result<Vec<ResultatCerca>> {
        let text = text.trim();
        if text.chars().count() < 2 {
            return Ok(vec![]);
        }
        let paraules: Vec<String> = text.split_whitespace().take(5).map(crate::db::clau_alfabetica).collect();
        let cru = format!("%{text}%");
        let es = |cap: &str, m: Option<&str>| self.pot(cap) && m.is_none_or(|m| self.modul_actiu(m));
        // Cada paraula en alguna de les columnes donades
        let on = |cols: &[&str]| -> String {
            paraules
                .iter()
                .map(|p| {
                    let p = p.replace('\'', "''");
                    format!(
                        "({})",
                        cols.iter()
                            .map(|c| format!("CLAU({c}) LIKE '%{p}%'"))
                            .collect::<Vec<_>>()
                            .join(" OR ")
                    )
                })
                .collect::<Vec<_>>()
                .join(" AND ")
        };
        let mut r = vec![];
        let tipus = |k: &str| self.t(&format!("ent1.{k}"));

        if es("persones.view", None) {
            let docs = "REPLACE(p.telefon, ' ', '') LIKE ?1 OR UPPER(p.document) LIKE UPPER(?1)";
            for f in self.consulta(
                &format!(
                    "SELECT p.id, p.nom, p.cognoms, p.telefon, p.poblacio, p.actiu FROM persones p \
                     WHERE ({}) OR {docs} ORDER BY p.actiu DESC, p.cognoms COLLATE ALFA, p.nom COLLATE ALFA LIMIT {PER_TIPUS}",
                    on(&["p.nom", "p.cognoms", "p.email", "p.nom || ' ' || p.cognoms"])
                ),
                [&cru.replace(' ', "")],
            )? {
                let mut detall: Vec<String> = [f.s("telefon"), f.s("poblacio")].into_iter().flatten().collect();
                if f.i("actiu") == Some(0) {
                    detall.push(self.t("app.de_baixa_curt"));
                }
                r.push(ResultatCerca {
                    tipus: tipus("persones"),
                    titol: crate::documents::nom_llista(&f),
                    detall: (!detall.is_empty()).then(|| detall.join(" · ")),
                    ruta: "persona".into(),
                    params: params(&[("id", f.txt("id"))]),
                });
            }
        }
        if es("socis.view", None) && text.chars().all(|c| c.is_ascii_digit()) {
            for f in self.consulta(
                "SELECT s.id, s.numero, s.estat, p.nom, p.cognoms FROM socis s JOIN persones p ON p.id = s.persona_id WHERE s.numero = ? LIMIT 3",
                [text],
            )? {
                r.push(ResultatCerca {
                    tipus: tipus("socis"),
                    titol: format!("{} {} · {}", self.t("camp.numero"), f.txt("numero"), crate::documents::nom_llista(&f)),
                    detall: Some(self.t(&format!("opt.{}", f.txt("estat")))),
                    ruta: "soci-form".into(),
                    params: params(&[("id", f.txt("id"))]),
                });
            }
        }
        if es("escola.view", Some("escola")) && text.len() >= 4 && text.chars().all(|c| c.is_ascii_digit()) {
            for f in self.consulta(
                "SELECT a.id, a.nia, p.nom, p.cognoms FROM alumnes a JOIN persones p ON p.id = a.persona_id WHERE a.nia LIKE ? LIMIT 3",
                [format!("%{text}%")],
            )? {
                r.push(ResultatCerca {
                    tipus: tipus("alumnes"),
                    titol: crate::documents::nom_llista(&f),
                    detall: Some(format!("NIA {}", f.txt("nia"))),
                    ruta: "fila".into(),
                    params: params(&[("e", "alumnes".into()), ("id", f.txt("id"))]),
                });
            }
        }
        if es("economia.view", Some("economia")) {
            for f in self.consulta(
                &format!(
                    "SELECT r.id, r.numero, r.concepte, r.import, r.estat, p.nom, p.cognoms FROM rebuts r JOIN persones p ON p.id = r.persona_id \
                     WHERE r.numero LIKE ?1 OR ({}) ORDER BY r.data_emissio DESC, r.id DESC LIMIT {PER_TIPUS}",
                    on(&["r.concepte", "p.nom || ' ' || p.cognoms"])
                ),
                [&cru],
            )? {
                r.push(ResultatCerca {
                    tipus: tipus("rebuts"),
                    titol: format!("{} · {}", f.txt("numero"), crate::documents::nom_llista(&f)),
                    detall: Some(format!(
                        "{} · {} · {}",
                        f.txt("concepte"),
                        euros(f.n("import").unwrap_or(0.0)),
                        self.t(&format!("opt.{}", f.txt("estat")))
                    )),
                    ruta: "fila".into(),
                    params: params(&[("e", "rebuts".into()), ("id", f.txt("id"))]),
                });
            }
        }
        if es("agrupacions.view", Some("repertori")) {
            for f in self.consulta(
                &format!(
                    "SELECT id, titol, compositor, numero_arxiu FROM obres WHERE numero_arxiu LIKE ?1 OR ({}) ORDER BY titol COLLATE ALFA LIMIT {PER_TIPUS}",
                    on(&["titol", "compositor", "arranjador"])
                ),
                [&cru],
            )? {
                let detall: Vec<String> = [f.s("numero_arxiu"), f.s("compositor")].into_iter().flatten().collect();
                r.push(ResultatCerca {
                    tipus: tipus("obres"),
                    titol: f.txt("titol"),
                    detall: (!detall.is_empty()).then(|| detall.join(" · ")),
                    ruta: "fila".into(),
                    params: params(&[("e", "obres".into()), ("id", f.txt("id"))]),
                });
            }
        }
        if es("agrupacions.view", Some("agrupacions")) {
            for f in self.consulta(&format!("SELECT id, nom FROM agrupacions WHERE {} LIMIT 3", on(&["nom"])), [])? {
                r.push(ResultatCerca {
                    tipus: tipus("agrupacions"),
                    titol: f.txt("nom"),
                    detall: None,
                    ruta: "fila".into(),
                    params: params(&[("e", "agrupacions".into()), ("id", f.txt("id"))]),
                });
            }
        }
        if es("instruments.view", Some("instruments")) {
            for f in self.consulta(
                &format!(
                    "SELECT id, inventari, tipus, marca, num_serie FROM instruments WHERE inventari LIKE ?1 OR num_serie LIKE ?1 OR ({}) \
                     ORDER BY inventari LIMIT {PER_TIPUS}",
                    on(&["tipus", "marca", "model"])
                ),
                [&cru],
            )? {
                r.push(ResultatCerca {
                    tipus: tipus("instruments"),
                    titol: format!("{} · {}", f.txt("inventari"), f.txt("tipus")),
                    detall: f.s("marca"),
                    ruta: "fila".into(),
                    params: params(&[("e", "instruments".into()), ("id", f.txt("id"))]),
                });
            }
        }
        if es("societat.view", Some("activitats")) {
            for f in self.consulta(
                &format!(
                    "SELECT id, nom, data FROM activitats WHERE {} ORDER BY data DESC LIMIT 4",
                    on(&["nom", "lloc"])
                ),
                [],
            )? {
                r.push(ResultatCerca {
                    tipus: tipus("activitats"),
                    titol: f.txt("nom"),
                    detall: f.s("data").map(|d| dl(&d)),
                    ruta: "fila".into(),
                    params: params(&[("e", "activitats".into()), ("id", f.txt("id"))]),
                });
            }
        }
        if es("economia.view", Some("subvencions")) {
            for f in self.consulta(
                &format!(
                    "SELECT id, nom, exercici FROM subvencions WHERE {} ORDER BY exercici DESC LIMIT 4",
                    on(&["nom", "expedient"])
                ),
                [],
            )? {
                r.push(ResultatCerca {
                    tipus: tipus("subvencions"),
                    titol: f.txt("nom"),
                    detall: f.s("exercici"),
                    ruta: "fila".into(),
                    params: params(&[("e", "subvencions".into()), ("id", f.txt("id"))]),
                });
            }
        }
        if es("societat.view", Some("documents")) {
            for f in self.consulta(
                &format!(
                    "SELECT id, titol, tipus FROM documents WHERE {} ORDER BY id DESC LIMIT 4",
                    on(&["titol"])
                ),
                [],
            )? {
                r.push(ResultatCerca {
                    tipus: tipus("documents"),
                    titol: f.txt("titol"),
                    detall: f.s("tipus").map(|x| self.t(&format!("opt.{x}"))),
                    ruta: "fila".into(),
                    params: params(&[("e", "documents".into()), ("id", f.txt("id"))]),
                });
            }
        }
        if es("economia.view", Some("loteria")) {
            for f in self.consulta(
                &format!("SELECT id, nom FROM loteries WHERE {} ORDER BY id DESC LIMIT 3", on(&["nom"])),
                [],
            )? {
                r.push(ResultatCerca {
                    tipus: tipus("loteries"),
                    titol: f.txt("nom"),
                    detall: None,
                    ruta: "loteria".into(),
                    params: params(&[("id", f.txt("id"))]),
                });
            }
        }
        Ok(r)
    }

    /// El que convé fer en una entitat nova, i si ja està fet
    pub fn primers_passos(&self) -> Result<PrimersPassos> {
        let n = |sql: &str| -> i64 { self.conn.query_row(sql, [], |r| r.get(0)).unwrap_or(0) };
        let mut passos = vec![];
        let mut pas = |clau: &'static str, fet: bool, ruta: &str, p: &[(&str, String)]| {
            passos.push(Pas {
                clau,
                titol: self.t(&format!("passos.{clau}")),
                text: self.t(&format!("passos.{clau}_text")),
                fet,
                ruta: ruta.into(),
                params: params(p),
            })
        };
        if self.pot("config.manage") {
            pas(
                "entitat",
                self.cfg("societat_cif").is_some() && self.cfg("societat_adreca").is_some(),
                "configuracio",
                &[],
            );
            pas("logo", self.fitxer_logo().is_some(), "configuracio", &[]);
        }
        if self.pot("persones.edit") {
            pas("persones", n("SELECT COUNT(*) FROM persones") >= 5, "importa", &[]);
        }
        if self.pot("economia.edit") && self.modul_actiu("economia") {
            pas(
                "quotes",
                n("SELECT COUNT(*) FROM tarifes WHERE estat = 'actiu'") > 0,
                "llista",
                &[("e", "tarifes".into())],
            );
            pas("banc", self.cfg("sepa_iban").is_some(), "config-economia", &[]);
        }
        if self.pot("escola.edit") && self.modul_actiu("escola") {
            pas("curs", self.curs_actual()?.is_some(), "llista", &[("e", "cursos".into())]);
        }
        if self.pot("usuaris.manage") {
            pas("usuaris", n("SELECT COUNT(*) FROM usuaris") > 1, "usuaris", &[]);
        }
        if self.pot("copia.manage") {
            pas("copies", self.carpeta_externa()?.is_some(), "copies", &[]);
        }
        Ok(PrimersPassos {
            passos,
            amagats: self.cfg("primers_passos_amagats").as_deref() == Some("1"),
        })
    }

    pub fn amaga_primers_passos(&mut self, amaga: bool) -> Result<()> {
        self.requereix("config.manage")?;
        crate::db::desa_config(&self.conn, "primers_passos_amagats", amaga.then_some("1"))?;
        Ok(())
    }
}
