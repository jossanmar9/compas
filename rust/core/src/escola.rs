// Escola: qualificacions, horari, butlletins, alta d'alumnes i pas de curs (com src/pages/escola.php, alta.php, curs.php i butlleti.php)
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::entitats::NOM_PERSONA_SQL;
use crate::persones::{edat, Persona};
use crate::{avui, data_valida, Compas, Error, Result, MAJORIA_EDAT};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct Opcio {
    pub id: i64,
    pub nom: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Nota {
    pub alumne_id: i64,
    #[serde(default)]
    pub alumne: String,
    pub nota: Option<String>,
    pub observacions: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FullNotes {
    pub grups: Vec<Opcio>,
    pub grup: Option<i64>,
    pub curs_id: Option<i64>,
    pub periodes: Vec<Opcio>,
    pub periode: Option<i64>,
    pub notes: Vec<Nota>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Sessio {
    pub dia: i64,
    pub hora_inici: String,
    pub hora_fi: String,
    pub grup_id: i64,
    pub assignatura: String,
    pub grup: String,
    pub professor: Option<String>,
    pub aula: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Horari {
    pub dies: Vec<(i64, String, Vec<Sessio>)>,
    pub buit: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct OpcionsButlleti {
    pub periodes: Vec<Opcio>,
    pub grups: Vec<Opcio>,
    pub alumnes: Vec<Opcio>,
    pub peu: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DemandaButlleti {
    pub curs: i64,
    pub periode: Option<i64>,
    /// tots, grup o alumne
    pub ambit: String,
    pub grup: Option<i64>,
    pub alumne: Option<i64>,
    pub peu: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FilaButlleti {
    pub assignatura: String,
    pub grup: String,
    pub professor: Option<String>,
    /// Una nota per període, en el mateix ordre que `periodes`
    pub notes: Vec<Option<String>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Butlleti {
    pub nom: String,
    pub data_naixement: Option<String>,
    pub nia: Option<String>,
    pub files: Vec<FilaButlleti>,
    /// (assignatura, observació) del període triat
    pub observacions: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Butlletins {
    pub curs: String,
    pub periode: String,
    pub periodes: Vec<String>,
    /// Posició del període de les observacions (columna ressaltada)
    pub actual: Option<usize>,
    pub peu: String,
    pub entitat: String,
    pub dades_entitat: Vec<String>,
    pub avui: String,
    pub butlletins: Vec<Butlleti>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GrupAlta {
    pub id: i64,
    pub assignatura: String,
    pub nom: String,
    /// (dia, hora d'inici)
    pub horari: Vec<(i64, String)>,
    pub alumnes: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PreparaAlta {
    pub curs: Option<Opcio>,
    pub grups: Vec<GrupAlta>,
    pub persona: Option<Opcio>,
    pub persona_naixement: Option<String>,
    /// Si la persona ja és alumne: el seu id
    pub ja_alumne: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct DadesAlta {
    /// Persona que ja existeix (si no, `alumne` amb les dades noves)
    pub persona_id: Option<i64>,
    #[serde(default)]
    pub alumne: Persona,
    pub nia: Option<String>,
    /// nova, existent o cap
    pub tutor_mode: String,
    pub tutor_id: Option<i64>,
    #[serde(default)]
    pub tutor: Persona,
    pub relacio: Option<String>,
    #[serde(default)]
    pub mateixa_casa: bool,
    #[serde(default)]
    pub grups: Vec<i64>,
    pub data_alta: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResultatAlta {
    pub alumne_id: i64,
    pub missatge: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PreparaPas {
    pub curs: String,
    pub nom: String,
    pub data_inici: Option<String>,
    pub data_fi: Option<String>,
    pub periodes: i64,
    pub grups: i64,
    pub horaris: i64,
    pub matricules: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DadesPas {
    pub nom: String,
    pub data_inici: Option<String>,
    pub data_fi: Option<String>,
    pub periodes: bool,
    pub grups: bool,
    pub professors: bool,
    pub horaris: bool,
    pub matricules: bool,
    pub actual: bool,
    pub tanca: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResultatPas {
    pub curs_id: i64,
    pub missatge: String,
}

/// «2026/2027» → «2027/2028»; «2026-27» → «2027-28»; «Curs 2026» → «Curs 2027»; si no, « (2)»
pub fn nom_curs_seguent(nom: &str) -> String {
    let re = regex::Regex::new(r"^(.*?)(\d{4})([/\-–])(\d{2,4})(.*)$").unwrap();
    if let Some(m) = re.captures(nom) {
        let a: i64 = m[2].parse().unwrap_or(0);
        let b: i64 = m[4].parse().unwrap_or(0);
        let b = if m[4].len() == 2 {
            format!("{:02}", (b + 1) % 100)
        } else {
            (b + 1).to_string()
        };
        return format!("{}{}{}{}{}", &m[1], a + 1, &m[3], b, &m[5]);
    }
    let re = regex::Regex::new(r"^(.*?)(\d{4})(.*)$").unwrap();
    if let Some(m) = re.captures(nom) {
        return format!("{}{}{}", &m[1], m[2].parse::<i64>().unwrap_or(0) + 1, &m[3]);
    }
    format!("{nom} (2)")
}

/// La mateixa data un any després (el 29 de febrer passa a l'1 de març, com strtotime de PHP)
pub fn un_any_mes(data: &str) -> Option<String> {
    use chrono::{Datelike, Duration, NaiveDate};
    let d = NaiveDate::parse_from_str(data, "%Y-%m-%d").ok()?;
    let n = d
        .with_year(d.year() + 1)
        .or_else(|| NaiveDate::from_ymd_opt(d.year() + 1, 2, 28).map(|x| x + Duration::days(1)))?;
    Some(n.format("%Y-%m-%d").to_string())
}

pub fn es_major_edat(naixement: &str) -> bool {
    edat(naixement, &avui()).is_some_and(|e| e >= MAJORIA_EDAT)
}

impl Compas {
    fn opcions(&self, sql: &str, p: impl rusqlite::Params) -> Result<Vec<Opcio>> {
        let mut st = self.conn.prepare(sql)?;
        let v = st
            .query_map(p, |r| {
                Ok(Opcio {
                    id: r.get(0)?,
                    nom: r.get(1)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        Ok(v)
    }

    /// NIA de 6 xifres, sense repetir
    pub(crate) fn error_nia(&self, nia: Option<&str>, alumne: Option<i64>) -> Result<Option<String>> {
        let Some(nia) = nia else { return Ok(None) };
        if nia.len() != 6 || !nia.chars().all(|x| x.is_ascii_digit()) {
            return Ok(Some(self.tf("err.nia_format", &[nia])));
        }
        let ja: Option<String> = self
            .conn
            .query_row(
                &format!(
                    "SELECT {NOM_PERSONA_SQL} FROM alumnes a JOIN persones p ON p.id = a.persona_id WHERE a.nia = ? AND a.id IS NOT ?"
                ),
                params![nia, alumne],
                |r| r.get(0),
            )
            .optional()?;
        Ok(ja.map(|n| self.tf("err.nia", &[nia, &n])))
    }

    /* ---------- Qualificacions ---------- */

    fn alumnes_grup(&self, grup: i64) -> Result<Vec<(i64, String)>> {
        let mut st = self.conn.prepare(&format!(
            "SELECT al.id, {NOM_PERSONA_SQL} FROM matricula_grups mg JOIN matricules m ON m.id = mg.matricula_id \
             JOIN alumnes al ON al.id = m.alumne_id JOIN persones p ON p.id = al.persona_id \
             WHERE mg.grup_id = ? AND m.estat = 'actiu' ORDER BY p.cognoms COLLATE ALFA, p.nom COLLATE ALFA"
        ))?;
        let v = st
            .query_map([grup], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<std::result::Result<_, _>>()?;
        Ok(v)
    }

    /// Els grups actius del curs actual, els períodes del grup triat i les notes de cada alumne
    pub fn full_notes(&self, grup: Option<i64>, periode: Option<i64>) -> Result<FullNotes> {
        self.requereix("escola.notes")?;
        let grups = match self.curs_actual()? {
            Some(c) => self.opcions(
                "SELECT g.id, a.nom || ' · ' || g.nom AS e FROM grups g JOIN assignatures a ON a.id = g.assignatura_id \
                 WHERE g.curs_id = ? AND g.estat = 'actiu' ORDER BY e COLLATE ALFA",
                [c],
            )?,
            None => vec![],
        };
        let mut f = FullNotes {
            grups,
            grup: None,
            curs_id: None,
            periodes: vec![],
            periode: None,
            notes: vec![],
        };
        let Some(g) = grup else { return Ok(f) };
        let curs: Option<i64> = self
            .conn
            .query_row("SELECT curs_id FROM grups WHERE id = ?", [g], |r| r.get(0))
            .optional()?;
        let Some(curs) = curs else {
            return Err(Error::NoTrobat(self.t("err.no_trobat")));
        };
        f.grup = Some(g);
        f.curs_id = Some(curs);
        f.periodes = self.opcions("SELECT id, nom FROM periodes WHERE curs_id = ? ORDER BY ordre, id", [curs])?;
        f.periode = periode
            .filter(|p| f.periodes.iter().any(|x| x.id == *p))
            .or(f.periodes.first().map(|x| x.id));
        let Some(pe) = f.periode else { return Ok(f) };
        for (id, nom) in self.alumnes_grup(g)? {
            let (nota, obs) = self
                .conn
                .query_row(
                    "SELECT nota, observacions FROM qualificacions WHERE grup_id = ? AND alumne_id = ? AND periode_id = ?",
                    [g, id, pe],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?
                .unwrap_or((None, None));
            f.notes.push(Nota {
                alumne_id: id,
                alumne: nom,
                nota,
                observacions: obs,
            });
        }
        Ok(f)
    }

    /// Desa les notes d'un grup en un període (si es deixen buides, s'esborren)
    pub fn desa_notes(&mut self, grup: i64, periode: i64, notes: &[Nota]) -> Result<()> {
        self.requereix("escola.notes")?;
        let nom_periode: Option<String> = self
            .conn
            .query_row(
                "SELECT pe.nom FROM periodes pe JOIN grups g ON g.curs_id = pe.curs_id WHERE pe.id = ? AND g.id = ?",
                [periode, grup],
                |r| r.get(0),
            )
            .optional()?;
        let Some(nom_periode) = nom_periode else {
            return Err(Error::NoTrobat(self.t("err.no_trobat")));
        };
        let prof: Option<i64> = self
            .conn
            .query_row("SELECT professor_id FROM grups WHERE id = ?", [grup], |r| r.get(0))?;
        let tx = self.conn.unchecked_transaction()?;
        for (al, _) in self.alumnes_grup(grup)? {
            let n = notes.iter().find(|n| n.alumne_id == al);
            let nota = n
                .and_then(|n| n.nota.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| s.chars().take(20).collect::<String>());
            let obs = n
                .and_then(|n| n.observacions.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            if nota.is_none() && obs.is_none() {
                tx.execute(
                    "DELETE FROM qualificacions WHERE grup_id = ? AND alumne_id = ? AND periode_id = ?",
                    [grup, al, periode],
                )?;
                continue;
            }
            tx.execute(
                "INSERT INTO qualificacions(grup_id, alumne_id, periode_id, professor_id, nota, observacions, modificat) \
                 VALUES(?,?,?,?,?,?, datetime('now','localtime')) ON CONFLICT(grup_id, alumne_id, periode_id) DO UPDATE SET \
                 nota = excluded.nota, observacions = excluded.observacions, professor_id = COALESCE(excluded.professor_id, professor_id), \
                 modificat = excluded.modificat",
                params![grup, al, periode, prof, nota, obs],
            )?;
        }
        tx.commit()?;
        self.audita("qualificacions", Some("grups"), Some(grup), Some(&nom_periode))
    }

    /* ---------- Horari ---------- */

    pub fn horari(&self, curs: Option<i64>, professor: Option<i64>, aula: Option<i64>) -> Result<Horari> {
        self.requereix("escola.view")?;
        let curs = match curs {
            Some(c) => Some(c),
            None => self.curs_actual()?,
        };
        let mut st = self.conn.prepare(&format!(
            "SELECT h.dia, h.hora_inici, h.hora_fi, g.id, a.nom, g.nom, CASE WHEN pr.id IS NULL THEN NULL ELSE {NOM_PERSONA_SQL} END, au.nom \
             FROM horaris h JOIN grups g ON g.id = h.grup_id JOIN assignatures a ON a.id = g.assignatura_id \
             LEFT JOIN aules au ON au.id = g.aula_id LEFT JOIN professors pr ON pr.id = g.professor_id LEFT JOIN persones p ON p.id = pr.persona_id \
             WHERE g.curs_id IS ?1 AND g.estat = 'actiu' AND (?2 IS NULL OR g.professor_id = ?2) AND (?3 IS NULL OR g.aula_id = ?3) \
             ORDER BY h.dia, h.hora_inici"
        ))?;
        let sessions: Vec<Sessio> = st
            .query_map(params![curs, professor, aula], |r| {
                Ok(Sessio {
                    dia: r.get(0)?,
                    hora_inici: r.get(1)?,
                    hora_fi: r.get(2)?,
                    grup_id: r.get(3)?,
                    assignatura: r.get(4)?,
                    grup: r.get(5)?,
                    professor: r.get(6)?,
                    aula: r.get(7)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        let ultim = sessions.iter().map(|s| s.dia).max().unwrap_or(5).clamp(5, 7);
        let buit = sessions.is_empty();
        let dies = (1..=ultim)
            .map(|d| {
                (
                    d,
                    self.t(&format!("dia.{d}")),
                    sessions.iter().filter(|s| s.dia == d).cloned().collect(),
                )
            })
            .collect();
        Ok(Horari { dies, buit })
    }

    /* ---------- Butlletins ---------- */

    pub fn opcions_butlleti(&self, curs: i64) -> Result<OpcionsButlleti> {
        self.requereix("escola.view")?;
        Ok(OpcionsButlleti {
            periodes: self.opcions("SELECT id, nom FROM periodes WHERE curs_id = ? ORDER BY ordre, id", [curs])?,
            grups: self.opcions(
                "SELECT g.id, a.nom || ' · ' || g.nom AS e FROM grups g JOIN assignatures a ON a.id = g.assignatura_id WHERE g.curs_id = ? ORDER BY e COLLATE ALFA",
                [curs],
            )?,
            alumnes: self.opcions(
                &format!(
                    "SELECT al.id, {NOM_PERSONA_SQL} AS e FROM matricules m JOIN alumnes al ON al.id = m.alumne_id JOIN persones p ON p.id = al.persona_id \
                     WHERE m.curs_id = ? AND m.estat = 'actiu' ORDER BY e COLLATE ALFA"
                ),
                [curs],
            )?,
            peu: self.config("butlleti_peu")?.unwrap_or_default(),
        })
    }

    pub fn butlletins(&mut self, d: &DemandaButlleti) -> Result<Butlletins> {
        self.requereix("escola.view")?;
        let curs: Option<String> = self
            .conn
            .query_row("SELECT nom FROM cursos WHERE id = ?", [d.curs], |r| r.get(0))
            .optional()?;
        let Some(curs) = curs else {
            return Err(Error::NoTrobat(self.t("err.no_trobat")));
        };
        let mut st = self
            .conn
            .prepare("SELECT id, nom, ordre FROM periodes WHERE curs_id = ? ORDER BY ordre, id")?;
        let tots: Vec<(i64, String, i64)> = st
            .query_map([d.curs], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<std::result::Result<_, _>>()?;
        drop(st);
        let triat = d.periode.and_then(|p| tots.iter().find(|x| x.0 == p));
        let nom_periode = triat.map(|x| x.1.clone()).unwrap_or_default();
        // Es mostren el període triat i els anteriors
        let periodes: Vec<&(i64, String, i64)> = tots.iter().filter(|x| triat.is_none_or(|t| x.2 <= t.2)).collect();
        let periode_obs = triat.map(|x| x.0).or(periodes.last().map(|x| x.0));
        let actual = periodes.iter().position(|x| Some(x.0) == periode_obs);

        let peu: String = d.peu.as_deref().unwrap_or("").trim().chars().take(500).collect();
        if self.pot("escola.edit") {
            crate::db::desa_config(&self.conn, "butlleti_peu", if peu.is_empty() { None } else { Some(&peu) })?;
        }

        let mut sql =
            "SELECT al.id, al.nia, p.nom, p.cognoms, p.data_naixement, m.id FROM matricules m JOIN alumnes al ON al.id = m.alumne_id \
                       JOIN persones p ON p.id = al.persona_id WHERE m.curs_id = ?1 AND m.estat = 'actiu'"
                .to_string();
        let filtre = match (d.ambit.as_str(), d.grup, d.alumne) {
            ("grup", Some(g), _) => {
                sql += " AND m.id IN (SELECT matricula_id FROM matricula_grups WHERE grup_id = ?2)";
                Some(g)
            }
            ("alumne", _, Some(a)) => {
                sql += " AND al.id = ?2";
                Some(a)
            }
            _ => {
                sql += " AND ?2 IS NULL";
                None
            }
        };
        sql += " ORDER BY p.cognoms COLLATE ALFA, p.nom COLLATE ALFA";
        let mut st = self.conn.prepare(&sql)?;
        type Al = (i64, Option<String>, String, Option<String>, Option<String>, i64);
        let alumnes: Vec<Al> = st
            .query_map(params![d.curs, filtre], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
            })?
            .collect::<std::result::Result<_, _>>()?;
        drop(st);

        let mut butlletins = vec![];
        let mut st_grups = self.conn.prepare(&format!(
            "SELECT g.id, a.nom, g.nom, CASE WHEN pr.id IS NULL THEN NULL ELSE {NOM_PERSONA_SQL} END FROM matricula_grups mg \
             JOIN grups g ON g.id = mg.grup_id JOIN assignatures a ON a.id = g.assignatura_id \
             LEFT JOIN professors pr ON pr.id = g.professor_id LEFT JOIN persones p ON p.id = pr.persona_id \
             WHERE mg.matricula_id = ? ORDER BY a.nom COLLATE ALFA"
        ))?;
        let mut st_nota = self
            .conn
            .prepare("SELECT nota, observacions FROM qualificacions WHERE grup_id = ? AND alumne_id = ? AND periode_id = ?")?;
        for (al, nia, nom, cognoms, naixement, matricula) in &alumnes {
            let grups: Vec<(i64, String, String, Option<String>)> = st_grups
                .query_map([matricula], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
                .collect::<std::result::Result<_, _>>()?;
            let mut files = vec![];
            let mut observacions = vec![];
            for (g, assignatura, grup, professor) in grups {
                let mut notes = vec![];
                for pe in &periodes {
                    let n: Option<(Option<String>, Option<String>)> =
                        st_nota.query_row([g, *al, pe.0], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
                    let (nota, obs) = n.unwrap_or((None, None));
                    if Some(pe.0) == periode_obs {
                        if let Some(o) = obs.filter(|o| !o.is_empty()) {
                            observacions.push((assignatura.clone(), o));
                        }
                    }
                    notes.push(nota);
                }
                files.push(FilaButlleti {
                    assignatura,
                    grup,
                    professor,
                    notes,
                });
            }
            butlletins.push(Butlleti {
                nom: format!("{nom} {}", cognoms.as_deref().unwrap_or("")).trim().to_string(),
                data_naixement: naixement.clone(),
                nia: nia.clone(),
                files,
                observacions,
            });
        }
        drop(st_grups);
        drop(st_nota);
        self.audita(
            "butlletins",
            Some("cursos"),
            Some(d.curs),
            Some(&format!("{} · {nom_periode}", butlletins.len())),
        )?;
        let cfg = |k: &str| self.config(k).ok().flatten().filter(|v| !v.is_empty());
        Ok(Butlletins {
            curs,
            periode: nom_periode,
            periodes: periodes.iter().map(|x| x.1.clone()).collect(),
            actual,
            peu,
            entitat: cfg("societat_nom").unwrap_or_else(|| "Compàs".into()),
            dades_entitat: ["societat_adreca", "societat_telefon", "societat_email", "societat_web"]
                .iter()
                .filter_map(|k| cfg(k))
                .collect(),
            avui: avui(),
            butlletins,
        })
    }

    /* ---------- Alta d'un alumne d'una vegada ---------- */

    pub fn prepara_alta(&self, persona: Option<i64>) -> Result<PreparaAlta> {
        self.requereix("escola.edit")?;
        let curs = match self.curs_actual()? {
            Some(c) => self.opcions("SELECT id, nom FROM cursos WHERE id = ?", [c])?.pop(),
            None => None,
        };
        let mut grups = vec![];
        if let Some(c) = &curs {
            let mut st = self.conn.prepare(
                "SELECT g.id, a.nom, g.nom, (SELECT group_concat(h.dia || '|' || h.hora_inici, ';') FROM \
                 (SELECT * FROM horaris WHERE grup_id = g.id ORDER BY dia, hora_inici) h), \
                 (SELECT COUNT(*) FROM matricula_grups mg WHERE mg.grup_id = g.id) \
                 FROM grups g JOIN assignatures a ON a.id = g.assignatura_id WHERE g.curs_id = ? AND g.estat = 'actiu' \
                 ORDER BY a.nom COLLATE ALFA, g.nom COLLATE ALFA",
            )?;
            grups = st
                .query_map([c.id], |r| {
                    let h: Option<String> = r.get(3)?;
                    let horari = h
                        .unwrap_or_default()
                        .split(';')
                        .filter_map(|x| x.split_once('|').map(|(d, hi)| (d.parse().unwrap_or(0), hi.to_string())))
                        .collect();
                    Ok(GrupAlta {
                        id: r.get(0)?,
                        assignatura: r.get(1)?,
                        nom: r.get(2)?,
                        horari,
                        alumnes: r.get(4)?,
                    })
                })?
                .collect::<std::result::Result<_, _>>()?;
        }
        let (mut p, mut naix, mut ja) = (None, None, None);
        if let Some(id) = persona {
            let r: Option<(String, Option<String>)> = self
                .conn
                .query_row(
                    &format!("SELECT {NOM_PERSONA_SQL}, p.data_naixement FROM persones p WHERE p.id = ?"),
                    [id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let Some((nom, n)) = r else {
                return Err(Error::NoTrobat(self.t("err.no_trobat")));
            };
            p = Some(Opcio { id, nom });
            naix = n;
            ja = self
                .conn
                .query_row("SELECT id FROM alumnes WHERE persona_id = ?", [id], |r| r.get(0))
                .optional()?;
        }
        Ok(PreparaAlta {
            curs,
            grups,
            persona: p,
            persona_naixement: naix,
            ja_alumne: ja,
        })
    }

    /// Persona (o la que ja hi ha), alumne, tutor/a i matrícula en el curs actual, tot d'una vegada
    pub fn alta_alumne(&mut self, d: &DadesAlta) -> Result<ResultatAlta> {
        self.requereix("escola.edit")?;
        let qui_a = self.t("altaal.alumne");
        let qui_t = self.t("altaal.tutor");
        // L'alumne
        let (persona, nom_alumne, naixement, casa) = match d.persona_id {
            Some(id) => {
                let r: Option<(String, Option<String>)> = self
                    .conn
                    .query_row(
                        &format!("SELECT {NOM_PERSONA_SQL}, p.data_naixement FROM persones p WHERE p.id = ?"),
                        [id],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()?;
                let Some((nom, n)) = r else {
                    return Err(Error::NoTrobat(self.t("err.no_trobat")));
                };
                if let Some(al) = self
                    .conn
                    .query_row("SELECT id FROM alumnes WHERE persona_id = ?", [id], |r| r.get::<_, i64>(0))
                    .optional()?
                {
                    return Ok(ResultatAlta {
                        alumne_id: al,
                        missatge: self.tf("altaal.ja_alumne", &[&nom]),
                    });
                }
                let casa: (Option<String>, Option<String>, Option<String>) =
                    self.conn
                        .query_row("SELECT adreca, codi_postal, poblacio FROM persones WHERE id = ?", [id], |r| {
                            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
                        })?;
                (Ok(id), nom, n, casa)
            }
            None => {
                let a = self.persona_alta(&d.alumne, &qui_a, "alumne")?;
                let nom = crate::persones::nom_complet(&a.nom, &a.cognoms);
                let casa = (a.adreca.clone(), a.codi_postal.clone(), a.poblacio.clone());
                let n = a.data_naixement.clone();
                (Err(a), nom, n, casa)
            }
        };
        let menor = naixement.as_deref().is_some_and(|n| !es_major_edat(n));
        // La família
        let mut tutor_nou = None;
        let mut tutor_id = None;
        match d.tutor_mode.as_str() {
            "existent" => {
                let hi_es = match d.tutor_id {
                    Some(t) => self
                        .conn
                        .query_row("SELECT 1 FROM persones WHERE id = ?", [t], |_| Ok(()))
                        .optional()?
                        .is_some(),
                    None => false,
                };
                if !hi_es {
                    return Err(Error::validacio(Some("tutor_id"), self.t("altaal.tria_tutor")));
                }
                tutor_id = d.tutor_id;
            }
            "nova" => {
                let mut t = self.persona_alta(&d.tutor, &qui_t, "tutor")?;
                if t.data_naixement.as_deref().is_some_and(|n| !es_major_edat(n)) {
                    return Err(Error::validacio(Some("tutor.data_naixement"), self.t("altaal.tutor_major")));
                }
                if d.mateixa_casa {
                    (t.adreca, t.codi_postal, t.poblacio) = casa.clone();
                }
                tutor_nou = Some(t);
            }
            _ if menor => return Err(Error::validacio(None, self.t("altaal.cal_tutor"))),
            _ => {}
        }
        // La mateixa persona no s'ha de crear dues vegades
        if let Err(a) = &persona {
            let dup: Option<i64> = self
                .conn
                .query_row(
                    "SELECT id FROM persones WHERE lower(nom) = lower(?) AND lower(cognoms) = lower(?) AND data_naixement = ?",
                    params![a.nom, a.cognoms, a.data_naixement],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(dup) = dup {
                return Err(Error::Validacio {
                    camp: Some(format!("duplicada:{dup}")),
                    missatge: self.tf("altaal.duplicada", &[&nom_alumne]),
                });
            }
        }
        let nia: Option<String> = d
            .nia
            .as_deref()
            .map(|n| n.split_whitespace().collect::<String>())
            .filter(|n| !n.is_empty());
        if let Some(e) = self.error_nia(nia.as_deref(), None)? {
            return Err(Error::validacio(Some("nia"), e));
        }
        let data_alta = d.data_alta.clone().filter(|x| data_valida(x)).unwrap_or_else(avui);
        let relacio = d
            .relacio
            .clone()
            .filter(|r| ["mare", "pare", "tutor_legal", "altre"].contains(&r.as_str()))
            .unwrap_or_else(|| "mare".into());

        let curs = self.curs_actual()?;
        let tx = self.conn.unchecked_transaction()?;
        let pid = match &persona {
            Ok(id) => *id,
            Err(a) => self.escriu_persona(a)?,
        };
        if let Some(t) = &tutor_nou {
            tutor_id = Some(self.escriu_persona(t)?);
        }
        self.conn.execute(
            "INSERT INTO alumnes(persona_id, nia, data_alta) VALUES(?, ?, ?)",
            params![pid, nia, data_alta],
        )?;
        let alumne = self.conn.last_insert_rowid();
        self.audita("crea", Some("alumnes"), Some(alumne), None)?;
        if let Some(t) = tutor_id {
            self.conn.execute(
                "INSERT INTO tutories(alumne_id, tutor_id, tipus_relacio, principal) VALUES(?, ?, ?, 1)",
                params![alumne, t, relacio],
            )?;
            self.audita("crea", Some("tutories"), Some(self.conn.last_insert_rowid()), None)?;
        }
        if let (Some(c), false) = (curs, d.grups.is_empty()) {
            self.conn.execute(
                "INSERT INTO matricules(alumne_id, curs_id, data) VALUES(?, ?, ?)",
                params![alumne, c, avui()],
            )?;
            let m = self.conn.last_insert_rowid();
            self.audita("crea", Some("matricules"), Some(m), None)?;
            let mut grups = d.grups.clone();
            grups.sort_unstable();
            grups.dedup();
            for g in grups {
                self.conn.execute(
                    "INSERT INTO matricula_grups(matricula_id, grup_id) SELECT ?1, id FROM grups WHERE id = ?2 AND curs_id = ?3",
                    params![m, g, c],
                )?;
            }
        }
        tx.commit()?;
        Ok(ResultatAlta {
            alumne_id: alumne,
            missatge: self.tf("altaal.fet", &[&nom_alumne]),
        })
    }

    /// Dades d'una persona nova de l'alta: les obligatòries i, si és major d'edat, document i telèfon
    fn persona_alta(&self, p: &Persona, qui: &str, prefix: &str) -> Result<Persona> {
        let p = self.neteja_persona(&Persona { id: None, ..p.clone() }).map_err(|e| match e {
            Error::Validacio { camp, missatge } => Error::Validacio {
                camp: camp.map(|c| format!("{prefix}.{c}")),
                missatge: format!("{qui}: {missatge}"),
            },
            e => e,
        })?;
        if p.data_naixement.as_deref().is_some_and(es_major_edat) {
            for (camp, v) in [("document", &p.document), ("telefon", &p.telefon)] {
                if v.is_none() {
                    return Err(Error::validacio(
                        Some(&format!("{prefix}.{camp}")),
                        self.tf("err.obligatori", &[&format!("{qui}: {}", self.t(&format!("camp.{camp}")))]),
                    ));
                }
            }
        }
        Ok(p)
    }

    /* ---------- Passar de curs ---------- */

    pub fn prepara_pas_curs(&self, curs: i64) -> Result<PreparaPas> {
        self.requereix("escola.edit")?;
        let r: Option<(String, Option<String>, Option<String>)> = self
            .conn
            .query_row("SELECT nom, data_inici, data_fi FROM cursos WHERE id = ?", [curs], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .optional()?;
        let Some((nom, inici, fi)) = r else {
            return Err(Error::NoTrobat(self.t("err.no_trobat")));
        };
        let n = |sql: &str| -> Result<i64> { Ok(self.conn.query_row(sql, [curs], |r| r.get(0))?) };
        Ok(PreparaPas {
            nom: nom_curs_seguent(&nom),
            curs: nom,
            data_inici: inici.as_deref().and_then(un_any_mes),
            data_fi: fi.as_deref().and_then(un_any_mes),
            periodes: n("SELECT COUNT(*) FROM periodes WHERE curs_id = ?")?,
            grups: n("SELECT COUNT(*) FROM grups WHERE curs_id = ? AND estat = 'actiu'")?,
            horaris: n("SELECT COUNT(*) FROM horaris h JOIN grups g ON g.id = h.grup_id WHERE g.curs_id = ? AND g.estat = 'actiu'")?,
            matricules: n(
                "SELECT COUNT(*) FROM matricules m JOIN alumnes al ON al.id = m.alumne_id WHERE m.curs_id = ? AND m.estat = 'actiu' AND al.estat = 'actiu'",
            )?,
        })
    }

    pub fn passa_curs(&mut self, vell: i64, d: &DadesPas) -> Result<ResultatPas> {
        self.requereix("escola.edit")?;
        let nom_vell: Option<String> = self
            .conn
            .query_row("SELECT nom FROM cursos WHERE id = ?", [vell], |r| r.get(0))
            .optional()?;
        let Some(nom_vell) = nom_vell else {
            return Err(Error::NoTrobat(self.t("err.no_trobat")));
        };
        let nom = d.nom.trim().to_string();
        let data = |v: &Option<String>| v.as_deref().map(str::trim).filter(|x| data_valida(x)).map(str::to_string);
        let (inici, fi) = (data(&d.data_inici), data(&d.data_fi));
        if nom.is_empty() {
            return Err(Error::validacio(Some("nom"), self.tf("err.obligatori", &[&self.t("camp.nom")])));
        }
        if self
            .conn
            .query_row("SELECT COUNT(*) FROM cursos WHERE nom = ?", [&nom], |r| r.get::<_, i64>(0))?
            > 0
        {
            return Err(Error::validacio(Some("nom"), self.tf("passa.err_existeix", &[&nom])));
        }
        if let (Some(i), Some(f)) = (&inici, &fi) {
            if f <= i {
                return Err(Error::validacio(Some("data_fi"), self.t("err.dates")));
            }
        }
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO cursos(nom, data_inici, data_fi, estat, actual) VALUES(?, ?, ?, 'actiu', 0)",
            params![nom, inici, fi],
        )?;
        let nou = tx.last_insert_rowid();
        let (mut np, mut ng, mut nh, mut nm) = (0usize, 0usize, 0usize, 0usize);
        if d.periodes {
            np = tx.execute(
                "INSERT INTO periodes(curs_id, nom, ordre) SELECT ?, nom, ordre FROM periodes WHERE curs_id = ? ORDER BY ordre, id",
                [nou, vell],
            )?;
        }
        if d.grups {
            let mut st = tx.prepare(
                "SELECT g.id, g.assignatura_id, g.nom, CASE WHEN pr.estat = 'actiu' THEN g.professor_id END, g.aula_id \
                 FROM grups g LEFT JOIN professors pr ON pr.id = g.professor_id WHERE g.curs_id = ? AND g.estat = 'actiu' ORDER BY g.id",
            )?;
            type G = (i64, i64, String, Option<i64>, Option<i64>);
            let grups: Vec<G> = st
                .query_map([vell], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?
                .collect::<std::result::Result<_, _>>()?;
            drop(st);
            for (id, assig, gnom, prof, aula) in grups {
                // El professorat i l'aula només si es volen copiar (i el professor, si encara està d'alta)
                let (prof, aula) = if d.professors { (prof, aula) } else { (None, None) };
                tx.execute(
                    "INSERT INTO grups(curs_id, assignatura_id, nom, professor_id, aula_id, estat) VALUES(?, ?, ?, ?, ?, 'actiu')",
                    params![nou, assig, gnom, prof, aula],
                )?;
                let gnou = tx.last_insert_rowid();
                ng += 1;
                if d.horaris {
                    nh += tx.execute("INSERT INTO horaris(grup_id, dia, hora_inici, hora_fi) SELECT ?, dia, hora_inici, hora_fi FROM horaris WHERE grup_id = ?", [gnou, id])?;
                }
            }
        }
        if d.matricules {
            nm = tx.execute(
                "INSERT INTO matricules(alumne_id, curs_id, data, estat) SELECT m.alumne_id, ?1, ?2, 'actiu' FROM matricules m \
                 JOIN alumnes al ON al.id = m.alumne_id WHERE m.curs_id = ?3 AND m.estat = 'actiu' AND al.estat = 'actiu'",
                params![nou, inici.clone().unwrap_or_else(avui), vell],
            )?;
        }
        if d.actual {
            tx.execute("UPDATE cursos SET actual = (id = ?)", [nou])?;
        }
        if d.tanca {
            tx.execute("UPDATE cursos SET estat = 'tancat' WHERE id = ?", [vell])?;
        }
        let fet = format!(r#"{{"periodes":{np},"grups":{ng},"horaris":{nh},"matricules":{nm}}}"#);
        self.audita(
            "passa_curs",
            Some("cursos"),
            Some(nou),
            Some(&format!("{nom_vell} → {nom} · {fet}")),
        )?;
        tx.commit()?;
        let (a, b, c, e) = (np.to_string(), ng.to_string(), nh.to_string(), nm.to_string());
        Ok(ResultatPas {
            curs_id: nou,
            missatge: self.tf("passa.fet", &[&nom, &a, &b, &c, &e]),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noms_de_curs() {
        assert_eq!(nom_curs_seguent("2026/2027"), "2027/2028");
        assert_eq!(nom_curs_seguent("Curs 2026-27"), "Curs 2027-28");
        assert_eq!(nom_curs_seguent("2099-99"), "2100-00");
        assert_eq!(nom_curs_seguent("Curs 2026"), "Curs 2027");
        assert_eq!(nom_curs_seguent("Primer"), "Primer (2)");
        assert_eq!(un_any_mes("2024-02-29").as_deref(), Some("2025-03-01"));
        assert_eq!(un_any_mes("2026-09-01").as_deref(), Some("2027-09-01"));
    }
}
