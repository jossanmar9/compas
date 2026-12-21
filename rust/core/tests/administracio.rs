// Proves d'usuaris, recuperació de l'accés, còpies de seguretat i configuració
// SPDX-License-Identifier: AGPL-3.0-or-later
use compas_core::copies::ConfigCopies;
use compas_core::persones::{FiltrePersones, Persona};
use compas_core::usuaris::{DadesUsuari, Recuperacio};
use compas_core::{Compas, ConfiguracioInicial, Error};
use std::path::Path;

fn nou(dir: &Path) -> (Compas, String) {
    let mut c = Compas::obri(&dir.join("compas.db")).unwrap();
    let codi = c
        .configura(&ConfiguracioInicial {
            entitat: "Prova".into(),
            tipus_entitat: "societat_musical".into(),
            idioma: "ca".into(),
            usuari: "admin".into(),
            contrasenya: "contrasenya-llarga".into(),
            contrasenya2: "contrasenya-llarga".into(),
            accepta_avis: true,
        })
        .unwrap();
    (c, codi)
}

fn usuari(nom: &str, rol: &str) -> DadesUsuari {
    DadesUsuari {
        usuari: nom.into(),
        rol: rol.into(),
        actiu: true,
        contrasenya: Some("una-contrasenya".into()),
        contrasenya2: Some("una-contrasenya".into()),
        ..Default::default()
    }
}

fn persona(nom: &str) -> Persona {
    Persona {
        nom: Some(nom.into()),
        cognoms: Some("Prova".into()),
        data_naixement: Some("1990-01-01".into()),
        ..Default::default()
    }
}

#[test]
fn usuaris() {
    let d = tempfile::tempdir().unwrap();
    let (mut c, _) = nou(d.path());
    let secre = c.desa_usuari(&usuari("secre", "administratiu")).unwrap();
    assert!(matches!(c.desa_usuari(&usuari("SECRE", "consultor")), Err(Error::Validacio { camp: Some(ref k), .. }) if k == "usuari"));
    assert!(c.desa_usuari(&usuari("a b", "consultor")).is_err());
    let mut curta = usuari("consulta", "consultor");
    curta.contrasenya2 = Some("diferent".into());
    assert!(c.desa_usuari(&curta).is_err());
    c.desa_usuari(&usuari("consulta", "consultor")).unwrap();
    let llista = c.usuaris().unwrap();
    assert_eq!(llista.len(), 3);
    assert_eq!(llista.iter().find(|u| u.usuari == "secre").unwrap().rol, "administratiu");
    // L'únic administrador no es pot treure ni eliminar-se
    let admin = llista.iter().find(|u| u.usuari == "admin").unwrap().id;
    let mut a = usuari("admin", "administratiu");
    a.id = Some(admin);
    a.contrasenya = None;
    assert!(c.desa_usuari(&a).unwrap_err().to_string().len() > 5);
    assert_eq!(c.usuaris().unwrap().iter().find(|u| u.id == admin).unwrap().rol, "admin");
    assert!(c.elimina_usuari(admin).is_err());
    // Editar sense contrasenya no la canvia
    let mut s = usuari("secretaria", "administratiu");
    s.id = Some(secre);
    s.contrasenya = None;
    c.desa_usuari(&s).unwrap();
    c.surt().unwrap();
    c.entra("secretaria", "una-contrasenya").unwrap();
    assert!(c.usuaris().is_err(), "gestió no pot gestionar usuaris");
    c.surt().unwrap();
    c.entra("admin", "contrasenya-llarga").unwrap();
    c.elimina_usuari(secre).unwrap();
    assert_eq!(c.usuaris().unwrap().len(), 2);
}

#[test]
fn recuperacio_amb_codi_i_amb_fitxer() {
    let d = tempfile::tempdir().unwrap();
    let (mut c, codi) = nou(d.path());
    c.desa_usuari(&usuari("secre", "administratiu")).unwrap();
    c.surt().unwrap();
    let r = |u: &str, codi: &str| Recuperacio {
        usuari: u.into(),
        codi: Some(codi.into()),
        contrasenya: "nova-contrasenya".into(),
        contrasenya2: "nova-contrasenya".into(),
    };
    // Només per a administradors, i amb el codi bo (sense guions ni majúscules també val)
    assert!(c.recupera_acces(&r("secre", &codi)).is_err());
    assert!(c.recupera_acces(&r("admin", "AAAA-BBBB-CCCC-DDDD")).is_err());
    let nou_codi = c.recupera_acces(&r("admin", &codi.to_lowercase().replace('-', ""))).unwrap();
    assert!(c.pot("usuaris.manage"));
    assert_ne!(nou_codi, codi);
    c.surt().unwrap();
    c.entra("admin", "nova-contrasenya").unwrap();
    c.surt().unwrap();
    // El codi vell ja no val
    assert!(c.recupera_acces(&r("admin", &codi)).is_err());
    // Amb el fitxer «recupera-acces» a la carpeta de dades no cal codi (i després s'esborra)
    std::fs::write(d.path().join("recupera-acces.txt"), "").unwrap();
    c.recupera_acces(&Recuperacio {
        usuari: "admin".into(),
        codi: None,
        contrasenya: "una-altra-mes".into(),
        contrasenya2: "una-altra-mes".into(),
    })
    .unwrap();
    assert!(!d.path().join("recupera-acces.txt").exists());
}

