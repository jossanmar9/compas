// Importació de persones, socis, alumnes i obres del repertori des d'un full de càlcul (Excel, LibreOffice o CSV),
// com importacio.php. Passos: 1) llegir el fitxer  2) dir què és cada columna  3) revisar (duplicats i errors)  4) importar.
// Entre passos, el full el guarda la interfície: el nucli no guarda res fins a importar.
// Copyright (C) 2026 José Vicente Sanjuan
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::documents::Camps;
use crate::economia::{data_llegible_zero as dl, iban_amagat, iban_entrada, iban_net, iban_valid, referencia_mandat};
use crate::escola::es_major_edat;
use crate::fulls::{data_importada, llig_full, normalitza_document, normalitza_text};
use crate::{avui, Compas, Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

/// tipus → capacitat
const TIPUS: [(&str, &str); 4] = [
    ("persones", "persones.edit"),
    ("socis", "socis.edit"),
    ("alumnes", "escola.edit"),
    ("obres", "agrupacions.edit"),
];
const CAMPS_PERSONA: [&str; 15] = [
    "nom",
    "cognoms",
    "cognom2",
    "nom_complet",
    "data_naixement",
    "document",
    "telefon",
    "email",
    "adreca",
    "codi_postal",
    "poblacio",
    "provincia",
    "observacions",
    "iban",
    "data_mandat",
];
const CAMPS_OBRA: [&str; 11] = [
    "numero_arxiu",
    "titol",
    "tipus_obra",
    "compositor",
    "arranjador",
    "agrupacions",
    "ubicacio",
    "material",
    "estat_obra",
    "digitalitzada",
    "observacions",
];

/// Un full carregat, amb què és cada columna
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Importacio {
    pub tipus: String,
    pub nom_fitxer: String,
    pub capcalera: bool,
    pub files: Vec<Vec<String>>,
    /// Per a cada columna, el camp ("" si no s'importa)
    pub assignacio: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TipusImportacio {
    pub clau: &'static str,
    pub titol: String,
    pub text: String,
}

/// Una fila revisada. Les columnes són les que es mostren a la taula de revisió
#[derive(Debug, Clone, Serialize)]
pub struct FilaRevisio {
    pub n: usize,
    pub estat: String,
    pub columnes: Vec<String>,
    /// La persona o obra que ja hi és: (id, text)
    pub existent: Option<(i64, String)>,
    pub avisos: Vec<String>,
    /// Tipus d'obra nou (es crearà)
    pub tipus_nou: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Revisio {
    pub capcalera: Vec<String>,
    pub files: Vec<FilaRevisio>,
    pub compte: Vec<(String, String, usize)>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ResultatImportacio {
    pub tipus: String,
    pub noves: usize,
    pub actualitzades: usize,
    pub rols: usize,
    pub tutors: usize,
    pub saltades: usize,
    pub domiciliacions: usize,
    pub domiciliacions_diferents: usize,
    pub tipus_nous: usize,
}

/* ---------- Anàlisi interna ---------- */

#[derive(Debug, Clone, Default)]
struct PersonaImp {
    nom: String,
    cognoms: String,
    data_naixement: Option<String>,
    document: String,
    telefon: String,
    email: String,
    adreca: String,
    codi_postal: String,
    poblacio: String,
    provincia: String,
    observacions: String,
}

#[derive(Debug, Clone)]
struct TutorImp {
    nom: String,
    cognoms: String,
    document: String,
    telefon: String,
    email: String,
    relacio: Option<&'static str>,
}

#[derive(Debug, Clone, Default)]
struct Analisi {
    n: usize,
    estat: &'static str,
    persona_id: Option<i64>,
    avisos: Vec<String>,
    error: Option<String>,
    p: PersonaImp,
    numero: String,
    tipus_soci: Option<i64>,
    data_alta: Option<String>,
    nia: String,
    tutor: Option<TutorImp>,
    /// IBAN, data del mandat i si és del tutor/a
    iban: Option<(String, Option<String>, bool)>,
}

#[derive(Debug, Clone, Default)]
struct ObraImp {
    titol: String,
    compositor: String,
    arranjador: String,
    numero_arxiu: String,
    ubicacio: String,
    material: String,
    estat: &'static str,
    digitalitzada: bool,
    observacions: String,
}

#[derive(Debug, Clone, Default)]
struct AnalisiObra {
    n: usize,
    estat: &'static str,
    obra_id: Option<i64>,
    avisos: Vec<String>,
    error: Option<String>,
    o: ObraImp,
    agrupacions: Vec<(i64, String)>,
    tipus_nom: String,
    tipus_id: Option<i64>,
}

fn conte_paraula(text: &str, s: &str) -> bool {
    format!(" {text} ").contains(&format!(" {s} "))
}

/// Camp d'una capçalera del full
pub fn endevina_camp(capcalera: &str, tipus: &str) -> Option<&'static str> {
    let c = normalitza_text(capcalera);
    if c.is_empty() {
        return None;
    }
    if tipus == "obres" {
        return endevina_camp_obra(&c);
    }
    let camps = camps(tipus);
    let te = |x: &str| camps.contains(&x);
    let sinonims: [(&str, &[&str]); 19] = [
        (
            "nom_complet",
            &[
                "nom i cognoms",
                "nom complet",
                "nombre y apellidos",
                "nombre completo",
                "apellidos y nombre",
                "cognoms i nom",
                "cognoms nom",
                "apellidos nombre",
            ],
        ),
        (
            "cognom2",
            &[
                "segon cognom",
                "cognom 2",
                "cognom2",
                "2n cognom",
                "segundo apellido",
                "apellido 2",
                "apellido2",
                "2 apellido",
            ],
        ),
        (
            "cognoms",
            &[
                "cognoms",
                "cognom",
                "apellidos",
                "apellido",
                "primer cognom",
                "1r cognom",
                "primer apellido",
                "apellido 1",
                "apellido1",
                "surname",
                "last name",
            ],
        ),
        (
            "data_naixement",
            &[
                "naixement",
                "nacimiento",
                "data naix",
                "f nac",
                "fecha nac",
                "data de naixement",
                "fecha de nacimiento",
                "birth",
            ],
        ),
        ("document", &["dni", "nif", "nie", "document", "documento", "dni nie", "dni nif"]),
        (
            "telefon",
            &[
                "telefon",
                "telefono",
                "tel",
                "tlf",
                "tfn",
                "mobil",
                "movil",
                "telefon mobil",
                "phone",
            ],
        ),
        (
            "email",
            &[
                "email",
                "e mail",
                "correu",
                "correo",
                "correu electronic",
                "correo electronico",
                "mail",
            ],
        ),
        (
            "adreca",
            &["adreca", "direccion", "domicili", "domicilio", "carrer", "calle", "address"],
        ),
        ("codi_postal", &["cp", "c p", "codi postal", "codigo postal", "cod postal"]),
        (
            "poblacio",
            &[
                "poblacio",
                "poblacion",
                "localitat",
                "localidad",
                "municipi",
                "municipio",
                "ciutat",
                "ciudad",
                "poble",
                "pueblo",
            ],
        ),
        ("provincia", &["provincia"]),
        (
            "observacions",
            &["observacions", "observaciones", "notes", "notas", "comentaris", "comentarios"],
        ),
        (
            "iban",
            &[
                "iban",
                "compte",
                "cuenta",
                "compte bancari",
                "cuenta bancaria",
                "ccc",
                "numero de compte",
                "numero de cuenta",
                "num compte",
                "num cuenta",
                "n compte",
                "n cuenta",
                "domiciliacio",
                "domiciliacion",
                "compte corrent",
                "cuenta corriente",
                "iban del compte",
                "iban de la cuenta",
            ],
        ),
        (
            "data_mandat",
            &[
                "data mandat",
                "fecha mandato",
                "data signatura",
                "fecha firma",
                "data domiciliacio",
                "fecha domiciliacion",
                "data de signatura",
                "fecha de firma",
                "data del mandat",
                "fecha del mandato",
            ],
        ),
        (
            "numero",
            &[
                "numero",
                "num",
                "n",
                "n soci",
                "num soci",
                "numero soci",
                "numero de soci",
                "n socio",
                "num socio",
                "numero socio",
                "numero de socio",
                "nº",
            ],
        ),
        (
            "nia",
            &[
                "nia",
                "n i a",
                "numero identificacio alumne",
                "numero d identificacio de l alumne",
                "numero de identificacion del alumno",
                "numero identificacion alumno",
                "num alumne",
                "numero alumne",
                "num alumno",
                "numero alumno",
            ],
        ),
        (
            "tipus_soci",
            &[
                "tipus",
                "tipo",
                "tipus soci",
                "tipus de soci",
                "tipo socio",
                "tipo de socio",
                "categoria",
                "modalitat",
                "modalidad",
            ],
        ),
        (
            "data_alta",
            &[
                "alta",
                "data alta",
                "fecha alta",
                "data d alta",
                "fecha de alta",
                "antiguitat",
                "antiguedad",
                "data inscripcio",
                "fecha inscripcion",
            ],
        ),
        ("tutor_relacio", &["relacio", "relacion", "parentiu", "parentesco"]),
    ];
    let nom: (&str, &[&str]) = ("nom", &["nom", "nombre", "name", "first name"]);
    let tots: Vec<(&str, &[&str])> = sinonims.iter().copied().chain(std::iter::once(nom)).collect();
    let re_tutor = regex::Regex::new(r"\b(tutor|tutora|pare|mare|padre|madre|progenitor|familia|responsable)\b").unwrap();
    if re_tutor.is_match(&c) {
        let re = regex::Regex::new(r"\b(del|de la|de|dels|tutor|tutora|pare|mare|padre|madre|progenitor|familia|responsable|legal|o)\b")
            .unwrap();
        let sense = re.replace_all(&c, " ").split_whitespace().collect::<Vec<_>>().join(" ");
        if sense.is_empty() {
            return Some("tutor_nom_complet");
        }
        for camp in ["nom_complet", "cognoms", "document", "telefon", "email", "tutor_relacio", "nom"] {
            let llista = tots.iter().find(|(k, _)| *k == camp).map(|x| x.1).unwrap_or(&[]);
            if llista.iter().any(|s| sense == *s || conte_paraula(&sense, s)) {
                let r: &'static str = match camp {
                    "nom_complet" => "tutor_nom_complet",
                    "cognoms" => "tutor_cognoms",
                    "document" => "tutor_document",
                    "telefon" => "tutor_telefon",
                    "email" => "tutor_email",
                    "tutor_relacio" => "tutor_relacio",
                    _ => "tutor_nom",
                };
                return te(r).then_some(r);
            }
        }
        return None;
    }
    for (camp, llista) in &tots {
        if llista.contains(&c.as_str()) {
            return te(camp).then_some(*camp);
        }
    }
    for (camp, llista) in &tots {
        if llista.iter().any(|s| s.len() > 3 && conte_paraula(&c, s)) {
            return te(camp).then_some(*camp);
        }
    }
    None
}

fn endevina_camp_obra(c: &str) -> Option<&'static str> {
    let sinonims: [(&str, &[&str]); 11] = [
        (
            "numero_arxiu",
            &[
                "numero arxiu",
                "num arxiu",
                "n arxiu",
                "numero d arxiu",
                "numero de arxiu",
                "arxiu",
                "numero archivo",
                "num archivo",
                "n archivo",
                "numero de archivo",
                "archivo",
                "referencia",
                "ref",
                "codi",
                "codigo",
                "signatura",
                "numero",
                "num",
                "n",
                "n o",
                "no",
            ],
        ),
        (
            "tipus_obra",
            &[
                "tipus",
                "tipo",
                "tipus d obra",
                "tipus de obra",
                "tipo de obra",
                "genere",
                "genero",
                "estil",
                "estilo",
                "categoria",
                "forma",
                "classe",
                "clase",
            ],
        ),
        (
            "arranjador",
            &[
                "arranjador",
                "arranjadora",
                "arranjador a",
                "arranjament",
                "arreglista",
                "arreglo",
                "arreglador",
                "arreglador a",
                "arranger",
                "adaptacio",
                "adaptacion",
                "instrumentacio",
                "instrumentacion",
                "orquestracio",
                "orquestacion",
                "transcripcio",
                "transcripcion",
            ],
        ),
        (
            "compositor",
            &[
                "compositor",
                "compositora",
                "compositor a",
                "autor",
                "autora",
                "autor a",
                "musica",
                "composer",
            ],
        ),
        (
            "agrupacions",
            &[
                "agrupacio",
                "agrupacions",
                "agrupacion",
                "agrupaciones",
                "formacio",
                "formacion",
                "formacions",
                "formaciones",
                "plantilla",
                "grup",
                "grupo",
            ],
        ),
        (
            "ubicacio",
            &[
                "ubicacio",
                "ubicacion",
                "ubicacio fisica",
                "ubicacion fisica",
                "lloc",
                "lugar",
                "armari",
                "armario",
                "prestatgeria",
                "estanteria",
                "carpeta",
                "localitzacio",
                "localizacion",
                "situacio",
                "situacion",
            ],
        ),
        (
            "material",
            &[
                "material",
                "format",
                "formato",
                "format material",
                "contingut",
                "contenido",
                "particelles",
                "particellas",
            ],
        ),
        (
            "estat_obra",
            &["estat", "estado", "condicio", "condicion", "conservacio", "conservacion"],
        ),
        (
            "digitalitzada",
            &[
                "digitalitzada",
                "digitalitzat",
                "digitalizada",
                "digitalizado",
                "digital",
                "escanejada",
                "escaneada",
                "pdf",
            ],
        ),
        (
            "observacions",
            &["observacions", "observaciones", "notes", "notas", "comentaris", "comentarios"],
        ),
        (
            "titol",
            &[
                "titol",
                "titulo",
                "obra",
                "nom de l obra",
                "nombre de la obra",
                "title",
                "nom",
                "nombre",
            ],
        ),
    ];
    for (camp, llista) in &sinonims {
        if llista.contains(&c) {
            return Some(camp);
        }
    }
    for (camp, llista) in &sinonims {
        if llista.iter().any(|s| s.len() > 3 && conte_paraula(c, s)) {
            return Some(camp);
        }
    }
    None
}

/// Camps que es poden importar segons el tipus
pub fn camps(tipus: &str) -> Vec<&'static str> {
    match tipus {
        "obres" => CAMPS_OBRA.to_vec(),
        "socis" => CAMPS_PERSONA.iter().copied().chain(["numero", "tipus_soci", "data_alta"]).collect(),
        "alumnes" => CAMPS_PERSONA
            .iter()
            .copied()
            .chain([
                "nia",
                "data_alta",
                "tutor_nom",
                "tutor_cognoms",
                "tutor_nom_complet",
                "tutor_document",
                "tutor_telefon",
                "tutor_email",
                "tutor_relacio",
            ])
            .collect(),
        _ => CAMPS_PERSONA.to_vec(),
    }
}

