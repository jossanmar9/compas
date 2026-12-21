// Llistats per a imprimir, etiquetes, antiguitat i dades per a la memòria anual (com llistats.php).
// Cada informe retorna seccions (títol, columnes, files) i el mateix codi les mostra a la pantalla,
// les prepara per a imprimir o les exporta a CSV.
// Copyright (C) 2026 José Vicente Sanjuan
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::documents::{nom_llista, nom_natural, Bloc, Camps, Cela, Document, Full};
use crate::economia::{data_llegible_zero as dl, euros};
use crate::entitats::{Valors, NOM_PERSONA_SQL};
use crate::persones::edat;
use crate::{avui, Compas, Error, Result};
use chrono::Local;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

pub type Params = BTreeMap<String, String>;

/// Un control per a triar el que mostra un informe
#[derive(Debug, Clone, Serialize)]
pub struct Param {
    pub nom: &'static str,
    pub etiqueta: String,
    /// select, number, text o check
    pub tipus: &'static str,
    pub opcions: Vec<(String, String)>,
    /// Text de l'opció buida d'un select (si en té)
    pub buit: Option<String>,
    pub valor: String,
    pub ajuda: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Seccio {
    pub titol: Option<String>,
    pub cols: Vec<String>,
    pub num: Vec<usize>,
    pub files: Vec<Vec<String>>,
    pub destacats: Vec<usize>,
    pub peu: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Informe {
    pub titol: String,
    pub subtitol: Option<String>,
    pub seccions: Vec<Seccio>,
    pub nota: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PaginaInforme {
    pub clau: String,
    pub titol: String,
    pub params: Vec<Param>,
    pub informe: Option<Informe>,
    /// Si falta triar alguna cosa (un grup, una agrupació)
    pub falta: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EntradaInforme {
    pub clau: &'static str,
    pub icona: &'static str,
    pub titol: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResumEtiquetes {
    pub qui: String,
    pub etiqueta: String,
    pub total: usize,
    pub sense_adreca: usize,
}

/// clau, capacitat, icona, mòdul
const INFORMES: [(&str, &str, &str, Option<&str>); 11] = [
    ("alumnes_grup", "escola.view", "👥", Some("escola")),
    ("socis", "socis.view", "★", None),
    ("musics", "agrupacions.view", "🎺", Some("agrupacions")),
    ("consentiments", "persones.view", "📷", None),
    ("etiquetes", "persones.view", "🏷", None),
    ("antiguitat", "socis.view", "🏅", None),
    ("memoria", "socis.view", "📊", None),
    ("categories", "socis.view", "◫", None),
    ("llicencies", "socis.view", "🪪", Some("llicencies")),
    ("federades", "socis.view", "🏢", Some("entitats")),
    ("carrecs_festa", "societat.view", "👑", Some("carrecs_festa")),
];

/// Formats d'etiquetes A4: columnes, files, amplada, alçada, marge superior i esquerre (mm)
pub const FORMATS_ETIQUETES: [(&str, u32, u32, f64, f64, f64, f64); 3] = [
    ("3x8", 3, 8, 70.0, 37.0, 0.0, 0.0),
    ("3x7", 3, 7, 63.5, 38.1, 15.15, 7.2),
    ("2x7", 2, 7, 99.1, 38.1, 15.15, 4.65),
];

/// CSV separat per punt i coma, amb BOM (Excel l'obri bé), com fputcsv de PHP
pub fn csv(files: &[Vec<String>]) -> String {
    let mut out = String::from("\u{feff}");
    for f in files {
        let camps: Vec<String> = f
            .iter()
            .map(|v| {
                if v.contains([';', '"', '\n', '\r', ' ', '\t']) {
                    format!("\"{}\"", v.replace('"', "\"\""))
                } else {
                    v.clone()
                }
            })
            .collect();
        out.push_str(&camps.join(";"));
        out.push('\n');
    }
    out
}

/// «Assaig General 2026» → «assaig-general-2026»
pub fn slug(s: &str) -> String {
    let net: String = s
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' => 'o',
            'ù' | 'ú' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c if c.is_ascii_alphanumeric() => c,
            _ => '-',
        })
        .collect();
    net.split('-').filter(|x| !x.is_empty()).collect::<Vec<_>>().join("-")
}

fn ara_llegible() -> String {
    Local::now().format("%d/%m/%Y %H:%M").to_string()
}

fn sel(nom: &'static str, etiqueta: String, opcions: Vec<(String, String)>, valor: String, buit: Option<String>) -> Param {
    Param {
        nom,
        etiqueta,
        tipus: "select",
        opcions,
        buit,
        valor,
        ajuda: None,
    }
}

impl Compas {
    fn opcions_grups(&self, curs: i64) -> Result<Vec<(String, String)>> {
        Ok(self
            .consulta(
                "SELECT g.id, a.nom || ' · ' || g.nom AS e FROM grups g JOIN assignatures a ON a.id = g.assignatura_id \
                 WHERE g.curs_id = ? AND g.estat = 'actiu' ORDER BY e",
                [curs],
            )?
            .iter()
            .map(|f| (f.txt("id"), f.txt("e")))
            .collect())
    }

    pub(crate) fn llista_categories(&self) -> Result<Vec<Valors>> {
        self.consulta(
            "SELECT id, nom, edat_min, edat_max FROM categories ORDER BY COALESCE(ordre, 999999), edat_min, nom",
            [],
        )
    }

    fn te_categories(&self) -> bool {
        let tipus = self.tipus_entitat();
        crate::textos::paquet(self.idioma())
            .tipus
            .get(&tipus)
            .is_some_and(|t| !t.categories.is_empty())
            || self
                .conn
                .query_row("SELECT COUNT(*) FROM categories", [], |r| r.get::<_, i64>(0))
                .unwrap_or(0)
                > 0
    }

    /// Edat que una persona fa durant l'any en què comença l'exercici
    fn edat_categoria(naixement: Option<&str>, any: i32) -> Option<i64> {
        let a: i64 = naixement?.get(..4)?.parse().ok()?;
        Some((any as i64 - a).max(0))
    }

    fn categoria_edat(cats: &[Valors], naixement: Option<&str>, any: i32) -> Option<String> {
        let e = Self::edat_categoria(naixement, any)?;
        cats.iter()
            .find(|c| e >= c.i("edat_min").unwrap_or(0) && e <= c.i("edat_max").unwrap_or(0))
            .map(|c| c.txt("nom"))
    }

    fn valors_usats(&self, taula: &str, col: &str) -> Result<Vec<String>> {
        Ok(self
            .consulta(
                &format!("SELECT DISTINCT {col} AS v FROM {taula} WHERE COALESCE({col}, '') <> '' ORDER BY {col} COLLATE ALFA LIMIT 200"),
                [],
            )?
            .iter()
            .map(|f| f.txt("v"))
            .collect())
    }

    /// Els informes que pot veure la persona que ha entrat
    pub fn informes(&self) -> Vec<EntradaInforme> {
        INFORMES
            .iter()
            .filter(|(k, cap, _, m)| self.pot(cap) && m.is_none_or(|m| self.modul_actiu(m)) && (*k != "categories" || self.te_categories()))
            .map(|(k, _, ic, _)| EntradaInforme {
                clau: k,
                icona: ic,
                titol: self.t(&format!("inf.{k}")),
                text: self.t(&format!("inf.{k}_text")),
            })
            .collect()
    }

    fn comprova_informe(&self, clau: &str) -> Result<()> {
        if self.informes().iter().any(|i| i.clau == clau) {
            Ok(())
        } else {
            Err(Error::NoTrobat(self.t("err.no_trobat")))
        }
    }

    fn params_informe(&self, clau: &str, p: &Params) -> Result<Vec<Param>> {
        let g = |k: &str| p.get(k).cloned().unwrap_or_default();
        let curs_actual = self.curs_actual()?.unwrap_or(0);
        let curs = p.get("curs").and_then(|c| c.parse().ok()).unwrap_or(curs_actual);
        let cursos =
            || -> Result<Vec<(String, String)>> { Ok(self.opcions_ref("cursos")?.into_iter().map(|(i, n)| (i.to_string(), n)).collect()) };
        Ok(match clau {
            "alumnes_grup" => vec![
                sel("curs", self.t("camp.curs_id"), cursos()?, curs.to_string(), None),
                sel(
                    "grup",
                    self.t("camp.grup_id"),
                    self.opcions_grups(curs)?,
                    g("grup"),
                    Some(self.t("llist.tria_grup")),
                ),
            ],
            "socis" => vec![
                sel(
                    "tipus",
                    self.t("camp.tipus"),
                    self.opcions_ref("tipus_socis")?
                        .into_iter()
                        .map(|(i, n)| (i.to_string(), n))
                        .collect(),
                    g("tipus"),
                    Some(self.t("filtre.tots")),
                ),
                Param {
                    nom: "baixes",
                    etiqueta: self.t("mostra_baixes"),
                    tipus: "check",
                    opcions: vec![],
                    buit: None,
                    valor: g("baixes"),
                    ajuda: None,
                },
            ],
            "musics" => vec![sel(
                "agrupacio",
                self.t("camp.agrupacio_id"),
                self.consulta("SELECT id, nom FROM agrupacions WHERE estat = 'actiu' ORDER BY nom", [])?
                    .iter()
                    .map(|f| (f.txt("id"), f.txt("nom")))
                    .collect(),
                g("agrupacio"),
                Some(self.t("llist.tria_agrupacio")),
            )],
            "consentiments" => vec![sel(
                "grup",
                self.t("camp.grup_id"),
                self.opcions_grups(curs_actual)?,
                g("grup"),
                Some(self.t("llist.tot_alumnat")),
            )],
            "antiguitat" => vec![
                Param {
                    nom: "any",
                    etiqueta: self.t("antig.any"),
                    tipus: "number",
                    opcions: vec![],
                    buit: None,
                    valor: p.get("any").cloned().unwrap_or_else(|| avui()[..4].to_string()),
                    ajuda: None,
                },
                Param {
                    nom: "fites",
                    etiqueta: self.t("antig.fites"),
                    tipus: "text",
                    opcions: vec![],
                    buit: None,
                    valor: p
                        .get("fites")
                        .cloned()
                        .unwrap_or_else(|| self.cfg("antiguitat_fites").unwrap_or_else(|| "25, 50".into())),
                    ajuda: Some(self.t("antig.fites_ajuda")),
                },
                Param {
                    nom: "tots",
                    etiqueta: self.t("antig.tots"),
                    tipus: "check",
                    opcions: vec![],
                    buit: None,
                    valor: g("tots"),
                    ajuda: None,
                },
            ],
            "memoria" => vec![sel("curs", self.t("camp.curs_id"), cursos()?, curs.to_string(), None)],
            "categories" => {
                let mut q = vec![
                    ("socis".to_string(), self.t("ent.socis")),
                    ("persones".to_string(), self.t("ent.persones")),
                ];
                if self.modul_actiu("escola") {
                    q.push(("alumnes".into(), self.t("ent.alumnes")));
                }
                if self.modul_actiu("agrupacions") {
                    q.push(("membres".into(), self.t("ent.membres")));
                }
                vec![sel(
                    "qui",
                    self.t("cat.qui"),
                    q,
                    p.get("qui").cloned().unwrap_or_else(|| "socis".into()),
                    None,
                )]
            }
            "llicencies" => vec![sel(
                "temporada",
                self.t("camp.temporada"),
                self.valors_usats("llicencies", "temporada")?
                    .into_iter()
                    .map(|t| (t.clone(), t))
                    .collect(),
                p.get("temporada")
                    .cloned()
                    .unwrap_or_else(|| self.nom_exercici(self.any_exercici())),
                Some(self.t("filtre.tots")),
            )],
            _ => vec![],
        })
    }

    /// Un informe amb els seus paràmetres (sense dades si en falta algun)
    pub fn informe(&mut self, clau: &str, p: &Params) -> Result<PaginaInforme> {
        self.comprova_informe(clau)?;
        let params = self.params_informe(clau, p)?;
        let informe = self.dades_informe(clau, p)?;
        let falta = informe.is_none().then(|| {
            self.t(if clau == "musics" {
                "llist.tria_agrupacio"
            } else {
                "llist.tria_grup"
            })
        });
        Ok(PaginaInforme {
            clau: clau.into(),
            titol: self.t(&format!("inf.{clau}")),
            params,
            informe,
            falta,
        })
    }

    /// L'informe en CSV. Retorna (nom del fitxer, contingut)
    pub fn csv_informe(&mut self, clau: &str, p: &Params) -> Result<(String, String)> {
        self.comprova_informe(clau)?;
        let d = self
            .dades_informe(clau, p)?
            .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
        let mut files = vec![vec![d.titol.clone()]];
        for s in &d.seccions {
            if let Some(t) = &s.titol {
                files.push(vec![]);
                files.push(vec![t.clone()]);
            }
            files.push(s.cols.clone());
            for f in &s.files {
                files.push(f.iter().map(|v| v.replace('\n', " / ")).collect());
            }
            if !s.peu.is_empty() {
                files.push(s.peu.clone());
            }
        }
        self.audita("exporta", None, None, Some(clau))?;
        Ok((format!("{clau}-{}.csv", Local::now().format("%Y%m%d")), csv(&files)))
    }

    /// L'informe per a imprimir
    pub fn doc_informe(&mut self, clau: &str, p: &Params) -> Result<Document> {
        self.comprova_informe(clau)?;
        let d = self
            .dades_informe(clau, p)?
            .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
        self.audita("llistat", None, None, Some(clau))?;
        let mut b = vec![Bloc::Apartat { text: d.titol.clone() }];
        if let Some(s) = &d.subtitol {
            b.push(Bloc::Subtitol { text: s.clone() });
        }
        for s in d.seccions {
            if let Some(t) = s.titol {
                b.push(Bloc::Apartat { text: t });
            }
            b.push(Bloc::Taula {
                forma: "llistat",
                cap: s.cols,
                num: s.num,
                files: s
                    .files
                    .into_iter()
                    .map(|f| f.into_iter().map(crate::documents::td).collect::<Vec<Cela>>())
                    .collect(),
                destacats: s.destacats,
                peu: s.peu,
                buit: Some(self.t("cap_element")),
            });
        }
        let nota = d.nota.map(|n| format!("{n} ")).unwrap_or_default();
        b.push(crate::documents::p(
            "peu",
            format!("{nota}{}", self.tf("llist.generat", &[&ara_llegible()])),
        ));
        Ok(Document {
            titol: d.titol.clone(),
            resum: d.titol,
            consell: self.t("llist.consell"),
            capcalera: self.capcalera_document(),
            fulls: vec![Full {
                classe: "llistat",
                capcalera: true,
                blocs: b,
            }],
        })
    }

    fn dades_informe(&mut self, clau: &str, p: &Params) -> Result<Option<Informe>> {
        let g = |k: &str| p.get(k).cloned().unwrap_or_default();
        let id = |k: &str| p.get(k).and_then(|v| v.parse::<i64>().ok());
        let avui = avui();
        Ok(Some(match clau {
            "alumnes_grup" => {
                let Some(grup) = self.consulta_una(
                    &format!(
                        "SELECT g.*, a.nom AS assignatura, c.nom AS curs, {NOM_PERSONA_SQL} AS professor FROM grups g \
                         JOIN assignatures a ON a.id = g.assignatura_id JOIN cursos c ON c.id = g.curs_id \
                         LEFT JOIN professors pr ON pr.id = g.professor_id LEFT JOIN persones p ON p.id = pr.persona_id WHERE g.id = ?"
                    ),
                    [id("grup").unwrap_or(0)],
                )?
                else {
                    return Ok(None);
                };
                let alumnes = self.consulta(
                    "SELECT p.*, al.nia FROM matricula_grups mg JOIN matricules m ON m.id = mg.matricula_id JOIN alumnes al ON al.id = m.alumne_id \
                     JOIN persones p ON p.id = al.persona_id WHERE mg.grup_id = ? AND m.estat = 'actiu' ORDER BY p.cognoms, p.nom",
                    [grup.i("id").unwrap_or(0)],
                )?;
                let amb_nia = alumnes.iter().any(|a| a.s("nia").is_some());
                let mut files = vec![];
                let mut destacats = vec![];
                for (j, a) in alumnes.iter().enumerate() {
                    let tutors = self.tutors_persona(a.i("id").unwrap_or(0))?;
                    let mut f = vec![nom_llista(a)];
                    if amb_nia {
                        f.push(a.txt("nia"));
                    }
                    let llista = |k: &str| -> String {
                        if tutors.is_empty() {
                            a.txt(k)
                        } else {
                            tutors.iter().filter_map(|t| t.s(k)).collect::<Vec<_>>().join("\n")
                        }
                    };
                    f.push(
                        a.s("data_naixement")
                            .and_then(|n| edat(&n, &avui))
                            .map(|e| e.to_string())
                            .unwrap_or_default(),
                    );
                    f.push(
                        tutors
                            .iter()
                            .map(|t| {
                                let r = t
                                    .s("tipus_relacio")
                                    .map(|r| format!(" ({})", self.t(&format!("opt.{r}"))))
                                    .unwrap_or_default();
                                format!("{}{r}", nom_natural(t))
                            })
                            .collect::<Vec<_>>()
                            .join("\n"),
                    );
                    f.push(llista("telefon"));
                    f.push(llista("email"));
                    let ci = a.s("consentiment_imatge").unwrap_or_else(|| "pendent".into());
                    f.push(self.t(&format!("imatge.{ci}")));
                    if ci != "autoritza" {
                        destacats.push(j);
                    }
                    files.push(f);
                }
                let mut cols = vec![self.t("ent1.alumnes")];
                if amb_nia {
                    cols.push(self.t("camp.nia"));
                }
                cols.extend(["llist.edat", "llist.tutors", "camp.telefon", "camp.email", "llist.imatge"].map(|k| self.t(k)));
                let prof = grup
                    .s("professor")
                    .map(|p| format!(" · {}: {p}", self.t("camp.professor_id")))
                    .unwrap_or_default();
                Informe {
                    titol: format!("{} · {}", grup.txt("assignatura"), grup.txt("nom")),
                    subtitol: Some(format!("{} {}{prof}", self.t("camp.curs_id"), grup.txt("curs"))),
                    seccions: vec![Seccio {
                        titol: None,
                        cols,
                        num: vec![if amb_nia { 2 } else { 1 }],
                        files,
                        destacats,
                        peu: vec![],
                    }],
                    nota: Some(self.t("llist.nota_imatge")),
                }
            }
            "socis" => {
                let mut on = if g("baixes") == "1" {
                    "1=1".to_string()
                } else {
                    "s.estat = 'actiu'".into()
                };
                let mut vals: Vec<rusqlite::types::Value> = vec![];
                if !g("tipus").is_empty() {
                    on += " AND s.tipus = ?";
                    vals.push(g("tipus").into());
                }
                let socis = self.consulta(
                    &format!(
                        "SELECT s.*, p.nom, p.cognoms, p.document, p.telefon, p.email FROM socis s JOIN persones p ON p.id = s.persona_id WHERE {on} \
                         ORDER BY (COALESCE(s.numero, '') = ''), CAST(s.numero AS INTEGER), s.numero, p.cognoms, p.nom"
                    ),
                    rusqlite::params_from_iter(vals),
                )?;
                let tipus: HashMap<String, String> = self
                    .opcions_ref("tipus_socis")?
                    .into_iter()
                    .map(|(i, n)| (i.to_string(), n))
                    .collect();
                let files = socis
                    .iter()
                    .map(|s| {
                        let mut alta = s.s("data_alta").map(|d| dl(&d)).unwrap_or_default();
                        if s.txt("estat") != "actiu" {
                            alta += &format!(" · {}", self.t("opt.baixa"));
                        }
                        vec![
                            s.txt("numero"),
                            nom_llista(s),
                            s.txt("document"),
                            s.txt("telefon"),
                            s.txt("email"),
                            tipus.get(&s.txt("tipus")).cloned().unwrap_or_default(),
                            alta,
                        ]
                    })
                    .collect();
                let mut sub = self.tf("n_resultats", &[&socis.len().to_string()]);
                if let Some(t) = tipus.get(&g("tipus")) {
                    sub += &format!(" · {t}");
                }
                Informe {
                    titol: self.t("llist.socis_titol"),
                    subtitol: Some(sub),
                    seccions: vec![Seccio {
                        cols: [
                            "camp.numero",
                            "ent1.socis",
                            "camp.document",
                            "camp.telefon",
                            "camp.email",
                            "camp.tipus",
                            "camp.data_alta",
                        ]
                        .map(|k| self.t(k))
                        .to_vec(),
                        num: vec![0],
                        files,
                        ..Default::default()
                    }],
                    nota: None,
                }
            }
            "musics" => {
                let Some(agr) = self.consulta_una("SELECT * FROM agrupacions WHERE id = ?", [id("agrupacio").unwrap_or(0)])? else {
                    return Ok(None);
                };
                let membres = self.consulta(
                    "SELECT m.*, p.nom, p.cognoms, p.telefon, p.email FROM membres m JOIN persones p ON p.id = m.persona_id \
                     WHERE m.agrupacio_id = ? AND m.estat = 'actiu' ORDER BY COALESCE(NULLIF(m.instrument_veu, ''), 'zzz'), p.cognoms, p.nom",
                    [agr.i("id").unwrap_or(0)],
                )?;
                let mut seccions: Vec<(String, Seccio)> = vec![];
                let cols = ["llist.music", "camp.funcio", "camp.telefon", "camp.email", "camp.data_alta"]
                    .map(|k| self.t(k))
                    .to_vec();
                for m in &membres {
                    let inst = m
                        .s("instrument_veu")
                        .map(|x| x.trim().to_string())
                        .filter(|x| !x.is_empty())
                        .unwrap_or_else(|| self.t("llist.sense_instrument"));
                    let clau = inst.to_lowercase();
                    let pos = match seccions.iter().position(|(k, _)| *k == clau) {
                        Some(i) => i,
                        None => {
                            seccions.push((
                                clau,
                                Seccio {
                                    titol: Some(inst),
                                    cols: cols.clone(),
                                    ..Default::default()
                                },
                            ));
                            seccions.len() - 1
                        }
                    };
                    let funcio = m
                        .s("funcio")
                        .filter(|f| f != "membre")
                        .map(|f| self.t(&format!("opt.{f}")))
                        .unwrap_or_default();
                    seccions[pos].1.files.push(vec![
                        nom_llista(m),
                        funcio,
                        m.txt("telefon"),
                        m.txt("email"),
                        m.s("data_alta").map(|d| dl(&d)).unwrap_or_default(),
                    ]);
                }
                Informe {
                    titol: agr.txt("nom"),
                    subtitol: Some(self.tf("llist.n_musics", &[&membres.len().to_string()])),
                    seccions: seccions
                        .into_iter()
                        .map(|(_, mut s)| {
                            s.titol = s.titol.map(|t| format!("{t} ({})", s.files.len()));
                            s
                        })
                        .collect(),
                    nota: None,
                }
            }
            "consentiments" => {
                let curs = self.curs_actual()?;
                let (persones, titol) = if let Some(gr) = id("grup") {
                    let ps = self.consulta(
                        "SELECT DISTINCT p.* FROM matricula_grups mg JOIN matricules m ON m.id = mg.matricula_id JOIN alumnes al ON al.id = m.alumne_id \
                         JOIN persones p ON p.id = al.persona_id WHERE mg.grup_id = ? AND m.estat = 'actiu' ORDER BY p.cognoms, p.nom",
                        [gr],
                    )?;
                    let nom = self
                        .opcions_grups(curs.unwrap_or(0))?
                        .into_iter()
                        .find(|(k, _)| *k == gr.to_string())
                        .map(|x| x.1)
                        .unwrap_or_default();
                    (ps, nom)
                } else {
                    let ps = self.consulta(
                        "SELECT DISTINCT p.* FROM matricules m JOIN alumnes al ON al.id = m.alumne_id JOIN persones p ON p.id = al.persona_id \
                         WHERE m.curs_id = ? AND m.estat = 'actiu' ORDER BY p.cognoms, p.nom",
                        [curs.unwrap_or(0)],
                    )?;
                    let nc: Option<String> = match curs {
                        Some(c) => self.conn.query_row("SELECT nom FROM cursos WHERE id = ?", [c], |r| r.get(0)).ok(),
                        None => None,
                    };
                    (
                        ps,
                        format!(
                            "{}{}",
                            self.t("llist.tot_alumnat"),
                            nc.map(|n| format!(" · {n}")).unwrap_or_default()
                        ),
                    )
                };
                let compte = |v: &str| {
                    persones
                        .iter()
                        .filter(|p| p.s("consentiment_imatge").as_deref().unwrap_or("pendent") == v)
                        .count()
                        .to_string()
                };
                let destacats = persones
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.s("consentiment_imatge").as_deref() != Some("autoritza"))
                    .map(|(i, _)| i)
                    .collect();
                let files = persones
                    .iter()
                    .map(|p| {
                        vec![
                            nom_llista(p),
                            p.s("data_naixement")
                                .and_then(|n| edat(&n, &avui))
                                .map(|e| e.to_string())
                                .unwrap_or_default(),
                            self.t(&format!(
                                "imatge.{}",
                                p.s("consentiment_imatge").unwrap_or_else(|| "pendent".into())
                            )),
                            p.s("consentiment_data").map(|d| dl(&d)).unwrap_or_default(),
                        ]
                    })
                    .collect();
                Informe {
                    titol: format!("{} · {titol}", self.t("llist.consent_titol")),
                    subtitol: Some(self.tf(
                        "llist.consent_resum",
                        &[&compte("autoritza"), &compte("no_autoritza"), &compte("pendent")],
                    )),
                    seccions: vec![Seccio {
                        titol: None,
                        cols: ["ent1.alumnes", "llist.edat", "llist.imatge", "camp.consentiment_data"]
                            .map(|k| self.t(k))
                            .to_vec(),
                        num: vec![1],
                        files,
                        destacats,
                        peu: vec![],
                    }],
                    nota: Some(self.t("llist.nota_imatge")),
                }
            }
            "antiguitat" => self.dades_antiguitat(p)?,
            "memoria" => self.dades_memoria(id("curs"))?,
            "categories" => self.dades_categories(&g("qui"))?,
            "llicencies" => {
                let temporada = p
                    .get("temporada")
                    .cloned()
                    .unwrap_or_else(|| self.nom_exercici(self.any_exercici()));
                let files = self.consulta(
                    "SELECT l.*, p.nom, p.cognoms, p.data_naixement, a.nom AS agrupacio FROM llicencies l JOIN persones p ON p.id = l.persona_id \
                     LEFT JOIN agrupacions a ON a.id = l.agrupacio_id WHERE l.estat <> 'baixa' AND (?1 = '' OR l.temporada = ?1) \
                     ORDER BY a.nom COLLATE ALFA, p.cognoms COLLATE ALFA, p.nom COLLATE ALFA",
                    [&temporada],
                )?;
                let cats = self.llista_categories()?;
                let any = self.any_exercici();
                let cols = [
                    "ent1.persones",
                    "llist.categoria",
                    "camp.federacio",
                    "camp.numero_llicencia",
                    "camp.data_caducitat",
                    "camp.revisio_medica",
                    "camp.estat_llicencia",
                ]
                .map(|k| self.t(k))
                .to_vec();
                let mut seccions: Vec<Seccio> = vec![];
                let prop = crate::associacio::d_mes(30);
                for l in &files {
                    let clau = l.s("agrupacio").unwrap_or_else(|| self.t("llic.sense_agrupacio"));
                    let pos = match seccions.iter().position(|s| s.titol.as_deref() == Some(&clau)) {
                        Some(i) => i,
                        None => {
                            seccions.push(Seccio {
                                titol: Some(clau),
                                cols: cols.clone(),
                                ..Default::default()
                            });
                            seccions.len() - 1
                        }
                    };
                    let caduca = |k: &str| l.s(k).is_some_and(|d| d <= prop);
                    if caduca("data_caducitat") || caduca("revisio_medica") {
                        let n = seccions[pos].files.len();
                        seccions[pos].destacats.push(n);
                    }
                    seccions[pos].files.push(vec![
                        nom_llista(l),
                        Self::categoria_edat(&cats, l.s("data_naixement").as_deref(), any).unwrap_or_default(),
                        l.txt("federacio"),
                        l.txt("numero"),
                        l.s("data_caducitat").map(|d| dl(&d)).unwrap_or_default(),
                        l.s("revisio_medica").map(|d| dl(&d)).unwrap_or_default(),
                        self.t(&format!("opt.{}", l.txt("estat"))),
                    ]);
                }
                Informe {
                    titol: format!(
                        "{}{}",
                        self.t("inf.llicencies"),
                        if temporada.is_empty() {
                            String::new()
                        } else {
                            format!(" · {temporada}")
                        }
                    ),
                    subtitol: Some(self.tf("n_resultats", &[&files.len().to_string()])),
                    seccions,
                    nota: Some(self.t("llic.nota_informe")),
                }
            }
            "federades" => {
                let files = self.consulta(
                    &format!(
                        "SELECT e.*, {NOM_PERSONA_SQL} AS representant, p.telefon AS tel_rep, p.email AS email_rep FROM entitats_federades e \
                         LEFT JOIN persones p ON p.id = e.persona_id WHERE e.estat = 'actiu' \
                         ORDER BY (COALESCE(e.numero, '') = ''), CAST(e.numero AS INTEGER), e.nom COLLATE ALFA"
                    ),
                    [],
                )?;
                let total: f64 = files.iter().filter_map(|e| e.n("quota")).sum();
                Informe {
                    titol: self.t("inf.federades"),
                    subtitol: Some(self.tf("n_resultats", &[&files.len().to_string()])),
                    seccions: vec![Seccio {
                        titol: None,
                        cols: [
                            "camp.numero_federada",
                            "camp.nom",
                            "camp.cif",
                            "camp.poblacio",
                            "camp.representant",
                            "camp.telefon",
                            "camp.email",
                            "camp.quota",
                        ]
                        .map(|k| self.t(k))
                        .to_vec(),
                        num: vec![0, 7],
                        files: files
                            .iter()
                            .map(|e| {
                                vec![
                                    e.txt("numero"),
                                    e.txt("nom"),
                                    e.txt("cif"),
                                    e.txt("poblacio"),
                                    e.txt("representant"),
                                    e.s("telefon").or(e.s("tel_rep")).unwrap_or_default(),
                                    e.s("email").or(e.s("email_rep")).unwrap_or_default(),
                                    e.n("quota").map(euros).unwrap_or_default(),
                                ]
                            })
                            .collect(),
                        destacats: vec![],
                        peu: vec![
                            String::new(),
                            self.t("total"),
                            String::new(),
                            String::new(),
                            String::new(),
                            String::new(),
                            String::new(),
                            euros(total),
                        ],
                    }],
                    nota: None,
                }
            }
            "carrecs_festa" => {
                let files = self.consulta(
                    "SELECT c.*, p.nom, p.cognoms FROM carrecs_festa c JOIN persones p ON p.id = c.persona_id ORDER BY c.exercici DESC, c.id",
                    [],
                )?;
                let cols = ["camp.carrec_festa", "ent1.persones", "camp.data_proclamacio"]
                    .map(|k| self.t(k))
                    .to_vec();
                let mut seccions: Vec<(String, Seccio)> = vec![];
                for c in &files {
                    let ex = c.txt("exercici");
                    let pos = match seccions.iter().position(|(k, _)| *k == ex) {
                        Some(i) => i,
                        None => {
                            seccions.push((
                                ex.clone(),
                                Seccio {
                                    titol: Some(self.tf("festa.exercici", &[&ex])),
                                    cols: cols.clone(),
                                    ..Default::default()
                                },
                            ));
                            seccions.len() - 1
                        }
                    };
                    seccions[pos].1.files.push(vec![
                        c.txt("carrec"),
                        nom_llista(c),
                        c.s("data").map(|d| dl(&d)).unwrap_or_default(),
                    ]);
                }
                Informe {
                    titol: self.t("inf.carrecs_festa"),
                    subtitol: Some(self.tf("n_resultats", &[&files.len().to_string()])),
                    seccions: seccions.into_iter().map(|x| x.1).collect(),
                    nota: None,
                }
            }
            _ => return Ok(None),
        }))
    }

    fn dades_antiguitat(&mut self, p: &Params) -> Result<Informe> {
        let any: i32 = p
            .get("any")
            .and_then(|a| a.parse::<i32>().ok())
            .unwrap_or_else(|| avui()[..4].parse::<i32>().unwrap_or(2026))
            .clamp(1900, 2200);
        let text_fites = p
            .get("fites")
            .cloned()
            .unwrap_or_else(|| self.cfg("antiguitat_fites").unwrap_or_else(|| "25, 50".into()));
        let mut fites: Vec<i32> = text_fites
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|x| x.parse().ok())
            .filter(|n| *n > 0 && *n < 120)
            .collect();
        fites.sort();
        fites.dedup();
        let llista_fites = fites.iter().map(|f| f.to_string()).collect::<Vec<_>>().join(", ");
        if p.get("fites").is_some_and(|f| !f.is_empty()) && self.pot("socis.edit") {
            crate::db::desa_config(&self.conn, "antiguitat_fites", Some(&llista_fites))?;
        }
        let cols_soci = ["ent1.socis", "camp.numero", "camp.data_alta", "antig.anys"]
            .map(|k| self.t(k))
            .to_vec();
        let cols_music = ["llist.music", "ent.agrupacions", "antig.primera_alta", "antig.anys"]
            .map(|k| self.t(k))
            .to_vec();
        let musics = self.consulta(
            "SELECT p.id, p.nom, p.cognoms, MIN(m.data_alta) AS alta, GROUP_CONCAT(DISTINCT CASE WHEN m.estat = 'actiu' THEN a.nom END) AS agrupacions \
             FROM membres m JOIN persones p ON p.id = m.persona_id JOIN agrupacions a ON a.id = m.agrupacio_id \
             WHERE m.data_alta IS NOT NULL AND p.id IN (SELECT persona_id FROM membres WHERE estat = 'actiu') GROUP BY p.id ORDER BY alta, p.cognoms",
            [],
        )?;
        let socis = self.consulta(
            "SELECT s.*, p.nom, p.cognoms FROM socis s JOIN persones p ON p.id = s.persona_id WHERE s.estat = 'actiu' AND s.data_alta IS NOT NULL \
             ORDER BY s.data_alta, p.cognoms",
            [],
        )?;
        let any_de = |f: &Valors, k: &str| f.s(k).and_then(|d| d.get(..4).and_then(|a| a.parse::<i32>().ok())).unwrap_or(0);
        let fila_soci = |x: &Valors, n: i32| vec![nom_llista(x), x.txt("numero"), dl(&x.txt("data_alta")), n.to_string()];
        let fila_music = |x: &Valors, n: i32| {
            vec![
                nom_llista(x),
                x.txt("agrupacions").replace(',', ", "),
                dl(&x.txt("alta")),
                n.to_string(),
            ]
        };
        let mut seccions = vec![];
        for n in &fites {
            seccions.push(Seccio {
                titol: Some(self.tf("antig.socis_fita", &[&n.to_string(), &any.to_string()])),
                cols: cols_soci.clone(),
                num: vec![1, 3],
                files: socis
                    .iter()
                    .filter(|x| any_de(x, "data_alta") == any - n)
                    .map(|x| fila_soci(x, *n))
                    .collect(),
                ..Default::default()
            });
            seccions.push(Seccio {
                titol: Some(self.tf("antig.musics_fita", &[&n.to_string(), &any.to_string()])),
                cols: cols_music.clone(),
                num: vec![3],
                files: musics
                    .iter()
                    .filter(|x| any_de(x, "alta") == any - n)
                    .map(|x| fila_music(x, *n))
                    .collect(),
                ..Default::default()
            });
        }
        if p.get("tots").is_some_and(|v| v == "1") {
            seccions.push(Seccio {
                titol: Some(self.t("antig.tots_socis")),
                cols: cols_soci,
                num: vec![1, 3],
                files: socis.iter().map(|x| fila_soci(x, any - any_de(x, "data_alta"))).collect(),
                ..Default::default()
            });
            seccions.push(Seccio {
                titol: Some(self.t("antig.tots_musics")),
                cols: cols_music,
                num: vec![3],
                files: musics.iter().map(|x| fila_music(x, any - any_de(x, "alta"))).collect(),
                ..Default::default()
            });
        }
        Ok(Informe {
            titol: self.tf("antig.titol", &[&any.to_string()]),
            subtitol: Some(self.tf("antig.subtitol", &[&llista_fites])),
            seccions,
            nota: Some(self.t("antig.nota")),
        })
    }

    fn dades_categories(&self, qui: &str) -> Result<Informe> {
        let qui = if ["socis", "alumnes", "membres", "persones"].contains(&qui) {
            qui
        } else {
            "socis"
        };
        let any = self.any_exercici();
        let sql = match qui {
            "alumnes" => "SELECT p.*, NULL AS numero FROM alumnes al JOIN persones p ON p.id = al.persona_id WHERE al.estat = 'actiu'",
            "membres" => "SELECT DISTINCT p.*, NULL AS numero FROM membres m JOIN persones p ON p.id = m.persona_id WHERE m.estat = 'actiu'",
            "persones" => "SELECT p.*, (SELECT s.numero FROM socis s WHERE s.persona_id = p.id AND s.estat = 'actiu' LIMIT 1) AS numero FROM persones p WHERE p.actiu = 1",
            _ => "SELECT p.*, s.numero FROM socis s JOIN persones p ON p.id = s.persona_id WHERE s.estat = 'actiu'",
        };
        let persones = self.consulta(
            &format!("{sql} ORDER BY p.data_naixement DESC, p.cognoms COLLATE ALFA, p.nom COLLATE ALFA"),
            [],
        )?;
        let cols = ["ent1.persones", "camp.numero", "camp.data_naixement", "llist.edat_exercici"]
            .map(|k| self.t(k))
            .to_vec();
        let cats = self.llista_categories()?;
        let mut seccions: Vec<(String, Seccio)> = cats
            .iter()
            .map(|c| {
                (
                    c.txt("nom"),
                    Seccio {
                        titol: Some(format!(
                            "{} ({})",
                            c.txt("nom"),
                            self.tf(
                                "cat.edats",
                                &[&c.i("edat_min").unwrap_or(0).to_string(), &c.i("edat_max").unwrap_or(0).to_string()]
                            )
                        )),
                        cols: cols.clone(),
                        num: vec![1, 3],
                        ..Default::default()
                    },
                )
            })
            .collect();
        let mut sense = Seccio {
            titol: Some(self.t("cat.sense")),
            cols: cols.clone(),
            num: vec![1, 3],
            ..Default::default()
        };
        for pe in &persones {
            let n = pe.s("data_naixement");
            let fila = vec![
                nom_llista(pe),
                pe.txt("numero"),
                n.as_deref().map(dl).unwrap_or_default(),
                Self::edat_categoria(n.as_deref(), any).map(|e| e.to_string()).unwrap_or_default(),
            ];
            match Self::categoria_edat(&cats, n.as_deref(), any).and_then(|c| seccions.iter().position(|(k, _)| *k == c)) {
                Some(i) => seccions[i].1.files.push(fila),
                None => sense.files.push(fila),
            }
        }
        let mut v: Vec<Seccio> = seccions
            .into_iter()
            .map(|(_, mut s)| {
                s.titol = s.titol.map(|t| format!("{t} · {}", s.files.len()));
                s
            })
            .collect();
        if !sense.files.is_empty() {
            sense.titol = sense.titol.map(|t| format!("{t} · {}", sense.files.len()));
            v.push(sense);
        }
        Ok(Informe {
            titol: format!("{} · {}", self.t("inf.categories"), self.nom_exercici(any)),
            subtitol: Some(self.tf("cat.subtitol", &[&persones.len().to_string(), &any.to_string()])),
            seccions: v,
            nota: Some(self.t("cat.nota")),
        })
    }

    fn dades_memoria(&self, curs: Option<i64>) -> Result<Informe> {
        let curs = match curs {
            Some(c) => Some(c),
            None => self.curs_actual()?,
        };
        let curs = match curs {
            Some(c) => self.consulta_una("SELECT * FROM cursos WHERE id = ?", [c])?,
            None => None,
        };
        let r = curs.as_ref().and_then(|c| c.s("data_inici")).unwrap_or_else(avui);
        let n = |sql: &str, p: &[&dyn rusqlite::ToSql]| -> i64 { self.conn.query_row(sql, p, |r| r.get(0)).unwrap_or(0) };
        let mut seccions = vec![];
        let simple = |titol: String, cols: Vec<String>, num: Vec<usize>, files: Vec<Vec<String>>, peu: Vec<String>| Seccio {
            titol: Some(titol),
            cols,
            num,
            files,
            destacats: vec![],
            peu,
        };
        if let (Some(c), true) = (&curs, self.modul_actiu("escola")) {
            let cid = c.i("id").unwrap_or(0);
            let alumnes = self.consulta(
                "SELECT DISTINCT p.* FROM matricules m JOIN alumnes al ON al.id = m.alumne_id JOIN persones p ON p.id = al.persona_id \
                 WHERE m.curs_id = ? AND m.estat = 'actiu'",
                [cid],
            )?;
            let trams = [(0, 7), (8, 12), (13, 17), (18, 25), (26, 200)];
            let mut compte = vec![0; trams.len() + 1];
            let mut menors = 0;
            for a in &alumnes {
                match a.s("data_naixement").and_then(|d| edat(&d, &r)) {
                    None => compte[trams.len()] += 1,
                    Some(e) => {
                        if e < 18 {
                            menors += 1;
                        }
                        for (i, (de, fins)) in trams.iter().enumerate() {
                            if e >= *de && e <= *fins {
                                compte[i] += 1;
                            }
                        }
                    }
                }
            }
            let mut files: Vec<Vec<String>> = trams
                .iter()
                .enumerate()
                .map(|(i, (de, fins))| {
                    let et = if *de == 0 {
                        self.tf("mem.fins", &[&fins.to_string()])
                    } else if *fins >= 200 {
                        self.tf("mem.o_mes", &[&de.to_string()])
                    } else {
                        self.tf("mem.de_a", &[&de.to_string(), &fins.to_string()])
                    };
                    vec![et, compte[i].to_string()]
                })
                .collect();
            if compte[trams.len()] > 0 {
                files.push(vec![self.t("mem.sense_data"), compte[trams.len()].to_string()]);
            }
            seccions.push(simple(
                self.tf("mem.alumnes_edat", &[&alumnes.len().to_string()]),
                vec![self.t("llist.edat"), self.t("mem.alumnes")],
                vec![1],
                files,
                vec![
                    self.tf("mem.menors_majors", &[&menors.to_string(), &(alumnes.len() - menors).to_string()]),
                    String::new(),
                ],
            ));
            seccions.push(simple(
                self.t("mem.per_assignatura"),
                vec![self.t("camp.assignatura_id"), self.t("ent.grups"), self.t("mem.alumnes")],
                vec![1, 2],
                self.consulta(
                    "SELECT a.nom, COUNT(DISTINCT g.id) AS grups, COUNT(DISTINCT CASE WHEN m.estat = 'actiu' THEN m.alumne_id END) AS alumnes \
                     FROM grups g JOIN assignatures a ON a.id = g.assignatura_id LEFT JOIN matricula_grups mg ON mg.grup_id = g.id \
                     LEFT JOIN matricules m ON m.id = mg.matricula_id WHERE g.curs_id = ? GROUP BY a.id ORDER BY a.nom",
                    [cid],
                )?
                .iter()
                .map(|f| vec![f.txt("nom"), f.txt("grups"), f.txt("alumnes")])
                .collect(),
                vec![],
            ));
            let mut pobs: Vec<(String, i64)> = vec![];
            for a in &alumnes {
                let pob = a
                    .s("poblacio")
                    .map(|x| x.trim().to_string())
                    .filter(|x| !x.is_empty())
                    .unwrap_or_else(|| self.t("mem.sense_poblacio"));
                match pobs.iter_mut().find(|(k, _)| *k == pob) {
                    Some(x) => x.1 += 1,
                    None => pobs.push((pob, 1)),
                }
            }
            pobs.sort_by_key(|b| std::cmp::Reverse(b.1));
            seccions.push(simple(
                self.t("mem.per_poblacio"),
                vec![self.t("camp.poblacio"), self.t("mem.alumnes")],
                vec![1],
                pobs.into_iter().map(|(k, v)| vec![k, v.to_string()]).collect(),
                vec![],
            ));
            let prof = n(
                "SELECT COUNT(DISTINCT professor_id) FROM grups WHERE curs_id = ? AND professor_id IS NOT NULL",
                &[&cid],
            );
            let grups = n("SELECT COUNT(*) FROM grups WHERE curs_id = ?", &[&cid]);
            seccions.push(simple(
                self.t("mem.escola"),
                vec![self.t("mem.concepte"), self.t("mem.total")],
                vec![1],
                vec![
                    vec![self.t("mem.professors"), prof.to_string()],
                    vec![self.t("ent.grups"), grups.to_string()],
                    vec![self.t("mem.alumnes"), alumnes.len().to_string()],
                ],
                vec![],
            ));
        }
        if self.modul_actiu("agrupacions") {
            let agr = self.consulta(
                "SELECT a.nom, COUNT(DISTINCT m.persona_id) AS musics, \
                 COUNT(DISTINCT CASE WHEN p.data_naixement > date(?, '-18 years') THEN m.persona_id END) AS menors \
                 FROM agrupacions a LEFT JOIN membres m ON m.agrupacio_id = a.id AND m.estat = 'actiu' LEFT JOIN persones p ON p.id = m.persona_id \
                 WHERE a.estat = 'actiu' GROUP BY a.id ORDER BY a.nom",
                [&r],
            )?;
            if !agr.is_empty() {
                seccions.push(simple(
                    self.t("mem.agrupacions"),
                    vec![self.t("ent1.agrupacions"), self.t("mem.musics"), self.t("mem.menors")],
                    vec![1, 2],
                    agr.iter().map(|f| vec![f.txt("nom"), f.txt("musics"), f.txt("menors")]).collect(),
                    vec![
                        self.t("mem.musics_diferents"),
                        n("SELECT COUNT(DISTINCT persona_id) FROM membres WHERE estat = 'actiu'", &[]).to_string(),
                        String::new(),
                    ],
                ));
            }
        }
        let cats = self.llista_categories()?;
        let any_ex = self.any_exercici();
        if !cats.is_empty() {
            let mut compte: HashMap<String, i64> = HashMap::new();
            for pe in self.consulta(
                "SELECT p.data_naixement FROM socis s JOIN persones p ON p.id = s.persona_id WHERE s.estat = 'actiu'",
                [],
            )? {
                let c = Self::categoria_edat(&cats, pe.s("data_naixement").as_deref(), any_ex).unwrap_or_else(|| self.t("cat.sense"));
                *compte.entry(c).or_default() += 1;
            }
            let mut noms: Vec<String> = cats.iter().map(|c| c.txt("nom")).collect();
            noms.push(self.t("cat.sense"));
            seccions.push(simple(
                self.tf("mem.per_categoria", &[&self.nom_exercici(any_ex)]),
                vec![self.t("llist.categoria"), self.t("ent.socis")],
                vec![1],
                noms.into_iter()
                    .filter_map(|c| compte.get(&c).map(|n| vec![c.clone(), n.to_string()]))
                    .collect(),
                vec![],
            ));
        }
        if self.modul_actiu("llicencies") {
            let t = self.nom_exercici(any_ex);
            seccions.push(simple(
                self.tf("mem.llicencies", &[&t]),
                vec![self.t("ent1.agrupacions"), self.t("ent.llicencies")],
                vec![1],
                self.consulta(
                    "SELECT a.nom, COUNT(*) AS n FROM llicencies l LEFT JOIN agrupacions a ON a.id = l.agrupacio_id \
                     WHERE l.estat <> 'baixa' AND l.temporada = ? GROUP BY a.id ORDER BY a.nom COLLATE ALFA",
                    [&t],
                )?
                .iter()
                .map(|f| vec![f.s("nom").unwrap_or_else(|| self.t("llic.sense_agrupacio")), f.txt("n")])
                .collect(),
                vec![],
            ));
        }
        if self.modul_actiu("entitats") {
            seccions.push(simple(
                self.t("ent.entitats_federades"),
                vec![self.t("mem.concepte"), self.t("mem.total")],
                vec![1],
                vec![vec![
                    self.t("mem.federades_actives"),
                    n("SELECT COUNT(*) FROM entitats_federades WHERE estat = 'actiu'", &[]).to_string(),
                ]],
                vec![],
            ));
        }
        let any_ref = &r[..4];
        if self.modul_actiu("activitats") {
            let act = self.consulta(
                "SELECT a.nom, a.data, (SELECT COALESCE(SUM(places), 0) FROM activitat_inscripcions i WHERE i.activitat_id = a.id) AS n \
                 FROM activitats a WHERE a.estat <> 'anullada' AND substr(a.data, 1, 4) = ? ORDER BY a.data",
                [any_ref],
            )?;
            if !act.is_empty() {
                seccions.push(simple(
                    self.tf("mem.activitats", &[any_ref]),
                    vec![self.t("camp.data"), self.t("ent1.activitats"), self.t("act.inscripcions")],
                    vec![2],
                    act.iter().map(|f| vec![dl(&f.txt("data")), f.txt("nom"), f.txt("n")]).collect(),
                    vec![],
                ));
            }
        }
        let tipus: HashMap<String, String> = self
            .opcions_ref("tipus_socis")?
            .into_iter()
            .map(|(i, n)| (i.to_string(), n))
            .collect();
        let socis = self.consulta(
            "SELECT COALESCE(tipus, '') AS tipus, COUNT(*) AS n FROM socis WHERE estat = 'actiu' GROUP BY tipus ORDER BY n DESC",
            [],
        )?;
        let total: i64 = socis.iter().filter_map(|f| f.i("n")).sum();
        seccions.push(simple(
            self.t("mem.socis"),
            vec![self.t("camp.tipus"), self.t("ent.socis")],
            vec![1],
            socis
                .iter()
                .map(|f| vec![tipus.get(&f.txt("tipus")).cloned().unwrap_or_else(|| "—".into()), f.txt("n")])
                .collect(),
            vec![self.t("mem.total"), total.to_string()],
        ));
        seccions.push(simple(
            self.tf("mem.socis_moviment", &[any_ref]),
            vec![self.t("mem.concepte"), self.t("mem.total")],
            vec![1],
            vec![
                vec![
                    self.t("mem.altes"),
                    n("SELECT COUNT(*) FROM socis WHERE substr(data_alta, 1, 4) = ?", &[&any_ref]).to_string(),
                ],
                vec![
                    self.t("mem.baixes"),
                    n("SELECT COUNT(*) FROM socis WHERE substr(data_baixa, 1, 4) = ?", &[&any_ref]).to_string(),
                ],
            ],
            vec![],
        ));
        Ok(Informe {
            titol: format!(
                "{}{}",
                self.t("mem.titol"),
                curs.as_ref().map(|c| format!(" · {}", c.txt("nom"))).unwrap_or_default()
            ),
            subtitol: Some(self.tf("mem.subtitol", &[&dl(&r)])),
            seccions,
            nota: Some(self.t("mem.nota")),
        })
    }

    /* ---------- Etiquetes ---------- */

    fn destinataris_etiquetes(&self, qui: &str) -> Result<Vec<Valors>> {
        let sql = match qui {
            "socis" => "SELECT p.* FROM socis s JOIN persones p ON p.id = s.persona_id WHERE s.estat = 'actiu' AND p.actiu = 1",
            "tutors" => {
                "SELECT DISTINCT p.* FROM tutories tu JOIN alumnes al ON al.id = tu.alumne_id JOIN persones p ON p.id = tu.tutor_id \
                 WHERE al.estat = 'actiu' AND tu.rep_comunicacions = 1 AND p.actiu = 1"
            }
            "musics" => "SELECT DISTINCT p.* FROM membres m JOIN persones p ON p.id = m.persona_id WHERE m.estat = 'actiu' AND p.actiu = 1",
            _ => "SELECT p.* FROM persones p WHERE p.actiu = 1",
        };
        self.consulta(&format!("{sql} ORDER BY p.cognoms, p.nom"), [])
    }

    /// Quantes etiquetes hi hauria per a cada grup (i quantes persones no tenen adreça)
    pub fn resum_etiquetes(&self) -> Result<Vec<ResumEtiquetes>> {
        self.requereix("persones.view")?;
        ["socis", "tutors", "musics", "totes"]
            .iter()
            .map(|k| {
                let v = self.destinataris_etiquetes(k)?;
                Ok(ResumEtiquetes {
                    qui: k.to_string(),
                    etiqueta: self.t(&format!("etiq.qui_{k}")),
                    total: v.len(),
                    sense_adreca: v.iter().filter(|p| p.s("adreca").is_none_or(|a| a.trim().is_empty())).count(),
                })
            })
            .collect()
    }

    /// Fulls d'etiquetes amb el nom i l'adreça
    pub fn doc_etiquetes(&mut self, qui: &str, format: &str, salta: usize, nomes_adreca: bool, vores: bool) -> Result<Document> {
        self.requereix("persones.view")?;
        let qui = if ["socis", "tutors", "musics", "totes"].contains(&qui) {
            qui
        } else {
            "socis"
        };
        let f = FORMATS_ETIQUETES.iter().find(|x| x.0 == format).unwrap_or(&FORMATS_ETIQUETES[0]);
        let mut persones = self.destinataris_etiquetes(qui)?;
        if nomes_adreca {
            persones.retain(|p| p.s("adreca").is_some_and(|a| !a.trim().is_empty()));
        }
        self.audita("etiquetes", None, None, Some(&format!("{qui} · {}", persones.len())))?;
        let per_full = (f.1 * f.2) as usize;
        let mut caselles: Vec<Option<Vec<String>>> = vec![None; salta.min(30)];
        for pe in &persones {
            let mut l3 = format!("{} {}", pe.txt("codi_postal").trim(), pe.txt("poblacio").trim())
                .trim()
                .to_string();
            if let Some(prov) = pe.s("provincia").map(|x| x.trim().to_string()).filter(|x| !x.is_empty()) {
                if prov.to_lowercase() != pe.txt("poblacio").trim().to_lowercase() {
                    l3 = if l3.is_empty() { prov } else { format!("{l3} ({prov})") };
                }
            }
            let mut linies = vec![nom_natural(pe)];
            if let Some(a) = pe.s("adreca") {
                linies.push(a);
            }
            if !l3.is_empty() {
                linies.push(l3);
            }
            caselles.push(Some(linies));
        }
        let fulls_n = caselles.len().div_ceil(per_full).max(1);
        caselles.resize(fulls_n * per_full, None);
        let fulls = caselles
            .chunks(per_full)
            .map(|c| Full {
                classe: "etiquetes",
                capcalera: false,
                blocs: vec![Bloc::Etiquetes {
                    cols: f.1,
                    amplada: f.3,
                    alcada: f.4,
                    dalt: f.5,
                    esquerra: f.6,
                    vores,
                    caselles: c.to_vec(),
                }],
            })
            .collect();
        Ok(Document {
            titol: self.t("inf.etiquetes"),
            resum: self.tf("etiq.n", &[&persones.len().to_string()]),
            consell: self.t("etiq.consell"),
            capcalera: self.capcalera_document(),
            fulls,
        })
    }
}