#[test]
fn bloqueig_de_la_recuperacio() {
    let d = tempfile::tempdir().unwrap();
    let (mut c, codi) = nou(d.path());
    c.surt().unwrap();
    for _ in 0..5 {
        let _ = c.recupera_acces(&Recuperacio {
            usuari: "admin".into(),
            codi: Some("XXXX".into()),
            contrasenya: "x".into(),
            contrasenya2: "x".into(),
        });
    }
    let e = c
        .recupera_acces(&Recuperacio {
            usuari: "admin".into(),
            codi: Some(codi),
            contrasenya: "nova-contrasenya".into(),
            contrasenya2: "nova-contrasenya".into(),
        })
        .unwrap_err();
    assert!(e.to_string().contains("60"), "{e}");
}

#[test]
fn copies_de_seguretat() {
    let d = tempfile::tempdir().unwrap();
    let ext = tempfile::tempdir().unwrap();
    let (mut c, _) = nou(d.path());
    // La còpia del dia, una sola vegada
    assert!(c.copia_automatica().unwrap());
    assert!(!c.copia_automatica().unwrap());
    // En tancar, només si hi ha canvis
    assert!(!c.copia_en_tancar().unwrap());
    let id = c.desa_persona(&persona("Abans")).unwrap();
    assert!(c.copia_en_tancar().unwrap());
    // Manual, també a la carpeta externa
    c.configura_copies(&ConfigCopies {
        externa: Some(ext.path().to_string_lossy().into()),
        mesos: 6,
        xifra: false,
        contrasenya: None,
        contrasenya2: None,
    })
    .unwrap();
    let (nom, err) = c.fes_copia("manual").unwrap();
    assert!(err.is_none());
    assert!(ext.path().join(&nom).is_file());
    let e = c.estat_copies().unwrap();
    assert_eq!(e.mesos, 6);
    assert!(e.copies.iter().any(|x| x.tipus == "auto") && e.copies.iter().any(|x| x.tipus == "tancament"));
    // Restaurar de la llista: torna la persona esborrada i cal tornar a entrar
    c.elimina_persona(id).unwrap();
    c.restaura_de_la_llista(&nom).unwrap();
    assert!(c.usuari().is_none());
    c.entra("admin", "contrasenya-llarga").unwrap();
    assert_eq!(c.persones(&FiltrePersones::default()).unwrap().total, 1);
    // La configuració de les còpies és la de l'equip, no la de la còpia
    assert_eq!(
        c.estat_copies().unwrap().externa.as_deref(),
        Some(ext.path().to_string_lossy().as_ref())
    );
    assert!(c.estat_copies().unwrap().copies.iter().any(|x| x.tipus == "abans-restaurar"));
    // Una carpeta externa que no existeix no es pot configurar
    assert!(c
        .configura_copies(&ConfigCopies {
            externa: Some("/no/existeix".into()),
            mesos: 12,
            xifra: false,
            contrasenya: None,
            contrasenya2: None
        })
        .is_err());
}