/// Separa «Cognoms, Nom» o «Nom Cognom1 Cognom2». Retorna (nom, cognoms, dubtós)
fn separa_nom(complet: &str) -> (String, String, bool) {
    let complet = complet.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some((c, n)) = complet.split_once(',') {
        return (n.trim().to_string(), c.trim().to_string(), false);
    }
    let parts: Vec<&str> = complet.split(' ').collect();
    if parts.len() == 1 {
        return (complet, String::new(), false);
    }
    (parts[0].to_string(), parts[1..].join(" "), parts.len() - 1 > 2)
}

fn relacio_importada(v: &str) -> Option<&'static str> {
    let n = normalitza_text(v);
    if n.is_empty() {
        None
    } else if n.contains("mare") || n.contains("madre") {
        Some("mare")
    } else if n.contains("pare") || n.contains("padre") {
        Some("pare")
    } else if n.contains("tutor") {
        Some("tutor_legal")
    } else {
        Some("altre")
    }
}

fn estat_obra_importat(v: &str) -> (&'static str, bool) {
    let n = normalitza_text(v);
    if n.is_empty() {
        ("complet", true)
    } else if n.contains("incomplet") || n.contains("falta") {
        ("incomplet", true)
    } else if n.contains("revis") {
        ("en_revisio", true)
    } else if ["retir", "baixa", "baja", "perdu"].iter().any(|x| n.contains(x)) {
        ("retirat", true)
    } else if n.contains("complet") || ["ok", "be", "bien", "si"].contains(&n.as_str()) {
        ("complet", true)
    } else {
        ("complet", false)
    }
}

