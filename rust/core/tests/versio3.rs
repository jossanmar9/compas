// Proves de la versió 3: fitxers del banc, pressupost, protecció de dades i evolució
// SPDX-License-Identifier: AGPL-3.0-or-later
use compas_core::banc::{MarcaDevolucio, NouMovimentBanc};
use compas_core::economia::DemandaRebuts;
use compas_core::entitats::Valors;
use compas_core::persones::Persona;
use compas_core::pressupost::ImportPressupost;
use compas_core::socis::Soci;
use compas_core::{Compas, ConfiguracioInicial};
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

fn persona(c: &mut Compas, nom: &str) -> i64 {
    c.desa_persona(&Persona {
        nom: Some(nom.into()),
        cognoms: Some("Prova".into()),
        data_naixement: Some("1970-01-01".into()),
        email: Some(format!("{}@exemple.org", nom.to_lowercase())),
        telefon: Some("600000000".into()),
        ..Default::default()
    })
    .unwrap()
}

/// Dos socis domiciliats, una remesa cobrada; torna (compas, id de la remesa, ids dels rebuts, data de cobrament)
fn amb_remesa() -> (Compas, i64, Vec<i64>, String) {
    let mut c = nou();
    let mut m = BTreeMap::new();
    m.insert("sepa_nif".to_string(), "G12345678".to_string());
    m.insert("sepa_iban".to_string(), "ES91 2100 0418 4502 0005 1332".to_string());
    m.insert("sepa_bic".to_string(), "caixesbbxxx".to_string());
    c.desa_config_economia(&m).unwrap();
    c.desa_fila(
        "tarifes",
        None,
        &v(json!({"nom": "Quota anual", "tipus": "quota_soci", "periodicitat": "anual", "import": "40"})),
    )
    .unwrap();
    for (nom, iban) in [("Anna", "ES9121000418450200051332"), ("Bernat", "ES7921000813610123456789")] {
        let p = persona(&mut c, nom);
        c.desa_soci(&Soci {
            persona_id: Some(p),
            data_alta: Some("2020-01-01".into()),
            ..Default::default()
        })
        .unwrap();
        c.desa_fila(
            "mandats",
            None,
            &v(json!({"persona_id": p, "iban": iban, "data_signatura": "2025-05-05"})),
        )
        .unwrap();
    }
    let any = c.any_exercici();
    let d = DemandaRebuts {
        tipus: "socis".into(),
        any: Some(any),
        curs: None,
        periode: "A".into(),
        activitat: None,
    };
    c.genera_rebuts(&d, &format!("{any}-02-01")).unwrap();
    let pendents: Vec<i64> = c.remeses().unwrap().pendents.iter().map(|r| r.id).collect();
    assert_eq!(pendents.len(), 2);
    let dema = (chrono::Local::now().date_naive() + chrono::Duration::days(3)).to_string();
    let (rid, _) = c.crea_remesa(&pendents, &dema, None).unwrap();
    c.accio_remesa(rid, "cobrada", None).unwrap();
    (c, rid, pendents, dema)
}

