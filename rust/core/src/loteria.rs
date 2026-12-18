// Loteria: talonaris que es fan, paperets (participacions) que s'endú cada persona o es venen a la caixa,
// diners cobrats per forma de pagament i el que s'ha de pagar a l'administració (com src/pages/loteria.php)
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::economia::{euros, round2};
use crate::entitats::{camp, obs, Defecte, Entitat, Tipus, Valors, NOM_PERSONA_SQL};
use crate::{avui, Compas, Error, Result};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use serde_json::Value;

pub fn entitats() -> Vec<Entitat> {
    let mut v = vec![];

    let mut loteries = Entitat::nova(
        "loteries",
        "economia",
        "t.data_sorteig DESC, t.id DESC",
        "SELECT id, nom AS e FROM loteries ORDER BY data_sorteig DESC, id DESC",
    );
    loteries.cerca = vec!["t.nom", "t.numeros"];
    loteries.camps = vec![
        camp("nom", Tipus::Text).req().llista().ajuda("ajuda.loteria_nom"),
        camp("data_sorteig", Tipus::Date).llista(),
        camp("numeros", Tipus::Text).req().llista().ajuda("ajuda.loteria_numeros"),
        camp("preu", Tipus::Decimal).req().llista().euros().ajuda("ajuda.loteria_preu"),
        camp("juga", Tipus::Decimal).req().euros().ajuda("ajuda.loteria_juga"),
        camp("participacions_talonari", Tipus::Number).req().defecte(Defecte::Valor("50")),
        camp("talonaris", Tipus::Number).ajuda("ajuda.loteria_talonaris"),
        camp("decims", Tipus::Number).ajuda("ajuda.loteria_decims"),
        camp("preu_decim", Tipus::Decimal)
            .euros()
            .defecte(Defecte::Valor("20"))
            .ajuda("ajuda.loteria_preu_decim"),
        camp("pagat_administracio", Tipus::Decimal).euros().ajuda("ajuda.loteria_pagat"),
        camp("data_pagament_administracio", Tipus::Date),
        camp("forma_pagament_administracio", Tipus::Ref("formes_pagament")),
        camp("estat", Tipus::Select(vec!["actiu", "tancat"]))
            .llista()
            .defecte(Defecte::Valor("actiu")),
        camp("peu", Tipus::Textarea).ajuda("ajuda.loteria_peu"),
        obs(),
    ];
    loteries.valida = Some(|c, d, _| {
        let f = |k: &str| d.get(k).and_then(Value::as_f64);
        let (preu, juga) = (f("preu").unwrap_or(0.0), f("juga").unwrap_or(0.0));
        if preu <= 0.0 || juga <= 0.0 || juga > preu {
            return Ok(Some(c.t("err.loteria_preu")));
        }
        let pt = f("participacions_talonari").unwrap_or(0.0);
        if !(1.0..=500.0).contains(&pt) {
            return Ok(Some(c.t("err.loteria_talonari")));
        }
        let tal = f("talonaris").unwrap_or(0.0);
        if !(0.0..=2000.0).contains(&tal)
            || ["decims", "preu_decim", "pagat_administracio"]
                .iter()
                .any(|k| f(k).unwrap_or(0.0) < 0.0)
        {
            return Ok(Some(c.t("err.loteria_quantitats")));
        }
        Ok(None)
    });
    loteries.fills = vec![("loteria_entregues", "loteria_id")];
    v.push(loteries);

    let mut entregues = Entitat::nova(
        "loteria_entregues",
        "economia",
        "t.loteria_id DESC, (t.des_de IS NULL), t.des_de, t.id",
        &format!(
            "SELECT e.id, lo.nom || ' · ' || COALESCE({NOM_PERSONA_SQL}, '–') || ' · ' || e.participacions AS e \
             FROM loteria_entregues e JOIN loteries lo ON lo.id = e.loteria_id LEFT JOIN persones p ON p.id = e.persona_id ORDER BY lo.id DESC, e.id"
        ),
    );
    entregues.from = "loteria_entregues t LEFT JOIN persones p ON p.id = t.persona_id".into();
    entregues.cerca = vec!["p.nom", "p.cognoms"];
    entregues.camps = vec![
        camp("loteria_id", Tipus::Ref("loteries")).req().llista(),
        camp("persona_id", Tipus::Ref("persones"))
            .llista()
            .etiqueta("loteria.col_persona")
            .buit("loteria.caixa")
            .ajuda("ajuda.entrega_persona"),
        camp("data_entrega", Tipus::Date).defecte(Defecte::Avui),
        camp("participacions", Tipus::Number)
            .req()
            .llista()
            .ajuda("ajuda.entrega_participacions"),
        camp("des_de", Tipus::Number).ajuda("ajuda.entrega_numeros"),
        camp("fins_a", Tipus::Number),
        camp("tornades", Tipus::Number).llista().ajuda("ajuda.entrega_tornades"),
        camp("import_pagat", Tipus::Decimal).llista().euros(),
        camp("forma_pagament_id", Tipus::Ref("formes_pagament")).llista(),
        camp("data_pagament", Tipus::Date),
        obs(),
    ];
    entregues.extres = vec![("_avis", "app.avis", "NULL")];
    entregues.carrega = Some(|c, f| {
        let avis = c.avis_entrega(f)?;
        f.insert("_avis".into(), avis.map(Value::String).unwrap_or(Value::Null));
        Ok(())
    });
    entregues.valida = Some(|c, d, id| c.error_entrega(&Entrega::de(d), id));
    entregues.despres = Some(|c, id, d| {
        // Amb el primer número n'hi ha prou: l'últim es calcula amb els paperets
        if d.get("des_de").is_some_and(|x| !x.is_null()) && d.get("fins_a").is_none_or(Value::is_null) {
            c.conn.execute(
                "UPDATE loteria_entregues SET fins_a = des_de + participacions - 1 WHERE id = ?",
                [id],
            )?;
        }
        if d.get("import_pagat").is_some_and(|x| !x.is_null()) && d.get("data_pagament").is_none_or(Value::is_null) {
            c.conn.execute(
                "UPDATE loteria_entregues SET data_pagament = date('now','localtime') WHERE id = ?",
                [id],
            )?;
        }
        Ok(())
    });
    v.push(entregues);

    let mut formes = Entitat::nova(
        "formes_pagament",
        "economia",
        "(t.estat <> 'actiu'), COALESCE(t.ordre, 999999), t.nom",
        "SELECT id, nom AS e FROM formes_pagament ORDER BY (estat <> 'actiu'), COALESCE(ordre, 999999), nom",
    );
    formes.camps = vec![
        camp("nom", Tipus::Text).req().llista(),
        camp("compte", Tipus::Select(vec!["caixa", "banc"]))
            .llista()
            .defecte(Defecte::Valor("caixa"))
            .ajuda("ajuda.forma_compte"),
        camp("ordre", Tipus::Number),
        camp("estat", Tipus::Select(vec!["actiu", "baixa"]))
            .llista()
            .defecte(Defecte::Valor("actiu")),
    ];
    formes.elimina_permes = Some(|c, id| {
        let n: i64 = c.conn.query_row(
            "SELECT (SELECT COUNT(*) FROM loteria_entregues WHERE forma_pagament_id = ?1) + (SELECT COUNT(*) FROM loteries WHERE forma_pagament_administracio = ?1)",
            [id],
            |r| r.get(0),
        )?;
        Ok((n > 0).then(|| c.t("err.forma_usada")))
    });
    v.push(formes);

    v.extend(crate::caixa::entitats());
    v
}