fn si_importat(v: &str) -> bool {
    [
        "si",
        "s",
        "yes",
        "y",
        "x",
        "1",
        "true",
        "vertader",
        "verdadero",
        "digitalitzada",
        "digitalizada",
    ]
    .contains(&normalitza_text(v).as_str())
}

fn clau_obra(titol: &str, compositor: &str) -> String {
    format!("{}|{}", normalitza_text(titol), normalitza_text(compositor))
}

fn email_valid(e: &str) -> bool {
    regex::Regex::new(r"^[^@\s]+@[^@\s]+\.[^@\s]+$").unwrap().is_match(e)
}

fn nul(s: &str) -> Option<&str> {
    (!s.is_empty()).then_some(s)
}

impl Importacio {
    fn valor<'a>(&self, fila: &'a [String], camp: &str) -> &'a str {
        self.assignacio
            .iter()
            .position(|c| c == camp)
            .and_then(|i| fila.get(i))
            .map(|v| v.trim())
            .unwrap_or("")
    }
    fn te(&self, camp: &str) -> bool {
        self.assignacio.iter().any(|c| c == camp)
    }
    fn dades(&self) -> (usize, &[Vec<String>]) {
        if self.capcalera {
            (2, self.files.get(1..).unwrap_or(&[]))
        } else {
            (1, &self.files[..])
        }
    }
}

impl Compas {
    fn pot_importar(&self, tipus: &str) -> bool {
        TIPUS.iter().any(|(t, cap)| *t == tipus && self.pot(cap))
            && match tipus {
                "alumnes" => self.modul_actiu("escola"),
                "obres" => self.modul_actiu("repertori"),
                _ => true,
            }
    }

    /// Què es pot importar
    pub fn tipus_importacio(&self) -> Vec<TipusImportacio> {
        TIPUS
            .iter()
            .filter(|(t, _)| self.pot_importar(t))
            .map(|(t, _)| TipusImportacio {
                clau: t,
                titol: self.t(&format!("ent.{t}")),
                text: self.t(&format!("imp.que_{t}")),
            })
            .collect()
    }

    /// Els camps d'un tipus, amb el nom per a la llista de «què és cada columna»
    pub fn camps_importacio(&self, tipus: &str) -> Vec<(String, String)> {
        camps(tipus)
            .into_iter()
            .map(|c| (c.to_string(), self.t(&format!("imp.camp.{c}"))))
            .collect()
    }

    /// Pas 1: llig el fitxer i endevina què és cada columna
    pub fn llegeix_importacio(&self, cami: &std::path::Path, tipus: &str, capcalera: bool) -> Result<Importacio> {
        self.requereix("persones.edit")?;
        if !self.pot_importar(tipus) {
            return Err(Error::NoPermes(self.t("err.permis")));
        }
        let meta = std::fs::metadata(cami).map_err(|_| Error::validacio(None, self.t("imp.err_fitxer")))?;
        if meta.len() > 20 * 1024 * 1024 {
            return Err(Error::validacio(None, self.t("imp.err_fitxer")));
        }
        let dades = std::fs::read(cami).map_err(|_| Error::validacio(None, self.t("imp.err_fitxer")))?;
        let nom = cami.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let mut files = llig_full(&dades, &nom).map_err(|e| {
            Error::validacio(
                None,
                match e.1 {
                    Some(a) => self.tf(e.0, &[&a]),
                    None => self.t(e.0),
                },
            )
        })?;
        if files.len() < if capcalera { 2 } else { 1 } {
            return Err(Error::validacio(None, self.t("imp.err_buit")));
        }
        let amplada = files.iter().map(Vec::len).max().unwrap_or(0);
        for f in files.iter_mut() {
            f.resize(amplada, String::new());
        }
        let mut usats = HashSet::new();
        let assignacio = (0..amplada)
            .map(|c| {
                let camp = if capcalera { endevina_camp(&files[0][c], tipus) } else { None };
                match camp {
                    Some(k) if usats.insert(k) => k.to_string(),
                    _ => String::new(),
                }
            })
            .collect();
        Ok(Importacio {
            tipus: tipus.into(),
            nom_fitxer: nom.chars().take(120).collect(),
            capcalera,
            files,
            assignacio,
        })
    }

    /// Pas 2: comprova l'assignació de columnes
    pub fn valida_columnes(&self, imp: &Importacio) -> Result<()> {
        let valids = camps(&imp.tipus);
        let mut vist = HashSet::new();
        for c in imp.assignacio.iter().filter(|c| !c.is_empty()) {
            if !valids.contains(&c.as_str()) {
                return Err(Error::validacio(None, self.t("err.no_trobat")));
            }
            if !vist.insert(c.as_str()) {
                return Err(Error::validacio(
                    None,
                    self.tf("imp.err_doble", &[&self.t(&format!("imp.camp.{c}"))]),
                ));
            }
        }
        if imp.tipus == "obres" {
            if !vist.contains("titol") {
                return Err(Error::validacio(None, self.t("imp.err_cal_titol")));
            }
        } else if !vist.contains("nom") && !vist.contains("nom_complet") {
            return Err(Error::validacio(None, self.t("imp.err_cal_nom")));
        }
        Ok(())
    }

    /// Tipus de soci d'una cel·la: (id, trobat)
    fn tipus_soci_importat(&self, v: &str, tipus: &[Valors3]) -> (Option<i64>, bool) {
        let defecte = tipus.first().map(|t| t.0);
        let n = normalitza_text(v);
        if n.is_empty() {
            return (defecte, true);
        }
        if let Some(t) = tipus.iter().find(|t| normalitza_text(&t.1) == n) {
            return (Some(t.0), true);
        }
        if let Some(t) = tipus.iter().find(|t| {
            let nt = normalitza_text(&t.1);
            !nt.is_empty() && (n.contains(&nt) || nt.contains(&n))
        }) {
            return (Some(t.0), true);
        }
        let codi = if n.contains("protect") {
            Some("protector")
        } else if n.contains("honor") {
            Some("honorari")
        } else if n.contains("juven") || n.contains("jove") || n.contains("infantil") {
            Some("juvenil")
        } else if n.contains("ordin") || n.contains("numer") {
            Some("ordinari")
        } else {
            None
        };
        if let Some(t) = codi.and_then(|c| tipus.iter().find(|t| t.2.as_deref() == Some(c))) {
            return (Some(t.0), true);
        }
        (defecte, false)
    }

