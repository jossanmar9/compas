// Proves de l'escola: entitats genèriques, notes, horari, butlletins, alta d'alumnes i pas de curs
// SPDX-License-Identifier: AGPL-3.0-or-later
use compas_core::entitats::{FiltreLlista, Valors};
use compas_core::escola::{DadesAlta, DadesPas, DemandaButlleti, Nota};
use compas_core::persones::Persona;
use compas_core::{Compas, ConfiguracioInicial, Error};
use serde_json::json;

fn nou() -> Compas {
    let mut c = Compas::en_memoria().unwrap();
    c.configura(&ConfiguracioInicial {
        entitat: "Prova".into(),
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

/// Curs actual amb dos períodes, una assignatura, un professor i un grup amb horari
fn escola(c: &mut Compas) -> (i64, i64, i64, i64) {
    let curs = c
        .desa_fila(
            "cursos",
            None,
            &v(json!({"nom": "2026/2027", "data_inici": "2026-09-01", "data_fi": "2027-06-30", "actual": "1"})),
        )
        .unwrap();
    let p1 = c
        .desa_fila("periodes", None, &v(json!({"curs_id": curs, "nom": "1r trimestre", "ordre": 1})))
        .unwrap();
    c.desa_fila("periodes", None, &v(json!({"curs_id": curs, "nom": "2n trimestre", "ordre": 2})))
        .unwrap();
    let assig = c
        .desa_fila(
            "assignatures",
            None,
            &v(json!({"nom": "Llenguatge musical", "tipus": "llenguatge"})),
        )
        .unwrap();
    let pp = persona(c, "Rosa", "1980-05-05");
    let prof = c.desa_fila("professors", None, &v(json!({"persona_id": pp}))).unwrap();
    let aula = c.desa_fila("aules", None, &v(json!({"nom": "Aula 1", "capacitat": "12"}))).unwrap();
    let grup = c
        .desa_fila(
            "grups",
            None,
            &v(json!({"curs_id": curs, "assignatura_id": assig, "nom": "1r A", "professor_id": prof, "aula_id": aula})),
        )
        .unwrap();
    c.desa_fila(
        "horaris",
        None,
        &v(json!({"grup_id": grup, "dia": "1", "hora_inici": "17:00", "hora_fi": "18:00"})),
    )
    .unwrap();
    (curs, p1, grup, prof)
}

#[test]
fn entitats_i_validacions() {
    let mut c = nou();
    let (curs, _, grup, _) = escola(&mut c);
    // Esquema amb opcions i valors per defecte
    let e = c.esquema("grups").unwrap();
    assert_eq!(e.camps.iter().find(|x| x.nom == "curs_id").unwrap().defecte, json!(curs));
    assert!(c.esquema("res").is_err());

    // Hores al revés
    let err = c.desa_fila(
        "horaris",
        None,
        &v(json!({"grup_id": grup, "dia": "2", "hora_inici": "19:00", "hora_fi": "18:00"})),
    );
    assert!(matches!(err, Err(Error::Validacio { .. })));
    // Obligatori
    assert!(
        matches!(c.desa_fila("assignatures", None, &v(json!({"nom": " "}))), Err(Error::Validacio { camp: Some(ref k), .. }) if k == "nom")
    );
    // Nom de curs repetit
    assert!(matches!(
        c.desa_fila("cursos", None, &v(json!({"nom": "2026/2027"}))),
        Err(Error::Validacio { .. })
    ));
    // Referència que no existeix
    assert!(matches!(
        c.desa_fila("grups", None, &v(json!({"curs_id": 999, "assignatura_id": 1, "nom": "x"}))),
        Err(Error::Validacio { .. })
    ));

    // Un sol curs actual
    let c2 = c
        .desa_fila("cursos", None, &v(json!({"nom": "2027/2028", "actual": true})))
        .unwrap();
    assert_eq!(c.curs_actual().unwrap(), Some(c2));
    assert_eq!(c.fila("cursos", curs).unwrap()["actual"], json!(0));

    // NIA
    let pa = persona(&mut c, "Pau", "2015-03-03");
    assert!(matches!(
        c.desa_fila("alumnes", None, &v(json!({"persona_id": pa, "nia": "12345"}))),
        Err(Error::Validacio { .. })
    ));
    let al = c
        .desa_fila("alumnes", None, &v(json!({"persona_id": pa, "nia": "123456"})))
        .unwrap();
    let pb = persona(&mut c, "Berta", "2014-03-03");
    let err = c
        .desa_fila("alumnes", None, &v(json!({"persona_id": pb, "nia": "123456"})))
        .unwrap_err();
    assert!(err.to_string().contains("Prova, Pau"), "{err}");
    c.desa_fila(
        "alumnes",
        Some(al),
        &v(json!({"persona_id": pa, "nia": "123456", "estat": "actiu"})),
    )
    .unwrap();

    // Grup d'un altre curs a la matrícula
    let m = c
        .desa_fila("matricules", None, &v(json!({"alumne_id": al, "curs_id": c2})))
        .unwrap();
    assert!(matches!(
        c.desa_fila("matricula_grups", None, &v(json!({"matricula_id": m, "grup_id": grup}))),
        Err(Error::Validacio { .. })
    ));

    // Llistes: nom de la persona, noms de referències, cerca i filtres
    let l = c
        .llista(
            "alumnes",
            &FiltreLlista {
                cerca: Some("pàu".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(l.total, 1);
    assert_eq!(l.files[0]["_persona"], json!("Prova, Pau"));
    assert_eq!(l.files[0]["estat_nom"], json!("Actiu"));
    let g = c.fila("grups", grup).unwrap();
    assert_eq!(g["professor_id_nom"], json!("Prova, Rosa"));
    assert_eq!(
        c.llista(
            "professors",
            &FiltreLlista {
                filtre: Some("sense_certificat".into()),
                ..Default::default()
            }
        )
        .unwrap()
        .total,
        1
    );
    let fills = c
        .llista(
            "horaris",
            &FiltreLlista {
                pare: Some(("grup_id".into(), grup)),
                totes: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(fills.files[0]["dia_nom"], json!("Dilluns"));

    // No es pot eliminar el que es fa servir
    assert!(matches!(c.elimina_fila("assignatures", 1), Err(Error::Validacio { .. })));
}

#[test]
fn notes_horari_i_butlletins() {
    let mut c = nou();
    let (curs, p1, grup, _) = escola(&mut c);
    let r = c
        .alta_alumne(&DadesAlta {
            alumne: Persona {
                nom: Some("Pau".into()),
                cognoms: Some("Ferrer".into()),
                data_naixement: Some("2015-04-04".into()),
                adreca: Some("C. Major, 1".into()),
                ..Default::default()
            },
            nia: Some("654 321".into()),
            tutor_mode: "nova".into(),
            tutor: Persona {
                nom: Some("Anna".into()),
                cognoms: Some("Ferrer".into()),
                data_naixement: Some("1985-01-01".into()),
                document: Some("12345678z".into()),
                telefon: Some("600000000".into()),
                ..Default::default()
            },
            mateixa_casa: true,
            grups: vec![grup, grup],
            ..Default::default()
        })
        .unwrap();
    let al = r.alumne_id;
    assert_eq!(c.fila("alumnes", al).unwrap()["nia"], json!("654321"));
    let adreca: Option<String> = c
        .conn()
        .query_row("SELECT adreca FROM persones WHERE nom = 'Anna'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(adreca.as_deref(), Some("C. Major, 1"));

    // Notes
    let f = c.full_notes(Some(grup), None).unwrap();
    assert_eq!(f.periode, Some(p1));
    assert_eq!(f.notes.len(), 1);
    c.desa_notes(
        grup,
        p1,
        &[Nota {
            alumne_id: al,
            alumne: String::new(),
            nota: Some("Notable".into()),
            observacions: Some("Molt bé".into()),
        }],
    )
    .unwrap();
    assert_eq!(
        c.full_notes(Some(grup), Some(p1)).unwrap().notes[0].nota.as_deref(),
        Some("Notable")
    );

    // Horari
    let h = c.horari(None, None, None).unwrap();
    assert_eq!(h.dies.len(), 5);
    assert_eq!(h.dies[0].2[0].professor.as_deref(), Some("Prova, Rosa"));
    assert!(c.horari(Some(curs), Some(999), None).unwrap().buit);

    // Butlletins
    let b = c
        .butlletins(&DemandaButlleti {
            curs,
            periode: Some(p1),
            ambit: "tots".into(),
            grup: None,
            alumne: None,
            peu: Some("Bon estiu".into()),
        })
        .unwrap();
    assert_eq!(b.periodes, vec!["1r trimestre"]);
    assert_eq!(b.butlletins.len(), 1);
    assert_eq!(b.butlletins[0].files[0].notes, vec![Some("Notable".to_string())]);
    assert_eq!(
        b.butlletins[0].observacions,
        vec![("Llenguatge musical".to_string(), "Molt bé".to_string())]
    );
    assert_eq!(c.config("butlleti_peu").unwrap().as_deref(), Some("Bon estiu"));
    let b = c
        .butlletins(&DemandaButlleti {
            curs,
            periode: None,
            ambit: "alumne".into(),
            grup: None,
            alumne: Some(999),
            peu: None,
        })
        .unwrap();
    assert!(b.butlletins.is_empty());

    // Esborrar la nota
    c.desa_notes(
        grup,
        p1,
        &[Nota {
            alumne_id: al,
            alumne: String::new(),
            nota: None,
            observacions: Some(" ".into()),
        }],
    )
    .unwrap();
    let n: i64 = c.conn().query_row("SELECT COUNT(*) FROM qualificacions", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 0);
}

#[test]
fn alta_d_alumnes() {
    let mut c = nou();
    escola(&mut c);
    let menor = || Persona {
        nom: Some("Marta".into()),
        cognoms: Some("Soler".into()),
        data_naixement: Some("2016-02-02".into()),
        ..Default::default()
    };
    // Menor sense tutor
    let err = c
        .alta_alumne(&DadesAlta {
            alumne: menor(),
            tutor_mode: "cap".into(),
            ..Default::default()
        })
        .unwrap_err();
    assert!(err.to_string().contains("menor"), "{err}");
    // Tutor menor
    let err = c
        .alta_alumne(&DadesAlta {
            alumne: menor(),
            tutor_mode: "nova".into(),
            tutor: menor(),
            ..Default::default()
        })
        .unwrap_err();
    assert!(matches!(err, Error::Validacio { .. }));
    // Tutor existent
    let t = c
        .desa_persona(&Persona {
            nom: Some("Joan".into()),
            cognoms: Some("Soler".into()),
            data_naixement: Some("1980-01-01".into()),
            ..Default::default()
        })
        .unwrap();
    let r = c
        .alta_alumne(&DadesAlta {
            alumne: menor(),
            tutor_mode: "existent".into(),
            tutor_id: Some(t),
            relacio: Some("pare".into()),
            ..Default::default()
        })
        .unwrap();
    let rel: String = c
        .conn()
        .query_row("SELECT tipus_relacio FROM tutories WHERE alumne_id = ?", [r.alumne_id], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(rel, "pare");
    // Sense grups no hi ha matrícula
    let n: i64 = c.conn().query_row("SELECT COUNT(*) FROM matricules", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 0);
    // Duplicada
    let err = c
        .alta_alumne(&DadesAlta {
            alumne: menor(),
            tutor_mode: "existent".into(),
            tutor_id: Some(t),
            ..Default::default()
        })
        .unwrap_err();
    assert!(matches!(err, Error::Validacio { camp: Some(ref k), .. } if k.starts_with("duplicada:")));
    // Persona major que ja existeix, sense tutor
    let r2 = c
        .alta_alumne(&DadesAlta {
            persona_id: Some(t),
            tutor_mode: "cap".into(),
            ..Default::default()
        })
        .unwrap();
    // Si ja és alumne, torna el mateix
    let r3 = c
        .alta_alumne(&DadesAlta {
            persona_id: Some(t),
            tutor_mode: "cap".into(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(r2.alumne_id, r3.alumne_id);
    assert!(c.prepara_alta(Some(t)).unwrap().ja_alumne.is_some());
}

#[test]
fn passa_de_curs() {
    let mut c = nou();
    let (curs, _, grup, prof) = escola(&mut c);
    let r = c
        .alta_alumne(&DadesAlta {
            alumne: Persona {
                nom: Some("Pau".into()),
                cognoms: Some("X".into()),
                data_naixement: Some("1990-01-01".into()),
                document: Some("1".into()),
                telefon: Some("2".into()),
                ..Default::default()
            },
            tutor_mode: "cap".into(),
            grups: vec![grup],
            ..Default::default()
        })
        .unwrap();
    assert!(r.alumne_id > 0);
    // El professor es dona de baixa: el grup nou es queda sense professor
    let pp: i64 = c
        .conn()
        .query_row("SELECT persona_id FROM professors WHERE id = ?", [prof], |r| r.get(0))
        .unwrap();
    c.desa_fila("professors", Some(prof), &v(json!({"persona_id": pp, "estat": "baixa"})))
        .unwrap();

    let p = c.prepara_pas_curs(curs).unwrap();
    assert_eq!(p.nom, "2027/2028");
    assert_eq!(p.data_inici.as_deref(), Some("2027-09-01"));
    assert_eq!((p.periodes, p.grups, p.horaris, p.matricules), (2, 1, 1, 1));
    let dades = DadesPas {
        nom: p.nom.clone(),
        data_inici: p.data_inici.clone(),
        data_fi: p.data_fi.clone(),
        periodes: true,
        grups: true,
        professors: true,
        horaris: true,
        matricules: true,
        actual: true,
        tanca: true,
    };
    let r = c.passa_curs(curs, &dades).unwrap();
    assert!(r.missatge.contains("2 períodes"), "{}", r.missatge);
    assert_eq!(c.curs_actual().unwrap(), Some(r.curs_id));
    let vell = c.fila("cursos", curs).unwrap();
    assert_eq!((vell["estat"].clone(), vell["actual"].clone()), (json!("tancat"), json!(0)));
    let g: (Option<i64>, Option<i64>) = c
        .conn()
        .query_row("SELECT professor_id, aula_id FROM grups WHERE curs_id = ?", [r.curs_id], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(g.0, None);
    assert!(g.1.is_some());
    // No es pot repetir el nom
    assert!(matches!(c.passa_curs(curs, &dades), Err(Error::Validacio { .. })));
}
