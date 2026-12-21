// Pantalles pròpies de l'associació: junta directiva, comunicats, repertori, els resums de la fitxa d'una
// subvenció i d'una activitat, el que penja de la fitxa d'una persona i els avisos de la pantalla d'inici.
// Copyright (C) 2026 José Vicente Sanjuan
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::documents::{nom_llista, Bloc, Camps, Document, Full, ORDRE_CARRECS_SQL};
use crate::economia::{data_llegible_zero as dl, euros};
use crate::entitats::{Valors, NOM_PERSONA_SQL};
use crate::{avui, Compas, Error, Result};
use chrono::{Local, Months, NaiveDate};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/* ---------- Junta ---------- */

#[derive(Debug, Clone, Serialize)]
pub struct CarrecJunta {
    pub id: i64,
    pub carrec: String,
    pub persona: String,
    pub persona_id: i64,
    pub data_inici: Option<String>,
    pub data_fi: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Renovacio {
    pub eleccio: String,
    pub limit: String,
    pub dies: i64,
    pub anys: i64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Junta {
    pub vigents: Vec<CarrecJunta>,
    /// Juntes anteriors: període i càrrecs
    pub historial: Vec<(String, Vec<CarrecJunta>)>,
    pub renovacio: Option<Renovacio>,
    pub anys_mandat: Option<i64>,
    pub pot_editar: bool,
}

/* ---------- Comunicats ---------- */

#[derive(Debug, Clone, Serialize)]
pub struct Destinataris {
    pub grups: Vec<(String, String)>,
    pub grup: String,
    pub adreces: Vec<String>,
    pub sense: Vec<(i64, String)>,
    pub historial: Vec<Valors>,
    pub pot_editar: bool,
}

/* ---------- Repertori ---------- */

#[derive(Debug, Clone, Default, Deserialize)]
pub struct FiltreRepertori {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub tipus: String,
    #[serde(default)]
    pub agrupacio: String,
    #[serde(default)]
    pub estat: String,
    #[serde(default)]
    pub dig: String,
    #[serde(default)]
    pub ordre: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ObraRepertori {
    pub id: i64,
    pub numero_arxiu: Option<String>,
    pub titol: String,
    pub tipus: Option<String>,
    pub compositor: Option<String>,
    pub arranjador: Option<String>,
    pub agrupacions: Option<String>,
    pub ubicacio: Option<String>,
    pub material: Option<String>,
    pub estat: String,
    pub digitalitzada: bool,
    pub observacions: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Repertori {
    pub obres: Vec<ObraRepertori>,
    pub total: i64,
    pub per_revisar: i64,
    pub digitalitzades: i64,
    pub tipus: Vec<(String, String)>,
    pub agrupacions: Vec<(String, String)>,
    pub estats: Vec<(String, String)>,
    pub pot_editar: bool,
}

/* ---------- Seccions de fitxa ---------- */

#[derive(Debug, Clone, Serialize)]
pub struct Requisit {
    pub id: i64,
    pub nom: String,
    pub descripcio: Option<String>,
    pub fet: bool,
    pub data_fet: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResumSubvencio {
    pub concedit: f64,
    pub justificar: f64,
    pub justificat: f64,
    pub falta_justificar: f64,
    pub cobrat: f64,
    pub falta_cobrar: f64,
    /// Termini que encara queda (més de 30 dies: si en falten menys ja ix l'avís de la fitxa)
    pub termini: Option<String>,
    pub requisits: Vec<Requisit>,
    pub pot_editar: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResumActivitat {
    pub inscripcions: i64,
    pub places: i64,
    pub lliures: Option<i64>,
    pub import: f64,
    pub amb_rebut: i64,
    pub economia: bool,
    /// Si hi ha inscripcions amb import i sense rebut (i es poden fer)
    pub pot_fer_rebuts: bool,
}

/* ---------- Avisos d'inici ---------- */

#[derive(Debug, Clone, Serialize)]
pub struct ItemAvis {
    pub text: String,
    pub etiquetes: Vec<String>,
    pub perill: bool,
    pub e: Option<String>,
    pub id: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AvisInici {
    /// error, atencio o info
    pub tipus: &'static str,
    pub titol: Option<String>,
    pub text: Option<String>,
    /// On porta l'enllaç: [ruta, paràmetres]
    pub ruta: Option<(String, Vec<(String, String)>)>,
    pub enllac: Option<String>,
    pub items: Vec<ItemAvis>,
}

/// Xifra, text, ruta i paràmetres de la ruta
pub type Targeta = (String, String, String, Vec<(String, String)>);

#[derive(Debug, Clone, Serialize)]
pub struct Inici {
    pub avisos: Vec<AvisInici>,
    pub activitats: Vec<ItemAvis>,
    pub targetes: Vec<Targeta>,
}

/// Text sense accents i en minúscules (per a ordenar com PHP normalitza_text)
pub fn normalitza_text(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// Ordre natural sense majúscules: «ARX-9» abans que «ARX-10»
pub fn cmp_natural(a: &str, b: &str) -> Ordering {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let mut n1 = String::new();
                while let Some(c) = x.peek().copied().filter(char::is_ascii_digit) {
                    n1.push(c);
                    x.next();
                }
                let mut n2 = String::new();
                while let Some(c) = y.peek().copied().filter(char::is_ascii_digit) {
                    n2.push(c);
                    y.next();
                }
                let (t1, t2) = (n1.trim_start_matches('0'), n2.trim_start_matches('0'));
                let o = t1.len().cmp(&t2.len()).then_with(|| t1.cmp(t2));
                if o != Ordering::Equal {
                    return o;
                }
            }
            (Some(c), Some(d)) => {
                if c != d {
                    return c.cmp(&d);
                }
                x.next();
                y.next();
            }
        }
    }
}

fn dies_fins(d: &str) -> i64 {
    match NaiveDate::parse_from_str(d, "%Y-%m-%d") {
        Ok(x) => (x - Local::now().date_naive()).num_days(),
        Err(_) => 0,
    }
}

impl Compas {
    fn carrec_junta(&self, c: &Valors) -> CarrecJunta {
        CarrecJunta {
            id: c.i("id").unwrap_or(0),
            carrec: self.nom_carrec(c),
            persona: nom_llista(c),
            persona_id: c.i("persona_id").unwrap_or(0),
            data_inici: c.s("data_inici"),
            data_fi: c.s("data_fi"),
        }
    }

    fn avis_actiu(&self, avis: &str) -> bool {
        !self
            .cfg("avisos_desactivats")
            .unwrap_or_default()
            .split(',')
            .any(|x| x.trim() == avis)
    }

    /// Quan s'ha de renovar la junta (a partir de l'inici de la presidència actual i dels anys de mandat)
    pub fn renovacio_junta(&self) -> Result<Option<Renovacio>> {
        let anys: i64 = self.cfg("junta_anys_mandat").and_then(|a| a.parse().ok()).unwrap_or(0);
        let pres = self.carrecs_vigents()?.into_iter().find(|c| c.txt("carrec") == "presidencia");
        let (Some(p), true) = (pres, anys >= 1) else {
            return Ok(None);
        };
        let Some(inici) = p.s("data_inici") else {
            return Ok(None);
        };
        let Some(limit) = NaiveDate::parse_from_str(&inici, "%Y-%m-%d")
            .ok()
            .and_then(|d| d.checked_add_months(Months::new(12 * anys as u32)))
            .map(|d| d.format("%Y-%m-%d").to_string())
        else {
            return Ok(None);
        };
        let dies = dies_fins(&limit);
        let text = self.tf(
            if dies < 0 { "junta.renovacio_passada" } else { "junta.renovacio" },
            &[&dl(&inici), &anys.to_string(), &dl(&limit)],
        );
        Ok(Some(Renovacio {
            eleccio: inici,
            limit,
            dies,
            anys,
            text,
        }))
    }

    pub fn junta(&self) -> Result<Junta> {
        self.requereix("societat.view")?;
        let vigents = self.carrecs_vigents()?.iter().map(|c| self.carrec_junta(c)).collect();
        let anteriors = self.consulta(
            &format!(
                "SELECT t.*, p.nom, p.cognoms FROM carrecs t JOIN persones p ON p.id = t.persona_id \
                 WHERE t.data_fi IS NOT NULL AND t.data_fi < date('now','localtime') ORDER BY t.data_fi DESC, {ORDRE_CARRECS_SQL}"
            ),
            [],
        )?;
        let mut historial: Vec<(String, Vec<CarrecJunta>)> = vec![];
        for c in &anteriors {
            let periode = format!(
                "{} – {}",
                c.s("data_inici").map(|d| dl(&d)).unwrap_or_default(),
                dl(&c.txt("data_fi"))
            );
            match historial.iter_mut().find(|(p, _)| *p == periode) {
                Some(g) => g.1.push(self.carrec_junta(c)),
                None => historial.push((periode, vec![self.carrec_junta(c)])),
            }
        }
        Ok(Junta {
            vigents,
            historial,
            renovacio: self.renovacio_junta()?,
            anys_mandat: self.cfg("junta_anys_mandat").and_then(|a| a.parse().ok()),
            pot_editar: self.pot("societat.edit"),
        })
    }

    pub fn desa_mandat_junta(&mut self, anys: Option<i64>) -> Result<()> {
        self.requereix("societat.edit")?;
        let v = anys.filter(|a| (1..=20).contains(a)).map(|a| a.to_string());
        crate::db::desa_config(&self.conn, "junta_anys_mandat", v.as_deref())?;
        Ok(())
    }

    /// Posa data de fi a tots els càrrecs actuals. Retorna el missatge
    pub fn tanca_junta(&mut self, data: &str) -> Result<String> {
        self.requereix("societat.edit")?;
        let data = if crate::data_valida(data) { data.to_string() } else { avui() };
        let n = self
            .conn
            .execute("UPDATE carrecs SET data_fi = ?1 WHERE data_fi IS NULL OR data_fi > ?1", [&data])?;
        self.audita("tanca_junta", Some("carrecs"), None, Some(&format!("{data} · {n}")))?;
        Ok(self.tf("junta.tancada", &[&n.to_string(), &dl(&data)]))
    }

    /* ---------- Comunicats ---------- */

    fn grups_destinataris(&self) -> Result<Vec<(String, String)>> {
        let escola = self.modul_actiu("escola");
        let mut g = vec![("socis".to_string(), self.t("com.socis"))];
        if self.modul_actiu("junta") {
            g.push(("junta".into(), self.t("com.junta")));
        }
        if escola {
            g.push(("professorat".into(), self.t("com.professorat")));
            g.push(("families".into(), self.t("com.families")));
        }
        g.push(("tothom".into(), self.t("com.tothom")));
        if self.modul_actiu("agrupacions") {
            for a in self.consulta("SELECT id, nom FROM agrupacions WHERE estat = 'actiu' ORDER BY nom", [])? {
                g.push((format!("agrupacio:{}", a.txt("id")), self.tf("com.agrupacio", &[&a.txt("nom")])));
            }
        }
        if escola {
            if let Some(curs) = self.curs_actual()? {
                for gr in self.consulta(
                    "SELECT g.id, a.nom || ' · ' || g.nom AS e FROM grups g JOIN assignatures a ON a.id = g.assignatura_id \
                     WHERE g.curs_id = ? AND g.estat = 'actiu' ORDER BY e",
                    [curs],
                )? {
                    g.push((format!("grup:{}", gr.txt("id")), self.tf("com.grup", &[&gr.txt("e")])));
                }
            }
        }
        Ok(g)
    }

    fn persones_destinataries(&self, grup: &str) -> Result<Vec<Valors>> {
        let curs = self.curs_actual()?.unwrap_or(0);
        let families = |g: Option<i64>| -> Result<Vec<Valors>> {
            let filtre = g
                .map(|g| format!("AND m.id IN (SELECT matricula_id FROM matricula_grups WHERE grup_id = {g})"))
                .unwrap_or_default();
            self.consulta(
                &format!(
                    "SELECT DISTINCT p.id, p.nom, p.cognoms, p.email FROM matricules m JOIN alumnes al ON al.id = m.alumne_id \
                     JOIN tutories tu ON tu.alumne_id = al.id AND tu.rep_comunicacions = 1 JOIN persones p ON p.id = tu.tutor_id \
                     WHERE m.curs_id = ?1 AND m.estat = 'actiu' {filtre} \
                     UNION SELECT DISTINCT p.id, p.nom, p.cognoms, p.email FROM matricules m JOIN alumnes al ON al.id = m.alumne_id \
                     JOIN persones p ON p.id = al.persona_id WHERE m.curs_id = ?1 AND m.estat = 'actiu' \
                     AND p.data_naixement <= date('now','localtime','-18 years') {filtre}"
                ),
                [curs],
            )
        };
        let (tipus, id) = grup
            .split_once(':')
            .map(|(a, b)| (a, b.parse::<i64>().ok()))
            .unwrap_or((grup, None));
        let files = match tipus {
            "socis" => self.consulta(
                "SELECT p.id, p.nom, p.cognoms, p.email FROM socis s JOIN persones p ON p.id = s.persona_id WHERE s.estat = 'actiu'",
                [],
            )?,
            "junta" => self.consulta(
                "SELECT p.id, p.nom, p.cognoms, p.email FROM carrecs t JOIN persones p ON p.id = t.persona_id \
                 WHERE t.data_fi IS NULL OR t.data_fi >= date('now','localtime')",
                [],
            )?,
            "professorat" => self.consulta(
                "SELECT p.id, p.nom, p.cognoms, p.email FROM professors pr JOIN persones p ON p.id = pr.persona_id WHERE pr.estat = 'actiu'",
                [],
            )?,
            "agrupacio" => self.consulta(
                "SELECT p.id, p.nom, p.cognoms, p.email FROM membres m JOIN persones p ON p.id = m.persona_id \
                 WHERE m.estat = 'actiu' AND m.agrupacio_id = ?",
                [id.unwrap_or(0)],
            )?,
            "families" => families(None)?,
            "grup" => families(Some(id.unwrap_or(0)))?,
            "tothom" => self.consulta("SELECT id, nom, cognoms, email FROM persones WHERE actiu = 1", [])?,
            _ => vec![],
        };
        let mut unics: Vec<Valors> = vec![];
        for f in files {
            if !unics.iter().any(|u| u.i("id") == f.i("id")) {
                unics.push(f);
            }
        }
        unics.sort_by_key(nom_llista);
        Ok(unics)
    }

    fn email_valid(e: &str) -> bool {
        regex::Regex::new(r"^[^@\s]+@[^@\s]+\.[^@\s]+$").unwrap().is_match(e)
    }

    pub fn destinataris(&self, grup: Option<&str>) -> Result<Destinataris> {
        self.requereix("societat.view")?;
        let grups = self.grups_destinataris()?;
        let grup = grup.filter(|g| grups.iter().any(|(k, _)| k == g)).unwrap_or("socis").to_string();
        let (mut adreces, mut sense): (Vec<String>, Vec<(i64, String)>) = (vec![], vec![]);
        for p in self.persones_destinataries(&grup)? {
            let e = p.txt("email").trim().to_string();
            if !e.is_empty() && Self::email_valid(&e) {
                // Una adreça compartida (pare i mare) només una vegada
                if !adreces.iter().any(|a| a.to_lowercase() == e.to_lowercase()) {
                    adreces.push(e);
                }
            } else {
                sense.push((p.i("id").unwrap_or(0), nom_llista(&p)));
            }
        }
        Ok(Destinataris {
            grups,
            grup,
            adreces,
            sense,
            historial: self.consulta("SELECT * FROM comunicats ORDER BY data DESC, id DESC LIMIT 15", [])?,
            pot_editar: self.pot("societat.edit"),
        })
    }

    pub fn registra_comunicat(&mut self, grup: &str, data: &str, assumpte: &str, cos: Option<&str>) -> Result<i64> {
        self.requereix("societat.edit")?;
        let assumpte = assumpte.trim();
        if assumpte.is_empty() {
            return Err(Error::validacio(Some("assumpte"), self.t("err.obligatori")));
        }
        let d = self.destinataris(Some(grup))?;
        let nom_grup = d.grups.iter().find(|(k, _)| *k == d.grup).map(|x| x.1.clone()).unwrap_or_default();
        let data = if crate::data_valida(data) { data.to_string() } else { avui() };
        let usuari = self.usuari().map(|u| u.usuari.clone());
        self.conn.execute(
            "INSERT INTO comunicats(data, destinataris, n_destinataris, adreces, assumpte, cos, usuari) VALUES(?,?,?,?,?,?,?)",
            rusqlite::params![
                data,
                nom_grup,
                d.adreces.len() as i64,
                d.adreces.join("; "),
                assumpte,
                cos.filter(|c| !c.trim().is_empty()),
                usuari
            ],
        )?;
        let id = self.conn.last_insert_rowid();
        self.audita("comunicat", Some("comunicats"), Some(id), Some(assumpte))?;
        Ok(id)
    }

    /* ---------- Repertori ---------- */

    fn obres_repertori(&self, f: &FiltreRepertori) -> Result<Vec<ObraRepertori>> {
        let mut on = vec!["1=1".to_string()];
        let mut vals: Vec<rusqlite::types::Value> = vec![];
        let q = f.q.trim();
        if !q.is_empty() {
            on.push(
                "(t.titol LIKE ? OR t.compositor LIKE ? OR t.arranjador LIKE ? OR t.numero_arxiu LIKE ? OR t.ubicacio LIKE ? \
                 OR t.material LIKE ? OR t.observacions LIKE ? OR tp.nom LIKE ?)"
                    .into(),
            );
            for _ in 0..8 {
                vals.push(format!("%{q}%").into());
            }
        }
        match f.tipus.as_str() {
            "" => {}
            "cap" => on.push("t.tipus_id IS NULL".into()),
            t => {
                on.push("t.tipus_id = ?".into());
                vals.push(t.parse::<i64>().unwrap_or(0).into());
            }
        }
        match f.agrupacio.as_str() {
            "" => {}
            "cap" => on.push("t.id NOT IN (SELECT obra_id FROM obra_agrupacions)".into()),
            a => {
                on.push("t.id IN (SELECT obra_id FROM obra_agrupacions WHERE agrupacio_id = ?)".into());
                vals.push(a.parse::<i64>().unwrap_or(0).into());
            }
        }
        if crate::associacio::ESTATS_OBRA.contains(&f.estat.as_str()) {
            on.push("t.estat = ?".into());
            vals.push(f.estat.clone().into());
        }
        if f.dig == "0" || f.dig == "1" {
            on.push("t.digitalitzada = ?".into());
            vals.push(f.dig.parse::<i64>().unwrap_or(0).into());
        }
        let files = self.consulta(
            &format!(
                "SELECT t.*, tp.nom AS tipus_nom, tp.ordre AS tipus_ordre, \
                 (SELECT group_concat(a.nom, ', ') FROM obra_agrupacions oa JOIN agrupacions a ON a.id = oa.agrupacio_id WHERE oa.obra_id = t.id) AS agrupacions \
                 FROM obres t LEFT JOIN tipus_obres tp ON tp.id = t.tipus_id WHERE {}",
                on.join(" AND ")
            ),
            rusqlite::params_from_iter(vals),
        )?;
        let clau = |o: &Valors| -> (String, String) {
            let titol = normalitza_text(&o.txt("titol"));
            let o_tilde = |s: String| if s.is_empty() { "~".to_string() } else { s };
            match f.ordre.as_str() {
                "compositor" => (o_tilde(normalitza_text(&o.txt("compositor"))), titol),
                "numero" => (o.s("numero_arxiu").map(|n| n.to_lowercase()).unwrap_or_else(|| "~".into()), titol),
                "tipus" => (
                    format!(
                        "{:09}{}",
                        o.i("tipus_ordre").unwrap_or(999_999_999),
                        normalitza_text(&o.txt("tipus_nom"))
                    ),
                    titol,
                ),
                "ubicacio" => (o_tilde(o.txt("ubicacio").to_lowercase()), titol),
                _ => (titol, normalitza_text(&o.txt("compositor"))),
            }
        };
        let mut amb: Vec<((String, String), Valors)> = files.into_iter().map(|o| (clau(&o), o)).collect();
        amb.sort_by(|(a, _), (b, _)| cmp_natural(&a.0, &b.0).then_with(|| cmp_natural(&a.1, &b.1)));
        Ok(amb
            .into_iter()
            .map(|(_, o)| ObraRepertori {
                id: o.i("id").unwrap_or(0),
                numero_arxiu: o.s("numero_arxiu"),
                titol: o.txt("titol"),
                tipus: o.s("tipus_nom"),
                compositor: o.s("compositor"),
                arranjador: o.s("arranjador"),
                agrupacions: o.s("agrupacions"),
                ubicacio: o.s("ubicacio"),
                material: o.s("material"),
                estat: o.txt("estat"),
                digitalitzada: o.i("digitalitzada").unwrap_or(0) == 1,
                observacions: o.s("observacions"),
            })
            .collect())
    }

    pub fn repertori(&self, f: &FiltreRepertori) -> Result<Repertori> {
        self.requereix("agrupacions.view")?;
        let n = |sql: &str| -> i64 { self.conn.query_row(sql, [], |r| r.get(0)).unwrap_or(0) };
        let mut tipus = vec![("cap".to_string(), format!("— {} —", self.t("rep.sense_tipus")))];
        tipus.extend(self.opcions_ref("tipus_obres")?.into_iter().map(|(i, n)| (i.to_string(), n)));
        let mut agrupacions: Vec<(String, String)> = self
            .opcions_ref("agrupacions")?
            .into_iter()
            .map(|(i, n)| (i.to_string(), n))
            .collect();
        agrupacions.push(("cap".into(), format!("— {} —", self.t("rep.sense_agrupacio"))));
        Ok(Repertori {
            obres: self.obres_repertori(f)?,
            total: n("SELECT COUNT(*) FROM obres"),
            per_revisar: n("SELECT COUNT(*) FROM obres WHERE estat IN ('incomplet', 'en_revisio')"),
            digitalitzades: n("SELECT COUNT(*) FROM obres WHERE digitalitzada = 1"),
            tipus,
            agrupacions,
            estats: crate::associacio::ESTATS_OBRA
                .iter()
                .map(|e| (e.to_string(), self.t(&format!("opt.{e}"))))
                .collect(),
            pot_editar: self.pot("agrupacions.edit"),
        })
    }

    fn columnes_repertori(&self) -> Vec<String> {
        [
            "camp.numero_arxiu",
            "camp.titol",
            "rep.tipus_obra",
            "camp.compositor",
            "camp.arranjador",
            "camp.agrupacions",
            "camp.ubicacio",
            "camp.material",
            "camp.estat",
            "camp.digitalitzada",
            "camp.observacions",
        ]
        .iter()
        .map(|k| self.t(k))
        .collect()
    }

    /// El catàleg (amb els filtres) en CSV. Retorna (nom del fitxer, contingut)
    pub fn csv_repertori(&self, f: &FiltreRepertori) -> Result<(String, String)> {
        self.requereix("agrupacions.view")?;
        let mut files = vec![self.columnes_repertori()];
        for o in self.obres_repertori(f)? {
            files.push(vec![
                o.numero_arxiu.unwrap_or_default(),
                o.titol,
                o.tipus.unwrap_or_default(),
                o.compositor.unwrap_or_default(),
                o.arranjador.unwrap_or_default(),
                o.agrupacions.unwrap_or_default(),
                o.ubicacio.unwrap_or_default(),
                o.material.unwrap_or_default(),
                self.t(&format!("opt.{}", o.estat)),
                self.t(if o.digitalitzada { "si" } else { "no" }),
                o.observacions.unwrap_or_default(),
            ]);
        }
        self.audita("exporta", Some("obres"), None, Some("csv"))?;
        Ok((
            format!("repertori-{}.csv", Local::now().format("%Y%m%d")),
            crate::informes::csv(&files),
        ))
    }

    /// El catàleg (amb els filtres) per a imprimir
    pub fn doc_repertori(&mut self, f: &FiltreRepertori) -> Result<Document> {
        let r = self.repertori(f)?;
        let mut descr = vec![self.tf("n_resultats", &[&r.obres.len().to_string()])];
        if !f.q.trim().is_empty() {
            descr.push(format!("«{}»", f.q.trim()));
        }
        for (v, llista) in [(&f.tipus, &r.tipus), (&f.agrupacio, &r.agrupacions), (&f.estat, &r.estats)] {
            if let Some((_, n)) = llista.iter().find(|(k, _)| k == v) {
                descr.push(n.clone());
            }
        }
        if f.dig == "1" || f.dig == "0" {
            descr.push(self.t(if f.dig == "1" {
                "rep.digitalitzades"
            } else {
                "rep.no_digitalitzades"
            }));
        }
        descr.push(dl(&avui()));
        let titol = self.t("menu.repertori");
        let cap = [
            "rep.num",
            "camp.titol",
            "rep.tipus_obra",
            "camp.compositor",
            "camp.agrupacions",
            "camp.ubicacio",
            "camp.estat",
            "rep.dig",
        ]
        .map(|k| self.t(k))
        .to_vec();
        let files = r
            .obres
            .iter()
            .map(|o| {
                let comp = match &o.arranjador {
                    Some(a) => format!("{}\n{}", o.compositor.clone().unwrap_or_default(), self.tf("rep.arr", &[a])),
                    None => o.compositor.clone().unwrap_or_default(),
                };
                vec![
                    crate::documents::td(o.numero_arxiu.clone().unwrap_or_default()),
                    crate::documents::td(o.titol.clone()),
                    crate::documents::td(o.tipus.clone().unwrap_or_default()),
                    crate::documents::td(comp),
                    crate::documents::td(o.agrupacions.clone().unwrap_or_default()),
                    crate::documents::td(o.ubicacio.clone().unwrap_or_default()),
                    crate::documents::td(self.t(&format!("opt.{}", o.estat))),
                    crate::documents::td(if o.digitalitzada { "✔" } else { "" }),
                ]
            })
            .collect();
        let b = vec![
            Bloc::Apartat {
                text: format!("{} · {titol}", self.cfg("societat_nom").unwrap_or_else(|| "Compàs".into())),
            },
            Bloc::Subtitol { text: descr.join(" · ") },
            Bloc::Taula {
                forma: "llistat",
                cap,
                num: vec![],
                files,
                destacats: vec![],
                peu: vec![],
                buit: Some(self.t("rep.cap_trobada")),
            },
        ];
        self.audita("llistat", Some("obres"), None, None)?;
        Ok(Document {
            titol: titol.clone(),
            resum: self.tf("n_resultats", &[&r.obres.len().to_string()]),
            consell: self.t("llist.consell"),
            capcalera: self.capcalera_document(),
            fulls: vec![Full {
                classe: "llistat",
                capcalera: false,
                blocs: b,
            }],
        })
    }

    pub fn obres_agrupacio(&self, agrupacio: i64) -> Result<i64> {
        self.requereix("agrupacions.view")?;
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM obra_agrupacions WHERE agrupacio_id = ?", [agrupacio], |r| {
                r.get(0)
            })?)
    }

    /* ---------- Fitxa d'una subvenció ---------- */

    fn termini_subvencio(f: &Valors) -> Option<(&'static str, String, i64)> {
        match f.txt("estat").as_str() {
            "prevista" => f.s("data_limit_sollicitud").map(|d| ("sollicitud", d.clone(), dies_fins(&d))),
            "concedida" => f.s("data_limit_justificacio").map(|d| ("justificacio", d.clone(), dies_fins(&d))),
            _ => None,
        }
    }

    fn xifres_subvencio(&self, f: &Valors) -> Result<(f64, f64, f64, f64)> {
        let id = f.i("id").unwrap_or(0);
        let concedit = f.n("import_concedit").unwrap_or(0.0);
        let justificar = f.n("import_justificar").unwrap_or(concedit);
        let justificat: f64 = self.conn.query_row(
            "SELECT COALESCE(SUM(import), 0) FROM subvencio_despeses WHERE subvencio_id = ?",
            [id],
            |r| r.get(0),
        )?;
        let cobrat: f64 = self.conn.query_row(
            "SELECT COALESCE(SUM(import), 0) FROM subvencio_cobraments WHERE subvencio_id = ?",
            [id],
            |r| r.get(0),
        )?;
        Ok((concedit, justificar, justificat, cobrat))
    }

    pub fn resum_subvencio(&self, id: i64) -> Result<ResumSubvencio> {
        self.requereix("economia.view")?;
        let f = self
            .consulta_una("SELECT * FROM subvencions WHERE id = ?", [id])?
            .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
        let (concedit, justificar, justificat, cobrat) = self.xifres_subvencio(&f)?;
        let termini = Self::termini_subvencio(&f)
            .filter(|t| t.2 > 30)
            .map(|(k, d, n)| self.tf(&format!("subv.queden_{k}"), &[&n.to_string(), &dl(&d)]));
        let requisits = self
            .consulta(
                "SELECT r.id, r.nom, r.descripcio, sr.fet, sr.data_fet FROM subvencio_requisits sr JOIN requisits_justificacio r ON r.id = sr.requisit_id \
                 WHERE sr.subvencio_id = ? ORDER BY COALESCE(r.ordre, 999999), r.nom",
                [id],
            )?
            .iter()
            .map(|r| Requisit {
                id: r.i("id").unwrap_or(0),
                nom: r.txt("nom"),
                descripcio: r.s("descripcio"),
                fet: r.i("fet").unwrap_or(0) == 1,
                data_fet: r.s("data_fet"),
            })
            .collect();
        let r2 = crate::economia::round2;
        Ok(ResumSubvencio {
            concedit,
            justificar,
            justificat,
            falta_justificar: r2(justificar - justificat).max(0.0),
            cobrat,
            falta_cobrar: r2(concedit - cobrat).max(0.0),
            termini,
            requisits,
            pot_editar: self.pot("economia.edit"),
        })
    }

    /// Marca quins requisits d'una subvenció ja estan fets
    pub fn marca_requisits(&mut self, id: i64, fets: &[i64]) -> Result<()> {
        self.requereix("economia.edit")?;
        let actuals = self.consulta("SELECT requisit_id, fet FROM subvencio_requisits WHERE subvencio_id = ?", [id])?;
        for r in actuals {
            let req = r.i("requisit_id").unwrap_or(0);
            let ara = fets.contains(&req);
            if ara != (r.i("fet").unwrap_or(0) == 1) {
                self.conn.execute(
                    "UPDATE subvencio_requisits SET fet = ?, data_fet = ? WHERE subvencio_id = ? AND requisit_id = ?",
                    rusqlite::params![ara as i64, ara.then(avui), id, req],
                )?;
            }
        }
        self.audita("modifica", Some("subvencions"), Some(id), Some("requisits"))?;
        Ok(())
    }

    /* ---------- Fitxa d'una activitat ---------- */

    pub fn resum_activitat(&self, id: i64) -> Result<ResumActivitat> {
        self.requereix("societat.view")?;
        let places_max: Option<i64> = self
            .conn
            .query_row("SELECT places FROM activitats WHERE id = ?", [id], |r| r.get(0))
            .map_err(|_| Error::NoTrobat(self.t("err.no_trobat")))?;
        let r = self
            .consulta_una(
                "SELECT COUNT(*) AS n, COALESCE(SUM(places), 0) AS places, COALESCE(SUM(import), 0) AS import, COUNT(rebut_id) AS amb_rebut, \
                 SUM(CASE WHEN rebut_id IS NULL AND COALESCE(import, 0) > 0 THEN 1 ELSE 0 END) AS pendents \
                 FROM activitat_inscripcions WHERE activitat_id = ?",
                [id],
            )?
            .unwrap_or_default();
        let places = r.i("places").unwrap_or(0);
        let economia = self.modul_actiu("economia");
        Ok(ResumActivitat {
            inscripcions: r.i("n").unwrap_or(0),
            places,
            lliures: places_max.map(|m| (m - places).max(0)),
            import: r.n("import").unwrap_or(0.0),
            amb_rebut: r.i("amb_rebut").unwrap_or(0),
            economia,
            pot_fer_rebuts: economia && self.pot("economia.edit") && r.i("pendents").unwrap_or(0) > 0,
        })
    }

    /// Instruments que una persona té ara cedits (per als botons del contracte): (id de la cessió, text)
    pub fn cessions_actives(&self, persona: i64) -> Result<Vec<(i64, String)>> {
        if !self.pot("instruments.view") || !self.modul_actiu("instruments") {
            return Ok(vec![]);
        }
        Ok(self
            .consulta(
                "SELECT c.id, i.inventari, i.tipus FROM cessions c JOIN instruments i ON i.id = c.instrument_id \
                 WHERE c.persona_id = ? AND c.data_retorn IS NULL ORDER BY c.data_entrega",
                [persona],
            )?
            .iter()
            .map(|c| {
                (
                    c.i("id").unwrap_or(0),
                    self.tf("cessio.boto_de", &[&format!("{} {}", c.txt("tipus"), c.txt("inventari"))]),
                )
            })
            .collect())
    }

    /* ---------- Inici ---------- */

    pub fn inici(&self) -> Result<Inici> {
        let es = |cap: &str, m: &str| self.pot(cap) && self.modul_actiu(m);
        let n = |sql: &str, p: &[&dyn rusqlite::ToSql]| -> i64 { self.conn.query_row(sql, p, |r| r.get(0)).unwrap_or(0) };
        let veure = self.t("avis_llista.veure");
        let ruta = |r: &str, p: &[(&str, &str)]| Some((r.to_string(), p.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()));
        let curs = self.curs_actual()?;
        let mut avisos = vec![];
        let mut avis = |tipus: &'static str, text: String, r: Option<(String, Vec<(String, String)>)>, enllac: Option<String>| {
            avisos.push(AvisInici {
                tipus,
                titol: None,
                text: Some(text),
                ruta: r,
                enllac,
                items: vec![],
            });
        };

        if self.pot("socis.edit") {
            let rep: Vec<String> = self
                .consulta(
                    "SELECT numero FROM socis WHERE numero IS NOT NULL GROUP BY numero HAVING COUNT(*) > 1 ORDER BY CAST(numero AS INTEGER), numero",
                    [],
                )?
                .iter()
                .map(|f| f.txt("numero"))
                .collect();
            if !rep.is_empty() {
                let mut l = rep.iter().take(10).cloned().collect::<Vec<_>>().join(", ");
                if rep.len() > 10 {
                    l += "…";
                }
                avis(
                    "atencio",
                    self.tf("inici.numeros_repetits", &[&self.t("ent.socis"), &l]),
                    ruta("socis", &[("q", &rep[0])]),
                    Some(veure.clone()),
                );
            }
        }
        if self.pot("escola.edit") && es("escola.view", "escola") {
            let rep: Vec<String> = self
                .consulta(
                    "SELECT nia FROM alumnes WHERE nia IS NOT NULL GROUP BY nia HAVING COUNT(*) > 1 ORDER BY nia",
                    [],
                )?
                .iter()
                .map(|f| f.txt("nia"))
                .collect();
            if !rep.is_empty() {
                avis(
                    "atencio",
                    self.tf(
                        "inici.nia_repetits",
                        &[&rep.iter().take(10).cloned().collect::<Vec<_>>().join(", ")],
                    ),
                    ruta("llista", &[("e", "alumnes"), ("q", &rep[0])]),
                    Some(veure.clone()),
                );
            }
        }
        if es("societat.view", "junta") && self.avis_actiu("junta_renovacio") {
            if let Some(r) = self.renovacio_junta()?.filter(|r| r.dies <= 120) {
                avis(
                    if r.dies < 0 { "error" } else { "atencio" },
                    r.text,
                    ruta("junta", &[]),
                    Some(self.t("menu.junta")),
                );
            }
        }
        if es("societat.view", "documents") && self.avis_actiu("documents_caducitat") {
            let k = n(
                "SELECT COUNT(*) FROM documents WHERE data_caducitat IS NOT NULL AND data_caducitat <= date('now','localtime','+60 days')",
                &[],
            );
            if k > 0 {
                avis(
                    "atencio",
                    self.tf("inici.documents_caduquen", &[&k.to_string()]),
                    ruta("llista", &[("e", "documents"), ("filtre", "caduquen")]),
                    Some(veure.clone()),
                );
            }
        }
        if es("escola.view", "escola") && self.avis_actiu("certificat_delictes") {
            let k = n(
                "SELECT COUNT(*) FROM professors WHERE estat = 'actiu' AND certificat_delictes IS NULL",
                &[],
            );
            if k > 0 {
                avis(
                    "atencio",
                    self.tf("inici.sense_certificat", &[&k.to_string()]),
                    ruta("llista", &[("e", "professors"), ("filtre", "sense_certificat")]),
                    Some(veure.clone()),
                );
            }
        }
        if es("economia.view", "subvencions") && self.avis_actiu("subvencions_terminis") {
            let files = self.consulta(
                "SELECT s.*, o.nom AS organisme FROM subvencions s LEFT JOIN organismes o ON o.id = s.organisme_id \
                 WHERE (s.estat = 'prevista' AND s.data_limit_sollicitud IS NOT NULL AND s.data_limit_sollicitud <= date('now','localtime','+30 days') \
                   AND s.data_limit_sollicitud >= date('now','localtime','-60 days')) \
                 OR (s.estat = 'concedida' AND s.data_limit_justificacio IS NOT NULL AND s.data_limit_justificacio <= date('now','localtime','+30 days')) \
                 ORDER BY COALESCE(CASE s.estat WHEN 'prevista' THEN s.data_limit_sollicitud ELSE s.data_limit_justificacio END, '')",
                [],
            )?;
            if !files.is_empty() {
                let mut items = vec![];
                for f in &files {
                    let Some((k, d, dies)) = Self::termini_subvencio(f) else { continue };
                    let mut etiquetes = vec![if dies < 0 {
                        self.tf(&format!("subv.termini_passat_{k}"), &[&dl(&d)])
                    } else {
                        self.tf(&format!("subv.queden_{k}"), &[&dies.to_string(), &dl(&d)])
                    }];
                    if k == "justificacio" {
                        let (_, just, fet, _) = self.xifres_subvencio(f)?;
                        let falta = crate::economia::round2(just - fet);
                        if falta > 0.0 {
                            etiquetes.push(self.tf("subv.falta_justificar", &[&euros(falta)]));
                        }
                    }
                    let mut text = f.txt("nom");
                    if let Some(e) = f.s("exercici") {
                        text += &format!(" ({e})");
                    }
                    if let Some(o) = f.s("organisme") {
                        text += &format!(" — {o}");
                    }
                    items.push(ItemAvis {
                        text,
                        etiquetes,
                        perill: dies < 0,
                        e: Some("subvencions".into()),
                        id: f.i("id"),
                    });
                }
                avisos.push(AvisInici {
                    tipus: "atencio",
                    titol: Some(self.t("subv.inici_titol")),
                    text: None,
                    ruta: None,
                    enllac: None,
                    items,
                });
            }
        }
        if es("socis.view", "llicencies") && self.avis_actiu("llicencies_caducitat") {
            let k = n(
                "SELECT COUNT(*) FROM llicencies WHERE estat <> 'baixa' AND ((data_caducitat IS NOT NULL AND data_caducitat <= date('now','localtime','+30 days')) \
                 OR (revisio_medica IS NOT NULL AND revisio_medica <= date('now','localtime','+30 days')))",
                &[],
            );
            if k > 0 {
                avisos.push(AvisInici {
                    tipus: "atencio",
                    titol: None,
                    text: Some(self.tf("llic.inici", &[&k.to_string()])),
                    ruta: ruta("llista", &[("e", "llicencies"), ("filtre", "llic_caduquen")]),
                    enllac: Some(veure.clone()),
                    items: vec![],
                });
            }
        }
        if self.pot("escola.edit") && es("escola.view", "escola") && self.avis_actiu("curs_actual") && curs.is_none() {
            avisos.push(AvisInici {
                tipus: "info",
                titol: None,
                text: Some(self.t("inici.sense_curs")),
                ruta: ruta("fila-form", &[("e", "cursos")]),
                enllac: Some(self.t("inici.crea_curs")),
                items: vec![],
            });
        }
        if es("instruments.view", "instruments") && self.avis_actiu("cessions_vencudes") {
            let v = self.consulta(
                &format!(
                    "SELECT c.id, c.data_prevista, i.inventari, i.tipus, {NOM_PERSONA_SQL} AS persona FROM cessions c \
                     JOIN instruments i ON i.id = c.instrument_id JOIN persones p ON p.id = c.persona_id \
                     WHERE c.data_retorn IS NULL AND c.data_prevista < date('now','localtime') ORDER BY c.data_prevista"
                ),
                [],
            )?;
            if !v.is_empty() {
                avisos.push(AvisInici {
                    tipus: "atencio",
                    titol: Some(self.t("inici.vencudes")),
                    text: None,
                    ruta: None,
                    enllac: None,
                    items: v
                        .iter()
                        .map(|c| ItemAvis {
                            text: format!("{} · {} — {}", c.txt("inventari"), c.txt("tipus"), c.txt("persona")),
                            etiquetes: vec![self.tf("inici.prevista", &[&dl(&c.txt("data_prevista"))])],
                            perill: false,
                            e: Some("cessions".into()),
                            id: c.i("id"),
                        })
                        .collect(),
                });
            }
        }

        let activitats = if es("societat.view", "activitats") && self.avis_actiu("activitats_properes") {
            self.consulta(
                "SELECT a.*, (SELECT COALESCE(SUM(places), 0) FROM activitat_inscripcions i WHERE i.activitat_id = a.id) AS ocupades FROM activitats a \
                 WHERE a.estat <> 'anullada' AND a.data >= date('now','localtime') AND a.data <= date('now','localtime','+15 days') ORDER BY a.data, a.hora LIMIT 10",
                [],
            )?
            .iter()
            .map(|a| {
                let mut text = dl(&a.txt("data"));
                if let Some(h) = a.s("hora") {
                    text += &format!(" {h}");
                }
                text += &format!(" · {}", a.txt("nom"));
                if let Some(l) = a.s("lloc") {
                    text += &format!(" · {l}");
                }
                let ocup = match a.i("places") {
                    Some(p) => format!("{} / {p}", a.i("ocupades").unwrap_or(0)),
                    None => a.i("ocupades").unwrap_or(0).to_string(),
                };
                ItemAvis { text, etiquetes: vec![self.tf("act.inscrits_places", &[&ocup])], perill: false, e: Some("activitats".into()), id: a.i("id") }
            })
            .collect()
        } else {
            vec![]
        };

        // Les xifres de cada apartat actiu
        let mut targetes = vec![];
        let mut targeta = |x: String, t: String, r: &str, p: &[(&str, &str)]| {
            targetes.push((x, t, r.to_string(), p.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()))
        };
        let ex = self.nom_exercici(self.any_exercici());
        if es("socis.view", "llicencies") {
            targeta(
                n("SELECT COUNT(*) FROM llicencies WHERE estat <> 'baixa' AND temporada = ?", &[&ex]).to_string(),
                self.tf("inici.llicencies", &[&ex]),
                "llista",
                &[("e", "llicencies"), ("filtre", "temporada_actual")],
            );
        }
        if es("socis.view", "entitats") {
            targeta(
                n("SELECT COUNT(*) FROM entitats_federades WHERE estat = 'actiu'", &[]).to_string(),
                self.t("inici.federades"),
                "llista",
                &[("e", "entitats_federades")],
            );
        }
        if let (true, Some(c)) = (es("escola.view", "escola"), curs) {
            let nom: String = self
                .conn
                .query_row("SELECT nom FROM cursos WHERE id = ?", [c], |r| r.get(0))
                .unwrap_or_default();
            targeta(
                n("SELECT COUNT(*) FROM matricules WHERE curs_id = ? AND estat = 'actiu'", &[&c]).to_string(),
                self.tf("inici.matriculats", &[&nom]),
                "llista",
                &[("e", "matricules")],
            );
        }
        if es("agrupacions.view", "agrupacions") {
            targeta(
                n("SELECT COUNT(*) FROM membres WHERE estat = 'actiu'", &[]).to_string(),
                self.t("inici.musics"),
                "llista",
                &[("e", "membres")],
            );
        }
        if es("instruments.view", "instruments") {
            targeta(
                n("SELECT COUNT(*) FROM cessions WHERE data_retorn IS NULL", &[]).to_string(),
                self.t("inici.cedits"),
                "llista",
                &[("e", "cessions"), ("filtre", "actives")],
            );
        }
        if es("economia.view", "economia") {
            let k = n("SELECT COUNT(*) FROM rebuts WHERE estat IN ('per_cobrar', 'retornat')", &[]);
            if k > 0 {
                let s: f64 = self
                    .conn
                    .query_row(
                        "SELECT COALESCE(SUM(import), 0) FROM rebuts WHERE estat IN ('per_cobrar', 'retornat')",
                        [],
                        |r| r.get(0),
                    )
                    .unwrap_or(0.0);
                targeta(euros(s), self.tf("economia.per_cobrar", &[&k.to_string()]), "economia", &[]);
            }
        }
        Ok(Inici {
            avisos,
            activitats,
            targetes,
        })
    }
}