    fn analitza_persones(&self, imp: &Importacio) -> Result<Vec<Analisi>> {
        let (primera, files) = imp.dades();
        let tipus = imp.tipus.as_str();
        let mut per_doc: HashMap<String, i64> = HashMap::new();
        let mut per_nom_data: HashMap<String, i64> = HashMap::new();
        let mut per_nom: HashMap<String, Vec<i64>> = HashMap::new();
        for p in self.consulta("SELECT id, nom, cognoms, data_naixement, document FROM persones", [])? {
            let id = p.i("id").unwrap_or(0);
            if let Some(d) = p.s("document") {
                per_doc.insert(normalitza_document(&d), id);
            }
            let k = normalitza_text(&format!("{} {}", p.txt("nom"), p.txt("cognoms")));
            if let Some(n) = p.s("data_naixement") {
                per_nom_data.insert(format!("{k}|{n}"), id);
            }
            per_nom.entry(k).or_default().push(id);
        }
        let col = |sql: &str| -> Result<HashSet<i64>> { Ok(self.consulta(sql, [])?.iter().filter_map(|f| f.i("x")).collect()) };
        let socis = col("SELECT persona_id AS x FROM socis")?;
        let alumnes = col("SELECT persona_id AS x FROM alumnes")?;
        let mut numeros: HashSet<String> = self
            .consulta("SELECT numero FROM socis WHERE COALESCE(numero, '') <> ''", [])?
            .iter()
            .map(|f| f.txt("numero"))
            .collect();
        let mut nies: HashMap<String, i64> = self
            .consulta("SELECT nia, persona_id FROM alumnes WHERE nia IS NOT NULL", [])?
            .iter()
            .map(|f| (f.txt("nia"), f.i("persona_id").unwrap_or(0)))
            .collect();
        let tipus_socis: Vec<Valors3> = self
            .consulta(
                "SELECT id, nom, codi FROM tipus_socis WHERE estat = 'actiu' ORDER BY COALESCE(ordre, 999999), nom",
                [],
            )?
            .iter()
            .map(|t| (t.i("id").unwrap_or(0), t.txt("nom"), t.s("codi")))
            .collect();
        let nom_tipus = |id: Option<i64>| {
            tipus_socis
                .iter()
                .find(|t| Some(t.0) == id)
                .map(|t| t.1.clone())
                .unwrap_or_else(|| "—".into())
        };
        let avui = avui();
        let mut vistos: HashMap<String, usize> = HashMap::new();
        let mut res = vec![];
        for (i, fila) in files.iter().enumerate() {
            let v = |c: &str| imp.valor(fila, c);
            let mut r = Analisi {
                n: i + primera,
                estat: "nova",
                ..Default::default()
            };
            let mut nom = v("nom").to_string();
            let mut cognoms = format!("{} {}", v("cognoms"), v("cognom2")).trim().to_string();
            // Sense columna de cognoms, la columna del nom porta el nom complet
            let complet = if !v("nom_complet").is_empty() && nom.is_empty() {
                v("nom_complet").to_string()
            } else if !imp.te("cognoms") && !imp.te("cognom2") && nom.contains(' ') {
                nom.clone()
            } else {
                String::new()
            };
            if !complet.is_empty() {
                let (n, c2, dubtos) = separa_nom(&complet);
                nom = n;
                if cognoms.is_empty() {
                    cognoms = c2;
                }
                if dubtos {
                    r.avisos.push(self.t("imp.av_nom_partit"));
                }
            }
            let mut naix = data_importada(v("data_naixement"));
            if !v("data_naixement").is_empty() && naix.is_none() {
                r.avisos.push(self.tf("imp.av_data", &[v("data_naixement")]));
            } else if naix.as_deref().is_some_and(|n| n > avui.as_str()) {
                r.avisos.push(self.tf("imp.av_data", &[v("data_naixement")]));
                naix = None;
            }
            let doc: String = v("document").split_whitespace().collect::<String>().to_uppercase();
            let email = v("email").to_string();
            if !email.is_empty() && !email_valid(&email) {
                r.avisos.push(self.tf("imp.av_email", &[&email]));
            }
            r.p = PersonaImp {
                nom: nom.clone(),
                cognoms: cognoms.clone(),
                data_naixement: naix.clone(),
                document: doc.clone(),
                telefon: v("telefon").into(),
                email,
                adreca: v("adreca").into(),
                codi_postal: v("codi_postal").into(),
                poblacio: v("poblacio").into(),
                provincia: v("provincia").into(),
                observacions: v("observacions").into(),
            };
            if nom.is_empty() {
                r.estat = "error";
                r.error = Some(self.t("imp.err_sense_nom"));
                res.push(r);
                continue;
            }
            if cognoms.is_empty()
                || naix.is_none()
                || (naix.as_deref().is_some_and(es_major_edat) && (doc.is_empty() || v("telefon").is_empty()))
            {
                r.avisos.push(self.t("imp.av_incompleta"));
            }
            // Repetida dins del mateix fitxer?
            let k_nom = normalitza_text(&format!("{nom} {cognoms}"));
            let claus: Vec<String> = [
                (!doc.is_empty()).then(|| format!("d:{}", normalitza_document(&doc))),
                naix.as_ref().map(|n| format!("n:{k_nom}|{n}")),
                (naix.is_none() && doc.is_empty()).then(|| format!("o:{k_nom}")),
            ]
            .into_iter()
            .flatten()
            .collect();
            if let Some(n) = claus.iter().filter_map(|k| vistos.get(k)).next_back() {
                r.estat = "repetida";
                r.error = Some(self.tf("imp.err_repetida", &[&n.to_string()]));
                res.push(r);
                continue;
            }
            for k in claus {
                vistos.insert(k, r.n);
            }
            // Ja existeix?
            if let Some(&id) = (!doc.is_empty()).then(|| per_doc.get(&normalitza_document(&doc))).flatten() {
                r.estat = "existeix";
                r.persona_id = Some(id);
            } else if let Some(&id) = naix.as_ref().and_then(|n| per_nom_data.get(&format!("{k_nom}|{n}"))) {
                r.estat = "existeix";
                r.persona_id = Some(id);
            } else if let Some(v) = per_nom.get(&k_nom).filter(|v| v.len() == 1) {
                r.estat = "possible";
                r.persona_id = Some(v[0]);
            }
            // IBAN
            if !v("iban").is_empty() {
                let iban = iban_entrada(v("iban"));
                if !iban_valid(&iban) {
                    r.avisos.push(self.tf("imp.av_iban", &[v("iban")]));
                } else {
                    let dm = data_importada(v("data_mandat"));
                    if !v("data_mandat").is_empty() && dm.is_none() {
                        r.avisos.push(self.tf("imp.av_data", &[v("data_mandat")]));
                    }
                    r.iban = Some((iban, dm, false));
                }
            }
            if tipus == "socis" {
                let num = v("numero").to_string();
                let (ts, trobat) = self.tipus_soci_importat(v("tipus_soci"), &tipus_socis);
                r.numero = num.clone();
                r.tipus_soci = ts;
                r.data_alta = data_importada(v("data_alta"));
                if !trobat {
                    r.avisos.push(self.tf("imp.av_tipus", &[v("tipus_soci"), &nom_tipus(ts)]));
                }
                if r.persona_id.is_some_and(|p| socis.contains(&p)) {
                    r.avisos.push(self.t("imp.av_ja_soci"));
                } else if !num.is_empty() && numeros.contains(&num) {
                    r.avisos.push(self.tf("imp.av_numero", &[&num]));
                }
                if !num.is_empty() {
                    numeros.insert(num);
                }
            } else if tipus == "alumnes" {
                // Els fulls de càlcul lleven els zeros de davant: «012345» arriba com «12345»
                let mut nia: String = v("nia").split_whitespace().collect();
                if !nia.is_empty() && nia.chars().all(|c| c.is_ascii_digit()) && nia.len() < 6 {
                    nia = format!("{nia:0>6}");
                }
                if !nia.is_empty() && !(nia.len() == 6 && nia.chars().all(|c| c.is_ascii_digit())) {
                    r.avisos.push(self.tf("imp.av_nia_format", &[v("nia")]));
                    nia.clear();
                }
                r.data_alta = data_importada(v("data_alta"));
                r.nia = nia.clone();
                if r.persona_id.is_some_and(|p| alumnes.contains(&p)) {
                    r.avisos.push(self.t("imp.av_ja_alumne"));
                }
                if !nia.is_empty() && nies.get(&nia).is_some_and(|p| Some(*p) != r.persona_id) {
                    r.avisos.push(self.tf("imp.av_nia", &[&nia]));
                    r.nia.clear();
                } else if !nia.is_empty() {
                    nies.insert(nia, r.persona_id.unwrap_or(-(i as i64 + 1)));
                }
                let mut tn = v("tutor_nom").to_string();
                let mut tc = v("tutor_cognoms").to_string();
                let tcomplet = if !v("tutor_nom_complet").is_empty() && tn.is_empty() {
                    v("tutor_nom_complet").to_string()
                } else if !imp.te("tutor_cognoms") && tn.contains(' ') {
                    tn.clone()
                } else {
                    String::new()
                };
                if !tcomplet.is_empty() {
                    let (n, c2, _) = separa_nom(&tcomplet);
                    tn = n;
                    if tc.is_empty() {
                        tc = c2;
                    }
                }
                if !tn.is_empty() {
                    r.tutor = Some(TutorImp {
                        nom: tn,
                        cognoms: tc,
                        document: v("tutor_document").split_whitespace().collect::<String>().to_uppercase(),
                        telefon: v("tutor_telefon").into(),
                        email: v("tutor_email").into(),
                        relacio: relacio_importada(v("tutor_relacio")),
                    });
                } else if naix.as_deref().is_some_and(|n| !es_major_edat(n)) {
                    r.avisos.push(self.t("imp.av_sense_tutor"));
                }
            }
            if let Some((iban, _, _)) = r.iban.clone() {
                let del_tutor = tipus == "alumnes" && r.tutor.is_some();
                let naix_titular = match (&naix, r.persona_id) {
                    (Some(n), _) => Some(n.clone()),
                    (None, Some(p)) => self
                        .conn
                        .query_row("SELECT data_naixement FROM persones WHERE id = ?", [p], |x| x.get(0))
                        .ok()
                        .flatten(),
                    _ => None,
                };
                if !del_tutor && !naix_titular.as_deref().is_some_and(es_major_edat) {
                    r.avisos.push(self.t(if naix_titular.is_some() {
                        "imp.av_iban_menor"
                    } else {
                        "imp.av_iban_sense_data"
                    }));
                    r.iban = None;
                } else {
                    if let Some(x) = r.iban.as_mut() {
                        x.2 = del_tutor;
                    }
                    r.avisos.push(self.tf(
                        if del_tutor { "imp.info_iban_tutor" } else { "imp.info_iban" },
                        &[&iban_amagat(&iban)],
                    ));
                }
            }
            res.push(r);
        }
        Ok(res)
    }

