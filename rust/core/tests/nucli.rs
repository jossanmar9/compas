// Proves del nucli: configuració, entrada, permisos, persones i socis
// SPDX-License-Identifier: AGPL-3.0-or-later
use compas_core::persones::{FiltrePersones, Persona};
use compas_core::socis::{FiltreSocis, Soci};
use compas_core::{Compas, ConfiguracioInicial, Error};

fn configura(c: &mut Compas) -> String {
    c.configura(&ConfiguracioInicial {
        entitat: "Societat Musical de Prova".into(),
        tipus_entitat: "societat_musical".into(),
        idioma: "ca".into(),
        usuari: "admin".into(),
        contrasenya: "contrasenya-llarga".into(),
        contrasenya2: "contrasenya-llarga".into(),
        accepta_avis: true,
    })
    .unwrap()
}

fn persona(nom: &str, cognoms: &str, naix: &str) -> Persona {
    Persona {
        nom: Some(nom.into()),
        cognoms: Some(cognoms.into()),
        data_naixement: Some(naix.into()),
        ..Default::default()
    }
}

#[test]
fn configuracio_i_entrada() {
    let mut c = Compas::en_memoria().unwrap();
    assert!(!c.installat().unwrap());
    let codi = configura(&mut c);
    assert_eq!(codi.len(), 19, "codi de recuperació XXXX-XXXX-XXXX-XXXX: {codi}");
    assert!(c.installat().unwrap());
    assert!(c.pot("usuaris.manage"));
    // No es pot tornar a configurar
    assert!(c
        .configura(&ConfiguracioInicial {
            entitat: "Altra".into(),
            tipus_entitat: "falla".into(),
            idioma: "ca".into(),
            usuari: "altre".into(),
            contrasenya: "12345678".into(),
            contrasenya2: "12345678".into(),
            accepta_avis: true,
        })
        .is_err());
    c.surt().unwrap();
    assert!(!c.pot("persones.view"));
    assert!(c.entra("admin", "dolenta").is_err());
    c.entra("ADMIN", "contrasenya-llarga")
        .expect("el nom d'usuari no distingix majúscules");
    assert_eq!(c.estat().unwrap().entitat.as_deref(), Some("Societat Musical de Prova"));
    // Els tipus de soci inicials
    assert_eq!(c.tipus_socis().unwrap().len(), 4);
}

#[test]
fn bloqueig_despres_de_cinc_intents() {
    let mut c = Compas::en_memoria().unwrap();
    configura(&mut c);
    c.surt().unwrap();
    for _ in 0..5 {
        assert!(c.entra("admin", "no").is_err());
    }
    let e = c.entra("admin", "contrasenya-llarga").unwrap_err();
    assert!(e.to_string().contains("intents"), "{e}");
}

#[test]
fn validacions_de_la_configuracio() {
    let mut c = Compas::en_memoria().unwrap();
    let mut d = ConfiguracioInicial {
        entitat: "X".into(),
        tipus_entitat: "falla".into(),
        idioma: "es".into(),
        usuari: "a b".into(),
        contrasenya: "curta".into(),
        contrasenya2: "curta".into(),
        accepta_avis: true,
    };
    assert!(matches!(c.configura(&d), Err(Error::Validacio { camp: Some(ref k), .. }) if k == "usuari"));
    d.usuari = "admin".into();
    assert!(matches!(c.configura(&d), Err(Error::Validacio { camp: Some(ref k), .. }) if k == "contrasenya"));
    d.contrasenya = "llarga-de-veres".into();
    assert!(matches!(c.configura(&d), Err(Error::Validacio { camp: Some(ref k), .. }) if k == "contrasenya2"));
    d.contrasenya2 = "llarga-de-veres".into();
    d.accepta_avis = false;
    assert!(c.configura(&d).is_err());
    d.accepta_avis = true;
    c.configura(&d).unwrap();
    // Falla: en castellà, amb categories d'edat i mòduls desactivats
    assert_eq!(c.idioma(), "es");
    assert_eq!(c.tipus_entitat(), "falla");
    assert!(c.config("moduls_desactivats").unwrap().unwrap().contains("escola"));
    assert_eq!(c.tipus_socis().unwrap()[0].nom, "Ordinario");
}