/// Les dades d'una entrega que calen per a comprovar-la
pub struct Entrega {
    pub loteria_id: Option<i64>,
    pub participacions: i64,
    pub des_de: Option<i64>,
    pub fins_a: Option<i64>,
    pub tornades: Option<i64>,
    pub import_pagat: Option<f64>,
    pub forma_pagament_id: Option<i64>,
}

impl Entrega {
    fn de(d: &Valors) -> Self {
        let i = |k: &str| d.get(k).and_then(Value::as_i64);
        Entrega {
            loteria_id: i("loteria_id"),
            participacions: i("participacions").unwrap_or(0),
            des_de: i("des_de"),
            fins_a: i("fins_a"),
            tornades: i("tornades"),
            import_pagat: d.get("import_pagat").and_then(Value::as_f64),
            forma_pagament_id: i("forma_pagament_id"),
        }
    }
}

struct Loteria {
    id: i64,
    nom: String,
    data_sorteig: Option<String>,
    numeros: String,
    preu: f64,
    juga: f64,
    mida: i64,
    talonaris: Option<i64>,
    decims: Option<i64>,
    preu_decim: Option<f64>,
    pagat: Option<f64>,
    data_pagament: Option<String>,
    forma_admin: Option<i64>,
    peu: Option<String>,
}