    fn analitza_obres(&self, imp: &Importacio) -> Result<Vec<AnalisiObra>> {
        let (primera, files) = imp.dades();
        let (mut per_numero, mut per_clau): (HashMap<String, i64>, HashMap<String, i64>) = Default::default();
        for o in self.consulta("SELECT id, titol, compositor, numero_arxiu FROM obres", [])? {
            let id = o.i("id").unwrap_or(0);
            match o.s("numero_arxiu") {
                Some(n) => {
                    per_numero.insert(n.to_lowercase(), id);
                }
                None => {
                    per_clau.insert(clau_obra(&o.txt("titol"), &o.txt("compositor")), id);
                }
            }
        }
        let tipus: HashMap<String, i64> = self
            .consulta("SELECT id, nom FROM tipus_obres", [])?
            .iter()
            .map(|t| (normalitza_text(&t.txt("nom")), t.i("id").unwrap_or(0)))
            .collect();
        let agrupacions: Vec<(String, i64, String)> = self
            .consulta("SELECT id, nom FROM agrupacions", [])?
            .iter()
            .map(|a| (normalitza_text(&a.txt("nom")), a.i("id").unwrap_or(0), a.txt("nom")))
            .collect();
        let mut vistes: HashMap<String, usize> = HashMap::new();
        let mut res = vec![];
        let re_sep = regex::Regex::new(r"\s*[,;/]\s*").unwrap();
        for (i, fila) in files.iter().enumerate() {
            if fila.iter().all(|x| x.trim().is_empty()) {
                continue;
            }
            let v = |c: &str| imp.valor(fila, c);
            let mut r = AnalisiObra {
                n: i + primera,
                estat: "nova",
                ..Default::default()
            };
            let numero = v("numero_arxiu").split_whitespace().collect::<Vec<_>>().join(" ");
            let (estat, reconegut) = estat_obra_importat(v("estat_obra"));
            if !reconegut {
                r.avisos.push(self.tf("imp.av_estat_obra", &[v("estat_obra")]));
            }
            r.o = ObraImp {
                titol: v("titol").into(),
                compositor: v("compositor").into(),
                arranjador: v("arranjador").into(),
                numero_arxiu: numero.clone(),
                ubicacio: v("ubicacio").into(),
                material: v("material").into(),
                estat,
                digitalitzada: si_importat(v("digitalitzada")),
                observacions: v("observacions").into(),
            };
            let tn = v("tipus_obra").trim().to_string();
            if !tn.is_empty() {
                r.tipus_id = tipus.get(&normalitza_text(&tn)).copied();
                if r.tipus_id.is_none() {
                    r.avisos.push(self.tf("imp.av_tipus_obra_nou", &[&tn]));
                }
                r.tipus_nom = tn;
            }
            for nom_a in re_sep.split(v("agrupacions")) {
                let nom_a = nom_a.trim();
                if nom_a.is_empty() {
                    continue;
                }
                let k = normalitza_text(nom_a);
                let a = agrupacions
                    .iter()
                    .find(|x| x.0 == k)
                    .or_else(|| agrupacions.iter().find(|x| conte_paraula(&x.0, &k)));
                match a {
                    Some(a) if !r.agrupacions.iter().any(|x| x.0 == a.1) => r.agrupacions.push((a.1, a.2.clone())),
                    Some(_) => {}
                    None => r.avisos.push(self.tf("imp.av_agrupacio", &[nom_a])),
                }
            }
            if r.o.titol.is_empty() {
                r.estat = "error";
                r.error = Some(self.t("imp.err_sense_titol"));
            } else {
                let co = clau_obra(&r.o.titol, &r.o.compositor);
                let clau = if numero.is_empty() {
                    format!("c:{co}")
                } else {
                    format!("n:{}", numero.to_lowercase())
                };
                if let Some(n) = vistes.get(&clau) {
                    r.estat = "repetida";
                    r.avisos.push(self.tf("imp.av_repetida", &[&n.to_string()]));
                } else {
                    vistes.insert(clau, r.n);
                    r.obra_id = if numero.is_empty() {
                        per_clau.get(&co).copied()
                    } else {
                        per_numero.get(&numero.to_lowercase()).or(per_clau.get(&co)).copied()
                    };
                    if r.obra_id.is_some() {
                        r.estat = "existeix";
                    }
                }
            }
            res.push(r);
        }
        Ok(res)
    }

