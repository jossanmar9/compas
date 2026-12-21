// Proves de la importació (persones, socis, alumnes amb tutor i domiciliació, i repertori) i dels documents
// SPDX-License-Identifier: AGPL-3.0-or-later
use compas_core::documents::DemandaDocument;
use compas_core::importacio::Importacio;
use compas_core::{Compas, ConfiguracioInicial};

fn nou(dir: &std::path::Path) -> Compas {
    let mut c = Compas::obri(&dir.join("compas.db")).unwrap();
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

fn llig(c: &Compas, dir: &std::path::Path, nom: &str, contingut: &str, tipus: &str) -> Importacio {
    let f = dir.join(nom);
    std::fs::write(&f, contingut).unwrap();
    c.llegeix_importacio(&f, tipus, true).unwrap()
}

#[test]
fn importa_socis_alumnes_i_obres() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = nou(dir.path());

    // Socis: el número del full es respecta i qui no en porta rep el següent; l'IBAN fa una domiciliació
    let imp = llig(
        &c,
        dir.path(),
        "socis.csv",
        "Nº;Nom i cognoms;Data de naixement;DNI;Telèfon;IBAN\n\
         7;Garcia Puig, Anna;12/03/1970;12345678Z;600111222;ES91 2100 0418 4502 0005 1332\n\
         ;Pere Soler;01/01/1980;87654321X;600333444;\n\
         ;Garcia Puig, Anna;12/03/1970;12345678Z;;\n",
        "socis",
    );
    assert_eq!(
        imp.assignacio,
        vec!["numero", "nom_complet", "data_naixement", "document", "telefon", "iban"]
    );
    let rev = c.revisa_importacio(&imp).unwrap();
    assert_eq!(
        rev.files.iter().map(|f| f.estat.as_str()).collect::<Vec<_>>(),
        vec!["nova", "nova", "repetida"]
    );
    let r = c.executa_importacio(&imp, &[]).unwrap();
    assert_eq!((r.noves, r.rols, r.saltades, r.domiciliacions), (2, 2, 1, 1));
    let nums: Vec<String> = c
        .conn()
        .prepare("SELECT numero FROM socis ORDER BY numero")
        .unwrap()
        .query_map([], |x| x.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(nums, vec!["7", "8"]);

    // La mateixa persona torna a vindre: es reconeix pel DNI i, si es marca, només es completen les dades
    let imp = llig(
        &c,
        dir.path(),
        "p.csv",
        "Nom;Cognoms;DNI;Correu\nAnna;Garcia Puig;12.345.678-Z;anna@exemple.org\n",
        "persones",
    );
    let rev = c.revisa_importacio(&imp).unwrap();
    assert_eq!(rev.files[0].estat, "existeix");
    let r = c.executa_importacio(&imp, &[2]).unwrap();
    assert_eq!((r.noves, r.actualitzades), (0, 1));
    let email: String = c
        .conn()
        .query_row("SELECT email FROM persones WHERE document = '12345678Z'", [], |x| x.get(0))
        .unwrap();
    assert_eq!(email, "anna@exemple.org");

    // Alumnes: el NIA perd els zeros en Excel i es tornen a posar; el tutor es crea i paga la domiciliació
    let imp = llig(
        &c,
        dir.path(),
        "alumnes.csv",
        "Nom;Cognoms;Naixement;NIA;Nom de la mare;Telèfon de la mare;IBAN\n\
         Pau;Soler Puig;05/05/2015;12345;Marta Puig Vidal;600555666;ES7921000813610123456789\n",
        "alumnes",
    );
    assert_eq!(imp.assignacio[4], "tutor_nom");
    let r = c.executa_importacio(&imp, &[]).unwrap();
    assert_eq!((r.noves, r.rols, r.tutors, r.domiciliacions), (1, 1, 1, 1));
    let nia: String = c.conn().query_row("SELECT nia FROM alumnes", [], |x| x.get(0)).unwrap();
    assert_eq!(nia, "012345");
    let titular: String = c
        .conn()
        .query_row(
            "SELECT p.nom FROM mandats m JOIN persones p ON p.id = m.persona_id ORDER BY m.id DESC LIMIT 1",
            [],
            |x| x.get(0),
        )
        .unwrap();
    assert_eq!(titular, "Marta");

    // Repertori: el tipus nou es crea i les obres que ja hi són s'actualitzen només si es marca
    let imp = llig(
        &c,
        dir.path(),
        "obres.csv",
        "Núm. arxiu;Títol;Tipus;Autor;Estat\nARX-1;Amparito Roca;Pasdoble;Jaime Texidor;falta el 2n clarinet\nARX-2;El fallero;Pasdoble;José Serrano;\n",
        "obres",
    );
    let r = c.executa_importacio(&imp, &[]).unwrap();
    assert_eq!((r.noves, r.tipus_nous), (2, 1));
    let rev = c.revisa_importacio(&imp).unwrap();
    assert!(rev.files.iter().all(|f| f.estat == "existeix"));
    let estat: String = c
        .conn()
        .query_row("SELECT estat FROM obres WHERE numero_arxiu = 'ARX-1'", [], |x| x.get(0))
        .unwrap();
    assert_eq!(estat, "incomplet");

    // Abans d'importar s'ha fet una còpia de seguretat
    assert!(std::fs::read_dir(dir.path().join("copies")).unwrap().any(|f| f
        .unwrap()
        .file_name()
        .to_string_lossy()
        .contains("abans-importar")));

    // Els documents d'una entitat recent no fallen encara que falten dades
    for doc in ["full_alta", "rgpd", "junta"] {
        let d = c
            .document(&DemandaDocument {
                doc: doc.into(),
                ..Default::default()
            })
            .unwrap();
        assert!(!d.fulls.is_empty(), "{doc}");
    }
    let soci: i64 = c.conn().query_row("SELECT id FROM socis LIMIT 1", [], |x| x.get(0)).unwrap();
    let d = c
        .document(&DemandaDocument {
            doc: "certificat".into(),
            tipus: Some("soci".into()),
            id: Some(soci),
            ..Default::default()
        })
        .unwrap();
    let text = serde_json::to_string(&d).unwrap();
    assert!(text.contains("Anna Garcia Puig") && text.contains("12345678Z"), "{text}");
}