impl Loteria {
    /// Paperets que s'han fet: talonaris × participacions per talonari
    fn fets(&self) -> Option<i64> {
        self.talonaris.map(|t| t * self.mida)
    }
    fn talonari_de(&self, n: i64) -> i64 {
        (n - 1) / self.mida.max(1) + 1
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FilaEntrega {
    pub id: i64,
    pub persona: Option<String>,
    pub des_de: Option<i64>,
    pub fins_a: Option<i64>,
    /// «talonari 3» o «talonaris 3 a 4»
    pub talonaris: Option<String>,
    pub participacions: i64,
    pub tornades: Option<i64>,
    pub oberta: bool,
    pub venuts: i64,
    pub deute: f64,
    pub pagat: Option<f64>,
    pub forma: Option<String>,
    pub falta: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResumLoteria {
    pub id: i64,
    pub nom: String,
    pub descripcio: String,
    pub talonaris: Option<i64>,
    pub mida: i64,
    pub fets: Option<i64>,
    pub repartits: i64,
    pub persones: i64,
    pub tornats: i64,
    pub venuts: i64,
    pub oberts: i64,
    pub fora: i64,
    pub a_caixa: Option<i64>,
    pub sense_repartir: Option<i64>,
    pub hauriem: f64,
    pub cobrat: f64,
    pub per_forma: Vec<(String, f64)>,
    pub caixa: f64,
    pub banc: f64,
    pub falta_cobrar: f64,
    pub si_venen: f64,
    pub a_pagar: f64,
    pub amb_decims: bool,
    pub decims: i64,
    pub preu: f64,
    pub juga: f64,
    pub preu_decim: f64,
    pub pagat: f64,
    pub data_pagament: Option<String>,
    pub falta_pagar: f64,
    pub tindre: f64,
    pub benefici: f64,
    pub juguen_fets: Option<f64>,
    pub seguent: Option<i64>,
    pub entregues: Vec<FilaEntrega>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Participacio {
    pub numero: String,
    pub talonari: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Participacions {
    pub entitat: String,
    pub sorteig: String,
    pub numeros: String,
    pub juga: f64,
    pub donatiu: f64,
    pub preu: f64,
    pub peu: String,
    pub paperets: Vec<Participacio>,
}

impl Compas {
    fn loteria(&self, id: i64) -> Result<Loteria> {
        self.conn
            .query_row(
                "SELECT id, nom, data_sorteig, numeros, preu, juga, participacions_talonari, talonaris, decims, preu_decim, pagat_administracio, \
                 data_pagament_administracio, forma_pagament_administracio, peu FROM loteries WHERE id = ?",
                [id],
                |r| {
                    Ok(Loteria {
                        id: r.get(0)?,
                        nom: r.get(1)?,
                        data_sorteig: r.get(2)?,
                        numeros: r.get(3)?,
                        preu: r.get(4)?,
                        juga: r.get(5)?,
                        mida: r.get(6)?,
                        talonaris: r.get(7)?,
                        decims: r.get(8)?,
                        preu_decim: r.get(9)?,
                        pagat: r.get(10)?,
                        data_pagament: r.get(11)?,
                        forma_admin: r.get(12)?,
                        peu: r.get(13)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))
    }

    /// Comprova una entrega abans de desar-la (com error_entrega_loteria de PHP)
    pub(crate) fn error_entrega(&self, d: &Entrega, id: Option<i64>) -> Result<Option<String>> {
        let Some(lo) = d.loteria_id.map(|l| self.loteria(l)).transpose().ok().flatten() else {
            return Ok(Some(self.t("err.no_trobat")));
        };
        let n = d.participacions;
        if n < 1 {
            return Ok(Some(self.t("err.entrega_participacions")));
        }
        if d.tornades.is_some_and(|t| t < 0 || t > n) {
            return Ok(Some(self.tf("err.entrega_tornades", &[&n.to_string()])));
        }
        if d.fins_a.is_some() && d.des_de.is_none() {
            return Ok(Some(self.t("err.entrega_rang")));
        }
        if let Some(de) = d.des_de {
            let fins = d.fins_a.unwrap_or(de + n - 1);
            if de < 1 || fins - de + 1 != n {
                return Ok(Some(self.tf("err.entrega_rang_n", &[&n.to_string()])));
            }
            if let Some(fets) = lo.fets() {
                if fins > fets {
                    return Ok(Some(self.tf("err.entrega_fora", &[&fets.to_string()])));
                }
            }
            let xoc: Option<(i64, i64, String)> = self
                .conn
                .query_row(
                    &format!(
                        "SELECT e.des_de, e.fins_a, COALESCE({NOM_PERSONA_SQL}, ?) FROM loteria_entregues e LEFT JOIN persones p ON p.id = e.persona_id \
                         WHERE e.loteria_id = ? AND e.id IS NOT ? AND e.des_de IS NOT NULL AND e.des_de <= ? AND e.fins_a >= ?"
                    ),
                    params![self.t("loteria.caixa"), lo.id, id, fins, de],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            if let Some((a, b, qui)) = xoc {
                return Ok(Some(self.tf("err.entrega_solapa", &[&format!("{a:04}–{b:04}"), &qui])));
            }
        }
        if let Some(p) = d.import_pagat {
            if p < 0.0 {
                return Ok(Some(self.t("err.import")));
            }
            if p > 0.0 && d.forma_pagament_id.is_none() {
                return Ok(Some(self.t("err.entrega_forma")));
            }
        }
        Ok(None)
    }

    /// Avís al llistat d'entregues: sense liquidar o amb diners pendents
    fn avis_entrega(&self, f: &Valors) -> Result<Option<String>> {
        let i = |k: &str| f.get(k).and_then(Value::as_i64);
        let pagat = f.get("import_pagat").and_then(Value::as_f64);
        if i("tornades").is_none() && pagat.is_none() {
            return Ok(Some(self.t("loteria.avis_sense_liquidar")));
        }
        let preu: f64 = self
            .conn
            .query_row("SELECT preu FROM loteries WHERE id = ?", [i("loteria_id")], |r| r.get(0))
            .optional()?
            .unwrap_or(0.0);
        let falta = round2((i("participacions").unwrap_or(0) - i("tornades").unwrap_or(0)) as f64 * preu - pagat.unwrap_or(0.0));
        Ok((falta > 0.004).then(|| self.tf("loteria.avis_falta", &[&euros(falta)])))
    }

    fn seguent_paperet(&self, lo: &Loteria, quants: i64) -> Result<Option<i64>> {
        let de = self.conn.query_row(
            "SELECT COALESCE(MAX(fins_a), 0) FROM loteria_entregues WHERE loteria_id = ?",
            [lo.id],
            |r| r.get::<_, i64>(0),
        )? + 1;
        Ok(lo.fets().filter(|f| de + quants - 1 <= *f).map(|_| de))
    }

    /// Tot el que cal saber d'un sorteig (com resum_loteria i pagina_loteria de PHP)
    pub fn resum_loteria(&self, id: i64) -> Result<ResumLoteria> {
        self.requereix("economia.view")?;
        let lo = self.loteria(id)?;
        let mut st = self.conn.prepare(&format!(
            "SELECT e.id, e.persona_id, {NOM_PERSONA_SQL}, e.des_de, e.fins_a, e.participacions, e.tornades, e.import_pagat, f.nom, COALESCE(f.compte, 'caixa') \
             FROM loteria_entregues e LEFT JOIN persones p ON p.id = e.persona_id LEFT JOIN formes_pagament f ON f.id = e.forma_pagament_id \
             WHERE e.loteria_id = ? ORDER BY (e.des_de IS NULL), e.des_de, e.id"
        ))?;
        type E = (
            i64,
            Option<i64>,
            Option<String>,
            Option<i64>,
            Option<i64>,
            i64,
            Option<i64>,
            Option<f64>,
            Option<String>,
            String,
        );
        let files: Vec<E> = st
            .query_map([id], |r| {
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
                    r.get(9)?,
                ))
            })?
            .collect::<std::result::Result<_, _>>()?;
        let (mut repartits, mut tornats, mut venuts, mut oberts, mut fora) = (0, 0, 0, 0, 0);
        let (mut hauriem, mut cobrat, mut caixa, mut banc) = (0.0, 0.0, 0.0, 0.0);
        let mut per_forma: Vec<(String, f64)> = vec![];
        let mut persones: Vec<i64> = vec![];
        let mut entregues = vec![];
        for (eid, pid, persona, de, fins, n, torn, pagat, forma, compte) in files {
            repartits += n;
            tornats += torn.unwrap_or(0);
            if let Some(p) = pid {
                if !persones.contains(&p) {
                    persones.push(p);
                }
            }
            let oberta = torn.is_none() && pagat.is_none();
            let v = n - torn.unwrap_or(0);
            if oberta {
                oberts += 1;
                fora += n;
            } else {
                venuts += v;
                hauriem += v as f64 * lo.preu;
            }
            let p = pagat.unwrap_or(0.0);
            if p > 0.0 {
                cobrat += p;
                let f = forma.clone().unwrap_or_else(|| self.t("loteria.sense_forma"));
                match per_forma.iter_mut().find(|(x, _)| *x == f) {
                    Some((_, s)) => *s += p,
                    None => per_forma.push((f, p)),
                }
                if compte == "banc" {
                    banc += p;
                } else {
                    caixa += p;
                }
            }
            let deute = if oberta { 0.0 } else { v as f64 * lo.preu };
            entregues.push(FilaEntrega {
                id: eid,
                persona,
                des_de: de,
                fins_a: fins,
                talonaris: de.zip(fins).map(|(a, b)| {
                    let (ta, tb) = (lo.talonari_de(a), lo.talonari_de(b));
                    if ta == tb {
                        self.tf("loteria.p_talonari", &[&ta.to_string()])
                    } else {
                        self.tf("loteria.talonaris_de", &[&ta.to_string(), &tb.to_string()])
                    }
                }),
                participacions: n,
                tornades: torn,
                oberta,
                venuts: if oberta { 0 } else { v },
                deute: round2(deute),
                pagat,
                forma,
                falta: round2(deute - p),
            });
        }
        let fets = lo.fets();
        let decims = lo.decims.unwrap_or(0);
        let amb_decims = decims > 0;
        let preu_decim = lo.preu_decim.unwrap_or(0.0);
        let a_pagar = if amb_decims {
            decims as f64 * preu_decim
        } else {
            venuts as f64 * lo.juga
        };
        let pagat = lo.pagat.unwrap_or(0.0);
        let compte_admin: String = match lo.forma_admin {
            Some(f) => self
                .conn
                .query_row("SELECT compte FROM formes_pagament WHERE id = ?", [f], |r| r.get(0))
                .optional()?
                .unwrap_or_else(|| "banc".into()),
            None => "banc".into(),
        };
        if compte_admin == "caixa" {
            caixa -= pagat;
        } else {
            banc -= pagat;
        }
        let si_venen = fora as f64 * lo.preu;
        Ok(ResumLoteria {
            id,
            descripcio: self.tf(
                "loteria.descripcio",
                &[
                    &lo.numeros,
                    &euros(lo.preu),
                    &euros(lo.juga),
                    &euros(lo.preu - lo.juga),
                    &lo.data_sorteig
                        .as_deref()
                        .map(crate::economia::data_llegible)
                        .unwrap_or_else(|| "—".into()),
                ],
            ),
            nom: lo.nom.clone(),
            talonaris: lo.talonaris,
            mida: lo.mida,
            fets,
            repartits,
            persones: persones.len() as i64,
            tornats,
            venuts,
            oberts,
            fora,
            a_caixa: fets.map(|f| f - repartits + tornats),
            sense_repartir: fets.map(|f| f - repartits),
            hauriem: round2(hauriem),
            cobrat: round2(cobrat),
            per_forma: per_forma.into_iter().map(|(f, s)| (f, round2(s))).collect(),
            caixa: round2(caixa),
            banc: round2(banc),
            falta_cobrar: round2(hauriem - cobrat),
            si_venen: round2(si_venen),
            a_pagar: round2(a_pagar),
            amb_decims,
            decims,
            preu: lo.preu,
            juga: lo.juga,
            preu_decim,
            pagat,
            data_pagament: lo.data_pagament.clone(),
            falta_pagar: round2(a_pagar - pagat),
            tindre: round2(cobrat - pagat),
            benefici: round2(hauriem + si_venen - a_pagar),
            juguen_fets: fets.map(|f| round2(f as f64 * lo.juga)),
            seguent: self.seguent_paperet(&lo, 1)?,
            entregues,
        })
    }

    /// Entrega paperets a una persona (o els ven a la caixa, sense persona). Sense primer número, el següent lliure.
    /// Retorna el missatge i l'id de l'entrega (per a poder desfer-la)
    pub fn entrega_loteria(&mut self, id: i64, persona: Option<i64>, quants: i64, des_de: Option<i64>) -> Result<(String, i64)> {
        self.requereix("economia.edit")?;
        let lo = self.loteria(id)?;
        if let Some(p) = persona {
            if self
                .conn
                .query_row("SELECT 1 FROM persones WHERE id = ?", [p], |_| Ok(()))
                .optional()?
                .is_none()
            {
                return Err(Error::validacio(Some("persona_id"), self.t("err.no_trobat")));
            }
        }
        // Perquè dos entregues alhora no agafen els mateixos números
        let tx = self.conn.unchecked_transaction()?;
        let de = match des_de {
            Some(d) => Some(d),
            None => self.seguent_paperet(&lo, quants.max(1))?,
        };
        let d = Entrega {
            loteria_id: Some(id),
            participacions: quants,
            des_de: de,
            fins_a: de.map(|d| d + quants - 1),
            tornades: None,
            import_pagat: None,
            forma_pagament_id: None,
        };
        if let Some(e) = self.error_entrega(&d, None)? {
            return Err(Error::validacio(None, e));
        }
        tx.execute(
            "INSERT INTO loteria_entregues(loteria_id, persona_id, data_entrega, participacions, des_de, fins_a) VALUES(?, ?, ?, ?, ?, ?)",
            params![id, persona, avui(), quants, d.des_de, d.fins_a],
        )?;
        let eid = tx.last_insert_rowid();
        tx.commit()?;
        self.audita("crea", Some("loteria_entregues"), Some(eid), Some(&quants.to_string()))?;
        let missatge = match (d.des_de, d.fins_a) {
            (Some(a), Some(b)) => self.tf(
                "loteria.entregats_rang",
                &[&quants.to_string(), &format!("{a:04}"), &format!("{b:04}")],
            ),
            _ => self.tf("loteria.entregats", &[&quants.to_string()]),
        };
        Ok((missatge, eid))
    }

    /// Desfà una entrega que encara no té res cobrat ni tornat (per si s'ha fet per error)
    pub fn desfes_entrega(&mut self, id: i64) -> Result<()> {
        self.requereix("economia.edit")?;
        let res: Option<(f64, i64)> = self
            .conn
            .query_row(
                "SELECT COALESCE(import_pagat, 0), COALESCE(tornades, 0) FROM loteria_entregues WHERE id = ?",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((pagat, tornades)) = res else {
            return Err(Error::NoTrobat(self.t("err.no_trobat")));
        };
        if pagat > 0.0 || tornades > 0 {
            return Err(Error::validacio(None, self.t("loteria.no_desfer")));
        }
        self.conn.execute("DELETE FROM loteria_entregues WHERE id = ?", [id])?;
        self.audita("elimina", Some("loteria_entregues"), Some(id), Some("desfés"))?;
        Ok(())
    }

    /// Paperets per a imprimir: tots els del sorteig, els d'una entrega o els d'un talonari
    pub fn participacions(&mut self, loteria: Option<i64>, entrega: Option<i64>, talonari: Option<i64>) -> Result<Participacions> {
        self.requereix("economia.view")?;
        let (lo, numeros): (Loteria, Vec<i64>) = match (entrega, loteria) {
            (Some(e), _) => {
                let r: Option<(i64, Option<i64>, Option<i64>)> = self
                    .conn
                    .query_row("SELECT loteria_id, des_de, fins_a FROM loteria_entregues WHERE id = ?", [e], |r| {
                        Ok((r.get(0)?, r.get(1)?, r.get(2)?))
                    })
                    .optional()?;
                let Some((l, de, fins)) = r else {
                    return Err(Error::NoTrobat(self.t("err.no_trobat")));
                };
                let n = match (de, fins) {
                    (Some(a), Some(b)) => (a..=b).collect(),
                    _ => vec![],
                };
                (self.loteria(l)?, n)
            }
            (None, Some(l)) => {
                let lo = self.loteria(l)?;
                let fins = match lo.fets() {
                    Some(f) => f,
                    None => self.conn.query_row(
                        "SELECT COALESCE(MAX(fins_a), 0) FROM loteria_entregues WHERE loteria_id = ?",
                        [l],
                        |r| r.get(0),
                    )?,
                };
                let n = match talonari {
                    Some(t) if t >= 1 && (t - 1) * lo.mida < fins => ((t - 1) * lo.mida + 1..=(t * lo.mida).min(fins)).collect(),
                    Some(_) => vec![],
                    None => (1..=fins).collect(),
                };
                (lo, n)
            }
            _ => return Err(Error::NoTrobat(self.t("err.no_trobat"))),
        };
        self.audita(
            "imprimeix_participacions",
            Some("loteries"),
            Some(lo.id),
            Some(&numeros.len().to_string()),
        )?;
        Ok(Participacions {
            entitat: self.capcalera().entitat,
            sorteig: self.tf(
                "loteria.sorteig_del",
                &[
                    &lo.nom,
                    &lo.data_sorteig.as_deref().map(crate::economia::data_llegible).unwrap_or_default(),
                ],
            ),
            numeros: lo.numeros.clone(),
            juga: lo.juga,
            donatiu: round2(lo.preu - lo.juga),
            preu: lo.preu,
            peu: lo
                .peu
                .clone()
                .filter(|p| !p.is_empty())
                .unwrap_or_else(|| self.t("loteria.peu_defecte")),
            paperets: numeros
                .into_iter()
                .map(|n| Participacio {
                    numero: format!("{n:04}"),
                    talonari: lo.talonari_de(n),
                })
                .collect(),
        })
    }
}