#[test]
fn extracte_i_devolucions() {
    let (mut c, rid, rebuts, data) = amb_remesa();
    let (_, xml) = c.xml_remesa(rid).unwrap();
    // La referència que porta cada rebut en la remesa
    let refs: Vec<String> = xml
        .split("<EndToEndId>")
        .skip(1)
        .map(|x| x.split('<').next().unwrap().to_string())
        .collect();
    assert_eq!(refs.len(), 2);
    let d = data.replace('-', "");
    let yymmdd = &d[2..];
    let lin = |x: String| format!("{x:<80}\n");
    let mut n43 = String::new();
    n43 += &lin(format!(
        "11{}{}{}{}{}{}{:014}{}",
        "2100", "0418", "0200051332", yymmdd, yymmdd, "2", 100000, "978"
    ));
    // La remesa sencera (80 €), una devolució (40 €) i una comissió que no és a Compàs
    n43 += &lin(format!(
        "22    0418{yymmdd}{yymmdd}03000{}{:014}{:010}{:<12}{:<16}",
        "2", 8000, 0, "", ""
    ));
    n43 += &lin(format!("23{}{:<38}{:<38}", "01", "ABONO REMESA RECIBOS", ""));
    n43 += &lin(format!(
        "22    0418{yymmdd}{yymmdd}03000{}{:014}{:010}{:<12}{:<16}",
        "1", 4000, 0, "", ""
    ));
    n43 += &lin(format!("23{}{:<38}{:<38}", "01", "DEVOLUCION RECIBO", refs[1]));
    n43 += &lin(format!(
        "22    0418{yymmdd}{yymmdd}17000{}{:014}{:010}{:<12}{:<16}",
        "1", 350, 0, "", ""
    ));
    n43 += &lin(format!("23{}{:<38}{:<38}", "01", "COMISION MANTENIMIENTO", ""));
    n43 += &lin(format!(
        "33{}{}{}{:05}{:014}{:05}{:014}{}{:014}{}",
        "2100", "0418", "0200051332", 2, 4350, 1, 8000, "2", 103650, "978"
    ));

    let f = c.analitza_banc(n43.as_bytes()).unwrap();
    assert_eq!(f.format, "n43");
    assert_eq!(f.linies.len(), 3);
    assert_eq!(f.linies[0].estat, "quadra", "{:?}", f.linies);
    assert_eq!(f.linies[1].estat, "devolucio");
    assert_eq!(f.linies[1].rebut, Some(rebuts[1]));
    assert_eq!(f.linies[2].estat, "falta");
    assert_eq!(f.devolucions.len(), 1);
    assert_eq!(f.devolucions[0].rebut, rebuts[1]);

    // Una referència que s'assembla però no és d'un rebut nostre no compta
    let fals = n43.replace(&refs[1], &format!("R{}-XXXX", rebuts[1]));
    assert!(c.analitza_banc(fals.as_bytes()).unwrap().devolucions.is_empty());

    // Es marca com a retornat i es torna a llegir: la remesa encara quadra pel total
    assert_eq!(
        c.marca_devolucions(&[MarcaDevolucio {
            rebut: rebuts[1],
            motiu: Some("AM04".into()),
            data: Some(data.clone())
        }])
        .unwrap(),
        1
    );
    let r = c.fila("rebuts", rebuts[1]).unwrap();
    assert_eq!(r["estat"], json!("retornat"));
    assert!(r["observacions"].as_str().unwrap().contains("AM04"));
    let f = c.analitza_banc(n43.as_bytes()).unwrap();
    assert_eq!(f.linies[0].estat, "quadra");
    assert_eq!(f.devolucions[0].estat, "retornat");
    // Ja retornat: no es torna a marcar
    assert_eq!(
        c.marca_devolucions(&[MarcaDevolucio {
            rebut: rebuts[1],
            motiu: None,
            data: None
        }])
        .unwrap(),
        0
    );

    // La comissió s'afig al llibre i ja quadra
    c.afig_moviments_banc(&[NouMovimentBanc {
        data: data.clone(),
        concepte: "COMISION MANTENIMIENTO".into(),
        import: -3.5,
        categoria: "altres_moviments".into(),
    }])
    .unwrap();
    let f = c.analitza_banc(n43.as_bytes()).unwrap();
    assert_eq!(f.linies[2].estat, "quadra");
    assert!(f.nomes_compas.is_empty(), "{:?}", f.nomes_compas);
    // Un fitxer que no és del banc
    assert!(c.analitza_banc(b"hola").is_err());
}

