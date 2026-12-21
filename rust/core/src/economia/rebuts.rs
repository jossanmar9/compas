// Rebuts: generar-los per període, cobrar-los, anul·lar-los, retornats i les dates
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use super::*;

/* ---------------- Rebuts ---------------- */

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Linia {
    pub concepte: String,
    pub import: f64,
    pub alumne_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RebutPrevist {
    pub persona_id: i64,
    pub nom: String,
    pub concepte: String,
    pub tipus: String,
    pub periode: String,
    pub clau: String,
    pub linies: Vec<Linia>,
    pub total: f64,
    pub mandat_id: Option<i64>,
    /// domiciliacio (si té domiciliació activa) o efectiu
    pub forma: String,
    /// Número del rebut si ja s'havia fet
    pub existeix: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DemandaRebuts {
    /// socis o escola
    pub tipus: String,
    pub any: Option<i32>,
    pub curs: Option<i64>,
    #[serde(default)]
    pub periode: String,
    /// Per als rebuts d'una activitat
    #[serde(default)]
    pub activitat: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Previsualitzacio {
    pub titol: String,
    pub rebuts: Vec<RebutPrevist>,
    pub sense_tarifa: Vec<String>,
    pub sense_pagador: Vec<String>,
    pub nous: usize,
    pub total_nous: f64,
    pub sense_mandat: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct OpcionsGeneracio {
    pub any: i32,
    pub anys: Vec<(i32, String)>,
    /// Períodes de les quotes (només les periodicitats que tenen tarifa)
    pub periodes_quotes: Vec<(String, String)>,
    pub escola: bool,
    pub cursos: Vec<Opcio>,
    pub curs: Option<i64>,
    pub periodes_escola: Vec<(String, String)>,
    /// Activitats amb inscripcions per cobrar (si el mòdul està actiu)
    pub activitats: Option<Vec<Opcio>>,
    /// Si es poden fer els rebuts de les entitats federades
    pub federades: bool,
}

/// Un període: (codi, etiqueta, periodicitat o què es cobra, inici, fi)
type Periode = (String, String, &'static str, Option<String>, Option<String>);

pub(super) fn darrer_dia(d: NaiveDate) -> NaiveDate {
    d.checked_add_months(Months::new(1)).unwrap_or(d).pred_opt().unwrap_or(d)
}

pub(super) fn majuscula(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|p| p.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

impl Compas {
    pub fn mes_inici_exercici(&self) -> u32 {
        let m: u32 = self.config("mes_exercici").ok().flatten().and_then(|m| m.parse().ok()).unwrap_or(0);
        if (1..=12).contains(&m) {
            m
        } else {
            crate::textos::paquet(self.idioma())
                .tipus
                .get(&self.tipus_entitat())
                .map(|t| t.mes_exercici as u32)
                .filter(|m| (1..=12).contains(m))
                .unwrap_or(1)
        }
    }

    /// Any en què comença l'exercici d'avui
    pub fn any_exercici(&self) -> i32 {
        let hui = chrono::Local::now().date_naive();
        if hui.month() >= self.mes_inici_exercici() {
            hui.year()
        } else {
            hui.year() - 1
        }
    }

    pub fn nom_exercici(&self, any: i32) -> String {
        if self.mes_inici_exercici() == 1 {
            any.to_string()
        } else {
            format!("{any}-{}", any + 1)
        }
    }

    /// Períodes de les quotes d'un exercici (com periodes_quotes de PHP)
    pub(super) fn periodes_quotes(&self, any: i32) -> Vec<Periode> {
        let m0 = self.mes_inici_exercici();
        let nom = self.nom_exercici(any);
        let inici = NaiveDate::from_ymd_opt(any, m0, 1).unwrap();
        let mes = |n: u32| inici.checked_add_months(Months::new(n - 1)).unwrap();
        let rang = |a: u32, b: u32| (Some(mes(a).to_string()), Some(darrer_dia(mes(b)).to_string()));
        let mut p = vec![];
        let (i, f) = rang(1, 12);
        p.push((
            "A".to_string(),
            self.tf(if m0 == 1 { "per.anual" } else { "per.anual_exercici" }, &[&nom]),
            "anual",
            i,
            f,
        ));
        for s in 1..=2 {
            let (i, f) = rang(s * 6 - 5, s * 6);
            p.push((format!("S{s}"), self.tf(&format!("per.semestre{s}"), &[&nom]), "semestral", i, f));
        }
        for t in 1..=4 {
            let (i, f) = rang(t * 3 - 2, t * 3);
            p.push((format!("T{t}"), self.tf(&format!("per.trimestre{t}"), &[&nom]), "trimestral", i, f));
        }
        for m in 1..=12 {
            let d = mes(m);
            let (i, f) = rang(m, m);
            p.push((
                format!("M{m:02}"),
                format!("{} {}", self.t(&format!("mes.{}", d.month())), d.year()),
                "mensual",
                i,
                f,
            ));
        }
        p
    }

    /// Períodes de cobrament de l'escola d'un curs (com periodes_escola de PHP)
    pub(super) fn periodes_escola(&self, curs: i64) -> Result<Vec<Periode>> {
        let (nom, inici, fi): (String, Option<String>, Option<String>) =
            self.conn
                .query_row("SELECT nom, data_inici, data_fi FROM cursos WHERE id = ?", [curs], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?))
                })?;
        let mut p: Vec<Periode> = vec![("MAT".into(), self.tf("per.matricula", &[&nom]), "matricula", None, None)];
        let data = |d: &Option<String>| d.as_deref().and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok());
        if let (Some(i), Some(f)) = (data(&inici), data(&fi)) {
            let mut m = i.with_day(1).unwrap();
            let mut n = 0;
            while m <= f && n < 24 {
                p.push((
                    format!("M{}", m.format("%Y-%m")),
                    format!("{} {}", majuscula(&self.t(&format!("mes.{}", m.month()))), m.year()),
                    "mensual",
                    None,
                    None,
                ));
                m = m.checked_add_months(Months::new(1)).unwrap();
                n += 1;
            }
        }
        let mut st = self.conn.prepare("SELECT id, nom FROM periodes WHERE curs_id = ? ORDER BY ordre")?;
        let pers: Vec<(i64, String)> = st
            .query_map([curs], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<std::result::Result<_, _>>()?;
        for (id, pn) in pers {
            p.push((format!("P{id}"), format!("{pn} · {nom}"), "trimestral", None, None));
        }
        p.push(("CURS".into(), self.tf("per.curs", &[&nom]), "anual", None, None));
        Ok(p)
    }

    pub fn opcions_generacio(&self, any: Option<i32>, curs: Option<i64>) -> Result<OpcionsGeneracio> {
        self.requereix("economia.edit")?;
        let actual = self.any_exercici();
        let any = any.unwrap_or(actual);
        let mut st = self
            .conn
            .prepare("SELECT DISTINCT periodicitat FROM tarifes WHERE tipus = 'quota_soci' AND estat = 'actiu'")?;
        let pers: Vec<String> = st.query_map([], |r| r.get(0))?.collect::<std::result::Result<_, _>>()?;
        let periodes_quotes = self
            .periodes_quotes(any)
            .into_iter()
            .filter(|p| pers.iter().any(|x| x == p.2))
            .map(|p| (p.0, p.1))
            .collect();
        let escola = self.modul_actiu("escola");
        let mut st = self.conn.prepare("SELECT id, nom FROM cursos ORDER BY data_inici DESC, nom DESC")?;
        let cursos: Vec<Opcio> = st
            .query_map([], |r| {
                Ok(Opcio {
                    id: r.get(0)?,
                    nom: r.get(1)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        let curs = curs.filter(|c| cursos.iter().any(|x| x.id == *c)).or(self.curs_actual()?);
        let periodes_escola = match curs {
            Some(c) if escola => self.periodes_escola(c)?.into_iter().map(|p| (p.0, p.1)).collect(),
            _ => vec![],
        };
        Ok(OpcionsGeneracio {
            any,
            anys: (actual - 1..=actual + 1).map(|a| (a, self.nom_exercici(a))).collect(),
            periodes_quotes,
            escola,
            cursos,
            curs,
            periodes_escola,
            activitats: if self.modul_actiu("activitats") {
                let mut st = self.conn.prepare(
                    "SELECT a.id, a.nom || ' (' || strftime('%d/%m/%Y', a.data) || ')' FROM activitats a WHERE a.estat <> 'anullada' \
                     AND EXISTS (SELECT 1 FROM activitat_inscripcions i WHERE i.activitat_id = a.id AND i.rebut_id IS NULL AND COALESCE(i.import, 0) > 0) \
                     ORDER BY a.data DESC LIMIT 100",
                )?;
                let v = st
                    .query_map([], |r| {
                        Ok(Opcio {
                            id: r.get(0)?,
                            nom: r.get(1)?,
                        })
                    })?
                    .collect::<std::result::Result<_, _>>()?;
                Some(v)
            } else {
                None
            },
            federades: self.modul_actiu("entitats"),
        })
    }

    pub fn modul_actiu(&self, m: &str) -> bool {
        !self
            .config("moduls_desactivats")
            .ok()
            .flatten()
            .unwrap_or_default()
            .split(',')
            .any(|x| x == m)
    }

    pub(super) fn es_soci_actiu(&self, persona: i64) -> Result<bool> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM socis WHERE persona_id = ? AND estat = 'actiu'",
            [persona],
            |r| r.get::<_, i64>(0),
        )? > 0)
    }

    /// Qui paga les classes d'un alumne: el pagador indicat, un tutor (el principal primer) o ell mateix si és major d'edat
    pub(super) fn pagador_alumne(&self, alumne: i64, pagador: Option<i64>, persona: i64, naixement: Option<&str>) -> Result<Option<i64>> {
        if pagador.is_some() {
            return Ok(pagador);
        }
        let tutor: Option<i64> = self
            .conn
            .query_row(
                "SELECT tutor_id FROM tutories WHERE alumne_id = ? ORDER BY principal DESC, id LIMIT 1",
                [alumne],
                |r| r.get(0),
            )
            .optional()?;
        Ok(tutor.or_else(|| naixement.filter(|n| es_major_edat(n)).map(|_| persona)))
    }

    /// Els rebuts que es farien, sense fer-los
    pub fn previsualitza_rebuts(&self, d: &DemandaRebuts) -> Result<Previsualitzacio> {
        self.requereix("economia.edit")?;
        let (titol, rebuts, sense_tarifa, sense_pagador) = match d.tipus.as_str() {
            "socis" => {
                let any = d.any.unwrap_or_else(|| self.any_exercici());
                let p = self
                    .periodes_quotes(any)
                    .into_iter()
                    .find(|p| p.0 == d.periode)
                    .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
                let (r, st) = self.calcula_quotes(any, &p)?;
                (p.1, r, st, vec![])
            }
            "escola" => {
                let curs = d.curs.ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
                let p = self
                    .periodes_escola(curs)?
                    .into_iter()
                    .find(|p| p.0 == d.periode)
                    .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
                let (r, st, sp) = self.calcula_escola(curs, &p)?;
                (p.1, r, st, sp)
            }
            "activitat" if self.modul_actiu("activitats") => {
                let a = d.activitat.ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
                let (nom, r) = self.calcula_activitat(a)?;
                (nom, r, vec![], vec![])
            }
            "federades" if self.modul_actiu("entitats") => {
                let any = d.any.unwrap_or_else(|| self.any_exercici());
                let (r, sp) = self.calcula_federades(any)?;
                (self.tf("rebut.concepte_federada", &[&self.nom_exercici(any)]), r, vec![], sp)
            }
            _ => return Err(Error::NoTrobat(self.t("err.no_trobat"))),
        };
        let rebuts = self.completa_rebuts(rebuts)?;
        let nous: Vec<&RebutPrevist> = rebuts.iter().filter(|r| r.existeix.is_none() && r.total > 0.0).collect();
        Ok(Previsualitzacio {
            titol,
            nous: nous.len(),
            total_nous: round2(nous.iter().map(|r| r.total).sum()),
            sense_mandat: nous.iter().filter(|r| r.forma == "efectiu").count(),
            rebuts,
            sense_tarifa,
            sense_pagador,
        })
    }

    pub(super) fn calcula_quotes(&self, any: i32, p: &Periode) -> Result<(Vec<RebutPrevist>, Vec<String>)> {
        let mut st = self
            .conn
            .prepare("SELECT * FROM tarifes WHERE tipus = 'quota_soci' AND estat = 'actiu' AND periodicitat = ? ORDER BY id")?;
        let mut tarifes: HashMap<String, (String, f64)> = HashMap::new();
        let files: Vec<(String, String, f64)> = st
            .query_map([p.2], |r| {
                let ts: Option<rusqlite::types::Value> = r.get("tipus_soci")?;
                let ts = match ts {
                    Some(rusqlite::types::Value::Integer(i)) => i.to_string(),
                    Some(rusqlite::types::Value::Text(t)) => t,
                    _ => String::new(),
                };
                Ok((ts, r.get("nom")?, r.get("import")?))
            })?
            .collect::<std::result::Result<_, _>>()?;
        for (ts, nom, import) in files {
            tarifes.entry(ts).or_insert((nom, import));
        }
        let mut st = self.conn.prepare(&format!(
            "SELECT s.id, s.persona_id, s.numero, s.tipus, {NOM_PERSONA_SQL} FROM socis s JOIN persones p ON p.id = s.persona_id \
             WHERE s.estat = 'actiu' AND (s.data_alta IS NULL OR s.data_alta <= ?) AND (s.data_baixa IS NULL OR s.data_baixa >= ?) \
             ORDER BY CAST(s.numero AS INTEGER), s.numero, p.cognoms, p.nom"
        ))?;
        type S = (i64, i64, Option<String>, Option<rusqlite::types::Value>, String);
        let socis: Vec<S> = st
            .query_map(params![p.4, p.3], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?
            .collect::<std::result::Result<_, _>>()?;
        let mut sense = vec![];
        let mut rebuts = vec![];
        for (id, persona, numero, tipus, nom) in socis {
            let tipus = match tipus {
                Some(rusqlite::types::Value::Integer(i)) => i.to_string(),
                Some(rusqlite::types::Value::Text(t)) => t,
                _ => String::new(),
            };
            let Some((tnom, import)) = tarifes.get(&tipus).or_else(|| tarifes.get("")) else {
                sense.push(nom);
                continue;
            };
            if *import <= 0.0 {
                continue;
            }
            let numero = numero.filter(|n| !n.is_empty());
            rebuts.push(RebutPrevist {
                persona_id: persona,
                nom,
                concepte: self.tf("rebut.concepte_quota", &[&p.1]),
                tipus: "quota_soci".into(),
                periode: p.1.clone(),
                clau: format!("soci:{id}:{any}-{}", p.0),
                linies: vec![Linia {
                    concepte: match &numero {
                        Some(n) => format!("{tnom} · {}", self.tf("rebut.num_soci", &[n])),
                        None => tnom.clone(),
                    },
                    import: round2(*import),
                    alumne_id: None,
                }],
                total: 0.0,
                mandat_id: None,
                forma: String::new(),
                existeix: None,
            });
        }
        Ok((rebuts, sense))
    }

    pub(super) fn calcula_escola(&self, curs: i64, p: &Periode) -> Result<(Vec<RebutPrevist>, Vec<String>, Vec<String>)> {
        let que = p.2;
        let nom_curs: String = self.conn.query_row("SELECT nom FROM cursos WHERE id = ?", [curs], |r| r.get(0))?;
        let pct = |k: &str| {
            self.config(k)
                .ok()
                .flatten()
                .and_then(|v| v.replace(',', ".").parse::<f64>().ok())
                .unwrap_or(0.0)
        };
        let (pct_soci, pct_germans) = (pct("descompte_soci"), pct("descompte_germans"));
        let sql = if que == "matricula" {
            "SELECT id, nom, import, assignatura_id FROM tarifes WHERE tipus = 'matricula' AND estat = 'actiu' AND ?1 = ?1 ORDER BY id"
        } else {
            "SELECT id, nom, import, assignatura_id FROM tarifes WHERE tipus = 'classe' AND estat = 'actiu' AND periodicitat = ?1 ORDER BY id"
        };
        let mut st = self.conn.prepare(sql)?;
        let tarifes: Vec<(i64, String, f64, Option<i64>)> = st
            .query_map([que], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
            .collect::<std::result::Result<_, _>>()?;
        let mut per_assig: HashMap<i64, (i64, String, f64)> = HashMap::new();
        let mut generals = vec![];
        for (id, nom, import, assig) in &tarifes {
            match assig {
                Some(a) => {
                    per_assig.entry(*a).or_insert((*id, nom.clone(), *import));
                }
                None => generals.push((nom.clone(), *import)),
            }
        }
        let mut st = self.conn.prepare(
            "SELECT al.id, al.persona_id, al.pagador_id, al.descompte_pct, p.nom, p.cognoms, p.data_naixement, m.id FROM matricules m \
             JOIN alumnes al ON al.id = m.alumne_id JOIN persones p ON p.id = al.persona_id \
             WHERE m.curs_id = ? AND m.estat = 'actiu' AND al.estat = 'actiu' ORDER BY p.cognoms, p.nom",
        )?;
        type A = (i64, i64, Option<i64>, Option<f64>, String, Option<String>, Option<String>, i64);
        let alumnes: Vec<A> = st
            .query_map([curs], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                ))
            })?
            .collect::<std::result::Result<_, _>>()?;
        let mut st = self.conn.prepare(
            "SELECT mg.matricula_id, g.assignatura_id FROM matricules m JOIN matricula_grups mg ON mg.matricula_id = m.id \
             JOIN grups g ON g.id = mg.grup_id JOIN assignatures a ON a.id = g.assignatura_id \
             WHERE m.curs_id = ? AND m.estat = 'actiu' AND g.estat = 'actiu' ORDER BY mg.matricula_id, a.nom",
        )?;
        let mut grups: HashMap<i64, Vec<i64>> = HashMap::new();
        for x in st.query_map([curs], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))? {
            let (m, a) = x?;
            grups.entry(m).or_default().push(a);
        }
        let (mut sense_tarifa, mut sense_pagador) = (vec![], vec![]);
        // Pagador → [(alumne, persona, descompte, nom, línies, subtotal)]
        type Fill = (i64, i64, f64, String, Vec<Linia>, f64);
        let mut per_pagador: Vec<(i64, Vec<Fill>)> = vec![];
        for (al, persona, pagador, desc, nom, cognoms, naix, matricula) in alumnes {
            let nom = format!("{nom} {}", cognoms.unwrap_or_default()).trim().to_string();
            let mut linies: Vec<Linia> = generals
                .iter()
                .map(|(t, i)| Linia {
                    concepte: format!("{t} — {nom}"),
                    import: round2(*i),
                    alumne_id: Some(al),
                })
                .collect();
            let mut vistes = vec![];
            for a in grups.get(&matricula).into_iter().flatten() {
                if let Some((tid, t, i)) = per_assig.get(a) {
                    if !vistes.contains(tid) {
                        vistes.push(*tid);
                        linies.push(Linia {
                            concepte: format!("{t} — {nom}"),
                            import: round2(*i),
                            alumne_id: Some(al),
                        });
                    }
                }
            }
            if linies.is_empty() {
                if !tarifes.is_empty() {
                    sense_tarifa.push(nom);
                }
                continue;
            }
            let Some(pag) = self.pagador_alumne(al, pagador, persona, naix.as_deref())? else {
                sense_pagador.push(nom);
                continue;
            };
            let subtotal: f64 = linies.iter().map(|l| l.import).sum();
            let f = (al, persona, desc.unwrap_or(0.0), nom, linies, subtotal);
            match per_pagador.iter_mut().find(|(p, _)| *p == pag) {
                Some((_, v)) => v.push(f),
                None => per_pagador.push((pag, vec![f])),
            }
        }
        let mut rebuts = vec![];
        for (pagador, mut fills) in per_pagador {
            // El germà amb més import paga sencer; els altres tenen el descompte de germans
            fills.sort_by(|a, b| b.5.partial_cmp(&a.5).unwrap_or(std::cmp::Ordering::Equal));
            let pagador_soci = self.es_soci_actiu(pagador)?;
            let mut linies = vec![];
            for (i, (al, persona, desc, nom, ls, subtotal)) in fills.into_iter().enumerate() {
                linies.extend(ls);
                if que == "matricula" {
                    continue;
                }
                let mut parts = vec![];
                let mut pct = 0.0;
                if pct_soci > 0.0 && (pagador_soci || self.es_soci_actiu(persona)?) {
                    pct += pct_soci;
                    parts.push(self.tf("desc.soci", &[&fmt_pct(pct_soci)]));
                }
                if pct_germans > 0.0 && i > 0 {
                    pct += pct_germans;
                    parts.push(self.tf("desc.germans", &[&fmt_pct(pct_germans)]));
                }
                if desc > 0.0 {
                    pct += desc;
                    parts.push(self.tf("desc.alumne", &[&fmt_pct(desc)]));
                }
                let pct = pct.min(100.0);
                if pct > 0.0 {
                    linies.push(Linia {
                        concepte: format!("{} — {nom}", self.tf("desc.linia", &[&parts.join(", ")])),
                        import: -round2(subtotal * pct / 100.0),
                        alumne_id: Some(al),
                    });
                }
            }
            let nom: String = self.conn.query_row(
                &format!("SELECT {NOM_PERSONA_SQL} FROM persones p WHERE p.id = ?"),
                [pagador],
                |r| r.get(0),
            )?;
            rebuts.push(RebutPrevist {
                persona_id: pagador,
                nom,
                concepte: if que == "matricula" {
                    self.tf("rebut.concepte_matricula", &[&nom_curs])
                } else {
                    self.tf("rebut.concepte_escola", &[&p.1])
                },
                tipus: if que == "matricula" { "matricula" } else { "classe" }.into(),
                periode: p.1.clone(),
                clau: format!("escola:{pagador}:{curs}:{}", p.0),
                linies,
                total: 0.0,
                mandat_id: None,
                forma: String::new(),
                existeix: None,
            });
        }
        rebuts.sort_by(|a, b| db::compara_alfa(&a.nom, &b.nom));
        Ok((rebuts, sense_tarifa, sense_pagador))
    }

    /// Total, forma de pagament (domiciliació si hi ha mandat actiu) i si ja s'havia fet
    /// Un rebut per inscripció amb import; els menors que són alumnes, a nom de qui paga les seues classes
    pub(super) fn calcula_activitat(&self, activitat: i64) -> Result<(String, Vec<RebutPrevist>)> {
        let (nom, data): (String, String) = self
            .conn
            .query_row("SELECT nom, data FROM activitats WHERE id = ?", [activitat], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?
            .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
        type Ins = (i64, i64, String, Option<String>, Option<String>, Option<i64>, Option<i64>, i64, f64);
        let mut st = self.conn.prepare(
            "SELECT i.id, i.persona_id, p.nom, p.cognoms, p.data_naixement, al.id, al.pagador_id, i.places, i.import \
             FROM activitat_inscripcions i JOIN persones p ON p.id = i.persona_id LEFT JOIN alumnes al ON al.persona_id = p.id \
             WHERE i.activitat_id = ? AND COALESCE(i.import, 0) > 0 ORDER BY p.cognoms, p.nom",
        )?;
        let files: Vec<Ins> = st
            .query_map([activitat], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                    r.get(8)?,
                ))
            })?
            .collect::<std::result::Result<_, _>>()?;
        let mut rebuts = vec![];
        for (id, persona, pnom, cognoms, naix, alumne, pag, places, import) in files {
            let mut pagador = persona;
            if let Some(al) = alumne {
                if !naix.as_deref().is_some_and(es_major_edat) {
                    pagador = self.pagador_alumne(al, pag, persona, naix.as_deref())?.unwrap_or(persona);
                }
            }
            let nom_pagador = if pagador == persona {
                crate::persones::nom_complet(&Some(pnom.clone()), &cognoms)
            } else {
                self.conn.query_row(
                    &format!("SELECT {NOM_PERSONA_SQL} FROM persones p WHERE p.id = ?"),
                    [pagador],
                    |r| r.get(0),
                )?
            };
            let natural = format!("{pnom} {}", cognoms.as_deref().unwrap_or("")).trim().to_string();
            let extra = if places > 1 {
                format!(" ({})", self.tf("act.n_places", &[&places.to_string()]))
            } else {
                String::new()
            };
            rebuts.push(RebutPrevist {
                persona_id: pagador,
                nom: nom_pagador,
                concepte: self.tf("rebut.concepte_activitat", &[&nom]),
                tipus: "activitat".into(),
                periode: data_llegible_zero(&data),
                clau: format!("activitat:{activitat}:{id}"),
                linies: vec![Linia {
                    concepte: format!("{nom} — {natural}{extra}"),
                    import: round2(import),
                    alumne_id: None,
                }],
                total: 0.0,
                mandat_id: None,
                forma: String::new(),
                existeix: None,
            });
        }
        Ok((nom, rebuts))
    }

    /// La quota anual de cada entitat federada d'alta, a nom de qui la representa
    pub(super) fn calcula_federades(&self, any: i32) -> Result<(Vec<RebutPrevist>, Vec<String>)> {
        let exercici = self.nom_exercici(any);
        let concepte = self.tf("rebut.concepte_federada", &[&exercici]);
        type Fed = (i64, String, Option<String>, Option<i64>, f64, Option<String>);
        let mut st = self.conn.prepare(&format!(
            "SELECT e.id, e.nom, e.numero, e.persona_id, e.quota, {NOM_PERSONA_SQL} FROM entitats_federades e LEFT JOIN persones p ON p.id = e.persona_id \
             WHERE e.estat = 'actiu' AND COALESCE(e.quota, 0) > 0 ORDER BY e.nom COLLATE ALFA"
        ))?;
        let files: Vec<Fed> = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?
            .collect::<std::result::Result<_, _>>()?;
        let (mut rebuts, mut sense) = (vec![], vec![]);
        for (id, nom, numero, persona, quota, rep) in files {
            let Some(persona) = persona else {
                sense.push(nom);
                continue;
            };
            let num = numero
                .filter(|n| !n.is_empty())
                .map(|n| format!(" ({})", self.tf("rebut.num_federada", &[&n])))
                .unwrap_or_default();
            rebuts.push(RebutPrevist {
                persona_id: persona,
                nom: format!("{nom} · {}", rep.unwrap_or_default()),
                concepte: concepte.clone(),
                tipus: "quota_entitat".into(),
                periode: exercici.clone(),
                clau: format!("entitat:{id}:{any}"),
                linies: vec![Linia {
                    concepte: format!("{concepte} — {nom}{num}"),
                    import: round2(quota),
                    alumne_id: None,
                }],
                total: 0.0,
                mandat_id: None,
                forma: String::new(),
                existeix: None,
            });
        }
        Ok((rebuts, sense))
    }

    pub(super) fn completa_rebuts(&self, mut rebuts: Vec<RebutPrevist>) -> Result<Vec<RebutPrevist>> {
        for r in rebuts.iter_mut() {
            r.total = round2(r.linies.iter().map(|l| l.import).sum());
            r.mandat_id = self.mandat_actiu(r.persona_id)?;
            r.forma = if r.mandat_id.is_some() { "domiciliacio" } else { "efectiu" }.into();
            r.existeix = self
                .conn
                .query_row("SELECT numero FROM rebuts WHERE clau = ?", [&r.clau], |x| x.get(0))
                .optional()?;
        }
        Ok(rebuts)
    }

    pub(super) fn mandat_actiu(&self, persona: i64) -> Result<Option<i64>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id FROM mandats WHERE persona_id = ? AND estat = 'actiu' ORDER BY data_signatura DESC LIMIT 1",
                [persona],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// Fa els rebuts que encara no existeixen. Torna (quants, import, títol)
    pub fn genera_rebuts(&mut self, d: &DemandaRebuts, data: &str) -> Result<(usize, f64, String)> {
        let data = if data_valida(data) { data.to_string() } else { avui() };
        let p = self.previsualitza_rebuts(d)?;
        let tx = self.conn.unchecked_transaction()?;
        let any = &data[..4];
        let mut seguent = self.ultim_numero_rebut(any)? + 1;
        let (mut n, mut total) = (0, 0.0);
        for r in &p.rebuts {
            if r.existeix.is_some() || r.total <= 0.0 {
                continue;
            }
            tx.execute(
                "INSERT INTO rebuts(numero, persona_id, concepte, tipus, periode, data_emissio, import, forma_pagament, estat, mandat_id, clau) \
                 VALUES(?,?,?,?,?,?,?,?,'per_cobrar',?,?)",
                params![format!("{any}/{seguent:04}"), r.persona_id, r.concepte, r.tipus, r.periode, data, r.total, r.forma, r.mandat_id, r.clau],
            )?;
            seguent += 1;
            let id = tx.last_insert_rowid();
            for (i, l) in r.linies.iter().enumerate() {
                tx.execute(
                    "INSERT INTO rebut_linies(rebut_id, concepte, import, alumne_id, ordre) VALUES(?,?,?,?,?)",
                    params![id, l.concepte, l.import, l.alumne_id, i as i64 + 1],
                )?;
            }
            n += 1;
            total += r.total;
        }
        if let (Some(a), "activitat") = (d.activitat, d.tipus.as_str()) {
            // Cada inscripció apunta al seu rebut
            tx.execute(
                "UPDATE activitat_inscripcions SET rebut_id = (SELECT r.id FROM rebuts r \
                 WHERE r.clau = 'activitat:' || activitat_inscripcions.activitat_id || ':' || activitat_inscripcions.id) \
                 WHERE activitat_id = ? AND rebut_id IS NULL",
                [a],
            )?;
        }
        tx.commit()?;
        self.audita(
            "genera_rebuts",
            Some("rebuts"),
            None,
            Some(&format!("{} {}: {n}", d.tipus, p.titol)),
        )?;
        Ok((n, round2(total), p.titol))
    }

    pub(super) fn ultim_numero_rebut(&self, any: &str) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT COALESCE(MAX(CAST(substr(numero, 6) AS INTEGER)), 0) FROM rebuts WHERE numero LIKE ?",
            [format!("{any}/%")],
            |r| r.get(0),
        )?)
    }

    /// Número correlatiu de rebut per any: «2026/0001»
    pub(crate) fn numero_rebut_nou(&self, data: Option<&str>) -> Result<String> {
        let hui = avui();
        let any = &data.filter(|d| d.len() >= 4).unwrap_or(&hui)[..4];
        Ok(format!("{any}/{:04}", self.ultim_numero_rebut(any)? + 1))
    }

    /// Si el rebut té línies, l'import és la suma
    pub(crate) fn recalcula_rebut(&self, id: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE rebuts SET import = ROUND((SELECT SUM(import) FROM rebut_linies WHERE rebut_id = ?1), 2) \
             WHERE id = ?1 AND EXISTS (SELECT 1 FROM rebut_linies WHERE rebut_id = ?1)",
            [id],
        )?;
        Ok(())
    }

    /// Pagat, anul·lat, retornat o desfer el pagament (com accio_rebut de PHP)
    pub fn accio_rebut(&mut self, id: i64, accio: &str, forma: Option<&str>, data: Option<&str>) -> Result<String> {
        self.requereix("economia.edit")?;
        let remesa: Option<Option<i64>> = self
            .conn
            .query_row("SELECT remesa_id FROM rebuts WHERE id = ?", [id], |r| r.get(0))
            .optional()?;
        let Some(remesa) = remesa else {
            return Err(Error::NoTrobat(self.t("err.no_trobat")));
        };
        let missatge = match accio {
            "pagat" => {
                let forma = forma.filter(|f| FORMES.contains(f)).unwrap_or("efectiu");
                let data = data.filter(|d| data_valida(d)).map(str::to_string).unwrap_or_else(avui);
                self.conn.execute(
                    "UPDATE rebuts SET estat = 'pagat', forma_pagament = ?, data_pagament = ? WHERE id = ?",
                    params![forma, data, id],
                )?;
                self.t("rebut.fet_pagat")
            }
            "anulla" => {
                self.conn.execute(
                    "UPDATE rebuts SET estat = 'anullat' WHERE id = ? AND estat IN ('per_cobrar', 'retornat')",
                    [id],
                )?;
                self.t("rebut.fet_anullat")
            }
            "retornat" => {
                let referencia: String = match remesa {
                    Some(r) => self
                        .conn
                        .query_row("SELECT referencia FROM remeses WHERE id = ?", [r], |x| x.get(0))
                        .optional()?
                        .unwrap_or_default(),
                    None => String::new(),
                };
                let nota = self.tf("rebut.nota_retornat", &[&data_llegible(&avui()), &referencia]);
                self.conn.execute(
                    "UPDATE rebuts SET estat = 'retornat', data_pagament = NULL, observacions = trim(COALESCE(observacions, '') || char(10) || ?) WHERE id = ?",
                    params![nota, id],
                )?;
                self.t("rebut.fet_retornat")
            }
            "desfes" => {
                self.conn
                    .execute("UPDATE rebuts SET estat = 'per_cobrar', data_pagament = NULL WHERE id = ?", [id])?;
                self.t("desat")
            }
            _ => return Err(Error::NoTrobat(self.t("err.no_trobat"))),
        };
        self.audita(&format!("rebut_{accio}"), Some("rebuts"), Some(id), None)?;
        Ok(missatge)
    }
}

/// «07/03/2026», com data_llegible de PHP
pub fn data_llegible_zero(d: &str) -> String {
    match NaiveDate::parse_from_str(d.get(..10).unwrap_or(d), "%Y-%m-%d") {
        Ok(x) => x.format("%d/%m/%Y").to_string(),
        Err(_) => d.to_string(),
    }
}

/// «7/3/2026»
pub fn data_llegible(d: &str) -> String {
    match NaiveDate::parse_from_str(d.get(..10).unwrap_or(d), "%Y-%m-%d") {
        Ok(x) => format!("{}/{}/{}", x.day(), x.month(), x.year()),
        Err(_) => d.to_string(),
    }
}
