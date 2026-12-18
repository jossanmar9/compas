// Llibre de caixa: moviments apuntats a mà i, sense apuntar-los, els rebuts cobrats, les remeses, la loteria i les subvencions
// (com src/pages/caixa.php)
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::economia::{data_llegible, euros, round2};
use crate::entitats::{camp, obs, Defecte, Entitat, Tipus, NOM_PERSONA_SQL};
use crate::{db, Compas, Result};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use serde_json::Value;

pub fn entitats() -> Vec<Entitat> {
    let mut v = vec![];

    let mut categories = Entitat::nova(
        "categories_caixa",
        "economia",
        "COALESCE(t.ordre, 999999), t.id",
        "SELECT codi, COALESCE(nom, codi) AS e FROM categories_caixa",
    );
    categories.camps = vec![
        camp("nom", Tipus::Text).ajuda("ajuda.categoria_caixa_nom"),
        camp("ordre", Tipus::Number),
    ];
    categories.extres = vec![
        ("_nom", "camp.nom", "NULL"),
        (
            "_moviments",
            "caixa.n_moviments",
            "(SELECT COUNT(*) FROM moviments m WHERE m.categoria = t.codi)",
        ),
    ];
    categories.carrega = Some(|c, f| {
        let nom = f.get("nom").and_then(Value::as_str).filter(|n| !n.is_empty()).map(str::to_string);
        let codi = f.get("codi").and_then(Value::as_str).unwrap_or("").to_string();
        f.insert("_nom".into(), Value::String(nom.unwrap_or_else(|| c.t(&format!("opt.{codi}")))));
        Ok(())
    });
    categories.valida =
        Some(|c, d, id| Ok((id.is_none() && d.get("nom").is_none_or(Value::is_null)).then(|| c.tf("err.obligatori", &[&c.t("camp.nom")]))));
    // Les noves: el codi que guardaran els moviments
    categories.despres = Some(|c, id, _| {
        c.conn
            .execute("UPDATE categories_caixa SET codi = 'c' || id WHERE id = ? AND codi IS NULL", [id])?;
        Ok(())
    });
    categories.elimina_permes = Some(|c, id| {
        let cat: Option<(Option<String>, i64)> = c
            .conn
            .query_row("SELECT codi, automatica FROM categories_caixa WHERE id = ?", [id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?;
        let Some((codi, automatica)) = cat else { return Ok(None) };
        if automatica != 0 {
            return Ok(Some(c.t("err.categoria_automatica")));
        }
        let n: i64 = c
            .conn
            .query_row("SELECT COUNT(*) FROM moviments WHERE categoria = ?", [codi], |r| r.get(0))?;
        Ok((n > 0).then(|| c.tf("err.categoria_usada", &[&n.to_string()])))
    });
    v.push(categories);

    let mut moviments = Entitat::nova(
        "moviments",
        "economia",
        "t.data DESC, t.id DESC",
        "SELECT m.id, strftime('%d/%m/%Y', m.data) || ' · ' || m.concepte || COALESCE(' · ' || m.proveidor, '') || ' · ' \
         || replace(printf('%.2f', m.import), '.', ',') || ' €' AS e FROM moviments m WHERE m.tipus = 'despesa' ORDER BY m.data DESC, m.id DESC",
    );
    moviments.cerca = vec!["t.concepte", "t.justificant", "t.proveidor", "t.nif", "t.observacions"];
    moviments.suma = Some("import");
    moviments.camps = vec![
        camp("data", Tipus::Date).req().llista().defecte(Defecte::Avui),
        camp("tipus", Tipus::Select(vec!["despesa", "ingres"]))
            .llista()
            .defecte(Defecte::Valor("despesa")),
        camp("compte", Tipus::Select(vec!["banc", "caixa"]))
            .llista()
            .defecte(Defecte::Valor("banc")),
        camp("categoria", Tipus::Opcions("categories_caixa")).req().llista(),
        camp("concepte", Tipus::Text).req().llista(),
        camp("import", Tipus::Decimal).req().llista().euros().ajuda("ajuda.moviment_import"),
        camp("justificant", Tipus::Text).ajuda("ajuda.justificant"),
        camp("proveidor", Tipus::Text).ajuda("ajuda.proveidor"),
        camp("nif", Tipus::Text).etiqueta("camp.nif_proveidor"),
        obs(),
    ];
    moviments.valida = Some(|c, d, id| {
        let import = d.get("import").and_then(Value::as_f64);
        if import.is_none_or(|x| x <= 0.0) {
            return Ok(Some(c.t("err.import_positiu")));
        }
        if let Some(id) = id {
            let imputat: f64 = c.conn.query_row(
                "SELECT COALESCE(SUM(import), 0) FROM subvencio_despeses WHERE moviment_id = ?",
                [id],
                |r| r.get(0),
            )?;
            if imputat > 0.0 && (d.get("tipus").and_then(Value::as_str) != Some("despesa") || import.unwrap_or(0.0) + 0.005 < imputat) {
                return Ok(Some(c.tf("err.moviment_imputat", &[&euros(imputat)])));
            }
        }
        Ok(None)
    });
    v.push(moviments);
    v
}

#[derive(Debug, Clone, Serialize)]
pub struct MovimentCaixa {
    pub data: String,
    pub concepte: String,
    pub categoria: String,
    pub compte: String,
    pub import: f64,
    pub saldo: f64,
    pub justificant: Option<String>,
    /// On es mira: (ruta o entitat, id) — «moviments», «rebuts», «remesa», «loteria_entregues», «loteria», «subvencio_cobraments»
    pub enllac: (String, i64),
}

#[derive(Debug, Clone, Serialize)]
pub struct LlibreCaixa {
    pub any: i32,
    pub anys: Vec<i32>,
    pub compte: String,
    pub saldo_banc: Option<f64>,
    pub saldo_caixa: Option<f64>,
    pub saldo_inicial: f64,
    pub moviments: Vec<MovimentCaixa>,
    pub ingressos: f64,
    pub despeses: f64,
    pub saldo_final: f64,
    /// (categoria, ingressos, despeses), en l'ordre de les categories de l'entitat
    pub per_categoria: Vec<(String, f64, f64)>,
}

/// Categoria del llibre de caixa de cada tipus de rebut
fn categoria_rebut(tipus: &str) -> &'static str {
    match tipus {
        "quota_soci" => "quotes",
        "matricula" | "classe" => "escola",
        "loteria" => "loteria",
        _ => "altres_moviments",
    }
}

impl Compas {
    /// Categories del llibre de caixa: (codi, nom que es veu), en l'ordre de l'entitat
    pub fn categories_caixa(&self) -> Result<Vec<(String, String)>> {
        let mut st = self
            .conn
            .prepare("SELECT codi, nom FROM categories_caixa WHERE codi IS NOT NULL ORDER BY COALESCE(ordre, 999999), id")?;
        let v = st
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?)))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(v.into_iter()
            .map(|(codi, nom)| {
                let n = nom.filter(|n| !n.is_empty()).unwrap_or_else(|| self.t(&format!("opt.{codi}")));
                (codi, n)
            })
            .collect())
    }

    /// Tots els moviments d'un any (com moviments_caixa de PHP), sense saldo
    pub(crate) fn moviments_any(&self, any: i32) -> Result<Vec<MovimentCaixa>> {
        let (ini, fi) = (format!("{any}-01-01"), format!("{any}-12-31"));
        let mut m: Vec<MovimentCaixa> = vec![];
        let mov = |data, concepte, categoria: &str, compte: &str, import, justificant, enllac: (&str, i64)| MovimentCaixa {
            data,
            concepte,
            categoria: categoria.to_string(),
            compte: compte.to_string(),
            import,
            saldo: 0.0,
            justificant,
            enllac: (enllac.0.to_string(), enllac.1),
        };
        let mut st = self.conn.prepare(
            "SELECT id, data, concepte, categoria, compte, tipus, import, justificant FROM moviments WHERE data BETWEEN ? AND ?",
        )?;
        for x in st.query_map(params![ini, fi], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, f64>(6)?,
                r.get::<_, Option<String>>(7)?,
            ))
        })? {
            let (id, data, concepte, cat, compte, tipus, import, just) = x?;
            let signe = if tipus == "ingres" { 1.0 } else { -1.0 };
            m.push(mov(data, concepte, &cat, &compte, signe * import, just, ("moviments", id)));
        }
        // Rebuts cobrats en mà o per transferència (els domiciliats en una remesa cobrada van junts, en la remesa)
        let mut st = self.conn.prepare(&format!(
            "SELECT r.id, r.data_pagament, r.numero, {NOM_PERSONA_SQL}, r.concepte, r.tipus, r.forma_pagament, r.import FROM rebuts r \
             JOIN persones p ON p.id = r.persona_id WHERE r.estat = 'pagat' AND r.data_pagament BETWEEN ? AND ? AND (r.forma_pagament <> 'domiciliacio' \
             OR r.remesa_id IS NULL OR r.remesa_id NOT IN (SELECT id FROM remeses WHERE estat = 'cobrada'))"
        ))?;
        for x in st.query_map(params![ini, fi], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, f64>(7)?,
            ))
        })? {
            let (id, data, numero, pagador, concepte, tipus, forma, import) = x?;
            m.push(mov(
                data,
                self.tf("caixa.rebut", &[&numero, &pagador, &concepte]),
                categoria_rebut(&tipus),
                if forma == "efectiu" { "caixa" } else { "banc" },
                import,
                Some(numero),
                ("rebuts", id),
            ));
        }
        // Remeses cobrades: una línia per remesa, com apareix al banc
        let mut st = self.conn.prepare(
            "SELECT re.id, re.referencia, re.data_cobrament, COUNT(r.id), SUM(r.import) FROM remeses re \
             JOIN rebuts r ON r.remesa_id = re.id AND r.estat = 'pagat' AND r.forma_pagament = 'domiciliacio' \
             WHERE re.estat = 'cobrada' AND re.data_cobrament BETWEEN ? AND ? GROUP BY re.id",
        )?;
        for x in st.query_map(params![ini, fi], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, f64>(4)?,
            ))
        })? {
            let (id, refe, data, n, s) = x?;
            m.push(mov(
                data,
                self.tf("caixa.remesa", &[&refe, &n.to_string()]),
                "quotes",
                "banc",
                s,
                Some(refe),
                ("remesa", id),
            ));
        }
        // Loteria: el que paga cada persona i el pagament a l'administració
        let mut st = self.conn.prepare(&format!(
            "SELECT e.id, COALESCE(e.data_pagament, e.data_entrega), lo.nom, {NOM_PERSONA_SQL}, e.participacions, f.nom, f.compte, e.import_pagat \
             FROM loteria_entregues e JOIN loteries lo ON lo.id = e.loteria_id LEFT JOIN persones p ON p.id = e.persona_id \
             LEFT JOIN formes_pagament f ON f.id = e.forma_pagament_id \
             WHERE e.import_pagat > 0 AND COALESCE(e.data_pagament, e.data_entrega) BETWEEN ? AND ?"
        ))?;
        let caixa = self.t("loteria.caixa");
        for x in st.query_map(params![ini, fi], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, Option<String>>(6)?,
                r.get::<_, f64>(7)?,
            ))
        })? {
            let (id, data, lot, persona, n, forma, compte, import) = x?;
            m.push(mov(
                data,
                self.tf(
                    "caixa.loteria_entrega",
                    &[
                        &lot,
                        persona.as_deref().unwrap_or(&caixa),
                        &n.to_string(),
                        &forma.unwrap_or_default(),
                    ],
                ),
                "loteria",
                if compte.as_deref() == Some("banc") { "banc" } else { "caixa" },
                import,
                None,
                ("loteria_entregues", id),
            ));
        }
        let mut st = self.conn.prepare(
            "SELECT lo.id, lo.data_pagament_administracio, lo.nom, f.compte, lo.pagat_administracio FROM loteries lo \
             LEFT JOIN formes_pagament f ON f.id = lo.forma_pagament_administracio \
             WHERE lo.pagat_administracio > 0 AND lo.data_pagament_administracio BETWEEN ? AND ?",
        )?;
        for x in st.query_map(params![ini, fi], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, f64>(4)?,
            ))
        })? {
            let (id, data, nom, compte, pagat) = x?;
            m.push(mov(
                data,
                self.tf("caixa.loteria_admin", &[&nom]),
                "loteria",
                if compte.as_deref() == Some("caixa") { "caixa" } else { "banc" },
                -pagat,
                None,
                ("loteria", id),
            ));
        }
        // Subvencions: cada cobrament entra sol
        if self.modul_actiu("subvencions") {
            let mut st = self.conn.prepare(
                "SELECT c.id, c.data, s.nom, c.concepte, c.compte, c.import FROM subvencio_cobraments c JOIN subvencions s ON s.id = c.subvencio_id \
                 WHERE c.data BETWEEN ? AND ?",
            )?;
            for x in st.query_map(params![ini, fi], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, f64>(5)?,
                ))
            })? {
                let (id, data, nom, concepte, compte, import) = x?;
                let concepte = concepte.filter(|c| !c.is_empty()).unwrap_or_else(|| self.t("subv.cobrament"));
                m.push(mov(
                    data,
                    self.tf("caixa.subvencio", &[&nom, &concepte]),
                    "subvencions",
                    &compte,
                    import,
                    None,
                    ("subvencio_cobraments", id),
                ));
            }
        }
        // Ordre estable per data, com usort amb strcmp
        m.sort_by(|a, b| a.data.cmp(&b.data));
        Ok(m)
    }

    pub fn llibre_caixa(&self, any: Option<i32>, compte: Option<&str>) -> Result<LlibreCaixa> {
        self.requereix("economia.view")?;
        let hui = chrono::Datelike::year(&chrono::Local::now().date_naive());
        let any = any.unwrap_or(hui);
        let compte = compte.filter(|c| *c == "banc" || *c == "caixa").unwrap_or("");
        let saldo =
            |c: &str| -> Result<Option<f64>> { Ok(self.config(&format!("caixa_saldo_{any}_{c}"))?.and_then(|v| v.parse::<f64>().ok())) };
        let (sb, sc) = (saldo("banc")?, saldo("caixa")?);
        let saldo_inicial = match compte {
            "banc" => sb.unwrap_or(0.0),
            "caixa" => sc.unwrap_or(0.0),
            _ => sb.unwrap_or(0.0) + sc.unwrap_or(0.0),
        };
        let mut moviments: Vec<MovimentCaixa> = self
            .moviments_any(any)?
            .into_iter()
            .filter(|m| compte.is_empty() || m.compte == compte)
            .collect();
        let (mut ingressos, mut despeses, mut s) = (0.0, 0.0, saldo_inicial);
        let mut per_cat: Vec<(String, f64, f64)> = vec![];
        for m in moviments.iter_mut() {
            s += m.import;
            m.saldo = round2(s);
            if m.import > 0.0 {
                ingressos += m.import;
            } else {
                despeses -= m.import;
            }
            let i = match per_cat.iter().position(|(c, _, _)| *c == m.categoria) {
                Some(i) => i,
                None => {
                    per_cat.push((m.categoria.clone(), 0.0, 0.0));
                    per_cat.len() - 1
                }
            };
            if m.import > 0.0 {
                per_cat[i].1 += m.import;
            } else {
                per_cat[i].2 -= m.import;
            }
        }
        let cats = self.categories_caixa()?;
        let nom = |codi: &str| {
            cats.iter()
                .find(|(c, _)| c == codi)
                .map(|(_, n)| n.clone())
                .unwrap_or_else(|| self.t(&format!("opt.{codi}")))
        };
        let ordre = |codi: &str| cats.iter().position(|(c, _)| c == codi).unwrap_or(9999);
        per_cat.sort_by_key(|(c, _, _)| ordre(c));
        let per_categoria = per_cat.into_iter().map(|(c, i, d)| (nom(&c), round2(i), round2(d))).collect();
        for m in moviments.iter_mut() {
            m.categoria = nom(&m.categoria);
        }
        Ok(LlibreCaixa {
            any,
            anys: (hui - 3..=hui).collect(),
            compte: compte.into(),
            saldo_banc: sb,
            saldo_caixa: sc,
            saldo_inicial: round2(saldo_inicial),
            moviments,
            ingressos: round2(ingressos),
            despeses: round2(despeses),
            saldo_final: round2(s),
            per_categoria,
        })
    }

    /// El que hi havia al banc i a la caixa l'1 de gener
    pub fn desa_saldos_caixa(&mut self, any: i32, banc: Option<&str>, caixa: Option<&str>) -> Result<()> {
        self.requereix("economia.edit")?;
        for (c, v) in [("banc", banc), ("caixa", caixa)] {
            let n = v.map(|x| x.trim().replace(',', ".")).and_then(|x| x.parse::<f64>().ok());
            db::desa_config(&self.conn, &format!("caixa_saldo_{any}_{c}"), n.map(|n| format!("{n}")).as_deref())?;
        }
        self.audita("modifica", Some("caixa"), None, Some(&any.to_string()))
    }

    /// El llibre en CSV per a obrir-lo amb un full de càlcul (amb BOM i «;», com PHP)
    pub fn csv_caixa(&self, any: Option<i32>, compte: Option<&str>) -> Result<(String, String)> {
        let l = self.llibre_caixa(any, compte)?;
        let camp = |s: &str| {
            if s.contains([';', '"', '\n']) {
                format!("\"{}\"", s.replace('"', "\"\""))
            } else {
                s.to_string()
            }
        };
        let num = |x: f64| format!("{x:.2}").replace('.', ",");
        let mut o = String::from("\u{feff}");
        let cap = [
            "camp.data",
            "camp.concepte",
            "camp.categoria",
            "camp.compte",
            "camp.justificant",
            "caixa.ingres",
            "caixa.despesa",
        ];
        o += &cap.iter().map(|k| camp(&self.t(k))).collect::<Vec<_>>().join(";");
        o += "\n";
        for m in &l.moviments {
            let fila = [
                data_llegible(&m.data),
                m.concepte.clone(),
                m.categoria.clone(),
                self.t(&format!("opt.{}", m.compte)),
                m.justificant.clone().unwrap_or_default(),
                if m.import > 0.0 { num(m.import) } else { String::new() },
                if m.import < 0.0 { num(-m.import) } else { String::new() },
            ];
            o += &fila.iter().map(|x| camp(x)).collect::<Vec<_>>().join(";");
            o += "\n";
        }
        self.audita("exporta", Some("caixa"), None, Some(&l.any.to_string()))?;
        let nom = format!(
            "llibre-caixa-{}{}.csv",
            l.any,
            if l.compte.is_empty() {
                String::new()
            } else {
                format!("-{}", l.compte)
            }
        );
        Ok((nom, o))
    }
}
