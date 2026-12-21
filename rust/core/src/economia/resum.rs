// Configuració de l'economia i resum econòmic
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use super::*;

/* ---------------- Configuració i resum ---------------- */

pub const CAMPS_CONFIG: [&str; 9] = [
    "sepa_nom",
    "sepa_nif",
    "sepa_iban",
    "sepa_bic",
    "sepa_sufix",
    "sepa_format",
    "descompte_soci",
    "descompte_germans",
    "rebut_peu",
];

#[derive(Debug, Clone, Serialize)]
pub struct ConfigEconomia {
    pub valors: BTreeMap<String, String>,
    pub id_creditor: Option<String>,
    pub creditor: bool,
    pub societat_nom: String,
    pub societat_cif: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FilaPeriode {
    pub periode: String,
    pub rebuts: i64,
    pub emes: f64,
    pub cobrat: f64,
    pub pendent: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Deute {
    pub persona_id: i64,
    pub nom: String,
    pub rebuts: i64,
    pub import: f64,
    pub retornats: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResumEconomia {
    pub per_cobrar: (i64, f64),
    pub cobrat: f64,
    pub any: i32,
    pub per_remesa: usize,
    pub retornats: i64,
    pub creditor: bool,
    pub te_tarifes: bool,
    pub periodes: Vec<FilaPeriode>,
    pub deutes: Vec<Deute>,
}

impl Compas {
    pub fn config_economia(&self) -> Result<ConfigEconomia> {
        self.requereix("economia.view")?;
        let mut valors = BTreeMap::new();
        for k in CAMPS_CONFIG {
            let v = self.config(k)?.unwrap_or_default();
            valors.insert(k.to_string(), if k == "sepa_iban" && !v.is_empty() { iban_format(&v) } else { v });
        }
        let cfg = |k: &str| self.config(k).ok().flatten().filter(|v| !v.is_empty());
        Ok(ConfigEconomia {
            id_creditor: cfg("sepa_nif")
                .or_else(|| cfg("societat_cif"))
                .map(|n| identificador_creditor(&n, &cfg("sepa_sufix").unwrap_or_else(|| "000".into()))),
            creditor: self.creditor_sepa().is_some(),
            societat_nom: cfg("societat_nom").unwrap_or_default(),
            societat_cif: cfg("societat_cif").unwrap_or_default(),
            valors,
        })
    }

    pub fn desa_config_economia(&mut self, entrada: &BTreeMap<String, String>) -> Result<()> {
        self.requereix("config.manage")?;
        let mut v: BTreeMap<&str, String> = BTreeMap::new();
        for k in CAMPS_CONFIG {
            v.insert(k, entrada.get(k).map(|x| x.trim().to_string()).unwrap_or_default());
        }
        let iban = iban_net(&v["sepa_iban"]);
        v.insert("sepa_iban", iban.clone());
        v.insert("sepa_bic", v["sepa_bic"].to_uppercase());
        for k in ["descompte_soci", "descompte_germans"] {
            if !v[k].is_empty() {
                let n: f64 = v[k]
                    .replace(',', ".")
                    .parse()
                    .map_err(|_| Error::validacio(Some(k), self.t("err.percentatge")))?;
                if !(0.0..=100.0).contains(&n) {
                    return Err(Error::validacio(Some(k), self.t("err.percentatge")));
                }
                v.insert(k, format!("{n}"));
            }
        }
        if !iban.is_empty() && !iban_valid(&iban) {
            return Err(Error::validacio(Some("sepa_iban"), self.t("err.iban")));
        }
        if !v["sepa_bic"].is_empty() && !bic_valid(&v["sepa_bic"]) {
            return Err(Error::validacio(Some("sepa_bic"), self.t("err.bic")));
        }
        if !v["sepa_format"].is_empty() && !FORMATS_SEPA.contains(&v["sepa_format"].as_str()) {
            v.insert("sepa_format", String::new());
        }
        let tx = self.conn.unchecked_transaction()?;
        for (k, x) in &v {
            db::desa_config(&tx, k, if x.is_empty() { None } else { Some(x) })?;
        }
        tx.commit()?;
        self.audita("config_economia", None, None, None)
    }

    pub fn resum_economia(&self) -> Result<ResumEconomia> {
        self.requereix("economia.view")?;
        let any = chrono::Local::now().year();
        let nr = |sql: &str| -> Result<(i64, f64)> { Ok(self.conn.query_row(sql, [], |r| Ok((r.get(0)?, round2(r.get(1)?))))?) };
        let per_cobrar = nr("SELECT COUNT(*), COALESCE(SUM(import), 0) FROM rebuts WHERE estat IN ('per_cobrar', 'retornat')")?;
        let cobrat: f64 = self.conn.query_row(
            "SELECT COALESCE(SUM(import), 0) FROM rebuts WHERE estat = 'pagat' AND substr(data_pagament, 1, 4) = ?",
            [any.to_string()],
            |r| r.get(0),
        )?;
        let retornats = nr("SELECT COUNT(*), COALESCE(SUM(import), 0) FROM rebuts WHERE estat = 'retornat'")?.0;
        let per_remesa = self.remeses()?.pendents.len();
        let mut st = self.conn.prepare(
            "SELECT periode, COUNT(*), SUM(CASE WHEN estat <> 'anullat' THEN import ELSE 0 END), SUM(CASE WHEN estat = 'pagat' THEN import ELSE 0 END), \
             SUM(CASE WHEN estat IN ('per_cobrar', 'retornat') THEN import ELSE 0 END), MAX(data_emissio) AS d \
             FROM rebuts WHERE periode IS NOT NULL GROUP BY periode ORDER BY d DESC LIMIT 12",
        )?;
        let periodes = st
            .query_map([], |r| {
                Ok(FilaPeriode {
                    periode: r.get(0)?,
                    rebuts: r.get(1)?,
                    emes: round2(r.get(2)?),
                    cobrat: round2(r.get(3)?),
                    pendent: round2(r.get(4)?),
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        let mut st = self.conn.prepare(&format!(
            "SELECT r.persona_id, {NOM_PERSONA_SQL}, COUNT(*), SUM(r.import) AS s, SUM(r.estat = 'retornat') FROM rebuts r JOIN persones p ON p.id = r.persona_id \
             WHERE r.estat IN ('per_cobrar', 'retornat') AND (r.forma_pagament <> 'domiciliacio' OR r.estat = 'retornat') \
             GROUP BY r.persona_id ORDER BY s DESC LIMIT 25"
        ))?;
        let deutes = st
            .query_map([], |r| {
                Ok(Deute {
                    persona_id: r.get(0)?,
                    nom: r.get(1)?,
                    rebuts: r.get(2)?,
                    import: round2(r.get(3)?),
                    retornats: r.get(4)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        Ok(ResumEconomia {
            per_cobrar,
            cobrat: round2(cobrat),
            any,
            per_remesa,
            retornats,
            creditor: self.creditor_sepa().is_some(),
            te_tarifes: self
                .conn
                .query_row("SELECT COUNT(*) FROM tarifes WHERE estat = 'actiu'", [], |r| r.get::<_, i64>(0))?
                > 0,
            periodes,
            deutes,
        })
    }
}
