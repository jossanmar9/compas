// Remeses: preparar-les, el seu estat i el fitxer XML SEPA per al banc
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use super::*;

/* ---------------- Remeses ---------------- */

#[derive(Debug, Clone, Serialize)]
pub struct Creditor {
    pub nom: String,
    pub nif: String,
    pub iban: String,
    pub bic: String,
    pub id: String,
    pub format: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RebutRemesa {
    pub id: i64,
    pub numero: String,
    pub persona_id: i64,
    pub pagador: String,
    pub concepte: String,
    pub import: f64,
    pub estat: String,
    pub remesa_id: Option<i64>,
    pub mandat_id: Option<i64>,
    pub iban: String,
    pub referencia_mandat: String,
    /// Primer cobrament amb esta domiciliació (FRST)
    pub primer: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemesaFila {
    pub id: i64,
    pub referencia: String,
    pub data_cobrament: String,
    pub estat: String,
    pub rebuts: i64,
    pub total: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct EstatRemeses {
    pub creditor: bool,
    pub fetes: Vec<RemesaFila>,
    pub pendents: Vec<RebutRemesa>,
    pub sense_mandat: Vec<RebutRemesa>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DetallRemesa {
    pub remesa: RemesaFila,
    pub observacions: Option<String>,
    pub rebuts: Vec<RebutRemesa>,
}

impl Compas {
    /// Dades del creditor (l'entitat) per a les remeses; None si en falta alguna
    pub fn creditor_sepa(&self) -> Option<Creditor> {
        let cfg = |k: &str| self.config(k).ok().flatten().filter(|v| !v.trim().is_empty());
        let nif = cfg("sepa_nif").or_else(|| cfg("societat_cif"))?;
        let nom = cfg("sepa_nom").or_else(|| cfg("societat_nom"))?;
        let iban = iban_net(&cfg("sepa_iban").unwrap_or_default());
        if !iban_valid(&iban) {
            return None;
        }
        let format = cfg("sepa_format")
            .filter(|f| FORMATS_SEPA.contains(&f.as_str()))
            .unwrap_or_else(|| FORMATS_SEPA[0].into());
        Some(Creditor {
            id: identificador_creditor(&nif, &cfg("sepa_sufix").unwrap_or_else(|| "000".into())),
            bic: cfg("sepa_bic").unwrap_or_default().trim().to_uppercase(),
            nom,
            nif,
            iban,
            format,
        })
    }

    pub(super) fn rebuts_remesa(&self, on: &str, p: impl rusqlite::Params) -> Result<Vec<RebutRemesa>> {
        let mut st = self.conn.prepare(&format!(
            "SELECT r.id, r.numero, r.persona_id, {NOM_PERSONA_SQL}, r.concepte, r.import, r.estat, r.remesa_id, \
             COALESCE((SELECT m.id FROM mandats m WHERE m.id = r.mandat_id AND m.estat = 'actiu'), \
                      (SELECT m.id FROM mandats m WHERE m.persona_id = r.persona_id AND m.estat = 'actiu' ORDER BY m.data_signatura DESC LIMIT 1)) \
             FROM rebuts r JOIN persones p ON p.id = r.persona_id WHERE {on} ORDER BY r.data_emissio, r.numero"
        ))?;
        let mut v: Vec<RebutRemesa> = st
            .query_map(p, |r| {
                Ok(RebutRemesa {
                    id: r.get(0)?,
                    numero: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    persona_id: r.get(2)?,
                    pagador: r.get(3)?,
                    concepte: r.get(4)?,
                    import: r.get(5)?,
                    estat: r.get(6)?,
                    remesa_id: r.get(7)?,
                    mandat_id: r.get(8)?,
                    iban: String::new(),
                    referencia_mandat: String::new(),
                    primer: false,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        for r in v.iter_mut() {
            if let Some(m) = r.mandat_id {
                let (iban, refe, ultim): (String, Option<String>, Option<String>) =
                    self.conn
                        .query_row("SELECT iban, referencia, ultim_us FROM mandats WHERE id = ?", [m], |x| {
                            Ok((x.get(0)?, x.get(1)?, x.get(2)?))
                        })?;
                r.iban = iban_amagat(&iban);
                r.referencia_mandat = refe.unwrap_or_default();
                r.primer = ultim.is_none_or(|u| u.is_empty());
            }
        }
        Ok(v)
    }

    pub fn remeses(&self) -> Result<EstatRemeses> {
        self.requereix("economia.view")?;
        let tots = self.rebuts_remesa(
            "r.forma_pagament = 'domiciliacio' AND (r.estat = 'retornat' OR (r.estat = 'per_cobrar' AND r.remesa_id IS NULL))",
            [],
        )?;
        let (pendents, sense_mandat) = tots.into_iter().partition(|r| r.mandat_id.is_some());
        let mut st = self.conn.prepare(
            "SELECT re.id, re.referencia, re.data_cobrament, re.estat, COUNT(r.id), COALESCE(SUM(r.import), 0) FROM remeses re \
             LEFT JOIN rebuts r ON r.remesa_id = re.id AND r.estat <> 'anullat' GROUP BY re.id ORDER BY re.id DESC LIMIT 30",
        )?;
        let fetes = st.query_map([], remesa_fila)?.collect::<std::result::Result<_, _>>()?;
        Ok(EstatRemeses {
            creditor: self.creditor_sepa().is_some(),
            fetes,
            pendents,
            sense_mandat,
        })
    }

    /// Prepara una remesa amb els rebuts triats (els que encara es poden posar en una remesa)
    pub fn crea_remesa(&mut self, rebuts: &[i64], data_cobrament: &str, observacions: Option<&str>) -> Result<(i64, String)> {
        self.requereix("economia.edit")?;
        if self.creditor_sepa().is_none() {
            return Err(Error::validacio(None, self.t("remesa.err_creditor")));
        }
        if !data_valida(data_cobrament) || data_cobrament <= avui().as_str() {
            return Err(Error::validacio(Some("data_cobrament"), self.t("remesa.err_data")));
        }
        let tx = self.conn.unchecked_transaction()?;
        let pendents: Vec<RebutRemesa> = self
            .rebuts_remesa(
                "r.forma_pagament = 'domiciliacio' AND (r.estat = 'retornat' OR (r.estat = 'per_cobrar' AND r.remesa_id IS NULL))",
                [],
            )?
            .into_iter()
            .filter(|r| r.mandat_id.is_some() && rebuts.contains(&r.id))
            .collect();
        if pendents.is_empty() {
            return Err(Error::validacio(None, self.t("remesa.err_buida")));
        }
        let tmp = format!("tmp-{}", rand::random::<u64>());
        tx.execute(
            "INSERT INTO remeses(referencia, data_cobrament, observacions) VALUES(?, ?, ?)",
            params![tmp, data_cobrament, observacions.map(str::trim).filter(|o| !o.is_empty())],
        )?;
        let id = tx.last_insert_rowid();
        let referencia = format!("REM-{}-{id:03}", chrono::Local::now().format("%Y%m%d"));
        tx.execute("UPDATE remeses SET referencia = ? WHERE id = ?", params![referencia, id])?;
        for r in &pendents {
            tx.execute(
                "UPDATE rebuts SET remesa_id = ?, mandat_id = ? WHERE id = ?",
                params![id, r.mandat_id, r.id],
            )?;
        }
        tx.commit()?;
        self.audita("crea_remesa", Some("remeses"), Some(id), Some(&pendents.len().to_string()))?;
        Ok((id, self.tf("remesa.creada", &[&pendents.len().to_string()])))
    }

    pub fn remesa(&self, id: i64) -> Result<DetallRemesa> {
        self.requereix("economia.view")?;
        let r = self
            .conn
            .query_row(
                "SELECT re.id, re.referencia, re.data_cobrament, re.estat, \
                 (SELECT COUNT(*) FROM rebuts r WHERE r.remesa_id = re.id AND r.estat <> 'anullat'), \
                 (SELECT COALESCE(SUM(import), 0) FROM rebuts r WHERE r.remesa_id = re.id AND r.estat <> 'anullat') FROM remeses re WHERE re.id = ?",
                [id],
                remesa_fila,
            )
            .optional()?
            .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
        let observacions = self
            .conn
            .query_row("SELECT observacions FROM remeses WHERE id = ?", [id], |x| x.get(0))?;
        // En la remesa, el mandat és el que s'hi va posar
        let mut rebuts = self.rebuts_remesa("r.remesa_id = ? AND r.estat <> 'anullat'", [id])?;
        for rb in rebuts.iter_mut() {
            let m: Option<MandatRemesa> = self
                .conn
                .query_row(
                    "SELECT m.id, m.iban, m.referencia, m.ultim_us FROM rebuts r JOIN mandats m ON m.id = r.mandat_id WHERE r.id = ?",
                    [rb.id],
                    |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?)),
                )
                .optional()?;
            if let Some((mid, iban, refe, ultim)) = m {
                rb.mandat_id = mid;
                rb.iban = iban_amagat(&iban);
                rb.referencia_mandat = refe.unwrap_or_default();
                rb.primer = ultim.is_none_or(|u| u.is_empty());
            }
        }
        Ok(DetallRemesa {
            remesa: r,
            observacions,
            rebuts,
        })
    }

    /// cobrada, desfes (esborra la remesa) o treu (un rebut)
    pub fn accio_remesa(&mut self, id: i64, accio: &str, rebut: Option<i64>) -> Result<String> {
        self.requereix("economia.edit")?;
        let re = self.remesa(id)?.remesa;
        if re.estat != "preparada" {
            return Err(Error::validacio(None, self.t("err.no_trobat")));
        }
        let tx = self.conn.unchecked_transaction()?;
        let m = match accio {
            "cobrada" => {
                tx.execute(
                    "UPDATE rebuts SET estat = 'pagat', data_pagament = ? WHERE remesa_id = ? AND estat IN ('per_cobrar', 'retornat')",
                    params![re.data_cobrament, id],
                )?;
                tx.execute(
                    "UPDATE mandats SET ultim_us = ? WHERE id IN (SELECT mandat_id FROM rebuts WHERE remesa_id = ?)",
                    params![re.data_cobrament, id],
                )?;
                tx.execute("UPDATE remeses SET estat = 'cobrada' WHERE id = ?", [id])?;
                self.t("remesa.fet_cobrada")
            }
            "desfes" => {
                tx.execute("UPDATE rebuts SET remesa_id = NULL WHERE remesa_id = ?", [id])?;
                tx.execute("DELETE FROM remeses WHERE id = ?", [id])?;
                self.t("remesa.fet_desfeta")
            }
            "treu" => {
                tx.execute(
                    "UPDATE rebuts SET remesa_id = NULL WHERE id = ? AND remesa_id = ?",
                    params![rebut, id],
                )?;
                self.t("desat")
            }
            _ => return Err(Error::NoTrobat(self.t("err.no_trobat"))),
        };
        tx.commit()?;
        let nom_accio = if accio == "desfes" {
            "desfes_remesa".to_string()
        } else {
            format!("remesa_{accio}")
        };
        self.audita(&nom_accio, Some("remeses"), Some(id), None)?;
        Ok(m)
    }

    /// El fitxer XML de la remesa (pain.008, esquema CORE) i el nom que ha de tindre
    pub fn xml_remesa(&self, id: i64) -> Result<(String, String)> {
        self.requereix("economia.view")?;
        let creditor = self
            .creditor_sepa()
            .ok_or_else(|| Error::validacio(None, self.t("remesa.err_creditor")))?;
        let (referencia, data): (String, String) =
            self.conn
                .query_row("SELECT referencia, data_cobrament FROM remeses WHERE id = ?", [id], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                })?;
        let mut st = self.conn.prepare(&format!(
            "SELECT r.id, r.numero, r.concepte, r.import, {NOM_PERSONA_SQL}, m.referencia, m.data_signatura, m.bic, m.titular, m.iban, m.ultim_us \
             FROM rebuts r JOIN persones p ON p.id = r.persona_id LEFT JOIN mandats m ON m.id = r.mandat_id \
             WHERE r.remesa_id = ? AND r.estat <> 'anullat' ORDER BY r.numero"
        ))?;
        let cobraments: Vec<Cobrament> = st
            .query_map([id], |r| {
                Ok(Cobrament {
                    id: r.get(0)?,
                    numero: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    concepte: r.get(2)?,
                    import: r.get(3)?,
                    deutor: r.get(4)?,
                    mandat: r.get::<_, Option<String>>(5)?.unwrap_or_default(),
                    signatura: r.get::<_, Option<String>>(6)?.unwrap_or_default(),
                    bic: r.get::<_, Option<String>>(7)?.unwrap_or_default(),
                    titular: r.get::<_, Option<String>>(8)?.filter(|t| !t.is_empty()),
                    iban: r.get::<_, Option<String>>(9)?.unwrap_or_default(),
                    primer: r.get::<_, Option<String>>(10)?.is_none_or(|u| u.is_empty()),
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        let ara = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
        let xml = xml_remesa(&referencia, &data, &cobraments, &creditor, &ara);
        self.audita("descarrega_remesa", Some("remeses"), Some(id), None)?;
        Ok((format!("{referencia}.xml"), xml))
    }
}

type MandatRemesa = (Option<i64>, String, Option<String>, Option<String>);

pub(super) fn remesa_fila(r: &rusqlite::Row) -> rusqlite::Result<RemesaFila> {
    Ok(RemesaFila {
        id: r.get(0)?,
        referencia: r.get(1)?,
        data_cobrament: r.get(2)?,
        estat: r.get(3)?,
        rebuts: r.get(4)?,
        total: round2(r.get(5)?),
    })
}

pub struct Cobrament {
    pub id: i64,
    pub numero: String,
    pub concepte: String,
    pub import: f64,
    pub deutor: String,
    pub mandat: String,
    pub signatura: String,
    pub bic: String,
    pub titular: Option<String>,
    pub iban: String,
    pub primer: bool,
}

pub(super) fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Un element XML amb fills, sagnat com el DOMDocument de PHP
pub(super) struct Xml {
    o: String,
    nivell: usize,
}

impl Xml {
    pub(super) fn obri(&mut self, nom: &str, atributs: &str) {
        self.o += &format!("{}<{nom}{atributs}>\n", "  ".repeat(self.nivell));
        self.nivell += 1;
    }
    pub(super) fn tanca(&mut self, nom: &str) {
        self.nivell -= 1;
        self.o += &format!("{}</{nom}>\n", "  ".repeat(self.nivell));
    }
    pub(super) fn valor(&mut self, nom: &str, v: &str) {
        self.o += &format!("{}<{nom}>{}</{nom}>\n", "  ".repeat(self.nivell), esc(v));
    }
    /// Un camí d'elements on només l'últim té valor: «CdtrAcct/Id/IBAN»
    pub(super) fn cami(&mut self, cami: &str, v: &str) {
        let parts: Vec<&str> = cami.split('/').collect();
        for p in &parts[..parts.len() - 1] {
            self.obri(p, "");
        }
        self.valor(parts[parts.len() - 1], v);
        for p in parts[..parts.len() - 1].iter().rev() {
            self.tanca(p);
        }
    }
    pub(super) fn agent(&mut self, nom: &str, bic: &str, v08: bool) {
        self.obri(nom, "");
        self.obri("FinInstnId", "");
        if !bic.is_empty() && bic_valid(bic) {
            self.valor(if v08 { "BICFI" } else { "BIC" }, &bic.to_uppercase());
        } else {
            self.cami("Othr/Id", "NOTPROVIDED");
        }
        self.tanca("FinInstnId");
        self.tanca(nom);
    }
}

/// XML de la remesa (adeutes directes SEPA, esquema CORE), com xml_remesa de PHP
pub fn xml_remesa(referencia: &str, data_cobrament: &str, cobraments: &[Cobrament], c: &Creditor, ara: &str) -> String {
    let v08 = c.format == "pain.008.001.08";
    let import = |x: f64| format!("{:.2}", round2(x));
    let mut x = Xml {
        o: "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n".into(),
        nivell: 0,
    };
    x.obri("Document", &format!(" xmlns=\"urn:iso:std:iso:20022:tech:xsd:{}\"", c.format));
    x.obri("CstmrDrctDbtInitn", "");
    let total: f64 = cobraments.iter().map(|c| round2(c.import)).sum();
    x.obri("GrpHdr", "");
    x.valor("MsgId", &id_sepa(referencia, 35));
    x.valor("CreDtTm", ara);
    x.valor("NbOfTxs", &cobraments.len().to_string());
    x.valor("CtrlSum", &import(total));
    x.obri("InitgPty", "");
    x.valor("Nm", &text_sepa(&c.nom, 70));
    x.cami("Id/OrgId/Othr/Id", &c.id);
    x.tanca("InitgPty");
    x.tanca("GrpHdr");
    // Un bloc per tipus de seqüència: primer cobrament amb el mandat (FRST) o recurrent (RCUR), en l'ordre en què apareixen
    let mut blocs: Vec<(&str, Vec<&Cobrament>)> = vec![];
    for cb in cobraments {
        let seq = if cb.primer { "FRST" } else { "RCUR" };
        match blocs.iter_mut().find(|(s, _)| *s == seq) {
            Some((_, v)) => v.push(cb),
            None => blocs.push((seq, vec![cb])),
        }
    }
    for (seq, llista) in blocs {
        x.obri("PmtInf", "");
        x.valor("PmtInfId", &id_sepa(&format!("{referencia}-{seq}"), 35));
        x.valor("PmtMtd", "DD");
        x.valor("BtchBookg", "true");
        x.valor("NbOfTxs", &llista.len().to_string());
        x.valor("CtrlSum", &import(llista.iter().map(|c| round2(c.import)).sum()));
        x.obri("PmtTpInf", "");
        x.cami("SvcLvl/Cd", "SEPA");
        x.cami("LclInstrm/Cd", "CORE");
        x.valor("SeqTp", seq);
        x.tanca("PmtTpInf");
        x.valor("ReqdColltnDt", data_cobrament);
        x.cami("Cdtr/Nm", &text_sepa(&c.nom, 70));
        x.cami("CdtrAcct/Id/IBAN", &c.iban);
        x.agent("CdtrAgt", &c.bic, v08);
        x.valor("ChrgBr", "SLEV");
        x.obri("CdtrSchmeId", "");
        x.obri("Id", "");
        x.obri("PrvtId", "");
        x.obri("Othr", "");
        x.valor("Id", &c.id);
        x.cami("SchmeNm/Prtry", "SEPA");
        x.tanca("Othr");
        x.tanca("PrvtId");
        x.tanca("Id");
        x.tanca("CdtrSchmeId");
        for cb in llista {
            x.obri("DrctDbtTxInf", "");
            x.cami(
                "PmtId/EndToEndId",
                &id_sepa(&format!("R{}-{}", cb.id, cb.numero.replace('/', "-")), 35),
            );
            x.o += &format!("{}<InstdAmt Ccy=\"EUR\">{}</InstdAmt>\n", "  ".repeat(x.nivell), import(cb.import));
            x.obri("DrctDbtTx", "");
            x.obri("MndtRltdInf", "");
            x.valor("MndtId", &id_sepa(&cb.mandat, 35));
            x.valor("DtOfSgntr", &cb.signatura);
            x.tanca("MndtRltdInf");
            x.tanca("DrctDbtTx");
            x.agent("DbtrAgt", &cb.bic, v08);
            x.cami("Dbtr/Nm", &text_sepa(cb.titular.as_deref().unwrap_or(&cb.deutor), 70));
            x.cami("DbtrAcct/Id/IBAN", &iban_net(&cb.iban));
            x.cami("RmtInf/Ustrd", &text_sepa(&format!("{} {}", cb.numero, cb.concepte), 140));
            x.tanca("DrctDbtTxInf");
        }
        x.tanca("PmtInf");
    }
    x.tanca("CstmrDrctDbtInitn");
    x.tanca("Document");
    x.o
}
