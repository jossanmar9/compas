// Proves de l'economia: tarifes, rebuts, domiciliacions, remeses i XML, loteria i llibre de caixa
// SPDX-License-Identifier: AGPL-3.0-or-later
use compas_core::economia::{iban_valid, DemandaRebuts};
use compas_core::entitats::{FiltreLlista, Valors};
use compas_core::persones::Persona;
use compas_core::socis::Soci;
use compas_core::{Compas, ConfiguracioInicial, Error};
use serde_json::json;
use std::collections::BTreeMap;

fn nou() -> Compas {
    let mut c = Compas::en_memoria().unwrap();
    c.configura(&ConfiguracioInicial {
        entitat: "Societat Musical de Prova".into(),
        tipus_entitat: "societat_musical".into(),
        idioma: "ca".into(),
        usuari: "admin".into(),
        contrasenya: "contrasenya-llarga".into(),
        contrasenya2: "contrasenya-llarga".into(),
        accepta_avis: true,
    })
    .unwrap();
    c
}

fn v(x: serde_json::Value) -> Valors {
    x.as_object().unwrap().clone()
}

fn persona(c: &mut Compas, nom: &str, naix: &str) -> i64 {
    c.desa_persona(&Persona {
        nom: Some(nom.into()),
        cognoms: Some("Prova".into()),
        data_naixement: Some(naix.into()),
        ..Default::default()
    })
    .unwrap()
}

fn soci(c: &mut Compas, persona: i64) -> i64 {
    c.desa_soci(&Soci {
        persona_id: Some(persona),
        data_alta: Some("2020-01-01".into()),
        ..Default::default()
    })
    .unwrap()
}

fn creditor(c: &mut Compas) {
    let mut m = BTreeMap::new();
    m.insert("sepa_nif".to_string(), "G12345678".to_string());
    m.insert("sepa_iban".to_string(), "ES91 2100 0418 4502 0005 1332".to_string());
    m.insert("sepa_bic".to_string(), "caixesbbxxx".to_string());
    m.insert("descompte_soci".to_string(), "10".to_string());
    m.insert("descompte_germans".to_string(), "5".to_string());
    c.desa_config_economia(&m).unwrap();
}