#[test]
fn pressupost() {
    let mut c = nou();
    let any = 2026;
    c.desa_fila(
        "moviments",
        None,
        &v(json!({"data": "2026-03-01", "tipus": "despesa", "compte": "banc", "categoria": "altres_moviments", "concepte": "Partitures", "import": "120"})),
    )
    .unwrap();
    let p = c.pressupost(Some(any)).unwrap();
    assert!(p.buit);
    assert_eq!(p.real_despeses, 120.0);
    c.desa_pressupost(
        any,
        &[
            ImportPressupost {
                categoria: "quotes".into(),
                tipus: "ingres".into(),
                import: 3000.0,
            },
            ImportPressupost {
                categoria: "altres_moviments".into(),
                tipus: "despesa".into(),
                import: 500.0,
            },
            ImportPressupost {
                categoria: "loteria".into(),
                tipus: "ingres".into(),
                import: 0.0,
            },
        ],
    )
    .unwrap();
    let p = c.pressupost(Some(any)).unwrap();
    assert!(!p.buit);
    assert_eq!((p.previst_ingressos, p.previst_despeses), (3000.0, 500.0));
    let l = p.despeses.iter().find(|l| l.categoria == "altres_moviments").unwrap();
    assert_eq!((l.previst, l.real), (500.0, 120.0));
    assert!(c
        .desa_pressupost(
            any,
            &[ImportPressupost {
                categoria: "quotes".into(),
                tipus: "ingres".into(),
                import: -1.0
            }]
        )
        .is_err());
    // L'any següent parteix del pressupost d'este
    let prop = c.proposta_pressupost(any + 1).unwrap();
    assert_eq!(prop.len(), 2);
    // Sense pressupost l'any d'abans, del que es va gastar (arredonit)
    let prop = c.proposta_pressupost(any).unwrap();
    assert_eq!(prop.len(), 0);
    let prop = c.proposta_pressupost(2027).unwrap();
    assert!(prop.iter().any(|l| l.categoria == "quotes" && l.import == 3000.0));
    let e = c.evolucio().unwrap();
    assert_eq!(e.anys.len(), e.socis.len());
    assert_eq!(e.anys.len(), e.ingressos.len());
}

#[test]
fn proteccio_de_dades() {
    let (mut c, _, _, _) = amb_remesa();
    let p = persona(&mut c, "Carla");
    let mandat = c
        .desa_fila(
            "mandats",
            None,
            &v(json!({"persona_id": p, "iban": "ES9121000418450200051332", "data_signatura": "2010-05-05"})),
        )
        .unwrap();
    // Exportar les seues dades: un Excel amb la persona i el mandat
    let (nom, x) = c.exporta_persona(p).unwrap();
    assert!(nom.starts_with("dades-") && nom.ends_with(".xlsx"));
    assert_eq!(&x[..2], b"PK");
    // Recent: no és candidata; amb zero anys tampoc (el límit mínim és un any)
    let e = c.estat_rgpd(None).unwrap();
    assert_eq!(e.anys, 6);
    assert!(e.candidats.is_empty());
    // Un soci actiu no es pot anonimitzar
    let soci = c.estat_rgpd(Some(1)).unwrap();
    assert!(soci.candidats.is_empty());
    assert!(c.anonimitza(&[1]).is_err());
    // Carla no té res actiu: es pot anonimitzar
    assert_eq!(c.anonimitza(&[p]).unwrap(), 1);
    let f = c.persona(p).unwrap();
    assert_eq!(f.persona.email, None);
    assert_eq!(f.persona.telefon, None);
    assert_eq!(f.persona.cognoms.as_deref(), Some(format!("#{p}").as_str()));
    let m = c.fila("mandats", mandat).unwrap();
    assert_eq!((m["iban"].clone(), m["estat"].clone()), (json!(""), json!("baixa")));
    assert_eq!(c.estat_rgpd(None).unwrap().anonimitzades, 1);
    // Ja anonimitzada: no es torna a comptar
    assert_eq!(c.anonimitza(&[p]).unwrap(), 0);
    assert!(c.desa_anys_rgpd(0).is_err());
    c.desa_anys_rgpd(8).unwrap();
    assert_eq!(c.estat_rgpd(None).unwrap().anys, 8);
}
