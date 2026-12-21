// Entitats declaratives: llistes, fitxes i formularis genèrics (com src/entitats.php i src/crud.php de PHP).
// Cada entitat diu quina taula és, quins camps té i com es validen; el CRUD és el mateix per a totes.
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::{avui, data_valida, Compas, Error, Pagina, Result, PER_PAGINA};
use rusqlite::types::{Value as SqlValue, ValueRef};
use rusqlite::{params_from_iter, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

pub const NOM_PERSONA_SQL: &str = "COALESCE(NULLIF(p.cognoms,'') || ', ', '') || p.nom";

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "tipus", content = "valor", rename_all = "snake_case")]
pub enum Tipus {
    Text,
    Textarea,
    Number,
    Decimal,
    Date,
    Time,
    Bool,
    /// Dia de la setmana (1 = dilluns … 7 = diumenge)
    Dia,
    Select(Vec<&'static str>),
    /// Referència a una altra entitat (pel seu nom)
    Ref(&'static str),
    /// Compte bancari: es desa net (ES12…) i s'accepta el compte antic de 20 xifres
    Iban,
    /// Desplegable amb opcions que tria l'entitat (per exemple, les categories del llibre de caixa)
    Opcions(&'static str),
    Tel,
    Email,
    /// Talla d'un uniforme: en majúscules
    Talla,
    /// Diverses opcions marcades, guardades en una taula d'enllaç: (entitat, taula, columna pròpia, columna de l'altra)
    Refs(&'static str, &'static str, &'static str, &'static str),
    /// Un fitxer adjunt (els documents): es desa a part
    Fitxer,
}

impl Tipus {
    /// No és una columna de la taula
    pub fn virtual_(&self) -> bool {
        matches!(self, Tipus::Refs(..) | Tipus::Fitxer)
    }
}

#[derive(Debug, Clone)]
pub enum Defecte {
    Avui,
    CursActual,
    /// L'any d'avui
    Any,
    /// L'exercici actual pel seu nom («2026» o «2026-2027»)
    Exercici,
    /// El següent número d'arxiu del repertori
    NumeroArxiu,
    Valor(&'static str),
}

#[derive(Debug, Clone)]
pub struct Camp {
    pub nom: &'static str,
    pub tipus: Tipus,
    pub req: bool,
    pub llista: bool,
    pub defecte: Option<Defecte>,
    /// Clau del text d'ajuda
    pub ajuda: Option<&'static str>,
    /// Clau de l'etiqueta, si no és camp.<nom>
    pub etiqueta: Option<&'static str>,
    /// Imports en euros (la interfície els mostra amb «€»)
    pub euros: bool,
    /// Clau del text que es mostra quan la referència és buida (per exemple, «La caixa»)
    pub buit: Option<&'static str>,
    /// Valors per a triar o escriure'n un de nou (federacions, càrrecs de festa…)
    pub suggeriments: Option<&'static str>,
}

pub fn camp(nom: &'static str, tipus: Tipus) -> Camp {
    Camp {
        nom,
        tipus,
        req: false,
        llista: false,
        defecte: None,
        ajuda: None,
        etiqueta: None,
        euros: false,
        buit: None,
        suggeriments: None,
    }
}

impl Camp {
    pub fn req(mut self) -> Self {
        self.req = true;
        self
    }
    pub fn llista(mut self) -> Self {
        self.llista = true;
        self
    }
    pub fn defecte(mut self, d: Defecte) -> Self {
        self.defecte = Some(d);
        self
    }
    pub fn ajuda(mut self, a: &'static str) -> Self {
        self.ajuda = Some(a);
        self
    }
    pub fn etiqueta(mut self, e: &'static str) -> Self {
        self.etiqueta = Some(e);
        self
    }
    pub fn euros(mut self) -> Self {
        self.euros = true;
        self
    }
    pub fn buit(mut self, b: &'static str) -> Self {
        self.buit = Some(b);
        self
    }
    pub fn suggeriments(mut self, s: &'static str) -> Self {
        self.suggeriments = Some(s);
        self
    }
}

pub type Valors = Map<String, Value>;
type Valida = fn(&Compas, &Valors, Option<i64>) -> Result<Option<String>>;
type Despres = fn(&Compas, i64, &Valors) -> Result<()>;
type PermesElimina = fn(&Compas, i64) -> Result<Option<String>>;
type DespresElimina = fn(&Compas, &Valors) -> Result<()>;
type Carrega = fn(&Compas, &mut Valors) -> Result<()>;

pub struct Entitat {
    pub nom: &'static str,
    /// Mòdul de permisos: <cap>.view i <cap>.edit
    pub cap: &'static str,
    pub taula: &'static str,
    /// FROM de la llista (la taula com a «t», amb els JOIN que calguen)
    pub from: String,
    pub ordre: &'static str,
    pub cerca: Vec<&'static str>,
    /// Consulta que dona «id, e» (el nom que es mostra quan una altra entitat hi apunta)
    pub etiqueta: String,
    pub filtres: Vec<(&'static str, &'static str)>,
    pub camps: Vec<Camp>,
    /// Llistes filles que es mostren a la fitxa: (entitat, camp que apunta ací)
    pub fills: Vec<(&'static str, &'static str)>,
    pub valida: Option<Valida>,
    pub despres: Option<Despres>,
    /// És el perfil d'una persona (alumne, professor…): la llista mostra el seu nom
    pub persona: bool,
    /// Columnes calculades que només es mostren: (nom, clau del text, SQL)
    pub extres: Vec<(&'static str, &'static str, &'static str)>,
    /// Columna que se suma a la llista (l'import dels rebuts…)
    pub suma: Option<&'static str>,
    /// Només es mira: no es crea ni s'edita des del formulari genèric (les remeses)
    pub nomes_lectura: bool,
    /// Abans d'eliminar: un motiu per a no deixar-ho fer
    pub elimina_permes: Option<PermesElimina>,
    /// Després d'eliminar (amb la fila que hi havia)
    pub despres_elimina: Option<DespresElimina>,
    /// Per a cada fila llegida: valors calculats en Rust (noms traduïts, comptes…)
    pub carrega: Option<Carrega>,
}

impl Entitat {
    pub(crate) fn nova(nom: &'static str, cap: &'static str, ordre: &'static str, etiqueta: &str) -> Self {
        Entitat {
            nom,
            cap,
            taula: nom,
            from: format!("{nom} t"),
            ordre,
            cerca: vec![],
            etiqueta: etiqueta.to_string(),
            filtres: vec![],
            camps: vec![],
            fills: vec![],
            valida: None,
            despres: None,
            persona: false,
            extres: vec![],
            suma: None,
            nomes_lectura: false,
            elimina_permes: None,
            despres_elimina: None,
            carrega: None,
        }
    }

    /// Perfil d'una persona (alumnes, professors…)
    fn perfil(nom: &'static str, cap: &'static str) -> Self {
        let mut e = Entitat::nova(
            nom,
            cap,
            "p.cognoms COLLATE ALFA, p.nom COLLATE ALFA",
            &format!("SELECT t.id, {NOM_PERSONA_SQL} AS e FROM {nom} t JOIN persones p ON p.id = t.persona_id ORDER BY e COLLATE ALFA"),
        );
        e.from = format!("{nom} t JOIN persones p ON p.id = t.persona_id");
        e.cerca = vec!["p.nom", "p.cognoms"];
        e.persona = true;
        e
    }
}

const ESTATS: [&str; 2] = ["actiu", "baixa"];

pub(crate) fn estat() -> Camp {
    camp("estat", Tipus::Select(ESTATS.to_vec()))
        .llista()
        .defecte(Defecte::Valor("actiu"))
}

pub(crate) fn obs() -> Camp {
    camp("observacions", Tipus::Textarea)
}

/// Totes les entitats genèriques
pub fn entitats() -> Vec<Entitat> {
    let mut v = vec![];

    // ---------- Escola ----------
    let mut alumnes = Entitat::perfil("alumnes", "escola");
    alumnes.cerca.push("t.nia");
    alumnes.filtres = vec![("sense_nia", "t.nia IS NULL AND t.estat = 'actiu'")];
    alumnes.camps = vec![
        camp("persona_id", Tipus::Ref("persones")).req().llista(),
        camp("nia", Tipus::Text).llista().ajuda("ajuda.nia"),
        camp("data_alta", Tipus::Date).llista().defecte(Defecte::Avui),
        camp("data_baixa", Tipus::Date),
        estat(),
        camp("pagador_id", Tipus::Ref("persones")).ajuda("ajuda.pagador"),
        camp("descompte_pct", Tipus::Decimal).ajuda("ajuda.descompte_pct"),
        obs(),
    ];
    alumnes.fills = vec![("tutories", "alumne_id"), ("matricules", "alumne_id")];
    alumnes.valida = Some(valida_alumne);
    v.push(alumnes);

    let mut professors = Entitat::perfil("professors", "escola");
    professors.filtres = vec![("sense_certificat", "t.certificat_delictes IS NULL")];
    professors.camps = vec![
        camp("persona_id", Tipus::Ref("persones")).req().llista(),
        camp("data_alta", Tipus::Date).llista().defecte(Defecte::Avui),
        camp("data_baixa", Tipus::Date),
        estat(),
        camp("certificat_delictes", Tipus::Date).llista().ajuda("ajuda.certificat_delictes"),
        obs(),
    ];
    professors.fills = vec![("grups", "professor_id")];
    v.push(professors);

    let mut tutories = Entitat::nova(
        "tutories",
        "escola",
        "p.cognoms COLLATE ALFA, p.nom COLLATE ALFA",
        "SELECT id, id AS e FROM tutories",
    );
    tutories.from = "tutories t JOIN persones p ON p.id = t.tutor_id".into();
    tutories.cerca = vec!["p.nom", "p.cognoms"];
    tutories.camps = vec![
        camp("alumne_id", Tipus::Ref("alumnes")).req().llista(),
        camp("tutor_id", Tipus::Ref("persones")).req().llista(),
        camp("tipus_relacio", Tipus::Select(vec!["mare", "pare", "tutor_legal", "altre"]))
            .llista()
            .defecte(Defecte::Valor("mare")),
        camp("principal", Tipus::Bool).llista(),
        camp("rep_comunicacions", Tipus::Bool).defecte(Defecte::Valor("1")),
        obs(),
    ];
    v.push(tutories);

    let mut cursos = Entitat::nova(
        "cursos",
        "escola",
        "t.data_inici DESC, t.nom DESC",
        "SELECT id, nom AS e FROM cursos ORDER BY data_inici DESC, nom DESC",
    );
    cursos.cerca = vec!["t.nom"];
    cursos.camps = vec![
        camp("nom", Tipus::Text).req().llista(),
        camp("data_inici", Tipus::Date).llista(),
        camp("data_fi", Tipus::Date).llista(),
        camp("estat", Tipus::Select(vec!["actiu", "tancat"]))
            .llista()
            .defecte(Defecte::Valor("actiu")),
        camp("actual", Tipus::Bool).llista(),
    ];
    cursos.fills = vec![("periodes", "curs_id"), ("grups", "curs_id"), ("matricules", "curs_id")];
    cursos.valida = Some(|c, d, _| Ok(dates_ordenades(c, d, "data_inici", "data_fi")));
    // Un sol curs pot ser l'actual
    cursos.despres = Some(|c, id, d| {
        if d.get("actual").and_then(Value::as_i64) == Some(1) {
            c.conn.execute("UPDATE cursos SET actual = 0 WHERE id <> ?", [id])?;
        }
        Ok(())
    });
    v.push(cursos);

    let mut periodes = Entitat::nova(
        "periodes",
        "escola",
        "c.data_inici DESC, t.ordre",
        "SELECT pe.id, pe.nom || ' (' || c.nom || ')' AS e FROM periodes pe JOIN cursos c ON c.id = pe.curs_id ORDER BY c.data_inici DESC, pe.ordre",
    );
    periodes.from = "periodes t JOIN cursos c ON c.id = t.curs_id".into();
    periodes.camps = vec![
        camp("nom", Tipus::Text).req().llista().ajuda("ajuda.periode"),
        camp("curs_id", Tipus::Ref("cursos")).req().llista().defecte(Defecte::CursActual),
        camp("ordre", Tipus::Number).llista().defecte(Defecte::Valor("1")),
    ];
    v.push(periodes);

    let mut assignatures = Entitat::nova(
        "assignatures",
        "escola",
        "t.nom COLLATE ALFA",
        "SELECT id, nom AS e FROM assignatures ORDER BY nom COLLATE ALFA",
    );
    assignatures.cerca = vec!["t.nom"];
    assignatures.camps = vec![
        camp("nom", Tipus::Text).req().llista(),
        camp("tipus", Tipus::Select(vec!["llenguatge", "instrument", "conjunt", "cor", "altra"])).llista(),
        camp("descripcio", Tipus::Textarea),
        estat(),
    ];
    assignatures.fills = vec![("grups", "assignatura_id")];
    v.push(assignatures);

    let mut aules = Entitat::nova(
        "aules",
        "escola",
        "t.nom COLLATE ALFA",
        "SELECT id, nom AS e FROM aules ORDER BY nom COLLATE ALFA",
    );
    aules.cerca = vec!["t.nom"];
    aules.camps = vec![
        camp("nom", Tipus::Text).req().llista(),
        camp("capacitat", Tipus::Number).llista(),
        obs(),
    ];
    v.push(aules);

    let mut grups = Entitat::nova(
        "grups",
        "escola",
        "c.data_inici DESC, a.nom COLLATE ALFA, t.nom COLLATE ALFA",
        "SELECT g.id, a.nom || ' · ' || g.nom || ' (' || c.nom || ')' AS e FROM grups g JOIN assignatures a ON a.id = g.assignatura_id \
         JOIN cursos c ON c.id = g.curs_id ORDER BY c.data_inici DESC, a.nom COLLATE ALFA, g.nom COLLATE ALFA",
    );
    grups.from = "grups t JOIN assignatures a ON a.id = t.assignatura_id JOIN cursos c ON c.id = t.curs_id".into();
    grups.cerca = vec!["t.nom", "a.nom"];
    grups.camps = vec![
        camp("assignatura_id", Tipus::Ref("assignatures")).req().llista(),
        camp("nom", Tipus::Text).req().llista().ajuda("ajuda.grup"),
        camp("curs_id", Tipus::Ref("cursos")).req().llista().defecte(Defecte::CursActual),
        camp("professor_id", Tipus::Ref("professors")).llista(),
        camp("aula_id", Tipus::Ref("aules")).llista(),
        estat(),
    ];
    grups.fills = vec![("horaris", "grup_id"), ("matricula_grups", "grup_id")];
    grups.extres = vec![(
        "_alumnes",
        "ent.alumnes",
        "(SELECT COUNT(*) FROM matricula_grups mg2 JOIN matricules m2 ON m2.id = mg2.matricula_id WHERE mg2.grup_id = t.id AND m2.estat = 'actiu')",
    )];
    v.push(grups);

    let mut horaris = Entitat::nova("horaris", "escola", "t.dia, t.hora_inici", "SELECT id, id AS e FROM horaris");
    horaris.camps = vec![
        camp("grup_id", Tipus::Ref("grups")).req().llista(),
        camp("dia", Tipus::Dia).req().llista(),
        camp("hora_inici", Tipus::Time).req().llista(),
        camp("hora_fi", Tipus::Time).req().llista(),
    ];
    horaris.valida = Some(|c, d, _| {
        let (i, f) = (
            d.get("hora_inici").and_then(Value::as_str),
            d.get("hora_fi").and_then(Value::as_str),
        );
        Ok(match (i, f) {
            (Some(i), Some(f)) if f <= i => Some(c.t("err.hores")),
            _ => None,
        })
    });
    v.push(horaris);

    let mut matricules = Entitat::nova(
        "matricules",
        "escola",
        "c.data_inici DESC, p.cognoms COLLATE ALFA, p.nom COLLATE ALFA",
        &format!(
            "SELECT m.id, {NOM_PERSONA_SQL} || ' (' || c.nom || ')' AS e FROM matricules m JOIN alumnes al ON al.id = m.alumne_id \
             JOIN persones p ON p.id = al.persona_id JOIN cursos c ON c.id = m.curs_id ORDER BY c.data_inici DESC, e COLLATE ALFA"
        ),
    );
    matricules.from =
        "matricules t JOIN alumnes al ON al.id = t.alumne_id JOIN persones p ON p.id = al.persona_id JOIN cursos c ON c.id = t.curs_id"
            .into();
    matricules.cerca = vec!["p.nom", "p.cognoms", "c.nom"];
    matricules.camps = vec![
        camp("alumne_id", Tipus::Ref("alumnes")).req().llista(),
        camp("curs_id", Tipus::Ref("cursos")).req().llista().defecte(Defecte::CursActual),
        camp("data", Tipus::Date).llista().defecte(Defecte::Avui),
        estat(),
        obs(),
    ];
    matricules.fills = vec![("matricula_grups", "matricula_id")];
    matricules.extres = vec![(
        "_grups",
        "ent.grups",
        "(SELECT group_concat(x, ', ') FROM (SELECT a2.nom || ' ' || g2.nom AS x FROM matricula_grups mg2 JOIN grups g2 ON g2.id = mg2.grup_id \
         JOIN assignatures a2 ON a2.id = g2.assignatura_id WHERE mg2.matricula_id = t.id ORDER BY a2.nom))",
    )];
    v.push(matricules);

    let mut mg = Entitat::nova(
        "matricula_grups",
        "escola",
        "p.cognoms COLLATE ALFA, p.nom COLLATE ALFA",
        "SELECT id, id AS e FROM matricula_grups",
    );
    mg.from = "matricula_grups t JOIN matricules m ON m.id = t.matricula_id JOIN alumnes al ON al.id = m.alumne_id JOIN persones p ON p.id = al.persona_id".into();
    mg.camps = vec![
        camp("matricula_id", Tipus::Ref("matricules")).req().llista(),
        camp("grup_id", Tipus::Ref("grups")).req().llista(),
    ];
    mg.valida = Some(|c, d, _| {
        let curs = |sql: &str, id: Option<i64>| -> Result<Option<i64>> { Ok(c.conn.query_row(sql, [id], |r| r.get(0)).optional()?) };
        let c1 = curs(
            "SELECT curs_id FROM matricules WHERE id = ?",
            d.get("matricula_id").and_then(Value::as_i64),
        )?;
        let c2 = curs("SELECT curs_id FROM grups WHERE id = ?", d.get("grup_id").and_then(Value::as_i64))?;
        Ok(if c1 != c2 { Some(c.t("err.grup_curs")) } else { None })
    });
    v.push(mg);

    v.extend(crate::economia::entitats());
    v.extend(crate::associacio::entitats());
    v
}

fn dates_ordenades(c: &Compas, d: &Valors, inici: &str, fi: &str) -> Option<String> {
    match (d.get(inici).and_then(Value::as_str), d.get(fi).and_then(Value::as_str)) {
        (Some(i), Some(f)) if f < i => Some(c.t("err.dates")),
        _ => None,
    }
}

/// NIA: 6 xifres i un sol alumne amb cada NIA
fn valida_alumne(c: &Compas, d: &Valors, id: Option<i64>) -> Result<Option<String>> {
    c.error_nia(d.get("nia").and_then(Value::as_str), id)
}

pub fn entitat(nom: &str) -> Option<Entitat> {
    entitats().into_iter().find(|e| e.nom == nom)
}

/* ---------------- El que rep la interfície ---------------- */

#[derive(Debug, Clone, Serialize)]
pub struct CampEsquema {
    pub nom: String,
    pub etiqueta: String,
    pub tipus: Tipus,
    pub req: bool,
    pub llista: bool,
    pub ajuda: Option<String>,
    pub defecte: Value,
    /// Per als desplegables: valor → nom
    pub opcions: Vec<(Value, String)>,
    pub euros: bool,
    /// Text quan la referència és buida
    pub buit: Option<String>,
    pub suggeriments: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Esquema {
    pub nom: String,
    pub titol: String,
    pub titol1: String,
    pub camps: Vec<CampEsquema>,
    pub filtres: Vec<(String, String)>,
    pub fills: Vec<(String, String, String)>,
    /// Fitxes de les quals penja: (entitat, camp que hi apunta)
    pub pares: Vec<(String, String)>,
    pub persona: bool,
    pub pot_editar: bool,
    /// Columnes calculades: (nom, etiqueta)
    pub extres: Vec<(String, String)>,
    pub suma: Option<String>,
    pub nomes_lectura: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct FiltreLlista {
    pub cerca: Option<String>,
    pub filtre: Option<String>,
    pub pagina: Option<i64>,
    /// Només les files d'un pare: (camp, id)
    pub pare: Option<(String, i64)>,
    /// Totes, sense pàgines (per a les llistes filles)
    #[serde(default)]
    pub totes: bool,
}

impl Compas {
    fn entitat_permesa(&self, nom: &str, edita: bool) -> Result<Entitat> {
        let e = entitat(nom).ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
        self.requereix(&format!("{}.{}", e.cap, if edita { "edit" } else { "view" }))?;
        Ok(e)
    }

    pub fn curs_actual(&self) -> Result<Option<i64>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id FROM cursos WHERE actual = 1 OR estat = 'actiu' ORDER BY actual DESC, data_inici DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// Les opcions d'una referència: id → nom
    pub fn opcions_ref(&self, nom: &str) -> Result<Vec<(i64, String)>> {
        let sql = if nom == "persones" {
            format!("SELECT p.id, {NOM_PERSONA_SQL} AS e FROM persones p ORDER BY e COLLATE ALFA")
        } else {
            entitat(nom).ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?.etiqueta
        };
        let mut st = self.conn.prepare(&sql)?;
        let v = st
            .query_map([], |r| Ok((r.get::<_, i64>(0)?, valor_text(r.get_ref(1)?))))?
            .collect::<std::result::Result<_, _>>()?;
        Ok(v)
    }

    pub fn esquema(&self, nom: &str) -> Result<Esquema> {
        let e = self.entitat_permesa(nom, false)?;
        let curs = self.curs_actual()?;
        let camps = e
            .camps
            .iter()
            .map(|c| {
                let opcions = match &c.tipus {
                    Tipus::Select(o) => o.iter().map(|x| (json!(x), self.t(&format!("opt.{x}")))).collect(),
                    Tipus::Dia => (1..=7).map(|d| (json!(d), self.t(&format!("dia.{d}")))).collect(),
                    Tipus::Opcions(o) => self.opcions_dinamiques(o)?.into_iter().map(|(k, v)| (json!(k), v)).collect(),
                    _ => vec![],
                };
                let defecte = match &c.defecte {
                    Some(Defecte::Avui) => json!(avui()),
                    Some(Defecte::CursActual) => curs.map(|x| json!(x)).unwrap_or(Value::Null),
                    Some(Defecte::Any) => json!(chrono::Datelike::year(&chrono::Local::now().date_naive())),
                    Some(Defecte::Exercici) => json!(self.nom_exercici(self.any_exercici())),
                    Some(Defecte::NumeroArxiu) => self.seguent_numero_arxiu()?.map(Value::String).unwrap_or(Value::Null),
                    Some(Defecte::Valor(v)) => match c.tipus {
                        Tipus::Number | Tipus::Bool | Tipus::Dia => v.parse::<i64>().map(|n| json!(n)).unwrap_or(Value::Null),
                        _ => json!(v),
                    },
                    None => Value::Null,
                };
                Ok(CampEsquema {
                    nom: c.nom.into(),
                    etiqueta: self.t(c.etiqueta.unwrap_or(&format!("camp.{}", c.nom))),
                    tipus: c.tipus.clone(),
                    req: c.req,
                    llista: c.llista,
                    ajuda: c.ajuda.map(|a| self.t(a)),
                    defecte,
                    opcions,
                    euros: c.euros,
                    buit: c.buit.map(|b| self.t(b)),
                    suggeriments: match c.suggeriments {
                        Some(s) => self.suggeriments(s)?,
                        None => vec![],
                    },
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Esquema {
            nom: e.nom.into(),
            titol: self.t(&format!("ent.{}", e.nom)),
            titol1: self.t(&format!("ent1.{}", e.nom)),
            camps,
            filtres: e
                .filtres
                .iter()
                .map(|(k, _)| (k.to_string(), self.t(&format!("filtre.{k}"))))
                .collect(),
            fills: e
                .fills
                .iter()
                .map(|(f, c)| (f.to_string(), c.to_string(), self.t(&format!("ent.{f}"))))
                .collect(),
            pares: entitats()
                .iter()
                .flat_map(|p| {
                    p.fills
                        .iter()
                        .filter(|(f, _)| *f == e.nom)
                        .map(move |(_, c)| (p.nom.to_string(), c.to_string()))
                })
                .collect(),
            persona: e.persona,
            pot_editar: self.pot(&format!("{}.edit", e.cap)),
            extres: e.extres.iter().map(|(n, k, _)| (n.to_string(), self.t(k))).collect(),
            suma: e.suma.map(str::to_string),
            nomes_lectura: e.nomes_lectura,
        })
    }

    /// Les files d'una entitat, amb els noms de les referències ja posats (camp + «_nom»)
    pub fn llista(&self, nom: &str, f: &FiltreLlista) -> Result<Pagina<Valors>> {
        let e = self.entitat_permesa(nom, false)?;
        let mut on = vec![];
        let mut vals: Vec<SqlValue> = vec![];
        if let Some(k) = f.filtre.as_deref().filter(|k| !k.is_empty()) {
            if let Some((_, sql)) = e.filtres.iter().find(|(n, _)| *n == k) {
                let exercici = self.nom_exercici(self.any_exercici()).replace('\'', "''");
                on.push(sql.replace("{exercici}", &format!("'{exercici}'")));
            }
        }
        if let Some((camp, id)) = &f.pare {
            if e.camps.iter().any(|c| c.nom == camp) {
                on.push(format!("t.{camp} = ?"));
                vals.push(SqlValue::Integer(*id));
            }
        }
        if let Some(c) = f.cerca.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
            if !e.cerca.is_empty() {
                for paraula in c.split_whitespace() {
                    on.push(format!(
                        "({})",
                        e.cerca
                            .iter()
                            .map(|col| format!("CLAU({col}) LIKE ?"))
                            .collect::<Vec<_>>()
                            .join(" OR ")
                    ));
                    let p = format!("%{}%", crate::db::clau_alfabetica(paraula));
                    vals.extend(e.cerca.iter().map(|_| SqlValue::Text(p.clone())));
                }
            }
        }
        let on = if on.is_empty() { "1".into() } else { on.join(" AND ") };
        let total: i64 = self.conn.query_row(
            &format!("SELECT COUNT(*) FROM {} WHERE {on}", e.from),
            params_from_iter(vals.iter()),
            |r| r.get(0),
        )?;
        let pagina = f.pagina.unwrap_or(1).max(1);
        let limit = if f.totes {
            String::new()
        } else {
            format!(" LIMIT {PER_PAGINA} OFFSET {}", (pagina - 1) * PER_PAGINA)
        };
        let extra = columnes_extra(&e);
        let sql = format!("SELECT t.*{extra} FROM {} WHERE {on} ORDER BY {}{limit}", e.from, e.ordre);
        let files = self.files(&e, &sql, &vals)?;
        let suma = match e.suma {
            Some(col) => Some(self.conn.query_row(
                &format!("SELECT ROUND(COALESCE(SUM(t.{col}), 0), 2) FROM {} WHERE {on}", e.from),
                params_from_iter(vals.iter()),
                |r| r.get(0),
            )?),
            None => None,
        };
        Ok(Pagina {
            files,
            total,
            pagina,
            per_pagina: if f.totes { total.max(1) } else { PER_PAGINA },
            suma,
        })
    }

    pub fn fila(&self, nom: &str, id: i64) -> Result<Valors> {
        let e = self.entitat_permesa(nom, false)?;
        let extra = columnes_extra(&e);
        let sql = format!("SELECT t.*{extra} FROM {} WHERE t.id = ?", e.from);
        self.files(&e, &sql, &[SqlValue::Integer(id)])?
            .pop()
            .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))
    }

    fn files(&self, e: &Entitat, sql: &str, vals: &[SqlValue]) -> Result<Vec<Valors>> {
        let mut st = self.conn.prepare(sql)?;
        let noms: Vec<String> = st.column_names().map(|s| s.to_string()).collect();
        let mut files: Vec<Valors> = st
            .query_map(params_from_iter(vals.iter()), |r| {
                let mut m = Map::new();
                for (i, n) in noms.iter().enumerate() {
                    m.insert(n.clone(), valor_json(r.get_ref(i)?));
                }
                Ok(m)
            })?
            .collect::<std::result::Result<_, _>>()?;
        // Noms de les referències i dels desplegables
        let mut cache: HashMap<&str, HashMap<i64, String>> = HashMap::new();
        for c in &e.camps {
            match &c.tipus {
                Tipus::Ref(r) => {
                    if !cache.contains_key(r) {
                        cache.insert(r, self.opcions_ref(r)?.into_iter().collect());
                    }
                    for f in files.iter_mut() {
                        // Algunes columnes de referència són TEXT (tarifes.tipus_soci): «3» és el 3
                        let id = match f.get(c.nom) {
                            Some(Value::String(s)) => s.parse::<i64>().ok(),
                            Some(v) => v.as_i64(),
                            None => None,
                        };
                        if let (Some(Value::String(_)), Some(n)) = (f.get(c.nom), id) {
                            f.insert(c.nom.into(), json!(n));
                        }
                        let n = id
                            .and_then(|id| cache[r].get(&id).cloned())
                            .or_else(|| c.buit.filter(|_| id.is_none()).map(|b| self.t(b)));
                        f.insert(format!("{}_nom", c.nom), n.map(Value::String).unwrap_or(Value::Null));
                    }
                }
                Tipus::Opcions(o) => {
                    let noms: HashMap<String, String> = self.opcions_dinamiques(o)?.into_iter().collect();
                    for f in files.iter_mut() {
                        let n = f
                            .get(c.nom)
                            .and_then(Value::as_str)
                            .map(|k| noms.get(k).cloned().unwrap_or_else(|| self.t(&format!("opt.{k}"))));
                        f.insert(format!("{}_nom", c.nom), n.map(Value::String).unwrap_or(Value::Null));
                    }
                }
                Tipus::Select(_) | Tipus::Dia => {
                    for f in files.iter_mut() {
                        let n = match f.get(c.nom) {
                            Some(Value::String(s)) => Some(self.t(&format!("opt.{s}"))),
                            Some(Value::Number(d)) => Some(self.t(&format!("dia.{d}"))),
                            _ => None,
                        };
                        f.insert(format!("{}_nom", c.nom), n.map(Value::String).unwrap_or(Value::Null));
                    }
                }
                _ => {}
            }
        }
        for c in &e.camps {
            if let Tipus::Refs(r, taula, propi, altra) = &c.tipus {
                let noms: HashMap<i64, String> = self.opcions_ref(r)?.into_iter().collect();
                for f in files.iter_mut() {
                    let id = f.get("id").and_then(Value::as_i64).unwrap_or(0);
                    let mut st = self
                        .conn
                        .prepare_cached(&format!("SELECT {altra} FROM {taula} WHERE {propi} = ?"))?;
                    let ids: Vec<i64> = st.query_map([id], |x| x.get(0))?.collect::<std::result::Result<_, _>>()?;
                    let mut n: Vec<String> = ids.iter().filter_map(|i| noms.get(i).cloned()).collect();
                    n.sort_by(|a, b| crate::db::compara_alfa(a, b));
                    f.insert(c.nom.into(), json!(ids));
                    f.insert(
                        format!("{}_nom", c.nom),
                        if n.is_empty() { Value::Null } else { json!(n.join(", ")) },
                    );
                }
            }
        }
        if let Some(carrega) = e.carrega {
            for f in files.iter_mut() {
                carrega(self, f)?;
            }
        }
        Ok(files)
    }

    /// Opcions que tria l'entitat: (codi, nom)
    pub fn opcions_dinamiques(&self, nom: &str) -> Result<Vec<(String, String)>> {
        match nom {
            "categories_caixa" => self.categories_caixa(),
            "tipus_agrupacio" => Ok(self
                .opcions_agrupacio()?
                .into_iter()
                .map(|o| (o.to_string(), self.t(&format!("opt.{o}"))))
                .collect()),
            _ => Ok(vec![]),
        }
    }

    /// Crea (sense id) o modifica una fila. Torna l'id.
    pub fn desa_fila(&mut self, nom: &str, id: Option<i64>, entrada: &Valors) -> Result<i64> {
        let e = self.entitat_permesa(nom, true)?;
        if e.nomes_lectura {
            return Err(Error::NoPermes(self.t("err.permis")));
        }
        let mut d = Valors::new();
        let mut refs: Vec<(&Tipus, Vec<i64>)> = vec![];
        for c in &e.camps {
            if let Tipus::Refs(..) = c.tipus {
                let mut ids: Vec<i64> = match entrada.get(c.nom) {
                    Some(Value::Array(a)) => a
                        .iter()
                        .filter_map(|x| x.as_i64().or_else(|| x.as_str().and_then(|s| s.parse().ok())))
                        .filter(|x| *x > 0)
                        .collect(),
                    _ => vec![],
                };
                ids.sort_unstable();
                ids.dedup();
                refs.push((&c.tipus, ids));
                continue;
            }
            if c.tipus.virtual_() {
                continue;
            }
            let mut v = normalitza(&c.tipus, entrada.get(c.nom).unwrap_or(&Value::Null));
            if let (Tipus::Opcions(o), Some(k)) = (&c.tipus, v.as_str()) {
                if !self.opcions_dinamiques(o)?.iter().any(|(x, _)| x == k) {
                    v = Value::Null;
                }
            }
            // Text o data que no s'entén: millor dir-ho que guardar-ho buit
            let cru = entrada.get(c.nom).and_then(Value::as_str).map(str::trim).unwrap_or("");
            if v.is_null() && !cru.is_empty() && matches!(c.tipus, Tipus::Date | Tipus::Time | Tipus::Number | Tipus::Decimal | Tipus::Iban)
            {
                return Err(Error::validacio(Some(c.nom), self.tf("err.format", &[&self.etiqueta(c)])));
            }
            let v = if v.is_null() && (id.is_none() || matches!(c.tipus, Tipus::Number)) {
                match &c.defecte {
                    Some(Defecte::Valor(x)) if matches!(c.tipus, Tipus::Select(_) | Tipus::Bool | Tipus::Number | Tipus::Decimal) => {
                        normalitza(&c.tipus, &json!(x))
                    }
                    _ => v,
                }
            } else {
                v
            };
            if c.req && v.is_null() {
                return Err(Error::validacio(Some(c.nom), self.tf("err.obligatori", &[&self.etiqueta(c)])));
            }
            if let (Tipus::Ref(r), Some(rid)) = (&c.tipus, v.as_i64()) {
                let taula = if *r == "persones" {
                    "persones"
                } else {
                    entitat(r).map(|x| x.taula).unwrap_or(r)
                };
                let hi_es: bool = self
                    .conn
                    .query_row(&format!("SELECT 1 FROM {taula} WHERE id = ?"), [rid], |_| Ok(true))
                    .optional()?
                    .unwrap_or(false);
                if !hi_es {
                    return Err(Error::validacio(Some(c.nom), self.t("err.relacio")));
                }
            }
            // Les columnes NOT NULL amb valor per defecte (estat…): si es deixa buit, el de sempre
            if v.is_null() {
                if let (Tipus::Select(o), Some(Defecte::Valor(x))) = (&c.tipus, &c.defecte) {
                    if o.contains(x) {
                        d.insert(c.nom.into(), json!(x));
                        continue;
                    }
                }
                if matches!(c.tipus, Tipus::Bool) {
                    d.insert(c.nom.into(), json!(0));
                    continue;
                }
            }
            d.insert(c.nom.into(), v);
        }
        if let Some(valida) = e.valida {
            if let Some(m) = valida(self, &d, id)? {
                return Err(Error::validacio(None, m));
            }
        }
        // Les columnes NOT NULL amb valor per defecte que es deixen buides: en una fila nova, el de la base de dades; en una que ja hi és, el que tenia
        let mut amb_defecte: Vec<String> = vec![];
        {
            let mut st = self.conn.prepare(&format!("PRAGMA table_info({})", e.taula))?;
            for r in st.query_map([], |r| {
                Ok((r.get::<_, String>(1)?, r.get::<_, i64>(3)?, r.get::<_, Option<String>>(4)?))
            })? {
                let (col, notnull, dflt) = r?;
                if notnull != 0 && dflt.is_some() {
                    amb_defecte.push(col);
                }
            }
        }
        let cols: Vec<&str> = e
            .camps
            .iter()
            .filter(|c| !c.tipus.virtual_() && !(d[c.nom].is_null() && amb_defecte.iter().any(|x| x == c.nom)))
            .map(|c| c.nom)
            .collect();
        let vals: Vec<SqlValue> = cols.iter().map(|c| valor_sql(&d[*c])).collect();
        let tx = self.conn.unchecked_transaction()?;
        let r = match id {
            Some(id) => {
                let sets = cols.iter().map(|c| format!("{c} = ?")).collect::<Vec<_>>().join(", ");
                let mut v = vals.clone();
                v.push(SqlValue::Integer(id));
                tx.execute(&format!("UPDATE {} SET {sets} WHERE id = ?", e.taula), params_from_iter(v.iter()))
                    .map(|n| (n, id))
            }
            None => {
                let marques = cols.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
                tx.execute(
                    &format!("INSERT INTO {}({}) VALUES({marques})", e.taula, cols.join(", ")),
                    params_from_iter(vals.iter()),
                )
                .map(|n| (n, tx.last_insert_rowid()))
            }
        };
        let (n, nou) = match r {
            Ok(x) => x,
            Err(err) if err.to_string().contains("UNIQUE") => return Err(Error::validacio(None, self.t("err.duplicat"))),
            Err(err) => return Err(err.into()),
        };
        if n == 0 {
            return Err(Error::NoTrobat(self.t("err.no_trobat")));
        }
        // Les opcions marcades: es treuen les que ja no hi són i s'afigen les noves (les que hi eren es queden com estaven)
        for (t, ids) in &refs {
            if let Tipus::Refs(r, taula, propi, altra) = t {
                let taula_ref = entitat(r).map(|x| x.taula).unwrap_or(r);
                let valids: Vec<i64> = ids
                    .iter()
                    .copied()
                    .filter(|i| {
                        tx.query_row(&format!("SELECT 1 FROM {taula_ref} WHERE id = ?"), [i], |_| Ok(()))
                            .optional()
                            .ok()
                            .flatten()
                            .is_some()
                    })
                    .collect();
                let llista = valids.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(",");
                tx.execute(
                    &format!("DELETE FROM {taula} WHERE {propi} = ? AND {altra} NOT IN ({llista})"),
                    [nou],
                )?;
                for i in &valids {
                    tx.execute(&format!("INSERT OR IGNORE INTO {taula}({propi}, {altra}) VALUES(?, ?)"), [nou, *i])?;
                }
            }
        }
        if let Some(despres) = e.despres {
            despres(self, nou, &d)?;
        }
        tx.commit()?;
        self.audita(if id.is_some() { "modifica" } else { "crea" }, Some(e.nom), Some(nou), None)?;
        Ok(nou)
    }

    pub fn elimina_fila(&mut self, nom: &str, id: i64) -> Result<()> {
        let e = self.entitat_permesa(nom, true)?;
        if e.nomes_lectura {
            return Err(Error::NoPermes(self.t("err.permis")));
        }
        if let Some(permes) = e.elimina_permes {
            if let Some(m) = permes(self, id)? {
                return Err(Error::validacio(None, m));
            }
        }
        let abans = match e.despres_elimina {
            Some(_) => Some(self.fila(nom, id)?),
            None => None,
        };
        match self.conn.execute(&format!("DELETE FROM {} WHERE id = ?", e.taula), [id]) {
            Ok(0) => Err(Error::NoTrobat(self.t("err.no_trobat"))),
            Ok(_) => {
                if let (Some(f), Some(abans)) = (e.despres_elimina, &abans) {
                    f(self, abans)?;
                }
                self.audita("elimina", Some(e.nom), Some(id), None)
            }
            Err(err) if err.to_string().contains("FOREIGN KEY") => Err(Error::validacio(None, self.t("err.no_eliminable"))),
            Err(err) => Err(err.into()),
        }
    }

    fn etiqueta(&self, c: &Camp) -> String {
        self.t(c.etiqueta.unwrap_or(&format!("camp.{}", c.nom)))
    }
}

fn columnes_extra(e: &Entitat) -> String {
    let mut s = if e.persona {
        format!(", {NOM_PERSONA_SQL} AS _persona")
    } else {
        String::new()
    };
    for (n, _, sql) in &e.extres {
        s += &format!(", {sql} AS {n}");
    }
    s
}

/// Com normalitza() de PHP: el valor ja net, o null
pub fn normalitza(tipus: &Tipus, v: &Value) -> Value {
    let s = match v {
        Value::Null => return Value::Null,
        Value::Bool(b) => (*b as i64).to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.trim().to_string(),
        _ => return Value::Null,
    };
    match tipus {
        Tipus::Bool => json!(if s == "1" || s == "true" { 1 } else { 0 }),
        Tipus::Number | Tipus::Ref(_) | Tipus::Dia => s.parse::<i64>().map(|n| json!(n)).unwrap_or(Value::Null),
        Tipus::Decimal => {
            let s = if s.contains(',') { s.replace('.', "").replace(',', ".") } else { s };
            s.parse::<f64>()
                .ok()
                .filter(|f| f.is_finite())
                .map(|f| json!(f))
                .unwrap_or(Value::Null)
        }
        Tipus::Date => {
            if data_valida(&s) {
                json!(s)
            } else {
                Value::Null
            }
        }
        Tipus::Time => {
            let ok = s.len() == 5
                && s.as_bytes()[2] == b':'
                && s[..2].parse::<u8>().is_ok_and(|h| h < 24)
                && s[3..].parse::<u8>().is_ok_and(|m| m < 60);
            if ok {
                json!(s)
            } else {
                Value::Null
            }
        }
        Tipus::Select(o) => {
            if o.contains(&s.as_str()) {
                json!(s)
            } else {
                Value::Null
            }
        }
        Tipus::Iban => {
            if s.is_empty() {
                Value::Null
            } else {
                json!(crate::economia::iban_entrada(&s))
            }
        }
        Tipus::Opcions(_) | Tipus::Tel | Tipus::Email => {
            if s.is_empty() {
                Value::Null
            } else {
                json!(s)
            }
        }
        Tipus::Talla => {
            if s.is_empty() {
                Value::Null
            } else {
                json!(s.split_whitespace().collect::<Vec<_>>().join(" ").to_uppercase())
            }
        }
        Tipus::Refs(..) | Tipus::Fitxer => Value::Null,
        Tipus::Text | Tipus::Textarea => {
            if s.is_empty() {
                Value::Null
            } else {
                json!(s)
            }
        }
    }
}

impl Compas {
    /// Files d'una consulta qualsevol, com a mapes columna → valor
    pub(crate) fn consulta(&self, sql: &str, p: impl rusqlite::Params) -> Result<Vec<Valors>> {
        let mut st = self.conn.prepare(sql)?;
        let noms: Vec<String> = st.column_names().map(|s| s.to_string()).collect();
        let mut files = st.query(p)?;
        let mut v = vec![];
        while let Some(r) = files.next()? {
            let mut m = Valors::new();
            for (i, n) in noms.iter().enumerate() {
                m.insert(n.clone(), valor_json(r.get_ref(i)?));
            }
            v.push(m);
        }
        Ok(v)
    }

    pub(crate) fn consulta_una(&self, sql: &str, p: impl rusqlite::Params) -> Result<Option<Valors>> {
        Ok(self.consulta(sql, p)?.into_iter().next())
    }
}

fn valor_json(v: ValueRef) -> Value {
    match v {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(i) => json!(i),
        ValueRef::Real(f) => json!(f),
        ValueRef::Text(t) => json!(String::from_utf8_lossy(t)),
        ValueRef::Blob(_) => Value::Null,
    }
}

fn valor_text(v: ValueRef) -> String {
    match v {
        ValueRef::Text(t) => String::from_utf8_lossy(t).to_string(),
        ValueRef::Integer(i) => i.to_string(),
        ValueRef::Real(f) => f.to_string(),
        _ => String::new(),
    }
}

fn valor_sql(v: &Value) -> SqlValue {
    match v {
        Value::Null => SqlValue::Null,
        Value::Bool(b) => SqlValue::Integer(*b as i64),
        Value::Number(n) => n
            .as_i64()
            .map(SqlValue::Integer)
            .unwrap_or_else(|| SqlValue::Real(n.as_f64().unwrap_or(0.0))),
        Value::String(s) => SqlValue::Text(s.clone()),
        other => SqlValue::Text(other.to_string()),
    }
}