    /// Pas 3: què es farà amb cada fila
    pub fn revisa_importacio(&self, imp: &Importacio) -> Result<Revisio> {
        self.requereix("persones.edit")?;
        self.valida_columnes(imp)?;
        if imp.tipus == "obres" {
            let a = self.analitza_obres(imp)?;
            let compte = ["nova", "existeix", "repetida", "error"]
                .iter()
                .map(|e| {
                    (
                        e.to_string(),
                        self.t(&format!("imp.estat_obra.{e}")),
                        a.iter().filter(|r| r.estat == *e).count(),
                    )
                })
                .filter(|(e, _, n)| *n > 0 || e == "nova" || e == "existeix")
                .collect();
            let files = a
                .into_iter()
                .map(|r| {
                    let existent = r.obra_id.map(|id| {
                        (
                            id,
                            self.conn
                                .query_row("SELECT titol FROM obres WHERE id = ?", [id], |x| x.get::<_, String>(0))
                                .unwrap_or_default(),
                        )
                    });
                    FilaRevisio {
                        n: r.n,
                        estat: r.estat.into(),
                        columnes: vec![
                            r.o.numero_arxiu,
                            r.o.titol,
                            r.tipus_nom.clone(),
                            r.o.compositor,
                            r.agrupacions.iter().map(|a| a.1.clone()).collect::<Vec<_>>().join(", "),
                        ],
                        existent: existent.filter(|_| r.estat == "existeix"),
                        avisos: r.error.map(|e| vec![e]).unwrap_or(r.avisos),
                        tipus_nou: !r.tipus_nom.is_empty() && r.tipus_id.is_none(),
                    }
                })
                .collect();
            return Ok(Revisio {
                capcalera: ["rep.num", "camp.titol", "rep.tipus_obra", "camp.compositor", "camp.agrupacions"]
                    .map(|k| self.t(k))
                    .to_vec(),
                files,
                compte,
            });
        }
        let a = self.analitza_persones(imp)?;
        let compte = ["nova", "existeix", "possible", "repetida", "error"]
            .iter()
            .map(|e| {
                (
                    e.to_string(),
                    self.t(&format!("imp.estat.{e}")),
                    a.iter().filter(|r| r.estat == *e).count(),
                )
            })
            .filter(|(e, _, n)| *n > 0 || e == "nova" || e == "existeix")
            .collect();
        let col7 = match imp.tipus.as_str() {
            "socis" => self.t("camp.numero"),
            "alumnes" => self.t("llist.tutors"),
            _ => self.t("camp.telefon"),
        };
        let files = a
            .into_iter()
            .map(|r| {
                let existent = r
                    .persona_id
                    .filter(|_| r.estat == "existeix" || r.estat == "possible")
                    .and_then(|id| {
                        self.consulta_una("SELECT nom, cognoms, data_naixement FROM persones WHERE id = ?", [id])
                            .ok()
                            .flatten()
                            .map(|p| {
                                let mut t = crate::documents::nom_llista(&p);
                                if let Some(d) = p.s("data_naixement") {
                                    t += &format!(" · {}", dl(&d));
                                }
                                (id, t)
                            })
                    });
                let c7 = match imp.tipus.as_str() {
                    "socis" => r.numero.clone(),
                    "alumnes" => r
                        .tutor
                        .as_ref()
                        .map(|t| format!("{} {}", t.nom, t.cognoms).trim().to_string())
                        .unwrap_or_default(),
                    _ => r.p.telefon.clone(),
                };
                FilaRevisio {
                    n: r.n,
                    estat: r.estat.into(),
                    columnes: vec![
                        r.p.nom,
                        r.p.cognoms,
                        r.p.data_naixement.map(|d| dl(&d)).unwrap_or_default(),
                        r.p.document,
                        c7,
                    ],
                    existent,
                    avisos: r.error.map(|e| vec![e]).unwrap_or(r.avisos),
                    tipus_nou: false,
                }
            })
            .collect();
        Ok(Revisio {
            capcalera: vec![
                self.t("camp.nom"),
                self.t("camp.cognoms"),
                self.t("camp.data_naixement"),
                self.t("camp.document"),
                col7,
            ],
            files,
            compte,
        })
    }

