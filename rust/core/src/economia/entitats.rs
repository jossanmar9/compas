// Les entitats de l'economia (tarifes, mandats, rebuts, remeses…): camps, validacions i llistes
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use super::*;

/* ---------------- Entitats ---------------- */

pub(super) const PERIODICITATS: [&str; 5] = ["anual", "semestral", "trimestral", "mensual", "unica"];
pub(super) const ESTATS_REBUT: [&str; 4] = ["per_cobrar", "pagat", "retornat", "anullat"];
pub(super) const FORMES: [&str; 3] = ["domiciliacio", "efectiu", "transferencia"];

pub fn entitats() -> Vec<Entitat> {
    let mut v = vec![];

    let mut tarifes = Entitat::nova(
        "tarifes",
        "economia",
        "t.tipus, t.nom COLLATE ALFA",
        "SELECT id, nom AS e FROM tarifes ORDER BY nom COLLATE ALFA",
    );
    tarifes.cerca = vec!["t.nom"];
    tarifes.camps = vec![
        camp("nom", Tipus::Text).req().llista().ajuda("ajuda.tarifa_nom"),
        camp("tipus", Tipus::Select(vec!["quota_soci", "matricula", "classe", "altres"]))
            .llista()
            .defecte(Defecte::Valor("quota_soci")),
        camp("tipus_soci", Tipus::Ref("tipus_socis"))
            .llista()
            .ajuda("ajuda.tarifa_tipus_soci"),
        camp("assignatura_id", Tipus::Ref("assignatures"))
            .llista()
            .ajuda("ajuda.tarifa_assignatura"),
        camp("periodicitat", Tipus::Select(PERIODICITATS.to_vec()))
            .llista()
            .defecte(Defecte::Valor("anual"))
            .ajuda("ajuda.tarifa_periodicitat"),
        camp("import", Tipus::Decimal).req().llista().euros(),
        estat(),
        obs(),
    ];
    tarifes.valida = Some(|c, d, _| {
        if d.get("import").and_then(Value::as_f64).is_none_or(|x| x < 0.0) {
            return Ok(Some(c.t("err.import")));
        }
        let tipus = d.get("tipus").and_then(Value::as_str).unwrap_or("");
        let per = d.get("periodicitat").and_then(Value::as_str).unwrap_or("");
        let permeses: &[&str] = match tipus {
            "quota_soci" => &["anual", "semestral", "trimestral", "mensual"],
            "matricula" => &["unica"],
            "classe" => &["anual", "trimestral", "mensual"],
            _ => return Ok(None),
        };
        if !permeses.contains(&per) {
            let noms = permeses.iter().map(|p| c.t(&format!("opt.{p}"))).collect::<Vec<_>>().join(", ");
            return Ok(Some(c.tf("err.tarifa_periodicitat", &[&c.t(&format!("opt.{tipus}")), &noms])));
        }
        Ok(None)
    });
    v.push(tarifes);

    let mut tipus_socis = Entitat::nova(
        "tipus_socis",
        "socis",
        "COALESCE(t.ordre, 999999), t.nom",
        "SELECT id, nom AS e FROM tipus_socis ORDER BY COALESCE(ordre, 999999), nom",
    );
    tipus_socis.ordre = "(t.estat <> 'actiu'), COALESCE(t.ordre, 999999), t.nom";
    tipus_socis.cerca = vec!["t.nom", "t.descripcio"];
    tipus_socis.camps = vec![
        camp("nom", Tipus::Text).req().llista(),
        camp("descripcio", Tipus::Text).llista().ajuda("ajuda.tipus_soci_descripcio"),
        camp("ordre", Tipus::Number).llista().ajuda("ajuda.ordre"),
        camp("full_alta", Tipus::Bool)
            .llista()
            .defecte(Defecte::Valor("1"))
            .ajuda("ajuda.tipus_soci_full_alta"),
        estat(),
        obs(),
    ];
    tipus_socis.fills = vec![("tarifes", "tipus_soci")];
    tipus_socis.elimina_permes = Some(|c, id| {
        let n: i64 = c.conn.query_row(
            "SELECT (SELECT COUNT(*) FROM socis WHERE tipus = ?1) + (SELECT COUNT(*) FROM tarifes WHERE tipus_soci = ?1)",
            [id],
            |r| r.get(0),
        )?;
        Ok((n > 0).then(|| c.t("err.tipus_soci_en_us")))
    });
    v.push(tipus_socis);

    let mut mandats = Entitat::nova(
        "mandats",
        "economia",
        "p.cognoms COLLATE ALFA, p.nom COLLATE ALFA",
        &format!("SELECT m.id, {NOM_PERSONA_SQL} || ' · ' || m.referencia AS e FROM mandats m JOIN persones p ON p.id = m.persona_id ORDER BY e COLLATE ALFA"),
    );
    mandats.from = "mandats t JOIN persones p ON p.id = t.persona_id".into();
    mandats.cerca = vec!["p.nom", "p.cognoms", "t.titular", "t.referencia", "t.iban"];
    mandats.camps = vec![
        camp("persona_id", Tipus::Ref("persones"))
            .req()
            .llista()
            .etiqueta("camp.titular_persona")
            .ajuda("ajuda.mandat_persona"),
        camp("titular", Tipus::Text).ajuda("ajuda.mandat_titular"),
        camp("iban", Tipus::Iban).req().llista(),
        camp("bic", Tipus::Text).ajuda("ajuda.bic"),
        camp("referencia", Tipus::Text).llista().ajuda("ajuda.mandat_referencia"),
        camp("data_signatura", Tipus::Date).req().llista().defecte(Defecte::Avui),
        estat(),
        obs(),
    ];
    mandats.valida = Some(|c, d, id| {
        if !d.get("iban").and_then(Value::as_str).is_some_and(iban_valid) {
            return Ok(Some(c.t("err.iban")));
        }
        if d.get("bic").and_then(Value::as_str).is_some_and(|b| !bic_valid(b)) {
            return Ok(Some(c.t("err.bic")));
        }
        if d.get("estat").and_then(Value::as_str) == Some("actiu") {
            let n: i64 = c.conn.query_row(
                "SELECT COUNT(*) FROM mandats WHERE persona_id = ? AND estat = 'actiu' AND id IS NOT ?",
                params![d.get("persona_id").and_then(Value::as_i64), id],
                |r| r.get(0),
            )?;
            if n > 0 {
                return Ok(Some(c.t("err.mandat_actiu")));
            }
        }
        Ok(None)
    });
    mandats.despres = Some(|c, id, d| {
        c.conn
            .execute("UPDATE mandats SET bic = upper(bic) WHERE id = ? AND bic IS NOT NULL", [id])?;
        if d.get("referencia").is_none_or(Value::is_null) {
            c.conn
                .execute("UPDATE mandats SET referencia = ? WHERE id = ?", params![referencia_mandat(id), id])?;
        }
        Ok(())
    });
    mandats.fills = vec![("rebuts", "mandat_id")];
    v.push(mandats);

    let mut rebuts = Entitat::nova(
        "rebuts",
        "economia",
        "t.data_emissio DESC, t.numero DESC",
        &format!("SELECT r.id, r.numero || ' · ' || {NOM_PERSONA_SQL} AS e FROM rebuts r JOIN persones p ON p.id = r.persona_id ORDER BY r.id DESC"),
    );
    rebuts.from = "rebuts t JOIN persones p ON p.id = t.persona_id".into();
    rebuts.cerca = vec!["p.nom", "p.cognoms", "t.numero", "t.concepte", "t.periode"];
    rebuts.suma = Some("import");
    rebuts.filtres = vec![
        ("per_cobrar", "t.estat IN ('per_cobrar', 'retornat')"),
        ("retornats", "t.estat = 'retornat'"),
        (
            "efectiu",
            "t.estat IN ('per_cobrar', 'retornat') AND t.forma_pagament <> 'domiciliacio'",
        ),
        (
            "domiciliar",
            "t.estat IN ('per_cobrar', 'retornat') AND t.forma_pagament = 'domiciliacio' AND t.remesa_id IS NULL",
        ),
        ("any", "substr(t.data_emissio, 1, 4) = strftime('%Y', 'now', 'localtime')"),
    ];
    rebuts.camps = vec![
        camp("numero", Tipus::Text)
            .llista()
            .etiqueta("camp.numero_rebut")
            .ajuda("ajuda.rebut_numero"),
        camp("persona_id", Tipus::Ref("persones"))
            .req()
            .llista()
            .etiqueta("camp.pagador")
            .ajuda("ajuda.rebut_persona"),
        camp("concepte", Tipus::Text).req().llista(),
        camp(
            "tipus",
            Tipus::Select(vec![
                "quota_soci",
                "matricula",
                "classe",
                "loteria",
                "activitat",
                "quota_entitat",
                "altres",
            ]),
        )
        .defecte(Defecte::Valor("altres")),
        camp("periode", Tipus::Text).ajuda("ajuda.rebut_periode"),
        camp("data_emissio", Tipus::Date).req().llista().defecte(Defecte::Avui),
        camp("import", Tipus::Decimal)
            .llista()
            .euros()
            .defecte(Defecte::Valor("0"))
            .ajuda("ajuda.rebut_import"),
        camp("forma_pagament", Tipus::Select(FORMES.to_vec()))
            .llista()
            .defecte(Defecte::Valor("efectiu")),
        camp("estat", Tipus::Select(ESTATS_REBUT.to_vec()))
            .llista()
            .defecte(Defecte::Valor("per_cobrar")),
        camp("data_pagament", Tipus::Date),
        camp("mandat_id", Tipus::Ref("mandats")).ajuda("ajuda.rebut_mandat"),
        camp("remesa_id", Tipus::Ref("remeses")).ajuda("ajuda.rebut_remesa"),
        obs(),
    ];
    rebuts.valida = Some(|c, d, _| {
        if d.get("import").and_then(Value::as_f64).is_some_and(|x| x < 0.0) {
            return Ok(Some(c.t("err.import")));
        }
        if d.get("estat").and_then(Value::as_str) == Some("pagat") && d.get("data_pagament").is_none_or(Value::is_null) {
            return Ok(Some(c.t("err.data_pagament")));
        }
        Ok(None)
    });
    rebuts.despres = Some(|c, id, d| {
        if d.get("numero").is_none_or(Value::is_null) {
            let n = c.numero_rebut_nou(d.get("data_emissio").and_then(Value::as_str))?;
            c.conn.execute("UPDATE rebuts SET numero = ? WHERE id = ?", params![n, id])?;
        }
        if d.get("import").is_none_or(Value::is_null) {
            c.conn
                .execute("UPDATE rebuts SET import = 0 WHERE id = ? AND import IS NULL", [id])?;
        }
        c.recalcula_rebut(id)
    });
    rebuts.elimina_permes = Some(|c, id| {
        let n: i64 = c.conn.query_row(
            "SELECT COUNT(*) FROM rebuts r JOIN remeses re ON re.id = r.remesa_id WHERE r.id = ?",
            [id],
            |r| r.get(0),
        )?;
        Ok((n > 0).then(|| c.t("err.rebut_en_remesa")))
    });
    rebuts.fills = vec![("rebut_linies", "rebut_id")];
    v.push(rebuts);

    let mut linies = Entitat::nova(
        "rebut_linies",
        "economia",
        "t.ordre, t.id",
        "SELECT id, concepte AS e FROM rebut_linies",
    );
    linies.camps = vec![
        camp("rebut_id", Tipus::Ref("rebuts")).req(),
        camp("concepte", Tipus::Text).req().llista(),
        camp("import", Tipus::Decimal).req().llista().euros().ajuda("ajuda.linia_import"),
        camp("alumne_id", Tipus::Ref("alumnes")).llista(),
        camp("ordre", Tipus::Number).defecte(Defecte::Valor("0")),
    ];
    linies.despres = Some(|c, _, d| c.recalcula_rebut(d.get("rebut_id").and_then(Value::as_i64).unwrap_or(0)));
    linies.despres_elimina = Some(|c, f| c.recalcula_rebut(f.get("rebut_id").and_then(Value::as_i64).unwrap_or(0)));
    v.push(linies);

    let mut remeses = Entitat::nova(
        "remeses",
        "economia",
        "t.data_cobrament DESC, t.id DESC",
        "SELECT id, referencia || ' (' || strftime('%d/%m/%Y', data_cobrament) || ')' AS e FROM remeses ORDER BY id DESC",
    );
    remeses.nomes_lectura = true;
    remeses.cerca = vec!["t.referencia"];
    remeses.camps = vec![
        camp("referencia", Tipus::Text).llista(),
        camp("data_creacio", Tipus::Date).llista(),
        camp("data_cobrament", Tipus::Date).llista(),
        camp("estat", Tipus::Select(vec!["preparada", "cobrada"])).llista(),
        obs(),
    ];
    remeses.fills = vec![("rebuts", "remesa_id")];
    v.push(remeses);

    v.extend(crate::loteria::entitats());
    v
}
