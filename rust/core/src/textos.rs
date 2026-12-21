// Textos en valencià i castellà (lang/*.json: els comuns, que venen de la versió 2, i app-*.json, els de l'app)
// SPDX-License-Identifier: AGPL-3.0-or-later
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

pub const IDIOMES: [(&str, &str); 2] = [("ca", "Valencià"), ("es", "Castellano")];

#[derive(Deserialize)]
pub struct Paquet {
    pub textos: HashMap<String, String>,
    /// Noms que canvien segons el tipus d'entitat (socis → fallers, alumnat → esportistes…)
    pub vocabulari: HashMap<String, HashMap<String, String>>,
    pub tipus: HashMap<String, TipusEntitat>,
    pub ordre_tipus: Vec<String>,
}

#[derive(Deserialize, serde::Serialize, Clone)]
pub struct TipusEntitat {
    pub nom: String,
    pub descripcio: String,
    pub moduls_desactivats: Vec<String>,
    pub mes_exercici: i64,
    /// Càrrecs de festa habituals (falles, comparses…)
    #[serde(default)]
    pub carrecs: Vec<String>,
    pub categories: Vec<Categoria>,
}

#[derive(Deserialize, serde::Serialize, Clone)]
pub struct Categoria {
    pub nom: String,
    pub edat_min: i64,
    pub edat_max: i64,
}

fn paquets() -> &'static HashMap<&'static str, Paquet> {
    static P: OnceLock<HashMap<&'static str, Paquet>> = OnceLock::new();
    P.get_or_init(|| {
        // Els textos de la versió PHP i, damunt, els propis de l'app (lang/app-*.json)
        let carrega = |base: &str, app: &str| -> Paquet {
            let mut p: Paquet = serde_json::from_str(base).expect("lang/*.json");
            let propis: HashMap<String, String> = serde_json::from_str(app).expect("lang/app-*.json");
            p.textos.extend(propis);
            p
        };
        let mut m = HashMap::new();
        m.insert("ca", carrega(include_str!("../lang/ca.json"), include_str!("../lang/app-ca.json")));
        m.insert("es", carrega(include_str!("../lang/es.json"), include_str!("../lang/app-es.json")));
        m
    })
}

pub fn idioma_valid(l: &str) -> &'static str {
    if l == "es" {
        "es"
    } else {
        "ca"
    }
}

pub fn paquet(idioma: &str) -> &'static Paquet {
    &paquets()[idioma_valid(idioma)]
}

/// Tots els textos d'un idioma per a un tipus d'entitat (amb el vocabulari aplicat)
pub fn tots(idioma: &str, tipus_entitat: &str) -> HashMap<String, String> {
    let p = paquet(idioma);
    let mut t = p.textos.clone();
    if let Some(v) = p.vocabulari.get(tipus_entitat) {
        t.extend(v.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    t
}

#[derive(Clone)]
pub struct Textos {
    pub idioma: &'static str,
    pub tipus_entitat: String,
}

impl Textos {
    pub fn new(idioma: &str, tipus_entitat: &str) -> Self {
        Textos {
            idioma: idioma_valid(idioma),
            tipus_entitat: tipus_entitat.to_string(),
        }
    }

    pub fn t(&self, clau: &str) -> String {
        let p = paquet(self.idioma);
        p.vocabulari
            .get(&self.tipus_entitat)
            .and_then(|v| v.get(clau))
            .or_else(|| p.textos.get(clau))
            .cloned()
            .unwrap_or_else(|| clau.to_string())
    }

    /// Com t() de PHP amb arguments (%s, %d, %1$s, %%)
    pub fn tf(&self, clau: &str, args: &[&str]) -> String {
        formata(&self.t(clau), args)
    }
}

pub fn formata(plantilla: &str, args: &[&str]) -> String {
    let mut out = String::new();
    let mut seguent = 0;
    let mut cs = plantilla.chars().peekable();
    while let Some(c) = cs.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        // %% → %
        if cs.peek() == Some(&'%') {
            cs.next();
            out.push('%');
            continue;
        }
        // %1$s (posició) o %s / %d
        let mut num = String::new();
        let mut prova = cs.clone();
        while let Some(&d) = prova.peek() {
            if d.is_ascii_digit() {
                num.push(d);
                prova.next();
            } else {
                break;
            }
        }
        let mut idx = None;
        if !num.is_empty() && prova.peek() == Some(&'$') {
            prova.next();
            idx = num.parse::<usize>().ok().map(|n| n.saturating_sub(1));
            cs = prova;
        }
        match cs.peek() {
            Some('s') | Some('d') | Some('u') => {
                cs.next();
                let i = idx.unwrap_or_else(|| {
                    let i = seguent;
                    seguent += 1;
                    i
                });
                out.push_str(args.get(i).copied().unwrap_or(""));
            }
            _ => out.push('%'),
        }
    }
    out
}

#[cfg(test)]
mod proves {
    use super::*;
    #[test]
    fn formata_com_php() {
        assert_eq!(formata("El camp «%s» és obligatori.", &["Nom"]), "El camp «Nom» és obligatori.");
        assert_eq!(formata("%2$s i %1$s", &["a", "b"]), "b i a");
        assert_eq!(formata("100%% de %d", &["3"]), "100% de 3");
    }
    #[test]
    fn hi_ha_textos() {
        let t = Textos::new("ca", "societat_musical");
        assert_eq!(t.t("camp.nom"), "Nom");
        assert_ne!(Textos::new("es", "societat_musical").t("entra"), "entra");
    }
}