    /// Crea la persona o completa les dades buides d'una que ja existeix. Retorna l'id
    fn importa_persona(&self, p: &[(&str, Option<String>)], id: Option<i64>) -> Result<i64> {
        let camps = [
            "nom",
            "cognoms",
            "data_naixement",
            "document",
            "telefon",
            "email",
            "adreca",
            "codi_postal",
            "poblacio",
            "provincia",
            "observacions",
        ];
        let valor = |c: &str| p.iter().find(|x| x.0 == c).and_then(|x| x.1.clone()).filter(|v| !v.is_empty());
        let vals: Vec<Option<String>> = camps.iter().map(|c| valor(c)).collect();
        if let Some(id) = id {
            let sets = camps
                .iter()
                .map(|c| format!("{c} = COALESCE(NULLIF({c}, ''), ?)"))
                .collect::<Vec<_>>()
                .join(", ");
            let mut ps: Vec<rusqlite::types::Value> = vals
                .into_iter()
                .map(|v| v.map(Into::into).unwrap_or(rusqlite::types::Value::Null))
                .collect();
            ps.push(id.into());
            self.conn.execute(
                &format!("UPDATE persones SET {sets}, modificat = datetime('now','localtime') WHERE id = ?"),
                rusqlite::params_from_iter(ps),
            )?;
            return Ok(id);
        }
        self.conn.execute(
            &format!(
                "INSERT INTO persones({}) VALUES({})",
                camps.join(", "),
                vec!["?"; camps.len()].join(", ")
            ),
            rusqlite::params_from_iter(vals),
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    fn busca_tutor(&self, tu: &TutorImp) -> Result<Option<i64>> {
        if !tu.document.is_empty() {
            for p in self.consulta(
                "SELECT id, document FROM persones WHERE document IS NOT NULL AND document <> ''",
                [],
            )? {
                if normalitza_document(&p.txt("document")) == normalitza_document(&tu.document) {
                    return Ok(p.i("id"));
                }
            }
        }
        let k = normalitza_text(&format!("{} {}", tu.nom, tu.cognoms));
        let iguals: Vec<Valors2> = self
            .consulta("SELECT id, nom, cognoms, telefon FROM persones", [])?
            .iter()
            .filter(|p| normalitza_text(&format!("{} {}", p.txt("nom"), p.txt("cognoms"))) == k)
            .map(|p| (p.i("id").unwrap_or(0), p.txt("telefon")))
            .collect();
        if iguals.len() == 1 {
            return Ok(Some(iguals[0].0));
        }
        // Homònims: només si coincideix també el telèfon
        let digits = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
        Ok(iguals
            .iter()
            .find(|p| !tu.telefon.is_empty() && digits(&p.1) == digits(&tu.telefon))
            .map(|p| p.0))
    }

    /// Crea una domiciliació per a una persona. No toca la que ja tinga amb un altre IBAN si no es demana
    pub(crate) fn desa_iban_persona(
        &self,
        persona: i64,
        iban: Option<&str>,
        data: Option<&str>,
        substitueix: bool,
    ) -> Result<Option<&'static str>> {
        let actiu: Option<(i64, String)> = self
            .conn
            .query_row(
                "SELECT id, iban FROM mandats WHERE persona_id = ? AND estat = 'actiu' ORDER BY data_signatura DESC LIMIT 1",
                [persona],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .ok();
        let avui_ll = dl(&avui());
        let Some(iban) = iban.filter(|i| !i.trim().is_empty()) else {
            if let (Some((id, _)), true) = (&actiu, substitueix) {
                self.conn.execute(
                    "UPDATE mandats SET estat = 'baixa', observacions = trim(COALESCE(observacions, '') || char(10) || ?) WHERE id = ?",
                    rusqlite::params![self.tf("mandat.nota_baixa", &[&avui_ll]), id],
                )?;
                self.audita("modifica", Some("mandats"), Some(*id), None)?;
                return Ok(Some("baixa"));
            }
            return Ok(None);
        };
        let iban = iban_entrada(iban);
        if let Some((id, vell)) = &actiu {
            if iban_net(vell) == iban {
                return Ok(Some("igual"));
            }
            if !substitueix {
                return Ok(Some("diferent"));
            }
            self.conn.execute(
                "UPDATE mandats SET estat = 'baixa', observacions = trim(COALESCE(observacions, '') || char(10) || ?) WHERE id = ?",
                rusqlite::params![self.tf("mandat.nota_substituida", &[&avui_ll]), id],
            )?;
        }
        self.conn.execute(
            "INSERT INTO mandats(persona_id, iban, data_signatura, estat) VALUES(?, ?, ?, 'actiu')",
            rusqlite::params![persona, iban, data.map(str::to_string).unwrap_or_else(avui)],
        )?;
        let id = self.conn.last_insert_rowid();
        self.conn.execute(
            "UPDATE mandats SET referencia = ? WHERE id = ?",
            rusqlite::params![referencia_mandat(id), id],
        )?;
        self.audita("crea", Some("mandats"), Some(id), None)?;
        Ok(Some(if actiu.is_some() { "canviada" } else { "nova" }))
    }

    /// Pas 4: importa. «mateixa» són les files (n del full) que s'han de juntar amb la persona o l'obra que ja hi és
    pub fn executa_importacio(&mut self, imp: &Importacio, mateixa: &[usize]) -> Result<ResultatImportacio> {
        self.requereix("persones.edit")?;
        let cap = TIPUS
            .iter()
            .find(|(t, _)| *t == imp.tipus)
            .map(|x| x.1)
            .ok_or_else(|| Error::NoPermes(self.t("err.permis")))?;
        self.requereix(cap)?;
        if !self.pot_importar(&imp.tipus) {
            return Err(Error::NoPermes(self.t("err.permis")));
        }
        self.valida_columnes(imp)?;
        // Per a poder tornar arrere si la importació no era el que s'esperava
        self.fes_copia("abans-importar")?;
        let tx = self.conn.unchecked_transaction()?;
        let fet = if imp.tipus == "obres" {
            self.importa_obres(imp, mateixa)?
        } else {
            self.importa_persones(imp, mateixa)?
        };
        let detall = format!(
            "{} · {}",
            imp.nom_fitxer,
            serde_json::to_string(&BTreeMap::from([
                ("noves", fet.noves),
                ("actualitzades", fet.actualitzades),
                ("rols", fet.rols),
                ("tutors", fet.tutors),
                ("saltades", fet.saltades),
                ("domiciliacions", fet.domiciliacions),
                ("tipus_nous", fet.tipus_nous),
            ]))
            .unwrap_or_default()
        );
        self.audita("importacio", Some(&imp.tipus), None, Some(&detall))?;
        tx.commit()?;
        Ok(fet)
    }

    fn importa_persones(&self, imp: &Importacio, mateixa: &[usize]) -> Result<ResultatImportacio> {
        let analisi = self.analitza_persones(imp)?;
        let mut fet = ResultatImportacio {
            tipus: imp.tipus.clone(),
            ..Default::default()
        };
        let mut sense_numero = vec![];
        let avui = avui();
        let pot_economia = self.pot("economia.edit");
        for r in &analisi {
            if r.estat == "error" || r.estat == "repetida" {
                fet.saltades += 1;
                continue;
            }
            let existent = r.persona_id.filter(|_| mateixa.contains(&r.n));
            let p = &r.p;
            let o = |s: &str| (!s.is_empty()).then(|| s.to_string());
            let id = self.importa_persona(
                &[
                    ("nom", o(&p.nom)),
                    ("cognoms", o(&p.cognoms)),
                    ("data_naixement", p.data_naixement.clone()),
                    ("document", o(&p.document)),
                    ("telefon", o(&p.telefon)),
                    ("email", o(&p.email)),
                    ("adreca", o(&p.adreca)),
                    ("codi_postal", o(&p.codi_postal)),
                    ("poblacio", o(&p.poblacio)),
                    ("provincia", o(&p.provincia)),
                    ("observacions", o(&p.observacions)),
                ],
                existent,
            )?;
            let mut titular = id;
            if existent.is_some() {
                fet.actualitzades += 1;
            } else {
                fet.noves += 1;
            }
            let compta = |sql: &str, p: &[&dyn rusqlite::ToSql]| -> i64 { self.conn.query_row(sql, p, |x| x.get(0)).unwrap_or(0) };
            if imp.tipus == "socis" && compta("SELECT COUNT(*) FROM socis WHERE persona_id = ?", &[&id]) == 0 {
                // El número del full, si encara és lliure; si no, el següent lliure (al final)
                let num = Some(r.numero.trim().to_string())
                    .filter(|n| !n.is_empty() && compta("SELECT COUNT(*) FROM socis WHERE numero = ?", &[n]) == 0);
                self.conn.execute(
                    "INSERT INTO socis(persona_id, numero, tipus, data_alta, estat) VALUES(?, ?, ?, ?, 'actiu')",
                    rusqlite::params![
                        id,
                        num,
                        r.tipus_soci.map(|t| t.to_string()),
                        r.data_alta.clone().unwrap_or_else(|| avui.clone())
                    ],
                )?;
                match &num {
                    Some(n) => self.recorda_numero_soci(n)?,
                    None => sense_numero.push(self.conn.last_insert_rowid()),
                }
                fet.rols += 1;
            } else if imp.tipus == "alumnes" {
                let alumne: Option<i64> = self
                    .conn
                    .query_row("SELECT id FROM alumnes WHERE persona_id = ?", [id], |x| x.get(0))
                    .ok();
                let nia = Some(r.nia.clone())
                    .filter(|n| !n.is_empty() && compta("SELECT COUNT(*) FROM alumnes WHERE nia = ? AND persona_id <> ?", &[n, &id]) == 0);
                let alumne = match alumne {
                    Some(a) => {
                        if let Some(n) = &nia {
                            self.conn
                                .execute("UPDATE alumnes SET nia = ? WHERE id = ? AND nia IS NULL", rusqlite::params![n, a])?;
                        }
                        a
                    }
                    None => {
                        self.conn.execute(
                            "INSERT INTO alumnes(persona_id, nia, data_alta, estat) VALUES(?, ?, ?, 'actiu')",
                            rusqlite::params![id, nia, r.data_alta.clone().unwrap_or_else(|| avui.clone())],
                        )?;
                        fet.rols += 1;
                        self.conn.last_insert_rowid()
                    }
                };
                if let Some(tu) = &r.tutor {
                    let tid = match self.busca_tutor(tu)? {
                        Some(t) => {
                            self.importa_persona(
                                &[("document", o(&tu.document)), ("telefon", o(&tu.telefon)), ("email", o(&tu.email))],
                                Some(t),
                            )?;
                            t
                        }
                        None => {
                            fet.tutors += 1;
                            self.importa_persona(
                                &[
                                    ("nom", o(&tu.nom)),
                                    ("cognoms", o(&tu.cognoms)),
                                    ("document", o(&tu.document)),
                                    ("telefon", o(&tu.telefon)),
                                    ("email", o(&tu.email)),
                                ],
                                None,
                            )?
                        }
                    };
                    titular = tid;
                    if tid != id
                        && compta(
                            "SELECT COUNT(*) FROM tutories WHERE alumne_id = ? AND tutor_id = ?",
                            &[&alumne, &tid],
                        ) == 0
                    {
                        let principal = if compta("SELECT COUNT(*) FROM tutories WHERE alumne_id = ?", &[&alumne]) > 0 {
                            0
                        } else {
                            1
                        };
                        self.conn.execute(
                            "INSERT INTO tutories(alumne_id, tutor_id, tipus_relacio, principal, rep_comunicacions) VALUES(?, ?, ?, ?, 1)",
                            rusqlite::params![alumne, tid, tu.relacio, principal],
                        )?;
                    }
                }
            }
            // Domiciliació: no es canvia la que ja tinga la persona amb un altre IBAN
            if let Some((iban, data, del_tutor)) = &r.iban {
                let naix: Option<String> = self
                    .conn
                    .query_row("SELECT data_naixement FROM persones WHERE id = ?", [titular], |x| x.get(0))
                    .ok()
                    .flatten();
                let major = *del_tutor || naix.as_deref().is_some_and(es_major_edat);
                if major && pot_economia && (!*del_tutor || titular != id) {
                    match self.desa_iban_persona(titular, Some(iban), data.as_deref(), false)? {
                        Some("nova" | "canviada") => fet.domiciliacions += 1,
                        Some("diferent") => fet.domiciliacions_diferents += 1,
                        _ => {}
                    }
                }
            }
        }
        // Els socis sense número, després dels que en portaven, perquè no els xafen
        for sid in sense_numero {
            let n = self.seguent_numero_soci()?;
            self.conn
                .execute("UPDATE socis SET numero = ? WHERE id = ?", rusqlite::params![n, sid])?;
            self.recorda_numero_soci(&n)?;
        }
        Ok(fet)
    }

    fn importa_obres(&self, imp: &Importacio, actualitza: &[usize]) -> Result<ResultatImportacio> {
        let analisi = self.analitza_obres(imp)?;
        let mut fet = ResultatImportacio {
            tipus: "obres".into(),
            ..Default::default()
        };
        let mut nous: HashMap<String, i64> = HashMap::new();
        for r in &analisi {
            if r.estat == "error" || r.estat == "repetida" || (r.estat == "existeix" && !actualitza.contains(&r.n)) {
                fet.saltades += 1;
                continue;
            }
            let mut tipus_id = r.tipus_id;
            if tipus_id.is_none() && !r.tipus_nom.is_empty() {
                let k = normalitza_text(&r.tipus_nom);
                let id = match nous.get(&k) {
                    Some(id) => *id,
                    None => {
                        let ordre: i64 = self
                            .conn
                            .query_row("SELECT COALESCE(MAX(ordre), 0) FROM tipus_obres", [], |x| x.get(0))?;
                        self.conn.execute(
                            "INSERT INTO tipus_obres(nom, ordre) VALUES(?, ?)",
                            rusqlite::params![r.tipus_nom, ordre + 10],
                        )?;
                        let id = self.conn.last_insert_rowid();
                        nous.insert(k, id);
                        fet.tipus_nous += 1;
                        id
                    }
                };
                tipus_id = Some(id);
            }
            let o = &r.o;
            let id = if r.estat == "existeix" {
                // Només es canvia el que porta el full; les agrupacions s'afigen a les que ja tenia
                let mut sets: Vec<String> = vec![];
                let mut ps: Vec<rusqlite::types::Value> = vec![];
                for (c, v) in [
                    ("titol", &o.titol),
                    ("compositor", &o.compositor),
                    ("arranjador", &o.arranjador),
                    ("numero_arxiu", &o.numero_arxiu),
                    ("ubicacio", &o.ubicacio),
                    ("material", &o.material),
                    ("observacions", &o.observacions),
                ] {
                    if !v.is_empty() && imp.te(c) {
                        sets.push(format!("{c} = ?"));
                        ps.push(v.clone().into());
                    }
                }
                if imp.te("estat_obra") {
                    sets.push("estat = ?".into());
                    ps.push(o.estat.to_string().into());
                }
                if imp.te("digitalitzada") {
                    sets.push("digitalitzada = ?".into());
                    ps.push((o.digitalitzada as i64).into());
                }
                if let Some(t) = tipus_id {
                    sets.push("tipus_id = ?".into());
                    ps.push(t.into());
                }
                let id = r.obra_id.unwrap_or(0);
                if !sets.is_empty() {
                    ps.push(id.into());
                    self.conn.execute(
                        &format!("UPDATE obres SET {} WHERE id = ?", sets.join(", ")),
                        rusqlite::params_from_iter(ps),
                    )?;
                }
                fet.actualitzades += 1;
                id
            } else {
                self.conn.execute(
                    "INSERT INTO obres(titol, tipus_id, compositor, arranjador, numero_arxiu, ubicacio, material, estat, digitalitzada, observacions) \
                     VALUES(?,?,?,?,?,?,?,?,?,?)",
                    rusqlite::params![
                        o.titol,
                        tipus_id,
                        nul(&o.compositor),
                        nul(&o.arranjador),
                        nul(&o.numero_arxiu),
                        nul(&o.ubicacio),
                        nul(&o.material),
                        o.estat,
                        o.digitalitzada as i64,
                        nul(&o.observacions)
                    ],
                )?;
                fet.noves += 1;
                self.conn.last_insert_rowid()
            };
            for (a, _) in &r.agrupacions {
                self.conn.execute(
                    "INSERT OR IGNORE INTO obra_agrupacions(obra_id, agrupacio_id) VALUES(?, ?)",
                    [id, *a],
                )?;
            }
        }
        Ok(fet)
    }

    /// Plantilla en CSV per a omplir. Retorna (nom del fitxer, contingut)
    pub fn plantilla_importacio(&self, tipus: &str) -> Result<(String, String)> {
        if !self.pot_importar(tipus) {
            return Err(Error::NoPermes(self.t("err.permis")));
        }
        let cols: Vec<String> = camps(tipus)
            .into_iter()
            .filter(|c| !["cognom2", "nom_complet", "tutor_nom_complet"].contains(c))
            .map(|c| self.t(&format!("imp.camp.{c}")))
            .collect();
        Ok((format!("plantilla-{tipus}.csv"), format!("\u{feff}{}\r\n", cols.join(";"))))
    }
}

type Valors2 = (i64, String);
type Valors3 = (i64, String, Option<String>);

#[cfg(test)]
mod proves {
    use super::*;

    #[test]
    fn capcaleres() {
        assert_eq!(endevina_camp("Nom i cognoms", "persones"), Some("nom_complet"));
        assert_eq!(endevina_camp("Data de naixement", "socis"), Some("data_naixement"));
        assert_eq!(endevina_camp("Telèfon de la mare", "alumnes"), Some("tutor_telefon"));
        assert_eq!(endevina_camp("Nom del pare", "alumnes"), Some("tutor_nom"));
        assert_eq!(endevina_camp("Nº", "socis"), Some("numero"));
        assert_eq!(endevina_camp("NIA", "persones"), None);
        assert_eq!(endevina_camp("Núm. d'arxiu", "obres"), Some("numero_arxiu"));
        assert_eq!(endevina_camp("Autor", "obres"), Some("compositor"));
        assert_eq!(separa_nom("Garcia Puig, Anna"), ("Anna".into(), "Garcia Puig".into(), false));
        assert!(separa_nom("Anna Garcia Puig Soler").2);
    }
}