#[test]
fn copies_xifrades() {
    let d = tempfile::tempdir().unwrap();
    let ext = tempfile::tempdir().unwrap();
    let (mut c, _) = nou(d.path());
    let sense = ConfigCopies {
        externa: Some(ext.path().to_string_lossy().into()),
        mesos: 12,
        xifra: true,
        contrasenya: Some("curta".into()),
        contrasenya2: Some("curta".into()),
    };
    assert!(c.configura_copies(&sense).is_err());
    c.configura_copies(&ConfigCopies {
        contrasenya: Some("clau-de-les-copies".into()),
        contrasenya2: Some("clau-de-les-copies".into()),
        ..sense
    })
    .unwrap();
    assert!(c.estat_copies().unwrap().xifrat);
    c.desa_persona(&persona("Xifrada")).unwrap();
    let (nom, err) = c.fes_copia("manual").unwrap();
    assert!(err.is_none());
    let xif = ext.path().join(format!("{nom}.xifrat"));
    assert!(xif.is_file() && !ext.path().join(&nom).exists());
    // Restaurar la xifrada: amb la contrasenya dolenta no, amb la bona sí
    assert!(matches!(c.restaura(&xif, Some("dolenta")), Err(Error::Validacio { camp: Some(ref k), .. }) if k == "contrasenya"));
    c.restaura(&xif, Some("clau-de-les-copies")).unwrap();
    c.entra("admin", "contrasenya-llarga").unwrap();
    assert_eq!(c.persones(&FiltrePersones::default()).unwrap().total, 1);
    // Un fitxer que no és de Compàs no es restaura
    let brossa = d.path().join("brossa.db");
    std::fs::write(&brossa, b"no soc una base de dades").unwrap();
    assert!(c.restaura(&brossa, None).is_err());
    assert_eq!(c.persones(&FiltrePersones::default()).unwrap().total, 1);
}

#[test]
fn configuracio_moduls_i_logo() {
    let d = tempfile::tempdir().unwrap();
    let (mut c, _) = nou(d.path());
    let mut cfg = c.configuracio().unwrap();
    assert_eq!(cfg.valors.get("societat_nom").map(String::as_str), Some("Prova"));
    cfg.valors.insert("societat_cif".into(), " G12345678 ".into());
    cfg.tipus_entitat = "falla".into();
    cfg.aplica_moduls = true;
    c.desa_configuracio(&cfg).unwrap();
    assert_eq!(c.config("societat_cif").unwrap().as_deref(), Some("G12345678"));
    assert_eq!(c.tipus_entitat(), "falla");
    assert_eq!(c.config("mes_exercici").unwrap().as_deref(), Some("4"));
    assert!(!c.moduls().unwrap().iter().find(|m| m.clau == "escola").unwrap().actiu);
    c.desa_moduls(&["escola".into(), "economia".into()]).unwrap();
    let m = c.moduls().unwrap();
    assert!(m.iter().find(|m| m.clau == "escola").unwrap().actiu && !m.iter().find(|m| m.clau == "loteria").unwrap().actiu);
    // El nom no pot quedar buit
    cfg.valors.insert("societat_nom".into(), "  ".into());
    assert!(c.desa_configuracio(&cfg).is_err());
    // Logotip: un PNG sí, un fitxer de text no
    let png = d.path().join("l.png");
    std::fs::write(&png, [0x89, b'P', b'N', b'G', 13, 10, 26, 10, 0, 0]).unwrap();
    c.desa_logo(&png).unwrap();
    assert!(d.path().join("logo.png").is_file());
    assert!(c.logo().unwrap().unwrap().starts_with("data:image/png;base64,"));
    let txt = d.path().join("l.txt");
    std::fs::write(&txt, "hola").unwrap();
    assert!(c.desa_logo(&txt).is_err());
    c.esborra_logo().unwrap();
    assert!(c.logo().unwrap().is_none());
    // Configuració inicial d'un consultor: no hi entra
    c.desa_usuari(&usuari("consulta", "consultor")).unwrap();
    c.surt().unwrap();
    c.entra("consulta", "una-contrasenya").unwrap();
    assert!(matches!(c.configuracio(), Err(Error::NoPermes(_))));
}

#[test]
fn desfer_l_ultima_cosa_esborrada() {
    let d = tempfile::tempdir().unwrap();
    let (mut c, _) = nou(d.path());
    c.entra("admin", "contrasenya-llarga").unwrap();
    let a = c.desa_persona(&persona("Anna")).unwrap();
    let b = c.desa_persona(&persona("Bernat")).unwrap();

    // S'esborra i es desfà: torna a estar, i la sessió continua
    c.amb_desfer(|c| c.elimina_persona(a)).unwrap();
    assert!(c.persona(a).is_err());
    c.desfes().unwrap();
    assert_eq!(c.persona(a).unwrap().persona.nom.as_deref(), Some("Anna"));
    assert!(c.usuari().is_some());
    // No es pot desfer dues vegades
    assert!(c.desfes().is_err());

    // Si després d'esborrar es fa un altre canvi, ja no es desfà (no es perd el canvi)
    c.amb_desfer(|c| c.elimina_persona(b)).unwrap();
    c.desa_persona(&persona("Carme")).unwrap();
    assert!(c.desfes().is_err());
    // (Carme pot haver pres el mateix número que tenia Bernat: es mira pel nom)
    assert!(c.persona(b).map(|p| p.persona.nom != Some("Bernat".into())).unwrap_or(true));
    assert!(!d.path().join("desfer.db").exists());
}
