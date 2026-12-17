// Eina per a rust/proves/compatibilitat.py: obri una base de dades i hi fa coses amb el nucli de Rust.
//   prova_bd llig <bd> <usuari> <contrasenya>   → entra, compta i crea una persona i un soci
//   prova_bd nova <bd>                          → configura una entitat nova (admin / contrasenya-rust) amb un usuari «secre»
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
        _ => panic!("ordre desconeguda"),
    };
    println!("{r}");
}
