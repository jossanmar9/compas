// Documents per a imprimir: rebuts i mandats
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use super::*;

/* ---------------- Documents per a imprimir ---------------- */

#[derive(Debug, Clone, Serialize)]
pub struct RebutDoc {
    pub id: i64,
    pub numero: String,
    pub data_emissio: String,
    pub pagador: String,
    pub document: Option<String>,
    pub concepte: String,
    pub linies: Vec<Linia>,
    pub import: f64,
    pub estat: String,
    pub forma_pagament: String,
    pub data_pagament: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Capcalera {
    pub entitat: String,
    pub dades: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RebutsDoc {
    pub capcalera: Capcalera,
    pub peu: Option<String>,
    pub rebuts: Vec<RebutDoc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MandatDoc {
    pub capcalera: Capcalera,
    pub referencia: String,
    pub creditor_nom: String,
    pub creditor_id: Option<String>,
    pub creditor_adreca: String,
    pub titular: String,
    pub document: Option<String>,
    pub adreca: Option<String>,
    pub iban: String,
    pub bic: Option<String>,
    pub data_signatura: String,
    pub poblacio: String,
}

impl Compas {
    pub fn capcalera(&self) -> Capcalera {
        let cfg = |k: &str| self.config(k).ok().flatten().filter(|v| !v.is_empty());
        Capcalera {
            entitat: cfg("societat_nom").unwrap_or_else(|| "Compàs".into()),
            dades: ["societat_adreca", "societat_telefon", "societat_email", "societat_web"]
                .iter()
                .filter_map(|k| cfg(k))
                .collect(),
        }
    }

    /// Un rebut, o tots els que es cobren en mà (efectiu o transferència), si es vol d'un període
    pub fn rebuts_doc(&mut self, id: Option<i64>, periode: Option<&str>) -> Result<RebutsDoc> {
        self.requereix("economia.view")?;
        let (on, vals): (String, Vec<rusqlite::types::Value>) = match (id, periode.filter(|p| !p.is_empty())) {
            (Some(id), _) => ("r.id = ?".into(), vec![id.into()]),
            (None, Some(p)) => (
                "r.estat IN ('per_cobrar', 'retornat') AND r.forma_pagament <> 'domiciliacio' AND r.periode = ?".into(),
                vec![p.to_string().into()],
            ),
            (None, None) => (
                "r.estat IN ('per_cobrar', 'retornat') AND r.forma_pagament <> 'domiciliacio'".into(),
                vec![],
            ),
        };
        let mut st = self.conn.prepare(&format!(
            "SELECT r.id, r.numero, r.data_emissio, trim(p.nom || ' ' || COALESCE(p.cognoms, '')), p.document, r.concepte, r.import, r.estat, \
             r.forma_pagament, r.data_pagament FROM rebuts r JOIN persones p ON p.id = r.persona_id WHERE {on} ORDER BY r.numero"
        ))?;
        let mut rebuts: Vec<RebutDoc> = st
            .query_map(params_from_iter(vals.iter()), |r| {
                Ok(RebutDoc {
                    id: r.get(0)?,
                    numero: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    data_emissio: r.get(2)?,
                    pagador: r.get(3)?,
                    document: r.get::<_, Option<String>>(4)?.filter(|d| !d.is_empty()),
                    concepte: r.get(5)?,
                    linies: vec![],
                    import: r.get(6)?,
                    estat: r.get(7)?,
                    forma_pagament: r.get(8)?,
                    data_pagament: r.get(9)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        drop(st);
        let mut st = self
            .conn
            .prepare("SELECT concepte, import, alumne_id FROM rebut_linies WHERE rebut_id = ? ORDER BY ordre, id")?;
        for r in rebuts.iter_mut() {
            r.linies = st
                .query_map([r.id], |x| {
                    Ok(Linia {
                        concepte: x.get(0)?,
                        import: x.get(1)?,
                        alumne_id: x.get(2)?,
                    })
                })?
                .collect::<std::result::Result<_, _>>()?;
        }
        drop(st);
        self.audita("imprimeix_rebuts", Some("rebuts"), None, Some(&rebuts.len().to_string()))?;
        Ok(RebutsDoc {
            capcalera: self.capcalera(),
            peu: self.config("rebut_peu")?.filter(|p| !p.is_empty()),
            rebuts,
        })
    }

    pub fn mandat_doc(&self, id: i64) -> Result<MandatDoc> {
        self.requereix("economia.view")?;
        type M = (Option<String>, Option<String>, String, Option<String>, String, i64);
        let m: Option<M> = self
            .conn
            .query_row(
                "SELECT referencia, titular, iban, bic, data_signatura, persona_id FROM mandats WHERE id = ?",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
            )
            .optional()?;
        let Some((referencia, titular, iban, bic, data, persona)) = m else {
            return Err(Error::NoTrobat(self.t("err.no_trobat")));
        };
        type P = (
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
        );
        let p: P = self.conn.query_row(
            "SELECT trim(nom || ' ' || COALESCE(cognoms, '')), document, adreca, codi_postal, poblacio, provincia, NULL FROM persones WHERE id = ?",
            [persona],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)),
        )?;
        let cfg = |k: &str| self.config(k).ok().flatten().filter(|v| !v.is_empty());
        let nif = cfg("sepa_nif").or_else(|| cfg("societat_cif"));
        let titular = titular.filter(|t| !t.is_empty());
        let cp_pob = format!("{} {}", p.3.clone().unwrap_or_default(), p.4.clone().unwrap_or_default())
            .trim()
            .to_string();
        let adreca = [p.2.clone().unwrap_or_default(), cp_pob, p.5.clone().unwrap_or_default()]
            .into_iter()
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        Ok(MandatDoc {
            capcalera: self.capcalera(),
            referencia: referencia.unwrap_or_default(),
            creditor_nom: cfg("sepa_nom").or_else(|| cfg("societat_nom")).unwrap_or_default(),
            creditor_id: nif.map(|n| identificador_creditor(&n, &cfg("sepa_sufix").unwrap_or_else(|| "000".into()))),
            creditor_adreca: [cfg("societat_adreca"), cfg("societat_poblacio")]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(", "),
            document: if titular.is_some() { None } else { p.1.filter(|d| !d.is_empty()) },
            adreca: if titular.is_some() || adreca.is_empty() {
                None
            } else {
                Some(adreca)
            },
            titular: titular.unwrap_or(p.0),
            iban: iban_format(&iban),
            bic: bic.filter(|b| !b.is_empty()),
            data_signatura: data,
            poblacio: cfg("societat_poblacio").unwrap_or_default(),
        })
    }
}