#[test]
fn seeds_i_validacions() {
    let mut c = nou();
    // Formes de pagament i categories de caixa per a començar
    let f = c.llista("formes_pagament", &FiltreLlista::default()).unwrap();
    assert_eq!(f.total, 3);
    let cats = c.categories_caixa().unwrap();
    assert_eq!(cats.len(), 16);
    assert_eq!(cats[0].1, c.t("opt.quotes"));

    // Tarifa: periodicitat d'acord amb el tipus
    let err = c.desa_fila(
        "tarifes",
        None,
        &v(json!({"nom": "Matrícula", "tipus": "matricula", "periodicitat": "anual", "import": "20"})),
    );
    assert!(matches!(err, Err(Error::Validacio { .. })));
    assert!(matches!(
        c.desa_fila("tarifes", None, &v(json!({"nom": "Q", "tipus": "quota_soci", "import": "-1"}))),
        Err(Error::Validacio { .. })
    ));
    c.desa_fila(
        "tarifes",
        None,
        &v(json!({"nom": "Quota", "tipus": "quota_soci", "periodicitat": "anual", "import": "40,50"})),
    )
    .unwrap();

    // Mandat: IBAN, compte antic, BIC i un sol mandat actiu
    let p = persona(&mut c, "Pere", "1970-01-01");
    assert!(matches!(
        c.desa_fila(
            "mandats",
            None,
            &v(json!({"persona_id": p, "iban": "ES00 1234", "data_signatura": "2026-01-01"}))
        ),
        Err(Error::Validacio { .. })
    ));
    let m = c
        .desa_fila(
            "mandats",
            None,
            &v(json!({"persona_id": p, "iban": "2100 0418 4502 0005 1332", "bic": "caixesbbxxx", "data_signatura": "2026-01-01"})),
        )
        .unwrap();
    let f = c.fila("mandats", m).unwrap();
    assert_eq!(f["iban"], json!("ES9121000418450200051332"));
    assert_eq!(f["bic"], json!("CAIXESBBXXX"));
    assert_eq!(f["referencia"], json!(format!("CMP-{m:06}")));
    assert!(matches!(
        c.desa_fila(
            "mandats",
            None,
            &v(json!({"persona_id": p, "iban": "ES9121000418450200051332", "data_signatura": "2026-01-01"}))
        ),
        Err(Error::Validacio { .. })
    ));

    // Rebut a mà: número automàtic i import de les línies
    let r = c
        .desa_fila(
            "rebuts",
            None,
            &v(json!({"persona_id": p, "concepte": "Samarreta", "data_emissio": "2026-03-01"})),
        )
        .unwrap();
    assert_eq!(c.fila("rebuts", r).unwrap()["numero"], json!("2026/0001"));
    c.desa_fila(
        "rebut_linies",
        None,
        &v(json!({"rebut_id": r, "concepte": "Talla M", "import": "12"})),
    )
    .unwrap();
    let l2 = c
        .desa_fila(
            "rebut_linies",
            None,
            &v(json!({"rebut_id": r, "concepte": "Talla S", "import": "10,5"})),
        )
        .unwrap();
    assert_eq!(c.fila("rebuts", r).unwrap()["import"], json!(22.5));
    c.elimina_fila("rebut_linies", l2).unwrap();
    assert_eq!(c.fila("rebuts", r).unwrap()["import"], json!(12.0));
    // Pagat sense data
    assert!(matches!(
        c.desa_fila(
            "rebuts",
            Some(r),
            &v(json!({"persona_id": p, "concepte": "x", "data_emissio": "2026-03-01", "estat": "pagat"}))
        ),
        Err(Error::Validacio { .. })
    ));
    let l = c
        .llista(
            "rebuts",
            &FiltreLlista {
                filtre: Some("per_cobrar".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(l.suma, Some(12.0));

    // Moviments: import positiu i categoria de la llista
    assert!(matches!(
        c.desa_fila(
            "moviments",
            None,
            &v(json!({"data": "2026-01-02", "categoria": "material", "concepte": "Cordes", "import": "0"}))
        ),
        Err(Error::Validacio { .. })
    ));
    assert!(matches!(
        c.desa_fila(
            "moviments",
            None,
            &v(json!({"data": "2026-01-02", "categoria": "inventada", "concepte": "Cordes", "import": "5"}))
        ),
        Err(Error::Validacio { .. })
    ));
    // Categoria nova i categoria automàtica que no es pot eliminar
    let cat = c.desa_fila("categories_caixa", None, &v(json!({"nom": "Concerts"}))).unwrap();
    let codi = format!("c{cat}");
    c.desa_fila(
        "moviments",
        None,
        &v(json!({"data": "2026-01-02", "categoria": codi, "concepte": "Cadires", "import": "50"})),
    )
    .unwrap();
    assert!(matches!(c.elimina_fila("categories_caixa", cat), Err(Error::Validacio { .. })));
    assert!(matches!(c.elimina_fila("categories_caixa", 1), Err(Error::Validacio { .. })));
    let l = c
        .llista(
            "categories_caixa",
            &FiltreLlista {
                totes: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(l
        .files
        .iter()
        .any(|f| f["_nom"] == json!("Concerts") && f["_moviments"] == json!(1)));
}

#[test]
fn quotes_i_remesa() {
    let mut c = nou();
    creditor(&mut c);
    c.desa_fila(
        "tarifes",
        None,
        &v(json!({"nom": "Quota anual", "tipus": "quota_soci", "periodicitat": "anual", "import": "40"})),
    )
    .unwrap();
    let (a, b) = (persona(&mut c, "Anna", "1970-01-01"), persona(&mut c, "Bernat", "1971-01-01"));
    soci(&mut c, a);
    soci(&mut c, b);
    c.desa_fila(
        "mandats",
        None,
        &v(json!({"persona_id": a, "iban": "ES9121000418450200051332", "data_signatura": "2025-05-05"})),
    )
    .unwrap();

    let any = c.any_exercici();
    let op = c.opcions_generacio(None, None).unwrap();
    assert_eq!(op.periodes_quotes.len(), 1);
    let d = DemandaRebuts {
        tipus: "socis".into(),
        any: Some(any),
        curs: None,
        periode: "A".into(),
        activitat: None,
    };
    let p = c.previsualitza_rebuts(&d).unwrap();
    assert_eq!((p.nous, p.total_nous, p.sense_mandat), (2, 80.0, 1));
    let (n, total, _) = c.genera_rebuts(&d, &format!("{any}-02-01")).unwrap();
    assert_eq!((n, total), (2, 80.0));
    // No es repeteixen
    assert_eq!(c.genera_rebuts(&d, &format!("{any}-02-01")).unwrap().0, 0);
    assert_eq!(
        c.previsualitza_rebuts(&d)
            .unwrap()
            .rebuts
            .iter()
            .filter(|r| r.existeix.is_some())
            .count(),
        2
    );

    // Remesa: només el domiciliat
    let e = c.remeses().unwrap();
    assert!(e.creditor);
    assert_eq!(e.pendents.len(), 1);
    assert!(e.pendents[0].primer);
    assert!(c.crea_remesa(&[e.pendents[0].id], "2000-01-01", None).is_err());
    let dema = (chrono::Local::now().date_naive() + chrono::Duration::days(5)).to_string();
    let (rid, _) = c.crea_remesa(&[e.pendents[0].id], &dema, Some("Quotes")).unwrap();
    let (nom, xml) = c.xml_remesa(rid).unwrap();
    assert!(nom.starts_with("REM-") && nom.ends_with(".xml"));
    assert!(
        xml.contains("<SeqTp>FRST</SeqTp>") && xml.contains("<InstdAmt Ccy=\"EUR\">40.00</InstdAmt>"),
        "{xml}"
    );
    assert!(xml.contains("<BIC>CAIXESBBXXX</BIC>") && xml.contains("<Nm>Prova, Anna</Nm>"));
    assert!(xml.contains("urn:iso:std:iso:20022:tech:xsd:pain.008.001.02"));
    c.accio_remesa(rid, "cobrada", None).unwrap();
    let r = &c.remesa(rid).unwrap();
    assert_eq!(r.remesa.estat, "cobrada");
    // El mandat ja s'ha fet servir: el pròxim és RCUR
    assert!(!r.rebuts[0].primer);

    // La remesa cobrada entra al banc d'una vegada
    let l = c.llibre_caixa(Some(dema[..4].parse().unwrap()), Some("banc")).unwrap();
    assert!(l.moviments.iter().any(|m| m.enllac.0 == "remesa" && m.import == 40.0));
    // Rebut retornat i rebut en efectiu pagat
    let id = r.rebuts[0].id;
    assert!(matches!(c.elimina_fila("rebuts", id), Err(Error::Validacio { .. })));
    c.accio_rebut(id, "retornat", None, None).unwrap();
    assert_eq!(c.fila("rebuts", id).unwrap()["estat"], json!("retornat"));
    let efectiu = c
        .llista(
            "rebuts",
            &FiltreLlista {
                filtre: Some("efectiu".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(efectiu.total, 1);
    let eid = efectiu.files[0]["id"].as_i64().unwrap();
    c.accio_rebut(eid, "pagat", Some("efectiu"), Some(&format!("{any}-03-03"))).unwrap();

    let doc = c.rebuts_doc(Some(eid), None).unwrap();
    assert_eq!(doc.rebuts[0].linies.len(), 1);
    assert_eq!(doc.capcalera.entitat, "Societat Musical de Prova");

    let res = c.resum_economia().unwrap();
    assert_eq!(res.per_cobrar.0, 1);
    assert_eq!(res.retornats, 1);

    // Llibre de caixa: el rebut en efectiu (a la caixa) i la remesa cobrada (al banc)
    let l = c.llibre_caixa(Some(any), None).unwrap();
    assert!(l.moviments.iter().any(|m| m.enllac.0 == "rebuts" && m.compte == "caixa"));
}

#[test]
fn escola_amb_descomptes() {
    let mut c = nou();
    creditor(&mut c);
    let curs = c
        .desa_fila(
            "cursos",
            None,
            &v(json!({"nom": "2026/2027", "data_inici": "2026-09-01", "data_fi": "2027-06-30", "actual": 1})),
        )
        .unwrap();
    let assig = c.desa_fila("assignatures", None, &v(json!({"nom": "Piano"}))).unwrap();
    let grup = c
        .desa_fila("grups", None, &v(json!({"curs_id": curs, "assignatura_id": assig, "nom": "A"})))
        .unwrap();
    c.desa_fila(
        "tarifes",
        None,
        &v(json!({"nom": "Piano", "tipus": "classe", "periodicitat": "mensual", "assignatura_id": assig, "import": "50"})),
    )
    .unwrap();
    c.desa_fila(
        "tarifes",
        None,
        &v(json!({"nom": "Matrícula", "tipus": "matricula", "periodicitat": "unica", "import": "20"})),
    )
    .unwrap();
    // Dos germans menors amb la mare (sòcia): un rebut per a la mare
    let mare = persona(&mut c, "Mare", "1980-01-01");
    soci(&mut c, mare);
    for nom in ["Pau", "Laia"] {
        let pid = persona(&mut c, nom, "2015-01-01");
        let al = c.desa_fila("alumnes", None, &v(json!({"persona_id": pid}))).unwrap();
        c.desa_fila("tutories", None, &v(json!({"alumne_id": al, "tutor_id": mare})))
            .unwrap();
        let m = c
            .desa_fila("matricules", None, &v(json!({"alumne_id": al, "curs_id": curs})))
            .unwrap();
        c.desa_fila("matricula_grups", None, &v(json!({"matricula_id": m, "grup_id": grup})))
            .unwrap();
    }
    // Un alumne menor sense ningú que pague
    let sol = persona(&mut c, "Sol", "2016-01-01");
    let al = c.desa_fila("alumnes", None, &v(json!({"persona_id": sol}))).unwrap();
    let m = c
        .desa_fila("matricules", None, &v(json!({"alumne_id": al, "curs_id": curs})))
        .unwrap();
    c.desa_fila("matricula_grups", None, &v(json!({"matricula_id": m, "grup_id": grup})))
        .unwrap();

    let op = c.opcions_generacio(None, Some(curs)).unwrap();
    assert!(op.periodes_escola.iter().any(|p| p.0 == "M2026-09"));
    let p = c
        .previsualitza_rebuts(&DemandaRebuts {
            tipus: "escola".into(),
            any: None,
            curs: Some(curs),
            periode: "M2026-09".into(),
            activitat: None,
        })
        .unwrap();
    assert_eq!(p.rebuts.len(), 1);
    assert_eq!(p.sense_pagador, vec!["Sol Prova".to_string()]);
    // 50 − 10 % (soci) + 50 − 15 % (soci + germans) = 45 + 42,50
    assert_eq!(p.rebuts[0].total, 87.5);
    assert_eq!(p.rebuts[0].linies.len(), 4);
    let p = c
        .previsualitza_rebuts(&DemandaRebuts {
            tipus: "escola".into(),
            any: None,
            curs: Some(curs),
            periode: "MAT".into(),
            activitat: None,
        })
        .unwrap();
    assert_eq!(p.rebuts[0].total, 40.0);
}

#[test]
fn loteria() {
    let mut c = nou();
    let lo = c
        .desa_fila("loteries", None, &v(json!({"nom": "Nadal", "numeros": "12345", "preu": "5", "juga": "4", "participacions_talonari": 50, "talonaris": 4, "decims": 10, "preu_decim": "20"})))
        .unwrap();
    assert!(matches!(
        c.desa_fila(
            "loteries",
            None,
            &v(json!({"nom": "x", "numeros": "1", "preu": "4", "juga": "5", "participacions_talonari": 50}))
        ),
        Err(Error::Validacio { .. })
    ));
    let p = persona(&mut c, "Rosa", "1970-01-01");
    let (m, _) = c.entrega_loteria(lo, Some(p), 50, None).unwrap();
    assert!(m.contains("0001"), "{m}");
    // Una entrega feta per error es pot desfer (i els números tornen a quedar lliures)
    let (_, per_error) = c.entrega_loteria(lo, None, 5, None).unwrap();
    c.desfes_entrega(per_error).unwrap();
    // El següent lliure i el solapament
    c.entrega_loteria(lo, None, 10, None).unwrap();
    let err = c.entrega_loteria(lo, None, 10, Some(45)).unwrap_err();
    assert!(err.to_string().contains("Prova, Rosa"), "{err}");
    // Fora dels que s'han fet
    assert!(c.entrega_loteria(lo, None, 10, Some(195)).is_err());

    let r = c.resum_loteria(lo).unwrap();
    assert_eq!((r.fets, r.repartits, r.oberts, r.seguent), (Some(200), 60, 2, Some(61)));
    // Liquidar: torna 10 i paga 200 € en efectiu
    let e = r.entregues[0].id;
    let efectiu = c.llista("formes_pagament", &FiltreLlista::default()).unwrap().files[0]["id"]
        .as_i64()
        .unwrap();
    let mut f = c.fila("loteria_entregues", e).unwrap();
    f.insert("tornades".into(), json!(10));
    f.insert("import_pagat".into(), json!("200"));
    assert!(matches!(
        c.desa_fila("loteria_entregues", Some(e), &f),
        Err(Error::Validacio { .. })
    ));
    f.insert("forma_pagament_id".into(), json!(efectiu));
    c.desa_fila("loteria_entregues", Some(e), &f).unwrap();
    let r = c.resum_loteria(lo).unwrap();
    assert_eq!((r.venuts, r.hauriem, r.cobrat, r.caixa), (40, 200.0, 200.0, 200.0));
    assert!(r.amb_decims);
    assert_eq!(r.a_pagar, 200.0);
    assert_eq!(
        r.entregues[0].talonaris.as_deref(),
        Some(c.tf("loteria.p_talonari", &["1"]).as_str())
    );
    let l = c
        .llista(
            "loteria_entregues",
            &FiltreLlista {
                pare: Some(("loteria_id".into(), lo)),
                totes: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(l.files.iter().any(|f| f["persona_id_nom"] == json!(c.t("loteria.caixa"))));
    assert!(l.files.iter().any(|f| f["_avis"] == json!(c.t("loteria.avis_sense_liquidar"))));

    let ps = c.participacions(Some(lo), None, Some(2)).unwrap();
    assert_eq!(ps.paperets.len(), 50);
    assert_eq!(ps.paperets[0].numero, "0051");
    assert_eq!(c.participacions(None, Some(e), None).unwrap().paperets.len(), 50);

    // Caixa: la venda en efectiu entra a la caixa
    let any = chrono::Datelike::year(&chrono::Local::now().date_naive());
    c.desa_saldos_caixa(any, Some("1.000,5".replace('.', "").as_str()), Some("20"))
        .unwrap();
    let l = c.llibre_caixa(Some(any), Some("caixa")).unwrap();
    assert_eq!(l.saldo_inicial, 20.0);
    assert_eq!(l.saldo_final, 220.0);
    let (nom, csv) = c.csv_caixa(Some(any), None).unwrap();
    assert!(nom.ends_with(".csv") && csv.starts_with('\u{feff}') && csv.contains("200,00"));
    assert!(iban_valid("ES9121000418450200051332"));
}

#[test]
fn rebuts_activitat_i_federades() {
    let mut c = nou();
    let adult = persona(&mut c, "Adulta", "1980-01-01");
    let altra = persona(&mut c, "Rep", "1975-01-01");
    let act = c
        .desa_fila(
            "activitats",
            None,
            &v(json!({"nom": "Sopar", "data": "2026-12-30", "preu": 25, "places": 40})),
        )
        .unwrap();
    let ins = c
        .desa_fila(
            "activitat_inscripcions",
            None,
            &v(json!({"activitat_id": act, "persona_id": adult, "places": 2})),
        )
        .unwrap();
    // L'import es calcula amb el preu i les places
    assert_eq!(c.fila("activitat_inscripcions", ins).unwrap()["import"], json!(50.0));
    let op = c.opcions_generacio(None, None).unwrap();
    assert!(op.activitats.unwrap().iter().any(|a| a.id == act));
    let d = DemandaRebuts {
        tipus: "activitat".into(),
        any: None,
        curs: None,
        periode: String::new(),
        activitat: Some(act),
    };
    let p = c.previsualitza_rebuts(&d).unwrap();
    assert_eq!((p.nous, p.total_nous), (1, 50.0));
    assert!(
        p.rebuts[0].linies[0].concepte.contains("2 places"),
        "{}",
        p.rebuts[0].linies[0].concepte
    );
    let (n, _, _) = c.genera_rebuts(&d, "2026-12-01").unwrap();
    assert_eq!(n, 1);
    // La inscripció apunta al seu rebut, i ja no se'n fa un altre
    assert!(c.fila("activitat_inscripcions", ins).unwrap()["rebut_id"].is_i64());
    assert_eq!(c.previsualitza_rebuts(&d).unwrap().nous, 0);

    // Federades (el mòdul no ve actiu en una societat musical): a nom de qui la representa; la que no en té ix a «sense pagador»
    compas_core::db::desa_config(c.conn(), "moduls_desactivats", Some("")).unwrap();
    c.desa_fila(
        "entitats_federades",
        None,
        &v(json!({"nom": "Falla A", "quota": 120, "persona_id": altra, "numero": "3"})),
    )
    .unwrap();
    c.desa_fila("entitats_federades", None, &v(json!({"nom": "Falla B", "quota": 120})))
        .unwrap();
    let d = DemandaRebuts {
        tipus: "federades".into(),
        any: Some(2026),
        curs: None,
        periode: String::new(),
        activitat: None,
    };
    let p = c.previsualitza_rebuts(&d).unwrap();
    assert_eq!((p.nous, p.total_nous), (1, 120.0));
    assert_eq!(p.sense_pagador, vec!["Falla B".to_string()]);
    assert_eq!(p.rebuts[0].persona_id, altra);
}
