// Proves de la resta de mòduls: agrupacions, repertori, instruments, uniformes, documents, subvencions, activitats i llicències
// SPDX-License-Identifier: AGPL-3.0-or-later
use compas_core::entitats::{FiltreLlista, Valors};
use compas_core::persones::Persona;
use compas_core::{Compas, ConfiguracioInicial, Error};
use serde_json::json;

fn nou(tipus: &str) -> Compas {
    let mut c = Compas::en_memoria().unwrap();
    c.configura(&ConfiguracioInicial {
        entitat: "Prova".into(),
        tipus_entitat: tipus.into(),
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
        data_naixement: Some("1980-01-01".into()),
        ..Default::default()
    })
    .unwrap()
}

fn err(r: compas_core::Result<i64>) -> String {
    match r {
        Err(Error::Validacio { missatge, .. }) => missatge,
        x => panic!("calia un error de validació: {x:?}"),
    }
}

#[test]
fn repertori_i_agrupacions() {
    let mut c = nou("societat_musical");
    // Tipus d'agrupació segons el tipus d'entitat
    let e = c.esquema("agrupacions").unwrap();
    let tipus = &e.camps.iter().find(|x| x.nom == "tipus").unwrap().opcions;
    assert_eq!(tipus.first().unwrap().0, json!("banda"));
    let banda = c
        .desa_fila("agrupacions", None, &v(json!({"nom": "Banda", "tipus": "banda"})))
        .unwrap();
    let cor = c
        .desa_fila("agrupacions", None, &v(json!({"nom": "Cor", "tipus": "coral"})))
        .unwrap();

    // Obra amb agrupacions (taula d'enllaç) i número d'arxiu proposat
    assert_eq!(
        c.esquema("obres")
            .unwrap()
            .camps
            .iter()
            .find(|x| x.nom == "numero_arxiu")
            .unwrap()
            .defecte,
        json!(null)
    );
    let o = c
        .desa_fila(
            "obres",
            None,
            &v(json!({"titol": "Paquito", "numero_arxiu": "ARX-0009", "agrupacions": [banda, cor, 999]})),
        )
        .unwrap();
    let f = c.fila("obres", o).unwrap();
    assert_eq!(f["agrupacions"], json!([banda, cor]));
    assert_eq!(f["agrupacions_nom"], json!("Banda, Cor"));
    assert_eq!(c.seguent_numero_arxiu().unwrap().as_deref(), Some("ARX-0010"));
    c.desa_fila(
        "obres",
        Some(o),
        &v(json!({"titol": "Paquito", "numero_arxiu": "ARX-0009", "agrupacions": [cor]})),
    )
    .unwrap();
    assert_eq!(c.fila("obres", o).unwrap()["agrupacions"], json!([cor]));
    assert!(err(c.desa_fila("obres", None, &v(json!({"titol": "Altra", "numero_arxiu": "ARX-0009"})))).contains("ARX-0009"));
    // Avís d'obra incompleta
    c.desa_fila("obres", None, &v(json!({"titol": "Incompleta", "estat": "incomplet"})))
        .unwrap();
    let l = c
        .llista(
            "obres",
            &FiltreLlista {
                totes: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(l.files.iter().any(|f| f["_avis"] == json!(c.t("rep.avis_incomplet"))));
    // Membres
    let p = persona(&mut c, "Pau");
    c.desa_fila(
        "membres",
        None,
        &v(json!({"persona_id": p, "agrupacio_id": banda, "instrument_veu": "Trompeta"})),
    )
    .unwrap();
    assert_eq!(
        c.llista(
            "membres",
            &FiltreLlista {
                cerca: Some("trompeta".into()),
                ..Default::default()
            }
        )
        .unwrap()
        .total,
        1
    );
}

#[test]
fn instruments_i_uniformes() {
    let mut c = nou("societat_musical");
    let p = persona(&mut c, "Rosa");
    let ins = c
        .desa_fila("instruments", None, &v(json!({"inventari": "I-01", "tipus": "Clarinet"})))
        .unwrap();
    c.desa_fila(
        "cessions",
        None,
        &v(json!({"instrument_id": ins, "persona_id": p, "data_entrega": "2026-01-01"})),
    )
    .unwrap();
    assert!(matches!(
        c.desa_fila(
            "cessions",
            None,
            &v(json!({"instrument_id": ins, "persona_id": p, "data_entrega": "2026-02-01"}))
        ),
        Err(Error::Validacio { .. })
    ));

    let u = c
        .desa_fila("uniformes", None, &v(json!({"nom": "Polo", "talles": "s, m ,L;m"})))
        .unwrap();
    assert_eq!(c.fila("uniformes", u).unwrap()["talles"], json!("S, M, L"));
    assert!(err(c.desa_fila(
        "uniforme_compres",
        None,
        &v(json!({"uniforme_id": u, "quantitat": 5, "data": "2026-01-01"}))
    ))
    .contains("S, M, L"));
    assert!(matches!(
        c.desa_fila(
            "uniforme_compres",
            None,
            &v(json!({"uniforme_id": u, "talla": "XL", "quantitat": 5, "data": "2026-01-01"}))
        ),
        Err(Error::Validacio { .. })
    ));
    c.desa_fila(
        "uniforme_compres",
        None,
        &v(json!({"uniforme_id": u, "talla": " m ", "quantitat": 5, "data": "2026-01-01"})),
    )
    .unwrap();
    c.desa_fila(
        "uniforme_lliuraments",
        None,
        &v(json!({"uniforme_id": u, "persona_id": p, "talla": "M", "quantitat": 2, "tipus": "venda", "data": "2026-01-02"})),
    )
    .unwrap();
    c.desa_fila(
        "uniforme_lliuraments",
        None,
        &v(json!({"uniforme_id": u, "persona_id": p, "talla": "M", "quantitat": 1, "tipus": "prestec", "data": "2026-01-02"})),
    )
    .unwrap();
    // Un retorn en una venda no té sentit
    assert!(matches!(
        c.desa_fila("uniforme_lliuraments", None, &v(json!({"uniforme_id": u, "persona_id": p, "talla": "S", "quantitat": 1, "tipus": "venda", "data": "2026-01-02", "data_retorn": "2027-01-01"}))),
        Err(Error::Validacio { .. })
    ));
    let e = c.existencies_ordenades(u).unwrap();
    assert_eq!(e, vec![("S".into(), 0, 0, 0), ("M".into(), 3, 1, 2), ("L".into(), 0, 0, 0)]);
    // Lliurament sense existències: avís
    c.desa_fila(
        "uniforme_lliuraments",
        None,
        &v(json!({"uniforme_id": u, "persona_id": p, "talla": "L", "quantitat": 1, "tipus": "gratuit", "data": "2026-01-02"})),
    )
    .unwrap();
    let l = c
        .llista(
            "uniforme_lliuraments",
            &FiltreLlista {
                totes: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(l.files.iter().any(|f| f["_avis"] == json!(c.t("unif.avis_negatiu"))));
}

#[test]
fn documents_amb_fitxer() {
    let mut c = nou("associacio_cultural");
    let d = c
        .desa_fila(
            "documents",
            None,
            &v(json!({"titol": "Estatuts", "tipus": "estatuts", "data_caducitat": "2000-01-01"})),
        )
        .unwrap();
    let dir = std::env::temp_dir().join(format!("compas-doc-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("estatuts?.pdf");
    let f = if std::fs::write(&f, b"%PDF-1.4 prova").is_ok() {
        f
    } else {
        dir.join("estatuts.pdf")
    };
    std::fs::write(&f, b"%PDF-1.4 prova").unwrap();
    c.desa_fitxer_document(d, &f).unwrap();
    let (nom, bytes) = c.fitxer_document(d).unwrap();
    assert!(nom.ends_with(".pdf") && !nom.contains('?'));
    assert_eq!(bytes, b"%PDF-1.4 prova");
    let exe = dir.join("virus.exe");
    std::fs::write(&exe, b"x").unwrap();
    assert!(matches!(c.desa_fitxer_document(d, &exe), Err(Error::Validacio { .. })));
    let l = c
        .llista(
            "documents",
            &FiltreLlista {
                filtre: Some("caduquen".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(l.total, 1);
    assert!(l.files[0]["_avis"].as_str().unwrap().contains("2000"));
    assert_eq!(
        c.llista(
            "documents",
            &FiltreLlista {
                filtre: Some("sense_fitxer".into()),
                ..Default::default()
            }
        )
        .unwrap()
        .total,
        0
    );
    c.elimina_fila("documents", d).unwrap();
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn subvencions_activitats_i_llicencies() {
    let mut c = nou("falla");
    // Requisits marcats i organisme
    let r1 = c.desa_fila("requisits_justificacio", None, &v(json!({"nom": "Memòria"}))).unwrap();
    let r2 = c.desa_fila("requisits_justificacio", None, &v(json!({"nom": "Factures"}))).unwrap();
    let org = c
        .desa_fila("organismes", None, &v(json!({"nom": "Ajuntament", "requisits": [r1, r2]})))
        .unwrap();
    let s = c
        .desa_fila(
            "subvencions",
            None,
            &v(json!({"nom": "Cultura", "organisme_id": org, "estat": "concedida", "import_concedit": "1000", "requisits": [r1]})),
        )
        .unwrap();
    assert!(matches!(c.elimina_fila("requisits_justificacio", r1), Err(Error::Validacio { .. })));
    assert!(matches!(c.elimina_fila("organismes", org), Err(Error::Validacio { .. })));
    assert_eq!(
        c.llista(
            "subvencions",
            &FiltreLlista {
                filtre: Some("per_cobrar".into()),
                ..Default::default()
            }
        )
        .unwrap()
        .suma,
        Some(1000.0)
    );
    // Despesa imputada: no més del que val
    let m = c
        .desa_fila(
            "moviments",
            None,
            &v(json!({"data": "2026-01-01", "categoria": "material", "concepte": "Cadires", "import": "300"})),
        )
        .unwrap();
    let dsp = c
        .desa_fila("subvencio_despeses", None, &v(json!({"subvencio_id": s, "moviment_id": m})))
        .unwrap();
    assert_eq!(c.fila("subvencio_despeses", dsp).unwrap()["import"], json!(300.0));
    assert!(matches!(
        c.desa_fila(
            "subvencio_despeses",
            None,
            &v(json!({"subvencio_id": s, "moviment_id": m, "import": "10"}))
        ),
        Err(Error::Validacio { .. })
    ));
    // El moviment imputat no pot baixar de 300
    assert!(matches!(
        c.desa_fila(
            "moviments",
            Some(m),
            &v(json!({"data": "2026-01-01", "categoria": "material", "concepte": "Cadires", "import": "100"}))
        ),
        Err(Error::Validacio { .. })
    ));

    // Activitat amb places
    let p1 = persona(&mut c, "Anna");
    let p2 = persona(&mut c, "Berta");
    let a = c
        .desa_fila(
            "activitats",
            None,
            &v(json!({"nom": "Paella", "data": "2099-03-15", "places": 3, "preu": "12,5"})),
        )
        .unwrap();
    let i1 = c
        .desa_fila(
            "activitat_inscripcions",
            None,
            &v(json!({"activitat_id": a, "persona_id": p1, "places": 2})),
        )
        .unwrap();
    assert_eq!(c.fila("activitat_inscripcions", i1).unwrap()["import"], json!(25.0));
    assert!(matches!(
        c.desa_fila(
            "activitat_inscripcions",
            None,
            &v(json!({"activitat_id": a, "persona_id": p1, "places": 1}))
        ),
        Err(Error::Validacio { .. })
    ));
    assert!(err(c.desa_fila(
        "activitat_inscripcions",
        None,
        &v(json!({"activitat_id": a, "persona_id": p2, "places": 2}))
    ))
    .contains('1'));
    c.desa_fila(
        "activitat_inscripcions",
        None,
        &v(json!({"activitat_id": a, "persona_id": p2, "places": 1})),
    )
    .unwrap();
    let l = c
        .llista(
            "activitats",
            &FiltreLlista {
                filtre: Some("properes".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(l.files[0]["_avis"], json!(c.t("act.avis_completa")));

    // Llicència: temporada actual per defecte i filtre per l'exercici
    let e = c.esquema("llicencies").unwrap();
    let temporada = e.camps.iter().find(|x| x.nom == "temporada").unwrap().defecte.clone();
    c.desa_fila(
        "llicencies",
        None,
        &v(json!({"persona_id": p1, "federacio": "FSMCV", "temporada": temporada, "revisio_medica": "2001-01-01", "estat": "actiu"})),
    )
    .unwrap();
    assert_eq!(
        c.llista(
            "llicencies",
            &FiltreLlista {
                filtre: Some("temporada_actual".into()),
                ..Default::default()
            }
        )
        .unwrap()
        .total,
        1
    );
    let l = c
        .llista(
            "llicencies",
            &FiltreLlista {
                filtre: Some("llic_caduquen".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert!(l.files[0]["_avis"].as_str().unwrap().contains("2001"));
    assert_eq!(
        c.esquema("llicencies")
            .unwrap()
            .camps
            .iter()
            .find(|x| x.nom == "federacio")
            .unwrap()
            .suggeriments,
        vec!["FSMCV".to_string()]
    );

    // Càrrecs de festa: els habituals de les falles com a suggeriment
    let sug = c
        .esquema("carrecs_festa")
        .unwrap()
        .camps
        .iter()
        .find(|x| x.nom == "carrec")
        .unwrap()
        .suggeriments
        .clone();
    assert!(sug.iter().any(|x| x == "Fallera Major"), "{sug:?}");
    // Comunicats: només de lectura
    assert!(c.desa_fila("comunicats", None, &v(json!({"assumpte": "x"}))).is_err());
}

#[test]
fn altra_associacio_amb_noms_neutres_i_apartats_basics() {
    let c = nou("altra_associacio");
    assert_eq!(c.tipus_entitat(), "altra_associacio");
    // Els noms neutres (com una associació cultural), no els de la societat musical
    assert_eq!(c.t("menu.instruments"), "Material");
    let moduls = c.moduls().unwrap();
    let actiu = |m: &str| moduls.iter().find(|x| x.clau == m).map(|x| x.actiu);
    assert_eq!(actiu("escola"), Some(false));
    assert_eq!(actiu("loteria"), Some(false));
    assert_eq!(actiu("activitats"), Some(true));
}
