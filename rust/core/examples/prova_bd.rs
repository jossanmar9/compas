// Eina per a rust/proves/compatibilitat.py: obri una base de dades i hi fa coses amb el nucli de Rust.
//   prova_bd llig <bd> <usuari> <contrasenya>   → entra, compta i crea una persona i un soci
//   prova_bd nova <bd>                          → configura una entitat nova (admin / contrasenya-rust) amb un usuari «secre»
//   prova_bd escola <bd> <usuari> <contrasenya> → notes, alta d'un alumne i pas de curs
//   prova_bd economia <bd> <usuari> <contrasenya> <xml> → dades bancàries, remesa (XML a <xml>), resum de loteria i llibre de caixa
//   prova_bd totes <bd> <usuari> <contrasenya> <fitxer> → llig totes les entitats, fa una obra amb agrupacions i un document amb fitxer
//   prova_bd xifra <origen> <desti> <contrasenya>   → xifra com les còpies externes
//   prova_bd desxifra <origen> <desti> <contrasenya>
// Escriu el resultat en JSON.
// SPDX-License-Identifier: AGPL-3.0-or-later
use compas_core::persones::{FiltrePersones, Persona};
use compas_core::socis::{FiltreSocis, Soci};
use compas_core::{Compas, ConfiguracioInicial};
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "xifra" || a[1] == "desxifra" {
        use compas_core::xifrat;
        let (o, d) = (Path::new(&a[2]), Path::new(&a[3]));
        let ok = if a[1] == "xifra" {
            let sal = xifrat::sal_nova();
            let clau = xifrat::deriva_clau(&a[4], &sal, xifrat::OPS_INTERACTIVE, xifrat::MEM_INTERACTIVE).unwrap();
            xifrat::xifra_fitxer(o, d, &clau, &sal).is_ok()
        } else {
            xifrat::desxifra_fitxer(o, d, &a[4]).unwrap()
        };
        println!("{}", serde_json::json!({ "ok": ok }));
        return;
    }
    let mut c = Compas::obri(Path::new(&a[2])).expect("obrir la base de dades");
    let r = match a[1].as_str() {
        "llig" => {
            c.entra(&a[3], &a[4]).expect("entrar");
            let persones = c
                .persones(&FiltrePersones {
                    filtre: Some("tots".into()),
                    ..Default::default()
                })
                .unwrap()
                .total;
            let socis = c
                .socis(&FiltreSocis {
                    estat: Some("tots".into()),
                    ..Default::default()
                })
                .unwrap()
                .total;
            let seguent = c.seguent_numero_soci().unwrap();
            let id = c
                .desa_persona(&Persona {
                    nom: Some("Rust".into()),
                    cognoms: Some("Prova Compatible".into()),
                    data_naixement: Some("1995-04-05".into()),
                    document: Some("00000000T".into()),
                    telefon: Some("600111222".into()),
                    ..Default::default()
                })
                .unwrap();
            let soci = c
                .desa_soci(&Soci {
                    persona_id: Some(id),
                    ..Default::default()
                })
                .unwrap();
            let numero = c.soci(soci).unwrap().soci.numero;
            serde_json::json!({ "persones": persones, "socis": socis, "seguent": seguent, "persona": id, "numero": numero })
        }
        "nova" => {
            let codi = c
                .configura(&ConfiguracioInicial {
                    entitat: "Entitat feta amb Rust".into(),
                    tipus_entitat: "falla".into(),
                    idioma: "ca".into(),
                    usuari: "admin".into(),
                    contrasenya: "contrasenya-rust".into(),
                    contrasenya2: "contrasenya-rust".into(),
                    accepta_avis: true,
                })
                .unwrap();
            let id = c
                .desa_persona(&Persona {
                    nom: Some("Pepa".into()),
                    cognoms: Some("Feta en Rust".into()),
                    data_naixement: Some("2001-01-01".into()),
                    ..Default::default()
                })
                .unwrap();
            c.desa_soci(&Soci {
                persona_id: Some(id),
                ..Default::default()
            })
            .unwrap();
            c.desa_usuari(&compas_core::usuaris::DadesUsuari {
                usuari: "secre".into(),
                rol: "administratiu".into(),
                actiu: true,
                contrasenya: Some("secre-rust-1".into()),
                contrasenya2: Some("secre-rust-1".into()),
                ..Default::default()
            })
            .unwrap();
            serde_json::json!({ "codi": codi })
        }
        "escola" => {
            use compas_core::entitats::FiltreLlista;
            use compas_core::escola::{DadesAlta, DadesPas, DemandaButlleti, Nota};
            c.entra(&a[3], &a[4]).expect("entrar");
            let alumnes = c.llista("alumnes", &FiltreLlista::default()).unwrap().total;
            let grups = c.llista("grups", &FiltreLlista::default()).unwrap().total;
            // Notes del primer grup que tinga alumnes, en el primer període
            let full = c.full_notes(None, None).unwrap();
            let mut nota = serde_json::Value::Null;
            for g in &full.grups {
                let f = c.full_notes(Some(g.id), None).unwrap();
                if let (Some(p), Some(n)) = (f.periode, f.notes.first()) {
                    c.desa_notes(
                        g.id,
                        p,
                        &[Nota {
                            alumne_id: n.alumne_id,
                            alumne: String::new(),
                            nota: Some("Excel·lent (Rust)".into()),
                            observacions: Some("Posada amb Rust".into()),
                        }],
                    )
                    .unwrap();
                    nota = serde_json::json!({ "grup": g.id, "periode": p });
                    break;
                }
            }
            let grup = nota["grup"].as_i64();
            let alta = c
                .alta_alumne(&DadesAlta {
                    alumne: Persona {
                        nom: Some("Alumna".into()),
                        cognoms: Some("Feta en Rust".into()),
                        data_naixement: Some("2015-05-05".into()),
                        ..Default::default()
                    },
                    nia: Some("987654".into()),
                    tutor_mode: "nova".into(),
                    tutor: Persona {
                        nom: Some("Mare".into()),
                        cognoms: Some("Feta en Rust".into()),
                        data_naixement: Some("1980-05-05".into()),
                        document: Some("11111111H".into()),
                        telefon: Some("600111222".into()),
                        ..Default::default()
                    },
                    relacio: Some("mare".into()),
                    grups: grup.into_iter().collect(),
                    ..Default::default()
                })
                .unwrap();
            let curs = c.curs_actual().unwrap().unwrap();
            let b = c
                .butlletins(&DemandaButlleti {
                    curs,
                    periode: None,
                    ambit: "tots".into(),
                    grup: None,
                    alumne: None,
                    peu: None,
                })
                .unwrap();
            let p = c.prepara_pas_curs(curs).unwrap();
            let pas = c
                .passa_curs(
                    curs,
                    &DadesPas {
                        nom: p.nom.clone(),
                        data_inici: p.data_inici,
                        data_fi: p.data_fi,
                        periodes: true,
                        grups: true,
                        professors: true,
                        horaris: true,
                        matricules: true,
                        actual: false,
                        tanca: false,
                    },
                )
                .unwrap();
            serde_json::json!({
                "alumnes": alumnes, "grups": grups, "nota": nota, "alumne": alta.alumne_id,
                "butlletins": b.butlletins.len(), "curs_nou": p.nom, "curs_nou_id": pas.curs_id, "curs": curs
            })
        }
        "economia" => {
            use compas_core::entitats::FiltreLlista;
            c.entra(&a[3], &a[4]).expect("entrar");
            let mut cfg = std::collections::BTreeMap::new();
            cfg.insert("sepa_nif".to_string(), "G12345678".to_string());
            cfg.insert("sepa_iban".to_string(), "ES9121000418450200051332".to_string());
            cfg.insert("sepa_bic".to_string(), "CAIXESBBXXX".to_string());
            c.desa_config_economia(&cfg).unwrap();
            let pendents: Vec<i64> = c.remeses().unwrap().pendents.iter().map(|r| r.id).collect();
            let data = (chrono::Local::now().date_naive() + chrono::Duration::days(5)).to_string();
            let (remesa, _) = c.crea_remesa(&pendents, &data, Some("Feta amb Rust")).unwrap();
            let (_, xml) = c.xml_remesa(remesa).unwrap();
            std::fs::write(&a[5], xml).unwrap();
            let lo = c.llista("loteries", &FiltreLlista::default()).unwrap().files[0]["id"]
                .as_i64()
                .unwrap();
            let r = c.resum_loteria(lo).unwrap();
            let any = chrono::Datelike::year(&chrono::Local::now().date_naive());
            let l = c.llibre_caixa(Some(any), None).unwrap();
            let e = c.resum_economia().unwrap();
            use compas_core::economia::euros;
            serde_json::json!({
                "remesa": remesa, "rebuts_remesa": pendents.len(), "loteria": lo,
                "lot": [euros(r.hauriem), euros(r.cobrat), euros(r.a_pagar), euros(r.benefici), euros(r.tindre)],
                "any": any, "caixa": [euros(l.ingressos), euros(l.despeses), euros(l.saldo_final)], "moviments": l.moviments.len(),
                "per_cobrar": euros(e.per_cobrar.1)
            })
        }
        "totes" => {
            use compas_core::entitats::{entitats, FiltreLlista};
            c.entra(&a[3], &a[4]).expect("entrar");
            let mut comptes = serde_json::Map::new();
            for e in entitats() {
                c.esquema(e.nom).unwrap_or_else(|x| panic!("{}: {x}", e.nom));
                let l = c
                    .llista(e.nom, &FiltreLlista::default())
                    .unwrap_or_else(|x| panic!("{}: {x}", e.nom));
                if let Some(id) = l.files.first().and_then(|f| f["id"].as_i64()) {
                    c.fila(e.nom, id).unwrap_or_else(|x| panic!("{}: {x}", e.nom));
                }
                comptes.insert(e.nom.into(), l.total.into());
            }
            let ag: Vec<i64> = c
                .llista("agrupacions", &FiltreLlista::default())
                .unwrap()
                .files
                .iter()
                .filter_map(|f| f["id"].as_i64())
                .take(2)
                .collect();
            let obra = c
                .desa_fila(
                    "obres",
                    None,
                    serde_json::json!({"titol": "Obra feta amb Rust", "agrupacions": ag})
                        .as_object()
                        .unwrap(),
                )
                .unwrap();
            let doc = c
                .desa_fila(
                    "documents",
                    None,
                    serde_json::json!({"titol": "Document de Rust", "tipus": "acta"})
                        .as_object()
                        .unwrap(),
                )
                .unwrap();
            c.desa_fitxer_document(doc, std::path::Path::new(&a[5])).unwrap();
            serde_json::json!({"comptes": comptes, "obra": obra, "doc": doc})
        }
        _ => panic!("ordre desconeguda"),
    };
    println!("{r}");
}