#[test]
fn persones() {
    let mut c = Compas::en_memoria().unwrap();
    configura(&mut c);
    // Obligatoris
    let e = c
        .desa_persona(&Persona {
            nom: Some("Anna".into()),
            ..Default::default()
        })
        .unwrap_err();
    assert!(matches!(e, Error::Validacio { camp: Some(ref k), .. } if k == "cognoms"));
    let mut p = persona("Anna", "Puig Soler", "1990-03-02");
    p.email = Some("ANNA@Exemple.cat ".into());
    p.document = Some("12345678z".into());
    let id = c.desa_persona(&p).unwrap();
    let f = c.persona(id).unwrap();
    assert_eq!(f.nom_complet, "Puig Soler, Anna");
    assert_eq!(f.persona.email.as_deref(), Some("anna@exemple.cat"));
    assert_eq!(f.persona.document.as_deref(), Some("12345678Z"));
    assert_eq!(f.persona.consentiment_imatge.as_deref(), Some("pendent"));
    assert!(f.major_edat);
    assert!(f.falten.iter().any(|x| x.contains("Telèfon")), "{:?}", f.falten);
    // Correu i dates
    let mut dolenta = persona("B", "C", "2999-01-01");
    assert!(c.desa_persona(&dolenta).is_err());
    dolenta.data_naixement = Some("2010-02-30".into());
    assert!(c.desa_persona(&dolenta).is_err());
    dolenta.data_naixement = Some("2010-02-03".into());
    dolenta.email = Some("no-es-correu".into());
    assert!(matches!(c.desa_persona(&dolenta), Err(Error::Validacio { camp: Some(ref k), .. }) if k == "email"));
    // Cerca i ordre alfabètic (sense accents)
    c.desa_persona(&persona("Àlex", "Àlvarez", "2012-05-05")).unwrap();
    c.desa_persona(&persona("Zoe", "Zapater", "2011-05-05")).unwrap();
    let l = c.persones(&FiltrePersones::default()).unwrap();
    assert_eq!(l.total, 3);
    assert_eq!(l.files[0].persona.cognoms.as_deref(), Some("Àlvarez"));
    let l = c
        .persones(&FiltrePersones {
            cerca: Some("puig anna".into()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(l.total, 1);
    // Sense accents ni majúscules
    let l = c
        .persones(&FiltrePersones {
            cerca: Some("alvarez".into()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(l.total, 1);
    // Possibles duplicats
    assert_eq!(c.persones_semblants(&persona("anna", "puig soler", "1990-03-02")).unwrap().len(), 1);
    // Modificar i eliminar
    let mut m = f.persona.clone();
    m.telefon = Some("600000000".into());
    c.desa_persona(&m).unwrap();
    assert!(c.persona(id).unwrap().falten.is_empty());
    c.elimina_persona(id).unwrap();
    assert!(matches!(c.persona(id), Err(Error::NoTrobat(_))));
}

#[test]
fn numeros_de_soci_no_es_reutilitzen() {
    let mut c = Compas::en_memoria().unwrap();
    configura(&mut c);
    let a = c.desa_persona(&persona("A", "Un", "1980-01-01")).unwrap();
    let b = c.desa_persona(&persona("B", "Dos", "1981-01-01")).unwrap();
    let d = c.desa_persona(&persona("D", "Tres", "1982-01-01")).unwrap();
    let sa = c
        .desa_soci(&Soci {
            persona_id: Some(a),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(c.soci(sa).unwrap().soci.numero.as_deref(), Some("1"));
    let sb = c
        .desa_soci(&Soci {
            persona_id: Some(b),
            numero: Some("10".into()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(c.seguent_numero_soci().unwrap(), "11");
    // El número 10 ja és de B
    let e = c
        .desa_soci(&Soci {
            persona_id: Some(d),
            numero: Some("10".into()),
            ..Default::default()
        })
        .unwrap_err();
    assert!(e.to_string().contains("10"), "{e}");
    // Una persona, una fitxa de soci
    assert!(c
        .desa_soci(&Soci {
            persona_id: Some(a),
            ..Default::default()
        })
        .is_err());
    // Baixa i esborrat: el 10 no es torna a donar
    c.baixa_soci(sb, None).unwrap();
    assert_eq!(c.soci(sb).unwrap().soci.estat.as_deref(), Some("baixa"));
    c.elimina_soci(sb).unwrap();
    let sd = c
        .desa_soci(&Soci {
            persona_id: Some(d),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(c.soci(sd).unwrap().soci.numero.as_deref(), Some("11"));
    // La persona amb soci no es pot eliminar
    assert!(c.elimina_persona(d).is_err());
    // Llistes
    assert_eq!(c.socis(&FiltreSocis::default()).unwrap().total, 2);
    assert_eq!(
        c.socis(&FiltreSocis {
            cerca: Some("11".into()),
            ..Default::default()
        })
        .unwrap()
        .total,
        1
    );
}

#[test]
fn permisos() {
    let mut c = Compas::en_memoria().unwrap();
    configura(&mut c);
    // Un usuari consultor (només veure)
    let id_rol: i64 = c
        .conn()
        .query_row("SELECT id FROM rols WHERE clau = 'consultor'", [], |r| r.get(0))
        .unwrap();
    c.conn()
        .execute(
            "INSERT INTO usuaris(usuari, contrasenya) VALUES('consulta', ?)",
            [compas_core::hash_contrasenya("consulta-1234").unwrap()],
        )
        .unwrap();
    let uid = c.conn().last_insert_rowid();
    c.conn().execute("INSERT INTO usuari_rols VALUES(?, ?)", [uid, id_rol]).unwrap();
    c.surt().unwrap();
    // Sense entrar, res
    assert!(matches!(c.persones(&FiltrePersones::default()), Err(Error::SenseSessio(_))));
    c.entra("consulta", "consulta-1234").unwrap();
    assert!(c.persones(&FiltrePersones::default()).is_ok());
    assert!(matches!(c.desa_persona(&persona("X", "Y", "2000-01-01")), Err(Error::NoPermes(_))));
}

#[test]
fn contrasenyes_compatibles_amb_php() {
    // El resum comença per $2y$10$, com password_hash() de PHP (la prova amb PHP de veres és a rust/proves/compatibilitat.py)
    let h = compas_core::hash_contrasenya("compas-prova").unwrap();
    assert!(h.starts_with("$2y$10$"));
    assert!(compas_core::verifica_contrasenya("compas-prova", &h));
    assert!(!compas_core::verifica_contrasenya("una-altra", &h));
}
